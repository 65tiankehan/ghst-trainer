//! Teleport > Teleport vehicle to waypoint (v0.5.0, acedeeno). Only while the player is driving a land vehicle
//! (not a boat, aircraft or train: the [`leonida_menu::classes`] lists). The waypoint comes from the same read as
//! Teleport to waypoint (`ground.rs`, shared). The vehicle, with the player inside, goes to the nearest road node
//! to the waypoint (`GET_CLOSEST_VEHICLE_NODE_WITH_HEADING`, NativeDB 1.0.2.1 corroborated, 7 argument slots:
//! the waypoint as a vector in two slots, a pointer to the node's position, a pointer to its heading, node type,
//! and two more), facing the road heading, on the ground, at speed 0. When no road node is found the row
//! **refuses** (the safer choice: a car dropped on the ground at a waypoint that is in water, on a roof or on a
//! cliff could sink or be wrecked), and says so. Every step is logged with `tpveh:`.

use leonida_menu::classes::{self, Class};

use super::Game;
use super::nat::{N, v3};

const GET_CLOSEST_VEHICLE_NODE_WITH_HEADING: u64 = 0x34DB_CCAB_DC30_02B3;
const GET_DRIVER_OF_VEHICLE: u64 = 0x9C81_75D8_D69C_4A3E;
/// How far above the road node the vehicle is put before it is set on the ground.
const ABOVE_NODE: f32 = 1.0;

/// A script vector in memory: each float in its own 8-byte slot (scripthook-vi `shvi.hpp`: "each component sits
/// in its own 8-byte slot").
#[repr(C, align(8))]
#[derive(Default)]
struct ScriptVec {
    x: f32,
    _px: u32,
    y: f32,
    _py: u32,
    z: f32,
    _pz: u32,
}

/// Why the vehicle can't be teleported, from what kind of vehicle it is and whether the player drives it.
pub fn refusal(class: Option<Class>, train: bool, driving: bool) -> Option<&'static str> {
    if !driving {
        return Some("you are not driving a vehicle (get in the driver's seat of a car, bike or truck)");
    }
    if train {
        return Some("you are in a train, and trains stay on their tracks");
    }
    match class {
        Some(Class::Boat) => Some("you are in a boat; only land vehicles (cars, bikes, trucks) are teleported"),
        Some(Class::Aircraft { .. }) => {
            Some("you are in an aircraft; only land vehicles (cars, bikes, trucks) are teleported")
        }
        _ => None,
    }
}

/// The place and heading to put the vehicle: the road node, a little above it.
pub fn node_target(node: [f32; 3], heading: f32) -> ([f32; 3], f32) {
    ([node[0], node[1], node[2] + ABOVE_NODE], heading.rem_euclid(360.0))
}

impl Game {
    /// The model key of an engine entity, from its archetype.
    fn model_key_of(&self, ent: usize) -> Option<u64> {
        let arch = crate::mem::read_u64(ent + leonida_sites::engine::ENTITY_ARCHETYPE)? as usize;
        if arch == 0 {
            return None;
        }
        crate::mem::read_u64(arch + leonida_sites::engine::ARCHETYPE_MODEL_HASH)
    }

