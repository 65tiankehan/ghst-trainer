//! Settings > Ghost preview, the game side (v0.5.3): the lifecycle is [`crate::ghost::Machine`]; this file asks the
//! title for the model, creates the ghost directly (no vehicle cheat), keeps it frozen, see-through and without
//! collision, puts it in front of the player again if the player walks off, and deletes it. Every line is logged with
//! `ghost:`.
//!
//! The creation is VIper's `viper-rt` `engine::create_vehicle` (viper-community/viper, GPL-3.0-or-later),
//! re-implemented here with GHST's engine sites: the params block filled as the game's script vehicle creator fills it,
//! `CreateVehicleFromParams`, `World_RegisterNewEntity` (which keeps the block for [`vp::KEEP_MS`], then it is
//! released as the game's creator releases it), and `World_Add` once the physics instance is attached. Unlike the
//! title's vehicle cheat (which real spawns use) it needs the model loaded first, never loads synchronously, and does
//! not remove the last vehicle you spawned.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use leonida_menu::classes;
use leonida_menu::knobs;
use leonida_sites::engine::{self as eng, Engine, archetype, vehicle_params as vp};

use super::nat::N;
use super::{Game, class_of_key, model_key, read_u32};
use crate::ghost::{self, Machine, Step, World};
use crate::mem;

static START: OnceLock<Instant> = OnceLock::new();
/// Something to do on the title's thread every update: a row wanted, a ghost there or on its way, a block to release.
static BUSY: AtomicBool = AtomicBool::new(false);

/// Whether the ghost needs the title's thread this update ([`super::work_waits`]).
pub fn busy() -> bool {
    BUSY.load(Ordering::Relaxed) || knobs::ghost_wanted()
}

fn glog(line: &str) {
    crate::log::line(&format!("ghost: {line}"));
}

/// A vehicle params block (VIper's `VehicleParams`): the world entity manager keeps a pointer to it for a while.
#[repr(C, align(32))]
pub(super) struct Params([u8; vp::SIZE]);

/// The ghost that exists.
struct Shown {
    veh: usize,
    vref: [u64; 2],
    key: u64,
    /// Where the player stood when it was placed.
    anchor: [f32; 3],
    /// Put in the world scene yet (`World_Add`, once its physics instance is attached).
    in_world: bool,
    since: Instant,
}

struct Live {
    machine: Machine,
    shown: Option<Shown>,
    /// Params blocks to release after [`vp::KEEP_MS`].
    blocks: Vec<(Box<Params>, Instant)>,
    /// The player's ped the ghost was made for, and the last sampled place (for the speed).
    ped: usize,
    last: Option<([f32; 3], Instant)>,
    /// The checks that call natives, refreshed every few updates.
    checked_at: u64,
    dead: bool,
    faded: bool,
    moving: bool,
    /// A row that gets no ghost (trains), logged once.
    noted: Option<String>,
}

static LIVE: Mutex<Option<Live>> = Mutex::new(None);

/// Updates between the native checks (death, fade, cutscene).
const CHECK_EVERY: u64 = 3;

