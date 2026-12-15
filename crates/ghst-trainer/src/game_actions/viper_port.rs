//! The VIper trainer rows that were dimmed in v0.3.0, ported from VIper's own source
//! (`mods/examples/trainer`, `viper` `story` / `spawn` / `query` / `scripts` / `cutscene`,
//! `viper-rt` `engine` / `script`) with the same 1.0.2.1 sites. Each action fails safe: it logs
//! and puts a footer message; it does not unwrap game pointers.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use leonida_menu::config::Config;
use leonida_menu::knobs;
use leonida_menu::model::Value;
use leonida_sites::engine::{
    self as eng, Engine, archetype, ped_params as pp, script_thread as st,
};

use super::{Game, PLAYER_PED_ID, read_u32};
use crate::log::line as log;
use crate::mem;
use crate::place;

// VIper `story` native hashes.
const GET_RELATIONSHIP_TIER: u64 = 0x079C_C8AC_D422_F8FD;
const SET_RELATIONSHIP_TIER: u64 = 0x3F29_BC09_7139_E9E0;
const IS_RELATIONSHIP_BROKEN: u64 = 0xD91F_18C8_268D_CF73;
const IS_RELATIONSHIP_LOCKED: u64 = 0x7FDE_211B_F54D_8DD8;
const GET_TEMPERAMENT_TIER: u64 = 0x6FD0_83FF_CF8D_1155;
const GET_TEMPERAMENT_SCORE: u64 = 0xDBC5_FD94_E329_B1B7;
const SET_TEMPERAMENT_SCORE: u64 = 0x4FA3_A918_D3A6_2600;
const SET_IRREDEEMABLE_STATE: u64 = 0xB99B_A0E3_611E_FFBB;

// VIper `query` native hashes.
const START_SHAPE_TEST_LOS_PROBE_SYNC: u64 = 0x5CE1_AA79_C886_F927;
const GET_SHAPE_TEST_RESULT: u64 = 0xAEF7_04E2_1217_5383;
const GET_ENTITY_HEADING: u64 = 0x91D0_AAF8_3DCF_226A;
const GET_ENTITY_MODEL: u64 = 0x6DEF_2C9A_2589_560C;
const REQUEST_MODEL: u64 = 0x9DB9_03CF_05D7_01C5;
const HAS_MODEL_LOADED: u64 = 0x622A_2E49_ED7C_4747;
const SET_MODEL_AS_NO_LONGER_NEEDED: u64 = 0xD742_B065_B526_9106;

const REL_NATIVES: [(&str, u64); 4] = [
    ("GET_RELATIONSHIP_TIER", GET_RELATIONSHIP_TIER),
    ("SET_RELATIONSHIP_TIER", SET_RELATIONSHIP_TIER),
    ("IS_RELATIONSHIP_BROKEN", IS_RELATIONSHIP_BROKEN),
    ("IS_RELATIONSHIP_LOCKED", IS_RELATIONSHIP_LOCKED),
];
const CRIM_NATIVES: [(&str, u64); 4] = [
    ("GET_TEMPERAMENT_TIER", GET_TEMPERAMENT_TIER),
    ("GET_TEMPERAMENT_SCORE", GET_TEMPERAMENT_SCORE),
    ("SET_TEMPERAMENT_SCORE", SET_TEMPERAMENT_SCORE),
    ("SET_IRREDEEMABLE_STATE", SET_IRREDEEMABLE_STATE),
];
const LOOK_NATIVES: [(&str, u64); 3] = [
    (
        "START_SHAPE_TEST_LOS_PROBE_SYNC",
        START_SHAPE_TEST_LOS_PROBE_SYNC,
    ),
    ("GET_SHAPE_TEST_RESULT", GET_SHAPE_TEST_RESULT),
    ("GET_ENTITY_HEADING", GET_ENTITY_HEADING),
];
const STREAM_NATIVES: [(&str, u64); 3] = [
    ("REQUEST_MODEL", REQUEST_MODEL),
    ("HAS_MODEL_LOADED", HAS_MODEL_LOADED),
    (
        "SET_MODEL_AS_NO_LONGER_NEEDED",
        SET_MODEL_AS_NO_LONGER_NEEDED,
    ),
];

const PROTAGONIST_CANDIDATES: [[u32; 2]; 2] =
    [[0x072B_3FF4, 0x257E_5BAC], [0xD058_819F, 0x2FE5_AF54]];
const TIER_NOT_FOUND: u32 = 6;

const COMPANION_DISTANCE_M: f32 = 3.0;
const PROP_DISTANCE_M: f32 = 2.0;
const COPY_RADIUS_M: f32 = 80.0;
const CLEAR_RADIUS: f32 = 60.0;
/// How near the last vehicle you used a vehicle must stand to be taken for it (the sweep spares it).
const LAST_RIDE_M: f32 = 3.0;
const LOOK_DISTANCE_M: f32 = 60.0;
const MODEL_WAIT: u64 = place::LAND_WAIT;
const KEEP_EVERY: u64 = 120; // ~2 s, as VIper's trainer re-applies story pins and skip-checkpoint.

const MOD_CONTROLLER: u32 = 0xB63F_E7D7;
const MOD_FAIL_UI: u32 = 0xBAB1_B2FB;
const SKIP_MISSION_JCC_OFF: usize = 0x1FF47;
const SKIP_MISSION_PAYLOAD_OFF: usize = 0x1FF4A;
const SKIP_MISSION_ORIG_25: [u8; 25] = [
    0xD7, 0x32, 0x94, 0x19, 0xB7, 0xB2, 0xC9, 0xC5, 0xF1, 0xB1, 0xB3, 0x11, 0x46, 0xB9, 0xD3, 0xC1,
    0x20, 0xA6, 0x44, 0x1F, 0xCD, 0x45, 0xFC, 0x46, 0x99,
];
const SKIP_MISSION_JCC_ARM: u8 = 0xE0;
const SKIP_MISSION_PAYLOAD: [u8; 22] = [
    0x19, 0xB7, 0x1A, 0x90, 0xDD, 0x0B, 0xF6, 0xC2, 0xD5, 0x0B, 0x5E, 0x67, 0xB1, 0xB3, 0x85, 0x1D,
    0xA7, 0x7C, 0xC1, 0x69, 0x19, 0x65,
];

struct BytePatch {
    module: u32,
    off: usize,
    ctx: &'static [u8],
    at: usize,
    new: &'static [u8],
}

const SKIP_PATCHES: &[BytePatch] = &[
    BytePatch {
        module: MOD_CONTROLLER,
        off: 0x18CA3,
        ctx: &[
            0x57, 0x14, 0x47, 0xFE, 0xDD, 0x0B, 0xE5, 0xD3, 0x20, 0xA6, 0x30, 0x9F, 0xAE, 0xE0,
            0x35,
        ],
        at: 8,
        new: &[0x20, 0xA6, 0xE0],
    },
    BytePatch {
        module: MOD_FAIL_UI,
        off: 0x2CB4,
        ctx: &[
            0xAB, 0x9D, 0x4F, 0xBC, 0x59, 0xC6, 0xAD, 0x00, 0x57, 0x14, 0xA0, 0x87, 0x39, 0xA0,
        ],
        at: 8,
        new: &[0xDD, 0x0B],
    },
];

/// A formerly dimmed VIper row, now done here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extra {
    Relationship,
    Criminal,
    ClearArea,
    Companion,
    Prop,
    Look,
    SkipMission,
    SkipCheckpoint,
    SkipCutscene,
}

/// 0 = follow the story; 1..=4 = pinned level.
static REL_PIN: AtomicI32 = AtomicI32::new(0);
static CRIM_PIN: AtomicI32 = AtomicI32::new(0);
static SKIP_CP: AtomicBool = AtomicBool::new(false);
static KEPT_AT: AtomicU64 = AtomicU64::new(0);
static COMPANION: AtomicU64 = AtomicU64::new(0);
static PROP: AtomicU64 = AtomicU64::new(0);

struct PendingSpawn {
    kind: Extra,
    hash: u64,
    since: u64,
}

static PENDING: Mutex<Option<PendingSpawn>> = Mutex::new(None);
static BUSY: AtomicBool = AtomicBool::new(false);

/// Armed skip-mission bytecode base, and when to disarm / restore (VIper: 150 ms then 50 ms).
static SKIP_CODE: AtomicUsize = AtomicUsize::new(0);
static SKIP_DISARM_AT: Mutex<Option<Instant>> = Mutex::new(None);
static SKIP_RESTORE_AT: Mutex<Option<Instant>> = Mutex::new(None);

pub fn configure(config: &Config) {
    COMPANION.store(config.companion, Ordering::Relaxed);
    PROP.store(config.prop, Ordering::Relaxed);
}

