//! Taking over another ped, the way worldsmith by worldsmithh's Trainer VI switches characters
//! (`core/src/swap.rs`, GPL-3.0-or-later): the player is moved into an existing ped with
//! `CHANGE_PLAYER_TO_PED` (NativeDB `_0x0AB768C90340657C`, player, ped, three flags; returns bool).
//! The other lead is the partner the game keeps (`GET_PARTNER_CHARACTER_HASH` ->
//! `VI_GET_PERSISTENT_CHARACTER` -> `_GET_PERSCHAR_PED_INDEX`). "Play as" a model makes a ped of it beside
//! you and takes that over; "Play as nearest person" takes over the closest living human within 10 m who is
//! not a story character. The ped you were is kept, so "Yourself" takes it back (and removes a ped GHST made
//! for you to play as). GHST's old Character path, `SET_PLAYER_MODEL`, is not used any more.
//!
//! Re-implemented from the natives and their NativeDB signatures; no worldsmith code is copied. Natives take
//! an entity as a 16-byte script reference (two slots). For a ped GHST only has as an engine object (one it
//! made, or one from the ped pool), the title's own `Entity_MakeScriptRef` makes that reference
//! (modpapi/scripthook-vi `src/games/gta6/vi_ecs.h:14`; worldsmith calls the same function in `handle_of`).

use std::sync::Mutex;

use leonida_menu::knobs;
use leonida_menu::peds;
use leonida_sites::engine::{self as eng, Engine};

use super::Game;
use crate::log::line as log;

/// `super::PLAYER_PED_ID() -> entity`.
/// `GET_PLAYER_INDEX() -> int`.
const GET_PLAYER_INDEX: u64 = 0x26A8_372B_B81C_7A4F;
/// `_0x0AB768C90340657C(int player, entity ped, bool, bool, bool) -> bool`: worldsmith's CHANGE_PLAYER_TO_PED.
const CHANGE_PLAYER_TO_PED: u64 = 0x0AB7_68C9_0340_657C;
/// `_0xD619914E19AA62DD() -> int`: worldsmith's GET_PARTNER_CHARACTER_HASH.
const GET_PARTNER_CHARACTER_HASH: u64 = 0xD619_914E_19AA_62DD;
/// `VI_GET_PERSISTENT_CHARACTER(uint character) -> entity`: worldsmith's QUERY_PERSCHAR_INDEX_FROM_HASH.
const VI_GET_PERSISTENT_CHARACTER: u64 = 0xCFF4_391A_EED2_20A9;
/// `_GET_PERSCHAR_PED_INDEX(entity perschar) -> entity`.
const GET_PERSCHAR_PED_INDEX: u64 = 0x9351_E011_CE38_F58E;
/// `_GET_PERSCHAR_INDEX_FROM_PED_INDEX(entity ped) -> entity`.
const GET_PERSCHAR_INDEX_FROM_PED_INDEX: u64 = 0xC2AF_EF69_CD5E_1C47;
/// `VI_GET_PERSCHAR_CHARACTER_HASH(entity perschar) -> int`.
const VI_GET_PERSCHAR_CHARACTER_HASH: u64 = 0xE14D_40F7_F7B2_B95D;
const DOES_ENTITY_EXIST: u64 = 0xD1F0_E988_2BD4_2914;
pub(super) const IS_PED_DEAD_OR_DYING: u64 = 0x7736_AFC7_CCE8_2124;
const IS_PED_HUMAN: u64 = 0x566D_8862_467F_F9E2;
const IS_PED_IN_ANY_VEHICLE: u64 = 0xE2DA_35F4_6685_4298;
const IS_PLAYER_SWITCH_IN_PROGRESS: u64 = 0xAD68_86E2_12DF_34E0;
/// `_0xDDDB538E4C474272() -> bool`: worldsmith's CHARACTER_IS_SWITCHING.
const CHARACTER_IS_SWITCHING: u64 = 0xDDDB_538E_4C47_4272;
pub(super) const IS_SCREEN_FADED_OUT: u64 = 0x20D0_07B8_0AB8_D37F;
/// `_0x5729033625EDA6F2() -> bool`: worldsmith's IS_CUTSCENE_PLAYING.
pub(super) const IS_CUTSCENE_PLAYING: u64 = 0x5729_0336_25ED_A6F2;
const GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS: u64 = 0x4F1E_D7B7_E766_0CD7;
const GET_ENTITY_MODEL: u64 = 0x6DEF_2C9A_2589_560C;
const REQUEST_MODEL: u64 = 0x9DB9_03CF_05D7_01C5;
const HAS_MODEL_LOADED: u64 = 0x622A_2E49_ED7C_4747;
pub(super) const SET_MODEL_AS_NO_LONGER_NEEDED: u64 = 0xD742_B065_B526_9106;
const SET_ENTITY_AS_MISSION_ENTITY: u64 = 0xF7D1_A791_23E6_3D77;
/// `DELETE_PED(Ped*)`: takes the address of the 16-byte reference (modpapi/scripthook-vi `docs/TRAINER.md:299`).
const DELETE_PED: u64 = 0x066C_9A3A_33F1_0EBF;

