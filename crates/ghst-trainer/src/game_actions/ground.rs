//! The ground under the player and under a spawned vehicle, with VIper's engine functions ([`crate::place`] decides,
//! this reads the game and does it): teleport to the waypoint, high above it at once and onto the ground the first
//! update a downward probe finds it (the collision under it asked for every update meanwhile); a spawned vehicle
//! found in the vehicle pool the moment it is in the world and settled on its wheels, set down onto the ground if it
//! is still in the air.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use leonida_menu::classes;
use leonida_sites::engine::{self as eng, Engine};

use super::nat::N;
use super::{Game, read_u32};
use crate::log::line as log;
use crate::mem;
use crate::place::{self, Land, Landing, ManagerRead, SpawnWatch, WaypointReads};

/// `IS_WAYPOINT_ACTIVE() -> bool` and `GET_WATER_HEIGHT(vec3, f32*) -> bool` (VIper's hash; the NativeDB calls it
/// `GET_WATER_HEIGHT_NO_WAVES`).
const IS_WAYPOINT_ACTIVE: u64 = 0x3954_A11B_DFD4_E440;
const GET_WATER_HEIGHT: u64 = 0x5D9D_3FC0_230C_96F5;

fn floats3(b: &[u8]) -> Option<[f32; 3]> {
    let f = |i: usize| Some(f32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?));
    Some([f(0)?, f(4)?, f(8)?])
}

/// The teleport waiting for the ground, with what it moves; the spawn waiting for its vehicle.
static LANDING: Mutex<Option<(Landing, usize)>> = Mutex::new(None);
/// The handle of the vehicle carried beside the player while a teleport waits, when only its handle found it.
static LANDING_VEHICLE: Mutex<Option<[u64; 2]>> = Mutex::new(None);
static WATCH: Mutex<Option<SpawnWatch>> = Mutex::new(None);
/// Whether either waits: the game's thread then runs our work every update.
static BUSY: AtomicBool = AtomicBool::new(false);

#[repr(C, align(16))]
struct Float4([f32; 4]);

pub fn busy() -> bool {
    BUSY.load(Ordering::Relaxed)
}

fn landing() -> std::sync::MutexGuard<'static, Option<(Landing, usize)>> {
    LANDING.lock().unwrap_or_else(|e| e.into_inner())
}

fn landing_vehicle() -> std::sync::MutexGuard<'static, Option<[u64; 2]>> {
    LANDING_VEHICLE.lock().unwrap_or_else(|e| e.into_inner())
}

fn watch() -> std::sync::MutexGuard<'static, Option<SpawnWatch>> {
    WATCH.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether a spawned vehicle is being waited for (the ghost preview waits too).
pub(super) fn spawn_watching() -> bool {
    WATCH.try_lock().map_or(true, |w| w.is_some())
}

fn refresh_busy() {
    let waits = landing().is_some() || watch().is_some();
    BUSY.store(waits, Ordering::Relaxed);
}

fn plausible(p: usize) -> bool {
    (0x1_0000..0x7FFF_FFFF_0000).contains(&p) && p & 7 == 0
}

/// How near the vehicle the game names must be to the player for it to be theirs (PR #18's sanity check).
pub(super) const VEHICLE_NEAR: f32 = 30.0;

/// The kinds teleport to the waypoint tells apart.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Ride {
    Land,
    Boat,
    Aircraft,
    Train,
}

/// The kind of a vehicle from its model key, by the menu's own vehicle lists (kk-nice's PR #18).
pub(super) fn ride_of_key(key: u64) -> Ride {
    let named = |list: &[&str]| classes::key_in(list, &super::model_key, key);
    if named(&classes::BOATS) {
        Ride::Boat
    } else if named(&classes::AIRCRAFT) {
        Ride::Aircraft
    } else if named(&classes::TRAINS) {
        Ride::Train
    } else {
        Ride::Land
    }
}

/// What is known of the vehicle the player uses.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct VehicleSeen {
    /// None: its model did not read.
    pub ride: Option<Ride>,
    /// The model key that was read (0 or None: it did not).
    pub key: Option<u64>,
    /// From the player, when both places read.
    pub distance: Option<f32>,
    /// Some(false) only when the game names another ped as the driver; None when the driver did not read.
    pub driving: Option<bool>,
    /// The game's driver of the vehicle and the player's ped, as the two slots of their references (for the log).
    pub driver: Option<[u64; 2]>,
    pub me: Option<[u64; 2]>,
    /// The vehicle was found through the ped's vehicle info (the engine's own pointer), not only by its handle.
    pub via_pointer: bool,
}

