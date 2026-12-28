//! The trainer menu's game actions, done by the title's own code on the title's own thread (Mandy's
//! `docs/mod-menu.md`, "Game actions").
//!
//! The title has a cheat system of its own, and the functions its cheats call take plain arguments: a ped and
//! a wanted level, an hour, a weather type. `leonida_sites::sites` finds them by the patterns of their code and
//! `hook.rs` turns the title's once-a-frame call of its cheat input function into a call of [`frame_hook`]. The
//! menu (another thread) only queues a [`Request`]; the hook hands the title's deferred-call queue (the one its
//! own cheats go through) a function of ours, and that function does what was asked where the title would run
//! a cheat. Nothing of the title is called from a thread of ours.
//!
//! - On by default; `VICTORY_TRAINER_ACTIONS=0` leaves the title untouched (the menu still opens, its game
//!   items dimmed).
//! - `VICTORY_TRAINER_RUN="<s>:<command>;..."` asks for commands that many seconds after the start, for a
//!   test without the keyboard: `info`, `cheat <n>`, `wanted <n>`, `time <h> [m [s]]`, `hours <+-n>`,
//!   `pause <0|1>`, `weather <n|name|free|freeze>`, `spawn <model name|0x key>` (a vehicle of any model the
//!   title has, made by the spawn its vehicle cheats call), `god <0|1>` (the player invincible, through the
//!   title's natives found by their handlers: `leonida_sites::natives`), `teleport <x> <y> <z>` (the title's
//!   own teleport, SET_ENTITY_COORDS, in the world's coordinates; the menu's Teleport page goes there too).
//!
//! What is found and done goes to `ghst-trainer.log` beside the DLL.
//!
//! Modified 2026-11-30 for GHST Trainer 0.2.2: Teleport to waypoint and spawned vehicles on the ground ([`ground`]).
//!
//! Modified 2026-11-30 for GHST Trainer 0.2.1: the game's image is told apart by its cheat input function, not by the
//! DLL flag VIctory sets on it ([`offer_image`]); a [`watchdog`] looks for it among the loaded modules and runs a failed
//! scan again; the rows say how far start-up got ([`crate::init`]).
//!
//! Modified 2026-11-30 for GHST Trainer: VIper's rows ([`viper`]) and weather types; under the loader lock only the
//! hooked call is found and redirected, the rest is looked for on a thread of ours ([`scan`]); the nine vehicle
//! cheats' rows gave way to the model list.
//!
//! Modified 2026-11-30 for leonida-trainer: on by default; the ped-position write experiment
//! (`LEONIDA_GAME_ACTIONS_WARP`, `nudge`), `lift` and `native` were removed; spawning by model name was added
//! to the menu; the hook is installed from a DLL-load notification (`hook.rs`); the title's cheat input
//! function is called by the hook whatever else happens; the log moved beside the DLL. Original:
//! ProjectLeonida/mandy 17d47959, d3d12/apps/leonida/src/game_actions.rs (GPL-3.0-or-later).

use std::collections::VecDeque;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use leonida_menu::classes::{self, Class};
use leonida_menu::knobs;
use leonida_menu::model::Value;
use leonida_menu::tree::{MODEL_PREFIX, TIMES, WEATHERS, ped_hash};
use leonida_sites::engine::{self as engine_sites, EngineSites};
use leonida_sites::natives::{self, Natives};
use leonida_sites::pe::ImageInfo;
use leonida_sites::sites::{self as places, Site, Sites};

use crate::init::{Init, Next, Stage};
use crate::log::line as log;
use crate::mem;
use crate::place;

mod character_swap;
mod custom;
mod fixes;
mod ghost;
mod god;
mod ground;
mod gunmod;
mod heat;
mod kit;
mod more;
mod nat;
mod population;
mod risky;
mod tpveh;
mod viper;
mod viper_port;
pub use viper::configure;

/// The title's deferred call takes four words: what the function is given, the function, how its argument is
/// copied into the queue and how the copy is dropped (the pattern of `Site::Defer` fills them in that order).
#[repr(C)]
struct Closure {
    data: *mut u32,
    call: unsafe extern "win64" fn(*mut u32),
    copy: unsafe extern "win64" fn(*mut u32, *const u32),
    drop: unsafe extern "win64" fn(*mut u32),
}

/// What the menu (or the test script) asks the title's thread to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    /// One of the title's own cheats, by its number in the title's table.
    Cheat(u32),
    /// The player's wanted level; 0 clears it.
    Wanted(i32),
    /// The time of day.
    Time {
        hour: i32,
        minute: i32,
        second: i32,
    },
    /// The hour, the minute kept.
    Hour(i32),
    /// So many hours on (or back).
    Hours(i32),
    /// The clock stopped or running.
    ClockPaused(bool),
    /// The weather type with this index, kept until [`Request::WeatherFree`].
    Weather(u32),
    /// The weather forced to what it is now.
    WeatherFreeze,
    WeatherFree,
    /// A vehicle of this model key ([`model_key`]) made by the title's vehicle spawn, as its vehicle cheats make
    /// theirs (ahead of the player; the vehicle the spawn made before goes, as with the cheats).
    Spawn(u64),
    /// The player's ped invincible or not: SET_ENTITY_INVINCIBLE on PLAYER_PED_ID's reference ([`natives`]).
    God(bool),
    /// The player's ped set at a place by the title's own teleport: SET_ENTITY_COORDS on PLAYER_PED_ID's reference.
    Teleport {
        to: [f32; 3],
    },
    /// What the trainer sees of the title, into the log.
    Info,
    /// One of VIper's rows ([`viper`]), on or off for a toggle.
    Viper(viper::Feat, bool),
    /// A Character row ([`character_swap::Swap`]): the other lead, the nearest person, a ped of a model, or
    /// back to yourself.
    Character(character_swap::Swap),
    /// A formerly dimmed VIper row ([`viper_port`]).
    Port(viper_port::Extra, Value),
    /// A v0.4.0 row done with natives ([`more`]).
    More(more::M, Value),
    /// Health and armour filled: natives first, the title's cheat after ([`fixes`]).
    Heal,
    /// The vehicle whose model was asked for and held: spawned now ([`Request::Spawn`]).
    SpawnHeld(u64),
    /// Player > Money: so much story money ([`risky`]); off unless the ini allows it.
    Money(u32),
    /// Player > Clear wanted level and heat: worldsmith by worldsmithh's heat clear ([`heat`]).
    HeatClear,
    /// Player > Money > Wallet & bank status: the cash, stash, bank and total balances read ([`risky`]).
    MoneyStatus,
    /// A v0.5.4 row ([kit]): BuckMe, a car part, unlocks, my cars, fuel or undo teleport.
    Kit(kit::K),
    /// Teleport > Teleport vehicle to waypoint: the driven land vehicle to the road node nearest the waypoint ([`tpveh`]).
    TeleportVehicle,
}

/// The title's functions, each at the address its pattern gave.
struct Game {
    base: usize,
    size: usize,
    sites: Sites,
    defer: unsafe extern "win64" fn(u32, *const Closure),
    /// The title's natives by hash ([`natives::scan`]).
    natives: Natives,
    /// VIper's engine sites ([`engine_sites`]).
    engine: EngineSites,
    /// The executable is VIper's build (its timestamp), which the fixed data addresses are for.
    vipers_build: bool,
}

static GAME: OnceLock<Game> = OnceLock::new();
static QUEUE: Mutex<VecDeque<Request>> = Mutex::new(VecDeque::new());
/// Times the hook ran (the title's update steps), and times our deferred work ran: inside the hook's own call,
/// and later, at the queue's point of rest.
static FRAMES: AtomicU64 = AtomicU64::new(0);
static RAN_AT_ONCE: AtomicU64 = AtomicU64::new(0);
static RAN_LATER: AtomicU64 = AtomicU64::new(0);
static IN_HOOK: AtomicBool = AtomicBool::new(false);
/// The threads the hook and the work last ran on.
static HOOK_THREAD: AtomicU64 = AtomicU64::new(0);
static WORK_THREAD: AtomicU64 = AtomicU64::new(0);
/// A panic in our work: nothing more is done in the title.
static BROKEN: AtomicBool = AtomicBool::new(false);
/// The title's cheat input function: the hook calls it first, whatever else happens.
static CHEATS_UPDATE: AtomicUsize = AtomicUsize::new(0);
/// How far the game actions got ([`crate::init`]); what the rows say until they are ready.
static INIT: LazyLock<Mutex<Init>> = LazyLock::new(|| Mutex::new(Init::default()));
/// When the DLL attached: the clock of [`INIT`].
static ATTACHED: LazyLock<Instant> = LazyLock::new(Instant::now);
/// One look at an image at a time: the notification (under the loader lock) only tries it, the watchdog waits.
static INSTALLING: Mutex<()> = Mutex::new(());
/// The game's image once hooked: a failed scan is run again on it.
static IMAGE: OnceLock<(usize, ImageInfo)> = OnceLock::new();
/// The wanted level last seen (-1: not yet), and whether the menu wants it read again.
static WANTED: AtomicI32 = AtomicI32::new(-1);
static SAMPLE: AtomicBool = AtomicBool::new(false);
static NEVER_WANTED: AtomicBool = AtomicBool::new(false);
/// God mode as last asked, and the update it was last given to the title at: kept up (a ped made anew, after a
/// death or a switch of character, is not invincible).
static GOD: AtomicBool = AtomicBool::new(false);
static GOD_AT: AtomicU64 = AtomicU64::new(0);
/// Whether the natives that give the player's place in the world were found; that place, and the update it was read
/// at (on the title's thread, every [`WORLD_EVERY`] updates: the menu's thread may not call a native).
static WORLD_ON: AtomicBool = AtomicBool::new(false);
static WORLD: Mutex<Option<[f32; 3]>> = Mutex::new(None);
static WORLD_AT: AtomicU64 = AtomicU64::new(0);
const WORLD_EVERY: u64 = 15;
static CLOCK_SYNC: AtomicBool = AtomicBool::new(false);
/// A vehicle whose model was asked for, and when: spawned once [`SPAWN_HOLD`] has passed.
static SPAWN_HELD: Mutex<Option<(u64, Instant)>> = Mutex::new(None);
const SPAWN_HOLD: Duration = Duration::from_millis(2000);

/// The held vehicle, once its hold has passed.
fn spawn_held_due() -> Option<u64> {
    let mut held = SPAWN_HELD.lock().unwrap_or_else(|e| e.into_inner());
    let (key, at) = (*held)?;
    (at.elapsed() >= SPAWN_HOLD).then(|| {
        *held = None;
        key
    })
}

/// The deferred call copies four bytes of this; what they are does not matter.
static TICKET: AtomicU64 = AtomicU64::new(0);

