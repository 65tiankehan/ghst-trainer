//! GHST Trainer's pages, laid out as VIper's trainer lays out its menu (viper-community/viper,
//! `mods/examples/trainer/src/lib.rs`): Spawn vehicle, Player, Vehicle, Weapons, World, in VIper's order and with
//! VIper's rows, then the pages GHST keeps from leonida-trainer (wanted level, time, teleports) and Settings. The
//! backend behind them: the menu's own size and settings, [`GameActions`] for what is done in the title.
//!
//! A row the game actions cannot do in this run stays on its page, dimmed, with the reason as its help (and in
//! `ghst-trainer.log`).
//!
//! Modified 2026-11-30 for GHST Trainer (from leonida-trainer): VIper's layout and rows; the vehicle and weapon
//! lists from [`crate::catalog`]. Original: ProjectLeonida/mandy 17d47959, d3d12/crates/leonida-menu/src/tree.rs
//! (GPL-3.0-or-later).

use std::sync::OnceLock;

use crate::actions::GameActions;
use crate::catalog::{VEHICLES, WEAPONS};
use crate::classes::{Class, Group, class_of, group_of};
use crate::kit::{
    BRAKE_LABELS, BUCKME_PRESETS, ENGINE_LABELS, NEON_LABELS, PAINT_1_LABELS, PAINT_2_LABELS,
    PAINT_3_LABELS, RIM_PREFIX, SUSPENSION_LABELS, TINT_LABELS, TRANSMISSION_LABELS, WHEEL_LABELS,
};
use crate::knobs;
use crate::model::{Backend, Id, Item, Kind, Page, Value};
use crate::peds::{self, PEDS, PINNED};

const PLAYER: usize = 0;
const CHARACTER: usize = 1;
const WEAPONS_PAGE: usize = 2;
const VEHICLES_PAGE: usize = 3;
const MOTORBIKES_PAGE: usize = 4;
const BOATS_PAGE: usize = 5;
const AIRCRAFT_PAGE: usize = 6;
const TELEPORT: usize = 7;
const WORLD: usize = 8;
const SETTINGS: usize = 9;
const WEATHER: usize = 10;
const TIME: usize = 11;
const CUSTOMIZE: usize = 12;
const INFO: usize = 13;
const ATTRIBUTES: usize = 14;
const MONEY: usize = 15;
const VEHICLE_MORE: usize = 16;
const RIMS_PAGE: usize = 17;
const DRIVER_MOD_PAGE: usize = 18;
const PAGES: usize = DRIVER_MOD_PAGE + 1;
const TABS: usize = SETTINGS + 1;

pub const SIDE_LABELS: [&str; 2] = ["Right", "Left"];
pub const MOTION_LABELS: [&str; 3] = ["Full", "Reduced", "Off"];
pub const RELATIONSHIP_LABELS: [&str; 5] = [
    "Story",
    "1/4 - Running on Empty",
    "2/4 - Not So Hot",
    "3/4 - Crazy in Love",
    "4/4 - Hot Together",
];
pub const CRIMINAL_LABELS: [&str; 5] = [
    "Story",
    "1/4 - Psycho",
    "2/4 - Violent",
    "3/4 - Hardened",
    "4/4 - Professional",
];
pub const GIVE_TO: [&str; 2] = ["On me", "On floor"];
/// Vehicles tab > Spawn mode (v0.5.3): index 0 in front of you, 1 inside (driver's seat, engine on).
pub const SPAWN_MODES: [&str; 2] = ["In front", "Inside"];
/// World > Traffic level and Pedestrian level (v0.5.5): index 1, Medium, is the game's own density.
pub const LEVEL_LABELS: [&str; 3] = ["Low", "Medium", "High"];
pub const GRAVITY_LABELS: [&str; 4] = ["Normal", "Low", "Very low", "None"];
pub const LIGHT_LABELS: [&str; 3] = ["Normal", "Always on", "Off"];
/// Money amounts for Player > Money (ONLINE/RISKY).
/// Player > Money: the preset buttons (acedeeno, v0.5.0): (row id, label, amount). Each adds its amount at once.
pub const MONEY_PRESETS: [(&str, &str, i64); 8] = [
    ("money.add.10000", "+$10,000", 10_000),
    ("money.add.20000", "+$20,000", 20_000),
    ("money.add.30000", "+$30,000", 30_000),
    ("money.add.40000", "+$40,000", 40_000),
    ("money.add.100000", "+$100,000", 100_000),
    ("money.add.200000", "+$200,000", 200_000),
    ("money.add.500000", "+$500,000", 500_000),
    ("money.add.1000000", "+$1,000,000", 1_000_000),
];

pub const NEON_ZONE_HELP: &str = "On puts the first neon kit on and shows the neon; off asks the game to hide the neon (SUPPRESS_NEONS_ON_VEHICLE). This game's neon is one kit that lights every zone at once, so front, sides and rear switch together. Untested, may not work.";
/// gta6master's attribute names (`src/app.cpp:528`), in its order.
pub const ATTRIBUTE_LABELS: [&str; 4] = ["Health", "Stamina", "Melee", "Focus"];
/// ViceMenu's cheat weapon sets (`menu/menu.cpp:110-112`): row id, label, the collection's name.
pub const WEAPON_SETS: [(&str, &str, &str); 4] = [
    (
        "more.weapons_basic",
        "Weapon set: Basic",
        "LOADOUT_CHEAT_BASIC_WEAPONS",
    ),
    (
        "more.weapons_gunslinger",
        "Weapon set: Gunslinger",
        "LOADOUT_CHEAT_GUNSLINGER_WEAPONS",
    ),
    (
        "more.weapons_heavy",
        "Weapon set: Heavy",
        "LOADOUT_CHEAT_HEAVY_WEAPONS",
    ),
    (
        "more.weapons_stealth",
        "Weapon set: Stealth",
        "LOADOUT_CHEAT_STEALTH_WEAPONS",
    ),
];

/// The weather types VIper's World > Weather page offers: the names this game's code and weather data use, with the
/// joaat hash of each (VIper's `viper-layout` `WEATHER_NAMES`).
pub const WEATHERS: [(&str, u32); 19] = [
    ("Sunny", 0x614A_1F91),
    ("Clear", 0x36A8_3D84),
    ("Misty", 0x5974_E8E5),
    ("Fog", 0xD61B_DE01),
    ("Clouds", 0x30FD_AF5C),
    ("Overcast", 0xBB89_8D2D),
    ("Dark overcast", 0x19D4_F1D9),
    ("Drizzle", 0x995C_7F44),
    ("Shower", 0xE726_79D5),
    ("Rain", 0x54A6_9840),
    ("Thunder", 0xB677_829F),
    ("Thunderstorm", 0x7C1C_4A13),
    ("Hurricane", 0x320D_0951),
    ("Hail", 0x75A9_E268),
    ("Sandstorm", 0xB17F_6111),
    // v0.4.0: the earlier games' names, offered only if this game's weather table has them (the row says so if not).
    ("Extra sunny", 0x97AA_0A79),
    ("Foggy", 0xAE73_7644),
    ("Smog", 0x10DC_F4B5),
    ("Windy", 0x7877_710D),
];
const WEATHER_LABELS: [&str; 19] = {
    let mut out = [""; 19];
    let mut i = 0;
    while i < 19 {
        out[i] = WEATHERS[i].0;
        i += 1;
    }
    out
};

/// The prefix of a vehicle row's id; the rest is the model's name.
pub const MODEL_PREFIX: &str = "model.";
/// The prefix of a weapon row's id; the rest is its item hash in hex.
pub const WEAPON_PREFIX: &str = "weapon.";

/// VIper's times of day on the World page: label, hour.
pub const TIMES: [(&str, &str, i32); 4] = [
    ("world.morning", "Morning", 8),
    ("world.noon", "Noon", 12),
    ("world.evening", "Evening", 19),
    ("world.night", "Night", 0),
];

static EXTRA_MODELS: OnceLock<Vec<String>> = OnceLock::new();

/// Models from `ghst-trainer-vehicles.txt`, listed first on the Spawn vehicle page (once, before the menu is made;
/// later calls change nothing). Names are trimmed and lower-cased.
pub fn set_vehicle_models(names: &[String]) {
    let _ = EXTRA_MODELS.set(names.to_vec());
}

/// The item hash of a weapon row's id.
pub fn weapon_hash(id: &str) -> Option<u32> {
    u32::from_str_radix(id.strip_prefix(WEAPON_PREFIX)?, 16).ok()
}

/// The items' texts live as long as the process: leaked once, when the pages are made.
pub(crate) fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// The Spawn vehicle rows: the user's list (its own names), then every model the title has, by the name it shows.
fn vehicle_items<'a>(extra: impl Iterator<Item = &'a str>) -> Vec<Item> {
    let mut seen: Vec<String> = Vec::new();
    let mut items = Vec::new();
    let mut add = |model: &str, label: Option<&'static str>| {
        let model = model.trim().to_ascii_lowercase();
        if model.is_empty() || seen.contains(&model) {
            return;
        }
        let id = leak(format!("{MODEL_PREFIX}{model}"));
        let label = label.unwrap_or(&id[MODEL_PREFIX.len()..]);
        let help = leak(match class_of(&model) {
            Class::Boat => format!(
                "Spawns a {label} ({model}) on open water near you (within 40 m), by the title's own vehicle spawn; not on dry land. Left and Right turn the page."
            ),
            Class::Aircraft { floats: true } => format!(
                "Spawns a {label} ({model}) ahead of you, by the title's own vehicle spawn; it floats, so on water too. Left and Right turn the page."
            ),
            Class::Aircraft { floats: false } => format!(
                "Spawns a {label} ({model}) ahead of you, by the title's own vehicle spawn; on land only. Left and Right turn the page."
            ),
            Class::Land => format!(
                "Spawns a {label} ({model}) ahead of you, by the title's own vehicle spawn. Left and Right turn the page."
            ),
        });
        let mut item = Item::new(id, label, help, Kind::Action);
        if MOVED_IN_V0_4_8.contains(&model.as_str()) {
            // Moved to the Boats or Aircraft tab in v0.4.8: orange, needs testing in game.
            item = item.new_test();
        }
        if RELABELED_IN_V0_5_2.contains(&model.as_str()) {
            // Renamed in v0.5.2 (the name table's text belonged to another vehicle): green and orange.
            item = item.new_ok().new_test();
        }
        items.push(item);
        seen.push(model);
    };
    for model in extra {
        add(model, None);
    }
    for (shown, model) in VEHICLES {
        add(model, Some(shown));
    }
    items
}

/// The 14 models moved out of the Vehicles tab in v0.4.8 (see [`crate::classes`]), starred orange there.
const MOVED_IN_V0_4_8: [&str; 14] = [
    "216cstreamer",
    "blade500",
    "clarion",
    "crake",
    "cretacean",
    "dzy200",
    "dzy80",
    "flatdeck",
    "fortune",
    "hemming",
    "nepa",
    "rhode",
    "tao",
    "torlan",
];

/// The 13 models whose shown name was corrected in v0.5.2 (ScriptHook VI's name table had another vehicle's standout
/// name, a description or a wrong maker for them; gta6master's catalog, joined by model key, has the right name),
/// starred green and orange.
const RELABELED_IN_V0_5_2: [&str; 13] = [
    "alvinov1",
    "ambulance2",
    "cypher",
    "dorado",
    "dubsta",
    "guardiantx2",
    "intruder",
    "nepa",
    "phantom3",
    "shuttle",
    "slamvan",
    "willard",
    "yosemite1500",
];

/// The spawn rows split by tab: the Vehicles tab's and the Motorbikes tab's, each under its group headers
/// ([`Group`], the game's own classes; models with no known class first, under "Your list"), then boats and aircraft.
struct Split {
    vehicles: Vec<Item>,
    motorbikes: Vec<Item>,
    boats: Vec<Item>,
    aircraft: Vec<Item>,
}

