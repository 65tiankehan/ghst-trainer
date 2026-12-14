//! Keys and pad buttons to [`Input`]s: presses, with Up, Down, Left and
//! Right repeating while held, and which keys the title must not see.
//! Platform-free: the poller (`crate::poll`) feeds it what is held.

use std::time::{Duration, Instant};

use crate::model::Input;
use crate::theme::Theme;

/// Virtual keys.
pub const VK_BACK: u8 = 0x08;
pub const VK_RETURN: u8 = 0x0D;
pub const VK_LEFT: u8 = 0x25;
pub const VK_UP: u8 = 0x26;
pub const VK_RIGHT: u8 = 0x27;
pub const VK_DOWN: u8 = 0x28;
pub const VK_NUMPAD0: u8 = 0x60;
pub const VK_NUMPAD2: u8 = 0x62;
pub const VK_NUMPAD4: u8 = 0x64;
pub const VK_NUMPAD5: u8 = 0x65;
pub const VK_NUMPAD6: u8 = 0x66;
pub const VK_NUMPAD8: u8 = 0x68;
pub const VK_F1: u8 = 0x70;
pub const VK_F4: u8 = 0x73;
pub const VK_TAB: u8 = 0x09;
pub const VK_SHIFT: u8 = 0x10;
pub const VK_LSHIFT: u8 = 0xA0;
pub const VK_RSHIFT: u8 = 0xA1;
pub const VK_NUMPAD7: u8 = 0x67;
pub const VK_NUMPAD9: u8 = 0x69;

/// The keys the menu reads, and what each asks: F4 opens and closes; the
/// arrows or the number pad's 8, 2, 4, 6 move; Enter or 5 selects;
/// Backspace or 0 goes back.
pub const KEYS: [(u8, Input); 16] = [
    (VK_F4, Input::Toggle),
    (VK_UP, Input::Up),
    (VK_NUMPAD8, Input::Up),
    (VK_DOWN, Input::Down),
    (VK_NUMPAD2, Input::Down),
    (VK_LEFT, Input::Left),
    (VK_NUMPAD4, Input::Left),
    (VK_RIGHT, Input::Right),
    (VK_NUMPAD6, Input::Right),
    (VK_RETURN, Input::Select),
    (VK_NUMPAD5, Input::Select),
    (VK_BACK, Input::Back),
    (VK_NUMPAD0, Input::Back),
    (VK_TAB, Input::TabNext),
    (VK_NUMPAD9, Input::TabNext),
    (VK_NUMPAD7, Input::TabPrev),
];

/// XInput pad buttons.
pub const PAD_UP: u16 = 0x0001;
pub const PAD_DOWN: u16 = 0x0002;
pub const PAD_LEFT: u16 = 0x0004;
pub const PAD_RIGHT: u16 = 0x0008;
pub const PAD_LB: u16 = 0x0100;
pub const PAD_RB: u16 = 0x0200;
pub const PAD_A: u16 = 0x1000;
pub const PAD_B: u16 = 0x2000;
pub const PAD_Y: u16 = 0x8000;

/// The pad buttons the menu reads while open (and keeps from the title).
pub const PAD_MENU: u16 =
    PAD_UP | PAD_DOWN | PAD_LEFT | PAD_RIGHT | PAD_LB | PAD_RB | PAD_A | PAD_B | PAD_Y;

/// Held this long, a key starts repeating, then at this rate, and faster
/// still once held a while.
const DELAY: Duration = Theme::CURRENT.key_delay;
const RATE: Duration = Theme::CURRENT.key_rate;
const FAST_AFTER: Duration = Theme::CURRENT.key_fast_after;
const FAST_RATE: Duration = Theme::CURRENT.key_fast_rate;
const TOGGLE_GAP: Duration = Theme::CURRENT.toggle_gap;

/// What is held: keyboard keys and pad buttons, as [`Input`]s.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held(u16);