/// Jenkins one-at-a-time of the lower-cased name: the title's hash of names (its weather types').
pub fn joaat(name: &str) -> u32 {
    let mut h = 0u32;
    for c in name.to_ascii_lowercase().bytes() {
        h = h.wrapping_add(u32::from(c));
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

/// The class of the model whose key is `key` ([`classes::class_of`]); land for a model not in a class list.
fn class_of_key(key: u64) -> Class {
    classes::BOATS
        .iter()
        .chain(classes::AIRCRAFT.iter())
        .find(|m| model_key(m) == key)
        .map_or(Class::Land, |m| classes::class_of(m))
}

/// Whether the model of `key` is a trailer or a train car, which Spawn inside never puts you in.
fn stays_in_front(key: u64) -> bool {
    classes::GAME_CLASS.iter().any(|(m, c)| {
        matches!(c, classes::Game::Trailer | classes::Game::Train) && model_key(m) == key
    }) || classes::TRAINS.iter().any(|m| model_key(m) == key)
}

/// A model's key in the title: the low 64 bits of MurmurHash3_x64_128 (seed 0) of its ASCII-lower-cased name. The
/// title's vehicle cheats hand their models' keys so (one of them is a model name's key of this hash, checked against
/// the 1.0.2.1 executable); the form is kylepelham/El1xr's finding (`modmenu/names.rs`, GPL-3.0). The hash is
/// Austin Appleby's public-domain algorithm, written here from its definition ([`murmur3_x64_128_low`]).
pub fn model_key(name: &str) -> u64 {
    murmur3_x64_128_low(&name.to_ascii_lowercase().into_bytes())
}

/// The first 64 bits (h1) of MurmurHash3_x64_128 of `data` with seed 0.
fn murmur3_x64_128_low(data: &[u8]) -> u64 {
    const C1: u64 = 0x87c3_7b91_1142_53d5;
    const C2: u64 = 0x4cf5_ad43_2745_937f;
    fn fmix(mut k: u64) -> u64 {
        k ^= k >> 33;
        k = k.wrapping_mul(0xff51_afd7_ed55_8ccd);
        k ^= k >> 33;
        k = k.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        k ^ (k >> 33)
    }
    let mix1 = |k: u64| k.wrapping_mul(C1).rotate_left(31).wrapping_mul(C2);
    let mix2 = |k: u64| k.wrapping_mul(C2).rotate_left(33).wrapping_mul(C1);
    let (mut h1, mut h2) = (0u64, 0u64);
    let (blocks, tail) = data.as_chunks::<16>();
    for block in blocks {
        let k1 = u64::from_le_bytes(block[..8].try_into().unwrap());
        let k2 = u64::from_le_bytes(block[8..].try_into().unwrap());
        h1 ^= mix1(k1);
        h1 = h1
            .rotate_left(27)
            .wrapping_add(h2)
            .wrapping_mul(5)
            .wrapping_add(0x52dc_e729);
        h2 ^= mix2(k2);
        h2 = h2
            .rotate_left(31)
            .wrapping_add(h1)
            .wrapping_mul(5)
            .wrapping_add(0x3849_5ab5);
    }
    let word = |bytes: &[u8]| bytes.iter().rev().fold(0u64, |v, &b| v << 8 | u64::from(b));
    if tail.len() > 8 {
        h2 ^= mix2(word(&tail[8..]));
    }
    if !tail.is_empty() {
        h1 ^= mix1(word(&tail[..tail.len().min(8)]));
    }
    h1 ^= data.len() as u64;
    h2 ^= data.len() as u64;
    h1 = h1.wrapping_add(h2);
    h2 = h2.wrapping_add(h1);
    h1 = fmix(h1);
    h2 = fmix(h2);
    h1.wrapping_add(h2)
}

/// Natives by their hash in modpapi/scripthook-vi's native database (CC BY 4.0, build 1.0.2.1). PLAYER_PED_ID takes
/// nothing and gives the player's ped as a script reference of two slots; SET_ENTITY_INVINCIBLE takes an entity's
/// reference (two slots) and on or off.
const PLAYER_PED_ID: u64 = 0x6471_F11F_F69D_8A77;
const SET_ENTITY_INVINCIBLE: u64 = 0x3BD9_0347_5A3C_78C9;
/// SET_ENTITY_COORDS: an entity's reference (two slots), a place as four packed floats (two slots), three axis
/// flags, a flag to clear the area, and a float; the database has it go to the title's teleport. CLEAR_PLAYER_WANTED_LEVEL:
/// a ped's reference (two slots); it resets the ped's wanted state.
const SET_ENTITY_COORDS: u64 = 0xF9F5_FD94_F97B_C258;
const CLEAR_PLAYER_WANTED_LEVEL: u64 = 0x6D73_8559_B1B4_6693;
/// GET_ENTITY_COORDS: an entity's reference (two slots) and a flag; its place in the world as four floats (two
/// slots). The title keeps an entity's place at +0x70 relative to an origin of its own, which this native turns into
/// the world's coordinates SET_ENTITY_COORDS takes: a place read at +0x70 and set through the native was elsewhere
/// (run d195, the player in the bay far from the deck the numbers were read on).
const GET_ENTITY_COORDS: u64 = 0x6C66_0BB2_5792_A0F9;

/// The most argument slots a native call passes.
const NATIVE_SLOTS: usize = 32;

/// A native's call context as its handler reads it ([`natives`]): the argument slots, where the results go, and the
/// argument count (a negative one sends the handler down its error block); room after it for fields some handlers
/// may use. After kylepelham/El1xr's `modmenu/natives.rs` (GPL-3.0).
#[repr(C)]
struct CallContext {
    args: *mut u64,
    ret: *mut u64,
    count: i32,
    rest: [u32; 23],
}

/// Argument or result slots, 16-byte aligned: a vector is four packed floats in two slots, which a handler may move
/// with aligned loads and stores.
#[repr(C, align(16))]
struct Slots([u64; NATIVE_SLOTS]);

/// Calls the native handler at `entry` with `args` (at most [`NATIVE_SLOTS`]); its first four result slots.
///
/// # Safety
/// `entry` is a native handler of the title ([`natives::scan`]), called on a title thread with the arguments that
/// native takes.
unsafe fn call_native(entry: usize, args: &[u64]) -> [u64; 4] {
    let mut slots = Slots([0; NATIVE_SLOTS]);
    let n = args.len().min(NATIVE_SLOTS);
    slots.0[..n].copy_from_slice(&args[..n]);
    let mut ret = Slots([0; NATIVE_SLOTS]);
    let mut context = CallContext {
        args: slots.0.as_mut_ptr(),
        ret: ret.0.as_mut_ptr(),
        count: n as i32,
        rest: [0; 23],
    };
    // SAFETY: the caller's contract: a handler, which takes one call context.
    let handler: unsafe extern "win64" fn(*mut CallContext) = unsafe { std::mem::transmute(entry) };
    // SAFETY: as above; the context and its slots live through the call.
    unsafe { handler(&mut context) };
    [ret.0[0], ret.0[1], ret.0[2], ret.0[3]]
}

/// Where a vehicle cheat's handler at `at` calls, if it is one: `sub rsp, 28h; mov rcx, imm64` (the model's key),
/// then `call rel32` (`code` from `at` on, 19 bytes or more).
fn spawn_call_target(code: &[u8], at: usize) -> Option<usize> {
    let code = code.get(..19)?;
    if code[..6] != [0x48, 0x83, 0xEC, 0x28, 0x48, 0xB9] || code[14] != 0xE8 {
        return None;
    }
    let rel = i32::from_le_bytes(code[15..19].try_into().ok()?);
    (at + 19).checked_add_signed(rel as isize)
}

/// The title's cheat for health and armour.
const CHEAT_HEALTH: u32 = 2;

/// Where an index is in a list of hashes.
fn index_of(hashes: &[u32], hash: u32) -> Option<usize> {
    hashes.iter().position(|h| *h == hash)
}

/// One command of `VICTORY_TRAINER_RUN`. A weather name is given back as text: only the running title has
/// the table it is looked up in.
#[derive(Debug, PartialEq)]
enum Command {
    Do(Request),
    WeatherNamed(String),
}

fn parse_command(text: &str) -> Result<Command, String> {
    let mut words = text.split_whitespace();
    let name = words.next().ok_or("an empty command")?;
    let rest: Vec<&str> = words.collect();
    let int = |i: usize| -> Result<i32, String> {
        let word = rest
            .get(i)
            .ok_or_else(|| format!("{name}: a number is missing"))?;
        word.parse::<i32>()
            .map_err(|_| format!("{name}: {word} is not a number"))
    };
    let float = |i: usize| -> Result<f32, String> {
        let word = rest
            .get(i)
            .ok_or_else(|| format!("{name}: a number is missing"))?;
        word.parse::<f32>()
            .ok()
            .filter(|v| v.is_finite())
            .ok_or_else(|| format!("{name}: {word} is not a number"))
    };
    Ok(Command::Do(match name {
        "info" => Request::Info,
        "cheat" => Request::Cheat(u32::try_from(int(0)?).map_err(|_| "cheat: a number from 0 on")?),
        "wanted" => Request::Wanted(int(0)?),
        "time" => Request::Time {
            hour: int(0)?,
            minute: if rest.len() > 1 { int(1)? } else { 0 },
            second: if rest.len() > 2 { int(2)? } else { 0 },
        },
        "hours" => Request::Hours(int(0)?),
        "pause" => Request::ClockPaused(int(0)? != 0),
        "weather" => match rest.first().copied() {
            Some("free") => Request::WeatherFree,
            Some("freeze") => Request::WeatherFreeze,
            Some(word) => match word.parse::<u32>() {
                Ok(index) => Request::Weather(index),
                Err(_) => return Ok(Command::WeatherNamed(word.to_owned())),
            },
            None => return Err("weather: a type's number or name, or free".into()),
        },
        "spawn" => {
            let word = rest.first().ok_or("spawn: a model's name or 0x key")?;
            Request::Spawn(match word.strip_prefix("0x") {
                Some(hex) => u64::from_str_radix(hex, 16)
                    .map_err(|_| format!("spawn: {word} is not a key"))?,
                None => model_key(word),
            })
        }
        "god" => Request::God(int(0)? != 0),
        "teleport" => Request::Teleport {
            to: [float(0)?, float(1)?, float(2)?],
        },
        _ => return Err(format!("{name}: not a command")),
    }))
}

/// `VICTORY_TRAINER_RUN`: `<seconds>:<command>` parts between `;`, in the order given.
fn parse_script(text: &str) -> Result<Vec<(f32, Command)>, String> {
    text.split(';')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(|part| {
            let (at, command) = part
                .split_once(':')
                .ok_or_else(|| format!("{part}: expected <seconds>:<command>"))?;
            let at = at
                .trim()
                .parse::<f32>()
                .ok()
                .filter(|s| s.is_finite() && *s >= 0.0);
            Ok((
                at.ok_or_else(|| format!("{part}: the seconds do not read"))?,
                parse_command(command)?,
            ))
        })
        .collect()
}

fn valid_time(hour: i32, minute: i32, second: i32) -> bool {
    (0..24).contains(&hour) && (0..60).contains(&minute) && (0..60).contains(&second)
}

fn thread_id() -> u64 {
    unsafe extern "system" {
        fn GetCurrentThreadId() -> u32;
    }
    // SAFETY: a call without arguments or conditions.
    u64::from(unsafe { GetCurrentThreadId() })
}

/// The PC's local hour, minute and second.
fn local_time() -> (i32, i32, i32) {
    unsafe extern "system" {
        fn GetLocalTime(time: *mut [u16; 8]);
    }
    let mut time = [0u16; 8];
    // SAFETY: fills the eight words of a SYSTEMTIME.
    unsafe { GetLocalTime(&mut time) };
    (i32::from(time[4]), i32::from(time[5]), i32::from(time[6]))
}

fn read_u32(address: usize) -> Option<u32> {
    let mut b = [0u8; 4];
    mem::read(address, &mut b).then(|| u32::from_le_bytes(b))
}

/// Three floats at `address`, when they are numbers of a place in a world.
fn read_vector(address: usize) -> Option<[f32; 3]> {
    let b = mem::read_vec(address, 12)?;
    let v: [f32; 3] =
        std::array::from_fn(|i| f32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap()));
    v.iter()
        .all(|c| c.is_finite() && c.abs() < 1.0e6)
        .then_some(v)
}

/// What the weather state holds.
struct Weather {
    hashes: Vec<u32>,
    prev: u32,
    next: u32,
    forced: u32,
}

const CHEAT_SITES: &[Site] = &[Site::CheatDispatch, Site::CheatTable, Site::PlayerPed];
const WANTED_SITES: &[Site] = &[
    Site::WantedSet,
    Site::WantedGet,
    Site::WantedLevelAt,
    Site::PlayerPed,
];
const CLOCK_SITES: &[Site] = &[Site::ClockSet, Site::ClockTime];
const PAUSE_SITES: &[Site] = &[Site::ClockPaused];
const WEATHER_SITES: &[Site] = &[
    Site::WeatherForce,
    Site::WeatherClear,
    Site::Weather,
    Site::WeatherPrev,
    Site::WeatherNext,
    Site::WeatherForced,
    Site::WeatherTypes,
];

impl Game {
    /// The site's address in this run.
    fn at(&self, site: Site) -> Option<usize> {
        self.sites.get(site).map(|rva| self.base + rva)
    }

    /// The player's ped, when there is one.
    fn ped(&self) -> Option<usize> {
        let ped = mem::read_u64(self.at(Site::PlayerPed)?)? as usize;
        (ped > 0x10000).then_some(ped)
    }

    fn position(&self) -> Option<[f32; 3]> {
        read_vector(self.ped()? + places::ENTITY_POSITION_AT)
    }

    fn forward(&self) -> Option<[f32; 3]> {
        read_vector(self.ped()? + places::ENTITY_FORWARD_AT)
    }

    /// Hour, minute, second.
    fn clock(&self) -> Option<(i32, i32, i32)> {
        let b = mem::read_vec(self.at(Site::ClockTime)?, 12)?;
        let n = |i: usize| i32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap());
        valid_time(n(0), n(1), n(2)).then(|| (n(0), n(1), n(2)))
    }

    fn weather(&self) -> Option<Weather> {
        let count = read_u32(self.at(Site::Weather)?)? as usize;
        let types = mem::read_u64(self.at(Site::WeatherTypes)?)? as usize;
        // A table that is not loaded yet, or is not one.
        if count == 0 || count > 256 || types < 0x10000 {
            return None;
        }
        let hashes = (0..count)
            .map(|i| read_u32(types + i * places::WEATHER_TYPE_STRIDE))
            .collect::<Option<Vec<u32>>>()?;
        Some(Weather {
            hashes,
            prev: read_u32(self.at(Site::WeatherPrev)?)?,
            next: read_u32(self.at(Site::WeatherNext)?)?,
            forced: read_u32(self.at(Site::WeatherForced)?)?,
        })
    }

    /// Whether what `sites` name was found and the title's update runs.
    fn ready(&self, sites: &[Site], needs_player: bool) -> Result<(), String> {
        if BROKEN.load(Ordering::Relaxed) {
            return Err(
                "Stopped: the trainer's own work in the title failed once (see ghst-trainer.log)."
                    .into(),
            );
        }
        if !self.sites.has(sites) {
            return Err(
                "Not in this executable: the title's code for it was not found (another build)."
                    .into(),
            );
        }
        if FRAMES.load(Ordering::Relaxed) == 0 {
            return Err("Not yet (step 4 of 4, the game's update): hooked and scanned, but the game has not run its update through the hook yet (still loading?).".into());
        }
        if needs_player && self.ped().is_none() {
            return Err("Not yet (in the world): the game runs through the hook, but it has no player yet (loading screen, menu or cutscene?).".into());
        }
        Ok(())
    }

    /// The wanted level of the ped at `ped`.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn wanted_level(&self, ped: usize) -> Option<i32> {
        let get: unsafe extern "win64" fn(u32) -> usize =
            // SAFETY: the address of the title's function, found by its pattern.
            unsafe { std::mem::transmute(self.at(Site::WantedGet)?) };
        let id = read_u32(ped + places::ENTITY_ID_AT)?;
        // SAFETY: the title's own lookup, called as the title's wanted-level function calls it.
        let state = unsafe { get(id) };
        if state < 0x10000 {
            return None;
        }
        read_u32(state + self.sites.get(Site::WantedLevelAt)?).map(|level| level as i32)
    }

    /// The wanted level through the title's own function (v0.3.1's way; [`Game::wanted`] falls back to natives).
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn wanted_sites(&self, level: i32) -> Result<String, String> {
        let missing = "the title's code for it was not found";
        let level = level.clamp(0, 6);
        let ped = self.ped().ok_or("no player")?;
        let Some(set) = self.at(Site::WantedSet) else {
            return Err(missing.into());
        };
        // SAFETY: forwarded from this function's contract.
        let now = unsafe { self.wanted_level(ped) }.ok_or("the player has no wanted state")?;
        if now == level {
            return Ok(format!("wanted level already {level}"));
        }
        let set: unsafe extern "win64" fn(usize, i32, u32, u32, u32) =
            // SAFETY: the address of the title's function, found by its pattern.
            unsafe { std::mem::transmute(set) };
        // The flags the title's own two cheats pass: (0, 1, 1) to raise, (1, 1, 1) to lower.
        // SAFETY: the title's function with the player's ped, as its cheats call it.
        unsafe { set(ped, level, u32::from(level < now), 1, 1) };
        // Cleared, the HUD kept its stars (run d179): the native that resets the ped's wanted state too.
        if level == 0 && self.natives.find(CLEAR_PLAYER_WANTED_LEVEL).is_some() {
            // SAFETY: forwarded from this function's contract; PLAYER_PED_ID takes no arguments, and
            // CLEAR_PLAYER_WANTED_LEVEL the reference's two slots.
            if let Ok(me) = unsafe { self.native(PLAYER_PED_ID, &[]) }
                && me[0] != 0
            {
                let _ = unsafe { self.native(CLEAR_PLAYER_WANTED_LEVEL, &[me[0], me[1]]) };
            }
        }
        // SAFETY: forwarded from this function's contract.
        let after = unsafe { self.wanted_level(ped) }.unwrap_or(-1);
        WANTED.store(after, Ordering::Relaxed);
        Ok(format!("wanted level {now} -> {level} asked, now {after}"))
    }

    /// Does one request.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn perform(&self, request: &Request, frame: u64) -> Result<String, String> {
        let missing = "the title's code for it was not found";
        match *request {
            Request::Cheat(number) => {
                if number >= places::CHEATS {
                    return Err(format!(
                        "cheat {number}: the title's table has {} cheats",
                        places::CHEATS
                    ));
                }
                let (Some(dispatch), Some(table)) =
                    (self.at(Site::CheatDispatch), self.at(Site::CheatTable))
                else {
                    return Err(missing.into());
                };
                // The table's entry is a function of the title, or the table is not what it was taken for.
                let handler = mem::read_u64(table + number as usize * 8).unwrap_or(0) as usize;
                if !(self.base..self.base + self.size).contains(&handler) {
                    return Err(format!(
                        "cheat {number}: the table's entry is not code of the title"
                    ));
                }
                let dispatch: unsafe extern "win64" fn(*const u32) =
                    // SAFETY: the address of the title's dispatcher, found by its pattern.
                    unsafe { std::mem::transmute(dispatch) };
                // SAFETY: what the title does with a typed cheat: the dispatcher with the cheat's number.
                unsafe { dispatch(&number) };
                Ok(format!("cheat {number} run by the title"))
            }
            // SAFETY: forwarded from this function's contract.
            Request::Wanted(level) => unsafe { self.wanted(level) },
            Request::Time {
                hour,
                minute,
                second,
            } => {
                if !valid_time(hour, minute, second) {
                    return Err(format!("{hour}:{minute}:{second} is not a time of day"));
                }
                let Some(set) = self.at(Site::ClockSet) else {
                    return Err(missing.into());
                };
                let before = self.clock();
                let set: unsafe extern "win64" fn(i32, i32, i32) =
                    // SAFETY: the address of the title's function, found by its pattern.
                    unsafe { std::mem::transmute(set) };
                // SAFETY: the title's own setter of the time of day, three numbers in range.
                unsafe { set(hour, minute, second) };
                Ok(format!("time {before:?} -> {:?}", self.clock()))
            }
            Request::Hour(hour) => {
                let (_, minute, _) = self.clock().ok_or("the clock does not read")?;
                // SAFETY: forwarded from this function's contract.
                unsafe {
                    self.perform(
                        &Request::Time {
                            hour,
                            minute,
                            second: 0,
                        },
                        frame,
                    )
                }
            }
            Request::Hours(by) => {
                let (hour, minute, second) = self.clock().ok_or("the clock does not read")?;
                let hour = (hour + by).rem_euclid(24);
                // SAFETY: forwarded from this function's contract.
                unsafe {
                    self.perform(
                        &Request::Time {
                            hour,
                            minute,
                            second,
                        },
                        frame,
                    )
                }
            }
            Request::ClockPaused(paused) => {
                let at = self.at(Site::ClockPaused).ok_or(missing)?;
                // The title's own setter is this one store.
                if !mem::write(at, &[u8::from(paused)]) {
                    return Err("the clock's switch could not be written".into());
                }
                Ok(format!(
                    "clock {}",
                    if paused { "stopped" } else { "running" }
                ))
            }
            Request::Weather(index) => {
                let weather = self.weather().ok_or("the weather table does not read")?;
                if index as usize >= weather.hashes.len() {
                    return Err(format!(
                        "weather {index}: the title has {} types",
                        weather.hashes.len()
                    ));
                }
                let Some(force) = self.at(Site::WeatherForce) else {
                    return Err(missing.into());
                };
                let force: unsafe extern "win64" fn(u32, u32) =
                    // SAFETY: the address of the title's function, found by its pattern.
                    unsafe { std::mem::transmute(force) };
                // SAFETY: the title's own function, with a type index below its count and no flag.
                unsafe { force(index, 0) };
                let after = self.weather().map(|w| (w.prev, w.next, w.forced as i32));
                Ok(format!(
                    "weather type {index} forced (was {} -> {}), now {after:?}",
                    weather.prev, weather.next
                ))
            }
            Request::WeatherFreeze => {
                let weather = self.weather().ok_or("the weather table does not read")?;
                // SAFETY: forwarded from this function's contract.
                unsafe { self.perform(&Request::Weather(weather.next), frame) }
            }
            Request::WeatherFree => {
                let Some(clear) = self.at(Site::WeatherClear) else {
                    return Err(missing.into());
                };
                let clear: unsafe extern "win64" fn() =
                    // SAFETY: the address of the title's function, found by its pattern.
                    unsafe { std::mem::transmute(clear) };
                // SAFETY: the title's own function, which takes nothing.
                unsafe { clear() };
                Ok("weather runs again".into())
            }
            Request::Spawn(key) if self.natives.find(nat::N::REQUEST_MODEL.hash).is_some() => {
                // SAFETY: forwarded from this function's contract.
                unsafe { self.ghost_stop("you are spawning a vehicle") };
                // v0.3.1 spawned at once and a model not yet in memory gave nothing. The model is asked for first
                // (REQUEST_MODEL with the 64-bit key, as MandyMenu does: `src/spawn.rs:536-552`, GPL-3.0) and held
                // for SPAWN_HOLD before the spawn; HAS_MODEL_LOADED is not polled (MandyMenu: it faults off a script).
                // SAFETY: forwarded from this function's contract; REQUEST_MODEL takes the key and a flag.
                unsafe { self.call(nat::N::REQUEST_MODEL, &[key, 1]) }?;
                *SPAWN_HELD.lock().unwrap_or_else(|e| e.into_inner()) = Some((key, Instant::now()));
                Ok(format!(
                    "vehicle {key:#018x}: model asked for, spawned in {} ms (model hold)",
                    SPAWN_HOLD.as_millis()
                ))
            }
            Request::Spawn(key) | Request::SpawnHeld(key) => {
                // SAFETY: forwarded from this function's contract.
                unsafe { self.ghost_stop("you are spawning a vehicle") };
                let ped = self.ped().ok_or("no player")?;
                let spawn = self.spawn_function()?;
                let call: unsafe extern "win64" fn(u64) =
                    // SAFETY: the function the title's vehicle cheats call, taken from their code.
                    unsafe { std::mem::transmute(spawn) };
                let class = class_of_key(key);
                let me = self.position_of(ped);
                let water = match (class, me) {
                    (Class::Land, _) => None,
                    (Class::Boat, None) => return Err("Boat not spawned: your position did not read, so the water near you could not be checked.".into()),
                    // SAFETY: forwarded from this function's contract.
                    (Class::Boat, Some(me)) => match unsafe { self.water_near(me, false) } {
                        Ok(Some(w)) => Some(w),
                        Ok(None) => return Err(format!(
                            "Boat not spawned: there is no open water within {:.0} m of you. Go to the shore, a dock or onto the water, then try again.",
                            place::WATER_NEAR
                        )),
                        Err(why) => return Err(format!("Boat not spawned: the water near you could not be checked ({why}).")),
                    },
                    // SAFETY: forwarded from this function's contract.
                    (Class::Aircraft { floats: false }, Some(me)) => match unsafe { self.water_near(me, true) } {
                        Ok(Some(_)) => return Err("Aircraft not spawned: you are on the water, and it would sink. Go ashore first (the Dodo and the Sea Sparrow float).".into()),
                        Ok(None) => None,
                        Err(why) => {
                            log(&format!("update {frame}: spawn: the water under you could not be checked ({why}); the aircraft is spawned anyway"));
                            None
                        }
                    },
                    (Class::Aircraft { .. }, _) => None,
                };
                let ground = match (self.watch_spawn(key, frame, water), water) {
                    (Ok(()), Some([x, y, h])) => format!(
                        "it is set on the water at ({x:.1}, {y:.1}, {h:.1}) when it shows up"
                    ),
                    (Ok(()), None) => "it is set on the ground when it shows up".to_owned(),
                    (Err(why), Some(_)) => {
                        return Err(format!(
                            "Boat not spawned: it could not be moved onto the water ({why})."
                        ));
                    }
                    (Err(why), None) => format!("it is left where the game puts it: {why}"),
                };
                // SAFETY: what the title's vehicle cheats do on this thread: the spawn with a model's key.
                unsafe { call(key) };
                Ok(format!(
                    "vehicle {key:#018x} asked of the title's spawn (+{:#x}); {ground}",
                    spawn - self.base
                ))
            }
            Request::God(on) => {
                GOD.store(on, Ordering::Relaxed);
                GOD_AT.store(frame, Ordering::Relaxed);
                // SAFETY: forwarded from this function's contract; PLAYER_PED_ID takes no arguments.
                let me = unsafe { self.native(PLAYER_PED_ID, &[]) }.unwrap_or([0; 4]);
                // SAFETY: as above; SET_ENTITY_INVINCIBLE with the reference's two slots and on or off.
                let native = if me[0] == 0 && me[1] == 0 {
                    Err("no player reference".to_owned())
                } else {
                    unsafe { self.native(SET_ENTITY_INVINCIBLE, &[me[0], me[1], u64::from(on)]) }
                        .map(|_| "SET_ENTITY_INVINCIBLE".to_owned())
                };
                // The fallback (worldsmith by worldsmithh's `set_god`): the damage multipliers, always set too,
                // since the native alone was reported broken.
                let fallback = self.god_damage_fallback(on);
                let text =
                    |r: Result<String, String>| r.unwrap_or_else(|why| format!("not done: {why}"));
                if let (Err(a), Err(b)) = (&native, &fallback) {
                    return Err(format!("god mode: {a} and {b}"));
                }
                let how = format!("{}; {}", text(native), text(fallback));
                Ok(format!(
                    "god mode {} ({how}; the player's reference {:#x} {:#x})",
                    if on { "on" } else { "off" },
                    me[0],
                    me[1]
                ))
            }
            Request::Teleport { to } => {
                // SAFETY: forwarded from this function's contract; PLAYER_PED_ID takes no arguments.
                let me = unsafe { self.native(PLAYER_PED_ID, &[]) }?;
                if me[0] == 0 {
                    return Err("no player reference".into());
                }
                let [x, y, z] = to.map(f32::to_bits);
                let place = [u64::from(x) | u64::from(y) << 32, u64::from(z)];
                // The three axis flags off and the area cleared, as the studio's earlier games' trainers call it
                // (what the flags do here is not checked); the last float 0.
                // SAFETY: as above; SET_ENTITY_COORDS with its nine slots.
                unsafe {
                    self.native(
                        SET_ENTITY_COORDS,
                        &[me[0], me[1], place[0], place[1], 0, 0, 0, 1, 0],
                    )
                }?;
                // SAFETY: forwarded from this function's contract.
                let world = unsafe { self.world_position() };
                Ok(format!(
                    "the player set at ({:.1}, {:.1}, {:.1}); now at {world:?} in the world ({:?} as the ped keeps it)",
                    to[0],
                    to[1],
                    to[2],
                    self.position()
                ))
            }
            // SAFETY: forwarded from this function's contract.
            Request::Info => Ok(unsafe { self.info(frame) }),
            // SAFETY: forwarded from this function's contract.
            Request::Viper(feat, on) => unsafe { self.viper(feat, on) },
            Request::Character(what) => unsafe { self.swap(what, frame) },
            Request::Port(extra, value) => unsafe { self.do_extra(extra, value, frame) },
            Request::More(m, value) => unsafe { self.more(m, value) },
            Request::Kit(k) => unsafe { self.kit(k, frame) },
            Request::Heal => unsafe { self.heal(frame) },
            Request::Money(amount) => unsafe { self.start_money(amount, frame) },
            // SAFETY: forwarded from this function's contract.
            Request::HeatClear => unsafe { self.clear_wanted_and_heat() },
            // SAFETY: forwarded from this function's contract.
            Request::MoneyStatus => unsafe { self.money_status() },
            // SAFETY: forwarded from this function's contract.
            Request::TeleportVehicle => unsafe { self.teleport_vehicle_to_waypoint() },
        }
    }

    /// The player's place in the world ([`GET_ENTITY_COORDS`] on PLAYER_PED_ID's reference).
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn world_position(&self) -> Option<[f32; 3]> {
        // SAFETY: forwarded from this function's contract; PLAYER_PED_ID takes no arguments.
        let me = unsafe { self.native(PLAYER_PED_ID, &[]) }.ok()?;
        if me[0] == 0 {
            return None;
        }
        // SAFETY: as above; GET_ENTITY_COORDS with the reference's two slots and its flag.
        let out = unsafe { self.native(GET_ENTITY_COORDS, &[me[0], me[1], 1]) }.ok()?;
        let place = [out[0] as u32, (out[0] >> 32) as u32, out[1] as u32].map(f32::from_bits);
        place
            .iter()
            .all(|c| c.is_finite() && c.abs() < 1.0e6)
            .then_some(place)
    }

    /// Calls the native with `hash` ([`call_native`]); its first four result slots.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call, with the arguments that native takes.
    unsafe fn native(&self, hash: u64, args: &[u64]) -> Result<[u64; 4], String> {
        let rva = self
            .natives
            .find(hash)
            .ok_or_else(|| format!("native {hash:#018x}: not found in this executable"))?;
        if args.len() > NATIVE_SLOTS {
            return Err(format!(
                "native {hash:#018x}: at most {NATIVE_SLOTS} arguments"
            ));
        }
        // SAFETY: a handler the scan found in the image; the rest is the caller's contract.
        Ok(unsafe { call_native(self.base + rva as usize, args) })
    }

    /// The title's vehicle spawn: the function its vehicle cheats call with their model's key, read from their
    /// code through the cheat table ([`spawn_call_target`]). Every handler of that form must call the same function,
    /// inside the image, and there must be two or more of them, or the table is not what it was taken for.
    pub(super) fn spawn_function(&self) -> Result<usize, String> {
        let table = self
            .at(Site::CheatTable)
            .ok_or("the title's cheat table was not found")?;
        let mut target = None;
        let mut seen = 0;
        for slot in 0..places::CHEATS as usize {
            let Some(handler) = mem::read_u64(table + slot * 8).map(|v| v as usize) else {
                continue;
            };
            if !(self.base..self.base + self.size).contains(&handler) {
                continue;
            }
            let Some(code) = mem::read_vec(handler, 19) else {
                continue;
            };
            let Some(to) = spawn_call_target(&code, handler) else {
                continue;
            };
            if target.is_some_and(|t| t != to) {
                return Err("the vehicle cheats call different functions".into());
            }
            target = Some(to);
            seen += 1;
        }
        match target {
            Some(to) if seen >= 2 && (self.base..self.base + self.size).contains(&to) => Ok(to),
            _ => Err(format!(
                "the title's vehicle spawn was not found ({seen} cheats of its form)"
            )),
        }
    }

    /// What the trainer sees of the title now.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn info(&self, frame: u64) -> String {
        use std::fmt::Write as _;
        let mut s = format!(
            "info at update {frame}: hook thread {}, work thread {}, work ran at once {} times and later {} times\n",
            HOOK_THREAD.load(Ordering::Relaxed),
            WORK_THREAD.load(Ordering::Relaxed),
            RAN_AT_ONCE.load(Ordering::Relaxed),
            RAN_LATER.load(Ordering::Relaxed),
        );
        let ped = self.ped();
        // SAFETY: forwarded from this function's contract.
        let world = unsafe { self.world_position() };
        let _ = writeln!(
            s,
            "  player ped {ped:x?}, in the world {world:?}, position as the ped keeps it {:?}, forward {:?}",
            self.position(),
            self.forward()
        );
        // The global `player_context` reads: the vehicle the player is in, null on foot.
        let vehicle = self.at(Site::PlayerVehicle).and_then(mem::read_u64);
        let _ = writeln!(s, "  player's vehicle {vehicle:x?}");
        // SAFETY: forwarded from this function's contract.
        let wanted = ped.and_then(|ped| unsafe { self.wanted_level(ped) });
        let _ = writeln!(s, "  wanted level {wanted:?}, clock {:?}", self.clock());
        match self.weather() {
            Some(w) => {
                let names: Vec<String> = w
                    .hashes
                    .iter()
                    .map(
                        |h| match WEATHERS.iter().find(|(_, hash)| hash == h).map(|(n, _)| n) {
                            Some(name) => (*name).to_owned(),
                            None => format!("{h:08x}"),
                        },
                    )
                    .collect();
                let _ = writeln!(
                    s,
                    "  weather: {} types {names:?}, previous {}, next {}, forced {}",
                    w.hashes.len(),
                    w.prev,
                    w.next,
                    w.forced as i32
                );
            }
            None => s.push_str("  weather: the table does not read\n"),
        }
        if let Some(table) = self.at(Site::CheatTable) {
            let entries: Vec<String> = (0..places::CHEATS as usize)
                .map(|i| match mem::read_u64(table + i * 8) {
                    Some(v) if (self.base..self.base + self.size).contains(&(v as usize)) => {
                        format!("{:x}", v as usize - self.base)
                    }
                    Some(v) => format!("?{v:x}"),
                    None => "unreadable".into(),
                })
                .collect();
            let _ = writeln!(s, "  cheat handlers (offsets in the image): {entries:?}");
        }
        s.push_str(&format!("  not found: {:?}", self.sites.missing));
        s
    }

    /// Our work on the title's thread: what was asked, then what is kept up.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn work(&self) {
        let frame = FRAMES.load(Ordering::Relaxed);
        let asked: Vec<Request> = QUEUE
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .drain(..)
            .collect();
        for request in asked {
            if kit::is_teleport(&request) {
                // SAFETY: forwarded from this function's contract.
                unsafe { self.note_back() };
            }
            // SAFETY: forwarded from this function's contract.
            match unsafe { self.perform(&request, frame) } {
                Ok(line) => {
                    log(&format!("update {frame}: {line}"));
                    if matches!(request, Request::Heal | Request::Wanted(_)) {
                        knobs::notify(line, false);
                    }
                }
                Err(why) => {
                    log(&format!("update {frame}: {request:?} not done: {why}"));
                    leonida_menu::sixm::note_request_failed(&format!("{request:?}"), &why);
                    if matches!(
                        request,
                        Request::Spawn(_)
                            | Request::Character(_)
                            | Request::More(..)
                            | Request::Port(..)
                            | Request::Heal
                            | Request::Wanted(_)
                            | Request::Money(_)
                            | Request::MoneyStatus
                            | Request::TeleportVehicle
                            | Request::Kit(_)
                    ) || viper::is_waypoint(&request)
                    {
                        knobs::notify(why, true);
                    }
                }
            }
        }
        let never = NEVER_WANTED.load(Ordering::Relaxed);
        // SAFETY: forwarded from this function's contract.
        unsafe { self.keep_never_wanted(never, frame) };
        if SAMPLE.swap(false, Ordering::Relaxed) || never {
            // SAFETY: forwarded from this function's contract.
            let level = unsafe { self.wanted_now() }.unwrap_or(-1);
            WANTED.store(level, Ordering::Relaxed);
            if never && level > 0 {
                // SAFETY: forwarded from this function's contract.
                match unsafe { self.wanted(0) } {
                    Ok(line) => log(&format!("update {frame}: never wanted: {line}")),
                    Err(why) => log(&format!("update {frame}: never wanted: {why}")),
                }
            }
        }
        if let Some(key) = spawn_held_due() {
            // SAFETY: forwarded from this function's contract.
            match unsafe { self.perform(&Request::SpawnHeld(key), frame) } {
                Ok(line) => log(&format!("update {frame}: {line}")),
                Err(why) => {
                    log(&format!("update {frame}: held spawn not done: {why}"));
                    leonida_menu::sixm::note_request_failed("held spawn", &why);
                    knobs::notify(why, true);
                }
            }
        }
        // SAFETY: forwarded from this function's contract.
        unsafe { self.keep_more(frame) };
        if kit::busy(frame) {
            // SAFETY: forwarded from this function's contract.
            unsafe { self.keep_kit(frame) };
        }
        // SAFETY: forwarded from this function's contract.
        if risky::busy() {
            // SAFETY: forwarded from this function's contract.
            unsafe { self.keep_money(frame) };
        }
        if WORLD_ON.load(Ordering::Relaxed)
            && frame >= WORLD_AT.load(Ordering::Relaxed) + WORLD_EVERY
        {
            WORLD_AT.store(frame, Ordering::Relaxed);
            // SAFETY: forwarded from this function's contract.
            if let Some(place) = unsafe { self.world_position() } {
                *WORLD.lock().unwrap_or_else(|e| e.into_inner()) = Some(place);
            }
        }
        if GOD.load(Ordering::Relaxed) && frame >= GOD_AT.load(Ordering::Relaxed) + GOD_EVERY {
            // SAFETY: forwarded from this function's contract.
            if let Err(why) = unsafe { self.perform(&Request::God(true), frame) } {
                log(&format!("update {frame}: god mode kept up: {why}"));
            }
        }
        if viper::keep_due(frame) {
            // SAFETY: forwarded from this function's contract.
            unsafe { self.keep_up(frame) };
        }
        if viper_port::keep_due(frame) || viper_port::busy() {
            unsafe { self.keep_port(frame) };
        }
        if character_swap::busy() {
            let _ = unsafe { self.keep_swap(frame) };
        }
        if ground::busy() {
            // SAFETY: forwarded from this function's contract.
            unsafe {
                self.keep_landing(frame);
                self.keep_spawn(frame);
            }
        }
        if ghost::busy() {
            // SAFETY: forwarded from this function's contract.
            unsafe { self.keep_ghost(frame) };
        }
        if CLOCK_SYNC.load(Ordering::Relaxed) && self.sites.has(CLOCK_SITES) {
            let (hour, minute, second) = local_time();
            if self
                .clock()
                .is_some_and(|(h, m, _)| (h, m) != (hour, minute))
            {
                // SAFETY: forwarded from this function's contract.
                let _ = unsafe {
                    self.perform(
                        &Request::Time {
                            hour,
                            minute,
                            second,
                        },
                        frame,
                    )
                };
            }
        }
    }
}

