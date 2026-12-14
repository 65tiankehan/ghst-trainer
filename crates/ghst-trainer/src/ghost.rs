//! Settings > Ghost preview (v0.5.3, acedeeno): while a spawn-list row is highlighted, a see-through, frozen,
//! collision-free, invincible copy of that vehicle stands a few metres in front of the player. It never spins. At most
//! one exists; it is switched after [DEBOUNCE] when the highlight changes and removed the moment the player leaves the
//! list, closes the menu, gets in a vehicle, dies, loads (a fade, a cutscene or a new player ped), spawns the real one,
//! or turns the setting off.
//!
//! This file is the pure lifecycle ([Machine]); the game calls are in `game_actions/ghost.rs`. What v0.5.0's spinning
//! preview got wrong, and what is different here:
//! - It used the game's vehicle cheat, which loads the model synchronously on the game's thread (a stall per
//!   highlight) and removes the previous cheat vehicle (the car you had just spawned). The ghost is created directly
//!   from a loaded model (VIper's population-style creation), so the cheat's slot and your car are never touched.
//! - It polled the HAS_MODEL_LOADED native every update. The ghost asks once (REQUEST_MODEL) and reads the engine's
//!   loaded flag, waiting at most [MODEL_WAIT]; nothing blocks an update.
//! - It set the heading and froze the entity every update. The ghost is placed once and re-frozen every
//!   [HOLD_EVERY] updates, and the game side does nothing at all while no vehicle row is highlighted.
//! - It spawned in front of a moving player. The ghost waits until the player is (nearly) standing still.
//! - It could leave a late vehicle behind. Every exit path here ends in [Step::Delete] or [Step::GiveUp], and the
//!   game side deletes only a pointer still live in the vehicle pool with the ghost's model.

use std::time::Duration;

/// How long a highlighted row must stay highlighted before its ghost is asked for.
pub const DEBOUNCE: Duration = Duration::from_millis(300);
/// How long a requested model is waited for before the ghost is given up (nothing is created then).
pub const MODEL_WAIT: Duration = Duration::from_secs(5);
/// Above this speed (m/s) no ghost is created (it is re-placed in front once it exists).
pub const STILL_SPEED: f32 = 1.5;
/// Updates between re-applying freeze, collision off and the alpha to a shown ghost.
pub const HOLD_EVERY: u64 = 20;
/// The ghost's alpha (0-255): see-through.
pub const ALPHA: u8 = 110;

/// The game's situation this update.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct World {
    /// Settings > Ghost preview.
    pub enabled: bool,
    /// The highlighted spawn row's model key, while the menu is open on a spawn list.
    pub row: Option<u64>,
    pub in_vehicle: bool,
    pub dead: bool,
    /// A fade, a cutscene, or another player ped than the ghost was made for (a load or a switch).
    pub loading: bool,
    /// A real spawn is being made (its model hold or its watch): no ghost meanwhile.
    pub spawning: bool,
    /// The player moves faster than [STILL_SPEED].
    pub moving: bool,
}

/// What the machine wants done this update.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Nothing,
    /// Ask the game for the model (REQUEST_MODEL, once).
    Request(u64),
    /// The model is loaded and the player stands still: create the ghost now.
    Create(u64),
    /// Delete the ghost and release its model.
    Delete {
        key: u64,
        why: &'static str,
    },
    /// Nothing was created: release the model.
    GiveUp {
        key: u64,
        why: &'static str,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Settling { key: u64, since: Duration },
    Loading { key: u64, since: Duration },
    Shown { key: u64 },
}

/// The ghost's lifecycle. One update ([Machine::update]) gives one [Step].
#[derive(Debug)]
pub struct Machine {
    phase: Phase,
    /// The highlighted row last seen, and since when (the debounce counts from the highlight, not from a delete).
    seen: Option<(Option<u64>, Duration)>,
    /// A ghost that could not be made or was lost: not tried again until another row is highlighted.
    failed: Option<u64>,
}

impl Default for Machine {
    fn default() -> Machine {
        Machine {
            phase: Phase::Idle,
            seen: None,
            failed: None,
        }
    }
}

