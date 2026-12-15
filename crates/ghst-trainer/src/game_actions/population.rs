//! Traffic and Pedestrians off: what keeps the streets empty for as long as a row is off.
//!
//! v0.5.6 held the density at 0, shrank the range ambient cars are made in, and every 400 ms removed the ambient cars
//! and people within 100 m. Method: Kerosene (MIT, ACDevkit/Kerosene src/world.cpp "Density None", from akarakalp's
//! pull request #111), re-written in Rust against this project's own engine sites; no C++ copied.
//!
//! v0.5.8 (the drift freeze): v0.5.6 deleted with the engine's raw delete functions (the ones the one-shot Clear area
//! uses), several times a second, right beside a car going sideways at speed. Under LARP the ped's vehicle info does
//! not read, so a driver sitting in a moving car looked like a ped on foot and was deleted out from under the car. Now:
//! - deletion goes through the script natives, as Kerosene's sweep does (SET_ENTITY_AS_MISSION_ENTITY, then
//!   DELETE_PED / DELETE_VEHICLE; Kerosene src/game.cpp deleteEntity, MIT), each checked with DOES_ENTITY_EXIST;
//! - a vehicle's people go first (GET_PED_IN_VEHICLE_SEAT), and a vehicle whose people could not all be removed, or
//!   that is attached or towed, stays; a ped in or getting into a vehicle is never removed on its own;
//! - nothing within [KEEP_NEAR_M] of you is touched (what you are about to hit, or are hitting, stays);
//! - nothing is removed in the first [MIN_AGE] after a sweep first saw it (still being made or streamed in);
//! - a sweep runs once a second (Kerosene's rate), removes at most [MAX_VEHICLES_PER_SWEEP] vehicles and
//!   [MAX_PEDS_PER_SWEEP] people, and stops when it has used [SWEEP_BUDGET] of the frame.
//!
//! This file holds what needs no game: when a sweep is due, which entity is old enough, the list of what GHST made
//! (never swept), the per-pass budget, and the rate-limited log lines. The sweep is viper_port's sweep_population.

use std::sync::Mutex;
use std::time::{Duration, Instant};

/// How far from the player a sweep reaches, in metres (Kerosene sweeps 100 m).
pub const SWEEP_RADIUS_M: f32 = 100.0;
/// Nothing this close to you (or to your vehicle) is removed: whatever you are touching or about to hit stays.
pub const KEEP_NEAR_M: f32 = 15.0;
/// How long between two sweeps while a row is off (Kerosene: one second).
pub const SWEEP_EVERY: Duration = Duration::from_millis(1000);
/// How long after a sweep first saw an entity it may be removed (one still being made or streamed in is left).
pub const MIN_AGE: Duration = Duration::from_millis(1500);
/// The most one sweep removes of each kind, so a crowd is taken down over a few sweeps instead of in one hitch.
pub const MAX_VEHICLES_PER_SWEEP: u32 = 6;
pub const MAX_PEDS_PER_SWEEP: u32 = 10;
/// The most ambient candidates one sweep looks at closely (each costs a few native calls).
pub const MAX_CHECKED_PER_SWEEP: u32 = 32;
/// The most of a frame one sweep may use; past it the sweep stops and the rest waits for the next.
pub const SWEEP_BUDGET: Duration = Duration::from_millis(3);
/// The seats a vehicle's people are looked for in (-1 is the driver).
pub const SEATS: std::ops::RangeInclusive<i32> = -1..=6;
/// How often the log gets a line about what the sweeps removed.
const LOG_EVERY: Duration = Duration::from_secs(5);
/// The most entities remembered as GHST's own.
const OURS_MAX: usize = 256;
/// The most entities whose first sighting is remembered.
const SEEN_MAX: usize = 1024;

// The caps stay small, and each kind's candidates (half of MAX_CHECKED_PER_SWEEP) cover its cap.
const _: () = assert!(MAX_VEHICLES_PER_SWEEP <= 8 && MAX_PEDS_PER_SWEEP <= 12);
const _: () = assert!(
    MAX_CHECKED_PER_SWEEP / 2 >= MAX_VEHICLES_PER_SWEEP
        && MAX_CHECKED_PER_SWEEP / 2 >= MAX_PEDS_PER_SWEEP
);

/// Whether a sweep is due: never run, or [SWEEP_EVERY] since the last.
pub fn sweep_due(last: Option<Instant>, now: Instant) -> bool {
    last.is_none_or(|at| now.saturating_duration_since(at) >= SWEEP_EVERY)
}

