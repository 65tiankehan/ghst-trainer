//! VIper's trainer rows (viper-community/viper, `mods/examples/trainer`, GPL-3.0-or-later) done in this title the
//! way VIper's runtime (`viper-rt` `engine.rs`, `viper` `game.rs` and `vehicles.rs`) does them, each routed
//! ([`route`]) to:
//!
//! - **natives**, found by their handlers in any build: stamina, proofs, ragdoll, the vehicle's engine, power and
//!   invincibility, the clean of a repair. The hashes and argument shapes are VIper's `viper-layout` commands;
//! - **engine sites** ([`leonida_sites::engine`]: VIper's addresses, checked by their bytes): infinite ammo, fast
//!   run, giving weapons, the repair itself, boost, the waypoint, slow motion;
//! - or, for the rows ported in [`super::viper_port`], the same VIper path with 1.0.2.1 sites; those rows are
//!   dimmed only when a site or native is missing, or (for Skip mission / Skip checkpoint) when mission script
//!   patches are left off.
//!
//! The menu's thread only asks ([`super::Request::Viper`]); everything here runs on the title's thread, from the
//! deferred call.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use leonida_menu::config::Config;
use leonida_menu::model::Value;
use leonida_menu::tree::{WEAPON_PREFIX, weapon_hash};
use leonida_sites::engine::{self as eng, Engine, inventory as inv};
use leonida_sites::sites::Site;

use super::nat::{N, f as fl, out_v3, v3};
use super::{Game, PLAYER_PED_ID, SET_ENTITY_INVINCIBLE, read_u32};
use crate::mem;

// VIper's commands (`viper-layout` `game.rs`), by hash.
const GET_PED_CONFIG_FLAG: u64 = 0x376D_4AEC_811A_CEE7;
const SET_PED_CONFIG_FLAG: u64 = 0x40BE_3B9C_E6EC_01B3;
const SET_PED_DAMAGE_TYPE_MULTIPLIER: u64 = 0x3E81_CFC1_C023_3E07;
// v0.4.0 fix: VIper's 0xEC4B37BE93C4B292 is SET_PED_CAN_ARM_IK in the NativeDB (natives-1794606036.json, as
// `viper-layout` `game.rs:2295` names it otherwise); SET_PED_CAN_RAGDOLL is 0xA95AB1D54ED7C88F there and in
// gta6master (`src/trainer_features.cpp:23`).
const SET_PED_CAN_RAGDOLL: u64 = super::nat::N::SET_PED_CAN_RAGDOLL.hash;
const GET_PLAYER_VEHICLE: u64 = 0x4696_A1E6_56B0_C1F5;
const VEHICLE_SEAT_OCCUPANT: u64 = 0x8F49_AC99_44BF_22DD;
const GET_VEHICLE_MAX_PASSENGERS: u64 = 0xEA19_D1F9_563A_A0E3;
pub(super) const SET_VEHICLE_ENGINE_ON: u64 = 0x3465_D187_49B3_05EB;
const IS_VEHICLE_ENGINE_ON: u64 = 0xD336_13CF_E552_CF8A;
const MODIFY_VEHICLE_TOP_SPEED: u64 = 0x8B35_3295_CA52_6C73;
// v0.4.0 fix: VIper's 0xAB0EAE71BC5183FC (`game.rs:2302`) is SKIP_TIME_IN_PLAYBACK_RECORDED_VEHICLE in the NativeDB;
// SET_VEHICLE_DIRT_LEVEL is 0x116EA2F58A73CB9F.
const SET_VEHICLE_DIRT_LEVEL: u64 = super::nat::N::SET_VEHICLE_DIRT_LEVEL.hash;
const GET_ENTITY_HEADING: u64 = 0x91D0_AAF8_3DCF_226A;
pub(super) const SET_ENTITY_HEADING: u64 = 0xBA3B_9AE4_30D4_63F9;
const SET_CURRENT_PED_WEAPON: u64 = 0xAB68_83F3_5209_6D4D;
const DROP_PED_WEAPON: u64 = 0x1ACC_EB7B_C3D6_19F5;

// VIper's trainer's numbers.
pub const FAST_RUN: f32 = 1.5;
pub const SLOW: f32 = 0.3;
const BOOST_SPEED: f32 = 50.0;
const POWER_PERCENT: f32 = 50.0;
/// VIper's `DamageType`s: bullet, fire, explosion, fall.
const DAMAGE: [u64; 4] = [4, 8, 7, 10];

/// No VIper trainer row is left permanently dimmed: the former gaps are ported in [`super::viper_port`].
pub fn dimmed(_id: &str) -> Option<&'static str> {
    None
}

/// One of VIper's rows that is done here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feat {
    Ammo,
    Stamina,
    FastRun,
    /// One of [`DAMAGE`].
    Proof(usize),
    NoRagdoll,
    VehicleGod,
    Power,
    Slow,
    Engine,
    Repair,
    Boost,
    Flip,
    Waypoint,
    /// A weapon by its item hash.
    Weapon(u32),
    /// The `[trainer] weapons` of `ghst-trainer.ini`.
    Loadout,
}

/// The toggles: what was asked, kept up while on.
const TOGGLES: usize = 11;
static ON: [AtomicBool; TOGGLES] = [const { AtomicBool::new(false) }; TOGGLES];
/// The update the toggles were last given to the title at.
static KEPT_AT: AtomicU64 = AtomicU64::new(0);
/// How many updates apart the toggles that are on are given again (a new ped after a death, another vehicle).
pub const KEEP_EVERY: u64 = 60;
/// The engine's state as last read (the menu's thread may not call a native).
static ENGINE_ON: AtomicBool = AtomicBool::new(false);