impl Game {
    /// One step of the ghost, every update while [`busy`].
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn keep_ghost(&self, frame: u64) {
        let now = START.get_or_init(Instant::now).elapsed();
        let mut guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
        let live = guard.get_or_insert_with(|| Live {
            machine: Machine::default(),
            shown: None,
            blocks: Vec::new(),
            ped: 0,
            last: None,
            checked_at: 0,
            dead: false,
            faded: false,
            moving: false,
            noted: None,
        });
        // SAFETY: forwarded.
        unsafe { self.release_blocks(live) };
        let enabled = leonida_menu::config::ghost_preview();
        let wanted = knobs::ghost_wanted();
        if live.machine.idle() && live.shown.is_none() && (!wanted || !enabled) {
            BUSY.store(!live.blocks.is_empty(), Ordering::Relaxed);
            return;
        }
        BUSY.store(true, Ordering::Relaxed);
        let row = if wanted { knobs::ghost_row() } else { None };
        let key = match row {
            Some(name) if classes::TRAINS.contains(&name.as_str()) => {
                if live.noted.as_deref() != Some(name.as_str()) {
                    glog(&format!("{name}: trains and train cars get no ghost"));
                    live.noted = Some(name);
                }
                None
            }
            Some(name) => Some(model_key(&name)),
            None => None,
        };
        let ped = self.ped().unwrap_or(0);
        let me = (ped != 0).then(|| self.position_of(ped)).flatten();
        if frame >= live.checked_at + CHECK_EVERY || live.checked_at > frame {
            live.checked_at = frame;
            // SAFETY: forwarded.
            unsafe {
                let r = self.native(super::PLAYER_PED_ID, &[]).unwrap_or([0; 4]);
                live.dead = (r[0] != 0 || r[1] != 0)
                    && self.yes_of(
                        super::character_swap::IS_PED_DEAD_OR_DYING,
                        &[r[0], r[1], 1],
                    );
                live.faded = self.yes_of(super::character_swap::IS_SCREEN_FADED_OUT, &[])
                    || self.yes_of(super::character_swap::IS_CUTSCENE_PLAYING, &[]);
            }
            let t = Instant::now();
            live.moving = match (me, live.last) {
                (Some(p), Some((q, at))) => {
                    let dt = t.duration_since(at).as_secs_f32().max(1e-3);
                    dist(p, q) / dt > ghost::STILL_SPEED
                }
                _ => false,
            };
            live.last = me.map(|p| (p, t));
        }
        let new_ped = live.shown.is_some() && ped != live.ped;
        // SAFETY: forwarded.
        let in_vehicle = unsafe { self.my_vehicle_ptr() }.is_ok();
        let world = World {
            enabled,
            row: key,
            in_vehicle,
            dead: live.dead || ped == 0,
            loading: live.faded || new_ped,
            spawning: super::SPAWN_HELD.lock().is_ok_and(|h| h.is_some())
                || super::ground::spawn_watching(),
            moving: live.moving,
        };
        let loaded = live
            .machine
            .key()
            .is_some_and(|k| self.ghost_model_loaded(k));
        let step = live.machine.update(now, world, loaded);
        // SAFETY: forwarded.
        unsafe { self.ghost_step(live, step, ped, me) };
        if let Some(s) = live.shown.as_mut()
            && !s.in_world
            && self.still_ours(s.veh, s.key)
        {
            // SAFETY: forwarded; the ghost is live in the vehicle pool (checked above).
            s.in_world = unsafe { self.add_to_world(s.veh) };
            if s.in_world {
                glog(&format!(
                    "{:#018x}: in the world after {} ms",
                    s.key,
                    s.since.elapsed().as_millis()
                ));
            }
        }
        if live.shown.is_some() && frame.is_multiple_of(ghost::HOLD_EVERY) {
            // SAFETY: forwarded.
            unsafe { self.ghost_hold(live, me) };
        }
    }

