//! v0.5.5: Weapons > "Fully mod my gun".
//!
//! Picking is done here and tested: for each attachment slot, one valid part at random, plus a random finish.
//! Fitting is not: the only fit path found for build 1.0.2.1 is VINCO's Weapon Workshop (MIT), which calls
//! _ADD_WEAPON_OBJECT_COMPONENTS 0x7EB4D8252084C7E1 with an array whose layout VINCO itself marks "Lab until the
//! read-back shows a part fitted in game". No surveyed menu shows a weapon part fitted on this build, so nothing is
//! called: the press is logged and says so.

/// One attachment slot: its name and the parts that fit it.
pub type SlotParts<'a> = (&'a str, &'a [u32]);

/// A small deterministic generator (splitmix64), so a test can repeat a pick.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// One part per slot that has any, each from that slot's own list, and a finish when there are finishes.
pub fn random_build<'a>(
    slots: &[SlotParts<'a>],
    finishes: &[u32],
    rng: &mut Rng,
) -> (Vec<(&'a str, u32)>, Option<u32>) {
    let mut parts = Vec::new();
    for &(name, list) in slots {
        if list.is_empty() {
            continue;
        }
        parts.push((name, list[rng.below(list.len())]));
    }
    let finish = if finishes.is_empty() {
        None
    } else {
        Some(finishes[rng.below(finishes.len())])
    };
    (parts, finish)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_build_takes_one_valid_part_from_each_non_empty_slot_and_a_known_finish() {
        let scope = [1u32, 2, 3];
        let grip: [u32; 0] = [];
        let mag = [10u32, 11];
        let slots: [SlotParts; 3] = [("scope", &scope), ("grip", &grip), ("mag", &mag)];
        let finishes = [100u32, 101, 102];
        let mut seen_scope = std::collections::HashSet::new();
        for seed in 0..200u64 {
            let (parts, finish) = random_build(&slots, &finishes, &mut Rng(seed));
            assert_eq!(parts.len(), 2, "the empty slot gets nothing");
            assert_eq!(parts[0].0, "scope");
            assert!(scope.contains(&parts[0].1));
            assert_eq!(parts[1].0, "mag");
            assert!(mag.contains(&parts[1].1));
            assert!(finishes.contains(&finish.unwrap()));
            seen_scope.insert(parts[0].1);
        }
        assert_eq!(seen_scope.len(), 3, "presses give different builds");
    }

    #[test]
    fn no_finishes_means_no_finish() {
        let (parts, finish) = random_build(&[], &[], &mut Rng(1));
        assert!(parts.is_empty() && finish.is_none());
    }
}