/// What [`Game::patch_skip_checkpoint`] says when no mission's scripts are loaded.
const NOT_IN_MISSION: &str = "not loaded (not in a mission)";
/// Whether "waiting" was said (so it is logged once per mission).
static CP_SAID: AtomicBool = AtomicBool::new(false);

pub fn mission_patches() -> bool {
    leonida_menu::config::mission_patches()
}

pub fn busy() -> bool {
    BUSY.load(Ordering::Relaxed) || SKIP_CODE.load(Ordering::Relaxed) != 0
}

pub fn keep_due(frame: u64) -> bool {
    busy()
        || ((REL_PIN.load(Ordering::Relaxed) != 0
            || CRIM_PIN.load(Ordering::Relaxed) != 0
            || SKIP_CP.load(Ordering::Relaxed))
            && frame >= KEPT_AT.load(Ordering::Relaxed) + KEEP_EVERY)
}

fn pending() -> std::sync::MutexGuard<'static, Option<PendingSpawn>> {
    PENDING.lock().unwrap_or_else(|e| e.into_inner())
}

fn refresh_busy() {
    BUSY.store(pending().is_some(), Ordering::Relaxed);
}

fn missing_natives(game: &Game, list: &[(&str, u64)]) -> Option<String> {
    list.iter()
        .find(|(_, h)| game.natives.find(*h).is_none())
        .map(|(name, _)| {
            format!("Not in this executable: the title's native {name} was not found.")
        })
}

fn missing_sites(game: &Game, sites: &[Engine]) -> Option<String> {
    game.engine
        .first_missing(sites)
        .map(|name| format!("Not in this executable: VIper's {name} site was not found."))
}

fn patches_off() -> String {
    "Turn on Allow mission script patches in Settings first (off by default so this cannot clash with other mods)."
        .into()
}

/// Why this row cannot work in this run, if so.
pub fn missing(game: &Game, extra: Extra) -> Option<String> {
    match extra {
        Extra::Relationship => missing_natives(game, &REL_NATIVES),
        Extra::Criminal => missing_natives(game, &CRIM_NATIVES),
        Extra::Look => missing_natives(game, &LOOK_NATIVES),
        Extra::ClearArea => missing_sites(
            game,
            &[
                Engine::LocalPlayerPed,
                Engine::PedPool,
                Engine::VehiclePool,
                Engine::VehicleDelete,
                Engine::PedDelete,
                Engine::PedCanBeDeleted,
                Engine::VehicleNonrandomOccupant,
                Engine::EntityScriptOwner,
            ],
        ),
        Extra::Companion => missing_natives(game, &STREAM_NATIVES).or_else(|| {
            missing_sites(
                game,
                &[
                    Engine::LocalPlayerPed,
                    Engine::GetArchetypeFromHash,
                    Engine::HasModelLoaded,
                    Engine::PedParamsInit,
                    Engine::CreatePedFromParams,
                    Engine::PedPostCreate,
                    Engine::StreamingRefRelease,
                ],
            )
        }),
        Extra::Prop => missing_sites(
            game,
            &[
                Engine::LocalPlayerPed,
                Engine::ObjectPool,
                Engine::ObjectCreateAt,
                Engine::ScriptOwnerDefault,
                Engine::GroundZ,
            ],
        ),
        Extra::SkipMission | Extra::SkipCheckpoint => {
            if !mission_patches() {
                return Some(patches_off());
            }
            missing_sites(game, &[Engine::ScriptThreads, Engine::ScriptThreadCount])
        }
        Extra::SkipCutscene => missing_sites(
            game,
            &[
                Engine::AnimSceneManager,
                Engine::AnimSceneManagerLock,
                Engine::AnimSceneCanSkip,
                Engine::AnimSceneSkip,
                Engine::ReadLockEnter,
                Engine::ReadLockLeave,
            ],
        ),
    }
}

pub fn feat(id: &str) -> Option<Extra> {
    Some(match id {
        "player.relationship" => Extra::Relationship,
        "player.criminal" => Extra::Criminal,
        "world.clear_area" => Extra::ClearArea,
        "world.companion" => Extra::Companion,
        "world.prop" => Extra::Prop,
        "world.look" => Extra::Look,
        "world.skip_mission" => Extra::SkipMission,
        "world.skip_checkpoint" => Extra::SkipCheckpoint,
        "world.skip_cutscene" => Extra::SkipCutscene,
        _ => return None,
    })
}

pub fn value(extra: Extra) -> Option<Value> {
    Some(match extra {
        Extra::Relationship => Value::Index(REL_PIN.load(Ordering::Relaxed).clamp(0, 4) as usize),
        Extra::Criminal => Value::Index(CRIM_PIN.load(Ordering::Relaxed).clamp(0, 4) as usize),
        Extra::SkipCheckpoint => Value::Bool(SKIP_CP.load(Ordering::Relaxed)),
        _ => return None,
    })
}

fn plausible(p: usize) -> bool {
    (0x1_0000..0x7FFF_FFFF_0000).contains(&p) && p & 7 == 0
}

fn vec3_slots(v: [f32; 3]) -> [u64; 2] {
    [
        u64::from(v[0].to_bits()) | (u64::from(v[1].to_bits()) << 32),
        u64::from(v[2].to_bits()),
    ]
}

fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    let (dx, dy, dz) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    (dx * dx + dy * dy + dz * dz).sqrt()
}

impl Game {
    pub(super) fn local_ped(&self) -> Result<usize, String> {
        let at = self.eng(Engine::LocalPlayerPed)?;
        let ped = mem::read_u64(at).unwrap_or(0) as usize;
        plausible(ped)
            .then_some(ped)
            .ok_or_else(|| "there is no player".into())
    }

    fn entity_id(&self, ent: usize) -> Option<u32> {
        read_u32(ent + eng::ENTITY_ID)
    }

    fn model_of(&self, ent: usize) -> u64 {
        let arch = mem::read_u64(ent + eng::ENTITY_ARCHETYPE).unwrap_or(0) as usize;
        if !plausible(arch) {
            return 0;
        }
        mem::read_u64(arch + eng::ARCHETYPE_MODEL_HASH).unwrap_or(0)
    }

    pub(super) fn heading_of(&self, ent: usize) -> Option<f32> {
        let b = mem::read_vec(ent + eng::ENTITY_FORWARD, 8)?;
        let x = f32::from_le_bytes(b[0..4].try_into().ok()?);
        let y = f32::from_le_bytes(b[4..8].try_into().ok()?);
        Some((-x).atan2(y))
    }

    pub(super) fn ahead_of(&self, ent: usize, metres: f32) -> Result<[f32; 3], String> {
        let at = self
            .position_of(ent)
            .ok_or("the player's position did not read")?;
        let h = self
            .heading_of(ent)
            .ok_or("the player's heading did not read")?;
        Ok(add(at, [-(h.sin()) * metres, h.cos() * metres, 0.0]))
    }

    fn pool_ptr(&self, site: Engine) -> Result<usize, String> {
        let g = self.eng(site)?;
        let p = mem::read_u64(g).unwrap_or(0) as usize;
        plausible(p).then_some(p).ok_or_else(|| {
            format!(
                "{} pool is not there",
                eng::ENGINE_SITES[site as usize].viper
            )
        })
    }

    pub(super) fn pool_live(&self, site: Engine) -> Result<Vec<usize>, String> {
        let p = self.pool_ptr(site)?;
        let storage = mem::read_u64(p + eng::pool::STORAGE).unwrap_or(0) as usize;
        let stride = read_u32(p + eng::pool::STRIDE).unwrap_or(0) as usize;
        let cap = (read_u32(p + eng::pool::CAPACITY).unwrap_or(0) as usize).min(1 << 14);
        let flags = mem::read_u64(p + eng::pool::FLAGS).unwrap_or(0) as usize;
        let mask = read_u32(p + eng::pool::LIVE_MASK).unwrap_or(0);
        if !plausible(storage) || stride == 0 || !plausible(flags) {
            return Err("a pool's storage did not read".into());
        }
        let mut out = Vec::new();
        // One read for every slot's flags (the sweep of v0.5.6 runs this a few times a second); a slot at a time if
        // that read fails.
        let bulk = mem::read_vec(flags, 4 * cap);
        for i in 0..cap {
            let f = match bulk.as_deref().and_then(|b| b.get(4 * i..4 * i + 4)) {
                Some(b) => u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
                None => match read_u32(flags + 4 * i) {
                    Some(f) => f,
                    None => continue,
                },
            };
            if mask & !f == 0 {
                out.push(storage + stride * i);
            }
        }
        Ok(out)
    }