impl Held {
    fn bit(input: Input) -> u16 {
        1 << match input {
            Input::Toggle => 0,
            Input::Up => 1,
            Input::Down => 2,
            Input::Left => 3,
            Input::Right => 4,
            Input::Select => 5,
            Input::Back => 6,
            Input::Type(_) => 7,
            Input::TabNext => 8,
            Input::TabPrev => 9,
            Input::LetterJump => 10,
        }
    }

    pub fn with(mut self, input: Input) -> Held {
        self.0 |= Held::bit(input);
        self
    }

    pub fn has(self, input: Input) -> bool {
        self.0 & Held::bit(input) != 0
    }

    /// The inputs of the keys in `down` (virtual keys held).
    pub fn of_keys(down: impl IntoIterator<Item = u8>) -> Held {
        let keys: Vec<u8> = down.into_iter().collect();
        let shift = keys
            .iter()
            .any(|&k| matches!(k, VK_SHIFT | VK_LSHIFT | VK_RSHIFT));
        let mut held = Held::default();
        for vk in keys {
            if vk == VK_TAB {
                held = held.with(if shift {
                    Input::TabPrev
                } else {
                    Input::TabNext
                });
                continue;
            }
            if let Some(&(_, input)) = KEYS.iter().find(|(k, _)| *k == vk) {
                held = held.with(input);
            }
        }
        held
    }

    /// The inputs of pad `buttons`: RB with Left opens and closes; the
    /// d-pad moves, A selects, B goes back, LB is the previous tab, Y jumps
    /// a letter. RB alone becomes TabNext on release, in [`Keys::release_rb`].
    pub fn of_pad(buttons: u16) -> Held {
        let mut held = Held::default();
        if buttons & PAD_RB != 0 && buttons & PAD_LEFT != 0 {
            return held.with(Input::Toggle);
        }
        for (bit, input) in [
            (PAD_UP, Input::Up),
            (PAD_DOWN, Input::Down),
            (PAD_LEFT, Input::Left),
            (PAD_RIGHT, Input::Right),
            (PAD_A, Input::Select),
            (PAD_B, Input::Back),
            (PAD_LB, Input::TabPrev),
            (PAD_Y, Input::LetterJump),
        ] {
            if buttons & bit != 0 {
                held = held.with(input);
            }
        }
        held
    }

    pub fn union(self, other: Held) -> Held {
        Held(self.0 | other.0)
    }
}

const ALL: [Input; 10] = [
    Input::Toggle,
    Input::Up,
    Input::Down,
    Input::Left,
    Input::Right,
    Input::Select,
    Input::Back,
    Input::TabNext,
    Input::TabPrev,
    Input::LetterJump,
];

fn repeats(input: Input) -> bool {
    matches!(input, Input::Up | Input::Down | Input::Left | Input::Right)
}

/// Turns what is held, sampled over time, into presses.
#[derive(Debug, Default)]
pub struct Keys {
    held: Held,
    /// When each input went down and when it last fired.
    since: [Option<(Instant, Instant)>; 10],
    last_toggle: Option<Instant>,
    rb_down: bool,
    rb_saw_left: bool,
}

impl Keys {
    /// What `held` (sampled at `now`) asks for since the last sample.
    pub fn step(&mut self, held: Held, now: Instant) -> Vec<Input> {
        let mut out = Vec::new();
        for (i, &input) in ALL.iter().enumerate() {
            let (was, is) = (self.held.has(input), held.has(input));
            match (was, is) {
                (false, true) => {
                    self.since[i] = Some((now, now));
                    if input == Input::Toggle {
                        if self.last_toggle.is_some_and(|t| now - t < TOGGLE_GAP) {
                            continue;
                        }
                        self.last_toggle = Some(now);
                    }
                    out.push(input);
                }
                (true, true) if repeats(input) => {
                    let Some((down, fired)) = self.since[i] else {
                        continue;
                    };
                    let held_for = now - down;
                    let rate = if held_for >= FAST_AFTER {
                        FAST_RATE
                    } else {
                        RATE
                    };
                    let due = if fired == down {
                        down + DELAY
                    } else {
                        fired + rate
                    };
                    if now >= due {
                        self.since[i] = Some((down, now));
                        out.push(input);
                    }
                }
                (_, false) => self.since[i] = None,
                _ => {}
            }
        }
        self.held = held;
        out
    }

