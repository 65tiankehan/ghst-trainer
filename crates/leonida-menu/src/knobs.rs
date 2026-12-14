//! Run-time settings the menu changes and the rest of the DLL reads: the
//! menu's size, what the overlay has to do for the menu ([`work`]), and the
//! hooks the DLL lends the menu (the player, the game actions).
//!
//! Modified 2026-11-30 for leonida-trainer (a VIctory-NVIDIA mods-folder DLL):
//! the renderer-owned settings, the Lua key injection, screenshots and the
//! title-clock rate were removed. Original: ProjectLeonida/mandy 17d47959,
//! d3d12/crates/leonida-menu/src/knobs.rs (GPL-3.0-or-later).

use std::sync::Mutex;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering};

/// An `f32` in an atomic.
pub struct F32(AtomicU32);

impl F32 {
    pub const fn new(v: f32) -> F32 {
        F32(AtomicU32::new(v.to_bits()))
    }
    pub fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
    pub fn set(&self, v: f32) {
        self.0.store(v.to_bits(), Ordering::Relaxed);
    }
}

/// What the overlay has to do for the menu, as bits ([`DRAW`]).
static WORK: AtomicU32 = AtomicU32::new(0);
/// [`work`]: the menu is open and to be drawn.
pub const DRAW: u32 = 1;

/// What the overlay has to do for the menu: 0 while it is closed.
#[inline]
pub fn work() -> u32 {
    WORK.load(Ordering::Relaxed)
}

#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn set_work(bit: u32, on: bool) {
    if on {
        WORK.fetch_or(bit, Ordering::AcqRel);
    } else {
        WORK.fetch_and(!bit, Ordering::AcqRel);
    }
}

/// What the DLL can do with the local player (through the title's own
/// natives, `ghst-trainer`'s `game_actions`), for the Teleport page. Set
/// once; without it every teleport says it is not available.
pub struct PlayerHook {
    /// `Ok` when the player's position can be found now, else why not.
    pub ready: fn() -> Result<(), String>,
    /// Where the player is, in the title's world units (metres).
    pub position: fn() -> Result<[f32; 3], String>,
    /// The horizontal direction the player faces, as a unit vector (x, y).
    pub heading: fn() -> Option<[f32; 2]>,
    /// Moves the player there and keeps it there for `hold_ms` milliseconds
    /// (so that the physics and the unloaded ground do not take it back or
    /// let it fall); a line for the menu.
    pub teleport: fn(to: [f32; 3], hold_ms: u32) -> Result<String, String>,
}

static PLAYER: OnceLock<PlayerHook> = OnceLock::new();

/// The runtime can move the player (once; later calls change nothing).
pub fn provide_player(hook: PlayerHook) {
    let _ = PLAYER.set(hook);
}

/// The player hook, when the runtime provided one.
pub fn player() -> Option<&'static PlayerHook> {
    PLAYER.get()
}

/// What the DLL can do in the title itself, through the title's own code on the title's own thread
/// (`ghst-trainer`'s `game_actions`): wanted level, time of day, weather, the title's cheats. Each answers `None` for an item that is not its own, and the menu then asks elsewhere.
pub struct GameHook {
    /// `Ok` when the item can work now, else why not.
    pub available: fn(id: &str) -> Option<Result<(), String>>,
    /// The item's value now.
    pub value: fn(id: &str) -> Option<crate::model::Value>,
    /// Does it (asks the title's thread to): a line for the menu.
    pub apply: fn(id: &str, value: crate::model::Value) -> Option<Applied>,
}

/// What [`GameHook::apply`] answers for its own items: a line for the menu, or why not.
pub type Applied = Result<Option<String>, String>;

static GAME: OnceLock<GameHook> = OnceLock::new();

/// The runtime can act in the title (once; later calls change nothing).
pub fn provide_game(hook: GameHook) {
    let _ = GAME.set(hook);
}

/// The game hook, when the runtime provided one.
pub fn game() -> Option<&'static GameHook> {
    GAME.get()
}

/// Why nothing can be done with the player.
pub const NO_PLAYER: &str = "Not available: the title's code for the player was not found in this run (see ghst-trainer.log).";

static LOG: OnceLock<fn(&str)> = OnceLock::new();

/// Where the menu's lines for the log go: the DLL's log (once; later calls change nothing).
pub fn provide_log(log: fn(&str)) {
    let _ = LOG.set(log);
}

/// A line for the DLL's log (nothing before [`provide_log`]).
pub fn log(text: &str) {
    if let Some(log) = LOG.get() {
        log(text);
    }
}

