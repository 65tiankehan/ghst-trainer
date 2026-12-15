//! The v0.4.0 rows done with the game's natives (each one checked in the NativeDB, [`super::nat`]), and the fixes
//! of v0.3.1's Heal and wanted-level rows. A row whose natives this run did not find is dimmed with the native's
//! name as the reason, and listed in `ghst-trainer.log` at start.
//!
//! Most of the ways are ViceMenu's (0x000NULL/ViceHook, MIT, `menu/menu.cpp`; lines cited per row): the natives,
//! their arguments and how often a held state is given again (every frame, or every 500 ms). Nitrous and the
//! attribute ranks are gta6master's (oakboat/gta6master, MIT). The code here is GHST's own.
//!
//! The menu's thread only records and queues ([`ask`]); everything that calls the game runs on its thread.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::Instant;

use leonida_menu::knobs;
use leonida_menu::model::Value;
use leonida_menu::tree::{ATTRIBUTE_LABELS, GRAVITY_LABELS, LEVEL_LABELS, WEAPON_SETS};

use super::nat::{self, N, f, out_f, out_i, out_v3, v3};
use super::{Game, joaat, population};
use crate::log::line as log;

/// An entity reference: two slots.
type H = [u64; 2];

/// One v0.4.0 row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum M {
    // Player (held toggles).
    Invisible,
    PoliceIgnore,
    EveryoneIgnore,
    SuperJump,
    Noclip,
    Freeze,
    Breath,
    Explosive,
    OneShot,
    Vitals,
    WeaponSet(usize),
    // Vehicle.
    FixTyres,
    Tyres,
    AutoRepair,
    VehInvisible,
    Seatbelt,
    DoorsOpen,
    DoorsShut,
    Lock,
    Unlock,
    Lights,
    WindowsDown,
    WindowsUp,
    Jump,
    Stop,
    Power,
    SpeedLimit,
    Dirt,
    EnterNearest,
    Explode,
    Nos,
    NosStrength,
    Juggernaut,
    JuggernautStrength,
    Nitrous,
    /// Trainer-spawned vehicles come out clean (default on).
    SpawnClean,
    RemoveTracker,
    Register,
    // Teleport.
    Forward50,
    Up10,
    Down10,
    GoOther,
    BringOther,
    Save(usize),
    Load(usize),
    // World.
    Sunrise,
    /// World > Traffic level (v0.5.5): Low, Medium or High.
    Traffic,
    /// World > Pedestrian level (v0.5.5): Low, Medium or High.
    Peds,
    /// World > Traffic (v0.5.5): on by default; off means no traffic.
    TrafficOn,
    /// World > Pedestrians (v0.5.5): on by default; off means no random people.
    PedsOn,
    NoCops,
    NoTrains,
    NoBoats,
    PedsFlee,
    Gravity,
    Rain,
    Wind,
    ClearEffects,
    StopShake,
    NextRadio,
    // Info page.
    Info(usize),
    // Player > Attributes: character (0 Lucia, 1 Jason), attribute.
    Attribute(usize, usize),
}

/// Customize rows no native of this game's table can do: shown dimmed, with why.
pub const NO_NATIVE: &str = "Dimmed: no verified way to do this in this game yet.";

/// Why a Customize row is dimmed, if it is: no native in this game, or a native not yet verified.
pub fn no_native_why(_id: &str) -> Option<&'static str> {
    // v0.5.5: no Customize row is dimmed any more; each goes to the kit module's best available method.
    None
}

/// Whether `id` is a Customize row with no native (or none verified).
pub fn no_native(id: &str) -> bool {
    no_native_why(id).is_some()
}

pub fn feat(id: &str) -> Option<M> {
    if let Some(i) = WEAPON_SETS.iter().position(|(row, _, _)| *row == id) {
        return Some(M::WeaponSet(i));
    }
    if let Some(rest) = id.strip_prefix("attr.") {
        let (c, a) = rest.split_once('.')?;
        let (c, a) = (c.parse::<usize>().ok()?, a.parse::<usize>().ok()?);
        return (c < 2 && a < ATTRIBUTE_LABELS.len()).then_some(M::Attribute(c, a));
    }
    Some(match id {
        "more.invisible" => M::Invisible,
        "more.police_ignore" => M::PoliceIgnore,
        "more.everyone_ignore" => M::EveryoneIgnore,
        "more.super_jump" => M::SuperJump,
        "more.noclip" => M::Noclip,
        "more.freeze" => M::Freeze,
        "more.breath" => M::Breath,
        "more.explosive" => M::Explosive,
        "more.one_shot" => M::OneShot,
        "more.armour" => M::Vitals,
        "more.veh_fix_tyres" => M::FixTyres,
        "more.veh_tyres" => M::Tyres,
        "more.veh_autorepair" => M::AutoRepair,
        "more.veh_invisible" => M::VehInvisible,
        "more.veh_seatbelt" => M::Seatbelt,
        "more.veh_doors_open" => M::DoorsOpen,
        "more.veh_doors_shut" => M::DoorsShut,
        "more.veh_lock" => M::Lock,
        "more.veh_unlock" => M::Unlock,
        "more.veh_lights" => M::Lights,
        "more.veh_windows_down" => M::WindowsDown,
        "more.veh_windows_up" => M::WindowsUp,
        "more.veh_jump" => M::Jump,
        "more.veh_stop" => M::Stop,
        "more.veh_power" => M::Power,
        "more.veh_speed_limit" => M::SpeedLimit,
        "more.veh_dirt" => M::Dirt,
        "more.veh_enter_nearest" => M::EnterNearest,
        "more.veh_explode" => M::Explode,
        "more.nos" => M::Nos,
        "more.nos_strength" => M::NosStrength,
        "more.juggernaut" => M::Juggernaut,
        "more.juggernaut_strength" => M::JuggernautStrength,
        "more.nitrous" => M::Nitrous,
        "more.veh_spawn_clean" => M::SpawnClean,
        "more.veh_remove_tracker" => M::RemoveTracker,
        "more.veh_register" => M::Register,
        "more.tp_fwd50" => M::Forward50,
        "more.tp_up" => M::Up10,
        "more.tp_down" => M::Down10,
        "more.tp_other" => M::GoOther,
        "more.bring_other" => M::BringOther,
        "more.tp_save2" => M::Save(0),
        "more.tp_load2" => M::Load(0),
        "more.tp_save3" => M::Save(1),
        "more.tp_load3" => M::Load(1),
        "more.sunrise" => M::Sunrise,
        "more.traffic_level" => M::Traffic,
        "more.peds_level" => M::Peds,
        "more.traffic_on" => M::TrafficOn,
        "more.peds_on" => M::PedsOn,
        "more.no_cops" => M::NoCops,
        "more.no_trains" => M::NoTrains,
        "more.no_boats" => M::NoBoats,
        "more.peds_flee" => M::PedsFlee,
        "more.gravity" => M::Gravity,
        "more.rain" => M::Rain,
        "more.wind" => M::Wind,
        "more.clear_effects" => M::ClearEffects,
        "more.stop_shake" => M::StopShake,
        "more.next_radio" => M::NextRadio,
        "info.position" => M::Info(0),
        "info.speed" => M::Info(1),
        "info.health" => M::Info(2),
        "info.wanted" => M::Info(3),
        "info.fps" => M::Info(4),
        _ => return None,
    })
}

const PED: N = N::PLAYER_PED_ID;
/// What a clean calls ([`Game::clean_vehicle`]), besides finding the vehicle.
const CLEAN: [N; 9] = [
    N::IS_VEHICLE_STOLEN,
    N::IS_VEHICLE_SPRAYABLE,
    N::GET_VEHICLE_DOOR_LOCK_STATUS,
    N::VEHICLE_PART_IN,
    N::SET_VEHICLE_IS_STOLEN,
    N::SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER,
    N::SET_VEHICLE_DOORS_LOCKED,
    N::VEHICLE_PART_REMOVE,
    N::GET_CLOSEST_VEHICLE,
];
/// What Register vehicle calls besides the clean (v0.5.1).
const REGISTER: [N; 4] = [
    N::DECOR_SET_BOOL,
    N::DECOR_GET_BOOL,
    N::DECOR_EXIST_ON,
    N::VEHICLE_LEGIT_FLAG,
];
const VEH: [N; 2] = [N::PLAYER_PED_ID, N::GET_VEHICLE_PED_IS_USING];
const PLACE: [N; 4] = [
    N::PLAYER_PED_ID,
    N::GET_VEHICLE_PED_IS_USING,
    N::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS,
    N::SET_ENTITY_COORDS,
];