    pub(super) fn lookup_model(&self, hash: u64) -> Result<(u32, u8), String> {
        let at = self.eng(Engine::GetArchetypeFromHash)?;
        let mut id = archetype::INVALID_MODEL_ID;
        // SAFETY: the game's function at a site checked by its bytes.
        let arch =
            unsafe {
                std::mem::transmute::<usize, unsafe extern "win64" fn(u64, *mut u32, u8) -> usize>(
                    at,
                )(hash, &raw mut id, 0)
            };
        if arch == 0 || id & archetype::INVALID_MODEL_ID == archetype::INVALID_MODEL_ID {
            return Err("unknown model".into());
        }
        let kind = mem::read_vec(arch + archetype::MODEL_TYPE, 1)
            .map(|b| b[0] & archetype::MODEL_TYPE_MASK)
            .unwrap_or(0);
        Ok((id, kind))
    }

    pub(super) fn model_id_loaded(&self, id: u32) -> Result<bool, String> {
        let at = self.eng(Engine::HasModelLoaded)?;
        // SAFETY: the game's function at a site checked by its bytes.
        let loaded =
            unsafe { std::mem::transmute::<usize, unsafe extern "win64" fn(u32) -> u8>(at)(id) };
        Ok(loaded != 0)
    }

    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn do_extra(
        &self,
        extra: Extra,
        value: Value,
        frame: u64,
    ) -> Result<String, String> {
        if let Some(why) = missing(self, extra) {
            return Err(why);
        }
        match extra {
            Extra::Relationship => self.set_relationship(value),
            Extra::Criminal => self.set_criminal(value),
            Extra::ClearArea => unsafe { self.clear_area() },
            Extra::Companion => unsafe { self.start_spawn(Extra::Companion, frame) },
            Extra::Prop => unsafe { self.spawn_prop() },
            Extra::Look => unsafe { self.look() },
            Extra::SkipMission => unsafe { self.skip_mission() },
            Extra::SkipCheckpoint => self.set_skip_checkpoint(matches!(value, Value::Bool(true))),
            Extra::SkipCutscene => unsafe { self.skip_cutscene() },
        }
    }

    /// Re-applies pinned story rows and the skip-checkpoint patch, finishes a waiting spawn, and
    /// restores skip-mission bytecode after VIper's delay.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn keep_port(&self, frame: u64) {
        if let Err(why) = unsafe { self.keep_companion(frame) } {
            log(&format!("update {frame}: {why}"));
        }
        unsafe { self.keep_skip_mission() };
        let due = frame >= KEPT_AT.load(Ordering::Relaxed) + KEEP_EVERY;
        if !due {
            return;
        }
        KEPT_AT.store(frame, Ordering::Relaxed);
        let rel = REL_PIN.load(Ordering::Relaxed);
        if rel >= 1 {
            let _ = self.apply_relationship(rel);
        }
        let crim = CRIM_PIN.load(Ordering::Relaxed);
        if crim >= 1 {
            let _ = self.apply_criminal(crim);
        }
        if SKIP_CP.load(Ordering::Relaxed) && mission_patches() {
            match self.patch_skip_checkpoint(true) {
                Ok("applied") => {
                    CP_SAID.store(false, Ordering::Relaxed);
                    log(&format!(
                        "update {frame}: skip checkpoint: a mission loaded; its scripts patched"
                    ));
                    knobs::notify("Skip checkpoint on fail: applied to this mission.", false);
                }
                Ok(NOT_IN_MISSION) if !CP_SAID.swap(true, Ordering::Relaxed) => {
                    log(&format!(
                        "update {frame}: skip checkpoint: the mission ended; waiting for the next"
                    ));
                }
                Ok(_) => {}
                Err(why) => log(&format!("update {frame}: skip checkpoint: {why}")),
            }
        }
    }
}

impl Game {
    fn set_relationship(&self, value: Value) -> Result<String, String> {
        let i = match value {
            Value::Index(i) => i,
            Value::Number(n) => n.round().clamp(0.0, 4.0) as usize,
            _ => 0,
        };
        if i == 0 {
            REL_PIN.store(0, Ordering::Relaxed);
            return Ok("relationship: following the story again".into());
        }
        self.apply_relationship(i as i32)?;
        REL_PIN.store(i as i32, Ordering::Relaxed);
        Ok(format!("relationship: pinned at {i}/4"))
    }

    fn apply_relationship(&self, level: i32) -> Result<(), String> {
        let tier = level - 1; // engine is 0..=3
        // SAFETY: on the title's thread; SET_RELATIONSHIP_TIER takes (i32).
        unsafe { self.native(SET_RELATIONSHIP_TIER, &[tier as u32 as u64]) }?;
        let now = unsafe { self.native(GET_RELATIONSHIP_TIER, &[]) }?[0] as i32;
        if now != tier {
            let locked = unsafe { self.native(IS_RELATIONSHIP_LOCKED, &[]) }?[0] & 0xFF != 0;
            let broken = unsafe { self.native(IS_RELATIONSHIP_BROKEN, &[]) }?[0] & 0xFF != 0;
            if locked || broken {
                return Err("relationship is locked by the story".into());
            }
        }
        Ok(())
    }

    fn set_criminal(&self, value: Value) -> Result<String, String> {
        let i = match value {
            Value::Index(i) => i,
            Value::Number(n) => n.round().clamp(0.0, 4.0) as usize,
            _ => 0,
        };
        if i == 0 {
            CRIM_PIN.store(0, Ordering::Relaxed);
            return Ok("criminal status: following the story again".into());
        }
        self.apply_criminal(i as i32)?;
        CRIM_PIN.store(i as i32, Ordering::Relaxed);
        Ok(format!("criminal status: pinned at {i}/4"))
    }

    fn apply_criminal(&self, level: i32) -> Result<(), String> {
        let status = match level {
            1 => Criminal::Psycho,
            2 => Criminal::Violent,
            3 => Criminal::Hardened,
            4 => Criminal::Professional,
            _ => return Err("criminal status is 1-4".into()),
        };
        let mut updated = 0usize;
        for candidates in PROTAGONIST_CANDIDATES {
            for hash in candidates {
                if self.apply_criminal_to(hash, status)? {
                    updated += 1;
                    break;
                }
            }
        }
        if updated == 0 {
            return Err("criminal status: no protagonist temperament was found".into());
        }
        Ok(())
    }

    fn get_tier(&self, char_hash: u32) -> Result<u32, String> {
        Ok(unsafe { self.native(GET_TEMPERAMENT_TIER, &[u64::from(char_hash)]) }?[0] as u32)
    }
    fn get_score(&self, char_hash: u32) -> Result<f32, String> {
        Ok(f32::from_bits(
            unsafe { self.native(GET_TEMPERAMENT_SCORE, &[u64::from(char_hash)]) }?[0] as u32,
        ))
    }
    fn set_score(&self, char_hash: u32, score: f32) -> Result<(), String> {
        let args = [u64::from(char_hash), u64::from(score.to_bits())];
        unsafe { self.native(SET_TEMPERAMENT_SCORE, &args) }?;
        Ok(())
    }
    fn set_irredeemable(&self, char_hash: u32, state: i32) -> Result<(), String> {
        unsafe {
            self.native(
                SET_IRREDEEMABLE_STATE,
                &[u64::from(char_hash), state as u32 as u64],
            )
        }?;
        Ok(())
    }

