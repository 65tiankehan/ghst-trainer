//! Vehicles > My cars: the cars you own read from your inventory, and brought around you in a ring.
//!
//! The garage is read the way worldsmith by worldsmithh reads it (GPL-3.0-or-later; the method only, written anew
//! for GHST): the player's inventory (the game's function at +0x50AB0D0, the place Octane's deposit also checks),
//! its item storage (a table of 400-byte groups: 16 control bytes, then 16 entries of 24 bytes, an item's address at
//! +16 of each), an item's model hash at its definition's +0x08, its slot at +0x40, its garage record at +0x68. A car
//! is an item in one of the slots slotid_vehicle_0..39; its model is the one whose
//! "vehiclespec_<model>_base_spec_item" hashes to the item's hash.
//!
//! Each car is then made with v0.5.3's direct vehicle creation (the ghost preview's: the model loaded first, never
//! the title's vehicle cheat, so no car removes the one before), woken, set on its wheels, and linked to its garage
//! record with the game's two record natives (worldsmith's link_record and apply_record), so it is your car with its
//! look. When the link is refused the car is still there, of the same model: a ring of the same models.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use leonida_menu::catalog::VEHICLES;
use leonida_menu::kit::{RING_CAP, ring_batches, ring_places};
use leonida_menu::knobs;
use leonida_sites::engine::{Engine, archetype, vehicle_params as vp};

use crate::game_actions::ghost::Params;
use crate::game_actions::nat::N;
use crate::game_actions::{Game, joaat, model_key, read_u32};
use crate::log::line as log;
use crate::mem;

/// The model loads for up to this long; a car not in the world after this is given up.
const LOAD_WAIT: Duration = Duration::from_secs(5);
const SETTLE_WAIT: Duration = Duration::from_secs(2);
const GROUP: usize = 400;
const MAX_GROUPS: u32 = 4096;
const SET_MODEL_AS_NO_LONGER_NEEDED: u64 = 0xD742_B065_B526_9106;

/// A car of yours: its model, its garage slot and its record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Car {
    pub name: &'static str,
    pub model: &'static str,
    pub spot: u32,
    pub record: u32,
}

/// An inventory item as worldsmith reads one: its address, model hash and slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemRef {
    pub at: usize,
    pub hash: u32,
    pub slot: u32,
}

/// Every item of an inventory's storage.
pub fn walk_items(
    inv: usize,
    read_u64: impl Fn(usize) -> Option<u64>,
    read_u32: impl Fn(usize) -> Option<u32>,
    read16: impl Fn(usize) -> Option<[u8; 16]>,
) -> Vec<ItemRef> {
    let ok = |p: u64| (0x1_0000..0x7FFF_FFFF_0000).contains(&p);
    let Some(store) = read_u64(inv + 0x10).filter(|&p| ok(p)) else {
        return Vec::new();
    };
    let store = store as usize;
    let (Some(n), Some(groups)) = (
        read_u32(store + 0x60),
        read_u64(store + 0x68).filter(|&p| ok(p)),
    ) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for gi in 0..n.min(MAX_GROUPS) as usize {
        let grp = groups as usize + gi * GROUP;
        let Some(control) = read16(grp) else { continue };
        for (k, &c) in control.iter().enumerate() {
            if c >= 0x80 {
                continue;
            }
            let Some(at) = read_u64(grp + 16 + k * 24 + 16).filter(|&p| ok(p)) else {
                continue;
            };
            let at = at as usize;
            let hash = read_u64(at + 0x38)
                .and_then(|d| read_u32(d as usize + 0x08))
                .unwrap_or(0);
            let slot = read_u32(at + 0x40).unwrap_or(0);
            out.push(ItemRef { at, hash, slot });
        }
    }
    out
}

/// The garage spot of a car slot (slotid_vehicle_k).
/// The garage record of the first car of yours of model `key` that has one.
pub fn record_for_model(cars: &[Car], key: u64) -> Option<u32> {
    cars.iter()
        .find(|c| model_key(c.model) == key && c.record != 0)
        .map(|c| c.record)
}

pub fn spot_of(slot: u32) -> Option<u32> {
    (0..RING_CAP as u32).find(|k| joaat(&format!("slotid_vehicle_{k}")) == slot)
}

/// The catalog's models by their spec item's hash.
pub fn models_by_spec() -> HashMap<u32, (&'static str, &'static str)> {
    VEHICLES
        .iter()
        .map(|&(name, model)| {
            (
                joaat(&format!("vehiclespec_{model}_base_spec_item")),
                (name, model),
            )
        })
        .collect()
}