    /// The real vehicle is about to be spawned: the ghost goes first, and that row gets no new one.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn ghost_stop(&self, why: &'static str) {
        let mut guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
        let Some(live) = guard.as_mut() else { return };
        let step = live.machine.stop(why);
        // SAFETY: forwarded.
        unsafe { self.ghost_step(live, step, 0, None) };
    }

    fn ghost_model_loaded(&self, key: u64) -> bool {
        self.lookup_model(key)
            .and_then(|(id, _)| self.model_id_loaded(id))
            .unwrap_or(false)
    }

    fn release_model(&self, key: u64) {
        // SAFETY: on the title's thread; SET_MODEL_AS_NO_LONGER_NEEDED takes the model key.
        let _ =
            unsafe { self.native(super::character_swap::SET_MODEL_AS_NO_LONGER_NEEDED, &[key]) };
    }

    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn ghost_step(&self, live: &mut Live, step: Step, ped: usize, me: Option<[f32; 3]>) {
        match step {
            Step::Nothing => {}
            Step::Request(key) => {
                // SAFETY: forwarded; REQUEST_MODEL takes the key and a flag.
                let r = unsafe { self.call(N::REQUEST_MODEL, &[key, 1]) };
                glog(&format!(
                    "model {key:#018x} asked for ({})",
                    if r.is_ok() {
                        "waiting up to 5 s, nothing blocks"
                    } else {
                        "REQUEST_MODEL failed"
                    }
                ));
            }
            Step::Create(key) => {
                // SAFETY: forwarded.
                match unsafe { self.ghost_create(key, ped, me, &mut live.blocks) } {
                    Ok(shown) => {
                        glog(&format!(
                            "{key:#018x} shown at {:#x} ({:.1} m in front, alpha {}, frozen, collision off, invincible, doors locked)",
                            shown.veh,
                            ghost::distance(class_of_key(key)),
                            ghost::ALPHA
                        ));
                        live.ped = ped;
                        live.shown = Some(shown);
                    }
                    Err(why) => {
                        glog(&format!("{key:#018x} not shown: {why}"));
                        live.machine.lost();
                        self.release_model(key);
                    }
                }
            }
            Step::Delete { key, why } => {
                // SAFETY: forwarded.
                unsafe { self.ghost_delete(live, why) };
                self.release_model(key);
            }
            Step::GiveUp { key, why } => {
                glog(&format!(
                    "{key:#018x} given up ({why}); nothing was created"
                ));
                self.release_model(key);
            }
        }
    }

    /// Where a ghost of `key` stands: in front of the player, on the ground, side-on to you.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn ghost_place(
        &self,
        key: u64,
        ped: usize,
        me: [f32; 3],
    ) -> Result<([f32; 3], f32), String> {
        let h = self.heading_of(ped).ok_or("your heading did not read")?;
        let d = ghost::distance(class_of_key(key));
        let (x, y) = (me[0] - h.sin() * d, me[1] + h.cos() * d);
        // SAFETY: forwarded.
        let z = unsafe { self.ground_z([x, y, me[2] + 2.0]) }
            .filter(|z| z.is_finite() && (z - me[2]).abs() < 10.0)
            .or_else(|| unsafe { self.terrain(x, y) }.filter(|z| (z - me[2]).abs() < 10.0))
            .unwrap_or(me[2] - 1.0);
        Ok(([x, y, z + 0.1], h + std::f32::consts::FRAC_PI_2))
    }

    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn ghost_create(
        &self,
        key: u64,
        ped: usize,
        me: Option<[f32; 3]>,
        blocks: &mut Vec<(Box<Params>, Instant)>,
    ) -> Result<Shown, String> {
        let me = me.ok_or("your position did not read")?;
        let (id, kind) = self.lookup_model(key)?;
        if kind != archetype::TYPE_VEHICLE {
            return Err("that model is not a vehicle".into());
        }
        if !self.model_id_loaded(id)? {
            return Err("the model is not in memory".into());
        }
        // SAFETY: forwarded.
        let (at, heading) = unsafe { self.ghost_place(key, ped, me) }?;
        // SAFETY: forwarded; the model is loaded (checked above).
        let veh = unsafe { self.create_vehicle(id, at, heading, blocks) }?;
        let vref = match self.script_ref(veh) {
            Ok(r) => r,
            Err(why) => {
                self.delete_vehicle_ptr(veh);
                return Err(format!(
                    "no script reference ({why}); the vehicle was deleted again"
                ));
            }
        };
        // SAFETY: forwarded; natives on the ghost's reference.
        unsafe { self.ghost_apply(vref) };
        Ok(Shown {
            veh,
            vref,
            key,
            anchor: me,
            in_world: false,
            since: Instant::now(),
        })
    }

    /// See-through, frozen, no collision, invincible, locked (so you can't get in a ghost).
    ///
    /// # Safety
    /// On the title's thread, from the deferred call; `v` the ghost's reference.
    unsafe fn ghost_apply(&self, v: [u64; 2]) {
        // SAFETY: forwarded; each native with its NativeDB slots.
        unsafe {
            let _ = self.call(
                N::SET_ENTITY_ALPHA,
                &[v[0], v[1], u64::from(ghost::ALPHA), 0],
            );
            let _ = self.call(N::SET_ENTITY_COLLISION, &[v[0], v[1], 0, 0, 0]);
            let _ = self.call(N::FREEZE_ENTITY_POSITION, &[v[0], v[1], 1]);
            let _ = self.call(N::SET_ENTITY_INVINCIBLE, &[v[0], v[1], 1]);
            let _ = self.call(N::SET_VEHICLE_DOORS_LOCKED, &[v[0], v[1], 2]);
        }
    }

    /// Every [`ghost::HOLD_EVERY`] updates: still there, in the world, frozen, in front of you.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn ghost_hold(&self, live: &mut Live, me: Option<[f32; 3]>) {
        let Some(s) = live.shown.as_mut() else { return };
        if !self.still_ours(s.veh, s.key) {
            glog(&format!(
                "{:#018x}: the game removed the ghost itself; forgotten",
                s.key
            ));
            let key = s.key;
            live.shown = None;
            live.machine.lost();
            self.release_model(key);
            return;
        }
        // SAFETY: forwarded.
        unsafe { self.ghost_apply(s.vref) };
        if let Some(me) = me
            && dist(me, s.anchor) > ghost::REPLACE_AFTER
            && !live.moving
        {
            // SAFETY: forwarded.
            if let Ok((at, heading)) = unsafe { self.ghost_place(s.key, live.ped, me) } {
                // SAFETY: forwarded; the ghost is live.
                let set = unsafe { self.set_position(s.veh, at, true) };
                // SAFETY: forwarded; SET_ENTITY_HEADING (entity, degrees).
                let _ = unsafe {
                    self.native(
                        super::viper::SET_ENTITY_HEADING,
                        &[
                            s.vref[0],
                            s.vref[1],
                            u64::from(heading.to_degrees().to_bits()),
                        ],
                    )
                };
                s.anchor = me;
                glog(&format!("put in front of you again: {set:?}"));
            }
        }
    }

    /// Whether `veh` is still a live vehicle of model `key` in the pool (so deleting it is safe).
    fn still_ours(&self, veh: usize, key: u64) -> bool {
        self.vehicles_of(key)
            .is_ok_and(|v| v.iter().any(|(p, _, _)| *p == veh))
    }

    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn ghost_delete(&self, live: &mut Live, why: &str) {
        let Some(s) = live.shown.take() else { return };
        if self.still_ours(s.veh, s.key) {
            let ok = self.delete_vehicle_ptr(s.veh);
            glog(&format!("{:#018x} deleted ({why}): {ok}", s.key));
        } else {
            glog(&format!("{:#018x} already gone ({why})", s.key));
        }
    }

    pub(super) fn delete_vehicle_ptr(&self, veh: usize) -> bool {
        let Ok(f) = self.eng(Engine::VehicleDelete) else {
            return false;
        };
        // SAFETY: VIper's VEHICLE_DELETE at a site checked by its bytes: (CVehicle*, u32 0).
        unsafe { std::mem::transmute::<usize, unsafe extern "win64" fn(usize, u32)>(f)(veh, 0) };
        true
    }

    /// VIper's `create_vehicle`: a vehicle of loaded model `id` at `at`, facing `heading` (radians). The params
    /// block the world manager keeps goes into `blocks` (released after [`vp::KEEP_MS`]).
    ///
    /// # Safety
    /// On the title's thread, from the deferred call; the model loaded.
    pub(super) unsafe fn create_vehicle(
        &self,
        id: u32,
        at: [f32; 3],
        heading: f32,
        blocks: &mut Vec<(Box<Params>, Instant)>,
    ) -> Result<usize, String> {
        if let Some(site) = self.engine.first_missing(&[
            Engine::VehParamsCtor,
            Engine::CreateVehicleFromParams,
            Engine::WorldRegisterNewEntity,
            Engine::WorldEntityManager,
            Engine::VehicleCounter,
            Engine::VehParamsSubDtor,
            Engine::VehParamsRelease,
            Engine::GameFree,
            Engine::VehicleDelete,
            Engine::VehiclePool,
            Engine::EntityMakeRef,
        ]) {
            return Err(format!("VIper's engine site {site} was not found"));
        }
        let ctor = self.eng(Engine::VehParamsCtor)?;
        let create = self.eng(Engine::CreateVehicleFromParams)?;
        let register = self.eng(Engine::WorldRegisterNewEntity)?;
        let counter = self.eng(Engine::VehicleCounter)?;
        let manager = self.eng(Engine::WorldEntityManager)?;
        let mut params = Box::new(Params([0; vp::SIZE]));
        let p = params.0.as_mut_ptr() as usize;
        let (s, c) = heading.sin_cos();
        // SAFETY: the game's functions at sites checked by their bytes, with what VIper passes them; `p` is our own
        // block of vp::SIZE bytes, every offset written is inside it.
        unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(usize)>(ctor)(p);
            for &(off, value, size) in vp::DEFAULTS {
                put(p + off, &value.to_le_bytes()[..size]);
            }
            put(p + vp::MODEL_ID, &id.to_le_bytes());
            put(p + vp::KIND, &vp::KIND_VALUE.to_le_bytes());
            put(p + vp::ENTITY_TYPE, &vp::ENTITY_TYPE_VALUE.to_le_bytes());
            let rows = [
                [c, s, 0.0, 0.0],
                [-s, c, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [at[0], at[1], at[2], 0.0],
            ];
            for (i, row) in rows.iter().enumerate() {
                for (j, f) in row.iter().enumerate() {
                    put(p + vp::MATRIX + 16 * i + 4 * j, &f.to_le_bytes());
                }
            }
            let n = read_u32(counter)
                .ok_or("the vehicle counter does not read")?
                .wrapping_add(1);
            if !mem::write(counter, &n.to_le_bytes()) {
                return Err("the vehicle counter could not be written".into());
            }
            put(p + vp::COUNTER, &n.to_le_bytes());
            put(p + vp::HAS_VARIATION, &[0]);
            let veh =
                std::mem::transmute::<usize, unsafe extern "win64" fn(usize) -> usize>(create)(p);
            if veh == 0 {
                self.release_params(params);
                return Err(
                    "the game refused to create it (vehicle pool full or the model not ready)"
                        .into(),
                );
            }
            let world = mem::read_u64(manager).unwrap_or(0) as usize;
            let kept = world != 0
                && std::mem::transmute::<
                    usize,
                    unsafe extern "win64" fn(usize, usize, usize, i32) -> u8,
                >(register)(world, veh, p, -1)
                    != 0;
            if kept {
                blocks.push((params, Instant::now()));
            } else {
                self.release_params(params);
            }
            if let Some(id) = read_u32(veh + eng::ENTITY_ID) {
                super::population::mark_ours(veh, id);
            }
            Ok(veh)
        }
    }

    /// `World_Add` once the world entity manager attached the physics instance (VIper's first half of
    /// `add_entity_to_world_and_wake`). True once done.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call; `veh` live.
    pub(super) unsafe fn add_to_world(&self, veh: usize) -> bool {
        if mem::read_u64(veh + eng::ENTITY_PHYSICS_INST).unwrap_or(0) == 0 {
            return false;
        }
        let (Ok(add), Ok(loc)) = (
            self.eng(Engine::WorldAdd),
            self.eng(Engine::ScriptOwnerDefault),
        ) else {
            return false;
        };
        let Some(loc) = read_u32(loc) else {
            return false;
        };
        // SAFETY: the game's World_Add at a site checked by its bytes: (entity, location, 0, notify).
        unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(usize, u32, u8, u8) -> u64>(add)(
                veh, loc, 0, 0,
            )
        };
        true
    }

    /// VIper's `VehicleParams::cleanup`: what the game put in the block, released in the creator's order.
    ///
    /// # Safety
    /// On the title's thread; `params` constructed by `VehParamsCtor` and no longer held by the world manager.
    pub(super) unsafe fn release_params(&self, mut params: Box<Params>) {
        let (Ok(sub_dtor), Ok(release), Ok(free)) = (
            self.eng(Engine::VehParamsSubDtor),
            self.eng(Engine::VehParamsRelease),
            self.eng(Engine::GameFree),
        ) else {
            return;
        };
        let p = params.0.as_mut_ptr() as usize;
        // SAFETY: as VIper's cleanup: the game's functions on our block's own fields.
        unsafe {
            let call = |f: usize, arg: usize| {
                std::mem::transmute::<usize, unsafe extern "win64" fn(usize)>(f)(arg)
            };
            let q = p + vp::SUB_OBJECT;
            put(
                q + vp::SUB_OBJECT_TAG,
                &vp::SUB_OBJECT_TAG_VALUE.to_le_bytes(),
            );
            call(sub_dtor, q);
            put(p + vp::BUFFER_A_TAG, &vp::BUFFER_A_TAG_VALUE.to_le_bytes());
            put(p + vp::BUFFER_A_LEN, &0u32.to_le_bytes());
            let a = get_u64(p + vp::BUFFER_A) as usize;
            if a != 0 {
                call(free, a);
            }
            put(p + vp::BUFFER_A_CAP, &0u32.to_le_bytes());
            put(p + vp::BUFFER_A, &0u64.to_le_bytes());
            call(release, get_u64(p + vp::RESOURCE) as usize);
            put(p + vp::BUFFER_B_LEN, &0u32.to_le_bytes());
            let b = get_u64(p + vp::BUFFER_B) as usize;
            if b != 0 {
                call(free, b);
            }
        }
    }

    /// Releases the params blocks kept [`vp::KEEP_MS`].
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn release_blocks(&self, live: &mut Live) {
        let keep = Duration::from_millis(vp::KEEP_MS);
        let (done, kept): (Vec<_>, Vec<_>) = live
            .blocks
            .drain(..)
            .partition(|(_, at)| at.elapsed() >= keep);
        live.blocks = kept;
        for (b, _) in done {
            // SAFETY: forwarded; kept past the world manager's hold.
            unsafe { self.release_params(b) };
        }
    }
}

/// Writes `bytes` at `at` inside our own params block.
///
/// # Safety
/// `at..at + bytes.len()` inside a live [`Params`] block.
unsafe fn put(at: usize, bytes: &[u8]) {
    // SAFETY: the caller's contract.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), at as *mut u8, bytes.len()) };
}

/// Reads a u64 inside our own params block.
///
/// # Safety
/// `at..at + 8` inside a live [`Params`] block.
unsafe fn get_u64(at: usize) -> u64 {
    // SAFETY: the caller's contract.
    unsafe { (at as *const u64).read_unaligned() }
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}