/// How many updates a model is waited for (about 5 s at 60 a second).
const MODEL_WAIT: u64 = crate::place::LAND_WAIT;
/// How far "Play as nearest person" looks (worldsmith: 10 m).
const NEAREST_M: f32 = 10.0;
/// Where a spawned ped is put: beside the player.
const BESIDE_M: f32 = 1.5;

/// What a Character row asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swap {
    /// The other lead (Jason while you are Lucia, or Lucia while you are Jason).
    Lead,
    /// The closest living human within 10 m who is not a story character.
    Nearest,
    /// A ped of this model, made beside you.
    Model(u64),
    /// Back into the ped you were.
    Back,
}

/// The ped you were before taking over another, and the ped GHST made for you to play as (if any).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Taken {
    own: [u64; 2],
    made: Option<[u64; 2]>,
    /// The model of the ped you play as now (for the menu's "Current" chip).
    model: u64,
}

static TAKEN: Mutex<Option<Taken>> = Mutex::new(None);

/// A "play as" waiting for its model to load.
struct Pending {
    hash: u64,
    since: u64,
}

static PENDING: Mutex<Option<Pending>> = Mutex::new(None);

fn taken() -> std::sync::MutexGuard<'static, Option<Taken>> {
    TAKEN.lock().unwrap_or_else(|e| e.into_inner())
}

fn pending() -> std::sync::MutexGuard<'static, Option<Pending>> {
    PENDING.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn busy() -> bool {
    pending().is_some() || settle().is_some() || hidden().is_some() || watch().is_some()
}

const SWAP_NATIVES: [(&str, u64); 7] = [
    ("super::PLAYER_PED_ID", super::PLAYER_PED_ID),
    ("GET_PLAYER_INDEX", GET_PLAYER_INDEX),
    ("CHANGE_PLAYER_TO_PED", CHANGE_PLAYER_TO_PED),
    ("DOES_ENTITY_EXIST", DOES_ENTITY_EXIST),
    (
        "GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS",
        GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS,
    ),
    ("super::SET_ENTITY_COORDS", super::SET_ENTITY_COORDS),
    ("GET_ENTITY_MODEL", GET_ENTITY_MODEL),
];

const LEAD_NATIVES: [(&str, u64); 3] = [
    ("GET_PARTNER_CHARACTER_HASH", GET_PARTNER_CHARACTER_HASH),
    ("VI_GET_PERSISTENT_CHARACTER", VI_GET_PERSISTENT_CHARACTER),
    ("GET_PERSCHAR_PED_INDEX", GET_PERSCHAR_PED_INDEX),
];

const SPAWN_SITES: [Engine; 5] = [
    Engine::PedParamsInit,
    Engine::CreatePedFromParams,
    Engine::PedPostCreate,
    Engine::StreamingRefRelease,
    Engine::GetArchetypeFromHash,
];

/// Why a Character row cannot work in this run, if so.
pub fn missing(game: &Game, id: &str) -> Option<String> {
    let not_found =
        |name: &str| format!("Not in this executable: the title's {name} was not found.");
    if let Some((name, _)) = SWAP_NATIVES
        .iter()
        .find(|(_, h)| game.natives.find(*h).is_none())
    {
        return Some(not_found(&format!("native {name}")));
    }
    if id == "swap.lead"
        && let Some((name, _)) = LEAD_NATIVES
            .iter()
            .find(|(_, h)| game.natives.find(*h).is_none())
    {
        return Some(not_found(&format!("native {name}")));
    }
    let needs_ref = id == "swap.nearest" || (id.starts_with("ped.") && id != "ped.yourself");
    if needs_ref && game.engine.get(Engine::EntityMakeRef).is_none() {
        return Some(not_found(
            "function that makes a script reference (ENTITY_MAKE_SCRIPT_REF)",
        ));
    }
    if id.starts_with("ped.")
        && id != "ped.yourself"
        && let Some(name) = game.engine.first_missing(&SPAWN_SITES)
    {
        return Some(not_found(&format!("ped spawn function {name}")));
    }
    None
}

/// A Vector3 argument: x and y packed in the first slot, z in the second.
fn vec3(v: [f32; 3]) -> [u64; 2] {
    [
        u64::from(v[0].to_bits()) | (u64::from(v[1].to_bits()) << 32),
        u64::from(v[2].to_bits()),
    ]
}

fn name_of(hash: u64) -> String {
    peds::ped_of(hash).map_or_else(
        || format!("{hash:#018x}"),
        |p| format!("{} ({})", p.name, p.model),
    )
}

/// The partner is named by its character hash (the low 32 bits of the lead's model hash).
fn lead_name(hash: u32) -> &'static str {
    if hash == peds::JASON as u32 {
        "Jason"
    } else if hash == peds::LUCIA as u32 {
        "Lucia"
    } else {
        "your partner"
    }
}