/// The natives a row calls.
pub fn natives(m: M) -> Vec<N> {
    let v = |more: &[N]| VEH.iter().chain(more).copied().collect::<Vec<_>>();
    let p = |more: &[N]| {
        std::iter::once(PED)
            .chain(more.iter().copied())
            .collect::<Vec<_>>()
    };
    match m {
        M::Invisible => p(&[N::SET_ENTITY_VISIBLE]),
        M::PoliceIgnore => p(&[N::SET_POLICE_IGNORE_PLAYER]),
        M::EveryoneIgnore => p(&[N::SET_EVERYONE_IGNORE_PLAYER]),
        M::SuperJump => p(&[
            N::IS_PED_JUMPING,
            N::GET_ENTITY_FORWARD_VECTOR,
            N::SET_ENTITY_VELOCITY,
        ]),
        M::Noclip => v(&[
            N::FREEZE_ENTITY_POSITION,
            N::SET_ENTITY_COLLISION,
            N::GET_ENTITY_COORDS,
            N::GET_GAMEPLAY_CAM_COORD,
            N::GET_FRAME_TIME,
            N::SET_ENTITY_COORDS,
        ]),
        M::Freeze => p(&[N::FREEZE_ENTITY_POSITION]),
        M::Breath => p(&[N::SET_PED_MAX_TIME_UNDERWATER]),
        M::Explosive => p(&[
            N::IS_PED_SHOOTING,
            N::GET_PLAYER_INDEX,
            N::GET_ENTITY_PLAYER_IS_FREE_AIMING_AT,
            N::GET_ENTITY_COORDS,
            N::ADD_EXPLOSION,
        ]),
        M::OneShot => p(&[
            N::IS_PED_SHOOTING,
            N::GET_PLAYER_INDEX,
            N::GET_ENTITY_PLAYER_IS_FREE_AIMING_AT,
            N::IS_ENTITY_A_PED,
            N::SET_ENTITY_HEALTH,
        ]),
        M::Vitals => p(&[N::VI_GET_PED_VITAL_MAX, N::VI_SET_PED_VITAL]),
        M::WeaponSet(_) => p(&[N::GIVE_WEAPON_COLLECTION_TO_PED]),
        M::FixTyres => v(&[N::SET_VEHICLE_TYRE_FIXED]),
        M::Tyres => v(&[N::SET_VEHICLE_TYRES_CAN_BURST]),
        M::AutoRepair => v(&[
            N::SET_VEHICLE_FIXED,
            N::SET_VEHICLE_ENGINE_HEALTH,
            N::SET_VEHICLE_BODY_HEALTH,
            N::SET_VEHICLE_PETROL_TANK_HEALTH,
            N::SET_VEHICLE_DIRT_LEVEL,
            N::SET_ENTITY_INVINCIBLE,
        ]),
        M::VehInvisible => v(&[N::SET_ENTITY_VISIBLE]),
        M::Seatbelt => p(&[N::SET_PED_CAN_BE_KNOCKED_OFF_VEHICLE]),
        M::DoorsOpen => v(&[N::SET_VEHICLE_DOOR_OPEN]),
        M::DoorsShut => v(&[N::SET_VEHICLE_DOORS_SHUT]),
        M::Lock | M::Unlock => v(&[N::SET_VEHICLE_DOORS_LOCKED]),
        M::Lights => v(&[N::SET_VEHICLE_LIGHTS]),
        M::WindowsDown => v(&[N::ROLL_DOWN_WINDOWS]),
        M::WindowsUp => v(&[N::ROLL_UP_WINDOW]),
        M::Jump => v(&[
            N::GET_ENTITY_SPEED,
            N::GET_ENTITY_FORWARD_VECTOR,
            N::SET_ENTITY_VELOCITY,
        ]),
        M::Stop => v(&[N::SET_VEHICLE_FORWARD_SPEED]),
        M::Power => v(&[N::SET_VEHICLE_CHEAT_POWER_INCREASE]),
        M::SpeedLimit => v(&[N::SET_VEHICLE_MAX_SPEED]),
        M::Dirt => v(&[N::SET_VEHICLE_DIRT_LEVEL]),
        M::EnterNearest => p(&[
            N::GET_ENTITY_COORDS,
            N::GET_CLOSEST_VEHICLE,
            N::SET_PED_INTO_VEHICLE,
        ]),
        M::Explode => v(&[N::EXPLODE_VEHICLE]),
        M::Nos | M::NosStrength => v(&[N::GET_ENTITY_SPEED, N::SET_VEHICLE_FORWARD_SPEED]),
        M::Juggernaut | M::JuggernautStrength => v(&[
            N::SET_ENTITY_INVINCIBLE,
            N::SET_ENTITY_CAN_BE_DAMAGED,
            N::SET_VEHICLE_CAN_BE_VISIBLY_DAMAGED,
            N::GET_ENTITY_COORDS,
            N::GET_ENTITY_SPEED,
            N::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS,
            N::GET_CLOSEST_VEHICLE,
            N::IS_ENTITY_A_MISSION_ENTITY,
            N::ACTIVATE_PHYSICS,
            N::APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS,
            N::SET_VEHICLE_FORWARD_SPEED,
        ]),
        M::Nitrous => v(&[N::VEHICLE_PART_ADD, N::NITRO_FILL]),
        M::SpawnClean | M::RemoveTracker => v(&CLEAN),
        M::Register => v(&[&CLEAN[..], &REGISTER[..]].concat()),
        M::Forward50 | M::Up10 | M::Down10 => PLACE.to_vec(),
        M::GoOther => [
            PLACE.as_slice(),
            &[N::VI_GET_SECONDARY_PLAYER_PED, N::GET_ENTITY_COORDS],
        ]
        .concat(),
        M::BringOther => [PLACE.as_slice(), &[N::VI_GET_SECONDARY_PLAYER_PED]].concat(),
        M::Save(_) => v(&[N::GET_ENTITY_COORDS]),
        M::Load(_) => v(&[N::SET_ENTITY_COORDS]),
        M::Sunrise => vec![N::SET_CLOCK_TIME],
        M::Traffic => vec![
            N::SET_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME,
            N::SET_RANDOM_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME,
            N::SET_PARKED_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME,
        ],
        M::Peds => vec![
            N::SET_PED_DENSITY_MULTIPLIER_THIS_FRAME,
            N::SET_SCENARIO_PED_DENSITY_MULTIPLIER_THIS_FRAME,
        ],
        M::TrafficOn => natives(M::Traffic),
        M::PedsOn => natives(M::Peds),
        M::NoCops => vec![N::SET_CREATE_RANDOM_COPS],
        M::NoTrains => vec![N::SET_RANDOM_TRAINS],
        M::NoBoats => vec![N::SET_RANDOM_BOATS],
        M::PedsFlee => p(&[N::SET_ALL_RANDOM_PEDS_FLEE_THIS_FRAME]),
        M::Gravity => vec![N::SET_GRAVITY_LEVEL],
        M::Rain => vec![N::SET_RAIN],
        M::Wind => vec![N::SET_WIND_SPEED],
        M::ClearEffects => vec![N::CLEAR_TIMECYCLE_MODIFIER],
        M::StopShake => vec![N::STOP_GAMEPLAY_CAM_SHAKING],
        M::NextRadio => vec![N::SKIP_RADIO_FORWARD],
        M::Info(0) => v(&[N::GET_ENTITY_COORDS]),
        M::Info(1) => v(&[N::GET_ENTITY_SPEED]),
        M::Info(2) => p(&[N::GET_ENTITY_HEALTH, N::GET_ENTITY_MAX_HEALTH]),
        M::Info(3) => p(&[N::GET_PLAYER_WANTED_LEVEL, N::GET_MAX_WANTED_LEVEL]),
        M::Info(_) => Vec::new(),
        M::Attribute(..) => vec![N::ATTRIBUTE_RANK_SET, N::STAT_ID_SET_INT],
    }
}

/// The first native of `list` this run did not find, as the row's reason.
pub fn missing_of(game: &Game, list: &[N]) -> Option<String> {
    list.iter()
        .find(|n| game.natives.find(n.hash).is_none())
        .map(|n| format!("Not in this executable: the game's native {} was not found (the row may not work: pressing it calls nothing; see ghst-trainer.log).", n.name))
}

pub fn missing(game: &Game, m: M) -> Option<String> {
    missing_of(game, &natives(m))
}

// ---- State the menu sets and the game's thread keeps up -------------------------------------------------------

/// Held toggles, by [`slot`].
const SLOTS: usize = 24;
static ON: [AtomicBool; SLOTS] = [const { AtomicBool::new(false) }; SLOTS];
/// Numbers and choices (f32 bits), by [`number_slot`].
static NUM: [AtomicU32; 16] = [const { AtomicU32::new(0) }; 16];
/// More power's new value is still to be given once (it is given every update only while not 1x).
static POWER_DIRTY: AtomicBool = AtomicBool::new(false);
/// When the 500 ms group last ran (the frame) and the FPS sample.
static SLOW_AT: AtomicU64 = AtomicU64::new(0);
static FPS: Mutex<(u64, Option<Instant>, f32)> = Mutex::new((0, None, 0.0));
static SAVED: Mutex<[Option<[f32; 3]>; 2]> = Mutex::new([None, None]);
/// Juggernaut: the speed last frame, and the vehicles it threw lately (handle, frame).
/// How many JUGGERNAUT pushes and failures the log shows in one run.
const JUGGER_LOG_MAX: u32 = 8;
static JUGGER_LOGS: AtomicU32 = AtomicU32::new(0);
static JUGGER_ERRS: AtomicU32 = AtomicU32::new(0);
/// How many failed traffic / pedestrian sweeps the log shows in one run (a sweep runs a few times a second).
const SWEEP_ERR_LOG_MAX: u32 = 5;
static SWEEP_ERRS: AtomicU32 = AtomicU32::new(0);
/// v0.5.8: when auto repair last repaired (it repairs at most every [REPAIR_EVERY]).
static LAST_REPAIR: Mutex<Option<Instant>> = Mutex::new(None);
const REPAIR_EVERY: std::time::Duration = std::time::Duration::from_secs(1);
/// v0.5.8: a vehicle below this much of 1000 health (body, engine or fuel tank) counts as damaged.
const DAMAGED_BELOW: f32 = 990.0;
/// v0.5.8: the parked-car generators around you are off (Traffic off), and when they were last switched off.
static GENERATORS_OFF: Mutex<Option<Instant>> = Mutex::new(None);
const GENERATORS_EVERY: std::time::Duration = std::time::Duration::from_secs(2);
/// v0.5.8: how far around you (each way, metres) the parked-car generators are switched off.
const GENERATORS_REACH_M: f32 = 200.0;

/// Whether auto repair may repair now: never yet, or [REPAIR_EVERY] since the last time (then counted as done).
fn repair_due(now: Instant) -> bool {
    let mut last = LAST_REPAIR.lock().unwrap_or_else(|e| e.into_inner());
    if last.is_some_and(|at| now.saturating_duration_since(at) < REPAIR_EVERY) {
        return false;
    }
    *last = Some(now);
    true
}

/// Whether healths read as damaged: any below [DAMAGED_BELOW] or not a number; with none read, damaged (so a build
/// without the readers still repairs, at most every [REPAIR_EVERY]).
fn damaged(healths: &[Option<f32>]) -> bool {
    let read: Vec<f32> = healths.iter().flatten().copied().collect();
    read.is_empty() || read.iter().any(|h| !h.is_finite() || *h < DAMAGED_BELOW)
}
static JUGGER: Mutex<(f32, Vec<(H, u64)>)> = Mutex::new((0.0, Vec::new()));
static JUMPED: AtomicBool = AtomicBool::new(false);
/// Clean spawned cars: on until the menu turns it off.
static SPAWN_CLEAN: AtomicBool = AtomicBool::new(true);

/// Whether trainer-spawned vehicles are cleaned when they show up.
pub fn spawn_clean() -> bool {
    SPAWN_CLEAN.load(Ordering::Relaxed)
}
/// Fast run and slow motion done by ViceMenu's natives ([`super::viper::fallback`]): given every update while on,
/// as ViceMenu does (`menu.cpp:310, 313`); the game sets them back otherwise.
pub static FAST_RUN_HELD: AtomicBool = AtomicBool::new(false);
pub static SLOW_HELD: AtomicBool = AtomicBool::new(false);
/// Turned off and still to be undone on the game's thread.
static UNDO: Mutex<Vec<M>> = Mutex::new(Vec::new());

/// A held toggle's slot.
fn slot(m: M) -> Option<usize> {
    Some(match m {
        M::Invisible => 0,
        M::PoliceIgnore => 1,
        M::EveryoneIgnore => 2,
        M::SuperJump => 3,
        M::Noclip => 4,
        M::Freeze => 5,
        M::Breath => 6,
        M::Explosive => 7,
        M::OneShot => 8,
        M::Tyres => 9,
        M::AutoRepair => 10,
        M::VehInvisible => 11,
        M::Seatbelt => 12,
        M::Nos => 13,
        M::Juggernaut => 14,
        M::TrafficOn => 15,
        M::NoCops => 16,
        M::NoTrains => 17,
        M::NoBoats => 18,
        M::PedsFlee => 19,
        M::Nitrous => 20,
        M::PedsOn => 21,
        _ => return None,
    })
}

/// A number or choice row's slot, and its value before the menu touches it.
fn number_slot(m: M) -> Option<(usize, f32)> {
    Some(match m {
        M::Power => (0, 1.0),
        M::SpeedLimit => (1, 0.0),
        M::Dirt => (2, 0.0),
        M::NosStrength => (3, 5.0),
        M::JuggernautStrength => (4, 5.0),
        M::Traffic => (5, 1.0),
        M::Peds => (6, 1.0),
        M::Gravity => (7, 0.0),
        M::Rain => (8, 0.0),
        M::Wind => (9, 0.0),
        M::Lights => (10, 0.0),
        _ => return None,
    })
}

static ATTR: [AtomicU32; 8] = [const { AtomicU32::new(u32::MAX) }; 8];

fn num(m: M) -> f32 {
    match number_slot(m) {
        Some((i, default)) => {
            let bits = NUM[i].load(Ordering::Relaxed);
            if bits == 0 && default != 0.0 {
                default
            } else {
                f32::from_bits(bits)
            }
        }
        None => 0.0,
    }
}

/// Auto repair at the start: the ini's word (on when the file or the key is missing), the row's state until it changes.
pub fn start_auto_repair(on: bool) {
    if let Some(i) = slot(M::AutoRepair) {
        ON[i].store(on, Ordering::Relaxed);
    }
}

fn on(m: M) -> bool {
    slot(m).is_some_and(|i| ON[i].load(Ordering::Relaxed))
}

/// The value a row shows.
pub fn value(m: M) -> Value {
    if let M::Attribute(c, a) = m {
        let v = ATTR[c * 4 + a].load(Ordering::Relaxed);
        return Value::Number(if v == u32::MAX { 0.0 } else { f64::from(v) });
    }
    if let Some(i) = slot(m) {
        return Value::Bool(ON[i].load(Ordering::Relaxed));
    }
    match m {
        M::SpawnClean => Value::Bool(spawn_clean()),
        M::Gravity | M::Lights | M::Traffic | M::Peds => Value::Index(num(m) as usize),
        _ if number_slot(m).is_some() => Value::Number(f64::from(num(m))),
        _ => Value::None,
    }
}

