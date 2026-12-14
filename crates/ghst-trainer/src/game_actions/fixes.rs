//! v0.4.0's fixes of Heal and the wanted-level rows.
//!
//! **Heal** (v0.3.1): the row only ran the title's cheat number 2 through its dispatcher, never read the health
//! after, and was dimmed whenever the three cheat sites were not all found; a cheat handler the game ignores while a
//! mission or a cutscene blocks cheats did nothing either. Now: SET_ENTITY_HEALTH to GET_ENTITY_MAX_HEALTH and the six
//! vitals filled (ViceMenu `menu/menu.cpp:121-128`, MIT), read back; the cheat only when the health is still short
//! of the most, and the row is there when either way is. The log says which way ran and the health before and after.
//!
//! **Wanted level** (v0.3.1): the row was dimmed unless all four wanted sites were found, gave up when the player's
//! wanted state did not read (under 0x10000), stopped at 5 stars (the game's most is 6: MandyMenu `spawn.rs:55`,
//! gta6master `app.cpp:494`), and Never wanted only ran with those sites. Now the natives come first
//! (CLEAR_PLAYER_WANTED_LEVEL, SET_MAX_WANTED_LEVEL, VI_RAISE_PLAYER_WANTED_LEVEL, read with GET_PLAYER_WANTED_LEVEL:
//! ViceMenu `menu.cpp:130-137`), the title's function after when the level did not take; before and after are logged.

use std::sync::atomic::{AtomicI32, Ordering};

use super::nat::{N, f, out_f, out_i};
use super::{CHEAT_HEALTH, CHEAT_SITES, Game, Request, WANTED_SITES, places};
use crate::log::line as log;
use crate::mem;

/// MandyMenu's address of the health cheat's handler in 1.0.2.1 (`src/spawn.rs`, CHEAT_HEAL; GPL-3.0), compared with
/// what the title's cheat table holds at slot 2, for the log.
const MANDY_CHEAT_HEAL: usize = 0x0301_19E0;

/// The most stars the game has.
pub const MOST_STARS: i32 = 6;

/// The natives of each way.
pub const HEAL_NATIVES: [N; 5] = [
    N::PLAYER_PED_ID,
    N::GET_ENTITY_HEALTH,
    N::GET_ENTITY_MAX_HEALTH,
    N::SET_ENTITY_HEALTH,
    N::VI_GET_PED_VITAL_MAX,
];
pub const WANTED_NATIVES: [N; 5] = [
    N::PLAYER_PED_ID,
    N::GET_PLAYER_WANTED_LEVEL,
    N::CLEAR_PLAYER_WANTED_LEVEL,
    N::SET_MAX_WANTED_LEVEL,
    N::VI_RAISE_PLAYER_WANTED_LEVEL,
];

/// The cap last given for Never wanted (-1: none given yet).
static CAP: AtomicI32 = AtomicI32::new(-1);

impl Game {
    pub(super) fn has_natives(&self, list: &[N]) -> bool {
        list.iter().all(|n| self.natives.find(n.hash).is_some())
    }

    /// Heal's row: either way found.
    pub(super) fn heal_ready(&self) -> Result<(), String> {
        if self.has_natives(&HEAL_NATIVES) {
            return self.ready(&[], false);
        }
        self.ready(CHEAT_SITES, true)
    }

    /// The wanted rows: either way found.
    pub(super) fn wanted_ready(&self) -> Result<(), String> {
        if self.has_natives(&WANTED_NATIVES) {
            return self.ready(&[], false);
        }
        self.ready(WANTED_SITES, true)
    }

    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn health(&self, me: [u64; 2]) -> Option<(i32, i32)> {
        // SAFETY: forwarded; the entity's two slots, and GET_ENTITY_MAX_HEALTH's flag.
        unsafe {
            let hp = out_i(&self.call(N::GET_ENTITY_HEALTH, &[me[0], me[1]]).ok()?);
            let max = out_i(
                &self
                    .call(N::GET_ENTITY_MAX_HEALTH, &[me[0], me[1], 0])
                    .ok()?,
            );
            Some((hp, max))
        }
    }