/// Whether the title's thread has something of ours to do this frame.
fn work_waits(frame: u64) -> bool {
    // Never waits for the menu's thread: a queue it holds now is looked at next frame.
    let asked = QUEUE.try_lock().is_ok_and(|q| !q.is_empty());
    asked
        || SAMPLE.load(Ordering::Relaxed)
        // What is kept up is looked at twice a second or so.
        || (frame.is_multiple_of(30) && (NEVER_WANTED.load(Ordering::Relaxed) || CLOCK_SYNC.load(Ordering::Relaxed)))
        || (GOD.load(Ordering::Relaxed) && frame >= GOD_AT.load(Ordering::Relaxed) + GOD_EVERY)
        || (WORLD_ON.load(Ordering::Relaxed) && frame >= WORLD_AT.load(Ordering::Relaxed) + WORLD_EVERY)
        || more::every_frame()
        || kit::busy(frame)
        || risky::busy()
        || SPAWN_HELD.lock().is_ok_and(|h| h.is_some())
        || viper::keep_due(frame)
        || viper_port::keep_due(frame)
        || viper_port::busy()
        || ground::busy() || character_swap::busy()
        || ghost::busy()
}

/// How many of the title's updates apart god mode is given to the player again while it is on.
const GOD_EVERY: u64 = 60;

