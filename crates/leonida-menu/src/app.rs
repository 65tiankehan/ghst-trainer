//! The running menu: a thread of its own reads the keys and the pads,
//! moves the menu and paints it when it changes; a present asks what there
//! is to do ([`knobs::work`], one atomic load, all a present pays while the
//! menu is closed) and takes the newest picture when it is open
//! ([`frame`]). Closed, the thread looks at F4 and the pads sixty times a
//! second. `VICTORY_TRAINER_OPEN=1` starts it open, for a test with no
//! keyboard.
//!
//! Modified 2026-11-30 for leonida-trainer: the Lua mods' pages, the
//! previews and the "keyboard elsewhere" hook were removed and the switches
//! renamed. Original: ProjectLeonida/mandy 17d47959,
//! d3d12/crates/leonida-menu/src/app.rs (GPL-3.0-or-later).

// The thread that uses most of this runs on Windows only.
#![cfg_attr(not(windows), allow(dead_code, unused_imports))]

use std::sync::atomic::{AtomicU16, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, Once, OnceLock};
use std::time::{Duration, Instant};

use crate::actions::Player;
use crate::font::FontSource;
use crate::input::{Held, Keys, VK_F1, Withheld, YieldToVictory};
use crate::knobs;
use crate::model::{Input, Menu, View};
use crate::paint::{Anim, Fonts, Layers, paint_with};
use crate::tree::{Leonida, pages};

/// Rows shown at once.
pub const VISIBLE: usize = 11;

/// Whether the menu is on: unless `VICTORY_TRAINER=0`.
pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_TRAINER").is_none_or(|v| v != "0"))
}

/// Whether the menu starts open on its first page: `VICTORY_TRAINER_OPEN=1`
/// (a test that cannot press F4 sees it, and what it keeps from the title,
/// from the first present).
fn opens_at_start(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_some_and(|v| v == "1")
}

/// Keys (bits of `input::KEYS`) and pad buttons (XInput's) kept from the title.
static WITHHELD_KEYS: AtomicU16 = AtomicU16::new(0);
static WITHHELD_PAD: AtomicU16 = AtomicU16::new(0);
/// The height of the picture presented, for the menu's scale.
static HEIGHT: AtomicU32 = AtomicU32::new(1080);

/// The newest picture of the menu and its number.
static PAINTED: Mutex<(u64, Option<Arc<Layers>>)> = Mutex::new((0, None));

/// Whether the menu is open.
pub fn is_open() -> bool {
    knobs::work() & knobs::DRAW != 0
}

static SEARCHING: AtomicU16 = AtomicU16::new(0);

/// Whether the title must not see virtual key `vk` now.
pub fn withheld_key(vk: u8) -> bool {
    let mask = WITHHELD_KEYS.load(Ordering::Relaxed);
    if mask != 0 && crate::input::withheld(mask, vk) {
        return true;
    }
    SEARCHING.load(Ordering::Relaxed) != 0 && crate::input::typable_key(vk)
}

/// The XInput buttons the title must not see now.
pub fn withheld_pad() -> u16 {
    WITHHELD_PAD.load(Ordering::Relaxed)
}

#[cfg(windows)]
/// Newly pressed typable keys, as [`Input::Type`]. Held keys do not repeat (Backspace already repeats as Back).
#[cfg(windows)]
#[derive(Default)]
struct Typable {
    down: u64,
}