static NOTICE: Mutex<Option<(String, bool, std::time::Instant)>> = Mutex::new(None);
/// A notice older than this is dropped (the menu was closed meanwhile).
const NOTICE_FOR: std::time::Duration = std::time::Duration::from_secs(10);

/// A line for the menu's footer from the game's thread (what a spawn or a teleport came to), shown at the next
/// repaint until the cursor moves; `warns` shows it as a warning.
pub fn notify(line: impl Into<String>, warns: bool) {
    *NOTICE.lock().unwrap_or_else(|e| e.into_inner()) =
        Some((line.into(), warns, std::time::Instant::now()));
}

/// The line [`notify`] left, once, unless it is older than [`NOTICE_FOR`].
pub fn take_notice() -> Option<(String, bool)> {
    let (line, warns, at) = NOTICE.lock().unwrap_or_else(|e| e.into_inner()).take()?;
    (at.elapsed() < NOTICE_FOR).then_some((line, warns))
}

/// Tests that change these settings take turns.
#[cfg(test)]
pub(crate) static TEST_LOCK: Mutex<()> = Mutex::new(());

/// The menu's size against its 1080-line layout.
pub static MENU_SCALE: F32 = F32::new(1.0);
/// Panel backing opacity, 0.80 to 1.00 (the setting is 80-100%).
pub static MENU_OPACITY: F32 = F32::new(0.90);
/// 0 = Right (default), 1 = Left.
pub static MENU_SIDE: AtomicU8 = AtomicU8::new(0);
/// [`crate::theme::Motion`] as its index (0 Full, 1 Reduced, 2 Off).
pub static MENU_MOTION: AtomicU8 = AtomicU8::new(0);
/// The init stage has reached Ready.
pub static GAME_READY: AtomicBool = AtomicBool::new(false);
/// The player's current ped hash; 0 means Yourself (or not yet known).
pub static CURRENT_PED: AtomicU64 = AtomicU64::new(0);
/// A paint took longer than 6 ms this session: drop to Reduced motion.
pub static PAINT_SLOW: AtomicBool = AtomicBool::new(false);

pub fn menu_left() -> bool {
    MENU_SIDE.load(Ordering::Relaxed) != 0
}

pub fn motion() -> crate::theme::Motion {
    if PAINT_SLOW.load(Ordering::Relaxed) {
        return crate::theme::Motion::Reduced;
    }
    crate::theme::Motion::from_index(MENU_MOTION.load(Ordering::Relaxed) as usize)
}

pub fn game_ready() -> bool {
    GAME_READY.load(Ordering::Relaxed)
}

pub fn set_game_ready(on: bool) {
    GAME_READY.store(on, Ordering::Relaxed);
}

pub fn current_ped() -> Option<u64> {
    let h = CURRENT_PED.load(Ordering::Relaxed);
    (h != 0).then_some(h)
}

pub fn set_current_ped(hash: Option<u64>) {
    CURRENT_PED.store(hash.unwrap_or(0), Ordering::Relaxed);
}

pub fn yourself_chip() -> bool {
    CURRENT_PED.load(Ordering::Relaxed) == 0
}

/// Settings > Previews: the picture box under the menu (v0.5.1; on by default).
pub static PREVIEWS: AtomicBool = AtomicBool::new(true);

/// Settings > Ghost preview (v0.5.3): the vehicle model row highlighted while the menu is open, published by the menu
/// thread for the game thread. [GHOST_WANTED] is the cheap check the game thread makes every update.
static GHOST_ROW: Mutex<Option<String>> = Mutex::new(None);
static GHOST_WANTED: AtomicBool = AtomicBool::new(false);

/// The menu thread: the highlighted spawn row's model name while the menu is open, else `None`.
pub fn set_ghost_row(model: Option<&str>) {
    let mut row = GHOST_ROW.lock().unwrap_or_else(|e| e.into_inner());
    if row.as_deref() != model {
        *row = model.map(str::to_owned);
    }
    GHOST_WANTED.store(model.is_some(), Ordering::Relaxed);
}

/// The game thread: whether a vehicle row is highlighted in the open menu (no lock).
pub fn ghost_wanted() -> bool {
    GHOST_WANTED.load(Ordering::Relaxed)
}

/// The game thread: the highlighted vehicle row's model name, if any.
pub fn ghost_row() -> Option<String> {
    GHOST_ROW.lock().unwrap_or_else(|e| e.into_inner()).clone()
}