    fn apply_criminal_to(&self, char_hash: u32, target: Criminal) -> Result<bool, String> {
        let current = self.get_tier(char_hash)?;
        if current == TIER_NOT_FOUND {
            return Ok(false);
        }
        let want = target.to_engine();
        self.set_irredeemable(char_hash, 0)?;
        if current == want {
            return Ok(true);
        }
        let original = self.get_score(char_hash)?;
        let chosen = match target {
            Criminal::Psycho => {
                self.set_score(char_hash, -100.0)?;
                if self.get_tier(char_hash)? == want {
                    Some(-100.0)
                } else {
                    self.set_score(char_hash, -1000.0)?;
                    (self.get_tier(char_hash)? == want).then_some(-1000.0)
                }
            }
            Criminal::Professional => {
                self.set_score(char_hash, 100.0)?;
                if self.get_tier(char_hash)? == want {
                    Some(100.0)
                } else {
                    self.set_score(char_hash, 1000.0)?;
                    (self.get_tier(char_hash)? == want).then_some(1000.0)
                }
            }
            Criminal::Violent | Criminal::Hardened => {
                let mut lo = -1000.0f32;
                let mut hi = 1000.0f32;
                for _ in 0..14 {
                    let mid = 0.5 * (lo + hi);
                    self.set_score(char_hash, mid)?;
                    if self.get_tier(char_hash)? < want {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let band_lo = hi;
                let mut lo = band_lo;
                let mut hi = 1000.0f32;
                for _ in 0..14 {
                    let mid = 0.5 * (lo + hi);
                    self.set_score(char_hash, mid)?;
                    if self.get_tier(char_hash)? <= want {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let mid = 0.5 * (band_lo + lo);
                self.set_score(char_hash, mid)?;
                (self.get_tier(char_hash)? == want).then_some(mid)
            }
        };
        if chosen.is_none() {
            let _ = self.set_score(char_hash, original);
            return Err("could not match criminal status tier".into());
        }
        Ok(true)
    }
}

#[derive(Clone, Copy)]
enum Criminal {
    Psycho,
    Violent,
    Hardened,
    Professional,
}

impl Criminal {
    fn to_engine(self) -> u32 {
        match self {
            Self::Psycho => 2,
            Self::Violent => 4,
            Self::Hardened => 5,
            Self::Professional => 7,
        }
    }
}

impl Game {
    unsafe fn is_ambient(&self, ent: usize) -> bool {
        let pop = (read_u32(ent + eng::ENTITY_POPULATION).unwrap_or(0) >> 18) & 0xF;
        if !(1..=5).contains(&pop) {
            return false;
        }
        let at = match self.eng(Engine::EntityScriptOwner) {
            Ok(at) => at,
            Err(_) => return false,
        };
        let owner = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(usize) -> usize>(at)(ent)
        };
        owner == 0
    }

    unsafe fn clear_area(&self) -> Result<String, String> {
        let player = self.local_ped()?;
        let center = self
            .position_of(player)
            .ok_or("the player's position did not read")?;
        let keep = self.player_vehicle_ptr().unwrap_or(0);
        let r2 = CLEAR_RADIUS * CLEAR_RADIUS;
        let near = |e: usize| {
            self.position_of(e).is_some_and(|p| {
                let (dx, dy, dz) = (p[0] - center[0], p[1] - center[1], p[2] - center[2]);
                dx * dx + dy * dy + dz * dz <= r2
            })
        };
        let delete_vehicle = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(usize, u32)>(
                self.eng(Engine::VehicleDelete)?,
            )
        };
        let occupied = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(u32) -> bool>(
                self.eng(Engine::VehicleNonrandomOccupant)?,
            )
        };
        let deletable = unsafe {
            std::mem::transmute::<
                usize,
                unsafe extern "win64" fn(usize, u8, u8, u8, u8, u8, u8) -> bool,
            >(self.eng(Engine::PedCanBeDeleted)?)
        };
        let delete_ped = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(usize, u8)>(
                self.eng(Engine::PedDelete)?,
            )
        };
        const MAX_VEHICLES: u32 = 30;
        const MAX_PEDS: u32 = 10;
        let (mut vehicles, mut peds) = (0u32, 0u32);
        for v in self.pool_live(Engine::VehiclePool)? {
            if vehicles >= MAX_VEHICLES {
                break;
            }
            let Some(id) = self.entity_id(v) else {
                continue;
            };
            if v != keep && near(v) && unsafe { self.is_ambient(v) } && !unsafe { occupied(id) } {
                unsafe { delete_vehicle(v, 0) };
                vehicles += 1;
            }
        }
        for p in self.pool_live(Engine::PedPool)? {
            if peds >= MAX_PEDS {
                break;
            }
            if p != player
                && near(p)
                && unsafe { self.is_ambient(p) }
                && unsafe { deletable(p, 0, 0, 0, 0, 0, 0) }
            {
                unsafe { delete_ped(p, 0) };
                peds += 1;
            }
        }
        let line = format!(
            "clear area: removed {vehicles} vehicles and {peds} people (ambient only, within {CLEAR_RADIUS:.0} m)"
        );
        knobs::notify(&line, false);
        log(&line);
        Ok(line)
    }

    /// Traffic and Pedestrians off: removes the ambient cars and people between [population::KEEP_NEAR_M] and
    /// [population::SWEEP_RADIUS_M] of the player that a sweep first saw at least [population::MIN_AGE] ago, at most
    /// [population::MAX_VEHICLES_PER_SWEEP] vehicles and [population::MAX_PEDS_PER_SWEEP] people a time, within
    /// [population::SWEEP_BUDGET]. Method: Kerosene's Density None sweep (MIT, src/world.cpp, from akarakalp's pull
    /// request #111) and its deleteEntity (src/game.cpp): the script natives, each entity made the script's own and
    /// checked to exist, a vehicle's people before the vehicle. v0.5.6 used the engine's raw delete functions here
    /// instead; under LARP that took drivers out of moving cars (see [population]).
    ///
    /// Never touched: you, your vehicle and the one you last used, anything GHST made, the story character a swap
    /// left beside you, anything that is not ambient, a vehicle with a non-random occupant or a player in it, a
    /// vehicle that is attached or towed, a ped in or getting into a vehicle (its vehicle's turn takes it).
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    pub(super) unsafe fn sweep_population(
        &self,
        traffic_off: bool,
        peds_off: bool,
    ) -> Result<super::population::Swept, String> {
        use super::nat::N;
        use super::population as pop;
        let started = Instant::now();
        // Every native the sweep calls, before anything is done: a build without one removes nothing.
        for n in [
            N::DOES_ENTITY_EXIST,
            N::SET_ENTITY_AS_MISSION_ENTITY,
            N::DELETE_PED,
            N::DELETE_VEHICLE,
            N::GET_PED_IN_VEHICLE_SEAT,
            N::IS_PED_A_PLAYER,
            N::IS_ENTITY_ATTACHED,
            N::GET_VEHICLE_PED_IS_USING,
        ] {
            if self.natives.find(n.hash).is_none() {
                return Err(format!(
                    "the game's native {} was not found, so nothing is removed",
                    n.name
                ));
            }
        }
        crate::log::breadcrumb("sweep: start (your ped, position and vehicle)");
        let player = self.local_ped()?;
        let center = self
            .position_of(player)
            .ok_or("the player's position did not read")?;
        let keep = self.player_vehicle_ptr().unwrap_or(0);
        // A car you drove stays yours after you get out: every vehicle you are seen in is remembered, and the one
        // the game names as the last you used (where it stands now) is spared too.
        if let Some(id) = self.entity_id(keep).filter(|_| keep != 0) {
            pop::mark_ours(keep, id);
        }
        let last_ride = unsafe {
            self.ped_h()
                .ok()
                .and_then(|me| self.vehicle_h(me))
                .and_then(|v| self.coords_of(v).ok())
        };
        let is_last_ride = |e: usize| {
            last_ride.is_some_and(|spot| {
                self.position_of(e)
                    .is_some_and(|p| dist(p, spot) <= LAST_RIDE_M)
            })
        };
        let in_ring = |e: usize| self.position_of(e).is_some_and(|p| pop::in_ring(center, p));
        let spared = |e: usize| {
            e == player || e == keep || self.entity_id(e).is_some_and(|id| pop::is_ours(e, id))
        };
        let occupied = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(u32) -> bool>(
                self.eng(Engine::VehicleNonrandomOccupant)?,
            )
        };
        let deletable = unsafe {
            std::mem::transmute::<
                usize,
                unsafe extern "win64" fn(usize, u8, u8, u8, u8, u8, u8) -> bool,
            >(self.eng(Engine::PedCanBeDeleted)?)
        };
        let yes = |n: N, h: [u64; 2]| {
            // SAFETY: forwarded; each takes one entity and answers a bool.
            unsafe { self.call(n, &h) }.is_ok_and(|r| r[0] & 0xFF != 0)
        };
        let exists = |h: [u64; 2]| h != [0, 0] && yes(N::DOES_ENTITY_EXIST, h);
        // Kerosene's deleteEntity: the script's own first, then the delete (which clears the reference it is given).
        // v0.5.9: a breadcrumb before each of the two natives, so a crash names the step.
        let remove = |h: [u64; 2], delete: N| {
            let mut r = h;
            // SAFETY: forwarded; (entity, true, true), then the address of the 16-byte reference.
            unsafe {
                crate::log::breadcrumb(&format!(
                    "sweep: SET_ENTITY_AS_MISSION_ENTITY before {}",
                    delete.name
                ));
                let _ = self.call(N::SET_ENTITY_AS_MISSION_ENTITY, &[h[0], h[1], 1, 1]);
                crate::log::breadcrumb(&format!("sweep: {}", delete.name));
                let _ = self.call(delete, &[r.as_mut_ptr() as u64]);
            }
            !exists(h)
        };
        let hidden = super::character_swap::hidden_ref();
        let checked_max = (pop::MAX_CHECKED_PER_SWEEP / 2) as usize;
        let mut out = pop::Swept::default();