#[cfg(windows)]
fn typable_pressed(state: &mut Typable, _now: Instant) -> Vec<Input> {
    let mut out = Vec::new();
    let mut now = 0u64;
    // Space, 0-9, A-Z, minus: a compact scan, not a hook of other mods' keys.
    const KEYS_TO_READ: &[u8] = &[
        crate::input::VK_SPACE,
        crate::input::VK_OEM_MINUS,
        0x30,
        0x31,
        0x32,
        0x33,
        0x34,
        0x35,
        0x36,
        0x37,
        0x38,
        0x39,
        0x41,
        0x42,
        0x43,
        0x44,
        0x45,
        0x46,
        0x47,
        0x48,
        0x49,
        0x4A,
        0x4B,
        0x4C,
        0x4D,
        0x4E,
        0x4F,
        0x50,
        0x51,
        0x52,
        0x53,
        0x54,
        0x55,
        0x56,
        0x57,
        0x58,
        0x59,
        0x5A,
    ];
    for (i, &vk) in KEYS_TO_READ.iter().enumerate() {
        let bit = 1u64 << i;
        if crate::poll::down(vk) {
            now |= bit;
            if state.down & bit == 0
                && let Some(c) = crate::input::typable(vk)
            {
                out.push(Input::Type(c));
            }
        }
    }
    state.down = now;
    out
}

/// What a present draws.
pub struct Frame {
    /// Changes whenever the picture does.
    pub version: u64,
    pub layers: Arc<Layers>,
}

/// The height of the picture presented: the menu is painted for it. Told
/// when the presenter is made or its size changes, and by [`frame`].
pub fn set_height(height: u32) {
    if HEIGHT.load(Ordering::Relaxed) != height {
        HEIGHT.store(height, Ordering::Relaxed);
    }
}

/// The menu's picture while it is open, for a present of a picture
/// `height` lines high. A present asks [`knobs::work`] first and comes here
/// only when that says [`knobs::DRAW`].
pub fn frame(height: u32) -> Option<Frame> {
    set_height(height);
    if !is_open() {
        return None;
    }
    let painted = PAINTED.lock().unwrap_or_else(|e| e.into_inner());
    let layers = painted.1.clone()?;
    Some(Frame {
        version: painted.0,
        layers,
    })
}

/// The scale for a picture `height` lines high.
pub fn scale_for(height: u32) -> f32 {
    (height.max(1) as f32 / 1080.0 * knobs::MENU_SCALE.get()).max(0.6)
}

/// Starts the menu's thread (once; nothing when disabled or off Windows).
/// The presenter calls it when it is made.
pub fn start() {
    static STARTED: Once = Once::new();
    if !enabled() {
        return;
    }
    STARTED.call_once(|| {
        #[cfg(windows)]
        {
            let _ = std::thread::Builder::new()
                .name("ghst-trainer-menu".into())
                .spawn(run);
        }
    });
}

/// The menu, its backend and the fonts at the scale painted last.
pub struct App {
    pub menu: Menu,
    pub backend: Leonida,
    fonts: Option<Fonts>,
    source: Box<dyn FontSource + Send>,
    last: Option<(View, f32)>,
    painted_at: Option<Instant>,
    highlight_at: Option<(usize, Instant, usize, usize)>,
    typed_at: Option<Instant>,
    last_device_pad: bool,
    opened_at: Option<Instant>,
    closing_since: Option<Instant>,
    weights: Vec<f32>,
}

impl App {
    pub fn new(source: Box<dyn FontSource + Send>) -> App {
        App {
            menu: Menu::new(pages(), VISIBLE),
            backend: Leonida::new(Box::new(Player::default())),
            fonts: None,
            source,
            last: None,
            painted_at: None,
            highlight_at: None,
            typed_at: None,
            last_device_pad: false,
            opened_at: None,
            closing_since: None,
            weights: Vec::new(),
        }
    }

    /// Applies `input`; whether something changed.
    pub fn handle(&mut self, input: Input) -> bool {
        if matches!(input, Input::Type(_)) {
            self.typed_at = Some(Instant::now());
        }
        let was_open = self.menu.is_open();
        let changed = self.menu.handle(input, &mut self.backend);
        if !was_open && self.menu.is_open() {
            self.opened_at = Some(Instant::now());
            self.closing_since = None;
        }
        if was_open && !self.menu.is_open() {
            self.closing_since = Some(Instant::now());
        }
        self.publish_ghost_row();
        changed
    }