fn by_class(items: Vec<Item>) -> Split {
    let (mut boats, mut aircraft, mut yours) = (Vec::new(), Vec::new(), Vec::new());
    let mut groups: Vec<(Group, Vec<Item>)> = Group::ALL.iter().map(|&g| (g, Vec::new())).collect();
    for item in items {
        let model = &item.id[MODEL_PREFIX.len()..];
        match (class_of(model), group_of(model)) {
            (Class::Boat, _) => boats.push(item),
            (Class::Aircraft { .. }, _) => aircraft.push(item),
            (Class::Land, Some(g)) => groups
                .iter_mut()
                .find(|(h, _)| *h == g)
                .expect("every group is listed")
                .1
                .push(item),
            (Class::Land, None) => yours.push(item),
        }
    }
    let (mut vehicles, mut motorbikes) = (Vec::new(), Vec::new());
    if !yours.is_empty() {
        vehicles.push(Item::header("hdr.cars.yours", "Your list").hide_when_searching());
        vehicles.extend(yours);
    }
    for (g, rows) in groups {
        if rows.is_empty() {
            continue;
        }
        if g.motorbike() {
            // Moved to their own tab in v0.5.1: green and orange.
            motorbikes.push(Item::header(g.id(), g.label()).hide_when_searching());
            motorbikes.extend(rows.into_iter().map(|i| i.new_ok().new_test()));
        } else {
            vehicles.push(Item::header(g.id(), g.label()).hide_when_searching());
            vehicles.extend(rows);
        }
    }
    Split {
        vehicles,
        motorbikes,
        boats,
        aircraft,
    }
}

fn character_items() -> Vec<Item> {
    let mut items = vec![
        action(
            "swap.lead",
            "Switch Jason / Lucia",
            "Play the other lead: the partner the game keeps (Jason while you are Lucia, Lucia while you are Jason). On foot only; not while a switch is going on or the screen is faded. worldsmith by worldsmithh's way (CHANGE_PLAYER_TO_PED).",
        )
        .new_ok()
        .new_test(),
        action(
            "swap.nearest",
            "Play as nearest person",
            "Take over the closest living person within 10 m (not a story character). On foot only. Yourself to return.",
        )
        .new_ok()
        .new_test(),
        action(
            "ped.yourself",
            "Yourself",
            "Back into the character you were before the first swap. A ped GHST made for you to play as is removed.",
        )
        .new_ok()
        .new_test(),
    ];
    let mut seen =
        std::collections::HashSet::from([peds::JASON, peds::LUCIA, peds::MANDY, peds::VICKI]);
    for (name, hash) in PINNED {
        let id = leak(format!("ped.{hash:016x}"));
        let help = leak(format!(
            "Play as {name}: a {name} is put beside you and you take it over. On foot only. Yourself to return."
        ));
        items.push(Item::new(id, name, help, Kind::Action).new_ok().new_test());
    }
    for ped in PEDS.iter().copied() {
        if !seen.insert(ped.hash) {
            continue;
        }
        let id = leak(format!("ped.{:016x}", ped.hash));
        let help = leak(format!(
            "{} ({}): a ped of this model is put beside you and you take it over. On foot only. Yourself to return. Type to filter the list.",
            ped.name, ped.model
        ));
        items.push(
            Item::new(id, ped.name, help, Kind::Action)
                .new_ok()
                .new_test(),
        );
    }
    items
}