impl Game {
    /// Calls `hash` if the scan found it.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn opt_native(&self, hash: u64, args: &[u64]) -> Option<[u64; 4]> {
        // SAFETY: forwarded.
        self.natives
            .find(hash)
            .and_then(|_| unsafe { self.native(hash, args).ok() })
    }

    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn yes_of(&self, hash: u64, args: &[u64]) -> bool {
        // SAFETY: forwarded.
        unsafe { self.opt_native(hash, args) }.is_some_and(|r| r[0] & 0xFF != 0)
    }

    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn exists(&self, e: [u64; 2]) -> bool {
        (e[0] != 0 || e[1] != 0) && unsafe { self.yes_of(DOES_ENTITY_EXIST, &e) }
    }

    /// The player's ped as a script reference.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn player_ref(&self) -> Result<[u64; 2], String> {
        // SAFETY: forwarded; super::PLAYER_PED_ID takes nothing.
        let me = unsafe { self.native(super::PLAYER_PED_ID, &[]) }?;
        if me[0] == 0 && me[1] == 0 {
            return Err("there is no player".into());
        }
        Ok([me[0], me[1]])
    }

    /// The 16-byte script reference of an engine object (a ped GHST made or found in the ped pool).
    pub(super) fn script_ref(&self, obj: usize) -> Result<[u64; 2], String> {
        let f = self.eng(Engine::EntityMakeRef)?;
        let mut out = [0u64; 2];
        // SAFETY: the title's function at a site checked by its pattern: (object, out 16 bytes, cells 2).
        unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(usize, *mut [u64; 2], i32)>(f)(
                obj,
                &raw mut out,
                2,
            )
        };
        if out == [0, 0] {
            return Err("the game made no script reference for that ped".into());
        }
        Ok(out)
    }

    /// Why no switch can be made now, if so (worldsmith's `busy`, without its mission check).
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn switch_blocked(&self, me: [u64; 2]) -> Option<String> {
        // SAFETY: forwarded.
        unsafe {
            if self.yes_of(IS_PLAYER_SWITCH_IN_PROGRESS, &[])
                || self.yes_of(CHARACTER_IS_SWITCHING, &[])
            {
                Some("a character switch is already going on.".into())
            } else if self.yes_of(IS_SCREEN_FADED_OUT, &[]) || self.yes_of(IS_CUTSCENE_PLAYING, &[])
            {
                Some(
                    "not during a cutscene (the screen is faded out or a cutscene is playing)."
                        .into(),
                )
            } else if self.yes_of(IS_PED_IN_ANY_VEHICLE, &[me[0], me[1], 0, 0, 0]) {
                Some("get out of the vehicle first.".into())
            } else {
                None
            }
        }
    }

    /// Puts `p` beside `me` and makes the player that ped. True when the player is `p` afterwards.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn become_ped(&self, me: [u64; 2], p: [u64; 2], frame: u64) -> bool {
        // SAFETY: forwarded.
        unsafe { self.prepare_target(p, frame) };
        if *hidden() == Some(p) {
            *hidden() = None;
            log(&format!("update {frame}: swap: the hidden story ped is you again; no longer kept beside you"));
        }
        let side = vec3([BESIDE_M, 0.0, 0.0]);
        // SAFETY: forwarded; GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS (entity, vector3) -> vector3.
        if let Some(w) = unsafe {
            self.opt_native(
                GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS,
                &[me[0], me[1], side[0], side[1]],
            )
        } {
            // SAFETY: forwarded; super::SET_ENTITY_COORDS as GHST's teleport calls it.
            let _ =
                unsafe { self.native(super::SET_ENTITY_COORDS, &[p[0], p[1], w[0], w[1], 0, 0, 0, 1, 0]) };
        }
        // SAFETY: forwarded; GET_PLAYER_INDEX takes nothing.
        let player = unsafe { self.opt_native(GET_PLAYER_INDEX, &[]) }.map_or(0, |r| r[0]);
        // SAFETY: forwarded; CHANGE_PLAYER_TO_PED (player, ped, three flags).
        let _ = unsafe { self.native(CHANGE_PLAYER_TO_PED, &[player, p[0], p[1], 0, 0, 0]) };
        // SAFETY: forwarded.
        let done = unsafe { self.opt_native(super::PLAYER_PED_ID, &[]) }.is_some_and(|r| [r[0], r[1]] == p);
        log(&format!("update {frame}: swap: CHANGE_PLAYER_TO_PED from {me:x?} to {p:x?}: you are {}", if done { "them now" } else { "still yourself" }));
        if done {
            // SAFETY: forwarded.
            let (from_story, to_lead) = unsafe { (self.character_of(me) != 0, is_lead_hash(self.character_of(p))) };
            *settle() = Some(Settle { since: frame, from: me, to: p, hide_from: hides_the_old_ped(from_story, to_lead) });
        }
        done
    }

    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn model_of_ref(&self, e: [u64; 2]) -> u64 {
        // SAFETY: forwarded; GET_ENTITY_MODEL (entity) -> hash.
        unsafe { self.opt_native(GET_ENTITY_MODEL, &e) }.map_or(0, |r| r[0])
    }

    /// Whether `p` is one of the story's persistent characters.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn is_story(&self, p: [u64; 2]) -> bool {
        // SAFETY: forwarded.
        unsafe { self.opt_native(GET_PERSCHAR_INDEX_FROM_PED_INDEX, &p) }
            .filter(|i| i[0] != 0 || i[1] != 0)
            .and_then(|i| unsafe { self.opt_native(VI_GET_PERSCHAR_CHARACTER_HASH, &[i[0], i[1]]) })
            .is_some_and(|r| r[0] as u32 != 0)
    }

    /// Records a successful takeover of `now`: the ped you were (`me`) is kept as your own the first time; a ped
    /// GHST made earlier and that you just left is handed back to be removed. Returns that ped, if any.
    fn remember(
        &self,
        me: [u64; 2],
        now: [u64; 2],
        made_now: bool,
        model: u64,
    ) -> Option<[u64; 2]> {
        let mut t = taken();
        let (next, old_made, chip) = after_takeover(*t, me, now, made_now, model);
        *t = next;
        drop(t);
        leonida_menu::knobs::set_current_ped(chip);
        old_made
    }
}