/// The title's update step calls this in place of its cheat input function.
pub(crate) extern "win64" fn frame_hook() {
    let update = CHEATS_UPDATE.load(Ordering::Acquire);
    if update != 0 {
        // SAFETY: the title's own cheat input function (stored before its call was rewritten), called where the
        // title called it, with what it takes: nothing.
        unsafe { std::mem::transmute::<usize, unsafe extern "win64" fn()>(update)() };
    }
    let Some(game) = GAME.get() else { return };
    let frame = FRAMES.fetch_add(1, Ordering::Relaxed) + 1;
    if frame == 1 {
        log(&format!(
            "init: the game's update went through the hook for the first time, {:.1} s after GHST loaded",
            since_attach() as f64 / 1000.0
        ));
    }
    if BROKEN.load(Ordering::Relaxed) || !work_waits(frame) {
        return;
    }
    HOOK_THREAD.store(thread_id(), Ordering::Relaxed);
    let closure = Closure {
        data: TICKET.as_ptr().cast(),
        call: deferred,
        copy: copy_ticket,
        drop: drop_ticket,
    };
    IN_HOOK.store(true, Ordering::Relaxed);
    // SAFETY: the title's deferred call, as its cheat input function calls it for a typed cheat: the cheats'
    // queue and a closure of four words, which it copies before it returns.
    unsafe { (game.defer)(places::CHEAT_QUEUE, &closure) };
    IN_HOOK.store(false, Ordering::Relaxed);
}