/// The cars among the items (and how many car items had a model the catalog lacks).
pub fn cars_of(items: &[ItemRef], record: impl Fn(usize) -> Option<u32>) -> (Vec<Car>, usize) {
    let models = models_by_spec();
    let mut unknown = 0;
    let mut cars: Vec<Car> = items
        .iter()
        .filter(|i| i.hash != 0)
        .filter_map(|i| {
            let spot = spot_of(i.slot)?;
            let Some(&(name, model)) = models.get(&i.hash) else {
                unknown += 1;
                return None;
            };
            Some(Car {
                name,
                model,
                spot,
                record: record(i.at).unwrap_or(0),
            })
        })
        .collect();
    cars.sort_by(|a, b| a.name.cmp(b.name).then(a.spot.cmp(&b.spot)));
    (cars, unknown)
}

fn engine_gate(game: &Game, sites: &[Engine]) -> Result<(), String> {
    game.engine.first_missing(sites).map_or(Ok(()), |site| {
        Err(format!(
            "Not in this executable: VIper's engine site {site} was not found."
        ))
    })
}

pub fn list_gate(game: &Game) -> Result<(), String> {
    super::bank::place_gate(game)
}

pub fn spawn_gate(game: &Game) -> Result<(), String> {
    list_gate(game)?;
    engine_gate(
        game,
        &[
            Engine::VehParamsCtor,
            Engine::CreateVehicleFromParams,
            Engine::WorldRegisterNewEntity,
            Engine::WorldEntityManager,
            Engine::WorldAdd,
            Engine::ScriptOwnerDefault,
            Engine::VehicleCounter,
            Engine::VehParamsSubDtor,
            Engine::VehParamsRelease,
            Engine::GameFree,
            Engine::VehicleDelete,
            Engine::VehiclePool,
            Engine::EntityMakeRef,
            Engine::VehiclePlaceOnGround,
            Engine::GetArchetypeFromHash,
            Engine::HasModelLoaded,
        ],
    )
}

pub fn clear_gate(game: &Game) -> Result<(), String> {
    engine_gate(game, &[Engine::VehicleDelete, Engine::VehiclePool])
}

enum Step {
    Load(Instant),
    Settle(Instant),
    Done,
}

struct Made {
    veh: usize,
    car: usize,
    ready: bool,
}

struct Ring {
    cars: Vec<Car>,
    places: Vec<([f32; 3], f32)>,
    batches: Vec<Vec<usize>>,
    batch: usize,
    step: Step,
    blocks: Vec<(Box<Params>, Instant)>,
    made: Vec<Made>,
    put: usize,
    linked: usize,
    missed: Vec<&'static str>,
}

static RING: Mutex<Option<Ring>> = Mutex::new(None);
/// The cars Spawn all my cars made: (address, model key).
static SPAWNED: Mutex<Vec<(usize, u64)>> = Mutex::new(Vec::new());

pub fn busy() -> bool {
    RING.lock().is_ok_and(|r| r.is_some())
}

impl Game {
    /// # Safety
    /// On the title's thread; list_gate passed.
    unsafe fn my_cars(&self) -> Result<(Vec<Car>, usize), String> {
        // SAFETY: forwarded.
        let inv = unsafe { self.inventory_of_player() }?;
        let items = walk_items(inv, mem::read_u64, read_u32, |at| {
            mem::read_vec(at, 16).and_then(|b| b.try_into().ok())
        });
        if items.is_empty() {
            return Err("your inventory's items did not read".into());
        }
        Ok(cars_of(&items, |at| read_u32(at + 0x68)))
    }

    /// Your garage cars, for Register vehicle: Err when the garage can't be read in this executable.
    ///
    /// # Safety
    /// On the title's thread.
    pub(in crate::game_actions) unsafe fn garage_cars(&self) -> Result<Vec<Car>, String> {
        list_gate(self)?;
        // SAFETY: forwarded.
        unsafe { self.my_cars() }.map(|(cars, _)| cars)
    }

