//! Traffic and Pedestrians off (v0.5.6): what keeps the streets empty for as long as a row is off.
//!
//! v0.5.5 only gave the game a density of 0 every update. Those natives only change how many *new* cars and
//! people the game makes, and only for the update they are given in, so what was already there stayed and more
//! kept arriving. Method (Kerosene, MIT, ACDevkit/Kerosene src/world.cpp "Density None", from akarakalp's pull
//! request #111): hold the density multipliers every update, shrink the range ambient cars are made in, and every
//! so often remove the ambient cars or people still within reach (never you, your car, what GHST made, or story
//! characters). Re-written in Rust against this project's own engine sites; no C++ copied. The deletion itself is
//! the one Clear area uses.
//!
//! This file holds what needs no game: when a sweep is due, which ambient entity goes, the list of what GHST made
//! (never swept), and the rate-limited log lines. The sweep is viper_port's sweep_population.

use std::sync::Mutex;
use std::time::{Duration, Instant};

/// How far from the player a sweep reaches, in metres (Kerosene sweeps 100 m).
pub const SWEEP_RADIUS_M: f32 = 100.0;
/// How long between two sweeps while a row is off.
pub const SWEEP_EVERY: Duration = Duration::from_millis(400);
/// The most one sweep removes of each kind, so a crowd is taken down over a few sweeps instead of in one hitch.
pub const MAX_VEHICLES_PER_SWEEP: u32 = 24;
pub const MAX_PEDS_PER_SWEEP: u32 = 40;
/// How often the log gets a line about what the sweeps removed.
const LOG_EVERY: Duration = Duration::from_secs(5);
/// The most entities remembered as GHST's own.
const OURS_MAX: usize = 256;

/// Whether a sweep is due: never run, or [SWEEP_EVERY] since the last.
pub fn sweep_due(last: Option<Instant>, now: Instant) -> bool {
    last.is_none_or(|at| now.saturating_duration_since(at) >= SWEEP_EVERY)
}

/// What a vehicle a ped sits in is, for [ped_goes].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VehicleKind {
    /// Ambient traffic: the sweep may take it.
    Ambient,
    /// Yours, GHST's, or a story vehicle.
    Kept,
}

/// Whether an ambient ped is swept. A ped sitting in an ambient vehicle is part of the traffic, so the Traffic row
/// takes it; a ped on foot is the Pedestrians row's. A ped in a vehicle that is not ambient is never swept.
pub fn ped_goes(in_vehicle: Option<VehicleKind>, traffic_off: bool, peds_off: bool) -> bool {
    match in_vehicle {
        None => peds_off,
        Some(VehicleKind::Ambient) => traffic_off,
        Some(VehicleKind::Kept) => false,
    }
}

/// Entities GHST made (spawned vehicles, the companion, swapped-in peds), as (pointer, entity id): never swept even
/// if the game files them as ambient. The id guards against a pool slot that was reused for something else.
static OURS: Mutex<Vec<(usize, u32)>> = Mutex::new(Vec::new());

pub fn mark_ours(ptr: usize, id: u32) {
    let mut ours = OURS.lock().unwrap_or_else(|e| e.into_inner());
    if ours.contains(&(ptr, id)) {
        return;
    }
    if ours.len() >= OURS_MAX {
        ours.remove(0);
    }
    ours.push((ptr, id));
}

pub fn is_ours(ptr: usize, id: u32) -> bool {
    OURS.lock()
        .unwrap_or_else(|e| e.into_inner())
        .contains(&(ptr, id))
}

/// When the last sweep ran.
static LAST_SWEEP: Mutex<Option<Instant>> = Mutex::new(None);

/// Whether a sweep is due now; if so it counts as started (a sweep that fails is not retried before the next slot).
pub fn take_sweep_slot(now: Instant) -> bool {
    let mut last = LAST_SWEEP.lock().unwrap_or_else(|e| e.into_inner());
    if sweep_due(*last, now) {
        *last = Some(now);
        true
    } else {
        false
    }
}