    /// RB becomes the next tab on release, and only if Left was not pressed while RB was held
    /// (otherwise RB+Left would flip a tab after closing, or on the way to closing).
    pub fn release_rb(&mut self, buttons: u16) -> Option<Input> {
        let rb = buttons & PAD_RB != 0;
        let left = buttons & PAD_LEFT != 0;
        if rb {
            self.rb_down = true;
            if left {
                self.rb_saw_left = true;
            }
            return None;
        }
        if self.rb_down {
            self.rb_down = false;
            let saw = self.rb_saw_left;
            self.rb_saw_left = false;
            if !saw {
                return Some(Input::TabNext);
            }
        }
        None
    }
}

/// Which keys the title must not see: all of the menu's while it is open,
/// and after it closes those still held from then until they are let go
/// (the Enter or Backspace that closed it does not reach the title).
#[derive(Debug, Default)]
pub struct Withheld {
    mask: u16,
}

impl Withheld {
    /// The mask (bit `i`: `KEYS[i]`) for keys `down` with the menu `open`.
    pub fn update(&mut self, open: bool, down: impl Fn(u8) -> bool) -> u16 {
        let held = KEYS
            .iter()
            .enumerate()
            .filter(|(_, (vk, _))| down(*vk))
            .fold(0u16, |m, (i, _)| m | 1 << i);
        self.mask = if open {
            if KEYS.len() >= 16 {
                u16::MAX
            } else {
                (1u16 << KEYS.len()) - 1
            }
        } else {
            self.mask & held
        };
        self.mask
    }
}

/// Whether `vk` is withheld under `mask`.
/// Virtual keys typed into a searchable page: letters, digits, space, minus / underscore.
pub const VK_SPACE: u8 = 0x20;
pub const VK_OEM_MINUS: u8 = 0xBD;

/// The character a typable virtual key should add to the filter (letters as lower case).
pub fn typable(vk: u8) -> Option<char> {
    match vk {
        VK_SPACE => Some(' '),
        b if (0x30..=0x39).contains(&b) => Some(char::from(b)),
        b if (0x41..=0x5A).contains(&b) => Some(char::from(b + 32)),
        VK_OEM_MINUS => Some('_'),
        _ => None,
    }
}

/// Whether `vk` is a typable filter key (withheld from the title while a searchable page is open).
pub fn typable_key(vk: u8) -> bool {
    typable(vk).is_some()
}

pub fn withheld(mask: u16, vk: u8) -> bool {
    KEYS.iter()
        .enumerate()
        .any(|(i, (k, _))| *k == vk && mask & (1 << i) != 0)
}

/// VIctory's F1 menu reads the same arrows and Enter as ours, through the same `GetAsyncKeyState`: F1 pressed while
/// GHST's menu is open closes GHST's menu, so the keys are VIctory's again.
#[derive(Debug, Default)]
pub struct YieldToVictory {
    f1: bool,
}