/// What the title's queue calls: at once when the thread is not inside a parallel update, else at the queue's
/// next point of rest.
unsafe extern "win64" fn deferred(_ticket: *mut u32) {
    let Some(game) = GAME.get() else { return };
    if IN_HOOK.load(Ordering::Relaxed) {
        RAN_AT_ONCE.fetch_add(1, Ordering::Relaxed);
    } else {
        RAN_LATER.fetch_add(1, Ordering::Relaxed);
    }
    WORK_THREAD.store(thread_id(), Ordering::Relaxed);
    // SAFETY: this is the deferred call, on the title's thread.
    if catch_unwind(AssertUnwindSafe(|| unsafe { game.work() })).is_err() {
        BROKEN.store(true, Ordering::Relaxed);
        log("game actions: our work in the title failed once; nothing more is done there");
    }
}

/// Copies the closure's argument into the title's queue.
unsafe extern "win64" fn copy_ticket(to: *mut u32, from: *const u32) {
    if !to.is_null() && !from.is_null() {
        // SAFETY: the queue's storage for one entry and our ticket: four bytes each.
        unsafe { to.write_unaligned(from.read_unaligned()) };
    }
}

unsafe extern "win64" fn drop_ticket(_ticket: *mut u32) {}

fn ask(request: Request) {
    QUEUE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push_back(request);
}

/// Where the player's ped is, when the game actions are on and there is one: its place in the world when the natives
/// for it were found (read on the title's thread, the last one read; `None` until then), as the teleport takes it;
/// else the place as the ped keeps it (the title's own global, which its own position function reads). Never one of
/// them for the other.
pub fn position() -> Option<[f32; 3]> {
    let game = GAME.get()?;
    if WORLD_ON.load(Ordering::Relaxed) {
        return *WORLD.lock().unwrap_or_else(|e| e.into_inner());
    }
    game.position()
}

/// The horizontal direction the ped faces, as a unit vector.
pub fn heading() -> Option<[f32; 2]> {
    let v = GAME.get()?.forward()?;
    let len = (v[0] * v[0] + v[1] * v[1]).sqrt();
    (len > 1.0e-3).then(|| [v[0] / len, v[1] / len])
}

/// A teleport by the title's own SET_ENTITY_COORDS on the title's thread.
pub fn teleport(to: [f32; 3]) -> Result<String, String> {
    teleports_ready()?;
    ask(Request::Teleport { to });
    Ok(format!(
        "Asked the title to set the player at ({:.1}, {:.1}, {:.1}).",
        to[0], to[1], to[2]
    ))
}

/// Whether a teleport can be asked now: the natives for it found, the title's update running, a player there.
pub fn teleports_ready() -> Result<(), String> {
    let game = running()?;
    if ![PLAYER_PED_ID, SET_ENTITY_COORDS]
        .iter()
        .all(|&hash| game.natives.find(hash).is_some())
    {
        return Err(
            "Not in this executable: the title's natives for teleports were not found.".into(),
        );
    }
    game.ready(&[], true)
}

/// The game actions when they run: the title's code found and its update hooked.
fn running() -> Result<&'static Game, String> {
    if let Some(game) = GAME.get() {
        return Ok(game);
    }
    Err(init().reason(since_attach()).unwrap_or_else(|| {
        "Not yet (step 3 of 4, the scan): the game's code is being set up.".into()
    }))
}

fn init() -> MutexGuard<'static, Init> {
    INIT.lock().unwrap_or_else(|e| e.into_inner())
}