    /// Teleport > Teleport vehicle to waypoint.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn teleport_vehicle_to_waypoint(&self) -> Result<String, String> {
        // SAFETY: forwarded from this function's contract.
        unsafe {
            let veh = self
                .my_vehicle_ptr()
                .map_err(|_| "tpveh: not teleported: you are not in a vehicle".to_owned())?;
            let vref = self
                .script_ref(veh)
                .map_err(|w| format!("tpveh: not teleported: {w}"))?;
            let me = self.native(N::PLAYER_PED_ID.hash, &[])?;
            let driver = self
                .native(GET_DRIVER_OF_VEHICLE, &vref)
                .map(|r| [r[0], r[1]])
                .unwrap_or([0, 0]);
            let driving = driver != [0, 0] && driver == [me[0], me[1]];
            let key = self.model_key_of(veh);
            let named = |list: &[&str]| key.is_some_and(|k| classes::key_in(list, &super::model_key, k));
            let class = if named(&classes::BOATS) {
                Some(Class::Boat)
            } else if named(&classes::AIRCRAFT) {
                Some(Class::Aircraft { floats: false })
            } else {
                key.map(|_| Class::Land)
            };
            let train = named(&classes::TRAINS);
            log_tp(&format!(
                "vehicle {veh:#x} (ref {:#x} {:#x}), model key {key:x?}, class {class:?}, train {train}, player driving {driving}",
                vref[0], vref[1]
            ));
            if let Some(why) = refusal(class, train, driving) {
                return Err(format!("tpveh: not teleported: {why}."));
            }
            let ([x, y], from) = self
                .waypoint()
                .map_err(|w| format!("tpveh: not teleported: no waypoint ({w}). Put one on the map first."))?;
            let mut node = ScriptVec::default();
            let mut heading = 0.0f32;
            let w = v3([x, y, 0.0]);
            let args = [
                w[0],
                w[1],
                &raw mut node as usize as u64,
                &raw mut heading as usize as u64,
                1,
                3.0f32.to_bits() as u64,
                0,
            ];
            let found = self
                .native(GET_CLOSEST_VEHICLE_NODE_WITH_HEADING, &args)
                .map(|r| r[0] & 0xFF != 0)
                .unwrap_or(false);
            let pos = [node.x, node.y, node.z];
            let ok = found && pos.iter().all(|c| c.is_finite() && c.abs() < 1.0e6) && pos != [0.0; 3];
            log_tp(&format!(
                "waypoint ({x:.1}, {y:.1}, from {from}); nearest road node: found {found}, at {pos:?}, heading {heading:.1}"
            ));
            if !ok {
                return Err(
                    "tpveh: not teleported: no road node was found near the waypoint (safer than dropping the vehicle on unknown ground there)."
                        .into(),
                );
            }
            let (at, heading) = node_target(pos, heading);
            let before = self.position_of(veh);
            // The SET_ENTITY_COORDS native by the vehicle's handle first (it works for every class); the engine's
            // own setter refuses a class whose setter VIper does not know, which stopped this row before v0.5.5.
            self.move_vehicle(Some(veh), Some(vref), at, true)
                .map_err(|w| format!("tpveh: the vehicle could not be moved: {w}"))?;
            let turned = self
                .native(super::viper::SET_ENTITY_HEADING, &[vref[0], vref[1], u64::from(heading.to_bits())])
                .is_ok();
            let grounded = self.place_on_ground(veh).is_ok();
            let stopped = self
                .call(N::SET_VEHICLE_FORWARD_SPEED, &[vref[0], vref[1], 0])
                .is_ok();
            let after = self.position_of(veh);
            let line = format!(
                "tpveh: your vehicle moved to the road node near the waypoint ({:.1}, {:.1}, {:.1}), heading {heading:.1}{}; on the ground{}; speed 0{}; {before:?} -> {after:?}",
                at[0],
                at[1],
                at[2],
                if turned { "" } else { " (heading not set)" },
                if grounded { "" } else { " (not set)" },
                if stopped { "" } else { " (not set)" },
            );
            crate::log::line(&line);
            Ok(line)
        }
    }
}


fn log_tp(line: &str) {
    crate::log::line(&format!("tpveh: {line}"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_driven_land_vehicle_is_teleported() {
        assert_eq!(refusal(Some(Class::Land), false, true), None);
        assert!(refusal(Some(Class::Land), false, false).unwrap().contains("not driving"));
        assert!(refusal(Some(Class::Boat), false, true).unwrap().contains("boat"));
        assert!(
            refusal(Some(Class::Aircraft { floats: true }), false, true)
                .unwrap()
                .contains("aircraft")
        );
        assert!(refusal(Some(Class::Land), true, true).unwrap().contains("train"));
    }

    #[test]
    fn trains_are_known_by_their_model_key() {
        for m in ["train", "freight", "metrotrain2"] {
            assert!(classes::key_in(&classes::TRAINS, &super::super::model_key, super::super::model_key(m)));
        }
        assert!(!classes::key_in(
            &classes::TRAINS,
            &super::super::model_key,
            super::super::model_key("sanchez")
        ));
    }

    #[test]
    fn the_vehicle_is_put_a_little_above_the_node_facing_the_road() {
        assert_eq!(node_target([10.0, 20.0, 5.0], -90.0), ([10.0, 20.0, 6.0], 270.0));
    }

    #[test]
    fn the_node_native_takes_seven_slots() {
        assert_eq!(GET_CLOSEST_VEHICLE_NODE_WITH_HEADING, 0x34DB_CCAB_DC30_02B3);
        assert_eq!(std::mem::size_of::<ScriptVec>(), 24);
    }
}