/// Forget the last sweep (a row was just switched: the next sweep is at once).
pub fn sweep_now() {
    *LAST_SWEEP.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// What the sweeps removed since the log last said so.
#[derive(Default)]
struct Tally {
    vehicles: u32,
    peds: u32,
    sweeps: u32,
    last_log: Option<Instant>,
}

static TALLY: Mutex<Tally> = Mutex::new(Tally {
    vehicles: 0,
    peds: 0,
    sweeps: 0,
    last_log: None,
});

/// Adds one sweep's counts; returns the log lines due (at most one per kind), at most every [LOG_EVERY] so the
/// log never floods. A sweep that removed nothing adds to the sweep count only.
pub fn note_sweep(vehicles: u32, peds: u32, now: Instant) -> Vec<String> {
    let mut t = TALLY.lock().unwrap_or_else(|e| e.into_inner());
    note_into(&mut t, vehicles, peds, now)
}

fn note_into(t: &mut Tally, vehicles: u32, peds: u32, now: Instant) -> Vec<String> {
    t.vehicles += vehicles;
    t.peds += peds;
    t.sweeps += 1;
    if t.vehicles + t.peds == 0 {
        return Vec::new();
    }
    if t.last_log
        .is_some_and(|at| now.saturating_duration_since(at) < LOG_EVERY)
    {
        return Vec::new();
    }
    let mut lines = Vec::new();
    if t.vehicles > 0 {
        lines.push(format!(
            "traffic: sweep removed {} ambient vehicles ({} sweeps, within {:.0} m)",
            t.vehicles, t.sweeps, SWEEP_RADIUS_M
        ));
    }
    if t.peds > 0 {
        lines.push(format!(
            "peds: sweep removed {} ambient people ({} sweeps, within {:.0} m)",
            t.peds, t.sweeps, SWEEP_RADIUS_M
        ));
    }
    *t = Tally {
        last_log: Some(now),
        ..Tally::default()
    };
    lines
}

/// The line for a state change of the two rows (what a row's press logs): None is off, Some is the level's name.
pub fn state_line(traffic: Option<&str>, peds: Option<&str>) -> String {
    let part = |what: &str, level: Option<&str>| match level {
        None => format!(
            "{what}: off (density 0 and the ambient range at 0 every update; ambient ones within {:.0} m removed every {} ms)",
            SWEEP_RADIUS_M,
            SWEEP_EVERY.as_millis()
        ),
        Some(l) => format!(
            "{what}: on, level {l} (density held every update unless Medium; nothing removed)"
        ),
    };
    format!("{}; {}", part("traffic", traffic), part("peds", peds))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sweep_is_due_at_once_then_every_slot() {
        let t0 = Instant::now();
        assert!(sweep_due(None, t0));
        assert!(!sweep_due(Some(t0), t0 + Duration::from_millis(399)));
        assert!(sweep_due(Some(t0), t0 + SWEEP_EVERY));
        // a clock that went backwards is not a reason to sweep
        assert!(!sweep_due(Some(t0 + Duration::from_secs(1)), t0));
    }

    #[test]
    fn traffic_takes_its_drivers_and_peds_take_the_walkers() {
        use VehicleKind::*;
        // both off: everything ambient goes
        assert!(ped_goes(None, true, true) && ped_goes(Some(Ambient), true, true));
        // traffic off only: the walkers stay, the drivers go with their cars
        assert!(!ped_goes(None, true, false));
        assert!(ped_goes(Some(Ambient), true, false));
        // peds off only: the walkers go, the drivers stay in their cars
        assert!(ped_goes(None, false, true));
        assert!(!ped_goes(Some(Ambient), false, true));
        // nothing off: nothing goes
        assert!(!ped_goes(None, false, false) && !ped_goes(Some(Ambient), false, false));
        // a kept vehicle's people are never swept
        assert!(!ped_goes(Some(Kept), true, true));
    }

    #[test]
    fn what_ghst_made_is_remembered_by_pointer_and_id() {
        mark_ours(0x1000, 7);
        assert!(is_ours(0x1000, 7));
        assert!(!is_ours(0x1000, 8), "a reused slot is not ours");
        assert!(!is_ours(0x2000, 7));
        mark_ours(0x1000, 7);
        for i in 0..(OURS_MAX as u32 + 10) {
            mark_ours(0x10_0000 + i as usize * 8, i);
        }
        let n = OURS.lock().unwrap().len();
        assert!(n <= OURS_MAX, "the list is bounded: {n}");
    }

    #[test]
    fn the_log_gets_a_line_at_most_every_five_seconds() {
        let t0 = Instant::now();
        let mut t = Tally::default();
        assert!(
            note_into(&mut t, 0, 0, t0).is_empty(),
            "nothing removed, nothing said"
        );
        let first = note_into(&mut t, 3, 2, t0);
        assert_eq!(first.len(), 2);
        assert!(first[0].starts_with("traffic:") && first[1].starts_with("peds:"));
        // within the window: counted, not logged
        for ms in [400, 800, 1200] {
            assert!(note_into(&mut t, 1, 1, t0 + Duration::from_millis(ms)).is_empty());
        }
        let later = note_into(&mut t, 1, 0, t0 + Duration::from_secs(5));
        assert_eq!(
            later.len(),
            2,
            "the held-back sweeps and this one: {later:?}"
        );
        assert!(later[0].contains("4 ambient vehicles") && later[1].contains("3 ambient people"));
        assert!(note_into(&mut t, 0, 0, t0 + Duration::from_secs(6)).is_empty());
    }

    #[test]
    fn the_state_line_names_both_rows() {
        let off = state_line(None, Some("High"));
        assert!(
            off.contains("traffic: off") && off.contains("peds: on, level High"),
            "{off}"
        );
        let on = state_line(Some("Medium"), None);
        assert!(
            on.contains("traffic: on, level Medium") && on.contains("peds: off"),
            "{on}"
        );
    }
}
