//! v0.5.4's rows, the menu side: the BuckMe presets, the Customize page's part tables (as choice labels), the ring
//! the "Spawn all my cars around me" row lays cars out in, and how that row batches its spawns. Everything here is
//! plain data and arithmetic, so it is unit-tested off the game; the game side is `ghst-trainer`'s `game_actions::kit`.

use crate::parts_data::{
    BRAKES, ENGINE, NEON_KITS, PAINT_1, PAINT_2, PAINT_3, SUSPENSION, TINTS, TRANSMISSION, WHEELS,
};

/// Player > Money > BuckMe: (row id, label, dollars). Each is one press, paid by the game's own deposit.
pub const BUCKME_PRESETS: [(&str, &str, i64); 4] = [
    ("bank.add.10000", "+$10,000 to BuckMe", 10_000),
    ("bank.add.100000", "+$100,000 to BuckMe", 100_000),
    ("bank.add.1000000", "+$1,000,000 to BuckMe", 1_000_000),
    ("bank.add.10000000", "+$10,000,000 to BuckMe", 10_000_000),
];

/// The dollars of a BuckMe row, if `id` is one.
pub fn buckme_amount(id: &str) -> Option<i64> {
    BUCKME_PRESETS
        .iter()
        .find(|(row, _, _)| *row == id)
        .map(|&(_, _, dollars)| dollars)
}