/// Whether teleport to the waypoint goes, and with what: None on foot, else the vehicle's kind.
pub(super) fn waypoint_plan(seen: Option<VehicleSeen>) -> Result<Option<Ride>, String> {
    let Some(s) = seen else { return Ok(None) };
    // The 30 m check guards the handle-only lookup (GET_VEHICLE_PED_IS_USING can name a vehicle you left). The ped's
    // own vehicle info already says you are in this one, so a place that does not read there must not refuse.
    if !s.via_pointer && s.distance.is_none_or(|d| d > VEHICLE_NEAR) {
        return Err(format!(
            "the vehicle the game gave is not within {VEHICLE_NEAR:.0} m of you (or its place did not read: {:?})",
            s.distance
        ));
    }
    // Refused only when the game names someone else as the driver; an unreadable driver is not a passenger.
    if s.driving == Some(false) {
        return Err(format!(
            "you're not the driver (the driver is {:x?}, you are {:x?}); only the driver takes the vehicle along",
            s.driver, s.me
        ));
    }
    match s.ride {
        None => Err("your vehicle's model did not read".into()),
        Some(Ride::Train) => Err("you're in a train, and trains stay on their tracks".into()),
        Some(Ride::Aircraft) => Err("aircraft aren't taken to the waypoint; land and get out first".into()),
        Some(ride) => Ok(Some(ride)),
    }
}

impl Game {
    /// An entity's place in the world, from its packed position.
    pub(super) fn position_of(&self, ent: usize) -> Option<[f32; 3]> {
        let b: [u8; 16] = mem::read_vec(ent + eng::ENTITY_POSITION, 16)?
            .try_into()
            .ok()?;
        let p = place::unpack(&b, eng::POSITION_CELL);
        p.iter()
            .all(|c| c.is_finite() && c.abs() < 1.0e6)
            .then_some(p)
    }