impl Machine {
    /// The model being loaded or shown.
    pub fn key(&self) -> Option<u64> {
        match self.phase {
            Phase::Loading { key, .. } | Phase::Shown { key } => Some(key),
            _ => None,
        }
    }

    /// The model of the ghost shown now.
    pub fn shown(&self) -> Option<u64> {
        match self.phase {
            Phase::Shown { key } => Some(key),
            _ => None,
        }
    }

    /// Nothing loaded, created or waited for: the game side may skip the update.
    pub fn idle(&self) -> bool {
        self.phase == Phase::Idle
    }

    /// Why the ghost may not be there now, if so; `None` when `world` wants the ghost of `world.row`.
    fn unwanted(world: &World) -> Option<&'static str> {
        if !world.enabled {
            Some("Ghost preview is off")
        } else if world.row.is_none() {
            Some("you left the list or closed the menu")
        } else if world.in_vehicle {
            Some("you are in a vehicle")
        } else if world.dead {
            Some("you died")
        } else if world.loading {
            Some("a load, fade, cutscene or character switch")
        } else if world.spawning {
            Some("you are spawning a vehicle")
        } else {
            None
        }
    }

    /// One update. `loaded`: whether the loading model is in memory now. If the game side cannot make the ghost a
    /// [Step::Create] asked for, it calls [Machine::lost].
    pub fn update(&mut self, now: Duration, world: World, loaded: bool) -> Step {
        let why = Self::unwanted(&world);
        let wanted = if why.is_none() { world.row } else { None };
        if self.seen.map(|(r, _)| r) != Some(world.row) {
            self.seen = Some((world.row, now));
            if self.failed != world.row {
                self.failed = None;
            }
        }
        let since = self.seen.map_or(now, |(_, t)| t);
        match self.phase {
            Phase::Idle | Phase::Settling { .. } => {
                let Some(k) = wanted.filter(|k| self.failed != Some(*k)) else {
                    self.phase = Phase::Idle;
                    return Step::Nothing;
                };
                if now.saturating_sub(since) < DEBOUNCE {
                    self.phase = Phase::Settling { key: k, since };
                    return Step::Nothing;
                }
                self.phase = Phase::Loading { key: k, since: now };
                Step::Request(k)
            }
            Phase::Loading { key, since } => {
                if wanted != Some(key) {
                    self.phase = Phase::Idle;
                    return Step::GiveUp {
                        key,
                        why: why.unwrap_or("the highlight changed"),
                    };
                }
                if loaded && !world.moving {
                    self.phase = Phase::Shown { key };
                    return Step::Create(key);
                }
                if !loaded && now.saturating_sub(since) >= MODEL_WAIT {
                    self.phase = Phase::Idle;
                    self.failed = Some(key);
                    return Step::GiveUp {
                        key,
                        why: "the model did not load in 5 s",
                    };
                }
                Step::Nothing
            }
            Phase::Shown { key } => {
                if wanted != Some(key) {
                    self.phase = Phase::Idle;
                    return Step::Delete {
                        key,
                        why: why.unwrap_or("the highlight changed"),
                    };
                }
                Step::Nothing
            }
        }
    }

    /// The game side could not create the ghost (or lost it): nothing exists any more.
    pub fn lost(&mut self) {
        if let Phase::Shown { key } = self.phase {
            self.phase = Phase::Idle;
            self.failed = Some(key);
        }
    }

    /// The real vehicle is being spawned: what has to go now. The highlighted row gets no ghost again until another
    /// row is highlighted (else a ghost would stand on top of the car just spawned in front of you).
    pub fn stop(&mut self, why: &'static str) -> Step {
        let step = match self.phase {
            Phase::Shown { key } => Step::Delete { key, why },
            Phase::Loading { key, .. } => Step::GiveUp { key, why },
            _ => Step::Nothing,
        };
        self.phase = Phase::Idle;
        self.failed = self.seen.and_then(|(row, _)| row);
        step
    }
}

/// Metres in front of the player for a ghost of this class (bigger vehicles further out, so it never overlaps you).
pub fn distance(class: leonida_menu::classes::Class) -> f32 {
    use leonida_menu::classes::Class;
    match class {
        Class::Land => 6.0,
        Class::Boat => 9.0,
        Class::Aircraft { .. } => 14.0,
    }
}