/// `ghst-trainer.ini`, for the loadout.
static CONFIG: OnceLock<Config> = OnceLock::new();

pub fn configure(config: Config) {
    super::viper_port::configure(&config);
    let _ = CONFIG.set(config);
}

pub fn config() -> &'static Config {
    CONFIG.get_or_init(Config::default)
}

/// A toggle's slot in [`ON`]; `None` for an action.
fn toggle(f: Feat) -> Option<usize> {
    Some(match f {
        Feat::Ammo => 0,
        Feat::Stamina => 1,
        Feat::FastRun => 2,
        Feat::Proof(i) => 3 + i.min(3),
        Feat::NoRagdoll => 7,
        Feat::VehicleGod => 8,
        Feat::Power => 9,
        Feat::Slow => 10,
        _ => return None,
    })
}

const KEPT: [Feat; TOGGLES] = [
    Feat::Ammo,
    Feat::Stamina,
    Feat::FastRun,
    Feat::Proof(0),
    Feat::Proof(1),
    Feat::Proof(2),
    Feat::Proof(3),
    Feat::NoRagdoll,
    Feat::VehicleGod,
    Feat::Power,
    Feat::Slow,
];

/// The feature of a menu row.
pub fn feat(id: &str) -> Option<Feat> {
    Some(match id {
        "player.ammo" => Feat::Ammo,
        "player.stamina" => Feat::Stamina,
        "player.fast_run" => Feat::FastRun,
        "player.proof_bullet" => Feat::Proof(0),
        "player.proof_fire" => Feat::Proof(1),
        "player.proof_explosion" => Feat::Proof(2),
        "player.proof_fall" => Feat::Proof(3),
        "player.no_ragdoll" => Feat::NoRagdoll,
        "vehicle.repair" => Feat::Repair,
        "vehicle.boost" => Feat::Boost,
        "vehicle.flip" => Feat::Flip,
        "vehicle.god" => Feat::VehicleGod,
        "vehicle.engine" => Feat::Engine,
        "vehicle.power" => Feat::Power,
        "world.waypoint" => Feat::Waypoint,
        "world.slow" => Feat::Slow,
        "weapons.loadout" => Feat::Loadout,
        id if id.starts_with(WEAPON_PREFIX) => Feat::Weapon(weapon_hash(id)?),
        _ => return None,
    })
}

/// What a feature needs found in this run.
#[derive(Debug, PartialEq, Eq)]
pub struct Need {
    pub natives: &'static [(&'static str, u64)],
    pub engine: &'static [Engine],
    pub sites: &'static [Site],
}

const N_PED: (&str, u64) = ("PLAYER_PED_ID", PLAYER_PED_ID);
const IN_VEHICLE: [(&str, u64); 4] = [
    N_PED,
    ("GET_PLAYER_VEHICLE", GET_PLAYER_VEHICLE),
    ("VEHICLE_SEAT_OCCUPANT", VEHICLE_SEAT_OCCUPANT),
    ("GET_VEHICLE_MAX_PASSENGERS", GET_VEHICLE_MAX_PASSENGERS),
];
const fn with(last: (&'static str, u64)) -> [(&'static str, u64); 5] {
    [
        IN_VEHICLE[0],
        IN_VEHICLE[1],
        IN_VEHICLE[2],
        IN_VEHICLE[3],
        last,
    ]
}
const VEHICLE_GOD: [(&str, u64); 5] = with(("SET_ENTITY_INVINCIBLE", SET_ENTITY_INVINCIBLE));
const VEHICLE_POWER: [(&str, u64); 5] =
    with(("MODIFY_VEHICLE_TOP_SPEED", MODIFY_VEHICLE_TOP_SPEED));
const VEHICLE_ENGINE: [(&str, u64); 6] = [
    IN_VEHICLE[0],
    IN_VEHICLE[1],
    IN_VEHICLE[2],
    IN_VEHICLE[3],
    ("SET_VEHICLE_ENGINE_ON", SET_VEHICLE_ENGINE_ON),
    ("IS_VEHICLE_ENGINE_ON", IS_VEHICLE_ENGINE_ON),
];