/// The labels of a part table, for a choice row.
pub const fn labels<const N: usize>(table: &[(&'static str, u32); N]) -> [&'static str; N] {
    let mut out = [""; N];
    let mut i = 0;
    while i < N {
        out[i] = table[i].0;
        i += 1;
    }
    out
}

pub const PAINT_1_LABELS: [&str; PAINT_1.len()] = labels(&PAINT_1);
pub const PAINT_2_LABELS: [&str; PAINT_2.len()] = labels(&PAINT_2);
pub const PAINT_3_LABELS: [&str; PAINT_3.len()] = labels(&PAINT_3);
pub const TINT_LABELS: [&str; TINTS.len()] = labels(&TINTS);
pub const NEON_LABELS: [&str; NEON_KITS.len()] = labels(&NEON_KITS);
pub const WHEEL_LABELS: [&str; WHEELS.len()] = labels(&WHEELS);
pub const ENGINE_LABELS: [&str; ENGINE.len()] = labels(&ENGINE);
pub const TRANSMISSION_LABELS: [&str; TRANSMISSION.len()] = labels(&TRANSMISSION);
pub const BRAKE_LABELS: [&str; BRAKES.len()] = labels(&BRAKES);
pub const SUSPENSION_LABELS: [&str; SUSPENSION.len()] = labels(&SUSPENSION);

/// A Customize choice row: its id and the part ids its choices stand for.
pub const PART_CHOICES: [(&str, &[(&str, u32)]); 10] = [
    ("custom.primary", &PAINT_1),
    ("custom.secondary", &PAINT_2),
    ("custom.paint3", &PAINT_3),
    ("custom.tint", &TINTS),
    ("custom.neon_colour", &NEON_KITS),
    ("custom.wheels", &WHEELS),
    ("custom.engine", &ENGINE),
    ("custom.transmission", &TRANSMISSION),
    ("custom.brakes", &BRAKES),
    ("custom.suspension", &SUSPENSION),
];

/// The part a Customize choice row puts on for choice `index`.
pub fn part_of_choice(id: &str, index: usize) -> Option<u32> {
    let (_, table) = PART_CHOICES.iter().find(|(row, _)| *row == id)?;
    table.get(index).map(|&(_, part)| part)
}

/// The prefix of a rim row's id; the rest is the part id in hex.
pub const RIM_PREFIX: &str = "rim.";

/// The part id of a rim row.
pub fn rim_part(id: &str) -> Option<u32> {
    let hex = id.strip_prefix(RIM_PREFIX)?;
    (hex.len() == 8).then(|| u32::from_str_radix(hex, 16).ok())?
}

/// At most this many cars are brought around you at once.
pub const RING_CAP: usize = 40;
/// Cars spawned in one batch (one frame), each a different model so each new car is told apart by its model.
pub const RING_BATCH: usize = 3;
/// The smallest ring: a car's length and a gap clear of you.
pub const RING_MIN_RADIUS: f32 = 8.0;
/// Room along the ring per car (a long car plus a door's width).
pub const RING_SPACING: f32 = 6.5;

/// The ring's radius for `count` cars: enough room per car along it, never closer than [`RING_MIN_RADIUS`].
pub fn ring_radius(count: usize) -> f32 {
    (count as f32 * RING_SPACING / std::f32::consts::TAU).max(RING_MIN_RADIUS)
}

/// The places of `count` cars (at most [`RING_CAP`]) on a ring around `centre` (x, y): each place and the heading
/// (degrees, the game's: 0 is north, counter-clockwise) that points the car's nose at the centre. The first car is
/// straight ahead of `facing` (degrees).
pub fn ring_places(centre: [f32; 2], facing: f32, count: usize) -> Vec<([f32; 2], f32)> {
    let n = count.min(RING_CAP);
    let r = ring_radius(n);
    (0..n)
        .map(|i| {
            // The game's heading h points along (-sin h, cos h).
            let h = (facing + 360.0 * i as f32 / n as f32).to_radians();
            let (dx, dy) = (-h.sin(), h.cos());
            let at = [centre[0] + dx * r, centre[1] + dy * r];
            // Nose to the centre: the heading of (-dx, -dy) is h + 180.
            let heading = (facing + 360.0 * i as f32 / n as f32 + 180.0).rem_euclid(360.0);
            (at, heading)
        })
        .collect()
}

/// The order cars are spawned in: batches of at most [`RING_BATCH`], no model twice in a batch, every car once, in
/// the order given as far as that allows. Indices into `models`.
pub fn ring_batches(models: &[u64]) -> Vec<Vec<usize>> {
    let mut left: Vec<usize> = (0..models.len().min(RING_CAP)).collect();
    let mut out = Vec::new();
    while !left.is_empty() {
        let mut batch: Vec<usize> = Vec::new();
        left.retain(|&i| {
            let fits = batch.len() < RING_BATCH && batch.iter().all(|&j| models[j] != models[i]);
            if fits {
                batch.push(i);
            }
            !fits
        });
        out.push(batch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts_data::{MAX_PERFORMANCE, RIMS};

    #[test]
    fn buckme_presets_are_one_press_amounts_without_a_limit_step() {
        let amounts: Vec<i64> = BUCKME_PRESETS.iter().map(|p| p.2).collect();
        assert_eq!(amounts, [10_000, 100_000, 1_000_000, 10_000_000]);
        assert_eq!(buckme_amount("bank.add.1000000"), Some(1_000_000));
        assert_eq!(buckme_amount("money.add.10000"), None);
        // Each fits the game's 32-bit amount (Octane passes an int).
        assert!(amounts.iter().all(|&a| a > 0 && a <= i64::from(i32::MAX)));
    }

    #[test]
    fn the_part_tables_are_the_sources_sizes_and_ids_are_unique() {
        assert_eq!(
            [PAINT_1.len(), PAINT_2.len(), PAINT_3.len(), TINTS.len(), NEON_KITS.len(), WHEELS.len(), RIMS.len()],
            [11, 11, 11, 20, 4, 14, 475]
        );
        assert_eq!([ENGINE.len(), TRANSMISSION.len(), BRAKES.len(), SUSPENSION.len()], [44, 3, 8, 60]);
        let mut all: Vec<u32> = PART_CHOICES.iter().flat_map(|(_, t)| t.iter().map(|p| p.1)).collect();
        all.extend(RIMS.iter().map(|p| p.1));
        let n = all.len();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), n, "a part id is in two tables");
        assert!(MAX_PERFORMANCE.iter().all(|p| ENGINE.iter().chain(TRANSMISSION.iter()).any(|e| e.1 == *p)));
        assert_eq!(TINT_LABELS[10], "Limo Tint");
        assert_eq!(NEON_LABELS, ["Blue", "White", "Hot Pink", "Green"]);
    }

    #[test]
    fn choices_and_rims_map_to_their_parts() {
        assert_eq!(part_of_choice("custom.primary", 0), Some(PAINT_1[0].1));
        assert_eq!(part_of_choice("custom.neon_colour", 3), Some(NEON_KITS[3].1));
        assert_eq!(part_of_choice("custom.tint", 20), None);
        assert_eq!(part_of_choice("custom.light_colour", 0), None);
        assert_eq!(rim_part("rim.4C414588"), Some(0x4C41_4588));
        assert_eq!(rim_part("rim.4c414588"), Some(0x4C41_4588));
        assert_eq!(rim_part("rim.123"), None);
        assert_eq!(rim_part("model.adder"), None);
    }

    #[test]
    fn the_ring_spaces_cars_by_count_and_points_them_at_you() {
        assert_eq!(ring_radius(1), RING_MIN_RADIUS);
        assert_eq!(ring_radius(10), RING_MIN_RADIUS.max(10.0 * RING_SPACING / std::f32::consts::TAU));
        assert!((ring_radius(40) - 40.0 * RING_SPACING / std::f32::consts::TAU).abs() < 1e-4);
        for n in [1usize, 2, 7, 10, 20, 40] {
            let places = ring_places([100.0, -50.0], 30.0, n);
            assert_eq!(places.len(), n);
            let r = ring_radius(n);
            for (at, heading) in &places {
                let (dx, dy) = (at[0] - 100.0, at[1] + 50.0);
                assert!(((dx * dx + dy * dy).sqrt() - r).abs() < 1e-3);
                // The nose (-sin h, cos h) points back at the centre.
                let h = heading.to_radians();
                let (nx, ny) = (-h.sin(), h.cos());
                assert!((nx * dx + ny * dy) / r < -0.999, "n {n} heading {heading}");
                assert!((0.0..360.0).contains(heading));
            }
            // Neighbours at least a car's room apart along the ring.
            if n > 1 {
                let (a, b) = (places[0].0, places[1].0);
                let gap = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
                assert!(gap >= RING_SPACING * 0.95, "n {n} gap {gap}");
            }
        }
        // The first car is straight ahead (heading 0 faces +y).
        let first = ring_places([0.0, 0.0], 0.0, 4)[0].0;
        assert!(first[0].abs() < 1e-4 && (first[1] - RING_MIN_RADIUS).abs() < 1e-4);
        assert_eq!(ring_places([0.0, 0.0], 0.0, 100).len(), RING_CAP);
        assert!(ring_places([0.0, 0.0], 0.0, 0).is_empty());
    }

    #[test]
    fn batches_hold_three_different_models_and_every_car_once() {
        let models = [1u64, 1, 2, 3, 3, 3, 4, 5];
        let batches = ring_batches(&models);
        let mut seen: Vec<usize> = batches.iter().flatten().copied().collect();
        seen.sort_unstable();
        assert_eq!(seen, (0..models.len()).collect::<Vec<_>>());
        for b in &batches {
            assert!(!b.is_empty() && b.len() <= RING_BATCH);
            let mut m: Vec<u64> = b.iter().map(|&i| models[i]).collect();
            m.sort_unstable();
            m.dedup();
            assert_eq!(m.len(), b.len(), "a model twice in {b:?}");
        }
        assert_eq!(batches[0], [0, 2, 3]);
        let many: Vec<u64> = (0..55).collect();
        assert_eq!(ring_batches(&many).iter().flatten().count(), RING_CAP);
        assert!(ring_batches(&[]).is_empty());
    }
}