    /// The map waypoint's (x, y) and which read gave it ([`place::choose_waypoint`]): VIper's waypoint manager, the
    /// map's waypoint place (VIper's build only) and `IS_WAYPOINT_ACTIVE`, every value read written to the log.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    pub(super) unsafe fn waypoint(&self) -> Result<([f32; 2], &'static str), String> {
        let global = self.eng(Engine::WaypointMgr).ok();
        let manager = global.map(|g| {
            let at = mem::read_u64(g).unwrap_or(0) as usize;
            if at == 0 {
                return ManagerRead {
                    at,
                    blip: 0,
                    set: 0,
                    x: None,
                    y: None,
                };
            }
            ManagerRead {
                at,
                blip: mem::read_u64(at + eng::waypoint::BLIP).unwrap_or(0),
                set: mem::read_vec(at + eng::waypoint::SET_FLAG, 1).map_or(0, |b| b[0]),
                x: read_u32(at + eng::waypoint::X).map(f32::from_bits),
                y: read_u32(at + eng::waypoint::Y).map(f32::from_bits),
            }
        });
        let map = if self.vipers_build {
            mem::read_vec(self.base + eng::waypoint::MAP_PLACE_RVA, 12).and_then(|b| floats3(&b))
        } else {
            None
        };
        // SAFETY: forwarded from this function's contract; IS_WAYPOINT_ACTIVE takes nothing and gives a bool.
        let active = unsafe { self.native(IS_WAYPOINT_ACTIVE, &[]) }
            .ok()
            .map(|r| r[0] & 0xFF != 0);
        let reads = WaypointReads {
            manager,
            map,
            active,
        };
        let dump = manager
            .filter(|m| m.at != 0)
            .and_then(|m| mem::read_vec(m.at, 0x40))
            .map_or_else(
                || "unreadable".to_owned(),
                |b| {
                    b.as_chunks::<8>()
                        .0
                        .iter()
                        .map(|q| format!("{:016x}", u64::from_le_bytes(*q)))
                        .collect::<Vec<_>>()
                        .join(" ")
                },
            );
        let chosen = place::choose_waypoint(&reads);
        log(&format!(
            "teleport: waypoint reads: VIper's manager (global {}) {}; its first 0x40 bytes {dump}; the map's waypoint place (+{:#x}) {}; IS_WAYPOINT_ACTIVE {}; taken: {}",
            global.map_or("not found".to_owned(), |g| format!("+{:#x}", g - self.base)),
            manager.map_or("not read".to_owned(), |m| format!(
                "at {:#x}: blip {:#x}, set flag {}, x {:?}, y {:?}",
                m.at, m.blip, m.set, m.x, m.y
            )),
            eng::waypoint::MAP_PLACE_RVA,
            if self.vipers_build {
                map.map_or("unreadable".to_owned(), |p| {
                    format!("x {}, y {}, ground z {}", p[0], p[1], p[2])
                })
            } else {
                "not read (not VIper's build)".to_owned()
            },
            active.map_or("not called (native not found)".to_owned(), |a| a
                .to_string()),
            match &chosen {
                Ok(([x, y], from)) => format!("({x:.1}, {y:.1}) from {from}"),
                Err(why) => format!("none: {why}"),
            }
        ));
        chosen
    }

    /// Open water ([`place::open_water`]): its surface (x, y, height). Around `at` for a boat
    /// ([`place::water_probes`], nearest first, `None` when there is none within [`place::WATER_NEAR`]), or right
    /// at `at` with `only_here` (whether the player is on the water).
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    pub(super) unsafe fn water_near(
        &self,
        at: [f32; 3],
        only_here: bool,
    ) -> Result<Option<[f32; 3]>, String> {
        let probes = if only_here {
            vec![[at[0], at[1]]]
        } else {
            place::water_probes(at)
        };
        for [x, y] in probes {
            let mut h = Float4([f32::NAN; 4]);
            let args = [
                u64::from(x.to_bits()) | (u64::from(y.to_bits()) << 32),
                u64::from(at[2].to_bits()),
                &raw mut h as usize as u64,
            ];
            // SAFETY: forwarded; GET_WATER_HEIGHT as VIper calls it: a vec3 in two slots and an aligned float out.
            let found = unsafe { self.native(GET_WATER_HEIGHT, &args) }?[0] & 0xFF != 0;
            let water = found.then_some(h.0[0]);
            // SAFETY: forwarded; the probe down from above the water.
            let ground =
                water.and_then(|w| unsafe { self.ground_z([x, y, w + place::PROBE_ABOVE]) });
            if let Some(w) = place::open_water(water, ground) {
                return Ok(Some([x, y, w]));
            }
        }
        Ok(None)
    }

    /// The terrain height map's height at (x, y), if it is loaded there.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    pub(super) unsafe fn terrain(&self, x: f32, y: f32) -> Option<f32> {
        let at = self.eng(Engine::HeightmapHeight).ok()?;
        // SAFETY: the game's function at a site checked by its bytes: two floats in, one out.
        let height = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(f32, f32) -> f32>(at)(x, y)
        };
        place::terrain(height)
    }

    /// The ground below `from`, where its collision is loaded.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    pub(super) unsafe fn ground_z(&self, from: [f32; 3]) -> Option<f32> {
        let at = self.eng(Engine::GroundZ).ok()?;
        let pos = Float4([from[0], from[1], from[2], 0.0]);
        let mut z = 0.0f32;
        let mut normal = Float4([0.0; 4]);
        // SAFETY: the game's probe at a site checked by its bytes, with VIper's arguments: an aligned position in,
        // a height and an aligned normal out.
        let found = unsafe {
            std::mem::transmute::<
                usize,
                unsafe extern "win64" fn(*const Float4, *mut f32, *mut Float4) -> bool,
            >(at)(&pos, &mut z, &mut normal)
        };
        (found && z.is_finite()).then_some(z)
    }

    /// Asks the collision streaming for the collision at `at` (one-shot: asked again every update while waiting).
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    unsafe fn request_collision(&self, at: [f32; 3]) {
        if let Ok(f) = self.eng(Engine::CollisionRequestAt) {
            let p = Float4([at[0], at[1], at[2], 0.0]);
            // SAFETY: the game's request at a site checked by its bytes, with an aligned position.
            unsafe { std::mem::transmute::<usize, unsafe extern "win64" fn(*const Float4)>(f)(&p) };
        }
    }

    /// Moves `ent` through its own position setter, when that is the entities' or the vehicles' one VIper knows.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call; `ent` a live entity.
    pub(super) unsafe fn set_position(&self, ent: usize, at: [f32; 3], warp: bool) -> Result<(), String> {
        let slot = mem::read_u64(ent)
            .and_then(|vt| mem::read_u64(vt as usize + eng::VT_SET_POSITION))
            .ok_or("its position setter does not read")? as usize;
        let known =
            [Engine::EntitySetPosition, Engine::VehicleSetPosition].map(|e| self.eng(e).ok());
        if !known.contains(&Some(slot)) {
            return Err(format!(
                "its position setter (+{:#x}) is not one VIper knows",
                slot.wrapping_sub(self.base)
            ));
        }
        let v = Float4([at[0], at[1], at[2], 0.0]);
        // SAFETY: the entity's own setter, checked above against VIper's sites: (entity, position, update the world,
        // update the physics, warp).
        unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(usize, *const Float4, u8, u8, u8)>(
                slot,
            )(ent, &v, 1, 1, u8::from(warp));
        }
        Ok(())
    }

    /// The game's own settling of a vehicle on its wheels on the ground.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call; `veh` a live vehicle.
    pub(super) unsafe fn place_on_ground(&self, veh: usize) -> Result<(), String> {
        let f = self.eng(Engine::VehiclePlaceOnGround)?;
        // SAFETY: the game's function at a site checked by its bytes; it takes the vehicle.
        unsafe { std::mem::transmute::<usize, unsafe extern "win64" fn(usize)>(f)(veh) };
        Ok(())
    }

    /// Teleport to the map waypoint: the player's vehicle if they drive one (with whoever is in it), else the
    /// player, high above the waypoint now and onto the ground once it has loaded (keep_landing). A boat goes onto
    /// the water at the waypoint. Refused for a passenger, an aircraft, a train, a vehicle whose model doesn't read,
    /// and a vehicle the game names that isn't within 30 m of you. Adapted from kk-nice's PR #18: the vehicle found
    /// by its handle when the pointer path doesn't read (Larp), so it comes along, and boats onto water.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    pub(super) unsafe fn teleport_to_waypoint(&self, frame: u64) -> Result<String, String> {
        // SAFETY: forwarded from this function's contract.
        let ([x, y], from) = unsafe { self.waypoint() }?;
        // SAFETY: forwarded from this function's contract.
        let terrain = unsafe { self.terrain(x, y) };
        let high = place::waiting_height(terrain);
        // SAFETY: as above.
        let pointer = unsafe { self.my_vehicle_ptr() }.ok();
        let handle = unsafe { self.vehicle_handle(pointer) };
        let seen = unsafe { self.vehicle_seen(pointer, handle) };
        log(&format!(
            "teleport: waypoint ({x:.1}, {y:.1}) from {from}; vehicle pointer {pointer:x?}, handle {handle:x?}, seen {seen:?}"
        ));
        let ride = match waypoint_plan(seen) {
            Ok(ride) => ride,
            Err(why) => {
                log(&format!("teleport: refused by a gate: {why}"));
                return Err(format!("teleport: not done: {why}"));
            }
        };
        log(&format!(
            "teleport: plan {}",
            ride.map_or("on foot: the player goes".to_owned(), |r| format!("{r:?}: the vehicle goes with you"))
        ));
        if ride == Some(Ride::Boat) {
            // SAFETY: forwarded; the water right at the waypoint (only_here).
            let Some([wx, wy, wz]) = unsafe { self.water_near([x, y, high], true) }? else {
                return Err(format!(
                    "teleport: not done: no open water at the waypoint ({x:.1}, {y:.1}); a boat is not put on land"
                ));
            };
            let at = [wx, wy, wz + place::BOAT_ABOVE_WATER];
            // SAFETY: as above; the boat the player drives, live this update.
            unsafe { self.move_vehicle(pointer, handle, at, true) }
                .map_err(|why| format!("teleport: your boat could not be moved: {why}"))?;
            return Ok(format!(
                "teleport: your boat onto the water at the waypoint ({wx:.1}, {wy:.1}, surface {wz:.1})"
            ));
        }
        let (target, vehicle) = match (ride, pointer) {
            (Some(_), Some(v)) => (v, true),
            _ => (self.ped().ok_or("there is no player")?, false),
        };
        // The vehicle is always moved by its handle too (the native that works for every class).
        let carried = handle.filter(|_| ride.is_some());
        *landing_vehicle() = carried;
        let what = if ride.is_some() { "your vehicle" } else { "you" };
        if ride.is_some() {
            // SAFETY: as above; the vehicle the player drives, live this update.
            unsafe { self.move_vehicle(pointer, carried, [x, y, high], true) }
                .map_err(|why| format!("teleport: {what} could not be moved: {why}"))?;
        } else {
            // SAFETY: as above; the player, live this update.
            unsafe { self.set_position(target, [x, y, high], true) }
                .map_err(|why| format!("{what} could not be moved: {why}"))?;
        }
        *landing() = Some((
            Landing {
                x,
                y,
                high,
                since: frame,
                vehicle,
            },
            target,
        ));
        refresh_busy();
        Ok(format!(
            "teleport: {what} to the waypoint ({x:.1}, {y:.1}, from {from}); terrain height {}; waiting at height {high:.1} for the ground to load",
            terrain.map_or("not loaded".to_owned(), |h| format!("{h:.1}"))
        ))
    }

    /// Moves the vehicle you are in, by every way known, and says which worked. The handle goes through the
    /// SET_ENTITY_COORDS native, the way Forward 50 m and Up 10 m move your vehicle (those work); the engine's own
    /// position setter is tried too when the pointer path found the vehicle, but is not needed: it refuses a vehicle
    /// whose setter VIper does not know ("not one VIper knows"), which is the likeliest reason the pointer-only
    /// vehicle teleport did nothing before v0.5.5 (from the code; no in-game log of it yet).
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    pub(super) unsafe fn move_vehicle(
        &self,
        pointer: Option<usize>,
        handle: Option<[u64; 2]>,
        at: [f32; 3],
        warp: bool,
    ) -> Result<String, String> {
        // SAFETY: forwarded from this function's contract.
        let native = handle.map(|h| unsafe { self.put(h, at) });
        // SAFETY: as above.
        let setter = pointer.map(|v| unsafe { self.set_position(v, at, warp) });
        let say = |r: &Option<Result<(), String>>| match r {
            None => "not tried (no reference)".to_owned(),
            Some(Ok(())) => "ok".to_owned(),
            Some(Err(why)) => format!("refused: {why}"),
        };
        let line = format!(
            "move to ({:.1}, {:.1}, {:.1}): by the SET_ENTITY_COORDS native {}; by the engine's setter {}",
            at[0],
            at[1],
            at[2],
            say(&native),
            say(&setter)
        );
        log(&format!("teleport: {line}"));
        if matches!(native, Some(Ok(()))) || matches!(setter, Some(Ok(()))) {
            Ok(line)
        } else {
            Err(line)
        }
    }

    /// The handle of the vehicle the player uses: the pointer's reference when the pointer path reads, else
    /// GET_VEHICLE_PED_IS_USING (kk-nice's PR #18: the ped's vehicle info doesn't read under Larp).
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    unsafe fn vehicle_handle(&self, pointer: Option<usize>) -> Option<[u64; 2]> {
        if let Some(h) = pointer.and_then(|v| self.script_ref(v).ok()) {
            return Some(h);
        }
        // SAFETY: forwarded.
        unsafe { self.ped_h().ok().and_then(|me| self.vehicle_h(me)) }
    }

    /// What is known of the vehicle the player uses: its kind, how far it is and whether they drive it.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    unsafe fn vehicle_seen(&self, pointer: Option<usize>, handle: Option<[u64; 2]>) -> Option<VehicleSeen> {
        if pointer.is_none() && handle.is_none() {
            return None;
        }
        let key = match pointer {
            Some(v) => mem::read_u64(v + eng::ENTITY_ARCHETYPE)
                .filter(|a| *a != 0)
                .and_then(|a| mem::read_u64(a as usize + eng::ARCHETYPE_MODEL_HASH)),
            // SAFETY: forwarded; GET_ENTITY_MODEL (entity) -> model.
            None => handle.and_then(|h| unsafe { self.call(N::GET_ENTITY_MODEL, &[h[0], h[1]]) }.ok().map(|r| r[0])),
        }
        .filter(|key| *key != 0);
        let ride = key.map(ride_of_key);
        // SAFETY: forwarded.
        let me = unsafe { self.ped_h() }.ok();
        let distance = match (handle, me) {
            (Some(h), Some(me)) => unsafe {
                match (self.coords_of(h), self.coords_of(me)) {
                    (Ok(a), Ok(b)) => Some((a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])),
                    _ => None,
                }
            },
            _ => None,
        };
        let driver = match handle {
            // SAFETY: forwarded; GET_DRIVER_OF_VEHICLE (vehicle) -> ped.
            Some(h) => unsafe { self.call(N::GET_DRIVER_OF_VEHICLE, &[h[0], h[1]]) }
                .ok()
                .map(|r| [r[0], r[1]]),
            None => None,
        };
        // The first slot names the entity; the second can differ between natives, so only it decides.
        let driving = match (driver, me) {
            (Some(d), Some(me)) if d != [0, 0] => Some(d[0] == me[0]),
            _ => None,
        };
        Some(VehicleSeen { ride, key, distance, driving, driver, me, via_pointer: pointer.is_some() })
    }

    /// A waiting teleport's step this update.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    pub(super) unsafe fn keep_landing(&self, frame: u64) {
        let Some((l, target)) = *landing() else {
            return;
        };
        let carried = *landing_vehicle();
        // SAFETY: forwarded from this function's contract.
        let now = if l.vehicle {
            unsafe { self.my_vehicle_ptr() }.ok()
        } else {
            self.ped()
        };
        if now != Some(target) {
            log(&format!(
                "update {frame}: teleport stopped: the {} changed while waiting for the ground",
                if l.vehicle { "vehicle" } else { "player" }
            ));
            *landing() = None;
            *landing_vehicle() = None;
            refresh_busy();
            return;
        }
        // SAFETY: forwarded; the target is the live player or their vehicle (checked above).
        unsafe {
            self.request_collision([l.x, l.y, l.high]);
            match l.step(
                frame,
                self.ground_z([l.x, l.y, l.high + place::PROBE_ABOVE]),
            ) {
                Land::Hold => {
                    let _ = self.set_position(target, [l.x, l.y, l.high], true);
                    if let Some(h) = carried {
                        let _ = self.put(h, [l.x, l.y, l.high]);
                    }
                    return;
                }
                Land::At(z) => {
                    let set = self.set_position(target, [l.x, l.y, z], true);
                    if let Some(h) = carried
                        && let Err(why) = self.put(h, [l.x, l.y, z])
                    {
                        log(&format!("update {frame}: teleport: the vehicle (by its handle) not set down: {why}"));
                    }
                    if l.vehicle {
                        let _ = self.place_on_ground(target);
                    }
                    log(&format!(
                        "update {frame}: teleport: on the ground at ({:.1}, {:.1}, {z:.1}) after {} updates{}",
                        l.x,
                        l.y,
                        frame - l.since,
                        set.err()
                            .map_or(String::new(), |why| format!(" (not set: {why})"))
                    ));
                }
                Land::GiveUp => match self.terrain(l.x, l.y) {
                    Some(h) => {
                        let _ = self.set_position(
                            target,
                            [l.x, l.y, h + place::PED_ABOVE_GROUND],
                            true,
                        );
                        if let Some(v) = carried {
                            let _ = self.put(v, [l.x, l.y, h + place::PED_ABOVE_GROUND]);
                        }
                        log(&format!(
                            "update {frame}: teleport: the collision under the waypoint did not load in {} updates; set on the terrain height map at {:.1}",
                            place::LAND_WAIT,
                            h + place::PED_ABOVE_GROUND
                        ));
                    }
                    None => log(&format!(
                        "update {frame}: teleport: neither the collision nor the terrain under the waypoint loaded in {} updates; left at height {:.1}",
                        place::LAND_WAIT,
                        l.high
                    )),
                },
            }
        }
        *landing() = None;
        *landing_vehicle() = None;
        refresh_busy();
    }

    /// The vehicles of model `key` in the vehicle pool: address, place and whether it is in the world yet.
    pub(super) fn vehicles_of(&self, key: u64) -> Result<Vec<(usize, [f32; 3], bool)>, String> {
        let pool = mem::read_u64(self.eng(Engine::VehiclePool)?).unwrap_or(0) as usize;
        if !plausible(pool) {
            return Err("the vehicle pool is not there".into());
        }
        let storage = mem::read_u64(pool + eng::pool::STORAGE).unwrap_or(0) as usize;
        let stride = read_u32(pool + eng::pool::STRIDE).unwrap_or(0) as usize;
        let cap = (read_u32(pool + eng::pool::CAPACITY).unwrap_or(0) as usize).min(1 << 14);
        let flags = mem::read_u64(pool + eng::pool::FLAGS).unwrap_or(0) as usize;
        let mask = read_u32(pool + eng::pool::LIVE_MASK).unwrap_or(0);
        if !plausible(storage) || stride == 0 || !plausible(flags) {
            return Err("the vehicle pool does not read".into());
        }
        let flags = mem::read_vec(flags, 4 * cap).ok_or("the vehicle pool's slots do not read")?;
        Ok(flags
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter(|(_, f)| mask & !u32::from_le_bytes(**f) == 0)
            .map(|(i, _)| storage + stride * i)
            .filter(|&v| {
                let arch = mem::read_u64(v + eng::ENTITY_ARCHETYPE).unwrap_or(0) as usize;
                arch != 0 && mem::read_u64(arch + eng::ARCHETYPE_MODEL_HASH) == Some(key)
            })
            .filter_map(|v| {
                let in_world =
                    read_u32(v + eng::ENTITY_WORLD_SLOT).is_some_and(|s| s & 0xFFFE != 0x7FFE);
                Some((v, self.position_of(v)?, in_world))
            })
            .collect())
    }

    /// Before the game's vehicle spawn: notes the vehicles of that model already there, so the new one is found and
    /// set on the ground ([`Self::keep_spawn`]). Why not, if it can't be.
    pub(super) fn watch_spawn(
        &self,
        key: u64,
        frame: u64,
        water: Option<[f32; 3]>,
    ) -> Result<(), String> {
        if let Some(site) = self
            .engine
            .first_missing(&[Engine::VehiclePool, Engine::VehiclePlaceOnGround])
        {
            return Err(format!("VIper's engine site {site} was not found"));
        }
        let before = self
            .vehicles_of(key)?
            .into_iter()
            .map(|(v, _, _)| v)
            .collect();
        *watch() = Some(SpawnWatch {
            key,
            before,
            since: frame,
            water,
        });
        refresh_busy();
        Ok(())
    }

    /// A spawn's step this update: its vehicle, once it is in the world near the player, on the ground.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    pub(super) unsafe fn keep_spawn(&self, frame: u64) {
        let Some(w) = watch().clone() else { return };
        let me = self.ped().and_then(|p| self.position_of(p));
        let picked = match (self.vehicles_of(w.key), me) {
            (Ok(seen), Some(me)) => w.pick(&seen, me).map(|v| (v, me)),
            (Err(why), _) => {
                log(&format!(
                    "update {frame}: spawn: not put on the ground: {why}"
                ));
                *watch() = None;
                refresh_busy();
                return;
            }
            (_, None) => None,
        };
        let Some((veh, me)) = picked else {
            if w.expired(frame) {
                log(&format!(
                    "update {frame}: spawn: the vehicle did not show up near you in {} updates; not put on the ground",
                    place::SPAWN_WAIT
                ));
                *watch() = None;
                refresh_busy();
            }
            return;
        };
        *watch() = None;
        refresh_busy();
        // v0.5.6: a vehicle GHST spawned is never swept as traffic.
        if let Some(id) = read_u32(veh + eng::ENTITY_ID) {
            super::population::mark_ours(veh, id);
        }
        let first = self.position_of(veh);
        if let Some([x, y, h]) = w.water {
            let on = [x, y, h + place::BOAT_ABOVE_WATER];
            // SAFETY: forwarded; `veh` is a live vehicle the pool holds this update.
            let set = unsafe { self.set_position(veh, on, true) };
            log(&format!(
                "update {frame}: spawn: boat {:#018x} found after {} updates at {:?}; {}",
                w.key,
                frame - w.since,
                first,
                match set {
                    Ok(()) => format!("set on the water at ({x:.1}, {y:.1}, {:.1})", on[2]),
                    Err(why) => format!("not moved to the water: {why}"),
                }
            ));
            // SAFETY: forwarded; on the game's thread.
            unsafe { self.finish_spawned(w.key, self.position_of(veh), frame) };
            return;
        }
        // SAFETY: forwarded; `veh` is a live vehicle the pool holds this update.
        unsafe {
            let _ = self.place_on_ground(veh);
            let Some(at) = self.position_of(veh) else {
                return;
            };
            let (ground, from) = place::ground_for_spawn(
                self.ground_z([at[0], at[1], at[2] + 2.0]),
                self.terrain(at[0], at[1]),
                me[2],
            );
            let mut line = format!(
                "update {frame}: spawn: vehicle {:#018x} put on its wheels after {} updates, at height {:.1} (was {:.1}); ground {ground:.1} from {from}",
                w.key,
                frame - w.since,
                at[2],
                first.map_or(f32::NAN, |p| p[2])
            );
            if at[2] - ground > place::STILL_IN_THE_AIR {
                let down = [at[0], at[1], ground + place::VEHICLE_ABOVE_GROUND];
                match self.set_position(veh, down, true) {
                    Ok(()) => {
                        let _ = self.place_on_ground(veh);
                        line += &format!(
                            "; it was still in the air, so it was set down at {:.1}",
                            down[2]
                        );
                    }
                    Err(why) => line += &format!("; still in the air, not set down: {why}"),
                }
            }
            log(&line);
            self.finish_spawned(w.key, self.position_of(veh), frame);
        }
    }
}