/// A Character row's model hash (`ped.` plus 16 hex digits), or `None` for Yourself or another row.
pub fn ped_hash(id: &str) -> Option<u64> {
    id.strip_prefix("ped.")
        .filter(|h| h.len() == 16 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .and_then(|h| u64::from_str_radix(h, 16).ok())
}

fn weapon_items() -> Vec<Item> {
    let mut items = vec![
        // v0.5.5: moved from Player (acedeeno picked them as weapon rows). Same ids, so the game side is unchanged.
        toggle("more.explosive", "Explosive bullets", "What you shoot at blows up.")
            .pinned()
            .new_ok()
            .new_test(),
        toggle("more.one_shot", "One-shot kills", "People you shoot at go down at once.")
            .pinned()
            .new_ok()
            .new_test(),
        action(
            "weapons.full_mod",
            "Fully mod my gun",
            "Fills every attachment slot of the gun in your hand with a random valid part and picks a random finish, so each press gives a different build. No surveyed menu for this build shows a weapon part fitted in game (VINCO's Weapon Workshop calls it Lab), so nothing is changed yet: the press is logged and says so. Untested, may not work.",
        )
        .new_test(),
        Item::new(
            "weapons.pickup",
            "Give to",
            "On me: the weapon goes into your inventory. On floor: it is dropped as a pickup you can walk over (at your feet). Not kept in ghst-trainer.ini: it starts at its default every game start. Left, Right or Enter flips it.",
            Kind::Choice(&GIVE_TO),
        )
        .pinned(),
        action(
            "weapons.loadout",
            "Give loadout",
            "The weapons set in ghst-trainer.ini (or a pistol, rifles, a shotgun and an SMG), with ammo, or as pickups if Give to is On floor.",
        )
        .pinned(),
    ];
    for (id, label, _) in WEAPON_SETS {
        items.push(
            action(
                id,
                label,
                "The game's own cheat weapon set, given to you (ViceMenu's way).",
            )
            .pinned()
            .new_test(),
        );
    }
    let mut last = "";
    for w in WEAPONS {
        if w.group != last {
            last = w.group;
            items.push(Item::header(
                leak(format!(
                    "hdr.weapon.{group}",
                    group = w.group.to_ascii_lowercase().replace(' ', "_")
                )),
                w.group,
            ));
        }
        let id = leak(format!("{WEAPON_PREFIX}{:08x}", w.hash));
        let help = leak(format!(
            "{}: carry it, with 250 rounds. Left and Right turn the page.",
            w.group
        ));
        items.push(Item::new(id, w.name, help, Kind::Action));
    }
    items
}

/// Vehicles > Driver Mod (v0.5.10): the bridge to Real Driver's Mod, installed separately. Its documentation names
/// no ini key for its tuning settings, so the setting rows are buttons that say where the setting is changed.
fn driver_mod_items() -> Vec<Item> {
    const NOTE: &str = "Changed in Driver Mod's own menu (Home by default), which saves it in RealDriversMod.ini itself; GHST does not write it. Driver Mod's documentation does not say whether a change made outside its menu is read live, so treat it as applying after a restart. Press Enter for details. Untested, may not work.";
    let setting = |id: Id, label: &'static str, what: &'static str| {
        Item::new(id, label, leak(format!("{what} {NOTE}")), Kind::Action)
            .new_ok()
            .new_test()
    };
    let header = |id: Id, label: &'static str| Item::header(id, label).new_ok().new_test();
    vec![
        action(
            "drivermod.status",
            "Driver Mod status",
            "Whether Real Driver's Mod is loaded (RealDriversMod.asi, from any folder) or installed, and whether its loader ViceHook is present. Shown at the right of the row; press Enter to check again. Untested, may not work.",
        )
        .new_ok()
        .new_test(),
        action(
            "drivermod.open",
            "Open Driver Mod menu",
            "Presses the key that opens Driver Mod's menu: OpenMenu in [Controls] of RealDriversMod.ini beside ViceHook.log, Home by default. Get into a car first, then close GHST with F4 if both menus are open. Untested, may not work.",
        )
        .new_ok()
        .new_test(),
        action(
            "drivermod.get",
            "Get Driver Mod",
            "Where to get Real Driver's Mod: github.com/driftlover123/real-drivers-mod. GHST does not include it; install it yourself next to ViceHook.dll in the mods folder.",
        )
        .new_ok()
        .new_test(),
        header("hdr.drivermod.gearbox", "Manual gearbox"),
        setting(
            "drivermod.manual",
            "Manual / automatic",
            "Switches between shifting yourself and automatic: X on the keyboard or a tap of D-pad Down, in the driver's seat with Driver Mod's menu closed. Q shifts down and E shifts up.",
        ),
        setting(
            "drivermod.clutch_kick",
            "Clutch kick",
            "Default 100%, from Off to 300%: in manual, tap the clutch while on the throttle and the driven wheels jump toward the free engine speed.",
        ),
        setting(
            "drivermod.manual_shifts",
            "Manual shifts",
            "Stock: the game performs the shift. Instant: the previous, direct response.",
        ),
        setting(
            "drivermod.clutch_key",
            "Clutch key",
            "The keyboard clutch is not assigned by default; LB is the controller clutch. Bind it in Driver Mod's Keybindings.",
        ),
        header("hdr.drivermod.drivetrain", "Drivetrain swap"),
        setting(
            "drivermod.drivetrain",
            "Drivetrain Layout",
            "Stock, FWD, RWD or AWD (50/50). Needs Real Driver's Physics and four wheels. Saved for each car by model and license plate in RealDriversMod.ini.",
        ),
        header("hdr.drivermod.handling", "Handling"),
        setting(
            "drivermod.physics",
            "Real Driver's Physics",
            "Always On (default), Auto (only while shifting manually) or Always Off.",
        ),
        setting(
            "drivermod.grip",
            "Base Grip",
            "Default 100%, from 40 to 150%, then Stock one step above. Lower slides earlier, higher sticks more.",
        ),
        setting(
            "drivermod.steering_lock",
            "Steering Lock",
            "Default 100%, adds up to 120% steering range.",
        ),
        setting(
            "drivermod.caster",
            "Dynamic Caster",
            "Default 80%: steers toward the direction of travel.",
        ),
        setting(
            "drivermod.yaw",
            "Yaw Correction",
            "Default 25%, counters rotation (keyboard and controller).",
        ),
        setting(
            "drivermod.drift_entry",
            "Drift Entry",
            "Default 7 degrees of slip: drift assistance blends in above it.",
        ),
        setting(
            "drivermod.full_assist",
            "Full Assist",
            "Default 30 degrees of slip.",
        ),
        header("hdr.drivermod.tach", "Tachometer"),
        setting(
            "drivermod.hud",
            "HUD",
            "The tachometer (gear, RPM, speed): Auto shows it only while shifting manually (default), Always On also with automatic, Always Off hides it.",
        ),
        setting(
            "drivermod.hud_unit",
            "HUD Speed Unit",
            "km/h or mph for the digital speed.",
        ),
        setting("drivermod.hud_size", "HUD Size", "Default 100%, from 50 to 150%."),
        header("hdr.drivermod.camera", "Drift chase camera"),
        setting(
            "drivermod.chase_cam",
            "Drift Chase Cam",
            "Auto shows it only while shifting manually (default), Always On also with automatic, Always Off keeps the game's camera. It follows the direction of travel.",
        ),
        setting(
            "drivermod.cam_distance",
            "Camera Distance",
            "Default 7.00 m, from 3 to 12 m behind the car.",
        ),
        setting("drivermod.cam_height", "Camera Height", "Default 2.20 m, from 0.5 to 5 m."),
        setting(
            "drivermod.follow_speed",
            "Follow Speed",
            "Default 100%, from 30 to 300%. Higher turns the view into the drift sooner.",
        ),
        header("hdr.drivermod.wheel", "Steering wheel and force feedback"),
        setting(
            "drivermod.ffb",
            "Force Feedback",
            "The strength: default 40%, from 0 to 200%. Start with 20%.",
        ),
        setting(
            "drivermod.wheel_input",
            "Wheel Input",
            "On by default. Off ignores all extra devices (wheels, pedals, shifters, handbrakes).",
        ),
        setting(
            "drivermod.ffb_damping",
            "Force Damping",
            "Default 20%, from 20 to 100%. Higher is calmer.",
        ),
        setting(
            "drivermod.wheel_bindings",
            "Wheel bindings",
            "Steering, pedals, shifter and buttons are assigned per device in Driver Mod's own menu, under FFB Wheel Settings, Wheel Bindings: set in Driver Mod's own menu.",
        ),
    ]
}

fn current_vehicle_items() -> Vec<Item> {
    vec![
        Item::new(
            "vehicles.spawn_mode",
            "Spawn mode",
            "In front: a spawned vehicle appears in front of you. Inside: you are put in the driver's seat with the engine running, ready to drive off (boats on the water near you, aircraft on the ground; trailers and train cars are always left in front). Applies to every spawn list (Vehicles, Motorbikes, Boats, Aircraft). Not kept in ghst-trainer.ini: it starts at its default every game start. Left, Right or Enter flips it.",
            Kind::Choice(&SPAWN_MODES),
        )
        .hide_when_searching()
        .new_ok()
        .new_test(),
        Item::header("hdr.vehicle.current", "Current vehicle").hide_when_searching(),
        action(
            "vehicle.flip",
            "Flip upright",
            "Puts it back on its wheels.",
        )
        .hide_when_searching()
        .new_test(),
        action("vehicle.boost", "Boost", "Shoots it forward.")
            .hide_when_searching()
            .new_test(),
        toggle(
            "vehicle.god",
            "Invincible vehicle",
            "The vehicle you're in takes no damage.",
        )
        .hide_when_searching(),
        toggle(
            "vehicle.engine",
            "Engine",
            "Starts or stops the engine; a stopped engine stays off.",
        )
        .hide_when_searching(),
        toggle(
            "vehicle.power",
            "More power",
            "Half again the top speed and pull.",
        )
        .hide_when_searching(),
        page(
            "go.vehicle_more",
            "More vehicle options",
            "NOS, JUGGERNAUT, doors, lights, tyres, customize and more.",
            VEHICLE_MORE,
        )
        .hide_when_searching()
        .new_test(),
        page(
            "go.driver_mod",
            "Driver Mod",
            "Real Driver's Mod, a separate mod you install yourself: whether it and ViceHook are found, a button that opens its menu, and its driving settings, which are changed in its own menu.",
            DRIVER_MOD_PAGE,
        )
        .hide_when_searching()
        .new_ok()
        .new_test(),
        Item::header("hdr.vehicle.spawn", "Spawn"),
    ]
}

const fn toggle(id: Id, label: &'static str, help: &'static str) -> Item {
    Item::new(id, label, help, Kind::Toggle)
}
const fn action(id: Id, label: &'static str, help: &'static str) -> Item {
    Item::new(id, label, help, Kind::Action)
}
const fn page(id: Id, label: &'static str, help: &'static str, to: usize) -> Item {
    Item::new(id, label, help, Kind::Submenu(to))
}

/// The pages; the first nine are the icon tabs.
pub fn pages() -> Vec<Page> {
    let mut pages = vec![
        Page {
            title: "",
            items: Vec::new(),
            searchable: false,
            tab: false
        };
        PAGES
    ];
    let mark_tab = |p: &mut Page, title: &'static str, items: Vec<Item>, searchable: bool| {
        p.title = title;
        p.items = items;
        p.searchable = searchable;
        p.tab = true;
    };
    mark_tab(
        &mut pages[PLAYER],
        "Player",
        vec![
            toggle("player.god", "God mode", "You take no damage from anything.").new_ok().new_test(),
            toggle("player.never_wanted", "Never wanted", "The police never come after you.").new_test(),
            action(
                "player.heat_clear",
                "Clear wanted level and heat",
                "Loses the police and clears the heat: your police incident, the law's records on you and your vehicle, and police reports (worldsmith by worldsmithh's way).",
            )
            .new_ok()
            .new_test(),
            action("player.heal", "Heal", "Full health and vitals (the game's natives; the health cheat if they did not fill it).").new_test(),
            toggle("player.ammo", "Infinite ammo", "No reloading, and ammo never runs out.").new_test(),
            page("go.money", "Money (ONLINE/RISKY)", "Preset amounts, added at once; past $20,000 the wallet limit is lifted first. On unless money = no under [risky] in ghst-trainer.ini.", MONEY).new_test(),
            toggle("player.stamina", "Infinite stamina", "Sprint and swim without tiring."),
            toggle("player.fast_run", "Fast run", "Sprint half again as fast.").new_test(),
            toggle("player.proof_bullet", "Bulletproof", "Guns don't hurt you."),
            toggle("player.proof_fire", "Fireproof", "Fire doesn't hurt you."),
            toggle("player.proof_explosion", "Explosion-proof", "Explosions don't hurt you."),
            toggle("player.proof_fall", "No fall damage", "Falls don't hurt you."),
            toggle("player.no_ragdoll", "No ragdoll", "You stay on your feet when hit.").new_test(),
            page("go.character", "Character", "Play as any ped in the game. Type to filter the list.", CHARACTER),
            Item::new(
                "player.relationship",
                "Relationship status",
                "Pin Jason & Lucia's relationship (1-4), or leave it to the story.",
                Kind::Choice(&RELATIONSHIP_LABELS),
            ),
            Item::new(
                "player.criminal",
                "Criminal status",
                "Pin Jason & Lucia's criminal profile (1-4), or leave it to the story.",
                Kind::Choice(&CRIMINAL_LABELS),
            ),
            Item::new(
                "player.wanted",
                "Wanted level",
                "Set the wanted level (0-6 stars); applies at once.",
                Kind::Number { min: 0.0, max: 6.0, step: 1.0, decimals: 0, suffix: "" },
            )
            .new_test(),
            Item::header("hdr.player.more", "More (v0.4.0)"),
            toggle("more.invisible", "Invisible", "Nobody sees you.").new_ok(),
            toggle("more.police_ignore", "Police ignore you", "The police look the other way.").new_test(),
            toggle("more.everyone_ignore", "Everyone ignores you", "Nobody reacts to you.").new_ok(),
            toggle("more.super_jump", "Super jump", "Jumps throw you high and far.").new_ok(),
            toggle("more.noclip", "Noclip", "Fly through anything: W/S along the view, Space/Ctrl up and down, Shift faster.").new_ok(),
            toggle("more.freeze", "Freeze in place", "You cannot be moved.").new_ok(),
            toggle("more.breath", "Long breath", "Stay under water far longer.").new_ok(),
            action("more.armour", "Refill vitals and armour", "Every vital (health, stamina, armour) to its maximum.").new_ok(),
            toggle("player.regen", "Health regen", "While on, your health refills by itself: 5% of your maximum every half second while you're hurt. The game's own health natives.").new_test(),
            page("go.attributes", "Attributes", "Lucia's and Jason's attribute ranks (gta6master's way).", ATTRIBUTES).new_test(),
        ],
        false,
    );
    pages[CHARACTER] = Page {
        title: "Character",
        items: character_items(),
        searchable: true,
        tab: true,
    };
    pages[WEAPONS_PAGE] = Page {
        title: "Weapons",
        items: weapon_items(),
        searchable: true,
        tab: true,
    };
    let extra = EXTRA_MODELS
        .get()
        .map(|v| v.iter().map(String::as_str).collect::<Vec<_>>())
        .unwrap_or_default();
    let split = by_class(vehicle_items(extra.into_iter()));
    let mut vehicles = current_vehicle_items();
    vehicles.extend(split.vehicles);
    pages[VEHICLES_PAGE] = Page {
        title: "Vehicles",
        items: vehicles,
        searchable: true,
        tab: true,
    };
    pages[MOTORBIKES_PAGE] = Page {
        title: "Motorbikes",
        items: split.motorbikes,
        searchable: true,
        tab: true,
    };
    pages[BOATS_PAGE] = Page {
        title: "Boats",
        items: split.boats,
        searchable: true,
        tab: true,
    };
    pages[AIRCRAFT_PAGE] = Page {
        title: "Aircraft",
        items: split.aircraft,
        searchable: true,
        tab: true,
    };
    pages[TELEPORT] = Page {
        title: "Teleport",
        items: vec![
            action(
                "world.waypoint",
                "Teleport to waypoint",
                "Takes you to the waypoint on your map. v0.5.4: while you drive a car, bike or truck it comes with you (also on Larp), and a boat is put on open water at the waypoint (it refuses if there is none). Not while you're a passenger, in an aircraft or a train. Adapted from kk-nice's pull request #18.",
            )
            .new_test(),
            action(
                "teleport.vehicle_waypoint",
                "Teleport vehicle to waypoint",
                "While you are driving a land vehicle (car, bike, motorcycle, truck; not a boat, aircraft or train): moves the vehicle with you inside to the nearest road node to your map waypoint, facing the road, on the ground, at speed 0. Says so if there is no waypoint, you are not driving a land vehicle, or no road is found (then it does not move you). Logged with tpveh: lines.",
            )
            .new_ok()
            .new_test(),
            action("teleport.save", "Save position", "Remember where you are."),
            action(
                "teleport.load",
                "Saved position",
                "Back to the remembered place.",
            ),
            action(
                "teleport.undo",
                "Undo teleport",
                "Back to where you were before your last teleport (any Teleport row). Press again to go back to where you undid it from. Moves you, not your vehicle.",
            )
            .new_test(),
            action("teleport.forward", "Forward 10 m", "A short hop forward."),
            action(
                "more.tp_fwd50",
                "Forward 50 m",
                "A long hop forward (the vehicle with you).",
            )
            .new_ok(),
            action("more.tp_up", "Up 10 m", "Straight up.").new_ok(),
            action("more.tp_down", "Down 10 m", "Straight down.").new_ok(),
            action(
                "more.tp_other",
                "Go to the other protagonist",
                "Next to Jason or Lucia, whoever you are not.",
            )
            .new_ok(),
            action(
                "more.bring_other",
                "Bring the other protagonist",
                "The other one to beside you.",
            )
            .new_ok(),
            action(
                "more.tp_save2",
                "Save position 2",
                "Remember this place in slot 2.",
            )
            .new_ok(),
            action("more.tp_load2", "Position 2", "Back to slot 2.").new_ok(),
            action(
                "more.tp_save3",
                "Save position 3",
                "Remember this place in slot 3.",
            )
            .new_ok(),
            action("more.tp_load3", "Position 3", "Back to slot 3.").new_ok(),
        ],
        searchable: false,
        tab: true,
    };
    let mut world = Vec::new();
    // v0.5.5: Clear area first (acedeeno's most-used row on this page).
    world.push(action(
        "world.clear_area",
        "Clear area",
        "Removes the traffic and people around you.",
    ));
    // v0.5.5 (acedeeno): traffic and pedestrians, each on/off with its own level, right after Clear area. Not kept in
    // the ini: every start both are on at Medium, the game's own density, and nothing is overridden until a row changes.
    world.extend([
        toggle(
            "more.traffic_on",
            "Traffic",
            "On: traffic cars as usual, at the Traffic level. Off: no traffic cars at all. On at every start (not kept in the ini).",
        )
        .new_test(),
        Item::new(
            "more.traffic_level",
            "Traffic level",
            "Low (0.3x), Medium (1x, the game's own) or High (2x) traffic, while Traffic is on. Medium at every start (not kept in the ini).",
            Kind::Choice(&LEVEL_LABELS),
        )
        .new_test(),
        toggle(
            "more.peds_on",
            "Pedestrians",
            "On: people walking about as usual, at the Pedestrian level. Off: no random people walking at all. On at every start (not kept in the ini).",
        )
        .new_test(),
        Item::new(
            "more.peds_level",
            "Pedestrian level",
            "Low (0.3x), Medium (1x, the game's own) or High (2x) people, while Pedestrians is on. Medium at every start (not kept in the ini).",
            Kind::Choice(&LEVEL_LABELS),
        )
        .new_test(),
    ]);
    for (id, label, hour) in TIMES {
        world.push(action(
            id,
            label,
            leak(format!("The time of day to {hour}:00.")),
        ));
    }
    world.extend([
        toggle("time.paused", "Freeze time", "The clock stands still."),
        page("go.weather", "Weather", "Pick the weather.", WEATHER),
        toggle("world.slow", "Slow motion", "Everything at 0.3 speed.").new_test(),
        action("world.skip_mission", "Skip mission", "Passes and skips the current story mission. Needs Allow mission script patches.").new_test(),
        toggle("world.skip_checkpoint", "Skip checkpoint on fail", "Always show Skip Checkpoint on the mission fail screen. Needs Allow mission script patches; waits for a mission.")
            .new_test(),
        action("world.skip_cutscene", "Skip cutscene", "Skips the current cutscene (forced when mission script patches are allowed).").new_test(),
        toggle(
            "world.mission_patches",
            "Allow mission script patches",
            "Needed by Skip mission and Skip checkpoint on fail (and lets Skip cutscene force one). The same switch as in Settings; off by default.",
        )
        .new_test(),
        page("go.time", "Time of day", "Any hour, an hour on or back, the PC's clock.", TIME),
        action("world.inspect", "Inspect", "Writes what the trainer sees of you and the world to ghst-trainer.log."),
        action("world.companion", "Spawn companion", "A person ahead of you, facing you."),
        action("world.prop", "Spawn prop", "A prop on the ground ahead of you."),
        action("world.look", "What am I looking at", "What lies straight ahead of you."),
        action("more.sunrise", "Sunrise", "The time of day to 6:00.").new_ok(),
        toggle("more.no_cops", "No random police", "No police cars on patrol.").new_ok(),
        toggle("more.no_trains", "No random trains", "No trains.").new_ok(),
        toggle("more.no_boats", "No random boats", "No boats.").new_ok(),
        toggle("more.peds_flee", "People flee", "Everyone runs from you.").new_ok(),
        Item::new("more.gravity", "Gravity", "Lighter gravity for everything.", Kind::Choice(&GRAVITY_LABELS)).new_test(),
        Item::new("more.rain", "Rain", "How hard it rains.", Kind::Number { min: 0.0, max: 1.0, step: 0.25, decimals: 2, suffix: "" }).new_ok(),
        Item::new("more.wind", "Wind", "Wind speed.", Kind::Number { min: 0.0, max: 12.0, step: 1.0, decimals: 0, suffix: " m/s" }).new_ok(),
        action("more.clear_effects", "Clear screen effects", "Removes screen filters.").new_ok(),
        action("more.stop_shake", "Stop camera shake", "Steadies the camera.").new_ok(),
        action("more.next_radio", "Next radio track", "Skips the song.").new_ok(),
        page("go.info", "Info", "Position, speed, health, wanted level and FPS.", INFO).new_ok(),
    ]);
    pages[WORLD] = Page {
        title: "World",
        items: world,
        searchable: false,
        tab: true,
    };
    pages[WEATHER] = Page {
        title: "Weather",
        items: vec![
            Item::new(
                "weather.type",
                "Weather",
                "Pick the weather; it stays until Natural.",
                Kind::Choice(&WEATHER_LABELS),
            ),
            action(
                "weather.natural",
                "Natural",
                "The weather follows its own cycle again.",
            ),
            toggle(
                "weather.freeze",
                "Freeze weather",
                "The weather does not change.",
            ),
        ],
        searchable: false,
        tab: false,
    };
    pages[TIME] = Page {
        title: "Time of day",
        items: vec![
            Item::new(
                "time.hour",
                "Hour",
                "Set the time of day. Not while the game is still loading.",
                Kind::Number {
                    min: 0.0,
                    max: 23.0,
                    step: 1.0,
                    decimals: 0,
                    suffix: ":00",
                },
            ),
            action("time.forward", "Hour forward", "One hour on."),
            action("time.back", "Hour back", "One hour back."),
            toggle(
                "time.system",
                "Sync with system",
                "The time of day follows the PC's clock.",
            ),
        ],
        searchable: false,
        tab: false,
    };
    pages[SETTINGS] = Page {
        title: "Settings",
        items: vec![
            Item::new(
                "menu.scale",
                "Menu size",
                "The menu's size against the picture's height.",
                Kind::Number {
                    min: 0.6,
                    max: 1.6,
                    step: 0.05,
                    decimals: 2,
                    suffix: "x",
                },
            ),
            Item::new(
                "menu.side",
                "Menu side",
                "Which side of the picture the menu sits on (top right by default).",
                Kind::Choice(&SIDE_LABELS),
            ),
            Item::new(
                "menu.opacity",
                "Panel opacity",
                "How solid the glass panel is. 90% keeps text readable on a bright scene.",
                Kind::Number {
                    min: 80.0,
                    max: 100.0,
                    step: 5.0,
                    decimals: 0,
                    suffix: "%",
                },
            ),
            Item::new(
                "menu.motion",
                "Motion",
                "Full plays every animation; Reduced skips all but the selection plate; Off jumps instantly.",
                Kind::Choice(&MOTION_LABELS),
            ),
            toggle(
                "settings.mission_patches",
                "Allow mission script patches",
                "Off by default. Skip mission and Skip checkpoint on fail patch story-script bytes and can clash with other mods.",
            ),
            toggle(
                "settings.previews",
                "Previews",
                "On by default. While a vehicle or weapon row is highlighted, a picture box under the menu shows it. Pictures are PNG or JPG files in ghst-previews\\vehicles\\<model> and ghst-previews\\weapons\\<name> beside the DLL. The picture pack is an optional separate download (ghst-previews.zip) on the release page: extract it into the mods folder so you get mods\\ghst-previews\\... The box itself spawns nothing (Ghost preview, below, is the in-world copy).",
            )
            .new_ok()
            .new_test(),
            toggle(
                "settings.ghost",
                "Ghost preview",
                "On by default. While you browse a spawn list (Vehicles, Motorbikes, Boats, Aircraft), a see-through, frozen copy of the highlighted vehicle stands in front of you: no collision, can't be hurt, never spins, only one at a time. It goes when you leave the list, close the menu, get in a vehicle, die or load, and when you spawn the real one. It is made directly, not with the game's vehicle cheat, so the vehicle you spawned last stays. Trains get none. Not kept in ghst-trainer.ini: it starts at its default every game start.",
            )
            .new_ok()
            .new_test(),
            action(
                "settings.badges",
                "Stars",
                "Green = new and checked. Orange = new or changed: test it in the game. Red = broken. Grey = pending (waiting on something). They can combine.",
            )
            .new_test(),
            action("settings.about", "About", "What this menu is."),
        ],
        searchable: false,
        tab: true,
    };
    pages[VEHICLE_MORE] = Page {
        title: "More vehicle options",
        items: vec![
        action("more.veh_fix_tyres", "Fix tyres", "Mends every burst tyre.").new_test(),
        toggle("more.veh_tyres", "Bulletproof tyres", "Tyres never burst.").new_ok(),
        toggle(
            "more.veh_autorepair",
            "Auto repair",
            "On every time the game starts (turn it off here and it stays off, kept as auto_repair in ghst-trainer.ini). Keeps the vehicle you're in fixed and unbreakable: repaired whenever it is damaged (at most once a second), invincible, tyres that can't burst. Your own god mode is separate and starts off.",
        )
        .new_ok()
        .new_test(),
        toggle("more.veh_invisible", "Invisible vehicle", "Nobody sees the vehicle you're in.").new_ok(),
        toggle("more.veh_seatbelt", "Seatbelt", "You never fall off a bike or out through the windscreen.").new_ok(),
        action("more.veh_doors_open", "Open doors", "Opens every door.").new_ok(),
        action("more.veh_doors_shut", "Shut doors", "Shuts every door.").new_ok(),
        action("more.veh_lock", "Lock doors", "Locks the vehicle.").new_ok(),
        action("more.veh_unlock", "Unlock doors", "Unlocks the vehicle.").new_ok(),
        toggle("more.veh_spawn_clean", "Clean spawned cars", "On by default. A car the trainer spawns comes out not stolen, owned by you, unlocked and with its tracker part removed, meant to let Paint & Spray register it (not yet confirmed in game). Test it: the log says what it read (lines start spawnclean:).").new_ok().new_test(),
        action("more.veh_remove_tracker", "Remove tracker", "Takes the tracker part off the vehicle you're in, and marks it not stolen and owned by you. Test it: check the tracker icon is gone.").new_ok().new_test(),
        action("more.veh_register", "Register vehicle", "Marks the vehicle you're in as yours: not stolen, owned by you, unlocked, tracker removed, and the game's ownership decorators set (worldsmith by worldsmithh's way). Since v0.5.5 it also links the vehicle to a garage record of the same model that you already own (the link My cars uses), because the earlier flags alone left the mod shop saying it isn't registered. If you own no car of that model there is no record to link. Untested, may not work. Logged with register: lines.").new_ok().new_test(),
        Item::new("more.veh_lights", "Lights", "Headlights normal, always on, or off (Off uses the earlier games' value; test it).", Kind::Choice(&LIGHT_LABELS)).new_test(),
        action("more.veh_windows_down", "Windows down", "Rolls every window down.").new_test(),
        action("more.veh_windows_up", "Windows up", "Rolls every window up.").new_test(),
        action("more.veh_jump", "Vehicle jump", "Throws the vehicle up and on.").new_ok(),
        action("more.veh_stop", "Instant stop", "Stops the vehicle dead.").new_ok(),
        Item::new("more.veh_power", "Power multiplier", "The game's cheat power increase for the vehicle you're in (1x is stock).", Kind::Number { min: 1.0, max: 50.0, step: 1.0, decimals: 0, suffix: "x" }).new_test(),
        Item::new("more.veh_speed_limit", "Top speed limit", "Caps the vehicle's speed; 0 is no limit.", Kind::Number { min: 0.0, max: 100.0, step: 5.0, decimals: 0, suffix: " m/s" }).new_test(),
        Item::new("more.veh_dirt", "Dirt", "How dirty the vehicle is (0 clean, 15 filthy).", Kind::Number { min: 0.0, max: 15.0, step: 1.0, decimals: 0, suffix: "" }).new_ok(),
        action("more.veh_enter_nearest", "Enter nearest vehicle", "Puts you in the driver's seat of the closest vehicle within 50 m.").new_ok(),
        action("more.veh_explode", "Explode vehicle", "Blows up the vehicle you're in (get out first).").new_ok(),
        toggle("more.nos", "NOS", "While on, hold the NOS key (Left Shift; nos_key in ghst-trainer.ini) in a vehicle to boost.").new_test(),
        Item::new("more.nos_strength", "NOS strength", "How hard NOS pushes.", Kind::Number { min: 1.0, max: 10.0, step: 1.0, decimals: 0, suffix: "" }).new_test(),
        toggle("more.juggernaut", "JUGGERNAUT", "While you are driving: your vehicle takes no damage and throws the cars it meets out of the way (within 8 m). v0.4.6: wakes a car before pushing it; the log says what it did.").new_test(),
        Item::new("more.juggernaut_strength", "JUGGERNAUT strength", "How hard other cars are thrown (used while JUGGERNAUT is on).", Kind::Number { min: 1.0, max: 10.0, step: 1.0, decimals: 0, suffix: "" }).new_test(),
        page("go.customize", "Customize", "Nitrous, performance, paint, tint, neon, wheels and rims for the vehicle you're in.", CUSTOMIZE).new_test(),
        Item::header("hdr.vehicle.mycars", "My cars"),
        action("garage.list", "List my cars", "Read-only: writes the cars you own (model, garage slot, record) and how many to ghst-trainer.log (lines start garage:), and says the count. Changes nothing. The way worldsmith by worldsmithh reads the garage, written anew for GHST.").new_ok().new_test(),
        action("garage.spawn_all", "Spawn all my cars around me", "Brings every car you own (up to 40) in a ring around you, spaced by how many there are, nose to the middle: a few a frame, each model loaded first. Each is made directly (as the ghost preview makes its car), so the car you spawned last stays, and is then linked to its garage record so it is your car with its look; where the game refuses the link it is still the same model. Clear my spawned cars removes them. Back up your save first.").new_ok().new_test(),
        action("garage.clear", "Clear my spawned cars", "Removes the cars Spawn all my cars around me made that are still there (not the one you're in). Your garage list is not touched.").new_ok().new_test(),
        Item::header("hdr.vehicle.fuel", "Fuel & gauges"),
        action("fuel.refuel", "Refuel", "Fills the tank of the vehicle you're in (the game's own fuel natives, Kerosene's way).").new_ok().new_test(),
        toggle("fuel.infinite", "Infinite fuel", "The tank of the vehicle you're in can't run down; the car you leave burns fuel again, and so does this one when you turn it off.").new_ok().new_test(),
        toggle("vehicle.speedo", "Speedometer", "While on, a small speed panel (mph) sits at the bottom right of the game while you're in a vehicle and the menu is closed. The game's own speed reading.").new_ok().new_test(),
        Item::header("hdr.vehicle.unlocks", "Unlocks"),
        action("unlock.all", "Unlock all car parts & weapons", "Opens the vehicle parts and the weapons and attachments the game keeps for a race, a challenge or the story, in the mod shops and gun stores (Octane's way: the game's own reward routine). Your challenges are not completed; paid-edition items are left alone. Tested only in Octane's simulator, not in the game: BACK UP YOUR SAVE FIRST. Loading a save locks them again.").new_ok().new_test(),
        toggle("unlock.keep", "Keep them unlocked", "While on, looks every 10 s and opens again what a loaded save locked. Off stops looking; what was opened stays until a save is loaded.").new_ok().new_test(),
        ],
        searchable: false,
        tab: false,
    };
    pages[CUSTOMIZE] = Page {
        title: "Customize",
        items: vec![
            toggle(
                "more.nitrous",
                "Nitrous",
                "Fits the game's nitrous part to the vehicle you're in and keeps it full while on (gta6master's way).",
            )
            .new_test(),
            Item::header("hdr.custom.performance", "Performance"),
            action("custom.max_all", "Max all performance", "Puts the best engine (Upgrade Stage 4) and transmission (Level 3) parts on the vehicle you're in. The game takes the part made for this car and refuses the others. Part ids: ViceHook; names: Kerosene.").new_ok().new_test(),
            Item::new("custom.engine", "Engine", "An engine part for the vehicle you're in, by number (many belong to one model's kit; the game refuses those that don't fit). Left and Right step, it goes on at once.", Kind::Choice(&ENGINE_LABELS)).new_ok().new_test(),
            Item::new("custom.transmission", "Transmission", "A transmission part for the vehicle you're in.", Kind::Choice(&TRANSMISSION_LABELS)).new_ok().new_test(),
            Item::new("custom.brakes", "Brakes", "A brake part for the vehicle you're in, by number (what each does hasn't been tried).", Kind::Choice(&BRAKE_LABELS)).new_ok().new_test(),
            Item::new("custom.suspension", "Suspension", "A suspension part for the vehicle you're in, by number (what each does hasn't been tried).", Kind::Choice(&SUSPENSION_LABELS)).new_ok().new_test(),
            Item::header("hdr.custom.cosmetics", "Cosmetics"),
            Item::new("custom.primary", "Primary colour", "The game's primary paint (premix) on the vehicle you're in; it replaces the paint there.", Kind::Choice(&PAINT_1_LABELS)).new_ok().new_test(),
            Item::new("custom.secondary", "Secondary colour", "The game's secondary paint (premix).", Kind::Choice(&PAINT_2_LABELS)).new_ok().new_test(),
            Item::new("custom.paint3", "Third colour", "The game's third paint (premix: trim or stripes on most cars).", Kind::Choice(&PAINT_3_LABELS)).new_ok().new_test(),
            Item::new("custom.tint", "Window tint", "The game's window tints.", Kind::Choice(&TINT_LABELS)).new_ok().new_test(),
            Item::new("custom.neon_colour", "Neon kit", "A neon kit in this colour on the vehicle you're in: the game's neon lights every zone at once. Seen on the car's part list in ViceHook's test; the glow itself isn't confirmed in a picture yet.", Kind::Choice(&NEON_LABELS)).new_ok().new_test(),
            Item::new("custom.wheels", "Wheel style", "The game's wheel styles (unnamed, by number).", Kind::Choice(&WHEEL_LABELS)).new_ok().new_test(),
            page("go.rims", "Rims", "Every rim the game has, by its shop name (475). Type to filter.", RIMS_PAGE).new_ok().new_test(),
            action("custom.random", "Random custom", "A random primary and secondary paint, tint, wheel style and rims.").new_ok().new_test(),
            action("custom.stock", "Stock", "Takes off the parts GHST put on the vehicle you're in since the game started. It can't bring back the factory look of parts changed outside GHST, and the game's remove native ignores some parts, which stay on. Untested, may not work.").new_test(),
            toggle("custom.neon_front", "Neon front", NEON_ZONE_HELP).new_test(),
            toggle("custom.neon_sides", "Neon sides", NEON_ZONE_HELP).new_test(),
            toggle("custom.neon_rear", "Neon rear", NEON_ZONE_HELP).new_test(),
            action("custom.light_colour", "Light colour", "Steps through the headlight tint parts of the vehicle you're in (the Headlight Tint slot). The v0.4.2 way crashed the game and is not used. Each press puts on the next part of this kind that this car's model has in its kits (the list is Octane's, MIT; the slot comes from the game, Kerosene's way, MIT), and takes off the one the last press put on. Untested, may not work: the game refuses some parts, and the log says which (custom: lines).").new_test(),
            action("custom.livery", "Livery", "Steps through the liveries and wraps. Each press puts on the next part of this kind that this car's model has in its kits (the list is Octane's, MIT; the slot comes from the game, Kerosene's way, MIT), and takes off the one the last press put on. Untested, may not work: the game refuses some parts, and the log says which (custom: lines).").new_test(),
            action("custom.body", "Body parts", "Steps through the bodywork, styling, fender, trunk and aero parts. Each press puts on the next part of this kind that this car's model has in its kits (the list is Octane's, MIT; the slot comes from the game, Kerosene's way, MIT), and takes off the one the last press put on. Untested, may not work: the game refuses some parts, and the log says which (custom: lines).").new_test(),
            action("custom.plates", "Plates", "Steps through the plate styles. Each press puts on the next part of this kind that this car's model has in its kits (the list is Octane's, MIT; the slot comes from the game, Kerosene's way, MIT), and takes off the one the last press put on. Untested, may not work: the game refuses some parts, and the log says which (custom: lines).").new_test(),
            action("custom.horn", "Horn", "Steps through the parts of this model whose names say horn. No menu in the comparison has a horn row and the game files name no horn slot, so this is a guess. Untested, may not work.").new_test(),
            action("custom.siren", "Siren", "Steps through the siren, light bar and siren sound parts; when the model has none, it tries Kerosene's four police siren parts (MIT). Kerosene fits those through the game's internal add routine because the add native refuses them outside a police kit, so they may not go on. Each press puts on the next part of this kind that this car's model has in its kits (the list is Octane's, MIT; the slot comes from the game, Kerosene's way, MIT), and takes off the one the last press put on. Untested, may not work: the game refuses some parts, and the log says which (custom: lines).").new_test(),
            action("custom.tires", "Tires", "Steps through the tires. Each press puts on the next part of this kind that this car's model has in its kits (the list is Octane's, MIT; the slot comes from the game, Kerosene's way, MIT), and takes off the one the last press put on. Untested, may not work: the game refuses some parts, and the log says which (custom: lines).").new_test(),
            action("custom.spoiler", "Spoiler", "Steps through the spoilers. Each press puts on the next part of this kind that this car's model has in its kits (the list is Octane's, MIT; the slot comes from the game, Kerosene's way, MIT), and takes off the one the last press put on. Untested, may not work: the game refuses some parts, and the log says which (custom: lines).").new_test(),
            action("custom.bumpers", "Bumpers", "Steps through the front and rear bumpers. Each press puts on the next part of this kind that this car's model has in its kits (the list is Octane's, MIT; the slot comes from the game, Kerosene's way, MIT), and takes off the one the last press put on. Untested, may not work: the game refuses some parts, and the log says which (custom: lines).").new_test(),
            action("custom.hood", "Hood", "Steps through the hoods. Each press puts on the next part of this kind that this car's model has in its kits (the list is Octane's, MIT; the slot comes from the game, Kerosene's way, MIT), and takes off the one the last press put on. Untested, may not work: the game refuses some parts, and the log says which (custom: lines).").new_test(),
            action("custom.skirts", "Side skirts", "Steps through the side skirts. Each press puts on the next part of this kind that this car's model has in its kits (the list is Octane's, MIT; the slot comes from the game, Kerosene's way, MIT), and takes off the one the last press put on. Untested, may not work: the game refuses some parts, and the log says which (custom: lines).").new_test(),
            action("custom.exhaust", "Exhaust", "Steps through the exhausts. Each press puts on the next part of this kind that this car's model has in its kits (the list is Octane's, MIT; the slot comes from the game, Kerosene's way, MIT), and takes off the one the last press put on. Untested, may not work: the game refuses some parts, and the log says which (custom: lines).").new_test(),
            action("custom.roof", "Roof", "Steps through the roofs. Each press puts on the next part of this kind that this car's model has in its kits (the list is Octane's, MIT; the slot comes from the game, Kerosene's way, MIT), and takes off the one the last press put on. Untested, may not work: the game refuses some parts, and the log says which (custom: lines).").new_test(),
            action("custom.interior", "Interior", "Steps through the interiors. Each press puts on the next part of this kind that this car's model has in its kits (the list is Octane's, MIT; the slot comes from the game, Kerosene's way, MIT), and takes off the one the last press put on. Untested, may not work: the game refuses some parts, and the log says which (custom: lines).").new_test(),
            action("custom.seats", "Seats", "Steps through the seats. Each press puts on the next part of this kind that this car's model has in its kits (the list is Octane's, MIT; the slot comes from the game, Kerosene's way, MIT), and takes off the one the last press put on. Untested, may not work: the game refuses some parts, and the log says which (custom: lines).").new_test(),
            action("custom.tail_tint", "Tail light tint", "Steps through the tail light tints. Each press puts on the next part of this kind that this car's model has in its kits (the list is Octane's, MIT; the slot comes from the game, Kerosene's way, MIT), and takes off the one the last press put on. Untested, may not work: the game refuses some parts, and the log says which (custom: lines).").new_test(),
            action("custom.pearlescent", "Pearlescent", "Steps through the pearlescent paints. Each press puts on the next part of this kind that this car's model has in its kits (the list is Octane's, MIT; the slot comes from the game, Kerosene's way, MIT), and takes off the one the last press put on. Untested, may not work: the game refuses some parts, and the log says which (custom: lines).").new_test(),
        ],
        searchable: false,
        tab: false,
    };
    pages[DRIVER_MOD_PAGE] = Page {
        title: "Driver Mod",
        items: driver_mod_items(),
        searchable: false,
        tab: false,
    };
    pages[RIMS_PAGE] = Page {
        title: "Rims",
        items: crate::parts_data::RIMS
            .iter()
            .map(|&(name, part)| {
                Item::new(
                    leak(format!("{RIM_PREFIX}{part:08X}")),
                    name,
                    "Puts these rims on the vehicle you're in (the game's add native). Type to filter.",
                    Kind::Action,
                )
                .new_ok()
                .new_test()
            })
            .collect(),
        searchable: true,
        tab: false,
    };
    pages[INFO] = Page {
        title: "Info",
        items: vec![
            action(
                "info.position",
                "Position",
                "Where you are, in the footer and the log.",
            )
            .new_ok(),
            action("info.speed", "Speed", "How fast you (or your vehicle) go.").new_ok(),
            action("info.health", "Health", "Your health of its maximum.").new_ok(),
            action(
                "info.wanted",
                "Wanted level",
                "Your wanted level and its maximum.",
            )
            .new_ok(),
            action(
                "info.fps",
                "FPS",
                "The game's updates per second, as the trainer counts them.",
            )
            .new_ok(),
        ],
        searchable: false,
        tab: false,
    };
    let mut attributes = Vec::new();
    for (c, who) in ["Lucia", "Jason"].iter().enumerate() {
        attributes.push(Item::header(leak(format!("hdr.attr.{c}")), who));
        for (a, name) in ATTRIBUTE_LABELS.iter().enumerate() {
            attributes.push(
                Item::new(
                    leak(format!("attr.{c}.{a}")),
                    name,
                    leak(format!(
                        "{who}'s {name} rank, 0-100 (character progress; applies at once)."
                    )),
                    Kind::Number {
                        min: 0.0,
                        max: 100.0,
                        step: 5.0,
                        decimals: 0,
                        suffix: "",
                    },
                )
                .new_test(),
            );
        }
    }
    pages[ATTRIBUTES] = Page {
        title: "Attributes",
        items: attributes,
        searchable: false,
        tab: false,
    };
    pages[MONEY] = Page {
        title: "Money",
        items: MONEY_PRESETS
            .iter()
            .map(|&(id, label, _)| {
                action(
                    id,
                    label,
                    "ONLINE/RISKY. Adds this much to your story cash right away, through the game's own inventory reward (gta6master's way). BACK UP YOUR SAVE FIRST. If the new total would go over the game's $20,000 wallet limit, the limit is lifted first (to $2,147,483,647), the same safe write as v0.4.9's No wallet limit: only when the entry holds $20,000 or the raised value. On unless money = no under [risky] in ghst-trainer.ini; story mode only; every step is logged (money: lines).",
                )
                .new_ok()
                .new_test()
            })
            .chain(std::iter::once(
                action(
                    "money.status",
                    "Wallet & bank status",
                    "Shows your cash on hand (wallet), stash, bank and total, read with the game's own balance getters (KillianG's gta6-mod-sdk, MIT; the getters' bytes are checked first). Read-only: it changes nothing, so it does not need money = yes.",
                )
                .new_ok()
                .new_test(),
            ))
            .chain(std::iter::once(Item::header("hdr.money.buckme", "BuckMe bank")))
            .chain(BUCKME_PRESETS.iter().map(|&(id, label, _)| {
                action(
                    id,
                    label,
                    "BACK UP YOUR SAVE FIRST. Pays this much into your BuckMe bank account through the game's own deposit (the transaction the game uses when you're paid: Octane's and Kerosene's way), never by writing the balance. What goes over the account's limit isn't added. Story mode only; off if money = no under [risky] in ghst-trainer.ini; logged with bank: lines.",
                )
                .new_ok()
                .new_test()
            }))
            .collect(),
        searchable: false,
        tab: false,
    };
    let _ = TABS;
    // v0.5.7: rows that likely can't work under SixM (6M) get the orange star and a note; none is disabled.
    crate::sixm::mark(&mut pages);
    pages
}