/// How many updates after a takeover the new ped is given the player's flags (the game settles the new player
/// first: Kerosene waits 150 ms, about nine updates).
const SETTLE_FRAMES: u64 = 12;
/// How often a hidden story ped is put back beside the player, and how long the old ped is watched afterwards.
const FOLLOW_EVERY: u64 = 30;
const WATCH_FRAMES: u64 = 180;
/// _IS_PROTAGONIST_PED_READY_FOR_SWITCH(ped) -> bool (Kerosene, MIT; logged before a switch, never waited for here).
const READY_FOR_SWITCH: u64 = 0x317F_C193_43F9_1A7B;

/// What is done a few updates after a takeover.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Settle {
    since: u64,
    /// The ped you were, and the ped you are now.
    from: [u64; 2],
    to: [u64; 2],
    /// Your story ped is hidden (invisible, frozen, no collision) and kept beside you: you are a model or a person,
    /// so the story has no lead to bring along (Kerosene's way), instead of leaving it to walk home.
    hide_from: bool,
}

static SETTLE: Mutex<Option<Settle>> = Mutex::new(None);
/// The story ped hidden while you play as someone else.
static HIDDEN: Mutex<Option<[u64; 2]>> = Mutex::new(None);
static FOLLOWED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static WATCH: Mutex<Option<Watched>> = Mutex::new(None);

/// The ped you left, watched: the update it began, the ped, and where it stood.
type Watched = (u64, [u64; 2], [f32; 3]);

fn settle() -> std::sync::MutexGuard<'static, Option<Settle>> {
    SETTLE.lock().unwrap_or_else(|e| e.into_inner())
}

fn hidden() -> std::sync::MutexGuard<'static, Option<[u64; 2]>> {
    HIDDEN.lock().unwrap_or_else(|e| e.into_inner())
}

/// The story character a swap hid and keeps beside you (its script reference), if any: never swept as ambient.
pub(super) fn hidden_ref() -> Option<[u64; 2]> {
    *hidden()
}

fn watch() -> std::sync::MutexGuard<'static, Option<Watched>> {
    WATCH.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether a character hash is one of the two leads.
pub fn is_lead_hash(hash: u32) -> bool {
    hash == peds::JASON as u32 || hash == peds::LUCIA as u32
}

/// Whether the story ped you left is hidden: only when it is a story character and you are not now a lead.
pub fn hides_the_old_ped(from_is_story: bool, to_is_lead: bool) -> bool {
    from_is_story && !to_is_lead
}

/// Where the hidden ped is put: beside the player, a step back so it never stands in the way.
pub fn follow_spot(player: [f32; 3]) -> [f32; 3] {
    [player[0] + 0.5, player[1] + 0.5, player[2]]
}

/// How far the old ped went while watched, in metres (flat).
pub fn walked(from: [f32; 3], now: [f32; 3]) -> f32 {
    (now[0] - from[0]).hypot(now[1] - from[1])
}