impl YieldToVictory {
    /// Whether GHST's menu, `open`, should close now (`f1`: F1 held, in this sample).
    pub fn step(&mut self, open: bool, f1: bool) -> bool {
        let pressed = f1 && !self.f1;
        self.f1 = f1;
        open && pressed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(t: Instant, n: u64) -> Instant {
        t + Duration::from_millis(n)
    }

    #[test]
    fn a_press_fires_once_and_a_hold_repeats() {
        let (mut k, t) = (Keys::default(), Instant::now());
        let down = Held::default().with(Input::Down);
        assert_eq!(k.step(down, t), [Input::Down]);
        assert!(k.step(down, ms(t, 100)).is_empty());
        assert!(k.step(down, ms(t, 300)).is_empty());
        assert_eq!(k.step(down, ms(t, 330)), [Input::Down]);
        assert!(k.step(down, ms(t, 380)).is_empty());
        assert_eq!(k.step(down, ms(t, 410)), [Input::Down]);
        // Faster after a while.
        assert_eq!(k.step(down, ms(t, 1700)), [Input::Down]);
        assert_eq!(k.step(down, ms(t, 1740)), [Input::Down]);
        assert!(k.step(Held::default(), ms(t, 1750)).is_empty());
        assert_eq!(k.step(down, ms(t, 1760)), [Input::Down]);
    }

    #[test]
    fn select_back_and_toggle_do_not_repeat_and_toggle_debounces() {
        let (mut k, t) = (Keys::default(), Instant::now());
        let sel = Held::default().with(Input::Select);
        assert_eq!(k.step(sel, t), [Input::Select]);
        assert!(k.step(sel, ms(t, 2000)).is_empty());
        let tog = Held::default().with(Input::Toggle);
        let none = Held::default();
        assert_eq!(k.step(tog, ms(t, 3000)), [Input::Toggle]);
        k.step(none, ms(t, 3020));
        // A bounce.
        assert!(k.step(tog, ms(t, 3040)).is_empty());
        k.step(none, ms(t, 3100));
        assert_eq!(k.step(tog, ms(t, 3300)), [Input::Toggle]);
    }

    #[test]
    fn keys_and_pad_map_to_inputs() {
        let h = Held::of_keys([VK_NUMPAD8, VK_RETURN, b'W']);
        assert!(h.has(Input::Up) && h.has(Input::Select) && !h.has(Input::Down));
        assert!(Held::of_keys([VK_F4]).has(Input::Toggle));
        assert!(Held::of_keys([VK_NUMPAD0]).has(Input::Back));
        let p = Held::of_pad(PAD_RB | PAD_LEFT);
        assert!(p.has(Input::Toggle) && !p.has(Input::Left));
        let p = Held::of_pad(PAD_LEFT | PAD_A);
        assert!(p.has(Input::Left) && p.has(Input::Select));
        assert!(Held::of_keys([VK_TAB]).has(Input::TabNext));
        assert!(Held::of_keys([VK_TAB, VK_LSHIFT]).has(Input::TabPrev));
        assert!(Held::of_keys([VK_NUMPAD7]).has(Input::TabPrev));
        assert!(Held::of_pad(PAD_LB).has(Input::TabPrev));
        assert!(Held::of_pad(PAD_Y).has(Input::LetterJump));
        assert!(
            !Held::of_pad(PAD_RB).has(Input::TabNext),
            "RB fires on release"
        );
    }

    #[test]
    fn rb_becomes_the_next_tab_on_release_unless_left_was_held() {
        let mut k = Keys::default();
        assert!(k.release_rb(PAD_RB).is_none());
        assert_eq!(k.release_rb(0), Some(Input::TabNext));
        assert!(k.release_rb(PAD_RB | PAD_LEFT).is_none());
        assert!(k.release_rb(0).is_none(), "RB+Left was a close, not a tab");
    }

    #[test]
    fn keys_stay_withheld_until_let_go_after_closing() {
        let mut w = Withheld::default();
        let enter = |vk: u8| vk == VK_RETURN;
        let m = w.update(true, enter);
        assert!(withheld(m, VK_UP) && withheld(m, VK_RETURN) && withheld(m, VK_F4));
        assert!(!withheld(m, b'W'));
        // Closed with Enter still down: only Enter stays withheld.
        let m = w.update(false, enter);
        assert!(withheld(m, VK_RETURN) && !withheld(m, VK_UP));
        let m = w.update(false, |_| false);
        assert_eq!(m, 0);
        // Pressed again with the menu closed: the title sees it.
        assert_eq!(w.update(false, enter), 0);
    }

    #[test]
    fn f1_hands_the_keys_back_to_victorys_menu() {
        let mut y = YieldToVictory::default();
        assert!(!y.step(false, true), "closed: nothing to hand back");
        assert!(
            !y.step(true, true),
            "F1 still held from before: not a new press"
        );
        assert!(!y.step(true, false));
        assert!(y.step(true, true));
        assert!(!y.step(true, true));
    }
}
