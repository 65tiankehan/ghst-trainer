//! Leonida's in-game trainer menu (`VICTORY_TRAINER=0` turns it off; F4, or
//! RB with d-pad Left, opens and closes it; `VICTORY_TRAINER_OPEN=1` starts
//! it open). In ghst-trainer it is drawn by the DLL's own overlay window
//! over VIctory-NVIDIA's game window.
//!
//! - [`model`]: pages, items, the cursor and its back stack.
//! - [`tree`]: the pages and the backend behind them.
//! - [`actions`]: the features done in the title (through `knobs::GameHook`
//!   and `knobs::PlayerHook`, which the DLL lends).
//! - [`knobs`]: the menu's size, what the overlay has to do for the menu in
//!   one atomic load, and the hooks.
//! - [`input`]: keys and pad buttons to presses, and what is kept from the
//!   title while the menu is open.
//! - [`font`], `gdi`, [`paint`]: glyphs from the system's fonts and the
//!   menu painted on the CPU.
//!
//! Single player only: nothing here reaches other players or anything
//! online.
//!
//! Modified 2026-11-30 for leonida-trainer: the Lua mods page and overlay
//! and the PNG previews were removed. Original: ProjectLeonida/mandy
//! 17d47959, d3d12/crates/leonida-menu/src/lib.rs (GPL-3.0-or-later).

pub mod actions;
mod app;
pub mod catalog;
pub mod classes;
pub mod config;
pub mod driver_mod;
pub mod font;
#[cfg(windows)]
pub mod gdi;
#[cfg(windows)]
mod gdiplus;
pub mod input;
pub mod kit;
pub mod knobs;
pub mod model;
pub mod model_parts;
pub mod paint;
pub mod parts_data;
pub mod speedo;
pub mod peds;
pub mod picture;
pub mod sixm;
#[cfg(windows)]
mod poll;
pub mod theme;
pub mod tree;

pub use app::{
    App, Frame, VISIBLE, enabled, frame, is_open, scale_for, set_height, start, system_fonts,
    withheld_key, withheld_pad,
};
pub use knobs::{DRAW, work};