    /// List my cars: read only.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn garage_list(&self) -> Result<String, String> {
        list_gate(self)?;
        // SAFETY: forwarded.
        let (cars, unknown) = unsafe { self.my_cars() }?;
        for c in &cars {
            log(&format!(
                "garage: {} ({}), spot {}, record {:08x}",
                c.name, c.model, c.spot, c.record
            ));
        }
        let line = format!(
            "My cars: {} found{}; listed in ghst-trainer.log (garage: lines).",
            cars.len(),
            if unknown > 0 {
                format!(", {unknown} of a model GHST's list lacks")
            } else {
                String::new()
            }
        );
        knobs::notify(line.clone(), false);
        Ok(line)
    }

    /// Spawn all my cars around me: the ring planned, the first batch's models asked for.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn garage_spawn(&self, frame: u64) -> Result<String, String> {
        spawn_gate(self)?;
        // SAFETY: forwarded.
        unsafe { self.ghost_stop("you are bringing your cars") };
        let (mut cars, _) = unsafe { self.my_cars() }?;
        if cars.is_empty() {
            return Err("no car of yours was found in your garage".into());
        }
        cars.truncate(RING_CAP);
        let ped = self.ped().ok_or("there is no player")?;
        let me = self.position_of(ped).ok_or("your position did not read")?;
        let facing = self.heading_of(ped).unwrap_or(0.0).to_degrees();
        let places = ring_places([me[0], me[1]], facing, cars.len())
            .into_iter()
            .map(|([x, y], heading)| {
                // SAFETY: forwarded.
                let z = unsafe { self.ground_z([x, y, me[2] + 2.0]) }
                    .filter(|z| z.is_finite() && (z - me[2]).abs() < 10.0)
                    .or_else(|| unsafe { self.terrain(x, y) }.filter(|z| (z - me[2]).abs() < 10.0))
                    .unwrap_or(me[2] - 1.0);
                ([x, y, z + 0.3], heading.to_radians())
            })
            .collect();
        let keys: Vec<u64> = cars.iter().map(|c| model_key(c.model)).collect();
        let batches = ring_batches(&keys);
        let ring = Ring {
            cars,
            places,
            batches,
            batch: 0,
            step: Step::Load(Instant::now()),
            blocks: Vec::new(),
            made: Vec::new(),
            put: 0,
            linked: 0,
            missed: Vec::new(),
        };
        // SAFETY: forwarded.
        unsafe { self.ask_models(&ring) };
        let line = format!(
            "update {frame}: garage: bringing {} cars in {} batches around ({:.1}, {:.1})",
            ring.cars.len(),
            ring.batches.len(),
            me[0],
            me[1]
        );
        *RING.lock().unwrap_or_else(|e| e.into_inner()) = Some(ring);
        Ok(line)
    }

    /// # Safety
    /// On the title's thread.
    unsafe fn ask_models(&self, ring: &Ring) {
        for &i in &ring.batches[ring.batch] {
            // SAFETY: forwarded; REQUEST_MODEL takes the key and a flag.
            let _ = unsafe { self.call(N::REQUEST_MODEL, &[model_key(ring.cars[i].model), 1]) };
        }
    }

    fn loaded_id(&self, model: &str) -> Option<u32> {
        let (id, kind) = self.lookup_model(model_key(model)).ok()?;
        (kind == archetype::TYPE_VEHICLE && self.model_id_loaded(id).ok()?).then_some(id)
    }

    /// One step of the ring, every update while it is there.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn keep_garage(&self, frame: u64) {
        let mut guard = RING.lock().unwrap_or_else(|e| e.into_inner());
        let Some(ring) = guard.as_mut() else { return };
        let keep = Duration::from_millis(vp::KEEP_MS);
        let (done, kept): (Vec<_>, Vec<_>) = ring
            .blocks
            .drain(..)
            .partition(|(_, at)| at.elapsed() >= keep);
        ring.blocks = kept;
        for (b, _) in done {
            // SAFETY: forwarded; kept past the world manager's hold.
            unsafe { self.release_params(b) };
        }
        match ring.step {
            Step::Load(since) => {
                let batch = ring.batches[ring.batch].clone();
                let ids: Vec<Option<u32>> = batch
                    .iter()
                    .map(|&i| self.loaded_id(ring.cars[i].model))
                    .collect();
                if ids.iter().any(Option::is_none) && since.elapsed() < LOAD_WAIT {
                    return;
                }
                for (&i, id) in batch.iter().zip(ids) {
                    let Some(id) = id else {
                        ring.missed.push(ring.cars[i].name);
                        log(&format!(
                            "update {frame}: garage: {}: the model did not load in 5 s",
                            ring.cars[i].name
                        ));
                        continue;
                    };
                    let (at, heading) = ring.places[i];
                    // SAFETY: forwarded; the model is loaded (checked above).
                    match unsafe { self.create_vehicle(id, at, heading, &mut ring.blocks) } {
                        Ok(veh) => ring.made.push(Made {
                            veh,
                            car: i,
                            ready: false,
                        }),
                        Err(why) => {
                            ring.missed.push(ring.cars[i].name);
                            log(&format!(
                                "update {frame}: garage: {}: not made: {why}",
                                ring.cars[i].name
                            ));
                        }
                    }
                }
                ring.step = Step::Settle(Instant::now());
            }
            Step::Settle(since) => {
                let mut waiting = false;
                for m in ring.made.iter_mut().filter(|m| !m.ready) {
                    // SAFETY: forwarded; the vehicle was made this batch.
                    if !unsafe { self.add_to_world(m.veh) } {
                        waiting = true;
                        continue;
                    }
                    m.ready = true;
                    let car = &ring.cars[m.car];
                    // SAFETY: forwarded; natives on the new car's reference.
                    let (linked, looks) = unsafe { self.make_mine(m.veh, car.record) };
                    ring.put += 1;
                    ring.linked += usize::from(linked);
                    SPAWNED
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .push((m.veh, model_key(car.model)));
                    log(&format!(
                        "update {frame}: garage: {} at {:#x}, record {:08x}: linked {linked}, look {looks}",
                        car.name, m.veh, car.record
                    ));
                }
                if waiting && since.elapsed() < SETTLE_WAIT {
                    return;
                }
                for m in ring.made.drain(..).filter(|m| !m.ready) {
                    ring.missed.push(ring.cars[m.car].name);
                    log(&format!(
                        "update {frame}: garage: {} never reached the world in 2 s; deleted",
                        ring.cars[m.car].name
                    ));
                    self.delete_vehicle_ptr(m.veh);
                }
                for &i in &ring.batches[ring.batch] {
                    // SAFETY: forwarded; the model key.
                    let _ = unsafe {
                        self.native(
                            SET_MODEL_AS_NO_LONGER_NEEDED,
                            &[model_key(ring.cars[i].model)],
                        )
                    };
                }
                ring.batch += 1;
                if ring.batch < ring.batches.len() {
                    // SAFETY: forwarded.
                    unsafe { self.ask_models(ring) };
                    ring.step = Step::Load(Instant::now());
                } else {
                    ring.step = Step::Done;
                    let line = ring_summary(ring.cars.len(), ring.put, ring.linked, &ring.missed);
                    log(&format!("update {frame}: garage: {line}"));
                    knobs::notify(line, ring.put == 0);
                }
            }
            Step::Done => {
                if ring.blocks.is_empty() {
                    *guard = None;
                }
            }
        }
    }

    /// The new car woken, set on its wheels and linked to your garage record.
    ///
    /// # Safety
    /// On the title's thread; veh live and in the world.
    unsafe fn make_mine(&self, veh: usize, record: u32) -> (bool, bool) {
        let _ = unsafe { self.place_on_ground(veh) };
        let Ok(h) = self.script_ref(veh) else {
            return (false, false);
        };
        // SAFETY: forwarded; ACTIVATE_PHYSICS (entity) and the record natives (vehicle, record) -> bool.
        unsafe {
            let _ = self.call(N::ACTIVATE_PHYSICS, &[h[0], h[1]]);
            if record == 0 {
                return (false, false);
            }
            let yes = |r: Result<[u64; 4], String>| r.is_ok_and(|r| r[0] & 0xFF != 0);
            let linked = yes(self.call(N::VEHICLE_LINK_RECORD, &[h[0], h[1], u64::from(record)]));
            let looks = yes(self.call(N::VEHICLE_APPLY_RECORD, &[h[0], h[1], u64::from(record)]));
            (linked, looks)
        }
    }

    /// Clear my spawned cars: those still in the pool, of the model made, never the one you're in.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn garage_clear(&self) -> Result<String, String> {
        clear_gate(self)?;
        if busy() {
            return Err("your cars are still being brought".into());
        }
        // SAFETY: forwarded.
        let mine = unsafe { self.my_vehicle_ptr() }.ok();
        let list: Vec<(usize, u64)> =
            std::mem::take(&mut *SPAWNED.lock().unwrap_or_else(|e| e.into_inner()));
        let (mut gone, mut kept) = (0, 0);
        for (veh, key) in list {
            let there = self
                .vehicles_of(key)
                .is_ok_and(|seen| seen.iter().any(|(v, _, _)| *v == veh));
            if !there {
                continue;
            }
            if Some(veh) == mine {
                kept += 1;
                continue;
            }
            if self.delete_vehicle_ptr(veh) {
                gone += 1;
            }
        }
        let line = format!(
            "Cleared {gone} of your spawned cars{}.",
            if kept > 0 {
                " (the one you're in stays)"
            } else {
                ""
            }
        );
        knobs::notify(line.clone(), false);
        Ok(line)
    }
}