/// The backend: the menu's own settings, else the game actions.
pub struct Leonida {
    pub game: Box<dyn GameActions>,
}

impl Leonida {
    pub fn new(game: Box<dyn GameActions>) -> Leonida {
        Leonida { game }
    }
}

/// Rows the menu answers itself.
fn menus_own(id: Id) -> bool {
    id.starts_with("go.")
        || id.starts_with("drivermod.")
        || matches!(
            id,
            "menu.scale"
                | "menu.side"
                | "menu.opacity"
                | "menu.motion"
                | "settings.mission_patches"
                | "world.mission_patches"
                | "settings.previews"
                | "settings.ghost"
                | "vehicles.spawn_mode"
                | "settings.about"
                | "settings.badges"
        )
}

impl Backend for Leonida {
    fn value(&self, id: Id) -> Value {
        match id {
            "menu.scale" => Value::Number(f64::from(knobs::MENU_SCALE.get())),
            "menu.side" => {
                Value::Index(knobs::MENU_SIDE.load(std::sync::atomic::Ordering::Relaxed) as usize)
            }
            "menu.opacity" => Value::Number((f64::from(knobs::MENU_OPACITY.get()) * 100.0).round()),
            "menu.motion" => {
                Value::Index(knobs::MENU_MOTION.load(std::sync::atomic::Ordering::Relaxed) as usize)
            }
            "settings.mission_patches" | "world.mission_patches" => {
                Value::Bool(crate::config::mission_patches())
            }
            "weapons.pickup" => Value::Index(usize::from(crate::config::weapon_pickups())),
            "settings.previews" => {
                Value::Bool(knobs::PREVIEWS.load(std::sync::atomic::Ordering::Relaxed))
            }
            "settings.ghost" => Value::Bool(crate::config::ghost_preview()),
            "vehicles.spawn_mode" => Value::Index(usize::from(crate::config::spawn_inside())),
            id if menus_own(id) => Value::None,
            id => self.game.value(id),
        }
    }