        // Everything is picked before anything is deleted; only the ones a sweep saw [MIN_AGE] ago or more.
        crate::log::breadcrumb("sweep: reading the ped and vehicle pools");
        let mut people = Vec::new();
        if peds_off {
            for p in self.pool_live(Engine::PedPool)? {
                if people.len() >= checked_max {
                    break;
                }
                if spared(p) || !in_ring(p) || !unsafe { self.is_ambient(p) } {
                    continue;
                }
                let Some(id) = self.entity_id(p) else {
                    continue;
                };
                // The pointer path names a ped's vehicle where it reads (not under LARP); the handle check below
                // covers the rest.
                if !pop::old_enough(p, id, started)
                    || self.ped_vehicle_ptr(p).is_some()
                    || hidden.is_some_and(|h| self.script_ref(p).is_ok_and(|r| r == h))
                {
                    continue;
                }
                people.push(p);
            }
        }
        let mut cars = Vec::new();
        if traffic_off {
            for v in self.pool_live(Engine::VehiclePool)? {
                if cars.len() >= checked_max {
                    break;
                }
                if spared(v) || !in_ring(v) || is_last_ride(v) || !unsafe { self.is_ambient(v) } {
                    continue;
                }
                let Some(id) = self.entity_id(v) else {
                    continue;
                };
                if !pop::old_enough(v, id, started) || unsafe { occupied(id) } {
                    continue;
                }
                cars.push(v);
            }
        }

        if !people.is_empty() {
            crate::log::breadcrumb(&format!(
                "sweep: removing up to {} people on foot (of {} picked)",
                pop::MAX_PEDS_PER_SWEEP,
                people.len()
            ));
        }
        for p in people {
            if out.peds >= pop::MAX_PEDS_PER_SWEEP {
                break;
            }
            if pop::over_budget(started, Instant::now()) {
                out.out_of_time = true;
                break;
            }
            crate::log::breadcrumb(
                "sweep: a person on foot: can it be deleted, does it exist, is it a player, is it in a vehicle",
            );
            if !unsafe { deletable(p, 0, 0, 0, 0, 0, 0) } {
                continue;
            }
            let Ok(h) = self.script_ref(p) else {
                continue;
            };
            // In or getting into a vehicle (GET_VEHICLE_PED_IS_USING): its vehicle's turn takes it with the vehicle.
            if !exists(h) || yes(N::IS_PED_A_PLAYER, h) || unsafe { self.vehicle_h(h) }.is_some() {
                continue;
            }
            if remove(h, N::DELETE_PED) {
                out.peds += 1;
            }
        }

        if !cars.is_empty() && !out.out_of_time {
            crate::log::breadcrumb(&format!(
                "sweep: removing up to {} vehicles and the people in them (of {} picked)",
                pop::MAX_VEHICLES_PER_SWEEP,
                cars.len()
            ));
        }
        'cars: for v in cars {
            if out.vehicles >= pop::MAX_VEHICLES_PER_SWEEP || out.out_of_time {
                break;
            }
            if pop::over_budget(started, Instant::now()) {
                out.out_of_time = true;
                break;
            }
            crate::log::breadcrumb(
                "sweep: a vehicle: does it exist, is it attached, who is in its seats (GET_PED_IN_VEHICLE_SEAT)",
            );
            let Ok(h) = self.script_ref(v) else {
                continue;
            };
            if !exists(h) {
                continue;
            }
            if yes(N::IS_ENTITY_ATTACHED, h) {
                out.kept += 1;
                continue;
            }
            let mut inside: Vec<[u64; 2]> = Vec::new();
            for seat in pop::SEATS {
                // SAFETY: forwarded; GET_PED_IN_VEHICLE_SEAT (vehicle, seat).
                let Ok(r) = (unsafe {
                    self.call(
                        N::GET_PED_IN_VEHICLE_SEAT,
                        &[h[0], h[1], seat as u32 as u64],
                    )
                }) else {
                    continue;
                };
                let occupant = [r[0], r[1]];
                if !exists(occupant) || inside.contains(&occupant) {
                    continue;
                }
                if yes(N::IS_PED_A_PLAYER, occupant) {
                    out.kept += 1;
                    continue 'cars;
                }
                inside.push(occupant);
            }
            for occupant in &inside {
                remove(*occupant, N::DELETE_PED);
            }
            // A vehicle is never deleted with someone still in it.
            if inside.iter().any(|o| exists(*o)) {
                out.kept += 1;
                continue;
            }
            out.peds += inside.len() as u32;
            if remove(h, N::DELETE_VEHICLE) {
                out.vehicles += 1;
            }
        }
        crate::log::breadcrumb(&format!(
            "sweep: done ({} vehicles, {} people removed, {} left, {} µs{})",
            out.vehicles,
            out.peds,
            out.kept,
            started.elapsed().as_micros(),
            if out.out_of_time { ", out of time" } else { "" }
        ));
        pop::prune_seen(Instant::now());
        Ok(out)
    }

    fn player_vehicle_ptr(&self) -> Option<usize> {
        let ped = self.local_ped().ok()?;
        self.ped_vehicle_ptr(ped)
    }

    /// The vehicle a ped sits in, from its vehicle info (the engine's own pointer); None on foot or if it did not read.
    fn ped_vehicle_ptr(&self, ped: usize) -> Option<usize> {
        let get = self.eng(Engine::PedComponent51).ok()?;
        let comp = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(usize) -> usize>(get)(ped)
        };
        if !plausible(comp) {
            return None;
        }
        let info = comp + eng::PED_VEHICLE_INFO;
        let flags = mem::read_vec(info + eng::VEHICLE_INFO_FLAGS, 1)?;
        if flags[0] & eng::IN_VEHICLE == 0 {
            return None;
        }
        let id = read_u32(info + eng::VEHICLE_INFO_VEHICLE_ID)?;
        let from = self.eng(Engine::VehicleFromId).ok()?;
        let v = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(u32) -> usize>(from)(id)
        };
        plausible(v).then_some(v)
    }
}

impl Game {
    unsafe fn look(&self) -> Result<String, String> {
        let me = unsafe { self.native(PLAYER_PED_ID, &[]) }?;
        if me[0] == 0 && me[1] == 0 {
            return Err("there is no player".into());
        }
        let ped = self.local_ped()?;
        let eye = add(
            self.position_of(ped)
                .ok_or("the player's position did not read")?,
            [0.0, 0.0, 0.6],
        );
        let ahead = add(self.ahead_of(ped, LOOK_DISTANCE_M)?, [0.0, 0.0, 0.6]);
        let mut args = Vec::new();
        args.extend(vec3_slots(eye));
        args.extend(vec3_slots(ahead));
        args.push(u64::MAX); // Hits::EVERYTHING
        args.extend_from_slice(&me[..2]);
        args.push(0);
        let test = unsafe { self.native(START_SHAPE_TEST_LOS_PROBE_SYNC, &args) }?[0] as i32;
        if test == 0 {
            return Err("the game has no free shape test".into());
        }
        #[repr(C, align(16))]
        struct V4([f32; 4]);
        let mut hit = 0u32;
        let (mut end, mut normal) = (V4([0.0; 4]), V4([0.0; 4]));
        let mut ent = [0u64; 2];
        let r = [
            test as u32 as u64,
            &raw mut hit as usize as u64,
            &raw mut end as usize as u64,
            &raw mut normal as usize as u64,
            &raw mut ent as usize as u64,
            0,
        ];
        let status = unsafe { self.native(GET_SHAPE_TEST_RESULT, &r) }?[0] as i32;
        let text = if status != 2 || hit == 0 {
            "Nothing ahead".into()
        } else {
            let pos = [end.0[0], end.0[1], end.0[2]];
            let d = dist(pos, eye);
            if ent[0] == 0 && ent[1] == 0 {
                format!("The world (ground or a building) at {d:.1} m")
            } else {
                let model = unsafe { self.native(GET_ENTITY_MODEL, &ent) }
                    .ok()
                    .map(|r| r[0])
                    .unwrap_or(0);
                if model != 0 {
                    format!("Entity {model:#x} at {d:.1} m")
                } else {
                    format!("An entity at {d:.1} m")
                }
            }
        };
        let line = format!("look: {text}");
        knobs::notify(&text, false);
        log(&line);
        Ok(line)
    }
}

impl Game {
    unsafe fn start_spawn(&self, kind: Extra, frame: u64) -> Result<String, String> {
        let ped = self.local_ped()?;
        let hash = match kind {
            Extra::Companion => self.companion_model(ped)?,
            Extra::Prop => return unsafe { self.spawn_prop() },
            _ => return Err("not a spawn".into()),
        };
        *pending() = Some(PendingSpawn {
            kind,
            hash,
            since: frame,
        });
        refresh_busy();
        unsafe { self.keep_companion(frame) }?;
        if pending().is_some() {
            Ok(format!(
                "companion: requesting model {hash:#x} (waiting for it to load)"
            ))
        } else {
            Ok("companion: spawned".into())
        }
    }