/// Records what the menu asked; `Ok(true)` if the game's thread has something to do now.
pub fn ask(m: M, value: Value) -> Result<bool, String> {
    if let M::Attribute(c, a) = m {
        let Value::Number(v) = value else {
            return Err("an attribute takes a number".into());
        };
        ATTR[c * 4 + a].store(v.clamp(0.0, 100.0) as u32, Ordering::Relaxed);
        return Ok(true);
    }
    if m == M::SpawnClean {
        let Value::Bool(want) = value else {
            return Err("this row is on or off".into());
        };
        SPAWN_CLEAN.store(want, Ordering::Relaxed);
        return Ok(true);
    }
    if let Some(i) = slot(m) {
        let Value::Bool(want) = value else {
            return Ok(true);
        };
        ON[i].store(want, Ordering::Relaxed);
        if m == M::AutoRepair {
            match leonida_menu::config::set_auto_repair(want) {
                Ok(()) => log(&format!(
                    "autorepair: {} (kept in the ini)",
                    if want { "on" } else { "off" }
                )),
                Err(why) => log(&format!(
                    "autorepair: {} (not kept: {why})",
                    if want { "on" } else { "off" }
                )),
            }
        }
        if !want {
            UNDO.lock().unwrap_or_else(|e| e.into_inner()).push(m);
        }
        return Ok(true);
    }
    if let Some((i, _)) = number_slot(m) {
        let v = match value {
            Value::Number(v) => v as f32,
            Value::Index(i) => i as f32,
            _ => return Err("this row takes a number".into()),
        };
        // A stored 0 reads as the row's default: keep a tiny non-zero for a real 0 where the default is not 0.
        let stored = if v == 0.0 && number_slot(m).is_some_and(|(_, d)| d != 0.0) {
            f32::from_bits(1)
        } else {
            v
        };
        NUM[i].store(stored.to_bits(), Ordering::Relaxed);
        if m == M::Power {
            POWER_DIRTY.store(true, Ordering::Relaxed);
        }
        return Ok(true);
    }
    Ok(true)
}

/// The density multipliers of the Low, Medium and High levels (index into LEVEL_LABELS). Medium is 1.0, the
/// game's own density, and the level every start begins at.
pub const LEVEL_DENSITY: [f32; 3] = [0.3, 1.0, 2.0];

/// The density multiplier for one of traffic or people: 0 when its toggle is off, else its level's multiplier.
pub fn density(on: bool, level: f32) -> f32 {
    if on {
        LEVEL_DENSITY[(level.max(0.0) as usize).min(LEVEL_DENSITY.len() - 1)]
    } else {
        0.0
    }
}

/// Traffic and Pedestrians start on at every game start (not kept in the ini); their levels start at Medium.
pub fn start_population() {
    for m in [M::TrafficOn, M::PedsOn] {
        if let Some(i) = slot(m) {
            ON[i].store(true, Ordering::Relaxed);
        }
    }
}

/// Whether something is held every frame (so the game's thread should run each frame).
pub fn every_frame() -> bool {
    [
        M::Noclip,
        M::SuperJump,
        M::Explosive,
        M::OneShot,
        M::Nos,
        M::Juggernaut,
        M::PedsFlee,
    ]
    .iter()
    .any(|m| on(*m))
        || !on(M::TrafficOn)
        || !on(M::PedsOn)
        || (num(M::Traffic) - 1.0).abs() > 1e-3
        || (num(M::Peds) - 1.0).abs() > 1e-3
        || (num(M::Power) - 1.0).abs() > 1e-3
        || ON.iter().any(|o| o.load(Ordering::Relaxed))
        || FAST_RUN_HELD.load(Ordering::Relaxed)
        || SLOW_HELD.load(Ordering::Relaxed)
        || !UNDO.lock().unwrap_or_else(|e| e.into_inner()).is_empty()
}

/// The ViceMenu way of a NOS key: held while the game has focus (the DLL sees the real keyboard).
fn key_down(vk: u8) -> bool {
    #[cfg(windows)]
    {
        // SAFETY: a plain query of the keyboard state.
        unsafe {
            windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(i32::from(vk)) < 0
        }
    }
    #[cfg(not(windows))]
    {
        let _ = vk;
        false
    }
}

/// What a clean reads of a vehicle (for the log).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VehicleState {
    pub stolen: Option<bool>,
    pub sprayable: Option<bool>,
    pub lock: Option<i32>,
    pub tracker: Option<u32>,
}

impl std::fmt::Display for VehicleState {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        fn or_q<T: std::fmt::Display>(v: Option<T>) -> String {
            v.map_or_else(|| "?".to_owned(), |v| v.to_string())
        }
        write!(
            out,
            "(stolen {}, sprayable {}, lock {}, tracker part {})",
            or_q(self.stolen),
            or_q(self.sprayable),
            or_q(self.lock),
            self.tracker
                .map_or_else(|| "?".to_owned(), |p| format!("{p:#010x}"))
        )
    }
}

/// Whether a value read as a part looks like a part hash (not 0, a flag or a small count).
pub fn looks_like_part(v: u32) -> bool {
    v > 0xFFFF && v != nat::TRACKER_CATEGORY
}

/// How far from the spawned vehicle's place its reference is looked for.
const SPAWN_CLEAN_RADIUS: f32 = 3.0;
/// How near that reference's own position must be to the spawned car's for it to count as the same car.
const SPAWN_CLEAN_MATCH: f32 = 1.5;

fn nonzero(h: H) -> Option<H> {
    (h != [0, 0]).then_some(h)
}

