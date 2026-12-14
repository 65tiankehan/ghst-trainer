//! v0.5.5: the Customize rows that were dimmed (Stock, neon zones, light colour, livery, body parts, plates, horn,
//! siren) and the customization categories other menus have, enabled.
//!
//! Each row steps through the parts of its slot that the car's model has in its kits. The lists come from Octane's
//! `data/Octane/parts.txt` (MIT, generated into `leonida_menu::model_parts`), and each part's slot is asked of the
//! game with the item-slot native `0xAC7E989CA0303B7A`, the way Kerosene's Mod Shop sorts a model's parts
//! (ACDevkit/Kerosene, MIT, `src/vehshop.cpp` `modelParts`). A part goes on with the add native the other Customize
//! rows use, and the part put on before by the same row comes off with the remove native. Parts the game refuses (the
//! add native only takes parts marked "alone", ViceHook `docs/research/vehicle-parts.md`) are logged and skipped.

use std::collections::HashMap;
use std::sync::Mutex;

use leonida_menu::model_parts::{MODEL_PARTS, PART_NAMES};

/// A slot of a category: its hash and the name Kerosene's slot list gives it.
pub type Slot = (u32, &'static str);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cat {
    Livery,
    Body,
    Plates,
    Horn,
    Siren,
    Lights,
    Tires,
    Spoiler,
    Bumpers,
    Hood,
    Skirts,
    Exhaust,
    Roof,
    Interior,
    Seats,
    TailTint,
    Pearlescent,
}

pub const CATS: [(Cat, &str, &str, &[Slot]); 17] = [
    (
        Cat::Livery,
        "custom.livery",
        "Livery",
        &[
            (0x805D_8F10, "Livery / Wrap"),
            (0x4626_8FEE, "Livery Layer 2"),
        ],
    ),
    (
        Cat::Body,
        "custom.body",
        "Body parts",
        &[
            (0x63E5_6DDF, "Bodywork"),
            (0x11AF_89BA, "Styling"),
            (0xEF9F_3DC2, "Fenders"),
            (0xB55E_9119, "Trunk"),
            (0xF6A0_EA1C, "Aero"),
        ],
    ),
    (
        Cat::Plates,
        "custom.plates",
        "Plates",
        &[(0x5F2A_C772, "Plate Style")],
    ),
    (Cat::Horn, "custom.horn", "Horn", &[]),
    (
        Cat::Siren,
        "custom.siren",
        "Siren",
        &[
            (0x290F_4879, "Sirens"),
            (0x3DF4_5510, "Light Bar"),
            (0x6BB9_5519, "Siren Sound"),
        ],
    ),
    (
        Cat::Lights,
        "custom.light_colour",
        "Light colour",
        &[(0x1EAD_7C99, "Headlight Tint")],
    ),
    (
        Cat::Tires,
        "custom.tires",
        "Tires",
        &[(0x90C4_FF07, "Tires")],
    ),
    (
        Cat::Spoiler,
        "custom.spoiler",
        "Spoiler",
        &[(0x8CB8_1681, "Spoiler")],
    ),
    (
        Cat::Bumpers,
        "custom.bumpers",
        "Bumpers",
        &[(0xE7A4_B1F5, "Front Bumper"), (0x8D48_FD33, "Rear Bumper")],
    ),
    (Cat::Hood, "custom.hood", "Hood", &[(0x659D_A09B, "Hood")]),
    (
        Cat::Skirts,
        "custom.skirts",
        "Side skirts",
        &[(0xA0E3_AB7F, "Side Skirts")],
    ),
    (
        Cat::Exhaust,
        "custom.exhaust",
        "Exhaust",
        &[(0x8011_6E55, "Exhaust")],
    ),
    (Cat::Roof, "custom.roof", "Roof", &[(0xBC96_A7E5, "Roof")]),
    (
        Cat::Interior,
        "custom.interior",
        "Interior",
        &[(0x2169_93EA, "Interior")],
    ),
    (
        Cat::Seats,
        "custom.seats",
        "Seats",
        &[(0xF977_AF0D, "Seats")],
    ),
    (
        Cat::TailTint,
        "custom.tail_tint",
        "Tail light tint",
        &[(0x9578_6AEB, "Tail Light Tint")],
    ),
    (
        Cat::Pearlescent,
        "custom.pearlescent",
        "Pearlescent",
        &[(0x5A3D_8325, "Pearlescent / Third Paint")],
    ),
];

/// Kerosene's police siren parts (ACDevkit/Kerosene, MIT, `src/siren.cpp`), tried when a model has no siren part.
pub const SIREN_PARTS: [u32; 4] = [0x4FD2_48B1, 0xE98F_6CA0, 0xECEA_BCD5, 0x8B99_F1D5];

pub fn cat_of(id: &str) -> Option<Cat> {
    CATS.iter().find(|(_, row, _, _)| *row == id).map(|c| c.0)
}

pub fn label(cat: Cat) -> &'static str {
    CATS.iter().find(|c| c.0 == cat).map_or("", |c| c.2)
}