/// Where a feature is done: what it needs ([`Need`]).
pub fn route(f: Feat) -> Need {
    use Engine as E;
    const fn need(
        natives: &'static [(&'static str, u64)],
        engine: &'static [Engine],
        sites: &'static [Site],
    ) -> Need {
        Need {
            natives,
            engine,
            sites,
        }
    }
    const PED_SITE: &[Site] = &[Site::PlayerPed];
    match f {
        Feat::Ammo => need(
            &[],
            &[
                E::InventoryGet,
                E::InvSetInfiniteClip,
                E::InvSetInfiniteAmmo,
                E::PedComponent15,
            ],
            PED_SITE,
        ),
        Feat::Stamina => need(
            &[
                N_PED,
                ("GET_PED_CONFIG_FLAG", GET_PED_CONFIG_FLAG),
                ("SET_PED_CONFIG_FLAG", SET_PED_CONFIG_FLAG),
            ],
            &[],
            &[],
        ),
        Feat::FastRun => need(&[], &[E::PedComponent51], PED_SITE),
        Feat::Proof(_) => need(
            &[
                N_PED,
                (
                    "SET_PED_DAMAGE_TYPE_MULTIPLIER",
                    SET_PED_DAMAGE_TYPE_MULTIPLIER,
                ),
            ],
            &[],
            &[],
        ),
        Feat::NoRagdoll => need(
            &[N_PED, ("SET_PED_CAN_RAGDOLL", SET_PED_CAN_RAGDOLL)],
            &[],
            &[],
        ),
        Feat::VehicleGod => need(&VEHICLE_GOD, &[], &[]),
        Feat::Power => need(&VEHICLE_POWER, &[], &[]),
        Feat::Engine => need(&VEHICLE_ENGINE, &[], &[]),
        Feat::Repair => need(
            &[
                N_PED,
                ("GET_PLAYER_VEHICLE", GET_PLAYER_VEHICLE),
                ("SET_VEHICLE_DIRT_LEVEL", SET_VEHICLE_DIRT_LEVEL),
            ],
            &[E::PedComponent51, E::VehicleFromId, E::VehicleRequestFix],
            PED_SITE,
        ),
        Feat::Boost => need(
            &[],
            &[
                E::PedComponent51,
                E::VehicleFromId,
                E::PhysicsComponent,
                E::PhysicsSetVelocity,
            ],
            PED_SITE,
        ),
        Feat::Flip => need(
            &[
                N_PED,
                ("GET_PLAYER_VEHICLE", GET_PLAYER_VEHICLE),
                ("GET_ENTITY_HEADING", GET_ENTITY_HEADING),
                ("SET_ENTITY_HEADING", SET_ENTITY_HEADING),
            ],
            &[E::VehiclePlaceOnGround],
            PED_SITE,
        ),
        Feat::Waypoint => need(
            &[],
            &[
                E::WaypointMgr,
                E::HeightmapHeight,
                E::GroundZ,
                E::CollisionRequestAt,
                E::EntitySetPosition,
                E::PedComponent51,
                E::VehicleFromId,
            ],
            PED_SITE,
        ),
        Feat::Slow => need(&[], &[E::TimeScaleSet], &[]),
        Feat::Weapon(_) | Feat::Loadout => need(
            &[],
            &[
                E::ItemDefFind,
                E::ItemDefRegistry,
                E::InventoryGet,
                E::InvAddWeapon,
            ],
            PED_SITE,
        ),
    }
}

/// ViceMenu's natives for a row whose VIper way needs an engine site (0x000NULL/ViceHook `menu/menu.cpp`, MIT):
/// infinite ammo (:346), fast run (:360), slow motion (:371), boost (:199-204), flip (:192-197), repair (:182-190).
pub fn fallback(f: Feat) -> Option<&'static [N]> {
    const VEH: [N; 2] = [N::PLAYER_PED_ID, N::GET_VEHICLE_PED_IS_USING];
    Some(match f {
        Feat::Ammo => &[N::PLAYER_PED_ID, N::SET_PED_INFINITE_AMMO_CLIP],
        Feat::FastRun => &[N::PLAYER_PED_ID, N::SET_PED_MOVE_RATE_OVERRIDE],
        Feat::Slow => &[N::SET_TIME_SCALE],
        Feat::Boost => &[VEH[0], VEH[1], N::SET_VEHICLE_FORWARD_SPEED],
        Feat::Flip => &[
            VEH[0],
            VEH[1],
            N::GET_ENTITY_ROTATION,
            N::SET_ENTITY_ROTATION,
        ],
        Feat::Repair => &[
            VEH[0],
            VEH[1],
            N::SET_VEHICLE_FIXED,
            N::SET_VEHICLE_ENGINE_HEALTH,
            N::SET_VEHICLE_BODY_HEALTH,
            N::SET_VEHICLE_PETROL_TANK_HEALTH,
            N::SET_VEHICLE_DIRT_LEVEL,
        ],
        _ => return None,
    })
}

/// Whether this run does `f` by its ViceMenu natives (its VIper way is missing and they are found).
pub fn by_fallback(game: &Game, f: Feat) -> bool {
    viper_missing(game, f).is_some()
        && fallback(f).is_some_and(|list| super::more::missing_of(game, list).is_none())
}

/// Why a feature cannot be done in this run (a native or an engine site not found, and no fallback), if so.
pub fn missing(game: &Game, f: Feat) -> Option<String> {
    let why = viper_missing(game, f)?;
    if by_fallback(game, f) {
        None
    } else {
        Some(why)
    }
}

fn viper_missing(game: &Game, f: Feat) -> Option<String> {
    let need = route(f);
    if let Some((name, _)) = need
        .natives
        .iter()
        .find(|(_, hash)| game.natives.find(*hash).is_none())
    {
        return Some(format!(
            "Not in this executable: the title's native {name} was not found."
        ));
    }
    if let Some(site) = game.engine.first_missing(need.engine) {
        return Some(format!(
            "Not in this executable: VIper's engine site {site} was not found (VIper's sites are for the 1.0.2.1 build; see ghst-trainer.log)."
        ));
    }
    (!game.sites.has(need.sites))
        .then(|| "Not in this executable: the title's code for it was not found.".to_owned())
}

/// The menu's value of a feature's row.
pub fn value(f: Feat) -> Value {
    match (f, toggle(f)) {
        (Feat::Engine, _) => Value::Bool(ENGINE_ON.load(Ordering::Relaxed)),
        (_, Some(i)) => Value::Bool(ON[i].load(Ordering::Relaxed)),
        _ => Value::None,
    }
}