    fn companion_model(&self, me: usize) -> Result<u64, String> {
        if let h @ 1.. = COMPANION.load(Ordering::Relaxed) {
            return Ok(h);
        }
        let at = self.ahead_of(me, COMPANION_DISTANCE_M)?;
        if let Some(p) = self.nearest_of(Engine::PedPool, at, COPY_RADIUS_M, Some(me)) {
            let h = self.model_of(p);
            if h != 0 {
                return Ok(h);
            }
        }
        let h = self.model_of(me);
        (h != 0).then_some(h).ok_or_else(|| {
            "no companion model (set companion in ghst-trainer.ini, or stand near a ped)".into()
        })
    }

    fn nearest_of(
        &self,
        pool: Engine,
        at: [f32; 3],
        radius: f32,
        skip: Option<usize>,
    ) -> Option<usize> {
        let mut best = None;
        for e in self.pool_live(pool).ok()? {
            if skip == Some(e) {
                continue;
            }
            let Some(p) = self.position_of(e) else {
                continue;
            };
            let d = dist(p, at);
            if d <= radius && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((e, d));
            }
        }
        best.map(|(e, _)| e)
    }

    unsafe fn keep_companion(&self, frame: u64) -> Result<(), String> {
        let Some(p) = pending().as_ref().map(|p| (p.kind, p.hash, p.since)) else {
            return Ok(());
        };
        unsafe { self.native(REQUEST_MODEL, &[p.1, 1]) }?;
        let loaded = unsafe { self.native(HAS_MODEL_LOADED, &[p.1]) }?[0] & 0xFF != 0;
        if !loaded {
            if frame.saturating_sub(p.2) >= MODEL_WAIT {
                *pending() = None;
                refresh_busy();
                let _ = unsafe { self.native(SET_MODEL_AS_NO_LONGER_NEEDED, &[p.1]) };
                let why = format!(
                    "Companion not spawned: model {:#x} did not load in {MODEL_WAIT} updates (about 5 s).",
                    p.1
                );
                knobs::notify(&why, true);
                return Err(why);
            }
            return Ok(());
        }
        let result = unsafe { self.finish_companion(p.1) };
        *pending() = None;
        refresh_busy();
        let _ = unsafe { self.native(SET_MODEL_AS_NO_LONGER_NEEDED, &[p.1]) };
        match result {
            Ok(line) => {
                knobs::notify("Companion spawned", false);
                log(&line);
                Ok(())
            }
            Err(why) => {
                knobs::notify(&why, true);
                Err(why)
            }
        }
    }

    unsafe fn finish_companion(&self, hash: u64) -> Result<String, String> {
        let (id, kind) = self.lookup_model(hash)?;
        if kind != archetype::TYPE_PED {
            return Err("companion: that model is not a ped".into());
        }
        if !self.model_id_loaded(id)? {
            return Err("companion: the model is not in memory".into());
        }
        let me = self.local_ped()?;
        let at = self.ahead_of(me, COMPANION_DISTANCE_M)?;
        let heading = self
            .heading_of(me)
            .ok_or("the player's heading did not read")?
            + std::f32::consts::PI;
        let ptr = unsafe { self.create_ped(id, at, heading)? };
        Ok(format!(
            "spawned ped {hash:#x} at ({:.1}, {:.1}, {:.1}) ptr {ptr:#x}",
            at[0], at[1], at[2]
        ))
    }

    unsafe fn spawn_prop(&self) -> Result<String, String> {
        let me = self.local_ped()?;
        let at = self.ahead_of(me, PROP_DISTANCE_M)?;
        let hash = if let h @ 1.. = PROP.load(Ordering::Relaxed) {
            h
        } else {
            let near = self.nearest_prop(at, COPY_RADIUS_M).ok_or(
                "no prop nearby to copy (set prop in ghst-trainer.ini, or stand near a prop)",
            )?;
            let h = self.model_of(near);
            if h == 0 {
                return Err("the nearby prop's model did not read".into());
            }
            h
        };
        if let Ok((_, kind)) = self.lookup_model(hash)
            && (kind == archetype::TYPE_PED || kind == archetype::TYPE_VEHICLE)
        {
            return Err("prop: that model is a ped or a vehicle".into());
        }
        let heading = self
            .heading_of(me)
            .ok_or("the player's heading did not read")?;
        let z = unsafe { self.ground_z([at[0], at[1], at[2] + 2.0]) }
            .or_else(|| unsafe { self.terrain(at[0], at[1]) })
            .unwrap_or(at[2]);
        let at = [at[0], at[1], z];
        let ptr = unsafe { self.create_object(hash, at, heading)? };
        let line = format!(
            "spawned object {hash:#x} at ({:.1}, {:.1}, {:.1}) ptr {ptr:#x}",
            at[0], at[1], at[2]
        );
        knobs::notify("Prop placed", false);
        log(&line);
        Ok(line)
    }

    fn nearest_prop(&self, at: [f32; 3], radius: f32) -> Option<usize> {
        let mut best = None;
        for e in self.pool_live(Engine::ObjectPool).ok()? {
            let h = self.model_of(e);
            if h == 0 {
                continue;
            }
            let drawable = mem::read_u64(e + eng::ENTITY_DRAWABLE).unwrap_or(0) as usize;
            if drawable == 0 {
                continue;
            }
            let Some(p) = self.position_of(e) else {
                continue;
            };
            let d = dist(p, at);
            if d <= radius && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((e, d));
            }
        }
        best.map(|(e, _)| e)
    }

    pub(super) unsafe fn create_ped(
        &self,
        model_id: u32,
        at: [f32; 3],
        heading: f32,
    ) -> Result<usize, String> {
        if !at.iter().all(|c| c.is_finite()) || !heading.is_finite() {
            return Err("position and heading must be finite".into());
        }
        let init = unsafe {
            std::mem::transmute::<
                usize,
                unsafe extern "win64" fn(*mut u8, *const u32, *const [f32; 16]),
            >(self.eng(Engine::PedParamsInit)?)
        };
        let create = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(*mut u8) -> usize>(
                self.eng(Engine::CreatePedFromParams)?,
            )
        };
        let post = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(usize, i32, u8)>(
                self.eng(Engine::PedPostCreate)?,
            )
        };
        let release_ref = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(usize, usize)>(
                self.eng(Engine::StreamingRefRelease)?,
            )
        };
        let (s, c) = (heading.sin(), heading.cos());
        // VIper basis: right (c, s, 0), forward (-s, c, 0), up (0,0,1)
        let m: [f32; 16] = [
            c, s, 0.0, 0.0, -s, c, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, at[0], at[1], at[2], 0.0,
        ];
        #[repr(C, align(32))]
        struct Block([u8; pp::SIZE]);
        let mut params = Block([0; pp::SIZE]);
        let id = model_id;
        unsafe { init(params.0.as_mut_ptr(), &id, &m) };
        fn put<T: Copy>(buf: &mut [u8], off: usize, v: T) {
            if off + size_of::<T>() <= buf.len() {
                unsafe { std::ptr::write_unaligned(buf.as_mut_ptr().add(off).cast::<T>(), v) };
            }
        }
        put(&mut params.0, pp::KIND, pp::KIND_VALUE);
        put(&mut params.0, pp::SOURCE, pp::SOURCE_VALUE);
        put(&mut params.0, pp::ENTITY_TYPE, pp::ENTITY_TYPE_VALUE);
        put(&mut params.0, pp::FLAG_60, 0u8);
        put(&mut params.0, pp::FLAG_64, 1u8);
        put(&mut params.0, pp::FLAG_69, 1u8);
        let ped = unsafe { create(params.0.as_mut_ptr()) };
        if ped != 0 && plausible(ped) {
            unsafe { post(ped, 0, 0) };
        }
        let base = params.0.as_mut_ptr() as usize;
        let r = mem::read_u64(base + pp::REF).unwrap_or(0) as usize;
        if r != 0 && plausible(r) {
            unsafe { release_ref(r, base + pp::REF) };
        }
        unsafe { std::ptr::write((base + pp::REF) as *mut usize, 0) };
        let obj = mem::read_u64(base + pp::RELEASE_OBJ).unwrap_or(0) as usize;
        if plausible(obj) {
            let vt = mem::read_u64(obj).unwrap_or(0) as usize;
            if plausible(vt) {
                let rel = mem::read_u64(vt + pp::RELEASE_OBJ_VT_SLOT).unwrap_or(0) as usize;
                if rel != 0 {
                    unsafe {
                        std::mem::transmute::<usize, unsafe extern "win64" fn(usize)>(rel)(obj)
                    };
                }
            }
        }
        if ped != 0
            && plausible(ped)
            && let Some(id) = self.entity_id(ped)
        {
            // v0.5.6: a ped GHST made (companion, swapped-in character) is never swept as ambient.
            super::population::mark_ours(ped, id);
        }
        (ped != 0 && plausible(ped))
            .then_some(ped)
            .ok_or_else(|| "ped creation refused (pool full or model not loaded)".into())
    }

    unsafe fn create_object(&self, hash: u64, at: [f32; 3], heading: f32) -> Result<usize, String> {
        if !at.iter().all(|c| c.is_finite()) || !heading.is_finite() {
            return Err("position and heading must be finite".into());
        }
        let (s, c) = (heading.sin(), heading.cos());
        #[repr(C, align(32))]
        struct Mtx([[f32; 4]; 4]);
        let m = Mtx([
            [c, s, 0.0, 0.0],
            [-s, c, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [at[0], at[1], at[2], 0.0],
        ]);
        let owner_at = self.eng(Engine::ScriptOwnerDefault)?;
        let owner = read_u32(owner_at).unwrap_or(0);
        let create = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(u64, *const Mtx, u32, u32) -> usize>(
                self.eng(Engine::ObjectCreateAt)?,
            )
        };
        let ptr = unsafe { create(hash, &m, 1, owner) };
        (ptr != 0 && plausible(ptr))
            .then_some(ptr)
            .ok_or_else(|| "object creation refused (pool full or unknown model)".into())
    }
}