pub fn slots(cat: Cat) -> &'static [Slot] {
    CATS.iter().find(|c| c.0 == cat).map_or(&[], |c| c.3)
}

/// The parts Octane lists for the model whose key is `key`.
pub fn parts_of_model(key: u64) -> Option<&'static [u32]> {
    MODEL_PARTS
        .binary_search_by_key(&key, |m| m.0)
        .ok()
        .map(|i| MODEL_PARTS[i].2)
}

pub fn model_name(key: u64) -> &'static str {
    MODEL_PARTS
        .binary_search_by_key(&key, |m| m.0)
        .ok()
        .map_or("unknown model", |i| MODEL_PARTS[i].1)
}

pub fn part_name(id: u32) -> &'static str {
    PART_NAMES
        .binary_search_by_key(&id, |p| p.0)
        .ok()
        .map_or("unnamed", |i| PART_NAMES[i].1)
}

/// The model's parts whose names say "horn" (no horn slot is known), without steering wheels ("horn pad").
pub fn horn_parts(parts: &[u32]) -> Vec<u32> {
    parts
        .iter()
        .copied()
        .filter(|&p| {
            let n = part_name(p).to_ascii_lowercase();
            n.contains("horn")
                && !n.contains("horn pad")
                && !n.contains("horn switch")
                && !n.contains("gellhorn")
        })
        .collect()
}

/// Where each (vehicle, category) row is in its list, and the part it put on, so the next press takes it off.
type Steps = HashMap<([u64; 2], Cat), (usize, Option<u32>)>;
static STEP: Mutex<Option<Steps>> = Mutex::new(None);

pub fn step(vehicle: [u64; 2], cat: Cat) -> (usize, Option<u32>) {
    let mut g = STEP.lock().unwrap_or_else(|e| e.into_inner());
    let map = g.get_or_insert_with(HashMap::new);
    let e = map.entry((vehicle, cat)).or_insert((0, None));
    let now = *e;
    e.0 = e.0.wrapping_add(1);
    now
}

pub fn put_on(vehicle: [u64; 2], cat: Cat, part: Option<u32>) {
    let mut g = STEP.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(e) = g.get_or_insert_with(HashMap::new).get_mut(&(vehicle, cat)) {
        e.1 = part;
    }
}

/// What GHST put on each vehicle (parts), so Stock can take its own changes off. The game's remove native only
/// takes parts marked "alone", so a part it refuses stays, and the log says so.
static ADDED: Mutex<Option<HashMap<[u64; 2], Vec<u32>>>> = Mutex::new(None);

pub fn note_added(vehicle: [u64; 2], part: u32) {
    let mut g = ADDED.lock().unwrap_or_else(|e| e.into_inner());
    let list = g
        .get_or_insert_with(HashMap::new)
        .entry(vehicle)
        .or_default();
    if !list.contains(&part) {
        list.push(part);
    }
}

pub fn take_added(vehicle: [u64; 2]) -> Vec<u32> {
    let mut g = ADDED.lock().unwrap_or_else(|e| e.into_inner());
    g.get_or_insert_with(HashMap::new)
        .remove(&vehicle)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_actions::model_key;

    #[test]
    fn model_parts_are_sorted_by_key_and_known_models_are_found() {
        assert!(MODEL_PARTS.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(PART_NAMES.windows(2).all(|w| w[0].0 < w[1].0));
        for &(key, name, parts) in MODEL_PARTS.iter().take(40) {
            assert_eq!(model_key(name), key, "{name}");
            assert_eq!(parts_of_model(key), Some(parts));
        }
        assert!(parts_of_model(0).is_none());
    }

    #[test]
    fn every_category_row_has_slots_or_is_the_horn() {
        for (cat, id, _, slots) in CATS {
            assert!(id.starts_with("custom."));
            assert!(!slots.is_empty() || cat == Cat::Horn, "{id}");
            assert_eq!(cat_of(id), Some(cat));
        }
        assert_eq!(cat_of("custom.engine"), None);
    }

    #[test]
    fn horn_parts_are_named_horns_not_steering_wheels() {
        let all: Vec<u32> = PART_NAMES.iter().map(|p| p.0).collect();
        let horns = horn_parts(&all);
        assert!(
            horns
                .iter()
                .all(|&p| !part_name(p).to_ascii_lowercase().contains("pad"))
        );
        for &p in &horns {
            assert!(part_name(p).to_ascii_lowercase().contains("horn"));
        }
    }

    #[test]
    fn steps_advance_per_vehicle_and_category() {
        let v = [7, 7];
        let a = step(v, Cat::Roof).0;
        let b = step(v, Cat::Roof).0;
        assert_eq!(b, a + 1);
        put_on(v, Cat::Roof, Some(5));
        assert_eq!(step(v, Cat::Roof).1, Some(5));
        note_added(v, 9);
        note_added(v, 9);
        assert_eq!(take_added(v), vec![9]);
        assert!(take_added(v).is_empty());
    }
}