/// Records what the menu asked of a toggle (`None` for an action); then the request is queued.
pub fn ask(f: Feat, value: Value) -> Result<bool, String> {
    match (toggle(f), f, value) {
        (Some(i), _, Value::Bool(on)) => {
            ON[i].store(on, Ordering::Relaxed);
            Ok(on)
        }
        (None, Feat::Engine, Value::Bool(on)) => {
            ENGINE_ON.store(on, Ordering::Relaxed);
            Ok(on)
        }
        (None, _, _) => Ok(true),
        (Some(_), _, other) => Err(format!("a toggle takes on or off, not {other:?}")),
    }
}

/// Whether a toggle that is on is due to be given again.
pub fn keep_due(frame: u64) -> bool {
    frame >= KEPT_AT.load(Ordering::Relaxed) + KEEP_EVERY
        && ON.iter().any(|on| on.load(Ordering::Relaxed))
}

fn f32_slot(v: f32) -> u64 {
    u64::from(v.to_bits())
}

/// Whether `request` is the teleport to the waypoint (its failures are shown on the menu).
pub(super) fn is_waypoint(request: &super::Request) -> bool {
    matches!(request, super::Request::Viper(Feat::Waypoint, _))
}

impl Game {
    /// The address of an engine site.
    pub(super) fn eng(&self, site: Engine) -> Result<usize, String> {
        self.engine
            .get(site)
            .map(|rva| self.base + rva)
            .ok_or_else(|| format!("{} not found", eng::ENGINE_SITES[site as usize].viper))
    }