/// A shown ghost is put in front of the player again once the player is this far (m) from where it was placed.
pub const REPLACE_AFTER: f32 = 4.0;

#[cfg(test)]
mod tests {
    use super::*;

    const ON: World = World {
        enabled: true,
        row: Some(1),
        in_vehicle: false,
        dead: false,
        loading: false,
        spawning: false,
        moving: false,
    };

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn row(key: u64) -> World {
        World {
            row: Some(key),
            ..ON
        }
    }

    /// A ghost of `key` shown by 500 ms.
    fn shown(m: &mut Machine, key: u64) {
        assert_eq!(m.update(ms(0), row(key), false), Step::Nothing);
        assert_eq!(m.update(ms(300), row(key), false), Step::Request(key));
        assert_eq!(m.update(ms(350), row(key), false), Step::Nothing);
        assert_eq!(m.update(ms(400), row(key), true), Step::Create(key));
        assert_eq!(m.update(ms(500), row(key), true), Step::Nothing);
        assert_eq!(m.shown(), Some(key));
    }

    #[test]
    fn create_waits_for_the_debounce_then_the_model_then_creates_once() {
        let mut m = Machine::default();
        assert!(m.idle());
        shown(&mut m, 1);
        // Shown: nothing more is asked while the row stays.
        for t in (600..3000).step_by(100) {
            assert_eq!(m.update(ms(t), row(1), true), Step::Nothing);
        }
    }

    #[test]
    fn scrolling_fast_only_asks_for_the_row_it_stops_on() {
        let mut m = Machine::default();
        for (t, k) in [(0, 1), (100, 2), (200, 3), (290, 4)] {
            assert_eq!(m.update(ms(t), row(k), false), Step::Nothing);
        }
        assert_eq!(
            m.update(ms(500), row(4), false),
            Step::Nothing,
            "4 is highlighted for 210 ms only"
        );
        assert_eq!(m.update(ms(590), row(4), false), Step::Request(4));
    }

    #[test]
    fn switch_deletes_the_old_ghost_before_the_next_one_is_asked_for() {
        let mut m = Machine::default();
        shown(&mut m, 1);
        assert_eq!(
            m.update(ms(900), row(2), false),
            Step::Delete {
                key: 1,
                why: "the highlight changed"
            }
        );
        assert_eq!(m.shown(), None, "never two at once");
        assert_eq!(m.update(ms(1000), row(2), false), Step::Nothing);
        assert_eq!(m.update(ms(1200), row(2), false), Step::Request(2));
        assert_eq!(m.update(ms(1250), row(2), true), Step::Create(2));
        assert_eq!(m.shown(), Some(2));
    }

    #[test]
    fn every_exit_path_deletes_a_shown_ghost() {
        let cases = [
            (
                World {
                    enabled: false,
                    ..ON
                },
                "Ghost preview is off",
            ),
            (
                World { row: None, ..ON },
                "you left the list or closed the menu",
            ),
            (
                World {
                    in_vehicle: true,
                    ..ON
                },
                "you are in a vehicle",
            ),
            (World { dead: true, ..ON }, "you died"),
            (
                World {
                    loading: true,
                    ..ON
                },
                "a load, fade, cutscene or character switch",
            ),
            (
                World {
                    spawning: true,
                    ..ON
                },
                "you are spawning a vehicle",
            ),
        ];
        for (world, why) in cases {
            let mut m = Machine::default();
            shown(&mut m, 1);
            assert_eq!(
                m.update(ms(800), world, true),
                Step::Delete { key: 1, why },
                "{why}"
            );
            assert!(m.idle(), "{why}");
            // And it stays gone while the reason holds.
            assert_eq!(m.update(ms(5000), world, true), Step::Nothing, "{why}");
        }
    }