#[cfg(test)]
mod waypoint_tests {
    use super::*;

    fn seen(ride: Option<Ride>, distance: Option<f32>, driving: Option<bool>) -> Option<VehicleSeen> {
        Some(VehicleSeen {
            ride,
            key: ride.map(|_| 1),
            distance,
            driving,
            driver: None,
            me: None,
            via_pointer: false,
        })
    }

    fn by_pointer(mut s: Option<VehicleSeen>) -> Option<VehicleSeen> {
        if let Some(s) = s.as_mut() {
            s.via_pointer = true;
        }
        s
    }

    #[test]
    fn a_boat_an_aircraft_a_train_and_a_car_are_told_apart_by_the_model_key() {
        let key = super::super::model_key;
        assert_eq!(ride_of_key(key("dinghy")), Ride::Boat);
        assert_eq!(ride_of_key(key("shamal")), Ride::Aircraft);
        assert_eq!(ride_of_key(key("freight")), Ride::Train);
        assert_eq!(ride_of_key(key("sanchez")), Ride::Land);
    }

    #[test]
    fn on_foot_goes_and_the_driver_of_a_car_or_boat_near_goes_with_it() {
        assert_eq!(waypoint_plan(None), Ok(None));
        assert_eq!(waypoint_plan(seen(Some(Ride::Land), Some(1.0), Some(true))), Ok(Some(Ride::Land)));
        assert_eq!(waypoint_plan(seen(Some(Ride::Boat), Some(29.0), Some(true))), Ok(Some(Ride::Boat)));
    }