/// What the footer says when the ring is done.
pub fn ring_summary(asked: usize, put: usize, linked: usize, missed: &[&str]) -> String {
    let mut line = format!("My cars: {put} of {asked} brought around you");
    if put > 0 {
        line += &if linked == put {
            ", each linked to its garage record".to_owned()
        } else {
            format!("; {linked} linked to their garage record, the rest are the same models")
        };
    }
    if !missed.is_empty() {
        line += &format!("; not made: {}", missed.join(", "));
    }
    line + "."
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fake inventory: one group, entries 0 and 2 used.
    fn memory(items: &[(u32, u32, u32)]) -> HashMap<usize, Vec<u8>> {
        let mut m = HashMap::new();
        let inv = 0x10_0000;
        let store = 0x20_0000usize;
        let groups = 0x30_0000usize;
        m.insert(inv + 0x10, (store as u64).to_le_bytes().to_vec());
        m.insert(store + 0x60, 1u32.to_le_bytes().to_vec());
        m.insert(store + 0x68, (groups as u64).to_le_bytes().to_vec());
        let mut control = [0xFFu8; 16];
        for (k, &(hash, slot, record)) in items.iter().enumerate() {
            let k2 = k * 2;
            control[k2] = 0x01;
            let item = 0x40_0000 + k * 0x1000;
            let def = 0x50_0000 + k * 0x1000;
            m.insert(
                groups + 16 + k2 * 24 + 16,
                (item as u64).to_le_bytes().to_vec(),
            );
            m.insert(item + 0x38, (def as u64).to_le_bytes().to_vec());
            m.insert(def + 0x08, hash.to_le_bytes().to_vec());
            m.insert(item + 0x40, slot.to_le_bytes().to_vec());
            m.insert(item + 0x68, record.to_le_bytes().to_vec());
        }
        m.insert(groups, control.to_vec());
        m
    }

    #[test]
    fn the_garage_walk_finds_the_cars_their_models_and_records() {
        let (name, model) = VEHICLES[0];
        let spec = joaat(&format!("vehiclespec_{model}_base_spec_item"));
        let m = memory(&[
            (spec, joaat("slotid_vehicle_3"), 0xABCD),
            (0x1234, joaat("slotid_vehicle_4"), 1),
            (spec, joaat("slotid_weapon_1"), 2),
        ]);
        let r64 = |a: usize| {
            m.get(&a)
                .and_then(|b| Some(u64::from_le_bytes(b.get(..8)?.try_into().ok()?)))
        };
        let r32 = |a: usize| {
            m.get(&a)
                .and_then(|b| Some(u32::from_le_bytes(b.get(..4)?.try_into().ok()?)))
        };
        let r16 = |a: usize| m.get(&a).and_then(|b| b.as_slice().try_into().ok());
        let items = walk_items(0x10_0000, r64, r32, r16);
        assert_eq!(items.len(), 3);
        let (cars, unknown) = cars_of(&items, |at| r32(at + 0x68));
        assert_eq!(unknown, 1);
        assert_eq!(
            cars,
            vec![Car {
                name,
                model,
                spot: 3,
                record: 0xABCD
            }]
        );
    }

    #[test]
    fn a_car_slot_is_one_of_the_forty_garage_slots() {
        assert_eq!(spot_of(joaat("slotid_vehicle_0")), Some(0));
        assert_eq!(spot_of(joaat("slotid_vehicle_39")), Some(39));
        assert_eq!(spot_of(joaat("slotid_vehicle_40")), None);
    }

    #[test]
    fn every_catalog_model_has_its_own_spec_hash() {
        assert_eq!(models_by_spec().len(), VEHICLES.len());
    }

    #[test]
    fn the_summary_says_how_many_came_and_how_many_are_yours() {
        assert_eq!(
            ring_summary(3, 3, 3, &[]),
            "My cars: 3 of 3 brought around you, each linked to its garage record."
        );
        assert_eq!(
            ring_summary(3, 2, 0, &["Banshee"]),
            "My cars: 2 of 3 brought around you; 0 linked to their garage record, the rest are the same models; not made: Banshee."
        );
    }
    #[test]
    fn the_record_for_a_model_is_the_first_owned_car_of_that_model_with_a_record() {
        let car = |model: &'static str, record: u32| Car {
            name: model,
            model,
            spot: 0,
            record,
        };
        let cars = [car("bati", 0), car("bati", 0x11), car("sanchez", 0x22)];
        assert_eq!(
            record_for_model(&cars, model_key("bati")),
            Some(0x11),
            "a record of 0 is no record"
        );
        assert_eq!(record_for_model(&cars, model_key("sanchez")), Some(0x22));
        assert_eq!(
            record_for_model(&cars, model_key("dinghy")),
            None,
            "not owned"
        );
        assert_eq!(record_for_model(&[car("bati", 0)], model_key("bati")), None);
    }
}