    /// Heal: natives first, the cheat when the health is still short.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn heal(&self, frame: u64) -> Result<String, String> {
        let mut said = Vec::new();
        let mut short = true;
        let by_natives = self.has_natives(&HEAL_NATIVES);
        if by_natives {
            // SAFETY: natives found by hash, each with its NativeDB slots.
            unsafe {
                let r = self.call(N::PLAYER_PED_ID, &[])?;
                let me = [r[0], r[1]];
                if me == [0, 0] {
                    return Err("there is no player".into());
                }
                let before = self.health(me);
                if let Some((_, max)) = before
                    && max > 0
                {
                    // (ped, health, no culprit (two slots), false, false).
                    self.call(
                        N::SET_ENTITY_HEALTH,
                        &[me[0], me[1], max as u64, 0, 0, 0, 0],
                    )?;
                }
                let mut vitals = 0;
                if self.natives.find(N::VI_SET_PED_VITAL.hash).is_some() {
                    for i in 0..6u64 {
                        let most = out_f(&self.call(N::VI_GET_PED_VITAL_MAX, &[me[0], me[1], i])?);
                        if most.is_finite() && most > 0.0 {
                            self.call(N::VI_SET_PED_VITAL, &[me[0], me[1], f(most), i])?;
                            vitals += 1;
                        }
                    }
                }
                let after = self.health(me);
                short = !matches!(after, Some((hp, max)) if max > 0 && hp >= max);
                said.push(format!("heal path natives: health {before:?} -> {after:?} (hp, most), {vitals} vitals filled"));
            }
        } else {
            said.push("heal: the natives were not found".into());
        }
        if short && !self.sites.has(CHEAT_SITES) && !by_natives {
            return Err("neither the heal natives nor the game's cheat were found".into());
        }
        if short && self.sites.has(CHEAT_SITES) {
            let table = self
                .at(places::Site::CheatTable)
                .and_then(|t| mem::read_u64(t + CHEAT_HEALTH as usize * 8));
            let rva = table.map(|h| (h as usize).wrapping_sub(self.base));
            let agrees = rva == Some(MANDY_CHEAT_HEAL);
            // SAFETY: forwarded from this function's contract.
            let ran = unsafe { self.perform(&Request::Cheat(CHEAT_HEALTH), frame) };
            let after = self.natives.find(N::PLAYER_PED_ID.hash).and_then(|_| {
                // SAFETY: forwarded.
                let r = unsafe { self.call(N::PLAYER_PED_ID, &[]) }.ok()?;
                unsafe { self.health([r[0], r[1]]) }
            });
            said.push(format!(
                "heal path cheat (fallback): {ran:?}; slot 2 handler +{rva:x?} ({} MandyMenu's {MANDY_CHEAT_HEAL:#x}); health now {after:?}",
                if agrees { "same as" } else { "NOT" }
            ));
            if !by_natives && let Err(why) = ran {
                return Err(format!("{}; {why}", said.join("; ")));
            }
        }
        Ok(said.join("; "))
    }

    /// The wanted level by natives, `None` when they are not found or the player is not there.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn wanted_native(&self) -> Option<i32> {
        self.natives.find(N::GET_PLAYER_WANTED_LEVEL.hash)?;
        // SAFETY: forwarded.
        unsafe {
            let r = self.call(N::PLAYER_PED_ID, &[]).ok()?;
            if r[0] == 0 {
                return None;
            }
            Some(out_i(
                &self.call(N::GET_PLAYER_WANTED_LEVEL, &[r[0], r[1]]).ok()?,
            ))
        }
    }

    /// The wanted level by whichever way reads.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn wanted_now(&self) -> Option<i32> {
        // SAFETY: forwarded.
        unsafe { self.wanted_native() }
            .or_else(|| self.ped().and_then(|ped| unsafe { self.wanted_level(ped) }))
    }

    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn wanted_by_natives(&self, level: i32) -> Result<(), String> {
        if !self.has_natives(&WANTED_NATIVES) {
            return Err("the wanted natives were not found".into());
        }
        // SAFETY: natives found by hash, each with its NativeDB slots.
        unsafe {
            let r = self.call(N::PLAYER_PED_ID, &[])?;
            let me = [r[0], r[1]];
            if me == [0, 0] {
                return Err("there is no player".into());
            }
            self.call(N::CLEAR_PLAYER_WANTED_LEVEL, &[me[0], me[1]])?;
            if level > 0 {
                // A cap below the level (Never wanted's 0, or the game's own) would stop it.
                self.call(N::SET_MAX_WANTED_LEVEL, &[MOST_STARS as u64])?;
                CAP.store(MOST_STARS, Ordering::Relaxed);
                self.call(
                    N::VI_RAISE_PLAYER_WANTED_LEVEL,
                    &[me[0], me[1], level as u64],
                )?;
            }
        }
        Ok(())
    }

    /// Sets the wanted level: natives, then the title's function if it did not take.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn wanted(&self, level: i32) -> Result<String, String> {
        let level = level.clamp(0, MOST_STARS);
        // SAFETY: forwarded from this function's contract.
        unsafe {
            let before = self.wanted_now();
            let mut said = Vec::new();
            let mut ran_any = match self.wanted_by_natives(level) {
                Ok(()) => {
                    said.push("natives".to_owned());
                    true
                }
                Err(why) => {
                    said.push(format!("natives not used ({why})"));
                    false
                }
            };
            let mut after = self.wanted_now();
            if after != Some(level) && self.sites.has(WANTED_SITES) {
                let ran = self.wanted_sites(level);
                ran_any |= ran.is_ok();
                said.push(format!("the title's function (fallback): {ran:?}"));
                after = self.wanted_now();
            }
            if let Some(now) = after {
                super::WANTED.store(now, Ordering::Relaxed);
            }
            let line = format!(
                "wanted level {before:?} -> {level} asked, now {after:?}; path {}",
                said.join(", then ")
            );
            if !ran_any {
                return Err(line);
            }
            Ok(line)
        }
    }

    /// Never wanted held by the natives' cap too: 0 while on, the game's 6 after.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn keep_never_wanted(&self, on: bool, frame: u64) {
        let cap = if on { 0 } else { MOST_STARS };
        let given = CAP.load(Ordering::Relaxed);
        if !on && given != 0 {
            return;
        }
        if on && given == 0 {
            // Given again now and then (ViceMenu gives it every update, `menu.cpp:345`): missions set their own.
            if frame.is_multiple_of(60) && self.natives.find(N::SET_MAX_WANTED_LEVEL.hash).is_some()
            {
                // SAFETY: forwarded; one int.
                let _ = unsafe { self.call(N::SET_MAX_WANTED_LEVEL, &[0]) };
            }
            return;
        }
        if self.natives.find(N::SET_MAX_WANTED_LEVEL.hash).is_some() {
            // SAFETY: forwarded; one int.
            match unsafe { self.call(N::SET_MAX_WANTED_LEVEL, &[cap as u64]) } {
                Ok(_) => {
                    CAP.store(cap, Ordering::Relaxed);
                    log(&format!(
                        "update {frame}: never wanted {}: the most stars set to {cap}",
                        if on { "on" } else { "off" }
                    ));
                }
                Err(why) => log(&format!("update {frame}: never wanted: {why}")),
            }
        }
    }
}