    /// Settings > Ghost preview: tells the game thread which vehicle model row is highlighted in the open menu.
    fn publish_ghost_row(&self) {
        let model = if self.menu.is_open() {
            self.menu
                .selected()
                .and_then(|i| i.id.strip_prefix(crate::tree::MODEL_PREFIX))
        } else {
            None
        };
        knobs::set_ghost_row(model);
    }

    pub fn note_pad(&mut self, pad: bool) {
        if pad {
            self.last_device_pad = true;
        }
    }

    pub fn note_key(&mut self) {
        self.last_device_pad = false;
    }

    #[cfg(test)]
    fn settle(&mut self) {
        crate::knobs::set_game_ready(true);
        self.opened_at = Some(Instant::now() - Duration::from_secs(2));
        self.typed_at = None;
        self.weights.clear();
        self.last = None;
    }

    /// A new picture if the view, the scale, or an animation clock changed since the last.
    pub fn repaint(&mut self, scale: f32) -> Option<Layers> {
        if let Some((line, warns)) = crate::knobs::take_notice() {
            self.menu.show(line, warns);
        }
        let now = Instant::now();
        self.menu.expire(now);
        let view = self.menu.view(&self.backend);
        let motion = knobs::motion();
        let animating = self.tick_anim(&view, now, motion);
        if self
            .last
            .as_ref()
            .is_some_and(|(v, s)| *v == view && *s == scale)
            && !animating
        {
            return None;
        }
        if self.fonts.as_ref().is_none_or(|f| f.scale != scale) {
            self.fonts = Some(Fonts::new(&*self.source, scale));
        }
        let anim = self.anim_now(&view, now, motion);
        let started = Instant::now();
        let layers = paint_with(&view, self.fonts.as_ref()?, &anim);
        if started.elapsed() >= Duration::from_millis(6) {
            knobs::PAINT_SLOW.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.last = Some((view, scale));
        self.painted_at = Some(now);
        Some(layers)
    }

    fn tick_anim(&mut self, view: &View, now: Instant, motion: crate::theme::Motion) -> bool {
        let rows = view.rows.len();
        let hl = view.highlight;
        let page = view.page;
        let scroll = view.scroll;
        let jump = self
            .highlight_at
            .is_none_or(|(_, _, p, s)| p != page || s != scroll);
        match &self.highlight_at {
            Some((old, at, p, s)) if *old != hl && *p == page && *s == scroll && !motion.skip() => {
                // Echo the old row; snap the new one.
                if self.weights.len() != rows {
                    self.weights = vec![0.0; rows];
                }
                if *old < self.weights.len() {
                    self.weights[*old] = 0.30;
                }
                let _ = at;
            }
            _ => {}
        }
        if self.weights.len() != rows {
            self.weights = vec![0.0; rows];
        }
        if jump {
            self.weights.fill(0.0);
        }
        if hl < self.weights.len() {
            self.weights[hl] = 1.0;
        }
        self.highlight_at = Some((hl, now, page, scroll));
        let footer = view.footer_progress.is_some();
        let typed = self
            .typed_at
            .is_some_and(|t| now.duration_since(t) < Duration::from_millis(800));
        let echo = self.weights.iter().any(|w| *w > 0.0 && *w < 1.0);
        let start = !view.ready;
        let open = self
            .opened_at
            .is_some_and(|t| now.duration_since(t) < Duration::from_millis(220));
        footer || typed || echo || start || open || view.search.is_some()
    }

    fn anim_now(&mut self, view: &View, now: Instant, motion: crate::theme::Motion) -> Anim {
        // Decay echoes.
        if !motion.skip() {
            for (i, w) in self.weights.iter_mut().enumerate() {
                if i == view.highlight {
                    *w = 1.0;
                } else if *w > 0.0 {
                    *w = (*w - 1.0 / 16.0).max(0.0); // ~260 ms at 60 Hz
                }
            }
        } else {
            self.weights = Anim::still(view.highlight, view.rows.len()).weights;
        }
        let typed_ago = self
            .typed_at
            .map(|t| now.duration_since(t).as_secs_f32() * 1000.0)
            .unwrap_or(10_000.0);
        let caret_on = if typed_ago <= 600.0 {
            true
        } else {
            let ms = now
                .duration_since(self.opened_at.unwrap_or(now))
                .as_millis();
            (ms / 530).is_multiple_of(2)
        };
        let pulse = {
            let t = now
                .duration_since(self.opened_at.unwrap_or(now))
                .as_secs_f32();
            0.45 + 0.55 * (t * std::f32::consts::TAU / 1.2).sin().abs()
        };
        let (alpha, slide, slice) = if motion.skip() {
            (255, 0, 3.0)
        } else if let Some(at) = self.opened_at {
            let ms = now.duration_since(at).as_secs_f32() * 1000.0;
            let t = (ms / 140.0).clamp(0.0, 1.0);
            let e = 1.0 - (1.0 - t).powi(3);
            let st = (ms / 220.0).clamp(0.0, 1.0);
            let se = 1.0 - (1.0 - st).powi(3);
            (
                (e * 255.0) as u8,
                ((1.0 - e) * 16.0 * view_scale(view)) as i32,
                10.0 + (3.0 - 10.0) * se,
            )
        } else {
            (255, 0, 3.0)
        };
        Anim {
            weights: self.weights.clone(),
            press: 0.0,
            typed_ago_ms: typed_ago,
            caret_on,
            starting_pulse: pulse,
            opacity: knobs::MENU_OPACITY.get().clamp(0.80, 1.0),
            hint_pad: self.last_device_pad,
            motion,
            wordmark_slice: slice,
            alpha,
            slide,
        }
    }
}

fn view_scale(view: &View) -> f32 {
    let _ = view;
    1.0
}

/// The system's fonts where there are, else the dot font.
pub fn system_fonts() -> Box<dyn FontSource + Send> {
    #[cfg(windows)]
    return Box::new(crate::gdi::Gdi);
    #[cfg(not(windows))]
    Box::new(crate::font::Dots)
}

/// The thread: samples, moves, paints.
#[cfg(windows)]
fn run() {
    let mut app = App::new(system_fonts());
    if opens_at_start(std::env::var_os("VICTORY_TRAINER_OPEN").as_deref()) {
        app.handle(Input::Toggle);
    }
    let mut keys = Keys::default();
    let mut typed = Typable::default();
    let mut withheld = Withheld::default();
    let mut pads = crate::poll::Pads::default();
    let mut yielder = YieldToVictory::default();
    let mut version = 0u64;
    loop {
        let now = Instant::now();
        // The keyboard is read with one of this process's windows in front.
        let focused = crate::poll::focused();
        let pad = pads.buttons();
        let held = if focused {
            Held::of_keys(crate::poll::held_keys())
        } else {
            Held::default()
        };
        if pad != 0 {
            app.note_pad(true);
        } else if focused {
            // Keyboard activity is noted when a menu key is down.
            if crate::input::KEYS
                .iter()
                .any(|(vk, _)| crate::poll::down(*vk))
            {
                app.note_key();
            }
        }
        let held = held.union(Held::of_pad(pad));
        let mut changed = false;
        for input in keys.step(held, now) {
            changed |= app.handle(input);
        }
        if let Some(input) = keys.release_rb(pad) {
            changed |= app.handle(input);
        }
        if focused && app.menu.searching() {
            for input in typable_pressed(&mut typed, now) {
                changed |= app.handle(input);
            }
        }
        // F1 is VIctory's menu, which reads the same arrows: ours closes and lets the keys go.
        if yielder.step(app.menu.is_open(), focused && crate::poll::down(VK_F1)) {
            changed |= app.handle(Input::Toggle);
            knobs::log("F1: GHST's menu closed for VIctory's F1 menu");
        }
        let open = app.menu.is_open();
        SEARCHING.store(u16::from(app.menu.searching()), Ordering::Relaxed);
        // Closed: presents stop drawing at once. Opened: once its picture
        // is painted (below), so no present shows the one from last time.
        let closing = app
            .closing_since
            .is_some_and(|t| t.elapsed() < Duration::from_millis(100));
        if !open && is_open() && !closing {
            knobs::set_work(knobs::DRAW, false);
        }
        if closing {
            // Keep the last picture up so the overlay can fade it out.
            changed = true;
        }
        let mask = withheld.update(open, |vk| focused && crate::poll::down(vk));
        WITHHELD_KEYS.store(mask, Ordering::Relaxed);
        WITHHELD_PAD.store(
            if open { crate::input::PAD_MENU } else { 0 },
            Ordering::Relaxed,
        );
        if open || closing {
            // Things change behind the menu too (the title's answers):
            // looked at twice a second. Animations need ~60 Hz.
            let stale = app
                .painted_at
                .is_none_or(|t| t.elapsed() >= Duration::from_millis(16));
            if changed
                || stale
                || app
                    .last
                    .as_ref()
                    .is_some_and(|(_, s)| *s != scale_for(HEIGHT.load(Ordering::Relaxed)))
            {
                if let Some(layers) = app.repaint(scale_for(HEIGHT.load(Ordering::Relaxed))) {
                    version += 1;
                    *PAINTED.lock().unwrap_or_else(|e| e.into_inner()) =
                        (version, Some(Arc::new(layers)));
                } else {
                    app.painted_at = Some(Instant::now());
                }
            }
            if !is_open() && !closing {
                knobs::set_work(knobs::DRAW, true);
            }
            if open && !is_open() {
                knobs::set_work(knobs::DRAW, true);
            }
        }
        std::thread::sleep(Duration::from_millis(if open { 8 } else { 16 }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn writes_an_afterimage_preview() {
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut app = App::new(Box::new(crate::font::Dots));
        app.handle(Input::Toggle);
        app.settle();
        let l = app.repaint(1.0).expect("preview paint");
        let rgb = l.over([12, 16, 20, 255]);
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../design/ui-v0.4.0-preview.png");
        crate::paint::write_png(&path, l.width, l.height, &rgb).expect("write preview png");
    }

    #[test]
    fn a_preview_is_painted_and_repaints_only_on_change() {
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut app = App::new(Box::new(crate::font::Dots));
        app.handle(Input::Toggle);
        app.settle();
        assert!(app.repaint(1.0).is_some());
        assert!(app.repaint(1.0).is_none());
        app.handle(Input::Down);
        let l = app.repaint(1.0).unwrap();
        assert_eq!(l.highlight, 1);
        assert!(l.rows >= 2, "player tab shows several rows, got {}", l.rows);
        assert!(app.repaint(1.5).is_some(), "a new scale paints again");
    }

    #[test]
    fn only_one_asks_for_the_menu_open_at_start() {
        use std::ffi::OsStr;
        assert!(opens_at_start(Some(OsStr::new("1"))));
        assert!(!opens_at_start(Some(OsStr::new("0"))));
        assert!(!opens_at_start(Some(OsStr::new(""))));
        assert!(!opens_at_start(None));
        // What the thread does then: the first page, open, painted.
        let mut app = App::new(Box::new(crate::font::Dots));
        app.handle(Input::Toggle);
        app.settle();
        assert!(app.menu.is_open() && app.menu.depth() == 0);
        assert_eq!(app.repaint(1.0).map(|l| l.page), Some(0));
    }

    #[test]
    fn scale_follows_the_picture() {
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        knobs::MENU_SCALE.set(1.0);
        assert_eq!(scale_for(2160), 2.0);
        assert_eq!(scale_for(1080), 1.0);
    }
}