    /// PLAYER_PED_ID's handle.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn me(&self) -> Result<[u64; 2], String> {
        // SAFETY: forwarded; it takes nothing.
        let me = unsafe { self.native(PLAYER_PED_ID, &[]) }?;
        if me[0] == 0 && me[1] == 0 {
            return Err("there is no player".into());
        }
        Ok([me[0], me[1]])
    }

    /// The handle of the vehicle the player is in (GET_PLAYER_VEHICLE, checked against its seats).
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn my_vehicle(&self) -> Result<[u64; 2], String> {
        // SAFETY: forwarded; the shapes of VIper's commands.
        unsafe {
            let me = self.me()?;
            let v = self.native(GET_PLAYER_VEHICLE, &[])?;
            let veh = [v[0], v[1]];
            if veh == [0, 0] {
                return Err("you're not in a vehicle".into());
            }
            let passengers =
                self.native(GET_VEHICLE_MAX_PASSENGERS, &[veh[0], veh[1]])?[0] as u32 as i32;
            for seat in -1..passengers.clamp(0, 16) {
                let who =
                    self.native(VEHICLE_SEAT_OCCUPANT, &[veh[0], veh[1], seat as u32 as u64])?;
                if [who[0], who[1]] == me {
                    return Ok(veh);
                }
            }
            Err("you're not in a vehicle".into())
        }
    }

    /// The `CVehicle` the player's ped is in (VIper's `ped_vehicle`, its first way).
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn my_vehicle_ptr(&self) -> Result<usize, String> {
        let ped = self.ped().ok_or("there is no player")?;
        let id = read_u32(ped + eng::ENTITY_ID).ok_or("the player's id does not read")?;
        // SAFETY: the title's functions at sites checked by their bytes, with what they take.
        unsafe {
            let comp: unsafe extern "win64" fn(u32) -> usize =
                std::mem::transmute(self.eng(Engine::PedComponent51)?);
            let veh_of: unsafe extern "win64" fn(u32) -> usize =
                std::mem::transmute(self.eng(Engine::VehicleFromId)?);
            let c = comp(id);
            let info = if c == 0 {
                0
            } else {
                mem::read_u64(c + eng::PED_VEHICLE_INFO).unwrap_or(0) as usize
            };
            if info == 0 {
                return Err("you're not in a vehicle".into());
            }
            let flags = mem::read_vec(info + eng::VEHICLE_INFO_FLAGS, 1)
                .ok_or("the vehicle info does not read")?[0];
            if flags & eng::IN_VEHICLE == 0 {
                return Err("you're not in a vehicle".into());
            }
            let vid = read_u32(info + eng::VEHICLE_INFO_VEHICLE_ID)
                .ok_or("the vehicle info does not read")?;
            match veh_of(vid) {
                0 => Err("the vehicle is gone".into()),
                v => Ok(v),
            }
        }
    }

    /// Does a feature (`on` for a toggle), as VIper's runtime does it.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn viper(&self, f: Feat, on: bool) -> Result<String, String> {
        if let Some(why) = missing(self, f) {
            return Err(why);
        }
        if by_fallback(self, f) {
            // SAFETY: forwarded from this function's contract.
            return unsafe { self.viper_fallback(f, on) };
        }
        let state = if on { "on" } else { "off" };
        // SAFETY: on the title's thread (this function's contract); each call is a native with VIper's argument
        // shape, or a title function at a site checked by its bytes, with VIper's arguments.
        unsafe {
            match f {
                Feat::Ammo => {
                    let ped = self.ped().ok_or("there is no player")?;
                    let id =
                        read_u32(ped + eng::ENTITY_ID).ok_or("the player's id does not read")?;
                    let get: unsafe extern "win64" fn(u32) -> usize =
                        std::mem::transmute(self.eng(Engine::InventoryGet)?);
                    let inventory = get(id);
                    if inventory == 0 {
                        return Err("the player has no inventory".into());
                    }
                    let set: unsafe extern "win64" fn(usize, u8) =
                        std::mem::transmute(self.eng(Engine::InvSetInfiniteClip)?);
                    set(inventory + inv::QUERY, u8::from(on));
                    let set: unsafe extern "win64" fn(usize, u8) =
                        std::mem::transmute(self.eng(Engine::InvSetInfiniteAmmo)?);
                    set(inventory + inv::QUERY, u8::from(on));
                    let comp: unsafe extern "win64" fn(usize) -> usize =
                        std::mem::transmute(self.eng(Engine::PedComponent15)?);
                    let c = comp(ped);
                    if c != 0 {
                        let at = c + eng::COMP15_FLAGS;
                        if let Some(flags) = read_u32(at) {
                            let flags = if on {
                                flags | eng::COMP15_INFINITE_CLIP
                            } else {
                                flags & !eng::COMP15_INFINITE_CLIP
                            };
                            mem::write(at, &flags.to_le_bytes());
                        }
                    }
                    Ok(format!("infinite ammo {state}"))
                }
                Feat::Stamina => {
                    let me = self.me()?;
                    let flag = u64::from(eng::CONFIG_FLAG_INFINITE_STAMINA);
                    self.native(SET_PED_CONFIG_FLAG, &[me[0], me[1], flag, u64::from(on)])?;
                    let now =
                        self.native(GET_PED_CONFIG_FLAG, &[me[0], me[1], flag])?[0] & 0xFF != 0;
                    if now == on {
                        Ok(format!("infinite stamina {state}"))
                    } else {
                        Err("the game refused the stamina flag".into())
                    }
                }
                Feat::FastRun => {
                    let ped = self.ped().ok_or("there is no player")?;
                    let id =
                        read_u32(ped + eng::ENTITY_ID).ok_or("the player's id does not read")?;
                    let comp: unsafe extern "win64" fn(u32) -> usize =
                        std::mem::transmute(self.eng(Engine::PedComponent51)?);
                    let c = comp(id);
                    if c == 0 {
                        return Err("the player has no player state".into());
                    }
                    let mult = if on { FAST_RUN } else { 1.0 };
                    if !mem::write(
                        c + eng::RUN_MULTIPLIER,
                        &mult.clamp(0.0, eng::RUN_MULTIPLIER_MAX).to_le_bytes(),
                    ) {
                        return Err("the run multiplier could not be written".into());
                    }
                    Ok(format!("fast run {state} (x{mult})"))
                }
                Feat::Proof(i) => {
                    let me = self.me()?;
                    let kind = DAMAGE[i.min(3)];
                    self.native(
                        SET_PED_DAMAGE_TYPE_MULTIPLIER,
                        &[me[0], me[1], kind, f32_slot(if on { 0.0 } else { 1.0 })],
                    )?;
                    Ok(format!("damage type {kind} proof {state}"))
                }
                Feat::NoRagdoll => {
                    let me = self.me()?;
                    self.native(SET_PED_CAN_RAGDOLL, &[me[0], me[1], u64::from(!on)])?;
                    Ok(format!("no ragdoll {state}"))
                }
                Feat::VehicleGod => {
                    let veh = self.my_vehicle()?;
                    self.native(SET_ENTITY_INVINCIBLE, &[veh[0], veh[1], u64::from(on)])?;
                    Ok(format!("vehicle invincible {state}"))
                }
                Feat::Power => {
                    let veh = self.my_vehicle()?;
                    self.native(
                        MODIFY_VEHICLE_TOP_SPEED,
                        &[
                            veh[0],
                            veh[1],
                            f32_slot(if on { POWER_PERCENT } else { 0.0 }),
                        ],
                    )?;
                    Ok(format!("more power {state}"))
                }
                Feat::Engine => {
                    let veh = self.my_vehicle()?;
                    // Instantly; a stopped engine stays off (VIper's trainer).
                    self.native(
                        SET_VEHICLE_ENGINE_ON,
                        &[veh[0], veh[1], u64::from(on), 1, u64::from(!on)],
                    )?;
                    let now = self.native(IS_VEHICLE_ENGINE_ON, &[veh[0], veh[1]])?[0] & 0xFF != 0;
                    ENGINE_ON.store(now, Ordering::Relaxed);
                    Ok(format!(
                        "engine asked {state}, now {}",
                        if now { "on" } else { "off" }
                    ))
                }
                Feat::Repair => {
                    let veh = self.my_vehicle_ptr()?;
                    let fix: unsafe extern "win64" fn(usize) =
                        std::mem::transmute(self.eng(Engine::VehicleRequestFix)?);
                    fix(veh);
                    let h = self.native(GET_PLAYER_VEHICLE, &[])?;
                    if h[0] != 0 || h[1] != 0 {
                        self.native(SET_VEHICLE_DIRT_LEVEL, &[h[0], h[1], f32_slot(0.0)])?;
                    }
                    Ok("vehicle repaired and cleaned (the repair shows next frame)".into())
                }
                Feat::Flip => {
                    let h = self.my_vehicle()?;
                    let heading = self.native(GET_ENTITY_HEADING, &[h[0], h[1]])?;
                    let heading = f32::from_bits(heading[0] as u32);
                    if !heading.is_finite() {
                        return Err("the vehicle's heading is not a number".into());
                    }
                    self.native(SET_ENTITY_HEADING, &[h[0], h[1], f32_slot(heading)])?;
                    self.place_on_ground(self.my_vehicle_ptr()?)?;
                    Ok(format!("vehicle flipped upright (heading {heading:.1})"))
                }
                Feat::Boost => {
                    let veh = self.my_vehicle_ptr()?;
                    let id =
                        read_u32(veh + eng::ENTITY_ID).ok_or("the vehicle's id does not read")?;
                    let phys: unsafe extern "win64" fn(u32) -> usize =
                        std::mem::transmute(self.eng(Engine::PhysicsComponent)?);
                    let p = phys(id);
                    if p == 0 {
                        return Err("the vehicle has no physics".into());
                    }
                    let f = mem::read_vec(veh + eng::ENTITY_FORWARD, 12)
                        .ok_or("the vehicle's axes do not read")?;
                    let axis =
                        |i: usize| f32::from_le_bytes(f[i * 4..i * 4 + 4].try_into().unwrap());
                    #[repr(C, align(16))]
                    struct Float4([f32; 4]);
                    let v = Float4([
                        axis(0) * BOOST_SPEED,
                        axis(1) * BOOST_SPEED,
                        axis(2) * BOOST_SPEED,
                        0.0,
                    ]);
                    if !v.0.iter().all(|c| c.is_finite()) {
                        return Err("the vehicle's axes are not numbers".into());
                    }
                    let set: unsafe extern "win64" fn(usize, *const Float4) =
                        std::mem::transmute(self.eng(Engine::PhysicsSetVelocity)?);
                    set(p, &v);
                    Ok(format!("boost to {BOOST_SPEED} m/s"))
                }
                Feat::Waypoint => self.teleport_to_waypoint(super::FRAMES.load(Ordering::Relaxed)),
                Feat::Slow => {
                    let at = self.eng(Engine::TimeScaleSet)?;
                    let code =
                        mem::read_vec(at, 16).ok_or("the time scale function does not read")?;
                    let (d, end) = eng::TIME_WARP_BLOCKED_DISP;
                    let blocked = (at + end).wrapping_add_signed(i32::from_le_bytes(
                        code[d..d + 4].try_into().unwrap(),
                    ) as isize);
                    if mem::read_vec(blocked, 1).is_none_or(|b| b[0] != 0) {
                        return Err(
                            "the game owns the time scale now (a cutscene or an ability)".into(),
                        );
                    }
                    let set: unsafe extern "win64" fn(f32) = std::mem::transmute(at);
                    set(if on { SLOW } else { 1.0 }.clamp(0.05, 1.0));
                    Ok(format!("slow motion {state}"))
                }
                Feat::Weapon(hash) => self.give_weapon(hash, config().ammo),
                Feat::Loadout => {
                    let c = config();
                    let lines: Vec<String> = c
                        .weapons
                        .iter()
                        .map(|&h| {
                            self.give_weapon(h, c.ammo)
                                .unwrap_or_else(|why| format!("{h:#010x}: {why}"))
                        })
                        .collect();
                    Ok(format!("loadout: {}", lines.join("; ")))
                }
            }
        }
    }

    /// A VIper row done by ViceMenu's natives ([`fallback`]), when its engine site was not found.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn viper_fallback(&self, f: Feat, on: bool) -> Result<String, String> {
        let state = if on { "on" } else { "off" };
        // SAFETY: natives found by hash, with their NativeDB slots.
        unsafe {
            let me = self.me()?;
            let vehicle = || -> Result<[u64; 2], String> {
                let v = self.call(N::GET_VEHICLE_PED_IS_USING, &[me[0], me[1], 0])?;
                if [v[0], v[1]] == [0, 0] {
                    Err("you're not in a vehicle".into())
                } else {
                    Ok([v[0], v[1]])
                }
            };
            match f {
                Feat::Ammo => {
                    self.call(
                        N::SET_PED_INFINITE_AMMO_CLIP,
                        &[me[0], me[1], u64::from(on)],
                    )?;
                    Ok(format!(
                        "infinite ammo {state} (natives: VIper's engine site was not found)"
                    ))
                }
                Feat::FastRun => {
                    super::more::FAST_RUN_HELD.store(on, Ordering::Relaxed);
                    self.call(
                        N::SET_PED_MOVE_RATE_OVERRIDE,
                        &[me[0], me[1], fl(if on { FAST_RUN } else { 1.0 })],
                    )?;
                    Ok(format!("fast run {state} (natives)"))
                }
                Feat::Slow => {
                    super::more::SLOW_HELD.store(on, Ordering::Relaxed);
                    self.call(N::SET_TIME_SCALE, &[fl(if on { SLOW } else { 1.0 })])?;
                    Ok(format!("slow motion {state} (natives)"))
                }
                Feat::Boost => {
                    let v = vehicle()?;
                    self.call(
                        N::SET_VEHICLE_FORWARD_SPEED,
                        &[v[0], v[1], fl(BOOST_SPEED), 0],
                    )?;
                    Ok(format!("boost to {BOOST_SPEED} m/s (natives)"))
                }
                Feat::Flip => {
                    let v = vehicle()?;
                    let r = out_v3(&self.call(N::GET_ENTITY_ROTATION, &[v[0], v[1], 2])?);
                    if !r[2].is_finite() {
                        return Err("the vehicle's rotation is not a number".into());
                    }
                    let up = v3([0.0, 0.0, r[2]]);
                    self.call(N::SET_ENTITY_ROTATION, &[v[0], v[1], up[0], up[1], 2, 1])?;
                    Ok(format!(
                        "vehicle flipped upright (heading {:.1}, natives)",
                        r[2]
                    ))
                }
                Feat::Repair => {
                    self.repair_natives(vehicle()?)?;
                    Ok("vehicle repaired and cleaned (natives)".into())
                }
                _ => Err("no fallback".into()),
            }
        }
    }

    /// Gives the player a weapon item with `ammo` rounds, as pickups do (VIper's `add_weapon_item`).
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn give_weapon(&self, hash: u32, ammo: u32) -> Result<String, String> {
        let ped = self.ped().ok_or("there is no player")?;
        // SAFETY: the title's functions at sites checked by their bytes, with VIper's arguments.
        unsafe {
            let registry = mem::read_u64(self.eng(Engine::ItemDefRegistry)?).unwrap_or(0) as usize;
            if registry == 0 {
                return Err("the item registry is not loaded".into());
            }
            let find: unsafe extern "win64" fn(usize, u32) -> usize =
                std::mem::transmute(self.eng(Engine::ItemDefFind)?);
            let rec = find(registry, hash);
            if rec == 0 || read_u32(rec + eng::ITEMDEF_REC_TYPE) != Some(eng::ITEM_TYPE_WEAPON) {
                return Err(format!("the game has no weapon {hash:#010x}"));
            }
            let id = read_u32(ped + eng::ENTITY_ID).ok_or("the player's id does not read")?;
            let get: unsafe extern "win64" fn(u32) -> usize =
                std::mem::transmute(self.eng(Engine::InventoryGet)?);
            let inventory = get(id);
            if inventory == 0 {
                return Err("the player has no inventory".into());
            }
            #[repr(C, align(16))]
            struct Request([u8; inv::GIVE_REQ_SIZE]);
            #[repr(C, align(16))]
            struct Callback([u8; inv::CALLBACK_SIZE]);
            let mut req = Request([0; inv::GIVE_REQ_SIZE]);
            let mut put = |at: usize, v: u32| req.0[at..at + 4].copy_from_slice(&v.to_le_bytes());
            put(inv::GIVE_WEAPON_HASH, hash);
            put(inv::GIVE_REASON, inv::REASON_PICKUP);
            put(inv::GIVE_AMMO, ammo.min(i32::MAX as u32));
            put(inv::GIVE_SLOT_HINT, inv::SLOT_NONE);
            let mut cb = Callback([0; inv::CALLBACK_SIZE]);
            let mut txn = 0u32;
            let add: unsafe extern "win64" fn(usize, *mut u32, *const u8, *const u8) =
                std::mem::transmute(self.eng(Engine::InvAddWeapon)?);
            add(
                inventory + inv::QUERY,
                &mut txn,
                req.0.as_ptr(),
                cb.0.as_mut_ptr(),
            );
            if txn == 0 {
                return Err(format!(
                    "the inventory did not take {hash:#010x} (already carried, or no slot)"
                ));
            }
            let given = format!("weapon {hash:#010x} with {ammo} rounds");
            if leonida_menu::config::weapon_pickups() {
                return self.drop_as_pickup(hash, given);
            }
            Ok(given)
        }
    }

    /// Draws `hash` and drops it, so it becomes a pickup at the player's feet.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call, after the weapon was added to the inventory.
    unsafe fn drop_as_pickup(&self, hash: u32, given: String) -> Result<String, String> {
        // SAFETY: forwarded from this function's contract.
        let me = unsafe { self.native(PLAYER_PED_ID, &[]) }?;
        if me[0] == 0 && me[1] == 0 {
            return Err(format!(
                "{given}, but it was not dropped: there is no player"
            ));
        }
        unsafe {
            self.native(
                SET_CURRENT_PED_WEAPON,
                &[me[0], me[1], u64::from(hash), 1, 0, 0, 0, 0],
            )
        }
        .map_err(|why| format!("{given}, but it was not equipped to drop ({why})"))?;
        unsafe { self.native(DROP_PED_WEAPON, &[me[0], me[1], 0, 0]) }
            .map_err(|why| format!("{given}, but it was not dropped ({why})"))?;
        Ok(format!("{given}; dropped as a pickup at your feet"))
    }

    /// Gives again the toggles that are on (a new ped after a death or a switch, another vehicle).
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn keep_up(&self, frame: u64) {
        KEPT_AT.store(frame, Ordering::Relaxed);
        for (i, f) in KEPT.iter().enumerate() {
            // Slow motion is given once; the rest may be undone by the game.
            if *f == Feat::Slow || !ON[i].load(Ordering::Relaxed) || missing(self, *f).is_some() {
                continue;
            }
            // SAFETY: forwarded from this function's contract. Failures (no vehicle now) are expected; not logged.
            let _ = unsafe { self.viper(*f, true) };
        }
    }
}