impl Game {
    /// One native of the swap, logged.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn step(&self, frame: u64, what: &str, n: super::nat::N, args: &[u64]) -> bool {
        // SAFETY: forwarded; the caller gives the native's slots.
        match unsafe { self.call(n, args) } {
            Ok(r) => {
                log(&format!("update {frame}: swap: {what}: {} done (returned {:#x})", n.name, r[0]));
                true
            }
            Err(why) => {
                log(&format!("update {frame}: swap: {what}: {} not done ({why})", n.name));
                false
            }
        }
    }

    /// The character hash of a persistent ped, 0 when it is not one.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn character_of(&self, p: [u64; 2]) -> u32 {
        // SAFETY: forwarded.
        unsafe { self.opt_native(GET_PERSCHAR_INDEX_FROM_PED_INDEX, &p) }
            .filter(|i| i[0] != 0 || i[1] != 0)
            .and_then(|i| unsafe { self.opt_native(VI_GET_PERSCHAR_CHARACTER_HASH, &[i[0], i[1]]) })
            .map_or(0, |r| r[0] as u32)
    }

    /// Kerosene's way before a switch: the ped taken over is let loose from whatever the game had it doing.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn prepare_target(&self, p: [u64; 2], frame: u64) {
        use super::nat::N;
        // SAFETY: forwarded; each native with its NativeDB slots (entity, then flags).
        unsafe {
            let ready = self.yes_of(READY_FOR_SWITCH, &p);
            log(&format!("update {frame}: swap: the game's ready-for-switch check says {ready} for {p:x?}"));
            self.step(frame, "target unfrozen", N::FREEZE_ENTITY_POSITION, &[p[0], p[1], 0]);
            self.step(frame, "target collision on", N::SET_ENTITY_COLLISION, &[p[0], p[1], 1, 1, 0]);
            self.step(frame, "target visible", N::SET_ENTITY_VISIBLE, &[p[0], p[1], 1]);
            self.step(frame, "target's tasks cleared", N::CLEAR_PED_TASKS_IMMEDIATELY, &[p[0], p[1], 0, 0]);
        }
    }

    /// The new ped given the player's flags instead of the old one's or the story's (the companion's invincibility
    /// stuck on the player), and the ped you left dealt with. Every step is logged.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn settle_swap(&self, st: Settle, frame: u64) {
        use super::nat::N;
        let god = super::GOD.load(std::sync::atomic::Ordering::Relaxed);
        // SAFETY: forwarded.
        unsafe {
            let now = self.player_ref().ok();
            log(&format!(
                "update {frame}: swap: settling: you are {now:x?}, expected {:x?}; you were {:x?}; god mode {}",
                st.to,
                st.from,
                if god { "on" } else { "off" }
            ));
            let to = st.to;
            self.step(frame, "new ped invincible as god mode says", N::SET_ENTITY_INVINCIBLE, &[to[0], to[1], u64::from(god)]);
            self.step(frame, "new ped can be damaged", N::SET_ENTITY_CAN_BE_DAMAGED, &[to[0], to[1], 1]);
            match self.god_damage_fallback(god) {
                Ok(note) => log(&format!("update {frame}: swap: new ped: {note}")),
                Err(why) => log(&format!("update {frame}: swap: new ped's damage multipliers not set: {why}")),
            }
            let damaged = self.call(N::GET_ENTITY_CAN_BE_DAMAGED, &[to[0], to[1]]).map(|r| r[0] & 0xFF != 0);
            let health = self.call(N::GET_ENTITY_HEALTH, &[to[0], to[1]]).map(|r| r[0] as i32);
            log(&format!("update {frame}: swap: new ped now: can be damaged {damaged:?}, health {health:?}"));
            let from = st.from;
            if !self.exists(from) {
                log(&format!("update {frame}: swap: the ped you left is gone (removed), nothing to hand back"));
                return;
            }
            self.step(frame, "old ped no longer invincible", N::SET_ENTITY_INVINCIBLE, &[from[0], from[1], 0]);
            if st.hide_from {
                self.step(frame, "old ped invisible", N::SET_ENTITY_VISIBLE, &[from[0], from[1], 0]);
                self.step(frame, "old ped frozen", N::FREEZE_ENTITY_POSITION, &[from[0], from[1], 1]);
                self.step(frame, "old ped without collision", N::SET_ENTITY_COLLISION, &[from[0], from[1], 0, 0, 0]);
                *hidden() = Some(from);
                log(&format!("update {frame}: swap: the story ped {from:x?} is hidden beside you while you are someone else"));
            } else if let Ok(at) = self.coords_of(from) {
                *watch() = Some((frame, from, at));
                log(&format!("update {frame}: swap: the ped you left {from:x?} is the game's partner now, at {at:.1?}; watched for 3 s"));
            }
        }
    }

    /// Each update while a takeover settles, the old ped is watched, or a story ped is hidden.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn keep_settle(&self, frame: u64) {
        let due = settle().as_ref().copied().filter(|s| frame >= s.since + SETTLE_FRAMES);
        if let Some(st) = due {
            *settle() = None;
            // SAFETY: forwarded.
            unsafe { self.settle_swap(st, frame) };
        }
        let seen = *watch();
        if let Some((since, ped, at)) = seen
            && frame >= since + WATCH_FRAMES
        {
            *watch() = None;
            // SAFETY: forwarded.
            let now = unsafe { self.coords_of(ped) };
            match now {
                Ok(now) => log(&format!(
                    "update {frame}: swap: the ped you left moved {:.1} m in 3 s (now {now:.1?})",
                    walked(at, now)
                )),
                Err(why) => log(&format!("update {frame}: swap: the ped you left can't be read any more: {why}")),
            }
        }
        let held = *hidden();
        if let Some(ped) = held
            && frame >= FOLLOWED.load(std::sync::atomic::Ordering::Relaxed) + FOLLOW_EVERY
        {
            FOLLOWED.store(frame, std::sync::atomic::Ordering::Relaxed);
            // SAFETY: forwarded.
            unsafe {
                if !self.exists(ped) {
                    *hidden() = None;
                    log(&format!("update {frame}: swap: the hidden story ped is gone; not kept beside you any more"));
                } else if let Ok(me) = self.player_ref()
                    && let Ok(at) = self.coords_of(me)
                    && let Err(why) = self.put(ped, follow_spot(at))
                {
                    log(&format!("update {frame}: swap: the hidden story ped could not be moved: {why}"));
                }
            }
        }
    }
}