    #[test]
    fn far_passenger_aircraft_train_and_unread_model_are_refused() {
        // By handle only, the 30 m check must pass: far, or a place that did not read, refuses.
        assert!(waypoint_plan(seen(Some(Ride::Land), Some(31.0), Some(true))).is_err());
        assert!(waypoint_plan(seen(Some(Ride::Land), None, Some(true))).is_err());
        // Another ped is the driver: refused, and the driver and you are in the message.
        assert!(waypoint_plan(seen(Some(Ride::Land), Some(1.0), Some(false))).unwrap_err().contains("not the driver"));
        assert!(waypoint_plan(seen(Some(Ride::Aircraft), Some(1.0), Some(true))).is_err());
        assert!(waypoint_plan(seen(Some(Ride::Train), Some(1.0), Some(true))).is_err());
        assert!(waypoint_plan(seen(None, Some(1.0), Some(true))).unwrap_err().contains("model"));
    }

    #[test]
    fn an_unread_driver_or_place_does_not_refuse_the_vehicle_the_ped_info_names() {
        // The driver did not read: not a passenger, so it goes.
        assert_eq!(waypoint_plan(seen(Some(Ride::Land), Some(1.0), None)), Ok(Some(Ride::Land)));
        // Found by the ped's own vehicle info: a place that did not read, or a far one, does not refuse.
        assert_eq!(
            waypoint_plan(by_pointer(seen(Some(Ride::Land), None, None))),
            Ok(Some(Ride::Land))
        );
        assert_eq!(
            waypoint_plan(by_pointer(seen(Some(Ride::Land), Some(80.0), Some(true)))),
            Ok(Some(Ride::Land))
        );
        // Still refused by the pointer path: another driver, an aircraft, a model that did not read.
        assert!(waypoint_plan(by_pointer(seen(Some(Ride::Land), Some(1.0), Some(false)))).is_err());
        assert!(waypoint_plan(by_pointer(seen(Some(Ride::Aircraft), Some(1.0), Some(true)))).is_err());
        assert!(waypoint_plan(by_pointer(seen(None, Some(1.0), Some(true)))).is_err());
    }
}