/// Whether the sweep's time for this frame is used up.
pub fn over_budget(started: Instant, now: Instant) -> bool {
    now.saturating_duration_since(started) >= SWEEP_BUDGET
}

/// Whether a place is in the sweep's ring: within [SWEEP_RADIUS_M] of you but farther than [KEEP_NEAR_M].
pub fn in_ring(you: [f32; 3], at: [f32; 3]) -> bool {
    let d2 = (0..3).map(|i| (at[i] - you[i]).powi(2)).sum::<f32>();
    d2.is_finite() && d2 <= SWEEP_RADIUS_M * SWEEP_RADIUS_M && d2 > KEEP_NEAR_M * KEEP_NEAR_M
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

/// When sweeps first saw each ambient candidate, as ((pointer, entity id), first seen, last seen).
#[derive(Default)]
struct Seen(Vec<((usize, u32), Instant, Instant)>);

impl Seen {
    /// Notes the key as seen now; whether it was first seen at least [MIN_AGE] ago.
    fn old_enough(&mut self, key: (usize, u32), now: Instant) -> bool {
        if let Some(e) = self.0.iter_mut().find(|e| e.0 == key) {
            e.2 = now;
            return now.saturating_duration_since(e.1) >= MIN_AGE;
        }
        if self.0.len() >= SEEN_MAX {
            // the one seen longest ago goes
            if let Some(i) = (0..self.0.len()).min_by_key(|&i| self.0[i].2) {
                self.0.swap_remove(i);
            }
        }
        self.0.push((key, now, now));
        false
    }

    /// Forgets what no sweep saw for a while (gone, or out of reach), so a reused slot starts fresh.
    fn prune(&mut self, now: Instant) {
        self.0
            .retain(|e| now.saturating_duration_since(e.2) < SWEEP_EVERY * 3);
    }
}

static SEEN: Mutex<Seen> = Mutex::new(Seen(Vec::new()));

/// Whether the entity at (pointer, id) was first seen by a sweep at least [MIN_AGE] ago (and notes it as seen now).
pub fn old_enough(ptr: usize, id: u32, now: Instant) -> bool {
    SEEN.lock()
        .unwrap_or_else(|e| e.into_inner())
        .old_enough((ptr, id), now)
}

/// Called once a sweep: forgets the entities no sweep saw for a while.
pub fn prune_seen(now: Instant) {
    SEEN.lock().unwrap_or_else(|e| e.into_inner()).prune(now);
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

/// What one sweep did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Swept {
    pub vehicles: u32,
    pub peds: u32,
    /// Vehicles left because a person in them could not be removed, or they were attached or towed.
    pub kept: u32,
    /// The sweep stopped at [SWEEP_BUDGET].
    pub out_of_time: bool,
}

/// What the sweeps removed since the log last said so.
#[derive(Default)]
struct Tally {
    vehicles: u32,
    peds: u32,
    kept: u32,
    short: u32,
    sweeps: u32,
    last_log: Option<Instant>,
}

static TALLY: Mutex<Tally> = Mutex::new(Tally {
    vehicles: 0,
    peds: 0,
    kept: 0,
    short: 0,
    sweeps: 0,
    last_log: None,
});

/// Adds one sweep's counts; returns the log lines due (at most one per kind), at most every [LOG_EVERY] so the
/// log never floods. A sweep that removed nothing adds to the sweep count only.
pub fn note_sweep(s: Swept, now: Instant) -> Vec<String> {
    let mut t = TALLY.lock().unwrap_or_else(|e| e.into_inner());
    note_into(&mut t, s, now)
}

fn note_into(t: &mut Tally, s: Swept, now: Instant) -> Vec<String> {
    t.vehicles += s.vehicles;
    t.peds += s.peds;
    t.kept += s.kept;
    t.short += u32::from(s.out_of_time);
    t.sweeps += 1;
    if t.vehicles + t.peds + t.kept == 0 {
        return Vec::new();
    }
    if t.last_log
        .is_some_and(|at| now.saturating_duration_since(at) < LOG_EVERY)
    {
        return Vec::new();
    }
    let mut lines = Vec::new();
    if t.vehicles > 0 || t.kept > 0 {
        lines.push(format!(
            "traffic: sweep removed {} ambient vehicles, left {} (people inside, attached or towed) ({} sweeps, {:.0}-{:.0} m, {} cut short)",
            t.vehicles, t.kept, t.sweeps, KEEP_NEAR_M, SWEEP_RADIUS_M, t.short
        ));
    }
    if t.peds > 0 {
        lines.push(format!(
            "peds: sweep removed {} ambient people ({} sweeps, {:.0}-{:.0} m)",
            t.peds, t.sweeps, KEEP_NEAR_M, SWEEP_RADIUS_M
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
            "{what}: off (density 0 and the ambient range at 0 every update; ambient ones {:.0}-{:.0} m away removed every {} ms, at most {} vehicles and {} people a time)",
            KEEP_NEAR_M,
            SWEEP_RADIUS_M,
            SWEEP_EVERY.as_millis(),
            MAX_VEHICLES_PER_SWEEP,
            MAX_PEDS_PER_SWEEP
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
    fn a_sweep_is_due_at_once_then_every_second() {
        let t0 = Instant::now();
        assert!(sweep_due(None, t0));
        assert!(!sweep_due(Some(t0), t0 + Duration::from_millis(999)));
        assert!(sweep_due(Some(t0), t0 + SWEEP_EVERY));
        // a clock that went backwards is not a reason to sweep
        assert!(!sweep_due(Some(t0 + Duration::from_secs(1)), t0));
    }

    #[test]
    fn the_budget_is_a_few_milliseconds() {
        let t0 = Instant::now();
        assert!(!over_budget(t0, t0 + Duration::from_millis(2)));
        assert!(over_budget(t0, t0 + SWEEP_BUDGET));
        assert!(
            !over_budget(t0 + Duration::from_secs(1), t0),
            "a clock that went backwards"
        );
        assert_eq!(SEATS.clone().count(), 8, "driver and seven passenger seats");
    }

    #[test]
    fn only_the_ring_between_keep_near_and_the_radius_is_swept() {
        let you = [10.0, 20.0, 5.0];
        assert!(!in_ring(you, you), "you");
        assert!(
            !in_ring(you, [10.0 + KEEP_NEAR_M - 0.5, 20.0, 5.0]),
            "right beside you"
        );
        assert!(in_ring(you, [10.0 + KEEP_NEAR_M + 0.5, 20.0, 5.0]));
        assert!(in_ring(you, [10.0, 20.0 + 99.0, 5.0]));
        assert!(!in_ring(you, [10.0, 20.0 + 101.0, 5.0]), "out of reach");
        assert!(
            !in_ring(you, [f32::NAN, 0.0, 0.0]),
            "a position that did not read"
        );
    }

    #[test]
    fn nothing_is_removed_before_a_sweep_saw_it_for_min_age() {
        let mut s = Seen::default();
        let t0 = Instant::now();
        assert!(!s.old_enough((0x10, 1), t0), "first sighting");
        assert!(!s.old_enough((0x10, 1), t0 + Duration::from_millis(1000)));
        assert!(s.old_enough((0x10, 1), t0 + MIN_AGE));
        // a reused slot (other id) starts fresh
        assert!(!s.old_enough((0x10, 2), t0 + MIN_AGE));
        // not seen for a while: forgotten, so it starts fresh too
        s.prune(t0 + MIN_AGE + SWEEP_EVERY * 4);
        assert!(!s.old_enough((0x10, 1), t0 + MIN_AGE + SWEEP_EVERY * 4));
        for i in 0..(SEEN_MAX + 10) {
            s.old_enough((0x1000 + i * 8, 0), t0);
        }
        assert!(s.0.len() <= SEEN_MAX, "bounded: {}", s.0.len());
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
        let s = |vehicles, peds| Swept {
            vehicles,
            peds,
            ..Swept::default()
        };
        assert!(
            note_into(&mut t, s(0, 0), t0).is_empty(),
            "nothing removed, nothing said"
        );
        let first = note_into(&mut t, s(3, 2), t0);
        assert_eq!(first.len(), 2);
        assert!(first[0].starts_with("traffic:") && first[1].starts_with("peds:"));
        // within the window: counted, not logged
        for ms in [1000, 2000, 3000] {
            assert!(note_into(&mut t, s(1, 1), t0 + Duration::from_millis(ms)).is_empty());
        }
        let later = note_into(
            &mut t,
            Swept {
                vehicles: 1,
                kept: 2,
                out_of_time: true,
                ..Swept::default()
            },
            t0 + Duration::from_secs(5),
        );
        assert_eq!(
            later.len(),
            2,
            "the held-back sweeps and this one: {later:?}"
        );
        assert!(
            later[0].contains("4 ambient vehicles, left 2") && later[0].contains("1 cut short"),
            "{later:?}"
        );
        assert!(later[1].contains("3 ambient people"));
        assert!(note_into(&mut t, s(0, 0), t0 + Duration::from_secs(6)).is_empty());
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