impl Game {
    fn programs(&self) -> Result<Vec<usize>, String> {
        let table_g = self.eng(Engine::ScriptThreads)?;
        let count_g = self.eng(Engine::ScriptThreadCount)?;
        let table = mem::read_u64(table_g).unwrap_or(0) as usize;
        let n = read_u32(count_g)
            .map_or(0, |v| (v as u16) as usize)
            .min(1024);
        if !plausible(table) {
            return Err("the script thread table did not read".into());
        }
        let mut progs = Vec::new();
        for i in 0..n {
            let p = mem::read_u64(table + 8 * i).unwrap_or(0) as usize;
            if !plausible(p) {
                continue;
            }
            let id = read_u32(p + st::ID).unwrap_or(0);
            let state = mem::read_vec(p + st::STATE, 1).map(|b| b[0]).unwrap_or(0);
            if id == 0 || !(st::STATE_LIVE_MIN..=st::STATE_LIVE_MAX).contains(&state) {
                continue;
            }
            let prog = mem::read_u64(p + st::PROGRAM).unwrap_or(0) as usize;
            if plausible(prog) && !progs.contains(&prog) {
                progs.push(prog);
            }
        }
        let mut i = 0;
        while i < progs.len() && progs.len() < 400 {
            let p = progs[i];
            i += 1;
            let ni = read_u32(p + st::PROGRAM_IMPORT_COUNT).unwrap_or(0) as usize;
            let it = mem::read_u64(p + st::PROGRAM_IMPORTS).unwrap_or(0) as usize;
            if ni == 0 || ni > 1000 || !plausible(it) {
                continue;
            }
            for k in 0..ni {
                let m = mem::read_u64(it + st::PROGRAM_IMPORT_STRIDE * k).unwrap_or(0) as usize;
                if plausible(m) && !progs.contains(&m) {
                    progs.push(m);
                }
            }
        }
        Ok(progs)
    }

    fn module_code(&self, hash: u32) -> Option<(usize, usize)> {
        for p in self.programs().ok()? {
            if read_u32(p + st::PROGRAM_HASH) != Some(hash) {
                continue;
            }
            let code = mem::read_u64(p + st::PROGRAM_CODE).unwrap_or(0) as usize;
            let len = read_u32(p + st::PROGRAM_CODE_LEN).unwrap_or(0) as usize;
            if plausible(code) && len > 0 && len < 32 << 20 {
                return Some((code, len));
            }
        }
        None
    }

    fn set_skip_checkpoint(&self, on: bool) -> Result<String, String> {
        if !mission_patches() {
            return Err(patches_off());
        }
        let status = self.patch_skip_checkpoint(on)?;
        // v0.4.0 fix: v0.3.1 compared the status with "not loaded" while it is "not loaded (not in a mission)"; the
        // toggle now says plainly that it waits, and stays on to be applied when a mission's scripts load.
        SKIP_CP.store(on, Ordering::Relaxed);
        CP_SAID.store(status == NOT_IN_MISSION, Ordering::Relaxed);
        let line = match (on, status) {
            (true, NOT_IN_MISSION) => {
                "skip checkpoint on fail: on, waiting: no mission is loaded; patched when one loads"
                    .to_owned()
            }
            _ => format!(
                "skip checkpoint on fail: {}: {status}",
                if on { "on" } else { "off" }
            ),
        };
        knobs::notify(&line, false);
        Ok(line)
    }