/// Milliseconds since the DLL attached.
fn since_attach() -> u64 {
    u64::try_from(ATTACHED.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// Whether `id` is a menu item the game actions answer for.
fn ours(id: &str) -> bool {
    id.starts_with(MODEL_PREFIX)
        || id.starts_with("ped.")
        || id.starts_with("swap.")
        || id == "weapons.pickup"
        || id == "weapons.full_mod"
        || viper::feat(id).is_some()
        || viper_port::feat(id).is_some()
        || viper::dimmed(id).is_some()
        || more::feat(id).is_some()
        || more::no_native(id)
        || risky::ours(id)
        || kit::feat(id).is_some()
        || TIMES.iter().any(|(row, _, _)| *row == id)
        || matches!(
            id,
            "player.heal"
                | "world.inspect"
                | "weather.natural"
                | "player.god"
                | "player.wanted"
                | "player.heat_clear"
                | "teleport.vehicle_waypoint"
                | "player.never_wanted"
                | "time.hour"
                | "time.forward"
                | "time.back"
                | "time.paused"
                | "time.system"
                | "weather.type"
                | "weather.freeze"
        )
}

fn available(id: &str) -> Option<Result<(), String>> {
    if !ours(id) {
        return None;
    }
    let game = match running() {
        Ok(game) => game,
        Err(why) => return Some(Err(why)),
    };
    if let Some(why) = viper::dimmed(id) {
        return Some(Err(why.to_owned()));
    }
    if let Some(feat) = viper::feat(id) {
        return Some(
            game.ready(&[], false)
                .and_then(|()| viper::missing(game, feat).map_or(Ok(()), Err)),
        );
    }
    if let Some(extra) = viper_port::feat(id) {
        return Some(
            game.ready(&[], false)
                .and_then(|()| viper_port::missing(game, extra).map_or(Ok(()), Err)),
        );
    }
    if more::no_native(id) {
        return Some(Err(more::no_native_why(id)
            .unwrap_or(more::NO_NATIVE)
            .to_owned()));
    }
    if let Some(m) = more::feat(id) {
        return Some(
            game.ready(&[], false)
                .and_then(|()| more::missing(game, m).map_or(Ok(()), Err)),
        );
    }
    if risky::ours(id) {
        return Some(game.ready(&[], false).and_then(|()| risky::missing(game)));
    }
    if let Some(row) = kit::feat(id) {
        return Some(
            game.ready(&[], false)
                .and_then(|()| kit::missing(game, row)),
        );
    }
    Some(match id {
        "player.heal" => game.heal_ready(),
        "world.inspect" => game.ready(&[], false),
        "player.god" => game.ready(&[], true).and_then(|()| {
            [PLAYER_PED_ID, SET_ENTITY_INVINCIBLE]
                .iter()
                .all(|&hash| game.natives.find(hash).is_some())
                .then_some(())
                .ok_or_else(|| {
                    "Not in this executable: the title's natives for it were not found.".to_owned()
                })
        }),
        id if id.starts_with(MODEL_PREFIX) => game
            .ready(&[Site::CheatTable, Site::PlayerPed], true)
            .and_then(|()| game.spawn_function().map(|_| ())),
        id if id == "ped.yourself" || id.starts_with("ped.") || id.starts_with("swap.") => game
            .ready(&[], true)
            .and_then(|()| character_swap::missing(game, id).map_or(Ok(()), Err)),
        "weapons.pickup" | "weapons.full_mod" => game.ready(&[], true),
        "player.wanted" | "player.never_wanted" | "player.heat_clear" => game.wanted_ready(),
        "time.hour" | "time.forward" | "time.back" | "time.system" => {
            game.ready(CLOCK_SITES, false)
        }
        id if TIMES.iter().any(|(row, _, _)| *row == id) => game.ready(CLOCK_SITES, false),
        "time.paused" => game.ready(PAUSE_SITES, false),
        "weather.type" | "weather.freeze" | "weather.natural" => {
            game.ready(WEATHER_SITES, false).and_then(|()| {
                game.weather()
                    .map(|_| ())
                    .ok_or_else(|| "Not yet: the title's weather types are not loaded.".to_owned())
            })
        }
        _ => return None,
    })
}

fn value(id: &str) -> Option<Value> {
    if let Some(feat) = viper::feat(id) {
        return Some(viper::value(feat));
    }
    if let Some(extra) = viper_port::feat(id)
        && let Some(v) = viper_port::value(extra)
    {
        return Some(v);
    }
    if let Some(m) = more::feat(id) {
        return Some(more::value(m));
    }
    if let Some(row) = kit::feat(id) {
        return Some(kit::value(row));
    }
    let game = GAME.get()?;
    Some(match id {
        "player.wanted" => {
            // Read on the title's thread at its next update; shown from then on.
            SAMPLE.store(true, Ordering::Relaxed);
            Value::Number(f64::from(WANTED.load(Ordering::Relaxed).max(0)))
        }
        "player.never_wanted" => Value::Bool(NEVER_WANTED.load(Ordering::Relaxed)),
        "player.god" => Value::Bool(GOD.load(Ordering::Relaxed)),
        "time.hour" => Value::Number(f64::from(game.clock().map_or(0, |(hour, _, _)| hour))),
        "time.paused" => {
            let paused = game
                .at(Site::ClockPaused)
                .and_then(|at| mem::read_vec(at, 1));
            Value::Bool(paused.is_some_and(|b| b[0] != 0))
        }
        "time.system" => Value::Bool(CLOCK_SYNC.load(Ordering::Relaxed)),
        "weather.type" => {
            let shown = game.weather().and_then(|w| {
                let hash = *w.hashes.get(w.next as usize)?;
                WEATHERS.iter().position(|(_, h)| *h == hash)
            });
            Value::Index(shown.unwrap_or(0))
        }
        "weather.freeze" => Value::Bool(game.weather().is_some_and(|w| w.forced != u32::MAX)),
        "weapons.pickup" => Value::Bool(leonida_menu::config::weapon_pickups()),
        _ => return None,
    })
}

fn apply(id: &str, value: Value) -> Option<Result<Option<String>, String>> {
    if !ours(id) {
        return None;
    }
    let game = match running() {
        Ok(game) => game,
        Err(why) => return Some(Err(why)),
    };
    let asked = |request: Request, line: String| -> Result<Option<String>, String> {
        ask(request);
        Ok(Some(line))
    };
    if let Some(feat) = viper::feat(id) {
        return Some(viper::ask(feat, value).map(|on| {
            ask(Request::Viper(feat, on));
            let state = match value {
                Value::Bool(true) => " on",
                Value::Bool(false) => " off",
                _ => "",
            };
            Some(format!("Asked the title: {id}{state}."))
        }));
    }
    if let Some(extra) = viper_port::feat(id) {
        ask(Request::Port(extra, value));
        return Some(Ok(Some(format!("Asked the title: {id}."))));
    }
    if more::no_native(id) {
        return Some(Err(more::no_native_why(id)
            .unwrap_or(more::NO_NATIVE)
            .to_owned()));
    }
    if let Some(m) = more::feat(id) {
        return Some(more::ask(m, value).map(|_| {
            ask(Request::More(m, value));
            let state = match value {
                Value::Bool(true) => " on",
                Value::Bool(false) => " off",
                _ => "",
            };
            Some(format!("Asked the game: {id}{state}."))
        }));
    }
    if let Some(row) = kit::feat(id) {
        return Some(kit::ask(row, value).map(|(k, line)| {
            if let Some(k) = k {
                ask(Request::Kit(k));
            }
            Some(line)
        }));
    }
    if risky::ours(id) {
        return Some(risky::apply(id, value).map(|asked_for| match asked_for {
            Some(risky::Ask::Grant(amount)) => {
                ask(Request::Money(amount));
                Some(format!(
                    "Money (ONLINE/RISKY): +${amount} asked for; every step is in ghst-trainer.log (money: lines)."
                ))
            }
            Some(risky::Ask::Status) => {
                ask(Request::MoneyStatus);
                Some("Wallet & bank status: asked the game; see the footer and ghst-trainer.log.".into())
            }
            None => None,
        }));
    }
    Some(match (id, value) {
        ("player.heal", _) => asked(
            Request::Heal,
            "Healing: natives first, the game's cheat if still short.".into(),
        ),
        ("world.inspect", _) => asked(Request::Info, "Written to ghst-trainer.log.".into()),
        ("weather.natural", _) => asked(
            Request::WeatherFree,
            "Asked for the weather to follow its cycle.".into(),
        ),
        (id, _) if TIMES.iter().any(|(row, _, _)| *row == id) => {
            let (_, label, hour) = TIMES
                .iter()
                .find(|(row, _, _)| *row == id)
                .copied()
                .unwrap_or(("", "", 12));
            asked(
                Request::Time {
                    hour,
                    minute: 0,
                    second: 0,
                },
                format!("Asked for {label} ({hour}:00)."),
            )
        }
        (id, _) if id.starts_with(MODEL_PREFIX) => {
            let name = &id[MODEL_PREFIX.len()..];
            asked(
                Request::Spawn(model_key(name)),
                format!("Asked the title's vehicle spawn for {name}."),
            )
        }
        ("weapons.full_mod", _) => {
            let seed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(1, |d| d.as_nanos() as u64);
            let (parts, finish) = gunmod::random_build(&[], &[], &mut gunmod::Rng(seed));
            log(&format!(
                "gun mod: picked {} parts and finish {finish:?} from the attachment lists known for this build (none are)",
                parts.len()
            ));
            log(
                "gun mod: Fully mod my gun pressed; no weapon part path is shown working on build 1.0.2.1, so nothing was changed",
            );
            Err("Fully mod my gun: no way to fit weapon parts is shown working on this build, so nothing was changed (gun mod: in ghst-trainer.log).".into())
        }
        ("weapons.pickup", Value::Bool(on)) => {
            leonida_menu::config::set_weapon_pickups(on);
            Ok(Some(format!(
                "Weapons will be {}.",
                if on {
                    "dropped as pickups at your feet"
                } else {
                    "given into your inventory"
                }
            )))
        }
        ("swap.lead", _) => asked(
            Request::Character(character_swap::Swap::Lead),
            "Asked to switch to the other lead (Jason or Lucia).".into(),
        ),
        ("swap.nearest", _) => asked(
            Request::Character(character_swap::Swap::Nearest),
            "Asked to play as the nearest person.".into(),
        ),
        ("ped.yourself", _) => asked(
            Request::Character(character_swap::Swap::Back),
            "Asked to switch back to your own character.".into(),
        ),
        (id, _) if ped_hash(id).is_some() => {
            let hash = ped_hash(id).unwrap();
            asked(
                Request::Character(character_swap::Swap::Model(hash)),
                format!(
                    "Asked to play as {}.",
                    leonida_menu::peds::ped_of(hash)
                        .map_or_else(|| format!("{hash:#018x}"), |p| p.name.to_owned())
                ),
            )
        }
        ("player.wanted", Value::Number(level)) => {
            let level = level.round().clamp(0.0, 6.0) as i32;
            // Shown at once; the title's answer replaces it at its next update.
            WANTED.store(level, Ordering::Relaxed);
            let note = if NEVER_WANTED.load(Ordering::Relaxed) && level > 0 {
                " Never wanted is on, so it is cleared again at once: turn Never wanted off first."
            } else {
                ""
            };
            asked(
                Request::Wanted(level),
                format!("Asked for wanted level {level}.{note}"),
            )
        }
        ("teleport.vehicle_waypoint", _) => asked(
            Request::TeleportVehicle,
            "Asked to move your vehicle to the road nearest the waypoint (tpveh: lines in the log).".into(),
        ),
        ("player.heat_clear", _) => asked(
            Request::HeatClear,
            "Asked to clear the wanted level and the heat.".into(),
        ),
        ("player.god", Value::Bool(on)) => {
            // Shown at once; kept up on the title's thread while on.
            GOD.store(on, Ordering::Relaxed);
            asked(
                Request::God(on),
                if on {
                    "God mode: the title is asked to make the player invincible."
                } else {
                    "God mode off."
                }
                .into(),
            )
        }
        ("player.never_wanted", Value::Bool(on)) => {
            NEVER_WANTED.store(on, Ordering::Relaxed);
            Ok(Some(
                if on {
                    "The wanted level is cleared whenever it rises."
                } else {
                    "The wanted level is the title's again."
                }
                .into(),
            ))
        }
        ("time.hour", Value::Number(hour)) => {
            let hour = (hour.round() as i32).rem_euclid(24);
            asked(Request::Hour(hour), format!("Asked for {hour}:00."))
        }
        ("time.forward", _) => asked(Request::Hours(1), "Asked for an hour on.".into()),
        ("time.back", _) => asked(Request::Hours(-1), "Asked for an hour back.".into()),
        ("time.paused", Value::Bool(on)) => asked(
            Request::ClockPaused(on),
            if on {
                "Asked for the clock to stop."
            } else {
                "Asked for the clock to run."
            }
            .into(),
        ),
        ("time.system", Value::Bool(on)) => {
            CLOCK_SYNC.store(on, Ordering::Relaxed);
            Ok(Some(
                if on {
                    "The time of day follows the PC's clock."
                } else {
                    "The time of day is the title's again."
                }
                .into(),
            ))
        }
        ("weather.type", Value::Index(choice)) => {
            let Some(&(name, hash)) = WEATHERS.get(choice) else {
                return Some(Err("No such weather.".into()));
            };
            match game
                .weather()
                .map(|w| (index_of(&w.hashes, hash), w.hashes.len()))
            {
                Some((Some(index), _)) => {
                    asked(Request::Weather(index as u32), format!("Asked for {name}."))
                }
                Some((None, count)) => Err(format!(
                    "The title has no weather type named {name} (it has {count} types)."
                )),
                None => Err("The title's weather types are not loaded.".into()),
            }
        }
        ("weather.freeze", Value::Bool(on)) => asked(
            if on {
                Request::WeatherFreeze
            } else {
                Request::WeatherFree
            },
            if on {
                "Asked for the weather to stay as it is."
            } else {
                "Asked for the weather to run again."
            }
            .into(),
        ),
        _ => return None,
    })
}

/// Runs `VICTORY_TRAINER_RUN` on a thread of its own, which only queues.
fn run_script(script: Vec<(f32, Command)>) {
    let spawned = std::thread::Builder::new()
        .name("ghst-trainer-script".into())
        .spawn(move || {
            let start = std::time::Instant::now();
            for (at, command) in script {
                let wait = Duration::from_secs_f32(at).saturating_sub(start.elapsed());
                std::thread::sleep(wait);
                let request = match command {
                    Command::Do(request) => request,
                    Command::WeatherNamed(name) => {
                        let found = GAME
                            .get()
                            .and_then(Game::weather)
                            .and_then(|w| index_of(&w.hashes, joaat(&name)));
                        match found {
                            Some(index) => Request::Weather(index as u32),
                            None => {
                                log(&format!(
                                    "at {at} s: the title has no weather type named {name}"
                                ));
                                continue;
                            }
                        }
                    }
                };
                log(&format!(
                    "at {at} s: asking {request:?} (updates so far: {})",
                    FRAMES.load(Ordering::Relaxed)
                ));
                ask(request);
            }
        });
    if spawned.is_err() {
        log("the script's thread could not be started");
    }
}

/// Whether this run leaves the title untouched: `VICTORY_TRAINER_ACTIONS=0`.
pub fn switched_off() -> bool {
    std::env::var_os("VICTORY_TRAINER_ACTIONS").is_some_and(|v| v == "0")
}

/// Records why the game actions are off in this run; the menu gives it on every item they own.
pub fn set_off(why: &str) {
    log(&format!("init: game actions off: {why}"));
    init().off(why);
}

/// Lends the menu the game actions (until they are ready they answer with why not) and starts the clock of
/// [`crate::init`].
pub fn provide() {
    LazyLock::force(&ATTACHED);
    leonida_menu::knobs::provide_game(leonida_menu::knobs::GameHook {
        available,
        value,
        apply,
    });
}

/// The hooked call and the cheat input function it calls, as offsets in the image: at VIper's addresses when VIper's
/// bytes are there (no scan at all), else by the pattern of `sites` (one pattern).
///
/// # Safety
/// `base` is the title's executable `info` describes, mapped.
unsafe fn hook_sites(base: usize, info: &ImageInfo) -> Option<(usize, usize)> {
    let pad = &engine_sites::ENGINE_SITES[engine_sites::Engine::CheatProcessPadInput as usize];
    let (update, call) = (
        pad.rva as usize,
        (pad.rva as usize).checked_sub(engine_sites::HOOK_CALL_BEFORE_PAD_INPUT)?,
    );
    let exact = leonida_sites::pattern::Pattern::parse(pad.bytes)?;
    let at_viper = update + 32 < info.size_of_image as usize
        && mem::read_vec(base + call, 5)
            .is_some_and(|b| b[0] == 0xE8 && b[1..] == crate::hook::CALL_BEFORE)
        && mem::read_vec(base + update, 32).is_some_and(|b| exact.matches(&b));
    if at_viper {
        log(
            "game actions: the cheat input function is at VIper's address (no scan under the loader lock)",
        );
        return Some((call, update));
    }
    // SAFETY: forwarded from this function's contract.
    let found = unsafe { places::find(base, info, Some(&[Site::HookCall, Site::CheatsUpdate])) };
    for line in &found.missing {
        log(&format!("game actions: not found: {line}"));
    }
    Some((found.get(Site::HookCall)?, found.get(Site::CheatsUpdate)?))
}

/// Looks at an image the loader mapped (`darner-image-*.dll` or `victory-image-*.dll`) for the game's cheat input
/// function and, if it is there, redirects the game's call of it through [`frame_hook`] (which calls that function
/// first, whatever else happens). Everything else (the full pattern scan, the natives, VIper's engine sites) is done
/// on a thread of ours ([`scan`]).
///
/// From the DLL-load notification (`under_loader_lock`: before any title code runs, and only if no other look is
/// under way) or from the [`watchdog`] (the game may have been mapped before the trainer was loaded, or the
/// notification missed it: the hook then goes in while the game runs). Darner and VIctory set `IMAGE_FILE_DLL` on
/// their copy of the game's executable as on the title's own DLLs (`{darner,victory}-loader/src/prepare.rs`), so
/// which image is the game is told by the cheat input function in it, not by that flag.
///
/// # Safety
/// `base` is a mapped image of the loader's (Darner or VIctory) that stays mapped.
#[cfg(windows)]
pub unsafe fn offer_image(base: usize, name: &str, under_loader_lock: bool) {
    let _one = if under_loader_lock {
        match INSTALLING.try_lock() {
            Ok(one) => one,
            Err(_) => {
                log(&format!(
                    "init: {name} mapped while another image is looked at; the watchdog looks at it"
                ));
                return;
            }
        }
    } else {
        INSTALLING.lock().unwrap_or_else(|e| e.into_inner())
    };
    {
        let state = init();
        if state.stage != Stage::Waiting || state.not_the_game.iter().any(|n| n == name) {
            return;
        }
    }
    let Some(info) = mem::read_vec(base, leonida_sites::pe::HEADERS_LEN)
        .as_deref()
        .and_then(ImageInfo::parse)
    else {
        log(&format!(
            "init: {name} at {base:#x}: its headers do not read"
        ));
        return;
    };
    let when = if under_loader_lock {
        "from the DLL-load notification"
    } else {
        "found by the watchdog"
    };
    let loader = crate::hook::title_image_loader(name).unwrap_or("an unknown loader");
    log(&format!(
        "init: {name} at {base:#x} ({when}; mapped by {loader}): {:#x} bytes, executable stamp {:#010x}, IMAGE_FILE_DLL {}",
        info.size_of_image, info.timestamp, info.is_dll
    ));
    // SAFETY: forwarded from this function's contract; its headers just read.
    let Some((call, update)) = (unsafe { hook_sites(base, &info) }) else {
        log(&format!(
            "init: {name}: no cheat input function in it (one of the title's DLLs, or another build of the game); still waiting"
        ));
        init().not_the_game(name);
        return;
    };
    // Before the call is rewritten: the hook calls the title's function from its first run on.
    CHEATS_UPDATE.store(base + update, Ordering::Release);
    // SAFETY: the game's mapped code, found above; the hook is a function of this DLL, which stays loaded.
    if let Err(why) = unsafe {
        crate::hook::redirect_call(base + call, frame_hook as extern "win64" fn() as usize)
    } {
        set_off(&format!(
            "the game's cheat update could not be hooked: {why}"
        ));
        return;
    }
    init().hooked();
    let _ = IMAGE.set((base, info.clone()));
    let late = if under_loader_lock {
        "before any of its code ran"
    } else {
        "while it runs"
    };
    log(&format!(
        "init: chose {name} ({loader}'s copy) as the game's image: it holds the cheat input function ({name}+{update:#x}); hooked its call at +{call:#x} ({late}); scanning on a thread of ours"
    ));
    let spawned = std::thread::Builder::new()
        .name("ghst-trainer-scan".into())
        .spawn(move || {
            // SAFETY: the image stays mapped for the life of the process; its code is only read.
            unsafe { scan(base, &info) }
        });
    if spawned.is_err() {
        // The watchdog runs the scan instead.
        init().scan_failed("the scan thread could not be started");
    }
}

/// One scan of the game's code ([`look`]), its outcome kept in [`INIT`] (retried by the [`watchdog`] if it failed).
///
/// # Safety
/// As [`look`].
unsafe fn scan(base: usize, info: &ImageInfo) {
    if !init().scan_starts(since_attach()) {
        return;
    }
    let n = init().scans;
    log(&format!("init: scan {n} started"));
    // SAFETY: forwarded from this function's contract.
    match catch_unwind(AssertUnwindSafe(|| unsafe { look(base, info) })) {
        Ok(Ok(())) => {
            init().ready();
            leonida_menu::knobs::set_game_ready(true);
            log("init: ready: the game rows work now");
        }
        Ok(Err(why)) => {
            log(&format!("init: scan {n} failed: {why}"));
            init().scan_failed(&why);
        }
        Err(_) => set_off("looking at the game's code failed (a panic; see above)"),
    }
}

/// The thread that makes sure the game actions get going: at once and then every [`crate::init::LOOK_EVERY_MS`] it
/// looks through the process's modules for Darner's or VIctory's images (the game may have been mapped before the
/// trainer, or the notification missed it), runs a failed scan again, logs while it waits, and stops once ready or off.
#[cfg(windows)]
pub fn watchdog() {
    let spawned = std::thread::Builder::new()
        .name("ghst-trainer-init".into())
        .spawn(|| {
            let mut said = 0u64;
            loop {
                let now = since_attach();
                let next = init().next(now);
                match next {
                    Next::Stop => break,
                    Next::LookForImage => {
                        init().looked(now);
                        let modules = crate::hook::loaded_modules();
                        init().saw_modules(modules.len());
                        for (base, name) in modules {
                            if crate::hook::is_title_image(&name) {
                                // SAFETY: a module the loader has mapped; Darner and VIctory never unload their images.
                                unsafe { offer_image(base, &name, false) };
                            }
                        }
                    }
                    Next::Scan => {
                        if let Some((base, info)) = IMAGE.get() {
                            // SAFETY: the game's image, mapped for the life of the process.
                            unsafe { scan(*base, info) };
                        }
                    }
                    Next::Nothing => {}
                }
                if now / 30_000 > said {
                    said = now / 30_000;
                    let why = init().reason(now);
                    if let Some(why) = why {
                        log(&format!(
                            "init: still not ready after {} s: {why}",
                            now / 1000
                        ));
                    }
                }
                std::thread::sleep(Duration::from_millis(500));
            }
            let state = init().stage.clone();
            log(&format!(
                "init: watchdog done after {} ms: {state:?}",
                since_attach()
            ));
            if state == Stage::Ready {
                watch_the_world();
            }
        });
    if spawned.is_err() {
        log(
            "init: the watchdog thread could not be started (only the DLL-load notification is left)",
        );
    }
}

/// How often, and how many times at most, [`watch_the_world`] says the game is still not running with a player.
const STILL_WAITING_EVERY_S: u64 = 30;
const STILL_WAITING_LINES: u32 = 10;

/// After the scan: logs once a player exists (the first update through the hook is logged by [`frame_hook`]), and
/// every [`STILL_WAITING_EVERY_S`] s, [`STILL_WAITING_LINES`] times at most, the update count while there are no
/// updates or no player yet.
#[cfg(windows)]
fn watch_the_world() {
    let Some(game) = GAME.get() else { return };
    let (started, mut lines) = (since_attach(), 0);
    loop {
        std::thread::sleep(Duration::from_secs(1));
        let frames = FRAMES.load(Ordering::Relaxed);
        if frames > 0 && game.ped().is_some() {
            log(&format!(
                "init: a player is in the world, {:.1} s after GHST loaded ({frames} updates through the hook so far)",
                since_attach() as f64 / 1000.0
            ));
            return;
        }
        let waited = (since_attach() - started) / 1000;
        if waited >= STILL_WAITING_EVERY_S * u64::from(lines + 1) {
            lines += 1;
            log(&format!(
                "init: still waiting after {} s: {frames} updates through the hook, {} ({lines} of at most {STILL_WAITING_LINES} such lines)",
                since_attach() / 1000,
                if frames == 0 {
                    "the game has not run its update through the hook yet (still loading?)"
                } else {
                    "but no player yet (loading screen, menu or cutscene?)"
                }
            ));
            if lines == STILL_WAITING_LINES {
                return;
            }
        }
    }
}

/// Finds the rest of what the game actions need and starts them (off the loader lock), or says what was missing.
///
/// # Safety
/// `base` is the title's mapped executable `info` describes; its code is not written meanwhile.
unsafe fn look(base: usize, info: &ImageInfo) -> Result<(), String> {
    let started = std::time::Instant::now();
    // SAFETY: forwarded from this function's contract.
    let sites = unsafe { places::find(base, info, None) };
    log(&format!(
        "game actions: {} of {} sites found in the title's code",
        sites.count(),
        places::SITES
    ));
    for line in &sites.missing {
        if line.starts_with(places::HOOK_PLACE) && CHEATS_UPDATE.load(Ordering::Acquire) != 0 {
            log(&format!(
                "game actions: not found again, as expected: {} (GHST's hook rewrote its call before this scan; the hook's two sites came from the first look)",
                places::HOOK_PLACE
            ));
            continue;
        }
        log(&format!("game actions: not found: {line}"));
    }
    let Some(defer) = sites.get(Site::Defer) else {
        return Err(
            "pattern Defer (the game's deferred call) not found (another build of the game?)"
                .into(),
        );
    };
    // SAFETY: forwarded from this function's contract.
    let engine = unsafe { engine_sites::find(base, info) };
    let build = if info.timestamp == engine_sites::VIPER_TIMESTAMP {
        "VIper's build, 1.0.2.1"
    } else {
        "not VIper's build"
    };
    log(&format!(
        "game actions: {} of {} of VIper's engine sites found (executable {:#010x}, {build})",
        engine.count(),
        engine_sites::ENGINE,
        info.timestamp
    ));
    for line in &engine.lines {
        log(&format!("game actions: engine site {line}"));
    }
    let game = Game {
        base,
        size: info.size_of_image as usize,
        // SAFETY: the address of the title's function, found by its pattern.
        defer: unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(u32, *const Closure)>(
                base + defer,
            )
        },
        sites,
        // SAFETY: this function's contract: the mapped image, its code not written.
        natives: unsafe { natives::find(base, info) },
        engine,
        vipers_build: info.timestamp == engine_sites::VIPER_TIMESTAMP,
    };
    log(&format!(
        "game actions: {} natives found by their handlers ({} hashes at two handlers, {} shapes outside a function)",
        game.natives.len(),
        game.natives.repeated,
        game.natives.unplaced
    ));
    for (name, hash) in [
        ("PLAYER_PED_ID", PLAYER_PED_ID),
        ("SET_ENTITY_INVINCIBLE", SET_ENTITY_INVINCIBLE),
        ("SET_ENTITY_COORDS", SET_ENTITY_COORDS),
        ("GET_ENTITY_COORDS", GET_ENTITY_COORDS),
        ("CLEAR_PLAYER_WANTED_LEVEL", CLEAR_PLAYER_WANTED_LEVEL),
    ] {
        let found = if game.natives.find(hash).is_some() {
            "found"
        } else {
            "NOT found (its items may not work: orange star, nothing called)"
        };
        log(&format!("game actions: native {name} {found}"));
    }
    for line in viper::report(&game) {
        log(&format!("game actions: VIper row {line}"));
    }
    // SAFETY: the image `info` was read from.
    unsafe { risky::check(base, info) };
    for line in more::report(&game) {
        log(&format!("game actions: v0.4.0 row {line}"));
    }
    log(&format!(
        "game actions: heal by natives {}, by the cheat {}; wanted by natives {}, by the title's function {}",
        game.has_natives(&fixes::HEAL_NATIVES),
        game.sites.has(CHEAT_SITES),
        game.has_natives(&fixes::WANTED_NATIVES),
        game.sites.has(WANTED_SITES)
    ));
    log(&format!(
        "game actions: money (ONLINE/RISKY) {}",
        risky::missing(&game)
            .err()
            .unwrap_or_else(|| "ready".into())
    ));
    WORLD_ON.store(
        [PLAYER_PED_ID, GET_ENTITY_COORDS]
            .iter()
            .all(|&hash| game.natives.find(hash).is_some()),
        Ordering::Relaxed,
    );
    if GAME.set(game).is_err() {
        return Ok(());
    }
    log(&format!(
        "game actions: on (looking took {} ms)",
        started.elapsed().as_millis()
    ));
    if let Ok(text) = std::env::var("VICTORY_TRAINER_RUN") {
        match parse_script(&text) {
            Ok(script) => run_script(script),
            Err(why) => log(&format!("VICTORY_TRAINER_RUN not used: {why}")),
        }
    }
    Ok(())
}

#[cfg(test)]
mod spawn_tests {
    use super::{
        CallContext, Class, call_native, class_of_key, model_key, murmur3_x64_128_low,
        spawn_call_target,
    };

    /// Writes the sum of its arguments, their count and whether both slot arrays are 16-byte aligned (0) into
    /// its first three result slots, as a native handler writes its results.
    unsafe extern "win64" fn adder(context: *mut CallContext) {
        // SAFETY: `call_native`'s context and slots, alive through the call.
        unsafe {
            let c = &*context;
            let args = std::slice::from_raw_parts(c.args, c.count as usize);
            *c.ret = args.iter().sum();
            *c.ret.add(1) = c.count as u64;
            *c.ret.add(2) = (c.args as usize % 16 + c.ret as usize % 16) as u64;
        }
    }

    #[test]
    fn a_native_call_hands_its_handler_the_slots_and_the_count() {
        // SAFETY: a handler of this test's, which takes one call context.
        let out = unsafe {
            call_native(
                adder as unsafe extern "win64" fn(*mut CallContext) as usize,
                &[1, 2, 3],
            )
        };
        assert_eq!(out, [6, 3, 0, 0]);
        // SAFETY: as above.
        let none = unsafe {
            call_native(
                adder as unsafe extern "win64" fn(*mut CallContext) as usize,
                &[],
            )
        };
        assert_eq!(none, [0, 0, 0, 0]);
    }

    #[test]
    fn a_spawns_key_tells_boats_and_aircraft() {
        assert_eq!(class_of_key(model_key("dibnah")), Class::Boat);
        assert_eq!(class_of_key(model_key("Seashark")), Class::Boat);
        assert_eq!(
            class_of_key(model_key("buzzard")),
            Class::Aircraft { floats: false }
        );
        assert_eq!(
            class_of_key(model_key("dodo")),
            Class::Aircraft { floats: true }
        );
        assert_eq!(class_of_key(model_key("sanchez")), Class::Land);
        assert_eq!(class_of_key(0x10d3), Class::Land);
    }

    #[test]
    fn model_keys_are_murmur3_x64_128_of_the_lower_cased_name() {
        // The algorithm's published vectors (seed 0, h1): no tail, a tail of five, two blocks and a tail of 11.
        assert_eq!(murmur3_x64_128_low(b""), 0);
        assert_eq!(murmur3_x64_128_low(b"hello"), 0xcbd8_a7b3_41bd_9b02);
        assert_eq!(
            murmur3_x64_128_low(b"The quick brown fox jumps over the lazy dog"),
            0xe34b_bc7b_bc07_1b6c
        );
        // A block and a tail of three.
        assert_eq!(
            murmur3_x64_128_low(b"0123456789abcdefXYZ"),
            0x99d3_7502_6c4a_901d
        );
        assert_eq!(
            model_key("The quick brown fox jumps over the lazy dog"),
            0xbce4_e9fe_e2ad_86b3
        );
        assert_eq!(model_key("SANCHEZ"), model_key("sanchez"));
        // Keys of NativeDB's vehicles.tsv (mm3_lo64), among them models whose shown name was replaced.
        assert_eq!(model_key("airbus"), 0xEEBA_E6AD_3830_E800);
        assert_eq!(model_key("swamp"), 0x1064_EA86_4C37_F874);
        assert_eq!(model_key("bus2"), 0x684A_6B97_B6B0_AC27);
    }

    #[test]
    fn a_vehicle_cheat_gives_the_spawn_it_calls() {
        // sub rsp, 28h; mov rcx, imm64; call rel32 (+0x40), from a handler at 0x1000.
        let mut code = vec![
            0x48, 0x83, 0xEC, 0x28, 0x48, 0xB9, 1, 2, 3, 4, 5, 6, 7, 8, 0xE8,
        ];
        code.extend_from_slice(&0x40i32.to_le_bytes());
        assert_eq!(spawn_call_target(&code, 0x1000), Some(0x1000 + 19 + 0x40));
        // A call backwards.
        code[15..19].copy_from_slice(&(-0x200i32).to_le_bytes());
        assert_eq!(spawn_call_target(&code, 0x1000), Some(0x1000 + 19 - 0x200));
        // Not the form: another register, a jump in place of the call, or too few bytes.
        let mut other = code.clone();
        other[5] = 0xBA;
        assert_eq!(spawn_call_target(&other, 0x1000), None);
        let mut jump = code.clone();
        jump[14] = 0xE9;
        assert_eq!(spawn_call_target(&jump, 0x1000), None);
        assert_eq!(spawn_call_target(&code[..18], 0x1000), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_hash_as_the_title_hashes_them() {
        assert_eq!(joaat("a"), 0xca2e9442);
        // The two weather names the title's own code asks for by hash.
        assert_eq!(joaat("RAIN"), 0x54a69840);
        assert_eq!(joaat("rain"), joaat("RAIN"));
        assert_eq!(joaat("SNOW"), 0xefb6eff6);
        // VIper's weather hashes are the joaat of the names, and all differ.
        assert_eq!(
            WEATHERS.iter().find(|(n, _)| *n == "Rain").unwrap().1,
            joaat("RAIN")
        );
        assert_eq!(
            WEATHERS.iter().find(|(n, _)| *n == "Thunder").unwrap().1,
            joaat("THUNDER")
        );
        let mut hashes: Vec<u32> = WEATHERS.iter().map(|(_, h)| *h).collect();
        hashes.sort_unstable();
        hashes.dedup();
        assert_eq!(hashes.len(), WEATHERS.len());
    }

    #[test]
    fn the_tracker_hashes_are_the_scripts_literals() {
        assert_eq!(joaat("tracker"), nat::TRACKER_CATEGORY);
        assert_eq!(joaat("integrated_tracker"), nat::TRACKER_PART);
        assert!(more::looks_like_part(nat::TRACKER_PART));
        assert!(!more::looks_like_part(0));
        assert!(!more::looks_like_part(1));
        assert!(!more::looks_like_part(nat::TRACKER_CATEGORY));
        assert!(more::spawn_clean());
        let s = more::VehicleState {
            stolen: Some(false),
            sprayable: None,
            lock: Some(1),
            tracker: Some(nat::TRACKER_PART),
        };
        assert_eq!(
            s.to_string(),
            "(stolen false, sprayable ?, lock 1, tracker part 0x3a402c7e)"
        );
    }

    #[test]
    fn a_weather_choice_is_found_by_its_name_in_the_titles_table() {
        let table = [joaat("CLEAR"), 0x1234_5678, joaat("RAIN"), joaat("THUNDER")];
        assert_eq!(index_of(&table, joaat("RAIN")), Some(2));
        assert_eq!(index_of(&table, joaat("Thunder")), Some(3));
        assert_eq!(index_of(&table, joaat("SMOG")), None);
        assert_eq!(index_of(&[], joaat("RAIN")), None);
    }

    #[test]
    fn every_game_row_of_the_menu_is_answered_here() {
        const { assert!(CHEAT_HEALTH < places::CHEATS) };
        let pages = leonida_menu::tree::pages();
        let ids: Vec<&str> = pages
            .iter()
            .flat_map(|p| p.items.iter().map(|i| i.id))
            .collect();
        // Every row but the menu's own and the teleports (the menu's player hook) is the game actions'; Undo teleport
        // (v0.5.4) and teleport to waypoint with the vehicle are the game actions' too.
        for id in &ids {
            let menus = id.starts_with("go.")
                || id.starts_with("drivermod.") // v0.5.10: the Driver Mod bridge, answered by the menu
                || (id.starts_with("teleport.")
                    && !matches!(*id, "teleport.vehicle_waypoint" | "teleport.undo"))
                || id.starts_with("menu.")
                || id.starts_with("settings.")
                || id.starts_with("hdr.")
                || *id == "world.mission_patches"
                || *id == "vehicles.spawn_mode";
            assert_eq!(ours(id), !menus, "{id}");
        }
        for id in [
            "player.heal",
            "player.god",
            "player.wanted",
            "player.never_wanted",
            "time.hour",
            "time.forward",
            "time.back",
            "time.paused",
            "time.system",
            "weather.type",
            "weather.freeze",
        ] {
            assert!(ids.contains(&id), "{id}");
            assert!(ours(id), "{id}");
        }
        assert!(
            ids.iter()
                .filter(|id| ours(id))
                .all(|id| !id.starts_with("go.")
                    && (!id.starts_with("teleport.")
                        || matches!(*id, "teleport.vehicle_waypoint" | "teleport.undo")))
        );
        assert!(
            ids.iter()
                .any(|id| id.starts_with(MODEL_PREFIX) && ours(id))
        );
    }

    #[test]
    fn script_commands_read() {
        let d = |r| Ok(Command::Do(r));
        assert_eq!(parse_command("info"), d(Request::Info));
        assert_eq!(parse_command(" cheat 2 "), d(Request::Cheat(2)));
        assert_eq!(parse_command("wanted 3"), d(Request::Wanted(3)));
        assert_eq!(
            parse_command("time 12"),
            d(Request::Time {
                hour: 12,
                minute: 0,
                second: 0
            })
        );
        assert_eq!(
            parse_command("time 7 30 15"),
            d(Request::Time {
                hour: 7,
                minute: 30,
                second: 15
            })
        );
        assert_eq!(parse_command("hours -2"), d(Request::Hours(-2)));
        assert_eq!(parse_command("pause 1"), d(Request::ClockPaused(true)));
        assert_eq!(parse_command("pause 0"), d(Request::ClockPaused(false)));
        assert_eq!(parse_command("weather 4"), d(Request::Weather(4)));
        assert_eq!(parse_command("weather free"), d(Request::WeatherFree));
        assert_eq!(parse_command("weather freeze"), d(Request::WeatherFreeze));
        assert_eq!(
            parse_command("weather RAIN"),
            Ok(Command::WeatherNamed("RAIN".into()))
        );
        assert_eq!(
            parse_command("spawn Sanchez"),
            d(Request::Spawn(model_key("sanchez")))
        );
        assert_eq!(parse_command("spawn 0x10d3"), d(Request::Spawn(0x10d3)));
        assert_eq!(parse_command("god 1"), d(Request::God(true)));
        assert_eq!(parse_command("god 0"), d(Request::God(false)));
        assert_eq!(
            parse_command("teleport 1 2.5 -3"),
            d(Request::Teleport {
                to: [1.0, 2.5, -3.0]
            })
        );
        for wrong in [
            "",
            "fly",
            "cheat",
            "cheat x",
            "cheat -1",
            "wanted",
            "time",
            "weather",
            "spawn",
            "spawn 0xzz",
            "god",
            "teleport 1 2",
            "teleport 1 2 inf",
            "nudge 0 0 1",
            "lift 4",
            "native 0x6471F11FF69D8A77",
        ] {
            assert!(parse_command(wrong).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn a_script_is_times_and_commands() {
        let script = parse_script("90:info; 95.5: time 12 0 0 ;100:weather RAIN;").unwrap();
        assert_eq!(script.len(), 3);
        assert_eq!(script[0], (90.0, Command::Do(Request::Info)));
        assert_eq!(script[1].0, 95.5);
        assert_eq!(script[2].1, Command::WeatherNamed("RAIN".into()));
        assert!(parse_script("").unwrap().is_empty());
        for wrong in ["info", "x:info", "-1:info", "5:fly", "5"] {
            assert!(parse_script(wrong).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn times_of_day_are_checked() {
        assert!(valid_time(0, 0, 0) && valid_time(23, 59, 59));
        assert!(
            !valid_time(24, 0, 0)
                && !valid_time(-1, 0, 0)
                && !valid_time(0, 60, 0)
                && !valid_time(0, 0, 60)
        );
        let (hour, minute, second) = local_time();
        assert!(valid_time(hour, minute, second));
    }

    /// The deferred call's three functions as the title's queue uses them: the argument copied into storage
    /// of the queue's, and the work a no-op while no title is there.
    #[test]
    fn the_closure_copies_its_ticket_and_does_nothing_without_a_title() {
        let closure = Closure {
            data: TICKET.as_ptr().cast(),
            call: deferred,
            copy: copy_ticket,
            drop: drop_ticket,
        };
        assert_eq!(std::mem::size_of::<Closure>(), 32);
        TICKET.store(0x1122_3344, Ordering::Relaxed);
        let mut storage = [0u32; 4];
        // SAFETY: our own functions on our own memory, as the queue calls them.
        unsafe {
            (closure.copy)(storage.as_mut_ptr(), closure.data);
            (closure.copy)(std::ptr::null_mut(), closure.data);
            if GAME.get().is_none() {
                (closure.call)(storage.as_mut_ptr());
            }
            (closure.drop)(storage.as_mut_ptr());
        }
        assert_eq!(storage[0], 0x1122_3344);
        // Before the title is mapped the game items say why, and the menu's own are not theirs.
        if GAME.get().is_none() {
            assert!(available("player.wanted").is_some_and(|r| r.is_err()));
            assert!(apply("model.sanchez", Value::None).is_some_and(|r| r.is_err()));
        }
        assert!(available("menu.scale").is_none() && apply("teleport.save", Value::None).is_none());
    }
}