/// The record after taking over `now` from `me`, the made ped to remove, and the menu's "Current" model.
fn after_takeover(
    before: Option<Taken>,
    me: [u64; 2],
    now: [u64; 2],
    made_now: bool,
    model: u64,
) -> (Option<Taken>, Option<[u64; 2]>, Option<u64>) {
    let own = before.map_or(me, |t| t.own);
    let old_made = before.and_then(|t| t.made).filter(|&m| m != now);
    if now == own {
        // Back in your own ped: you are yourself again.
        return (None, old_made, None);
    }
    let made = if made_now {
        Some(now)
    } else {
        before.and_then(|t| t.made).filter(|&m| m == now)
    };
    (Some(Taken { own, made, model }), old_made, Some(model))
}

impl Game {
    /// A Character row.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn swap(&self, what: Swap, frame: u64) -> Result<String, String> {
        *pending() = None;
        // SAFETY: forwarded.
        unsafe {
            match what {
                Swap::Lead => self.switch_lead(frame),
                Swap::Nearest => self.play_nearest(frame),
                Swap::Back => self.back_to_yourself(frame),
                Swap::Model(hash) => self.play_as(hash, frame),
            }
        }
    }

    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn switch_lead(&self, frame: u64) -> Result<String, String> {
        // SAFETY: forwarded.
        let me = unsafe { self.player_ref() }?;
        if let Some(why) = unsafe { self.switch_blocked(me) } {
            return Err(format!("Not switched: {why}"));
        }
        // SAFETY: forwarded; GET_PARTNER_CHARACTER_HASH takes nothing.
        let partner = unsafe { self.native(GET_PARTNER_CHARACTER_HASH, &[]) }?[0] as u32;
        if partner == 0 {
            return Err("Not switched: the game names no partner character here.".into());
        }
        // SAFETY: forwarded; VI_GET_PERSISTENT_CHARACTER (character) -> perschar.
        let e = unsafe { self.native(VI_GET_PERSISTENT_CHARACTER, &[u64::from(partner)]) }?;
        let e = [e[0], e[1]];
        if e == [0, 0] {
            return Err(format!(
                "Not switched: {} is not available here.",
                lead_name(partner)
            ));
        }
        // SAFETY: forwarded; GET_PERSCHAR_PED_INDEX (perschar) -> ped.
        let p = unsafe { self.native(GET_PERSCHAR_PED_INDEX, &e) }?;
        let p = [p[0], p[1]];
        // SAFETY: forwarded.
        if !unsafe { self.exists(p) } {
            return Err(format!(
                "Not switched: {} is not in the world here.",
                lead_name(partner)
            ));
        }
        if p == me {
            return Ok(format!("character: you already are {}", lead_name(partner)));
        }
        // SAFETY: forwarded.
        if !unsafe { self.become_ped(me, p, frame) } {
            return Err("Not switched: the game did not switch.".into());
        }
        if let Some(old) = self.remember(me, p, false, u64::from(partner)) {
            // SAFETY: forwarded.
            unsafe { self.delete_made(old) };
        }
        let line = format!("character: you are {} now", lead_name(partner));
        log(&format!("update {frame}: swap: {line}"));
        knobs::notify(&line, false);
        Ok(line)
    }

    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn play_nearest(&self, frame: u64) -> Result<String, String> {
        // SAFETY: forwarded.
        let me = unsafe { self.player_ref() }?;
        if let Some(why) = unsafe { self.switch_blocked(me) } {
            return Err(format!("Not switched: {why}"));
        }
        let mine = self.local_ped()?;
        let at = self
            .position_of(mine)
            .ok_or("the player's position did not read")?;
        let mut near: Vec<(f32, usize)> = self
            .pool_live(Engine::PedPool)?
            .into_iter()
            .filter(|&e| e != mine)
            .filter_map(|e| {
                let q = self.position_of(e)?;
                let d = (q[0] - at[0]).hypot(q[1] - at[1]);
                (d <= NEAREST_M).then_some((d, e))
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut pick = None;
        for (_, obj) in near {
            let Ok(p) = self.script_ref(obj) else {
                continue;
            };
            // SAFETY: forwarded.
            let ok = unsafe {
                self.exists(p)
                    && !self.yes_of(IS_PED_DEAD_OR_DYING, &[p[0], p[1], 1])
                    && self.yes_of(IS_PED_HUMAN, &p)
                    && !self.is_story(p)
            };
            if ok && p != me {
                pick = Some(p);
                break;
            }
        }
        let Some(p) = pick else {
            return Err(format!(
                "Not switched: no living person (not a story character) within {NEAREST_M:.0} m."
            ));
        };
        // SAFETY: forwarded.
        if !unsafe { self.become_ped(me, p, frame) } {
            return Err("Not switched: the game did not switch.".into());
        }
        // SAFETY: forwarded.
        let model = unsafe { self.model_of_ref(p) };
        if let Some(old) = self.remember(me, p, false, model) {
            // SAFETY: forwarded.
            unsafe { self.delete_made(old) };
        }
        let line = format!(
            "character: you are {} now (Yourself to return)",
            name_of(model)
        );
        log(&format!("update {frame}: swap: {line}"));
        knobs::notify(&line, false);
        Ok(line)
    }

    /// Starts "play as" a model: asks for the model, then makes the ped when it is in memory.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn play_as(&self, hash: u64, frame: u64) -> Result<String, String> {
        // SAFETY: forwarded.
        let me = unsafe { self.player_ref() }?;
        if let Some(why) = unsafe { self.switch_blocked(me) } {
            return Err(format!("Not switched: {why}"));
        }
        *pending() = Some(Pending { hash, since: frame });
        // SAFETY: forwarded.
        unsafe { self.keep_swap(frame) }?;
        if pending().is_some() {
            Ok(format!(
                "character: requesting {} (waiting for the model to load)",
                name_of(hash)
            ))
        } else {
            Ok(format!("character: you are {} now", name_of(hash)))
        }
    }

    /// A waiting "play as": request the model, make the ped and take it over when loaded, or give up.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn keep_swap(&self, frame: u64) -> Result<(), String> {
        // SAFETY: forwarded.
        unsafe { self.keep_settle(frame) };
        let Some((hash, since)) = pending().as_ref().map(|p| (p.hash, p.since)) else {
            return Ok(());
        };
        let fail = |why: String| {
            *pending() = None;
            knobs::notify(&why, true);
            log(&format!("update {frame}: {why}"));
            Err(why)
        };
        // SAFETY: forwarded.
        let me = match unsafe { self.player_ref() } {
            Ok(me) => me,
            Err(why) => return fail(format!("Not switched: {why}")),
        };
        // SAFETY: forwarded.
        if let Some(why) = unsafe { self.switch_blocked(me) } {
            return fail(format!("Not switched: {why}"));
        }
        // SAFETY: forwarded; REQUEST_MODEL (hash, true), HAS_MODEL_LOADED (hash).
        let requested = unsafe {
            self.native(REQUEST_MODEL, &[hash, 1])
                .and_then(|_| self.native(HAS_MODEL_LOADED, &[hash]))
        };
        let loaded = match requested {
            Ok(r) => r[0] & 0xFF != 0,
            Err(why) => return fail(format!("Not switched: {why}.")),
        };
        if !loaded {
            if frame.saturating_sub(since) >= MODEL_WAIT {
                // SAFETY: forwarded.
                let _ = unsafe { self.native(SET_MODEL_AS_NO_LONGER_NEEDED, &[hash]) };
                return fail(format!(
                    "Not switched: {} did not load in about 5 s.",
                    name_of(hash)
                ));
            }
            return Ok(());
        }
        *pending() = None;
        let made = (|| {
            let (id, kind) = self.lookup_model(hash)?;
            if kind != eng::archetype::TYPE_PED {
                return Err("that model is not a ped".to_owned());
            }
            let mine = self.local_ped()?;
            let at = self.ahead_of(mine, BESIDE_M)?;
            // SAFETY: the title's own ped creation, on its thread.
            let obj = unsafe { self.create_ped(id, at, 0.0) }?;
            self.script_ref(obj)
        })();
        // SAFETY: forwarded.
        let _ = unsafe { self.native(SET_MODEL_AS_NO_LONGER_NEEDED, &[hash]) };
        let p = match made {
            Ok(p) => p,
            Err(why) => return fail(format!("Not switched: {why}.")),
        };
        // SAFETY: forwarded; SET_ENTITY_AS_MISSION_ENTITY (entity, true, true): keep the ped from being cleaned up.
        let _ = unsafe { self.native(SET_ENTITY_AS_MISSION_ENTITY, &[p[0], p[1], 1, 1]) };
        // SAFETY: forwarded.
        if !unsafe { self.become_ped(me, p, frame) } {
            // SAFETY: forwarded.
            unsafe { self.delete_made(p) };
            return fail("Not switched: the game did not switch.".into());
        }
        // A ped GHST made before, that you are leaving, is removed; one from the world stays.
        if let Some(old) = self.remember(me, p, true, hash) {
            // SAFETY: forwarded.
            unsafe { self.delete_made(old) };
        }
        let line = format!(
            "character: you are {} now (Yourself to return)",
            name_of(hash)
        );
        log(&format!("update {frame}: swap: {line}"));
        knobs::notify(&line, false);
        Ok(())
    }

    /// Removes a ped GHST made for you to play as.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn delete_made(&self, mut p: [u64; 2]) {
        // SAFETY: forwarded; DELETE_PED takes the address of the reference.
        unsafe {
            let _ = self.native(SET_ENTITY_AS_MISSION_ENTITY, &[p[0], p[1], 1, 1]);
            let _ = self.native(DELETE_PED, &[p.as_mut_ptr() as u64]);
        }
    }

    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn back_to_yourself(&self, frame: u64) -> Result<String, String> {
        let Some(t) = *taken() else {
            return Err("You are already yourself (no earlier swap to go back from).".into());
        };
        // SAFETY: forwarded.
        let me = unsafe { self.player_ref() }?;
        if me == t.own {
            *taken() = None;
            leonida_menu::knobs::set_current_ped(None);
            return Ok("character: already yourself".into());
        }
        // SAFETY: forwarded.
        if !unsafe { self.exists(t.own) } {
            *taken() = None;
            leonida_menu::knobs::set_current_ped(None);
            return Err("Not switched back: your own ped is gone.".into());
        }
        // SAFETY: forwarded.
        if let Some(why) = unsafe { self.switch_blocked(me) } {
            return Err(format!("Not switched back: {why}"));
        }
        // SAFETY: forwarded.
        if !unsafe { self.become_ped(me, t.own, frame) } {
            return Err("Not switched back: the game did not switch.".into());
        }
        *taken() = None;
        leonida_menu::knobs::set_current_ped(None);
        if let Some(made) = t.made {
            // SAFETY: forwarded.
            unsafe { self.delete_made(made) };
        }
        let line = "character: back to yourself".to_owned();
        log(&format!("update {frame}: swap: {line}"));
        knobs::notify(&line, false);
        Ok(line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_swap_natives_have_their_nativedb_hashes() {
        assert_eq!(CHANGE_PLAYER_TO_PED, 0x0AB7_68C9_0340_657C);
        assert_eq!(GET_PARTNER_CHARACTER_HASH, 0xD619_914E_19AA_62DD);
        assert_eq!(VI_GET_PERSISTENT_CHARACTER, 0xCFF4_391A_EED2_20A9);
        assert_eq!(GET_PERSCHAR_PED_INDEX, 0x9351_E011_CE38_F58E);
        assert_eq!(lead_name(peds::JASON as u32), "Jason");
        assert_eq!(lead_name(peds::LUCIA as u32), "Lucia");
        assert_eq!(lead_name(7), "your partner");
    }

    const ME: [u64; 2] = [1, 10];
    const PARTNER: [u64; 2] = [2, 20];
    const MANDY_PED: [u64; 2] = [3, 30];
    const VICKI_PED: [u64; 2] = [4, 40];

    #[test]
    fn your_own_ped_is_kept_from_the_first_takeover_and_returning_to_it_clears_the_record() {
        // You (ME) take over the partner.
        let (t, remove, chip) = after_takeover(None, ME, PARTNER, false, 7);
        assert_eq!(
            t,
            Some(Taken {
                own: ME,
                made: None,
                model: 7
            })
        );
        assert_eq!((remove, chip), (None, Some(7)));
        // Switch Jason / Lucia again: back in your own ped, yourself.
        let (t, remove, chip) = after_takeover(t, PARTNER, ME, false, 0);
        assert_eq!((t, remove, chip), (None, None, None));
    }

    #[test]
    fn a_ped_ghst_made_is_removed_once_you_leave_it() {
        // Play as Mandy: a made ped.
        let (t, remove, _) = after_takeover(None, ME, MANDY_PED, true, 8);
        assert_eq!(remove, None);
        assert_eq!(t.unwrap().made, Some(MANDY_PED));
        // Then play as Vicki: the Mandy ped is removed.
        let (t, remove, _) = after_takeover(t, MANDY_PED, VICKI_PED, true, 9);
        assert_eq!(remove, Some(MANDY_PED));
        assert_eq!(t.unwrap().own, ME);
        // Then the other lead: the Vicki ped is removed, your own is still ME.
        let (t, remove, _) = after_takeover(t, VICKI_PED, PARTNER, false, 7);
        assert_eq!(remove, Some(VICKI_PED));
        assert_eq!(
            t,
            Some(Taken {
                own: ME,
                made: None,
                model: 7
            })
        );
    }

    #[test]
    fn yourself_from_a_ped_you_made_removes_it() {
        // Play as Mandy: a made ped.
        let (t, _, _) = after_takeover(None, ME, MANDY_PED, true, 8);
        // Yourself: back in your own ped, and the Mandy ped is handed back for removal.
        let (t, remove, chip) = after_takeover(t, MANDY_PED, ME, false, 0);
        assert_eq!((t, remove, chip), (None, Some(MANDY_PED), None));
    }

    #[test]
    fn a_vector_argument_packs_x_and_y_in_the_first_slot() {
        let v = vec3([1.5, -2.0, 3.0]);
        assert_eq!(v[0] as u32, 1.5f32.to_bits());
        assert_eq!((v[0] >> 32) as u32, (-2.0f32).to_bits());
        assert_eq!(v[1], u64::from(3.0f32.to_bits()));
    }

    #[test]
    fn the_old_story_ped_is_hidden_only_when_you_are_not_a_lead_now() {
        assert!(is_lead_hash(peds::JASON as u32) && is_lead_hash(peds::LUCIA as u32));
        assert!(!is_lead_hash(7));
        // A lead left for a non-lead (a body swap): hidden. A lead left for the other lead: not hidden, watched.
        assert!(hides_the_old_ped(true, false));
        assert!(!hides_the_old_ped(true, true));
        // A ped that is not a story ped is never hidden.
        assert!(!hides_the_old_ped(false, false));
    }

    #[test]
    fn the_hidden_ped_follows_beside_you_and_a_walk_is_flat() {
        assert_eq!(follow_spot([10.0, 20.0, 3.0]), [10.5, 20.5, 3.0]);
        assert_eq!(walked([0.0, 0.0, 5.0], [3.0, 4.0, 90.0]), 5.0);
        assert_eq!(walked([1.0, 1.0, 0.0], [1.0, 1.0, 0.0]), 0.0);
    }
}