    fn set(&mut self, id: Id, value: Value) -> Result<Option<String>, String> {
        let result = self.set_row(id, value);
        crate::sixm::note_apply(id, &result);
        result
    }

    fn available(&self, id: Id) -> Result<(), String> {
        if menus_own(id) {
            Ok(())
        } else {
            self.game.available(id)
        }
    }
}

impl Leonida {
    fn driver_mod_label(id: Id) -> Option<&'static str> {
        pages()
            .get(DRIVER_MOD_PAGE)?
            .items
            .iter()
            .find(|i| i.id == id)
            .map(|i| i.label)
    }

    fn set_row(&mut self, id: Id, value: Value) -> Result<Option<String>, String> {
        match (id, value) {
            ("settings.previews", Value::Bool(on)) => {
                knobs::PREVIEWS.store(on, std::sync::atomic::Ordering::Relaxed);
                return Ok(Some(format!("Previews {}.", if on { "on" } else { "off" })));
            }
            ("settings.ghost", Value::Bool(on)) => {
                crate::config::set_ghost_preview(on);
                knobs::log(&format!(
                    "ghost: Ghost preview {}",
                    if on { "on" } else { "off" }
                ));
                return Ok(Some(format!(
                    "Ghost preview {}.",
                    if on { "on" } else { "off" }
                )));
            }
            ("vehicles.spawn_mode", value) => {
                let inside = match value {
                    Value::Index(i) => i != 0,
                    Value::Bool(on) => on,
                    _ => !crate::config::spawn_inside(),
                };
                crate::config::set_spawn_inside(inside);
                knobs::log(&format!("spawnmode: {}", SPAWN_MODES[usize::from(inside)]));
                return Ok(Some(if inside {
                    "Spawn mode: Inside. You'll be put in the driver's seat with the engine running.".to_owned()
                } else {
                    "Spawn mode: In front. Vehicles appear in front of you.".to_owned()
                }));
            }
            ("menu.scale", Value::Number(v)) => knobs::MENU_SCALE.set(v as f32),
            ("menu.side", Value::Index(i)) => {
                knobs::MENU_SIDE.store(u8::from(i != 0), std::sync::atomic::Ordering::Relaxed);
            }
            ("menu.opacity", Value::Number(v)) => {
                let v = (v / 100.0).clamp(0.80, 1.0) as f32;
                knobs::MENU_OPACITY.set(v);
            }
            ("menu.motion", Value::Index(i)) => {
                knobs::MENU_MOTION.store(i.min(2) as u8, std::sync::atomic::Ordering::Relaxed);
            }
            ("settings.mission_patches" | "world.mission_patches", Value::Bool(on)) => {
                crate::config::set_mission_patches(on);
                return Ok(Some(if on {
                    "Mission script patches ON: Skip mission and Skip checkpoint on fail can patch story-script bytes now; they can clash with other mods.".to_owned()
                } else {
                    "Mission script patches off: Skip mission and Skip checkpoint on fail are dimmed again.".to_owned()
                }));
            }
            ("drivermod.status", _) => return Ok(Some(crate::driver_mod::status_line())),
            ("drivermod.open", _) => return crate::driver_mod::open_menu().map(Some),
            ("drivermod.get", _) => return Ok(Some(crate::driver_mod::get_line())),
            (id, _) if id.starts_with("drivermod.") => {
                let label = Self::driver_mod_label(id).unwrap_or("Driver Mod setting");
                return Ok(Some(crate::driver_mod::setting_line(label)));
            }
            ("settings.badges", _) => {
                return Ok(Some("Stars: green = new and checked, orange = new or changed (test it in the game), red = broken, grey = pending (waiting on something). They can combine.".into()));
            }
            ("settings.about", _) => {
                return Ok(Some(format!(
                    "GHST Trainer {}: VIper's trainer menu for VIctory-NVIDIA. F4 opens and closes it; arrows or the number pad move, Enter or 5 selects, Backspace or 0 goes back. Single player only. GPL-3.0-or-later.",
                    env!("CARGO_PKG_VERSION")
                )));
            }
            ("weapons.pickup", value) => {
                let on = match value {
                    crate::model::Value::Index(i) => i != 0,
                    crate::model::Value::Bool(on) => on,
                    _ => false,
                };
                return self
                    .game
                    .apply("weapons.pickup", crate::model::Value::Bool(on));
            }
            (id, value) if !menus_own(id) => return self.game.apply(id, value),
            _ => {}
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Badge;

    #[test]
    fn the_traffic_and_pedestrian_rows_follow_clear_area_with_orange_stars() {
        use crate::model::Badge;
        let p = pages();
        let ids: Vec<&str> = p[WORLD].items.iter().map(|i| i.id).collect();
        assert_eq!(
            &ids[..5],
            [
                "world.clear_area",
                "more.traffic_on",
                "more.traffic_level",
                "more.peds_on",
                "more.peds_level"
            ]
        );
        for id in &ids[1..5] {
            let item = p[WORLD].items.iter().find(|i| i.id == *id).unwrap();
            assert!(item.badge.has(Badge::TEST), "{id} has the orange star");
        }
        for id in [
            "more.population",
            "more.traffic",
            "more.peds",
            "more.no_npcs",
        ] {
            assert!(!ids.contains(&id), "{id} was replaced");
        }
        for id in ["more.no_cops", "more.no_trains", "more.no_boats"] {
            assert!(ids.contains(&id), "{id} stays");
        }
        assert_eq!(LEVEL_LABELS, ["Low", "Medium", "High"]);
    }

    #[test]
    fn the_driver_mod_entry_and_page_have_both_stars_and_answer_without_the_game() {
        let p = pages();
        let entry = p[VEHICLES_PAGE]
            .items
            .iter()
            .find(|i| i.id == "go.driver_mod")
            .unwrap();
        assert_eq!(entry.kind, Kind::Submenu(DRIVER_MOD_PAGE));
        assert!(entry.badge.has(Badge::NEW) && entry.badge.has(Badge::TEST));
        let items = &p[DRIVER_MOD_PAGE].items;
        for item in items {
            assert!(
                item.badge.has(Badge::NEW) && item.badge.has(Badge::TEST),
                "{} lacks both stars",
                item.id
            );
            assert!(!item.badge.has(Badge::PENDING), "{} is pending", item.id);
        }
        for id in [
            "drivermod.status",
            "drivermod.open",
            "drivermod.get",
            "drivermod.wheel_bindings",
        ] {
            assert!(items.iter().any(|i| i.id == id), "{id} missing");
        }
        let mut menu = Leonida::new(Box::new(crate::actions::NotYet));
        for item in items.iter().filter(|i| !i.header) {
            assert!(menu.available(item.id).is_ok(), "{} not available", item.id);
        }
        // Nothing installed on the box: the rows say so and nothing crashes.
        assert_eq!(
            crate::driver_mod::status().text(),
            "Driver Mod not installed, ViceHook not found"
        );
        let line = menu.set("drivermod.open", Value::None).unwrap_err();
        assert!(line.starts_with("Driver Mod not installed"), "{line}");
        let line = menu
            .set("drivermod.grip", Value::Index(0))
            .unwrap()
            .unwrap();
        assert!(line.contains("Driver Mod not installed"), "{line}");
        assert!(
            menu.set("drivermod.get", Value::None)
                .unwrap()
                .unwrap()
                .contains(crate::driver_mod::REPO)
        );
    }

    #[test]
    fn the_clean_car_rows_are_on_the_vehicle_page_with_both_stars() {
        use crate::model::Badge;
        let p = pages();
        for (id, label, kind) in [
            ("more.veh_spawn_clean", "Clean spawned cars", Kind::Toggle),
            ("more.veh_remove_tracker", "Remove tracker", Kind::Action),
            ("more.veh_register", "Register vehicle", Kind::Action),
        ] {
            let item = p[VEHICLE_MORE].items.iter().find(|i| i.id == id).unwrap();
            assert_eq!(item.label, label);
            assert_eq!(item.kind, kind);
            assert!(
                item.badge.has(Badge::NEW) && item.badge.has(Badge::TEST),
                "{id}"
            );
        }
    }

    #[test]
    fn the_neon_zones_are_enabled_with_orange_stars_and_the_neon_kit_is_orange() {
        use crate::model::Badge;
        let p = pages();
        let find = |id: &str| {
            p.iter()
                .flat_map(|p| p.items.iter())
                .find(|i| i.id == id)
                .unwrap()
        };
        for (id, label) in [
            ("custom.neon_front", "Neon front"),
            ("custom.neon_sides", "Neon sides"),
            ("custom.neon_rear", "Neon rear"),
        ] {
            let item = find(id);
            assert_eq!(item.label, label);
            assert!(
                item.badge.has(Badge::TEST) && !item.badge.has(Badge::PENDING),
                "{id}"
            );
        }
        let kit = find("custom.neon_colour");
        assert_eq!(kit.label, "Neon kit");
        assert!(
            kit.badge.has(Badge::NEW)
                && kit.badge.has(Badge::TEST)
                && !kit.badge.has(Badge::PENDING)
        );
        let light = find("custom.light_colour");
        assert!(
            light.badge.has(Badge::TEST)
                && !light.badge.has(Badge::PENDING)
                && !light.badge.has(Badge::BROKEN)
        );
        let ids: Vec<_> = p
            .iter()
            .flat_map(|p| p.items.iter())
            .map(|i| i.id)
            .collect();
        assert!(!ids.contains(&"more.neon") && !ids.contains(&"more.light_colour"));
    }

    #[test]
    fn god_mode_is_the_new_name_of_invincibility_and_set_cash_has_both_stars() {
        use crate::model::Badge;
        let p = pages();
        let find = |id: &str| {
            p.iter()
                .flat_map(|p| p.items.iter())
                .find(|i| i.id == id)
                .unwrap()
        };
        let god = find("player.god");
        assert_eq!(god.label, "God mode");
        assert!(god.badge.has(Badge::TEST));
        for (id, label, _) in MONEY_PRESETS {
            let row = find(id);
            assert_eq!(row.label, label);
            assert!(row.badge.has(Badge::NEW) && row.badge.has(Badge::TEST));
        }
        for gone in ["money.amount", "money.give", "money.set", "money.no_limit"] {
            assert!(
                !p.iter().flat_map(|p| p.items.iter()).any(|i| i.id == gone),
                "{gone} was removed from the Money page in v0.5.0"
            );
        }
        assert!(find("settings.badges").help.contains("Grey = pending"));
    }
    use crate::actions::NotYet;
    use crate::model::{Input, Menu};

    #[test]
    fn every_submenu_points_at_a_page_and_ids_are_unique() {
        let pages = pages();
        let mut ids = std::collections::HashSet::new();
        for p in &pages {
            assert!(!p.title.is_empty() && !p.items.is_empty(), "{}", p.title);
            for item in &p.items {
                assert!(ids.insert(item.id), "{} twice", item.id);
                if let Kind::Submenu(to) = item.kind {
                    assert!(to < pages.len());
                }
            }
        }
        let tabs: Vec<_> = pages.iter().filter(|p| p.tab).map(|p| p.title).collect();
        assert_eq!(
            tabs,
            [
                "Player",
                "Character",
                "Weapons",
                "Vehicles",
                "Motorbikes",
                "Boats",
                "Aircraft",
                "Teleport",
                "World",
                "Settings"
            ]
        );
        assert_eq!(pages.iter().filter(|p| p.tab).count(), TABS);
    }

    #[test]
    fn vipers_rows_are_there_in_vipers_order() {
        let p = pages();
        let labels = |i: usize| p[i].items.iter().map(|i| i.label).collect::<Vec<_>>();
        assert_eq!(
            labels(PLAYER)[..13],
            [
                // v0.5.5: acedeeno's most-used rows first, in his order.
                "God mode",
                "Never wanted",
                "Clear wanted level and heat",
                "Heal",
                "Infinite ammo",
                "Money (ONLINE/RISKY)",
                "Infinite stamina",
                "Fast run",
                "Bulletproof",
                "Fireproof",
                "Explosion-proof",
                "No fall damage",
                "No ragdoll"
            ]
        );
        let vehicles = labels(VEHICLES_PAGE);
        // v0.5.3: Spawn mode is the first row of the Vehicles tab.
        assert_eq!(vehicles[0], "Spawn mode");
        let vehicles = &vehicles[1..];
        assert_eq!(vehicles[0], "Current vehicle");
        assert_eq!(
            &vehicles[1..6],
            [
                "Flip upright",
                "Boost",
                "Invincible vehicle",
                "Engine",
                "More power"
            ]
        );
        assert_eq!(vehicles[6], "More vehicle options");
        // v0.5.10: Driver Mod follows More vehicle options; VIper's rows keep their order.
        assert_eq!(vehicles[7], "Driver Mod");
        assert_eq!(vehicles[8], "Spawn");
        assert_eq!(
            labels(WORLD)[..15],
            [
                // v0.5.5: Clear area first, then the four traffic and pedestrian rows.
                "Clear area",
                "Traffic",
                "Traffic level",
                "Pedestrians",
                "Pedestrian level",
                "Morning",
                "Noon",
                "Evening",
                "Night",
                "Freeze time",
                "Weather",
                "Slow motion",
                "Skip mission",
                "Skip checkpoint on fail",
                "Skip cutscene"
            ]
        );
        assert!(
            p[WEAPONS_PAGE].items.len() > 2 + WEAPONS.len(),
            "headers plus weapons"
        );
        assert_eq!(
            p[WEAPONS_PAGE].items.iter().filter(|i| !i.header).count(),
            // v0.5.5: plus Explosive bullets and One-shot kills, moved here from Player.
            // v0.5.5: plus Fully mod my gun.
            5 + WEAPON_SETS.len() + WEAPONS.len()
        );
        assert_eq!(
            p[VEHICLES_PAGE]
                .items
                .iter()
                .filter(|i| i.id.starts_with(MODEL_PREFIX))
                .count()
                + p[MOTORBIKES_PAGE]
                    .items
                    .iter()
                    .filter(|i| !i.header)
                    .count()
                + p[BOATS_PAGE].items.len()
                + p[AIRCRAFT_PAGE].items.len(),
            crate::catalog::VEHICLES.len()
        );
    }

    #[test]
    fn the_character_page_lists_vipers_three_then_every_ped() {
        let p = pages();
        let items = &p[CHARACTER].items;
        assert_eq!(items[0].id, "swap.lead");
        assert_eq!(items[1].id, "swap.nearest");
        assert_eq!(items[2].id, "ped.yourself");
        assert_eq!(items[3].label, "Jason");
        assert_eq!(ped_hash(items[3].id), Some(peds::JASON));
        assert_eq!(items[4].label, "Lucia");
        assert_eq!(items[5].label, "Mandy");
        assert_eq!(items[6].label, "Vicki");
        assert_eq!(ped_hash(items[6].id), Some(peds::VICKI));
        assert_eq!(
            items.len(),
            3 + PEDS.len(),
            "Switch, nearest, Yourself + every catalog ped, Jason/Lucia/Mandy/Vicki not repeated"
        );
        for item in &items[..7] {
            assert!(
                item.badge.has(crate::model::Badge::NEW)
                    && item.badge.has(crate::model::Badge::TEST),
                "{}",
                item.id
            );
        }
        assert!(p[CHARACTER].searchable);
        assert!(p[VEHICLES_PAGE].searchable && p[WEAPONS_PAGE].searchable);
        assert!(!p[PLAYER].searchable);
        let hashes: Vec<_> = items.iter().filter_map(|i| ped_hash(i.id)).collect();
        assert_eq!(
            hashes.len(),
            hashes
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len()
        );
    }

    #[test]
    fn no_boat_helicopter_or_plane_is_left_in_the_vehicles_tab_and_each_is_in_its_own() {
        use crate::classes::{AIRCRAFT, BOATS, Class, class_of};
        use crate::model::Badge;
        let p = pages();
        let models = |page: usize| -> Vec<&str> {
            p[page]
                .items
                .iter()
                .filter(|i| i.id.starts_with(MODEL_PREFIX))
                .map(|i| &i.id[MODEL_PREFIX.len()..])
                .collect()
        };
        let (mut cars, boats, air) = (
            models(VEHICLES_PAGE),
            models(BOATS_PAGE),
            models(AIRCRAFT_PAGE),
        );
        cars.extend(models(MOTORBIKES_PAGE));
        // What the game's category table says each of the 14 is (gta6master's export of it).
        let moved_boats = [
            "blade500",
            "clarion",
            "cretacean",
            "flatdeck",
            "fortune",
            "hemming",
            "nepa",
            "rhode",
            "tao",
            "torlan",
        ];
        let moved_air = ["216cstreamer", "crake", "dzy200", "dzy80"];
        for m in moved_boats {
            assert!(boats.contains(&m), "{m} is not in the Boats tab");
        }
        for m in moved_air {
            assert!(air.contains(&m), "{m} is not in the Aircraft tab");
        }
        assert!(!BOATS.is_empty() && !AIRCRAFT.is_empty());
        for m in &cars {
            assert_eq!(class_of(m), Class::Land, "{m} is in the Vehicles tab");
        }
        assert!(boats.iter().all(|m| class_of(m) == Class::Boat));
        assert!(
            air.iter()
                .all(|m| matches!(class_of(m), Class::Aircraft { .. }))
        );
        assert_eq!(boats.len(), BOATS.len());
        assert_eq!(air.len(), AIRCRAFT.len());
        for m in MOVED_IN_V0_4_8 {
            assert!(!cars.contains(&m), "{m} still in the Vehicles tab");
            let item = p
                .iter()
                .flat_map(|p| p.items.iter())
                .find(|i| i.id[MODEL_PREFIX.len()..] == *m)
                .unwrap_or_else(|| panic!("{m} is in neither the Boats nor the Aircraft tab"));
            assert!(item.badge.has(Badge::TEST), "{m} is not starred orange");
        }
    }

    #[test]
    fn boats_and_aircraft_have_their_own_pages() {
        use crate::classes::{AIRCRAFT, BOATS};
        let p = pages();
        assert_eq!(p[BOATS_PAGE].items.len(), BOATS.len());
        assert_eq!(p[AIRCRAFT_PAGE].items.len(), AIRCRAFT.len());
        assert!(
            p[BOATS_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.dibnah" && i.label == "Calder Dibnah")
        );
        assert!(
            p[BOATS_PAGE]
                .items
                .iter()
                .all(|i| i.help.contains("open water"))
        );
        assert!(
            p[AIRCRAFT_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.buzzard")
        );
        assert!(
            !p[VEHICLES_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.dibnah" || i.id == "model.buzzard")
        );
        assert!(
            p[VEHICLES_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.trailerboats1")
        );
    }

    #[test]
    fn vehicle_and_weapon_rows_carry_what_the_title_needs() {
        let items = vehicle_items(["  Sanchez ", "mycar", "", "MYCAR"].into_iter());
        assert_eq!(items[0].id, "model.sanchez");
        assert_eq!(
            items[0].label, "sanchez",
            "the user's own list shows its names"
        );
        assert_eq!(items[1].id, "model.mycar");
        assert_eq!(
            items.iter().filter(|i| i.id == "model.sanchez").count(),
            1,
            "no repeat from the built-in list"
        );
        assert_eq!(items.len(), VEHICLES.len() + 1);
        let airbus = items.iter().find(|i| i.id == "model.airbus").unwrap();
        assert_eq!(airbus.label, "Whiffler Airport Bus");
        let duke = weapon_items()
            .into_iter()
            .find(|i| i.label == "Duke 1922")
            .unwrap();
        assert_eq!(weapon_hash(duke.id), Some(0x6370_1876));
        assert_eq!(weapon_hash("weapon.zz"), None);
        assert_eq!(weapon_hash("model.x"), None);
    }

    #[test]
    fn game_features_say_why_they_are_not_there() {
        let mut b = Leonida::new(Box::new(NotYet));
        let mut m = Menu::new(pages(), 11);
        m.handle(Input::Toggle, &mut b);
        let v = m.view(&b);
        assert_eq!(v.caption, "Player");
        assert_eq!(v.tab, PLAYER);
        // v0.5.8: never greyed out; while the game is still loading, no star either
        assert!(v.rows[0].enabled && v.rows[0].badge == pages()[0].items[0].badge);
        assert!(v.footer_warns && v.footer.contains("ghst-trainer.log"));
        m.handle(Input::Select, &mut b);
        assert!(m.view(&b).footer.starts_with("Not available"));
    }

    #[test]
    fn the_menus_own_rows_work_without_the_game() {
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        knobs::MENU_SCALE.set(1.0);
        let mut b = Leonida::new(Box::new(NotYet));
        assert!(b.available("menu.scale").is_ok());
        b.set("menu.scale", Value::Number(1.25)).unwrap();
        assert_eq!(b.value("menu.scale"), Value::Number(1.25));
        knobs::MENU_SCALE.set(1.0);
        assert!(
            b.set("settings.about", Value::None)
                .unwrap()
                .unwrap()
                .contains("F4")
        );
    }

    #[test]
    fn the_mission_patches_toggle_really_turns_them_on_and_off() {
        // v0.3.1 bug: the Settings toggle fell through to nothing, so Skip mission and Skip checkpoint stayed
        // dimmed whatever was picked (only the ini key worked).
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut b = Leonida::new(Box::new(NotYet));
        let line = b
            .set("settings.mission_patches", Value::Bool(true))
            .unwrap()
            .unwrap();
        assert!(crate::config::mission_patches());
        assert_eq!(b.value("settings.mission_patches"), Value::Bool(true));
        assert!(line.contains("Skip mission"), "{line}");
        b.set("settings.mission_patches", Value::Bool(false))
            .unwrap();
        assert!(!crate::config::mission_patches());
    }
}

#[cfg(test)]
mod duplicate_tests {
    use super::*;
    use crate::catalog::{VEHICLES, WEAPONS};
    use crate::peds::PEDS;
    use std::collections::HashMap;

    fn dups<T: std::hash::Hash + Eq + std::fmt::Debug + Clone>(
        items: impl Iterator<Item = T>,
    ) -> Vec<T> {
        let mut seen = HashMap::new();
        for i in items {
            *seen.entry(i).or_insert(0usize) += 1;
        }
        seen.into_iter()
            .filter(|(_, n)| *n > 1)
            .map(|(k, _)| k)
            .collect()
    }

    #[test]
    fn no_spawn_list_has_a_duplicate_hash_or_name() {
        assert_eq!(
            dups(VEHICLES.iter().map(|(_, m)| m.to_ascii_lowercase())),
            Vec::<String>::new(),
            "vehicle models"
        );
        assert_eq!(
            dups(VEHICLES.iter().map(|(n, _)| n.to_ascii_lowercase())),
            Vec::<String>::new(),
            "vehicle names"
        );
        assert_eq!(
            dups(WEAPONS.iter().map(|w| w.hash)),
            Vec::<u32>::new(),
            "weapon hashes"
        );
        assert_eq!(
            dups(WEAPONS.iter().map(|w| w.name.to_ascii_lowercase())),
            Vec::<String>::new(),
            "weapon names"
        );
        assert_eq!(
            dups(PEDS.iter().map(|p| p.hash)),
            Vec::<u64>::new(),
            "ped hashes"
        );
        assert_eq!(
            dups(PEDS.iter().map(|p| p.model.to_ascii_lowercase())),
            Vec::<String>::new(),
            "ped models"
        );
    }

    #[test]
    fn no_page_has_a_duplicate_row_label_or_id() {
        for page in pages() {
            // Labels are unique within a group (between two headers): the Attributes page lists the same four
            // attribute names under "Lucia" and under "Jason", which are different rows.
            let grouped = page.items.iter().scan(0usize, |g, i| {
                if i.header {
                    *g += 1;
                }
                Some((*g, i))
            });
            let labels = dups(
                grouped
                    .filter(|(_, i)| !i.header)
                    .map(|(g, i)| (g, i.label.to_ascii_lowercase())),
            );
            assert!(
                labels.is_empty(),
                "{}: duplicate row labels {labels:?}",
                page.title
            );
            let ids = dups(page.items.iter().map(|i| i.id));
            assert!(ids.is_empty(), "{}: duplicate row ids {ids:?}", page.title);
        }
    }

    /// v0.5.1: the spawn tabs (Vehicles with its class headers, Motorbikes, Boats, Aircraft) list every catalog model
    /// exactly once, each under the header of its game class, and no label twice on a tab.
    #[test]
    fn every_vehicle_is_listed_once_under_its_class() {
        use crate::classes::{Group, group_of};
        let p = pages();
        let spawn = [VEHICLES_PAGE, MOTORBIKES_PAGE, BOATS_PAGE, AIRCRAFT_PAGE];
        let mut all = Vec::new();
        for &page in &spawn {
            let mut header: Option<&str> = None;
            let mut labels = Vec::new();
            for i in &p[page].items {
                if i.header {
                    header = Some(i.id);
                    continue;
                }
                let Some(model) = i.id.strip_prefix(MODEL_PREFIX) else {
                    continue;
                };
                all.push(model);
                labels.push(i.label.to_ascii_lowercase());
                match group_of(model) {
                    Some(g) => {
                        assert_eq!(header, Some(g.id()), "{model} under the wrong header");
                        assert_eq!(
                            page == MOTORBIKES_PAGE,
                            g.motorbike(),
                            "{model} on the wrong tab"
                        );
                    }
                    None => assert!(
                        page == BOATS_PAGE || page == AIRCRAFT_PAGE,
                        "{model} has no class"
                    ),
                }
            }
            assert_eq!(
                dups(labels.into_iter()),
                Vec::<String>::new(),
                "{}: duplicate labels",
                p[page].title
            );
        }
        assert_eq!(
            dups(all.iter().copied()),
            Vec::<&str>::new(),
            "a model on two tabs or twice"
        );
        assert_eq!(all.len(), VEHICLES.len());
        for (_, m) in VEHICLES {
            assert!(all.contains(&m), "{m} missing");
        }
        // Each header once, and only with rows under it.
        for &page in &spawn {
            let headers: Vec<&str> = p[page]
                .items
                .iter()
                .filter(|i| i.header)
                .map(|i| i.id)
                .collect();
            assert_eq!(dups(headers.iter().copied()), Vec::<&str>::new());
        }
        let count = |g: Group| {
            VEHICLES
                .iter()
                .filter(|(_, m)| group_of(m) == Some(g))
                .count()
        };
        assert_eq!(count(Group::Motorcycles) + count(Group::Bicycles), 27);
        assert_eq!(
            p[MOTORBIKES_PAGE]
                .items
                .iter()
                .filter(|i| !i.header)
                .count(),
            27
        );
        assert_eq!(count(Group::Exotic), 7);
        assert_eq!(count(Group::Regular), 52);
    }

    #[test]
    fn a_listed_model_the_catalog_lacks_goes_under_your_list() {
        let split = by_class(vehicle_items(["mycar", "sanchez"].into_iter()));
        assert_eq!(split.vehicles[0].id, "hdr.cars.yours");
        assert_eq!(split.vehicles[1].id, "model.mycar");
        assert!(split.vehicles.iter().all(|i| i.id != "model.sanchez"));
        assert!(split.motorbikes.iter().any(|i| i.id == "model.sanchez"));
    }

    #[test]
    fn the_money_page_is_the_eight_presets_and_the_status() {
        let p = pages();
        let money = p.iter().find(|p| p.title == "Money").unwrap();
        let labels: Vec<&str> = money.items.iter().map(|i| i.label).collect();
        assert_eq!(
            labels,
            [
                "+$10,000",
                "+$20,000",
                "+$30,000",
                "+$40,000",
                "+$100,000",
                "+$200,000",
                "+$500,000",
                "+$1,000,000",
                "Wallet & bank status",
                "BuckMe bank",
                "+$10,000 to BuckMe",
                "+$100,000 to BuckMe",
                "+$1,000,000 to BuckMe",
                "+$10,000,000 to BuckMe"
            ]
        );
    }

    #[test]
    fn the_v0_5_4_rows_are_there_once_orange_and_name_no_hotkey() {
        use crate::model::Badge;
        let p = pages();
        let all: Vec<&Item> = p.iter().flat_map(|p| p.items.iter()).collect();
        let find = |id: &str| -> &Item {
            let hits: Vec<_> = all.iter().filter(|i| i.id == id).collect();
            assert_eq!(hits.len(), 1, "{id}");
            hits[0]
        };
        let orange = [
            "bank.add.10000",
            "bank.add.100000",
            "bank.add.1000000",
            "bank.add.10000000",
            "custom.max_all",
            "custom.engine",
            "custom.transmission",
            "custom.brakes",
            "custom.suspension",
            "custom.primary",
            "custom.secondary",
            "custom.paint3",
            "custom.tint",
            "custom.neon_colour",
            "custom.wheels",
            "go.rims",
            "custom.random",
            "unlock.all",
            "unlock.keep",
            "garage.list",
            "garage.spawn_all",
            "garage.clear",
            "fuel.refuel",
            "fuel.infinite",
            "vehicle.speedo",
            "player.regen",
            "teleport.undo",
            "world.waypoint",
        ];
        for id in orange {
            let item = find(id);
            assert!(item.badge.has(Badge::TEST), "{id} is not orange");
            for key in ["(F", "Shift+", "Ctrl+", "Hotkey"] {
                assert!(
                    !item.label.contains(key) && !item.help.contains(key),
                    "{id} names a hotkey"
                );
            }
        }
        for id in [
            "custom.stock",
            "custom.livery",
            "custom.body",
            "custom.plates",
            "custom.horn",
            "custom.siren",
            "custom.tires",
            "custom.spoiler",
            "custom.bumpers",
            "custom.hood",
            "custom.skirts",
            "custom.exhaust",
            "custom.roof",
            "custom.interior",
            "custom.seats",
            "custom.tail_tint",
            "custom.pearlescent",
        ] {
            let item = find(id);
            assert!(
                item.badge.has(Badge::TEST) && !item.badge.has(Badge::PENDING),
                "{id} is enabled with an orange star"
            );
            assert!(
                item.help.contains("may not work"),
                "{id} says it may not work"
            );
        }
        assert!(
            find("bank.add.10000")
                .help
                .starts_with("BACK UP YOUR SAVE FIRST")
        );
        assert!(find("unlock.all").help.contains("BACK UP YOUR SAVE FIRST"));
        let rims: Vec<_> = p[RIMS_PAGE].items.iter().collect();
        assert_eq!(rims.len(), crate::parts_data::RIMS.len());
        assert!(
            rims.iter()
                .all(|i| crate::kit::rim_part(i.id).is_some() && i.badge.has(Badge::TEST))
        );
        assert!(p[RIMS_PAGE].searchable);
    }

    #[test]
    fn no_two_rows_share_an_id_and_only_the_known_labels_repeat() {
        let pages = pages();
        let rows: Vec<&Item> = pages.iter().flat_map(|p| p.items.iter()).collect();
        let mut ids: Vec<&str> = rows.iter().map(|i| i.id).collect();
        ids.sort_unstable();
        let before = ids.len();
        ids.dedup();
        assert_eq!(before, ids.len(), "two rows share an id");
        // The labels that repeat on purpose (a different thing each time, or the same switch kept in two places):
        // Wanted level (set / read-out), Engine (on-off / part), Weather (page / choice), Allow mission script
        // patches (World and Settings: one switch), and the attribute names of Lucia and Jason (+ Health read-out).
        let known = [
            "Wanted level",
            "Engine",
            "Weather",
            "Allow mission script patches",
            "Health",
            "Stamina",
            "Melee",
            "Focus",
        ];
        let mut seen = std::collections::HashMap::<&str, usize>::new();
        for r in rows.iter().filter(|r| !r.header) {
            *seen.entry(r.label).or_default() += 1;
        }
        let repeated: Vec<&&str> = seen
            .iter()
            .filter(|(l, n)| **n > 1 && !known.contains(l))
            .map(|(l, _)| l)
            .collect();
        assert!(
            repeated.is_empty(),
            "a label repeats that is not on the list: {repeated:?}"
        );
    }
    #[test]
    fn the_most_used_rows_are_at_the_top_of_their_pages_and_the_rest_keep_their_order() {
        use crate::model::Badge;
        let p = pages();
        let labels = |i: usize| p[i].items.iter().map(|i| i.label).collect::<Vec<_>>();
        let ids = |i: usize| p[i].items.iter().map(|i| i.id).collect::<Vec<_>>();
        // Player: his eight first, then the others in their old order, without the two moved weapon rows.
        assert_eq!(
            labels(PLAYER)[..8],
            [
                "God mode",
                "Never wanted",
                "Clear wanted level and heat",
                "Heal",
                "Infinite ammo",
                "Money (ONLINE/RISKY)",
                "Infinite stamina",
                "Fast run"
            ]
        );
        assert_eq!(
            ids(PLAYER)[8..],
            [
                "player.proof_bullet",
                "player.proof_fire",
                "player.proof_explosion",
                "player.proof_fall",
                "player.no_ragdoll",
                "go.character",
                "player.relationship",
                "player.criminal",
                "player.wanted",
                "hdr.player.more",
                "more.invisible",
                "more.police_ignore",
                "more.everyone_ignore",
                "more.super_jump",
                "more.noclip",
                "more.freeze",
                "more.breath",
                "more.armour",
                "player.regen",
                "go.attributes"
            ]
        );
        // Weapons: the two moved rows first, same ids, orange star, then the old rows.
        assert_eq!(
            labels(WEAPONS_PAGE)[..5],
            [
                "Explosive bullets",
                "One-shot kills",
                "Fully mod my gun",
                "Give to",
                "Give loadout"
            ]
        );
        assert_eq!(ids(WEAPONS_PAGE)[..2], ["more.explosive", "more.one_shot"]);
        for item in &p[WEAPONS_PAGE].items[..2] {
            assert!(
                item.badge.has(Badge::TEST),
                "{} has the orange star",
                item.label
            );
            assert!(item.pinned, "{} stays while a filter is typed", item.label);
        }
        assert!(
            !ids(PLAYER).contains(&"more.explosive") && !ids(PLAYER).contains(&"more.one_shot")
        );
        // Each moved row is there once in the whole menu.
        let all: Vec<&str> = p
            .iter()
            .flat_map(|p| p.items.iter().map(|i| i.id))
            .collect();
        assert_eq!(all.iter().filter(|id| **id == "more.explosive").count(), 1);
        assert_eq!(all.iter().filter(|id| **id == "more.one_shot").count(), 1);
        // Teleport: Teleport to waypoint first (it already was).
        assert_eq!(labels(TELEPORT)[0], "Teleport to waypoint");
        // World: Clear area first.
        assert_eq!(labels(WORLD)[0], "Clear area");
    }
}