/// The rows and where each goes in this run, for the log.
pub fn report(game: &Game) -> Vec<String> {
    let rows: [(&str, Feat); 17] = [
        ("player.ammo", Feat::Ammo),
        ("player.stamina", Feat::Stamina),
        ("player.fast_run", Feat::FastRun),
        ("player.proof_bullet", Feat::Proof(0)),
        ("player.proof_fire", Feat::Proof(1)),
        ("player.proof_explosion", Feat::Proof(2)),
        ("player.proof_fall", Feat::Proof(3)),
        ("player.no_ragdoll", Feat::NoRagdoll),
        ("vehicle.repair", Feat::Repair),
        ("vehicle.boost", Feat::Boost),
        ("vehicle.god", Feat::VehicleGod),
        ("vehicle.engine", Feat::Engine),
        ("vehicle.power", Feat::Power),
        ("world.waypoint", Feat::Waypoint),
        ("world.slow", Feat::Slow),
        ("weapons.loadout", Feat::Loadout),
        ("weapon.*", Feat::Weapon(0)),
    ];
    let mut out: Vec<String> = rows
        .iter()
        .map(|(id, f)| match missing(game, *f) {
            None if by_fallback(game, *f) => {
                format!("{id}: on (ViceMenu natives: VIper's engine site was not found)")
            }
            None => {
                let r = route(*f);
                let how = match (r.natives.is_empty(), r.engine.is_empty()) {
                    (false, true) => "natives",
                    (true, false) => "engine sites",
                    _ => "natives and engine sites",
                };
                format!("{id}: on ({how})")
            }
            Some(why) => format!("{id}: DIMMED: {why}"),
        })
        .collect();
    for id in [
        "player.relationship",
        "player.criminal",
        "world.clear_area",
        "world.companion",
        "world.prop",
        "world.look",
        "world.skip_mission",
        "world.skip_checkpoint",
        "world.skip_cutscene",
    ] {
        let extra = super::viper_port::feat(id).unwrap();
        out.push(match super::viper_port::missing(game, extra) {
            None => format!("{id}: on (VIper port)"),
            Some(why) => format!("{id}: DIMMED: {why}"),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_viper_row_is_routed_or_dimmed() {
        let rows = [
            "player.ammo",
            "player.stamina",
            "player.fast_run",
            "player.proof_bullet",
            "player.proof_fire",
            "player.proof_explosion",
            "player.proof_fall",
            "player.no_ragdoll",
            "vehicle.repair",
            "vehicle.boost",
            "vehicle.god",
            "vehicle.engine",
            "vehicle.power",
            "world.waypoint",
            "world.slow",
            "weapons.loadout",
            "weapon.5dd5e66d",
        ];
        for id in rows {
            assert!(feat(id).is_some(), "{id}");
            assert!(dimmed(id).is_none(), "{id}");
        }
        for id in [
            "player.relationship",
            "player.criminal",
            "world.clear_area",
            "world.companion",
            "world.prop",
            "world.look",
            "world.skip_mission",
            "world.skip_checkpoint",
            "world.skip_cutscene",
        ] {
            assert!(feat(id).is_none(), "{id} is routed by viper_port, not Feat");
            assert!(super::super::viper_port::feat(id).is_some(), "{id}");
            assert!(dimmed(id).is_none(), "{id}");
        }
        assert_eq!(feat("weapon.5dd5e66d"), Some(Feat::Weapon(0x5DD5_E66D)));
        assert_eq!(feat("weapon.zz"), None);
    }

    #[test]
    fn toggles_have_their_own_slots_and_actions_none() {
        let mut seen = [false; TOGGLES];
        for (i, f) in KEPT.iter().enumerate() {
            assert_eq!(toggle(*f), Some(i));
            seen[i] = true;
        }
        assert!(seen.iter().all(|s| *s));
        for f in [
            Feat::Engine,
            Feat::Repair,
            Feat::Boost,
            Feat::Flip,
            Feat::Waypoint,
            Feat::Weapon(1),
            Feat::Loadout,
        ] {
            assert_eq!(toggle(f), None, "{f:?}");
        }
    }

    #[test]
    fn natives_and_engine_sites_are_where_viper_does_them() {
        // Portable rows need no engine site; the rest name VIper's.
        for f in [
            Feat::Stamina,
            Feat::Proof(0),
            Feat::NoRagdoll,
            Feat::VehicleGod,
            Feat::Power,
            Feat::Engine,
        ] {
            assert!(route(f).engine.is_empty(), "{f:?}");
        }
        assert_eq!(route(Feat::Slow).engine, &[Engine::TimeScaleSet]);
        assert!(
            route(Feat::Repair)
                .engine
                .contains(&Engine::VehicleRequestFix)
        );
        // The waypoint waits for the ground: the probe and the collision request, and moves through the entity's setter.
        for e in [
            Engine::WaypointMgr,
            Engine::GroundZ,
            Engine::CollisionRequestAt,
            Engine::EntitySetPosition,
        ] {
            assert!(route(Feat::Waypoint).engine.contains(&e), "{e:?}");
        }
        assert_eq!(route(Feat::Engine).natives.len(), 6);
    }

    #[test]
    fn asking_a_toggle_records_it() {
        assert_eq!(ask(Feat::Proof(2), Value::Bool(true)), Ok(true));
        assert_eq!(value(Feat::Proof(2)), Value::Bool(true));
        assert_eq!(ask(Feat::Proof(2), Value::Bool(false)), Ok(false));
        assert_eq!(value(Feat::Proof(2)), Value::Bool(false));
        assert!(ask(Feat::Ammo, Value::Number(1.0)).is_err());
        assert_eq!(ask(Feat::Repair, Value::None), Ok(true));
        assert_eq!(value(Feat::Repair), Value::None);
    }
}