    fn patch_skip_checkpoint(&self, on: bool) -> Result<&'static str, String> {
        let mut plan = Vec::new();
        for p in SKIP_PATCHES {
            let Some((code, len)) = self.module_code(p.module) else {
                return Ok(NOT_IN_MISSION);
            };
            if p.off + p.new.len() > len {
                return Err("skip-checkpoint script bytes did not match this build".into());
            }
            let start = p
                .off
                .checked_sub(p.at)
                .ok_or("skip-checkpoint script bytes did not match this build")?;
            let buf = mem::read_vec(code + start, p.ctx.len())
                .ok_or("skip-checkpoint script bytes could not be read")?;
            match check_patch(&buf, p) {
                None => return Err("skip-checkpoint script bytes did not match this build".into()),
                Some(is_patched) => plan.push((code, p, is_patched)),
            }
        }
        if plan.iter().all(|&(_, _, is_patched)| is_patched == on) {
            return Ok("already set");
        }
        for (code, p, is_patched) in plan {
            if is_patched == on {
                continue;
            }
            let bytes: &[u8] = if on {
                p.new
            } else {
                &p.ctx[p.at..p.at + p.new.len()]
            };
            if !write_bytes(code + p.off, bytes) {
                return Err("skip-checkpoint could not write script bytes".into());
            }
        }
        Ok("applied")
    }

    unsafe fn skip_mission(&self) -> Result<String, String> {
        if !mission_patches() {
            return Err(patches_off());
        }
        let Some((code, len)) = self.module_code(MOD_CONTROLLER) else {
            knobs::notify("No mission is active.", true);
            return Ok("skip mission: no mission is active".into());
        };
        if len < SKIP_MISSION_JCC_OFF + SKIP_MISSION_ORIG_25.len() {
            return Err("skip-mission script bytes did not match this build".into());
        }
        let buf = mem::read_vec(code + SKIP_MISSION_JCC_OFF, SKIP_MISSION_ORIG_25.len())
            .ok_or("skip-mission script bytes could not be read")?;
        match check_skip_mission(&buf) {
            None => return Err("skip-mission script bytes did not match this build".into()),
            Some(true) => return Ok("skip mission: already armed".into()),
            Some(false) => {}
        }
        if !write_bytes(code + SKIP_MISSION_PAYLOAD_OFF, &SKIP_MISSION_PAYLOAD) {
            return Err("skip-mission could not write script bytes".into());
        }
        std::sync::atomic::fence(Ordering::SeqCst);
        if !write_bytes(code + SKIP_MISSION_JCC_OFF + 2, &[SKIP_MISSION_JCC_ARM]) {
            return Err("skip-mission could not arm the jump".into());
        }
        SKIP_CODE.store(code, Ordering::Relaxed);
        *SKIP_DISARM_AT.lock().unwrap_or_else(|e| e.into_inner()) =
            Some(Instant::now() + Duration::from_millis(150));
        *SKIP_RESTORE_AT.lock().unwrap_or_else(|e| e.into_inner()) = None;
        knobs::notify("Skip mission armed.", false);
        Ok("skip mission: armed (will restore script bytes after a moment)".into())
    }

    unsafe fn keep_skip_mission(&self) {
        let code = SKIP_CODE.load(Ordering::Relaxed);
        if code == 0 {
            return;
        }
        let now = Instant::now();
        let disarm_at = *SKIP_DISARM_AT.lock().unwrap_or_else(|e| e.into_inner());
        let restore_at = *SKIP_RESTORE_AT.lock().unwrap_or_else(|e| e.into_inner());
        let still = self.module_code(MOD_CONTROLLER).is_some_and(|(c, len)| {
            c == code && len >= SKIP_MISSION_JCC_OFF + SKIP_MISSION_ORIG_25.len()
        });
        if let Some(at) = disarm_at
            && now >= at
        {
            if still {
                let _ = write_bytes(code + SKIP_MISSION_JCC_OFF + 2, &[SKIP_MISSION_ORIG_25[2]]);
                std::sync::atomic::fence(Ordering::SeqCst);
                *SKIP_DISARM_AT.lock().unwrap_or_else(|e| e.into_inner()) = None;
                *SKIP_RESTORE_AT.lock().unwrap_or_else(|e| e.into_inner()) =
                    Some(now + Duration::from_millis(50));
            } else {
                SKIP_CODE.store(0, Ordering::Relaxed);
                *SKIP_DISARM_AT.lock().unwrap_or_else(|e| e.into_inner()) = None;
            }
        }
        if let Some(at) = restore_at
            && now >= at
        {
            if still {
                let _ = write_bytes(code + SKIP_MISSION_PAYLOAD_OFF, &SKIP_MISSION_ORIG_25[3..]);
            }
            SKIP_CODE.store(0, Ordering::Relaxed);
            *SKIP_RESTORE_AT.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
    }

    unsafe fn skip_cutscene(&self) -> Result<String, String> {
        let scenes = unsafe { self.read_scenes()? }.len();
        let mut n = unsafe { self.skip_cutscenes(false)? };
        let mut forced = false;
        // v0.4.0 fallback: a scene the script has not yet marked skippable was left playing. With mission script
        // patches allowed, it is marked skippable (VIper's force path, `skip_cutscenes(true)`) and tried again.
        if n == 0 && mission_patches() {
            n = unsafe { self.skip_cutscenes(true)? };
            forced = true;
        }
        log(&format!(
            "cutscene: {scenes} anim scene(s) read; {n} skipped{}",
            if forced {
                " (forced: marked skippable first)"
            } else {
                ""
            }
        ));
        let line = if n > 0 {
            format!(
                "skipped {n} cutscene(s){}",
                if forced { " (forced)" } else { "" }
            )
        } else if mission_patches() {
            "No cutscene could be skipped now (none playing).".into()
        } else {
            "No cutscene could be skipped now (none playing, or not skippable yet: Settings > Allow mission script patches lets it force one).".into()
        };
        knobs::notify(&line, n == 0);
        log(&format!("cutscene: {line}"));
        Ok(line)
    }

    unsafe fn skip_cutscenes(&self, force: bool) -> Result<u32, String> {
        use eng::anim_scene as a;
        let scenes = unsafe { self.read_scenes()? };
        let can_skip = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(*const [u32; 4]) -> u8>(
                self.eng(Engine::AnimSceneCanSkip)?,
            )
        };
        let skip = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(*const [u32; 4])>(
                self.eng(Engine::AnimSceneSkip)?,
            )
        };
        let mut n = 0u32;
        for s in &scenes {
            let is_cut = s.def_flags & (a::DEF_CUTSCENE | a::DEF_SKIPPABLE) != 0
                && (a::STATE_STARTING..=a::STATE_PLAYING).contains(&s.state);
            if !is_cut || s.was_skipped {
                continue;
            }
            if force
                && !s.script_skippable
                && plausible(s.ptr)
                && let Some(b) = mem::read_vec(s.ptr + a::FLAGS_496, 1)
            {
                let _ = write_bytes(s.ptr + a::FLAGS_496, &[b[0] | a::SKIPPABLE_BY_SCRIPT]);
            }
            let mut r = [0u32; 4];
            r[a::REF_ID / 4] = s.id;
            if unsafe { can_skip(&r) } != 0 {
                unsafe { skip(&r) };
                n += 1;
            }
        }
        Ok(n)
    }

    unsafe fn read_scenes(&self) -> Result<Vec<Scene>, String> {
        use eng::anim_scene as a;
        let mgr = mem::read_u64(self.eng(Engine::AnimSceneManager)?).unwrap_or(0) as usize;
        if !plausible(mgr) {
            return Ok(Vec::new());
        }
        let lock = self.eng(Engine::AnimSceneManagerLock)?;
        let enter = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(*mut usize, usize)>(
                self.eng(Engine::ReadLockEnter)?,
            )
        };
        let leave = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(usize)>(
                self.eng(Engine::ReadLockLeave)?,
            )
        };
        let mut guard = 0usize;
        unsafe { enter(&raw mut guard, lock) };
        let mut out = Vec::new();
        let groups = read_u32(mgr + a::MGR_GROUP_COUNT).unwrap_or(0) as usize;
        let base = mem::read_u64(mgr + a::MGR_GROUPS).unwrap_or(0) as usize;
        if plausible(base) && groups <= 64 {
            for gi in 0..groups {
                let grp = base + a::MGR_GROUP_SIZE * gi;
                for j in 0..16 {
                    if mem::read_vec(grp + j, 1).is_none_or(|b| b[0] >= 0x80) {
                        continue;
                    }
                    let e = grp + 16 + 16 * j;
                    let id = read_u32(e).unwrap_or(0);
                    let scene = mem::read_u64(e + 8).unwrap_or(0) as usize;
                    if !plausible(scene) {
                        continue;
                    }
                    let def = mem::read_u64(scene + a::DEFINITION).unwrap_or(0) as usize;
                    let flags = mem::read_vec(scene + a::FLAGS_496, 1)
                        .map(|b| b[0])
                        .unwrap_or(0);
                    let def_flags = if plausible(def) {
                        mem::read_vec(def + a::DEF_FLAGS, 1)
                            .map(|b| b[0])
                            .unwrap_or(0)
                    } else {
                        0
                    };
                    out.push(Scene {
                        id,
                        ptr: scene,
                        state: read_u32(scene + a::STATE).unwrap_or(0),
                        def_flags,
                        script_skippable: flags & a::SKIPPABLE_BY_SCRIPT != 0,
                        was_skipped: flags & a::WAS_SKIPPED != 0,
                    });
                }
            }
        }
        unsafe { leave(lock) };
        Ok(out)
    }
}

struct Scene {
    id: u32,
    ptr: usize,
    state: u32,
    def_flags: u8,
    script_skippable: bool,
    was_skipped: bool,
}

fn check_patch(buf: &[u8], p: &BytePatch) -> Option<bool> {
    if buf.len() != p.ctx.len() {
        return None;
    }
    let n = p.new.len();
    if buf[..p.at] != p.ctx[..p.at] || buf[p.at + n..] != p.ctx[p.at + n..] {
        return None;
    }
    if buf[p.at..p.at + n] == p.ctx[p.at..p.at + n] {
        Some(false)
    } else if &buf[p.at..p.at + n] == p.new {
        Some(true)
    } else {
        None
    }
}

fn check_skip_mission(buf: &[u8]) -> Option<bool> {
    if buf.len() != SKIP_MISSION_ORIG_25.len() {
        return None;
    }
    if buf == SKIP_MISSION_ORIG_25 {
        Some(false)
    } else if buf[..2] == SKIP_MISSION_ORIG_25[..2]
        && (buf[2] == SKIP_MISSION_JCC_ARM || buf[2] == SKIP_MISSION_ORIG_25[2])
        && buf[3..] == SKIP_MISSION_PAYLOAD
    {
        Some(true)
    } else {
        None
    }
}

fn write_bytes(at: usize, bytes: &[u8]) -> bool {
    if at == 0 || bytes.is_empty() {
        return false;
    }
    // SAFETY: caller verified this is the live script (or flag) buffer and the bytes match this build.
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), at as *mut u8, bytes.len());
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skip_checkpoint_windows_match_viper() {
        let p = &SKIP_PATCHES[0];
        let mut buf = vec![0u8; p.ctx.len()];
        buf.copy_from_slice(p.ctx);
        assert_eq!(check_patch(&buf, p), Some(false));
        buf[p.at..p.at + p.new.len()].copy_from_slice(p.new);
        assert_eq!(check_patch(&buf, p), Some(true));
        buf[0] ^= 0xFF;
        assert_eq!(check_patch(&buf, p), None);
        let p = &SKIP_PATCHES[1];
        let mut buf = vec![0u8; p.ctx.len()];
        buf.copy_from_slice(p.ctx);
        assert_eq!(check_patch(&buf, p), Some(false));
        buf[p.at..p.at + p.new.len()].copy_from_slice(p.new);
        assert_eq!(check_patch(&buf, p), Some(true));
    }

    #[test]
    fn skip_mission_window_matches_viper() {
        let mut buf = SKIP_MISSION_ORIG_25.to_vec();
        assert_eq!(check_skip_mission(&buf), Some(false));
        buf[2] = SKIP_MISSION_JCC_ARM;
        buf[3..].copy_from_slice(&SKIP_MISSION_PAYLOAD);
        assert_eq!(check_skip_mission(&buf), Some(true));
        buf[0] ^= 0xFF;
        assert_eq!(check_skip_mission(&buf), None);
    }

    #[test]
    fn story_levels_are_viper() {
        assert_eq!(Criminal::Psycho.to_engine(), 2);
        assert_eq!(Criminal::Professional.to_engine(), 7);
        assert_eq!(PROTAGONIST_CANDIDATES[0][0], 0x072B_3FF4);
    }
}