fn len3(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// The push JUGGERNAUT gives a vehicle at `other` from the player's at `me`: away, a little up, `strength` 1-10.
pub fn juggernaut_push(me: [f32; 3], other: [f32; 3], strength: f32) -> Option<[f32; 3]> {
    let d = [other[0] - me[0], other[1] - me[1]];
    let flat = (d[0] * d[0] + d[1] * d[1]).sqrt();
    if !(0.05..=JUGGERNAUT_REACH).contains(&flat) {
        return None;
    }
    let force = strength.clamp(1.0, 10.0) * JUGGERNAUT_FORCE;
    Some([d[0] / flat * force, d[1] / flat * force, force * 0.25])
}

/// How far JUGGERNAUT reaches, how hard one strength step throws, and how many updates before a car is thrown again.
pub const JUGGERNAUT_REACH: f32 = 8.0;
const JUGGERNAUT_FORCE: f32 = 6.0;
const JUGGERNAUT_AGAIN: u64 = 15;
/// Where JUGGERNAUT looks around the player's vehicle (right, forward, up) and how far from each point.
const PROBES: [[f32; 3]; 4] = [
    [0.0, 5.0, 0.0],
    [0.0, -5.0, 0.0],
    [4.0, 0.0, 0.0],
    [-4.0, 0.0, 0.0],
];
const PROBE_RADIUS: f32 = 4.0;
/// NOS: the speed added per update for each strength step, and the most it pushes to.
const NOS_STEP: f32 = 0.6;
const NOS_TOP: f32 = 90.0;

impl Game {
    /// Calls `n` with `args`, which must be exactly its slots.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call, with arguments of the native's types.
    pub(super) unsafe fn call(&self, n: N, args: &[u64]) -> Result<[u64; 4], String> {
        if args.len() != n.slots {
            return Err(format!(
                "{}: {} argument slots given, it takes {}",
                n.name,
                args.len(),
                n.slots
            ));
        }
        // SAFETY: forwarded from this function's contract.
        unsafe { self.native(n.hash, args) }.map_err(|why| format!("{}: {why}", n.name))
    }

    /// # Safety
    /// As [`Game::call`].
    pub(super) unsafe fn ped_h(&self) -> Result<H, String> {
        // SAFETY: forwarded; PLAYER_PED_ID takes nothing.
        let r = unsafe { self.call(N::PLAYER_PED_ID, &[]) }?;
        nonzero([r[0], r[1]]).ok_or_else(|| "there is no player".into())
    }

    /// The vehicle the player uses (ViceMenu `myVehicle`, menu.cpp:46), if any.
    ///
    /// # Safety
    /// As [`Game::call`].
    pub(super) unsafe fn vehicle_h(&self, me: H) -> Option<H> {
        // SAFETY: forwarded; GET_VEHICLE_PED_IS_USING (ped, false).
        let r = unsafe { self.call(N::GET_VEHICLE_PED_IS_USING, &[me[0], me[1], 0]) }.ok()?;
        nonzero([r[0], r[1]])
    }

    /// # Safety
    /// As [`Game::call`].
    pub(super) unsafe fn need_vehicle(&self) -> Result<(H, H), String> {
        // SAFETY: forwarded.
        let me = unsafe { self.ped_h() }?;
        let v = unsafe { self.vehicle_h(me) }.ok_or("you're not in a vehicle")?;
        Ok((me, v))
    }

    /// What moves when the player moves: the vehicle when in one (ViceMenu `mover`, menu.cpp:49-52).
    ///
    /// # Safety
    /// As [`Game::call`].
    pub(super) unsafe fn mover_h(&self) -> Result<H, String> {
        // SAFETY: forwarded.
        let me = unsafe { self.ped_h() }?;
        Ok(unsafe { self.vehicle_h(me) }.unwrap_or(me))
    }

    /// # Safety
    /// As [`Game::call`].
    pub(super) unsafe fn coords_of(&self, e: H) -> Result<[f32; 3], String> {
        // SAFETY: forwarded; GET_ENTITY_COORDS (entity, false).
        let p = out_v3(&unsafe { self.call(N::GET_ENTITY_COORDS, &[e[0], e[1], 0]) }?);
        if p.iter().all(|c| c.is_finite() && c.abs() < 1.0e6) {
            Ok(p)
        } else {
            Err("the position does not read".into())
        }
    }

    /// ViceMenu's teleport (menu.cpp:54): SET_ENTITY_COORDS (entity, place, false x4, -1.0).
    ///
    /// # Safety
    /// As [`Game::call`].
    pub(super) unsafe fn put(&self, e: H, p: [f32; 3]) -> Result<(), String> {
        if !p.iter().all(|c| c.is_finite()) {
            return Err("the place is not a number".into());
        }
        let s = v3(p);
        // SAFETY: forwarded; nine slots.
        unsafe {
            self.call(
                N::SET_ENTITY_COORDS,
                &[e[0], e[1], s[0], s[1], 0, 0, 0, 0, f(-1.0)],
            )
        }
        .map(|_| ())
    }

    /// # Safety
    /// As [`Game::call`].
    unsafe fn offset_of(&self, e: H, by: [f32; 3]) -> Result<[f32; 3], String> {
        let s = v3(by);
        // SAFETY: forwarded; GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS (entity, offset).
        Ok(out_v3(&unsafe {
            self.call(
                N::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS,
                &[e[0], e[1], s[0], s[1]],
            )
        }?))
    }

    /// A push up and forward from the heading (ViceMenu `launch`, menu.cpp:139-143).
    ///
    /// # Safety
    /// As [`Game::call`].
    unsafe fn launch(&self, e: H, forward: f32, up: f32) -> Result<(), String> {
        // SAFETY: forwarded.
        let fw = out_v3(&unsafe { self.call(N::GET_ENTITY_FORWARD_VECTOR, &[e[0], e[1]]) }?);
        let s = v3([fw[0] * forward, fw[1] * forward, up]);
        unsafe { self.call(N::SET_ENTITY_VELOCITY, &[e[0], e[1], s[0], s[1]]) }.map(|_| ())
    }

    /// The closest vehicle within `radius` of `at` (ViceMenu menu.cpp:147: model 0, flags 70).
    ///
    /// # Safety
    /// As [`Game::call`].
    unsafe fn closest_vehicle(&self, at: [f32; 3], radius: f32) -> Option<H> {
        let s = v3(at);
        // SAFETY: forwarded; GET_CLOSEST_VEHICLE (place, radius, model, flags).
        let r =
            unsafe { self.call(N::GET_CLOSEST_VEHICLE, &[s[0], s[1], f(radius), 0, 70]) }.ok()?;
        nonzero([r[0], r[1]])
    }

    /// Whether the vehicle is damaged (body, engine or fuel tank health below [DAMAGED_BELOW]).
    ///
    /// # Safety
    /// As [Game::call].
    unsafe fn vehicle_damaged(&self, v: H) -> bool {
        let read = |n: N| {
            // SAFETY: forwarded; each takes the vehicle and answers a float.
            unsafe { self.call(n, &[v[0], v[1]]) }
                .ok()
                .map(|r| out_f(&r))
        };
        damaged(&[
            read(N::GET_VEHICLE_BODY_HEALTH),
            read(N::GET_VEHICLE_ENGINE_HEALTH),
            read(N::GET_VEHICLE_PETROL_TANK_HEALTH),
        ])
    }

    /// v0.5.8: while Traffic is off, the random trains and boats are off and the parked-car generators within
    /// [GENERATORS_REACH_M] of you are switched off every [GENERATORS_EVERY] (as you move); when Traffic is on again,
    /// every generator, trains and boats come back (unless their own rows keep them off). Natives this build lacks
    /// are skipped.
    ///
    /// # Safety
    /// As [Game::call].
    unsafe fn keep_spawns_down(&self, traffic_off: bool, slow: bool) {
        // The lock is never held across a native.
        let off = *GENERATORS_OFF.lock().unwrap_or_else(|e| e.into_inner());
        if !traffic_off {
            if GENERATORS_OFF
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .take()
                .is_some()
            {
                // SAFETY: forwarded; no args, then one bool each.
                unsafe {
                    let _ = self.call(N::SET_ALL_VEHICLE_GENERATORS_ACTIVE, &[]);
                    if !self::on(M::NoTrains) {
                        let _ = self.call(N::SET_RANDOM_TRAINS, &[1]);
                    }
                    if !self::on(M::NoBoats) {
                        let _ = self.call(N::SET_RANDOM_BOATS, &[1]);
                    }
                }
                log("traffic: on again: parked-car generators, random trains and boats back");
            }
            return;
        }
        if slow {
            // SAFETY: forwarded; one bool each.
            unsafe {
                let _ = self.call(N::SET_RANDOM_TRAINS, &[0]);
                let _ = self.call(N::SET_RANDOM_BOATS, &[0]);
            }
        }
        let now = Instant::now();
        if off.is_some_and(|at| now.saturating_duration_since(at) < GENERATORS_EVERY) {
            return;
        }
        // SAFETY: forwarded.
        let Some(me) = unsafe { self.mover_h() }.ok() else {
            return;
        };
        // SAFETY: forwarded.
        let Ok(at) = (unsafe { self.coords_of(me) }) else {
            return;
        };
        let r = GENERATORS_REACH_M;
        let (lo, hi) = (
            v3([at[0] - r, at[1] - r, at[2] - r]),
            v3([at[0] + r, at[1] + r, at[2] + r]),
        );
        // SAFETY: forwarded; (corner, corner, false, false).
        let _ = unsafe {
            self.call(
                N::SET_ALL_VEHICLE_GENERATORS_ACTIVE_IN_AREA,
                &[lo[0], lo[1], hi[0], hi[1], 0, 0],
            )
        };
        *GENERATORS_OFF.lock().unwrap_or_else(|e| e.into_inner()) = Some(now);
    }

    /// ViceMenu's repair (menu.cpp:182-190).
    ///
    /// # Safety
    /// As [`Game::call`].
    pub(super) unsafe fn repair_natives(&self, v: H) -> Result<(), String> {
        // SAFETY: forwarded; each takes the vehicle and a float (or nothing).
        unsafe {
            self.call(N::SET_VEHICLE_FIXED, &[v[0], v[1]])?;
            for n in [
                N::SET_VEHICLE_ENGINE_HEALTH,
                N::SET_VEHICLE_BODY_HEALTH,
                N::SET_VEHICLE_PETROL_TANK_HEALTH,
            ] {
                self.call(n, &[v[0], v[1], f(1000.0)])?;
            }
            self.call(N::SET_VEHICLE_DIRT_LEVEL, &[v[0], v[1], f(0.0)])?;
        }
        Ok(())
    }

    /// What a clean reads of a vehicle, each `None` if its native failed.
    ///
    /// # Safety
    /// As [`Game::call`].
    unsafe fn vehicle_state(&self, v: H) -> VehicleState {
        let b = |r: Result<[u64; 4], String>| r.ok().map(|o| o[0] & 0xFF != 0);
        // SAFETY: forwarded; each takes the vehicle (and the part category).
        unsafe {
            VehicleState {
                stolen: b(self.call(N::IS_VEHICLE_STOLEN, &[v[0], v[1]])),
                sprayable: b(self.call(N::IS_VEHICLE_SPRAYABLE, &[v[0], v[1]])),
                lock: self
                    .call(N::GET_VEHICLE_DOOR_LOCK_STATUS, &[v[0], v[1]])
                    .ok()
                    .map(|o| out_i(&o)),
                tracker: self
                    .call(
                        N::VEHICLE_PART_IN,
                        &[v[0], v[1], u64::from(nat::TRACKER_CATEGORY)],
                    )
                    .ok()
                    .map(|o| o[0] as u32),
            }
        }
    }

    /// Marks a vehicle not stolen and owned by the player (fro-trainer's "Mark as owned, not stolen",
    /// `samples/trainer/trainer.hpp:1924-1929`), unlocks it (ViceMenu menu.cpp:491) and removes the tracker part,
    /// logging what it read before and after with `{tag}: {why}:`.
    ///
    /// # Safety
    /// As [`Game::call`].
    pub(super) unsafe fn clean_vehicle(
        &self,
        v: H,
        tag: &str,
        why: &str,
    ) -> Result<String, String> {
        // SAFETY: forwarded; natives with their NativeDB slots.
        unsafe {
            let before = self.vehicle_state(v);
            self.call(N::SET_VEHICLE_IS_STOLEN, &[v[0], v[1], 0])?;
            self.call(N::SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER, &[v[0], v[1], 1])?;
            self.call(N::SET_VEHICLE_DOORS_LOCKED, &[v[0], v[1], 1])?;
            let mut removed = vec![nat::TRACKER_PART, nat::ADVANCED_TRACKER];
            if let Some(part) = before.tracker.filter(|p| looks_like_part(*p)) {
                removed.insert(0, part);
            }
            removed.dedup();
            for part in &removed {
                self.call(N::VEHICLE_PART_REMOVE, &[v[0], v[1], u64::from(*part)])?;
            }
            let after = self.vehicle_state(v);
            let parts = removed
                .iter()
                .map(|p| format!("{p:#010x}"))
                .collect::<Vec<_>>()
                .join(", ");
            let line = format!(
                "{tag}: {why}: set not stolen, owned by the player, unlocked; tracker parts removed: {parts}; before {before}; after {after}"
            );
            log(&line);
            Ok(line)
        }
    }

    /// A bool decorator of `v`: (exists, value), each `None` if its native failed.
    ///
    /// # Safety
    /// As [`Game::call`].
    unsafe fn decor(&self, v: H, name: u32) -> (Option<bool>, Option<bool>) {
        let b = |r: Result<[u64; 4], String>| r.ok().map(|o| o[0] & 0xFF != 0);
        // SAFETY: forwarded; (entity, decorator hash).
        unsafe {
            (
                b(self.call(N::DECOR_EXIST_ON, &[v[0], v[1], u64::from(name)])),
                b(self.call(N::DECOR_GET_BOOL, &[v[0], v[1], u64::from(name)])),
            )
        }
    }

    /// The three ownership decorators of `v`, for the log.
    ///
    /// # Safety
    /// As [`Game::call`].
    unsafe fn decors(&self, v: H) -> String {
        [
            ("owned", nat::OWNED_DECOR),
            ("on", nat::LEGIT_DECOR_ON),
            ("off", nat::LEGIT_DECOR_OFF),
        ]
        .iter()
        .map(|&(what, name)| {
            // SAFETY: forwarded.
            let (exists, value) = unsafe { self.decor(v, name) };
            format!("{what} {name:#010x} exists {exists:?} = {value:?}")
        })
        .collect::<Vec<_>>()
        .join(", ")
    }

    /// Register vehicle (v0.5.1). Up to v0.5.0 it only did the clean (not stolen, owned-by-player flag, unlocked,
    /// tracker removed) and asked for a Paint & Spray, which changed nothing the game keeps as ownership. This also
    /// sets the ownership decorators and flag worldsmith by worldsmithh's `garage::legitimize` sets on a car it makes
    /// the player's (`core/src/garage.rs`, GPL-3.0-or-later; the method reimplemented, no code copied), reads them back
    /// and logs each step with `register:`. Not done: the garage record (an inventory vehicle item linked to the car),
    /// which needs inventory functions at fixed offsets not verified for this build. Ok((taken, log)): taken when the
    /// car reads not stolen with the owned decorator on.
    ///
    /// # Safety
    /// As [`Game::call`].
    unsafe fn register_vehicle(&self, v: H) -> Result<(bool, String), String> {
        // SAFETY: forwarded; natives with their NativeDB slots.
        unsafe {
            log(&format!(
                "register: start: vehicle {:#x}:{:#x}; before {}; decorators: {}",
                v[0],
                v[1],
                self.vehicle_state(v),
                self.decors(v)
            ));
            let clean = self.clean_vehicle(v, "register", "clean");
            if let Err(e) = &clean {
                log(&format!("register: clean failed: {e}"));
            }
            for (what, name, on) in [
                ("owned", nat::OWNED_DECOR, true),
                ("on", nat::LEGIT_DECOR_ON, true),
                ("off", nat::LEGIT_DECOR_OFF, false),
            ] {
                let r = self.call(
                    N::DECOR_SET_BOOL,
                    &[v[0], v[1], u64::from(name), u64::from(on)],
                );
                log(&format!(
                    "register: DECOR_SET_BOOL {what} {name:#010x} = {on}: {}",
                    match r {
                        Ok(o) if o[0] & 0xFF != 0 => "set".to_owned(),
                        Ok(_) =>
                            "refused (the decorator may not be registered by the game's scripts)"
                                .to_owned(),
                        Err(e) => format!("failed: {e}"),
                    }
                ));
            }
            let flag = self.call(N::VEHICLE_LEGIT_FLAG, &[v[0], v[1], 0]);
            log(&format!(
                "register: {} (vehicle, false): {flag:?}",
                N::VEHICLE_LEGIT_FLAG.name
            ));
            let owned = self.call(N::SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER, &[v[0], v[1], 1]);
            log(&format!(
                "register: SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER (vehicle, true): {owned:?}"
            ));
            // v0.5.5: the mod shop wants the car linked to a garage record of yours (the link My cars uses). A car of a
            // model you own is linked to that record; a model you don't own has no record to link.
            let model = self
                .call(N::GET_ENTITY_MODEL, &[v[0], v[1]])
                .ok()
                .map(|r| r[0]);
            let link = match (model, self.garage_cars()) {
                (Some(model), Ok(cars)) => {
                    let record = super::kit::garage::record_for_model(&cars, model);
                    log(&format!(
                        "register: model {model:#x}: your garage has {} cars: {}",
                        cars.len(),
                        cars.iter()
                            .map(|c| format!("{} (record {:08x})", c.model, c.record))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                    match record {
                        Some(record) => {
                            let r =
                                self.call(N::VEHICLE_LINK_RECORD, &[v[0], v[1], u64::from(record)]);
                            let ok = r.as_ref().is_ok_and(|r| r[0] & 0xFF != 0);
                            log(&format!(
                                "register: VEHICLE_LINK_RECORD (vehicle, record {record:08x}): {r:?} -> linked {ok}"
                            ));
                            if ok { Some(record) } else { None }
                        }
                        None => {
                            log(
                                "register: no garage record of this model is yours, so the car is not linked to one (the record can't be made: it needs inventory functions at offsets not verified for this build)",
                            );
                            None
                        }
                    }
                }
                (model, Err(why)) => {
                    log(&format!(
                        "register: garage not read (model {model:x?}): {why}"
                    ));
                    None
                }
                (None, _) => {
                    log(
                        "register: the vehicle's model did not read; not linked to a garage record",
                    );
                    None
                }
            };
            let after = self.vehicle_state(v);
            let (_, owned_now) = self.decor(v, nat::OWNED_DECOR);
            log(&format!(
                "register: after {after}; decorators: {}",
                self.decors(v)
            ));
            let taken = after.stolen == Some(false) && owned_now == Some(true) && link.is_some();
            let line = format!(
                "register: {}: stolen {:?}, owned decorator {owned_now:?}, garage record {}, tracker part {}",
                if taken { "done" } else { "did not take" },
                after.stolen,
                link.map_or_else(|| "none linked".to_owned(), |r| format!("{r:08x}")),
                after
                    .tracker
                    .map_or_else(|| "?".to_owned(), |p| format!("{p:#010x}")),
            );
            log(&line);
            Ok((taken, line))
        }
    }

    /// The trainer-spawned vehicle of model `key` at `at` (just found and placed by the spawn watch): cleaned if Clean
    /// spawned cars is on, and with Spawn mode on Inside, the player put in its driver's seat with the engine running
    /// (no walk or door animation). Trailers and train cars stay beside you. Never fails the spawn: what went wrong is
    /// logged.
    ///
    /// # Safety
    /// As [`Game::call`].
    pub(super) unsafe fn finish_spawned(&self, key: u64, at: Option<[f32; 3]>, frame: u64) {
        let clean = spawn_clean();
        let inside = leonida_menu::config::spawn_inside();
        let stays = super::stays_in_front(key);
        if !clean {
            log(&format!(
                "update {frame}: spawnclean: off; the spawned vehicle is left as the game made it"
            ));
        }
        if !inside || stays {
            log(&format!(
                "update {frame}: spawnmode: {}",
                if inside {
                    "inside, but trailers and train cars stay beside you"
                } else {
                    "in front; you stay on foot"
                }
            ));
        }
        let inside = inside && !stays;
        if !clean && !inside {
            return;
        }
        // SAFETY: forwarded.
        let v = match unsafe { self.spawned_vehicle(at) } {
            Ok(v) => v,
            Err(why) => {
                if clean {
                    log(&format!("update {frame}: spawnclean: skipped: {why}"));
                }
                if inside {
                    log(&format!(
                        "update {frame}: spawnmode: inside, but not put in: {why}"
                    ));
                }
                return;
            }
        };
        if clean {
            if let Some(why) = missing_of(self, &CLEAN) {
                log(&format!("update {frame}: spawnclean: skipped: {why}"));
            // SAFETY: forwarded.
            } else if let Err(why) =
                unsafe { self.clean_vehicle(v, "spawnclean", "spawned vehicle") }
            {
                log(&format!("update {frame}: spawnclean: failed: {why}"));
            }
        }
        if inside {
            // SAFETY: forwarded.
            let line = match unsafe { self.put_inside(v) } {
                Ok(()) => "inside: put in the driver's seat, engine running".to_string(),
                Err(why) => format!("inside, but not put in: {why}"),
            };
            log(&format!("update {frame}: spawnmode: {line}"));
        }
    }

    /// The script reference of the vehicle the spawn watch just placed at `at`: the closest vehicle there, at that very
    /// place, and not the one you are in.
    ///
    /// # Safety
    /// As [`Game::call`].
    unsafe fn spawned_vehicle(&self, at: Option<[f32; 3]>) -> Result<H, String> {
        let at = at.ok_or("the spawned vehicle's position did not read")?;
        // SAFETY: forwarded.
        let v = unsafe { self.closest_vehicle(at, SPAWN_CLEAN_RADIUS) }
            .ok_or("no vehicle reference found at the spawned vehicle's place")?;
        // SAFETY: forwarded; only the car found at the spawned car's own place is touched, never the player's.
        let own = unsafe { self.ped_h().ok().and_then(|me| self.vehicle_h(me)) };
        if own == Some(v) {
            return Err("the vehicle found is the one you are in, not the spawned one".into());
        }
        // SAFETY: forwarded.
        match unsafe { self.coords_of(v) } {
            Ok(there)
                if len3([there[0] - at[0], there[1] - at[1], there[2] - at[2]])
                    <= SPAWN_CLEAN_MATCH =>
            {
                Ok(v)
            }
            other => Err(format!(
                "the vehicle found is not at the spawned car's place ({other:?})"
            )),
        }
    }

    /// Spawn inside: the player warped into the driver's seat (seat -1, as Enter nearest vehicle) and the engine started
    /// at once (VIper's SET_VEHICLE_ENGINE_ON arguments).
    ///
    /// # Safety
    /// As [`Game::call`].
    unsafe fn put_inside(&self, v: H) -> Result<(), String> {
        // SAFETY: forwarded; each native with its NativeDB slots.
        unsafe {
            let me = self.ped_h()?;
            self.call(
                N::SET_PED_INTO_VEHICLE,
                &[me[0], me[1], v[0], v[1], u64::from(-1i32 as u32)],
            )?;
            self.native(super::viper::SET_VEHICLE_ENGINE_ON, &[v[0], v[1], 1, 1, 0])?;
        }
        Ok(())
    }

    /// Does a v0.4.0 row once (an action, a number given, a toggle switched on).
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn more(&self, m: M, value: Value) -> Result<String, String> {
        if let Some(why) = missing(self, m) {
            return Err(why);
        }
        // SAFETY: every call below is a native found by its hash, with the slots its NativeDB entry gives.
        unsafe {
            match m {
                M::Vitals => {
                    let me = self.ped_h()?;
                    let mut filled = Vec::new();
                    // The six per-ped vitals {current, max} (ViceMenu menu.cpp:124-127; gta6master trainer_features.cpp:209-218).
                    for i in 0..6u64 {
                        let max = out_f(&self.call(N::VI_GET_PED_VITAL_MAX, &[me[0], me[1], i])?);
                        if max.is_finite() && max > 0.0 {
                            self.call(N::VI_SET_PED_VITAL, &[me[0], me[1], f(max), i])?;
                            filled.push(format!("{i}={max:.0}"));
                        }
                    }
                    Ok(format!("vitals filled: {}", filled.join(", ")))
                }
                M::WeaponSet(i) => {
                    let me = self.ped_h()?;
                    let (_, label, name) = WEAPON_SETS[i.min(WEAPON_SETS.len() - 1)];
                    // ViceMenu menu.cpp:458: (ped, joaat(collection), joaat("loadout")).
                    self.call(
                        N::GIVE_WEAPON_COLLECTION_TO_PED,
                        &[
                            me[0],
                            me[1],
                            u64::from(joaat(name)),
                            u64::from(joaat("loadout")),
                        ],
                    )?;
                    Ok(format!("{label} asked of the game ({name})"))
                }
                M::FixTyres => {
                    let (_, v) = self.need_vehicle()?;
                    for t in 0..8u64 {
                        self.call(N::SET_VEHICLE_TYRE_FIXED, &[v[0], v[1], t])?;
                    }
                    Ok("tyres fixed".into())
                }
                M::DoorsOpen => {
                    let (_, v) = self.need_vehicle()?;
                    for d in 0..6u64 {
                        self.call(N::SET_VEHICLE_DOOR_OPEN, &[v[0], v[1], d, 0, 0])?;
                    }
                    Ok("doors opened".into())
                }
                M::DoorsShut => {
                    let (_, v) = self.need_vehicle()?;
                    self.call(N::SET_VEHICLE_DOORS_SHUT, &[v[0], v[1], 0])?;
                    Ok("doors shut".into())
                }
                M::Lock | M::Unlock => {
                    let (_, v) = self.need_vehicle()?;
                    // ViceMenu menu.cpp:487/491: 2 locked, 1 unlocked.
                    let state = if m == M::Lock { 2 } else { 1 };
                    self.call(N::SET_VEHICLE_DOORS_LOCKED, &[v[0], v[1], state])?;
                    Ok(if m == M::Lock {
                        "doors locked"
                    } else {
                        "doors unlocked"
                    }
                    .into())
                }
                M::Lights => {
                    let (_, v) = self.need_vehicle()?;
                    // ViceMenu menu.cpp:493-494: 3 on, 0 normal; 1 off (the earlier games' value).
                    let state = [0u64, 3, 1][(num(M::Lights) as usize).min(2)];
                    self.call(N::SET_VEHICLE_LIGHTS, &[v[0], v[1], state])?;
                    Ok(format!("lights state {state}"))
                }
                M::WindowsDown => {
                    let (_, v) = self.need_vehicle()?;
                    self.call(N::ROLL_DOWN_WINDOWS, &[v[0], v[1]])?;
                    Ok("windows down".into())
                }
                M::WindowsUp => {
                    let (_, v) = self.need_vehicle()?;
                    for w in 0..8u64 {
                        self.call(N::ROLL_UP_WINDOW, &[v[0], v[1], w])?;
                    }
                    Ok("windows up".into())
                }
                M::Jump => {
                    let (_, v) = self.need_vehicle()?;
                    let speed = out_f(&self.call(N::GET_ENTITY_SPEED, &[v[0], v[1]])?);
                    // ViceMenu menu.cpp:480.
                    self.launch(v, if speed.is_finite() { speed } else { 0.0 }, 9.0)?;
                    Ok("vehicle jump".into())
                }
                M::Stop => {
                    let (_, v) = self.need_vehicle()?;
                    self.call(N::SET_VEHICLE_FORWARD_SPEED, &[v[0], v[1], f(0.0), 0])?;
                    Ok("vehicle stopped".into())
                }
                M::SpeedLimit => {
                    let (_, v) = self.need_vehicle()?;
                    let limit = num(M::SpeedLimit).max(0.0);
                    self.call(N::SET_VEHICLE_MAX_SPEED, &[v[0], v[1], f(limit)])?;
                    Ok(if limit == 0.0 {
                        "top speed limit off".into()
                    } else {
                        format!("top speed limited to {limit:.0} m/s")
                    })
                }
                M::Dirt => {
                    let (_, v) = self.need_vehicle()?;
                    let dirt = num(M::Dirt).clamp(0.0, 15.0);
                    self.call(N::SET_VEHICLE_DIRT_LEVEL, &[v[0], v[1], f(dirt)])?;
                    Ok(format!("dirt {dirt:.0}"))
                }
                M::EnterNearest => {
                    let me = self.ped_h()?;
                    let at = self.coords_of(me)?;
                    let v = self
                        .closest_vehicle(at, 50.0)
                        .ok_or("no vehicle within 50 m")?;
                    // Driver's seat -1 (ViceMenu menu.cpp:149).
                    self.call(
                        N::SET_PED_INTO_VEHICLE,
                        &[me[0], me[1], v[0], v[1], u64::from(-1i32 as u32)],
                    )?;
                    Ok("put in the nearest vehicle".into())
                }
                M::Explode => {
                    let (_, v) = self.need_vehicle()?;
                    // ViceMenu menu.cpp:508: (vehicle, true, false, no culprit).
                    self.call(N::EXPLODE_VEHICLE, &[v[0], v[1], 1, 0, 0, 0])?;
                    Ok("vehicle exploded".into())
                }
                M::Nitrous if value == Value::Bool(true) => {
                    let (_, v) = self.need_vehicle()?;
                    // gta6master `src/trainer_features.cpp:161-165` (install) and `:176` (fill).
                    self.call(
                        N::VEHICLE_PART_ADD,
                        &[v[0], v[1], u64::from(nat::NITRO_PART)],
                    )?;
                    self.call(N::NITRO_FILL, &[v[0], v[1], f(1.0)])?;
                    Ok(format!(
                        "nitrous part {:#010x} asked for and filled (kept full while you drive it)",
                        nat::NITRO_PART
                    ))
                }
                M::Forward50 | M::Up10 | M::Down10 => {
                    let e = self.mover_h()?;
                    let by = match m {
                        M::Forward50 => [0.0, 50.0, 0.0],
                        M::Up10 => [0.0, 0.0, 10.0],
                        _ => [0.0, 0.0, -10.0],
                    };
                    // ViceMenu `step` (menu.cpp:206-210).
                    let to = self.offset_of(e, by)?;
                    self.put(e, to)?;
                    Ok(format!(
                        "moved to ({:.1}, {:.1}, {:.1})",
                        to[0], to[1], to[2]
                    ))
                }
                M::GoOther => {
                    let r = self.call(N::VI_GET_SECONDARY_PLAYER_PED, &[])?;
                    let o = nonzero([r[0], r[1]]).ok_or("the other character is not available")?;
                    let p = self.coords_of(o)?;
                    // ViceMenu menu.cpp:165: a parked character sits off the map.
                    if !(-100.0..=3000.0).contains(&p[2]) {
                        return Err("the other character is parked off the map".into());
                    }
                    let to = self.offset_of(o, [0.0, -2.5, 0.0])?;
                    self.put(self.mover_h()?, to)?;
                    Ok("went to the other character".into())
                }
                M::BringOther => {
                    let r = self.call(N::VI_GET_SECONDARY_PLAYER_PED, &[])?;
                    let o = nonzero([r[0], r[1]]).ok_or("the other character is not available")?;
                    let to = self.offset_of(self.ped_h()?, [0.0, 2.5, 0.0])?;
                    self.put(o, to)?;
                    Ok("brought the other character".into())
                }
                M::Save(i) => {
                    let p = self.coords_of(self.mover_h()?)?;
                    SAVED.lock().unwrap_or_else(|e| e.into_inner())[i.min(1)] = Some(p);
                    Ok(format!(
                        "position {} saved ({:.1}, {:.1}, {:.1})",
                        i + 2,
                        p[0],
                        p[1],
                        p[2]
                    ))
                }
                M::Load(i) => {
                    let p = SAVED.lock().unwrap_or_else(|e| e.into_inner())[i.min(1)]
                        .ok_or("nothing saved in that slot yet")?;
                    self.put(self.mover_h()?, p)?;
                    Ok(format!("back to position {}", i + 2))
                }
                M::Sunrise => {
                    self.call(N::SET_CLOCK_TIME, &[6, 0, 0, 0])?;
                    Ok("time 6:00".into())
                }
                M::Gravity => {
                    let level = (num(M::Gravity) as usize).min(3);
                    self.call(N::SET_GRAVITY_LEVEL, &[level as u64])?;
                    Ok(format!("gravity {}", GRAVITY_LABELS[level]))
                }
                // v0.5.6: the state is read back from the rows themselves; what holds it is in [Game::keep_more].
                M::TrafficOn | M::PedsOn | M::Traffic | M::Peds => {
                    if !on(M::TrafficOn) || !on(M::PedsOn) {
                        population::sweep_now();
                    }
                    let level = |is_on: bool, m: M| {
                        is_on.then(|| LEVEL_LABELS[(num(m) as usize).min(2)])
                    };
                    Ok(population::state_line(
                        level(on(M::TrafficOn), M::Traffic),
                        level(on(M::PedsOn), M::Peds),
                    ))
                }
                M::Rain => {
                    self.call(N::SET_RAIN, &[f(num(M::Rain).clamp(0.0, 1.0))])?;
                    Ok(format!("rain {:.2}", num(M::Rain)))
                }
                M::Wind => {
                    self.call(N::SET_WIND_SPEED, &[f(num(M::Wind).clamp(0.0, 12.0))])?;
                    Ok(format!("wind {:.0} m/s", num(M::Wind)))
                }
                M::ClearEffects => self
                    .call(N::CLEAR_TIMECYCLE_MODIFIER, &[])
                    .map(|_| "screen effects cleared".into()),
                M::StopShake => self
                    .call(N::STOP_GAMEPLAY_CAM_SHAKING, &[1])
                    .map(|_| "camera shake stopped".into()),
                M::NextRadio => self
                    .call(N::SKIP_RADIO_FORWARD, &[])
                    .map(|_| "next radio track".into()),
                M::Info(i) => {
                    let line = self.info_line(i)?;
                    knobs::notify(line.clone(), false);
                    Ok(line)
                }
                M::Attribute(c, a) => {
                    let rank = ATTR[c * 4 + a].load(Ordering::Relaxed).min(100);
                    self.set_attribute(c, a, rank)
                }
                M::SpawnClean => {
                    let line = format!(
                        "spawnclean: {} (vehicles the trainer spawns are cleaned when they show up)",
                        if spawn_clean() { "on" } else { "off" }
                    );
                    log(&line);
                    Ok(line)
                }
                M::RemoveTracker => {
                    let (_, v) = self.need_vehicle()?;
                    let line = self.clean_vehicle(v, "spawnclean", "remove tracker")?;
                    knobs::notify(
                        "Tracker removal asked of the game (see ghst-trainer.log)",
                        false,
                    );
                    Ok(line)
                }
                M::Register => {
                    let (_, v) = self.need_vehicle()?;
                    let (ok, line) = self.register_vehicle(v)?;
                    knobs::notify(
                        if ok {
                            "Registered: not stolen, owned by you; garage record link in the register: lines of ghst-trainer.log"
                        } else {
                            "Register did not take (see register: in ghst-trainer.log)"
                        },
                        !ok,
                    );
                    Ok(line)
                }
                // Toggles and per-frame numbers: switched on here, kept up in [`Game::keep_more`].
                _ => {
                    let state = match value {
                        Value::Bool(true) => "on",
                        Value::Bool(false) => "off",
                        _ => "set",
                    };
                    if matches!(value, Value::Bool(true)) || number_slot(m).is_some() {
                        self.hold(m, true, true)?;
                    }
                    Ok(format!("{m:?} {state}"))
                }
            }
        }
    }

    /// An Info page line.
    ///
    /// # Safety
    /// As [`Game::call`].
    unsafe fn info_line(&self, i: usize) -> Result<String, String> {
        // SAFETY: forwarded.
        unsafe {
            Ok(match i {
                0 => {
                    let p = self.coords_of(self.mover_h()?)?;
                    format!("Position {:.2} {:.2} {:.2}", p[0], p[1], p[2])
                }
                1 => {
                    let e = self.mover_h()?;
                    let s = out_f(&self.call(N::GET_ENTITY_SPEED, &[e[0], e[1]])?);
                    format!("Speed {:.0} km/h ({s:.1} m/s)", s * 3.6)
                }
                2 => {
                    let me = self.ped_h()?;
                    let hp = out_i(&self.call(N::GET_ENTITY_HEALTH, &[me[0], me[1]])?);
                    let max = out_i(&self.call(N::GET_ENTITY_MAX_HEALTH, &[me[0], me[1], 0])?);
                    format!("Health {hp} / {max}")
                }
                3 => {
                    let me = self.ped_h()?;
                    let w = out_i(&self.call(N::GET_PLAYER_WANTED_LEVEL, &[me[0], me[1]])?);
                    let max = out_i(&self.call(N::GET_MAX_WANTED_LEVEL, &[])?);
                    format!("Wanted level {w} (most {max})")
                }
                _ => format!(
                    "{:.0} game updates per second",
                    FPS.lock().unwrap_or_else(|e| e.into_inner()).2
                ),
            })
        }
    }

    /// gta6master's attribute ranks (`src/player_progress.cpp:22-27, 162-174`): the rank for the attribute and its
    /// pair (+30), then the two statistics behind it.
    ///
    /// # Safety
    /// As [`Game::call`].
    unsafe fn set_attribute(
        &self,
        character: usize,
        attribute: usize,
        rank: u32,
    ) -> Result<String, String> {
        const CHARACTERS: [u32; 2] = [0x2FE5_AF54, 0x257E_5BAC];
        const SCOPES: [u32; 2] = [0xB363_4B85, 0x2535_0E5C];
        const ITEMS: [u32; 4] = [0x9DCA_FF51, 0xBCE5_4899, 0x5370_CE85, 0x3FCF_821A];
        const KINDS: [u32; 2] = [0xE118_B47E, 0x87F4_1B44];
        #[repr(C, align(16))]
        struct StatId {
            kind: u32,
            item: u32,
            scope: u32,
            index: i32,
        }
        let (c, a) = (character.min(1), attribute.min(3));
        // SAFETY: forwarded; the rank native takes three ints, STAT_ID_SET_INT a pointer to the id and a value.
        unsafe {
            self.call(
                N::ATTRIBUTE_RANK_SET,
                &[u64::from(CHARACTERS[c]), a as u64, u64::from(rank)],
            )?;
            self.call(
                N::ATTRIBUTE_RANK_SET,
                &[u64::from(CHARACTERS[c]), a as u64 + 30, u64::from(rank)],
            )?;
            for kind in KINDS {
                let id = StatId {
                    kind,
                    item: ITEMS[a],
                    scope: SCOPES[c],
                    index: -1,
                };
                let ok = self.call(N::STAT_ID_SET_INT, &[&raw const id as u64, u64::from(rank)])?
                    [0]
                    & 0xFF
                    != 0;
                if !ok {
                    return Err(format!(
                        "the game refused the {} statistic",
                        ATTRIBUTE_LABELS[a]
                    ));
                }
            }
        }
        Ok(format!(
            "{} {} rank {rank}",
            ["Lucia", "Jason"][c],
            ATTRIBUTE_LABELS[a]
        ))
    }

    /// Gives a held row's state once (`on`), or undoes it. `slow` is the 500 ms group.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn hold(&self, m: M, on: bool, slow: bool) -> Result<(), String> {
        if missing(self, m).is_some() {
            return Ok(());
        }
        let b = u64::from(on);
        // SAFETY: natives found by hash, each with its NativeDB slots; ViceMenu's held states (menu.cpp:308-373).
        unsafe {
            match m {
                M::Invisible if slow => {
                    let me = self.ped_h()?;
                    self.call(N::SET_ENTITY_VISIBLE, &[me[0], me[1], u64::from(!on)])?;
                }
                M::PoliceIgnore if slow => {
                    let me = self.ped_h()?;
                    self.call(N::SET_POLICE_IGNORE_PLAYER, &[me[0], me[1], b])?;
                }
                M::EveryoneIgnore if slow => {
                    let me = self.ped_h()?;
                    self.call(N::SET_EVERYONE_IGNORE_PLAYER, &[me[0], me[1], b])?;
                }
                M::Freeze if slow => {
                    let me = self.ped_h()?;
                    self.call(N::FREEZE_ENTITY_POSITION, &[me[0], me[1], b])?;
                }
                M::Breath if slow => {
                    let me = self.ped_h()?;
                    // gta6master trainer_features.cpp:266 (100000 on); 10 s off, the earlier games' default.
                    self.call(
                        N::SET_PED_MAX_TIME_UNDERWATER,
                        &[me[0], me[1], f(if on { 100_000.0 } else { 10.0 })],
                    )?;
                }
                M::Seatbelt if slow => {
                    let me = self.ped_h()?;
                    self.call(N::SET_PED_CAN_BE_KNOCKED_OFF_VEHICLE, &[me[0], me[1], b])?;
                }
                M::Tyres if slow => {
                    let (_, v) = self.need_vehicle()?;
                    self.call(
                        N::SET_VEHICLE_TYRES_CAN_BURST,
                        &[v[0], v[1], u64::from(!on)],
                    )?;
                }
                M::AutoRepair if slow && on => {
                    let (_, v) = self.need_vehicle()?;
                    // v0.5.8: repaired only when it is damaged, and at most once a second (v0.5.7 ran
                    // SET_VEHICLE_FIXED on the car every half second, drifting or not).
                    if self.vehicle_damaged(v) && repair_due(Instant::now()) {
                        crate::log::breadcrumb(
                            "auto repair: repairing the vehicle you're in (it was damaged)",
                        );
                        self.repair_natives(v)?;
                    }
                    // v0.5.5: no damage at all, the vehicle's own god mode (not the player's): invincible, and
                    // tyres that can't burst. A new vehicle gets both within half a second of sitting in it.
                    self.call(N::SET_ENTITY_INVINCIBLE, &[v[0], v[1], 1])?;
                    let _ = self.call(N::SET_VEHICLE_TYRES_CAN_BURST, &[v[0], v[1], 0]);
                }
                M::AutoRepair if slow => {
                    // Turned off: the vehicle takes damage again, unless its own rows still ask for it.
                    let (_, v) = self.need_vehicle()?;
                    if super::viper::value(super::viper::Feat::VehicleGod) != Value::Bool(true) {
                        self.call(N::SET_ENTITY_INVINCIBLE, &[v[0], v[1], 0])?;
                    }
                    if !self::on(M::Tyres) {
                        let _ = self.call(N::SET_VEHICLE_TYRES_CAN_BURST, &[v[0], v[1], 1]);
                    }
                }
                M::VehInvisible if slow => {
                    let (_, v) = self.need_vehicle()?;
                    self.call(N::SET_ENTITY_VISIBLE, &[v[0], v[1], u64::from(!on)])?;
                }
                M::Nitrous if slow && on => {
                    let (_, v) = self.need_vehicle()?;
                    self.call(N::NITRO_FILL, &[v[0], v[1], f(1.0)])?;
                }
                M::NoCops if slow => {
                    self.call(N::SET_CREATE_RANDOM_COPS, &[u64::from(!on)])?;
                }
                M::NoTrains if slow => {
                    self.call(N::SET_RANDOM_TRAINS, &[u64::from(!on)])?;
                }
                M::NoBoats if slow => {
                    self.call(N::SET_RANDOM_BOATS, &[u64::from(!on)])?;
                }
                M::Noclip => self.noclip(on)?,
                M::SuperJump if on => {
                    let me = self.ped_h()?;
                    let jumping = self.call(N::IS_PED_JUMPING, &[me[0], me[1]])?[0] & 0xFF != 0;
                    // ViceMenu menu.cpp:290-295: once per jump.
                    if jumping && !JUMPED.load(Ordering::Relaxed) {
                        self.launch(me, 8.0, 16.0)?;
                    }
                    JUMPED.store(jumping, Ordering::Relaxed);
                }
                M::Explosive | M::OneShot if on => self.aimed_shot(m)?,
                M::PedsFlee if on => {
                    let me = self.ped_h()?;
                    self.call(N::SET_ALL_RANDOM_PEDS_FLEE_THIS_FRAME, &[me[0], me[1]])?;
                }
                M::Nos if on => self.nos()?,
                M::Juggernaut => self.juggernaut(on)?,
                _ => {}
            }
        }
        Ok(())
    }

    /// ViceMenu's noclip (menu.cpp:265-288): frozen, no collision, moved along the camera's view.
    ///
    /// # Safety
    /// As [`Game::call`].
    unsafe fn noclip(&self, on: bool) -> Result<(), String> {
        // SAFETY: forwarded; natives with their NativeDB slots.
        unsafe {
            let e = self.mover_h()?;
            if !on {
                self.call(N::FREEZE_ENTITY_POSITION, &[e[0], e[1], 0])?;
                self.call(N::SET_ENTITY_COLLISION, &[e[0], e[1], 1, 1, 0])?;
                return Ok(());
            }
            self.call(N::FREEZE_ENTITY_POSITION, &[e[0], e[1], 1])?;
            self.call(N::SET_ENTITY_COLLISION, &[e[0], e[1], 0, 0, 0])?;
            let p = self.coords_of(e)?;
            let c = out_v3(&self.call(N::GET_GAMEPLAY_CAM_COORD, &[])?);
            let d = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
            let len = len3(d);
            if !(0.01..1.0e4).contains(&len) {
                return Ok(());
            }
            let dt = out_f(&self.call(N::GET_FRAME_TIME, &[])?).clamp(0.0, 0.2);
            let speed = if key_down(0x10) { 60.0 } else { 15.0 } * dt;
            let fwd = f32::from(u8::from(key_down(b'W'))) - f32::from(u8::from(key_down(b'S')));
            let up = f32::from(u8::from(key_down(0x20))) - f32::from(u8::from(key_down(0x11)));
            if fwd == 0.0 && up == 0.0 {
                return Ok(());
            }
            let to = [
                p[0] + d[0] / len * fwd * speed,
                p[1] + d[1] / len * fwd * speed,
                p[2] + d[2] / len * fwd * speed + up * speed,
            ];
            self.put(e, to)
        }
    }

    /// ViceMenu's explosive bullets / one-shot kills (menu.cpp:297-306): what the player aims at while shooting.
    ///
    /// # Safety
    /// As [`Game::call`].
    unsafe fn aimed_shot(&self, m: M) -> Result<(), String> {
        // SAFETY: forwarded; the aim native writes an entity reference (two slots) through the pointer given.
        unsafe {
            let me = self.ped_h()?;
            if self.call(N::IS_PED_SHOOTING, &[me[0], me[1]])?[0] & 0xFF == 0 {
                return Ok(());
            }
            let player = self.call(N::GET_PLAYER_INDEX, &[])?[0] & 0xFFFF_FFFF;
            #[repr(C, align(16))]
            struct Out([u64; 4]);
            let mut target = Out([0; 4]);
            let aiming = self.call(
                N::GET_ENTITY_PLAYER_IS_FREE_AIMING_AT,
                &[player, target.0.as_mut_ptr() as u64],
            )?[0]
                & 0xFF
                != 0;
            let t = [target.0[0], target.0[1]];
            if !aiming || t == [0, 0] {
                return Ok(());
            }
            if m == M::OneShot && self.call(N::IS_ENTITY_A_PED, &[t[0], t[1]])?[0] & 0xFF != 0 {
                self.call(N::SET_ENTITY_HEALTH, &[t[0], t[1], 0, me[0], me[1], 0, 0])?;
            }
            if m == M::Explosive {
                let s = v3(self.coords_of(t)?);
                self.call(N::ADD_EXPLOSION, &[s[0], s[1], 2, f(1.0), 1, 0, f(0.5)])?;
            }
        }
        Ok(())
    }

    /// NOS: while the key is held in a vehicle, more forward speed each update.
    ///
    /// # Safety
    /// As [`Game::call`].
    unsafe fn nos(&self) -> Result<(), String> {
        if !key_down(super::viper::config().nos_key) {
            return Ok(());
        }
        // SAFETY: forwarded.
        unsafe {
            let (_, v) = self.need_vehicle()?;
            let speed = out_f(&self.call(N::GET_ENTITY_SPEED, &[v[0], v[1]])?);
            if !speed.is_finite() {
                return Ok(());
            }
            let to = (speed + num(M::NosStrength).clamp(1.0, 10.0) * NOS_STEP).min(NOS_TOP);
            self.call(N::SET_VEHICLE_FORWARD_SPEED, &[v[0], v[1], f(to), 0])?;
        }
        Ok(())
    }

    /// JUGGERNAUT: the player's vehicle takes no damage, and the vehicles around it (four probes, 8 m) are thrown
    /// away from it; a hit that slowed it gives its speed back. Mission vehicles are left alone.
    ///
    /// # Safety
    /// As [`Game::call`].
    unsafe fn juggernaut(&self, on: bool) -> Result<(), String> {
        let frame = super::FRAMES.load(Ordering::Relaxed);
        // SAFETY: forwarded; natives with their NativeDB slots.
        unsafe {
            let me = self.ped_h()?;
            let Some(v) = self.vehicle_h(me) else {
                return Ok(());
            };
            if !on {
                self.call(N::SET_ENTITY_CAN_BE_DAMAGED, &[v[0], v[1], 1])?;
                self.call(N::SET_VEHICLE_CAN_BE_VISIBLY_DAMAGED, &[v[0], v[1], 1])?;
                return Ok(());
            }
            if frame.is_multiple_of(30) {
                self.call(N::SET_ENTITY_INVINCIBLE, &[v[0], v[1], 1])?;
                self.call(N::SET_ENTITY_CAN_BE_DAMAGED, &[v[0], v[1], 0])?;
                self.call(N::SET_VEHICLE_CAN_BE_VISIBLY_DAMAGED, &[v[0], v[1], 0])?;
            }
            let here = self.coords_of(v)?;
            let speed = out_f(&self.call(N::GET_ENTITY_SPEED, &[v[0], v[1]])?);
            let strength = num(M::JuggernautStrength);
            let mut state = JUGGER.lock().unwrap_or_else(|e| e.into_inner());
            state.1.retain(|(_, at)| frame < at + JUGGERNAUT_AGAIN);
            let mut thrown = false;
            for probe in PROBES {
                let at = self.offset_of(v, probe)?;
                let Some(other) = self.closest_vehicle(at, PROBE_RADIUS) else {
                    continue;
                };
                if other == v || state.1.iter().any(|(h, _)| *h == other) {
                    continue;
                }
                if self.call(N::IS_ENTITY_A_MISSION_ENTITY, &[other[0], other[1]])?[0] & 0xFF != 0 {
                    continue;
                }
                let Ok(there) = self.coords_of(other) else {
                    continue;
                };
                let Some(push) = juggernaut_push(here, there, strength) else {
                    continue;
                };
                let s = v3(push);
                // A body at rest ignores pushes until it is woken (VIper `Entity::activate_physics`, `query.rs:126-129`);
                // v0.4.2 pushed parked and idle cars without waking them.
                self.call(N::ACTIVATE_PHYSICS, &[other[0], other[1]])?;
                // (entity, impulse 1, force, false, world direction, force scaled by mass, true).
                self.call(
                    N::APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS,
                    &[other[0], other[1], 1, s[0], s[1], 0, 0, 1, 1],
                )?;
                state.1.push((other, frame));
                thrown = true;
                if JUGGER_LOGS.fetch_add(1, Ordering::Relaxed) < JUGGER_LOG_MAX {
                    log(&format!(
                        "update {frame}: juggernaut: pushed vehicle {other:x?} at {:.1} m by ({:.1}, {:.1}, {:.1}), woken first; yours at speed {speed:.1}",
                        ((there[0] - here[0]).powi(2) + (there[1] - here[1]).powi(2)).sqrt(),
                        push[0],
                        push[1],
                        push[2]
                    ));
                }
            }
            if thrown && speed.is_finite() && state.0 > speed + 1.0 {
                self.call(N::SET_VEHICLE_FORWARD_SPEED, &[v[0], v[1], f(state.0), 0])?;
            } else if speed.is_finite() {
                state.0 = speed;
            }
        }
        Ok(())
    }

    /// Keeps the held rows up: every update for the per-frame ones, every 500 ms (about 15 updates) for the rest;
    /// undoes rows turned off.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn keep_more(&self, frame: u64) {
        {
            let mut fps = FPS.lock().unwrap_or_else(|e| e.into_inner());
            let now = Instant::now();
            match fps.1 {
                Some(at) if now.duration_since(at).as_secs_f32() >= 1.0 => {
                    fps.2 = (frame - fps.0) as f32 / now.duration_since(at).as_secs_f32();
                    *fps = (frame, Some(now), fps.2);
                }
                None => *fps = (frame, Some(now), 0.0),
                _ => {}
            }
        }
        let undo: Vec<M> = std::mem::take(&mut *UNDO.lock().unwrap_or_else(|e| e.into_inner()));
        for m in undo {
            // SAFETY: forwarded from this function's contract.
            if let Err(why) = unsafe { self.hold(m, false, true) } {
                log(&format!("update {frame}: {m:?} off: {why}"));
            }
        }
        let slow = frame >= SLOW_AT.load(Ordering::Relaxed) + 15;
        if slow {
            SLOW_AT.store(frame, Ordering::Relaxed);
        }
        for (i, held) in ON.iter().enumerate() {
            if !held.load(Ordering::Relaxed) {
                continue;
            }
            let Some(m) = ALL_HELD.iter().copied().find(|m| slot(*m) == Some(i)) else {
                continue;
            };
            // SAFETY: forwarded. Failures (no vehicle now) are expected; not logged each frame.
            if let Err(why) = unsafe { self.hold(m, true, slow) }
                && m == M::Juggernaut
                && JUGGER_ERRS.fetch_add(1, Ordering::Relaxed) < JUGGER_LOG_MAX
            {
                log(&format!("update {frame}: juggernaut: {why}"));
            }
        }
        // ViceMenu menu.cpp:313-323, 332-335: the per-frame multipliers.
        // v0.5.5: traffic and people are separate. Off means density 0; on means the level (Medium = 1.0, the game's
        // own, so nothing is overridden until a row is changed). Re-applied every frame.
        // v0.5.6: the density natives only change what the game makes next, never what is already there, so while a
        // row is off the ambient range is held at 0 too and a throttled sweep removes the ambient cars or people that
        // are in reach (Kerosene's Density None, MIT; see [population]).
        let traffic_off = !on(M::TrafficOn);
        let peds_off = !on(M::PedsOn);
        let traffic = density(!traffic_off, num(M::Traffic));
        let peds = density(!peds_off, num(M::Peds));
        // SAFETY: forwarded; each takes one float.
        unsafe {
            if (traffic - 1.0).abs() > 1e-3 && missing(self, M::Traffic).is_none() {
                for n in [
                    N::SET_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME,
                    N::SET_RANDOM_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME,
                    N::SET_PARKED_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME,
                ] {
                    let _ = self.call(n, &[f(traffic.max(0.0))]);
                }
                if traffic_off {
                    let _ = self.call(
                        N::SET_AMBIENT_VEHICLE_RANGE_MULTIPLIER_THIS_FRAME,
                        &[f(0.0)],
                    );
                }
            }
            if (peds - 1.0).abs() > 1e-3 && missing(self, M::Peds).is_none() {
                for n in [
                    N::SET_PED_DENSITY_MULTIPLIER_THIS_FRAME,
                    N::SET_SCENARIO_PED_DENSITY_MULTIPLIER_THIS_FRAME,
                ] {
                    let _ = self.call(n, &[f(peds.max(0.0))]);
                }
                if peds_off {
                    let _ = self.call(
                        N::SET_AMBIENT_PED_DENSITY_MULTIPLIER_THIS_FRAME,
                        &[f(0.0)],
                    );
                }
            }
            // v0.5.8: fewer cars made in the first place, so the sweep has less to remove (Kerosene's Density None
            // switches the random trains and boats off too, MIT). Parked-car generators around you are off while
            // Traffic is; all of them, trains and boats come back when it is on again.
            self.keep_spawns_down(traffic_off, slow);
            if (traffic_off || peds_off) && population::take_sweep_slot(Instant::now()) {
                match self.sweep_population(traffic_off, peds_off) {
                    Ok(swept) => {
                        for line in population::note_sweep(swept, Instant::now()) {
                            log(&line);
                        }
                    }
                    Err(why) if SWEEP_ERRS.fetch_add(1, Ordering::Relaxed) < SWEEP_ERR_LOG_MAX => {
                        let row = if traffic_off { "traffic" } else { "peds" };
                        log(&format!("{row}: sweep not done: {why}"));
                    }
                    Err(_) => {}
                }
            }
            if FAST_RUN_HELD.load(Ordering::Relaxed)
                && let Ok(me) = self.ped_h()
            {
                let _ = self.call(
                    N::SET_PED_MOVE_RATE_OVERRIDE,
                    &[me[0], me[1], f(super::viper::FAST_RUN)],
                );
            }
            if SLOW_HELD.load(Ordering::Relaxed) {
                let _ = self.call(N::SET_TIME_SCALE, &[f(super::viper::SLOW)]);
            }
            let power = num(M::Power);
            if ((power - 1.0).abs() > 1e-3 || POWER_DIRTY.swap(false, Ordering::Relaxed))
                && missing(self, M::Power).is_none()
                && let Ok((_, v)) = self.need_vehicle()
            {
                let _ = self.call(
                    N::SET_VEHICLE_CHEAT_POWER_INCREASE,
                    &[v[0], v[1], f(power.clamp(1.0, 50.0))],
                );
            }
        }
    }
}

/// Every held toggle (for [`Game::keep_more`]).
const ALL_HELD: [M; 20] = [
    M::Invisible,
    M::PoliceIgnore,
    M::EveryoneIgnore,
    M::SuperJump,
    M::Noclip,
    M::Freeze,
    M::Breath,
    M::Explosive,
    M::OneShot,
    M::Tyres,
    M::AutoRepair,
    M::VehInvisible,
    M::Seatbelt,
    M::Nos,
    M::Juggernaut,
    M::NoCops,
    M::NoTrains,
    M::NoBoats,
    M::PedsFlee,
    M::Nitrous,
];

/// The rows and where each goes in this run, for the log.
pub fn report(game: &Game) -> Vec<String> {
    let mut out = Vec::new();
    for page in leonida_menu::tree::pages() {
        for item in page.items {
            if let Some(m) = feat(item.id) {
                out.push(match missing(game, m) {
                    None => format!(
                        "{}: on (natives {})",
                        item.id,
                        natives(m)
                            .iter()
                            .map(|n| n.name)
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    Some(why) => format!(
                        "{}: MAY NOT WORK (orange star, nothing called): {why}",
                        item.id
                    ),
                });
            } else if no_native(item.id) {
                out.push(format!(
                    "{}: MAY NOT WORK (orange star, nothing called): {}",
                    item.id,
                    no_native_why(item.id).unwrap_or(NO_NATIVE)
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neon_and_light_colour_rows_are_no_longer_dimmed_and_go_to_the_kit() {
        for id in [
            "custom.neon_front",
            "custom.neon_sides",
            "custom.neon_rear",
            "custom.light_colour",
        ] {
            assert!(!no_native(id), "{id}");
            assert!(super::super::kit::feat(id).is_some(), "{id}");
        }
        assert!(
            !no_native("custom.neon_colour")
                && super::super::kit::feat("custom.neon_colour").is_some()
        );
        assert!(feat("more.neon").is_none() && feat("more.light_colour").is_none());
        assert!(!no_native("custom.tint"));
        assert!(!no_native("player.god"));
    }

    #[test]
    fn every_v040_row_is_routed_and_every_held_toggle_has_its_own_slot() {
        let pages = leonida_menu::tree::pages();
        for item in pages.iter().flat_map(|p| p.items.iter()) {
            if item.id.starts_with("more.")
                || item.id.starts_with("info.")
                || item.id.starts_with("attr.")
            {
                assert!(feat(item.id).is_some(), "{} has no route", item.id);
            }
            if item.id.starts_with("custom.") {
                assert!(
                    !no_native(item.id) && super::super::kit::feat(item.id).is_some(),
                    "{} must be enabled and routed to the kit",
                    item.id
                );
            }
        }
        let mut seen = [false; SLOTS];
        for m in ALL_HELD {
            let i = slot(m).unwrap();
            assert!(!seen[i], "{m:?}");
            seen[i] = true;
        }
    }

    #[test]
    fn every_row_names_natives_of_the_right_shape() {
        let pages = leonida_menu::tree::pages();
        for item in pages.iter().flat_map(|p| p.items.iter()) {
            let Some(m) = feat(item.id) else { continue };
            for n in natives(m) {
                assert!(n.slots <= 32 && n.hash != 0, "{}", n.name);
            }
        }
    }

    #[test]
    fn traffic_and_pedestrians_are_separate_and_start_on_at_the_games_own_density() {
        assert_eq!(LEVEL_DENSITY, [0.3, 1.0, 2.0]);
        assert_eq!(LEVEL_LABELS, ["Low", "Medium", "High"]);
        start_population();
        assert!(on(M::TrafficOn) && on(M::PedsOn), "both on at every start");
        assert_eq!(value(M::Traffic), Value::Index(1), "Medium");
        assert_eq!(value(M::Peds), Value::Index(1), "Medium");
        // Medium and on: the game's own density, nothing overridden.
        assert_eq!(density(true, num(M::Traffic)), 1.0);
        assert_eq!(density(true, 0.0), 0.3);
        assert_eq!(density(true, 2.0), 2.0);
        assert_eq!(
            density(false, 2.0),
            0.0,
            "off means none, whatever the level"
        );
        assert_eq!(feat("more.traffic_on"), Some(M::TrafficOn));
        assert_eq!(feat("more.peds_on"), Some(M::PedsOn));
        assert_eq!(feat("more.traffic_level"), Some(M::Traffic));
        assert_eq!(feat("more.peds_level"), Some(M::Peds));
        assert_eq!(feat("more.population"), None);
        assert_eq!(feat("more.no_npcs"), None);
        // The two are independent: traffic off leaves people at their level.
        ask(M::TrafficOn, Value::Bool(false)).unwrap();
        ask(M::Peds, Value::Index(2)).unwrap();
        assert_eq!(density(on(M::TrafficOn), num(M::Traffic)), 0.0);
        assert_eq!(density(on(M::PedsOn), num(M::Peds)), 2.0);
        assert!(every_frame());
        ask(M::TrafficOn, Value::Bool(true)).unwrap();
        ask(M::Peds, Value::Index(1)).unwrap();
        ask(M::Traffic, Value::Index(0)).unwrap();
        assert_eq!(value(M::Traffic), Value::Index(0), "Low is a real 0");
        ask(M::Traffic, Value::Index(1)).unwrap();
    }

    #[test]
    fn auto_repair_repairs_a_damaged_vehicle_at_most_once_a_second() {
        // v0.5.8: a whole vehicle is left alone; any health below 990, or one that is not a number, is damaged
        assert!(!damaged(&[Some(1000.0), Some(1000.0), Some(1000.0)]));
        assert!(
            !damaged(&[Some(1000.0), None, Some(995.0)]),
            "one reader missing"
        );
        assert!(damaged(&[Some(1000.0), Some(400.0), Some(1000.0)]));
        assert!(damaged(&[Some(f32::NAN), Some(1000.0), Some(1000.0)]));
        assert!(
            damaged(&[None, None, None]),
            "no reader at all: repaired (rate limited)"
        );
        let t0 = Instant::now();
        assert!(repair_due(t0));
        assert!(!repair_due(t0 + std::time::Duration::from_millis(500)));
        assert!(repair_due(t0 + REPAIR_EVERY));
    }

    #[test]
    fn juggernaut_throws_away_and_up_within_reach_only() {
        let p = juggernaut_push([0.0, 0.0, 0.0], [3.0, 4.0, 0.0], 5.0).unwrap();
        assert!(p[0] > 0.0 && p[1] > 0.0 && p[2] > 0.0);
        assert!(
            (p[0] / p[1] - 0.75).abs() < 1e-3,
            "straight away from the player"
        );
        let strong = juggernaut_push([0.0, 0.0, 0.0], [3.0, 4.0, 0.0], 10.0).unwrap();
        assert!(strong[0] > p[0]);
        assert!(
            juggernaut_push([0.0, 0.0, 0.0], [9.0, 0.0, 0.0], 5.0).is_none(),
            "beyond 8 m"
        );
        assert!(
            juggernaut_push([0.0, 0.0, 0.0], [0.0, 0.0, 3.0], 5.0).is_none(),
            "straight above: no direction"
        );
    }

    #[test]
    fn numbers_keep_their_defaults_until_set_and_a_real_zero_reads_as_zero() {
        assert_eq!(value(M::NosStrength), Value::Number(5.0));
        // v0.5.5: Traffic level is a Low / Medium / High choice; Medium (1) is the default.
        assert_eq!(value(M::Traffic), Value::Index(1));
        ask(M::Traffic, Value::Index(0)).unwrap();
        assert_eq!(value(M::Traffic), Value::Index(0));
        ask(M::Traffic, Value::Index(1)).unwrap();
        assert_eq!(value(M::Traffic), Value::Index(1));
        ask(M::Gravity, Value::Index(2)).unwrap();
        assert_eq!(value(M::Gravity), Value::Index(2));
        ask(M::Gravity, Value::Index(0)).unwrap();
    }

    #[test]
    fn a_toggle_turned_off_is_queued_to_be_undone() {
        ask(M::NoCops, Value::Bool(true)).unwrap();
        assert_eq!(value(M::NoCops), Value::Bool(true));
        ask(M::NoCops, Value::Bool(false)).unwrap();
        assert!(UNDO.lock().unwrap().contains(&M::NoCops));
        UNDO.lock().unwrap().clear();
    }
}