    #[test]
    fn every_exit_path_while_loading_releases_the_model_and_creates_nothing() {
        let cases = [
            World {
                enabled: false,
                ..ON
            },
            World { row: None, ..ON },
            World { row: Some(9), ..ON },
            World {
                in_vehicle: true,
                ..ON
            },
            World { dead: true, ..ON },
            World {
                loading: true,
                ..ON
            },
            World {
                spawning: true,
                ..ON
            },
        ];
        for world in cases {
            let mut m = Machine::default();
            m.update(ms(0), row(1), false);
            assert_eq!(m.update(ms(300), row(1), false), Step::Request(1));
            assert!(
                matches!(m.update(ms(400), world, true), Step::GiveUp { key: 1, .. }),
                "{world:?}"
            );
            assert!(m.idle());
        }
    }

    #[test]
    fn a_model_that_never_loads_is_given_up_after_the_cap() {
        let mut m = Machine::default();
        m.update(ms(0), row(7), false);
        assert_eq!(m.update(ms(300), row(7), false), Step::Request(7));
        assert_eq!(m.update(ms(5200), row(7), false), Step::Nothing);
        assert_eq!(
            m.update(ms(5300), row(7), false),
            Step::GiveUp {
                key: 7,
                why: "the model did not load in 5 s"
            }
        );
        assert!(m.idle());
    }

    #[test]
    fn no_ghost_is_created_in_front_of_a_moving_player() {
        let mut m = Machine::default();
        let moving = World { moving: true, ..ON };
        m.update(ms(0), moving, false);
        assert_eq!(m.update(ms(300), moving, false), Step::Request(1));
        for t in (400..4000).step_by(100) {
            assert_eq!(
                m.update(ms(t), moving, true),
                Step::Nothing,
                "loaded, but you move"
            );
        }
        assert_eq!(m.update(ms(4100), ON, true), Step::Create(1));
    }

    #[test]
    fn nothing_starts_while_any_reason_holds() {
        for world in [
            World {
                enabled: false,
                ..ON
            },
            World { row: None, ..ON },
            World {
                in_vehicle: true,
                ..ON
            },
            World { dead: true, ..ON },
            World {
                loading: true,
                ..ON
            },
            World {
                spawning: true,
                ..ON
            },
        ] {
            let mut m = Machine::default();
            for t in (0..3000).step_by(100) {
                assert_eq!(m.update(ms(t), world, true), Step::Nothing, "{world:?}");
            }
            assert!(m.idle());
        }
    }

    #[test]
    fn stop_cleans_up_from_every_phase_and_a_lost_ghost_is_forgotten() {
        let mut m = Machine::default();
        shown(&mut m, 3);
        assert_eq!(
            m.stop("you spawned it"),
            Step::Delete {
                key: 3,
                why: "you spawned it"
            }
        );
        assert!(m.idle());
        assert_eq!(m.stop("again"), Step::Nothing, "nothing twice");
        // The spawned row gets no ghost on top of the real car, even after the spawn is done...
        for t in (600..3000).step_by(100) {
            assert_eq!(m.update(ms(t), row(3), true), Step::Nothing);
        }
        // ...the next row does.
        m.update(ms(3000), row(4), false);
        assert_eq!(m.stop("x"), Step::Nothing, "settling: nothing asked yet");
        m.update(ms(3100), row(5), false);
        assert_eq!(m.update(ms(3400), row(5), false), Step::Request(5));
        assert_eq!(
            m.stop("you spawned it"),
            Step::GiveUp {
                key: 5,
                why: "you spawned it"
            }
        );
        let mut m = Machine::default();
        shown(&mut m, 5);
        m.lost();
        assert!(m.idle());
        // A ghost that could not be kept is not tried again on the same row (no create loop every update)...
        for t in (600..3000).step_by(100) {
            assert_eq!(m.update(ms(t), row(5), true), Step::Nothing);
        }
        // ...only after another row, and back.
        m.update(ms(3000), row(6), true);
        m.update(ms(3100), row(5), true);
        assert_eq!(m.update(ms(3400), row(5), true), Step::Request(5));
    }

    #[test]
    fn bigger_vehicles_stand_further_out() {
        use leonida_menu::classes::Class;
        assert!(distance(Class::Land) < distance(Class::Boat));
        assert!(distance(Class::Boat) < distance(Class::Aircraft { floats: false }));
    }
}
