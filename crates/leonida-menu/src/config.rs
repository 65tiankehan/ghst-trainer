//! `ghst-trainer.ini` beside the DLL: the menu's saved settings and what Give loadout uses (VIper's `[mod]` settings
//! `weapons` and `ammo`). Every line is optional; what does not read is left at its default and said in the log.
//!
//! v0.5.3 (acedeeno): the action hotkeys are gone (Vodka uses F5-F10 itself). An old file's `[keys]` lines and its
//! `[trainer] vehicle` (F5's vehicle) are skipped quietly: [`Config::old_hotkeys`] is set and the DLL logs one line.
//!
//! ```ini
//! [trainer]
//! weapons = Duke 1922, 0x77080F3E
//! ammo = 250
//! spawn_mode = front
//! ```

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::catalog::WEAPONS;

/// The file's name, beside the DLL.
pub const FILE_NAME: &str = "ghst-trainer.ini";

/// VIper's default ammo with a weapon.
pub const DEFAULT_AMMO: u32 = 250;

/// Give loadout's weapons when none are set (VIper has no default; these are its example's two and three more): Duke 1922,
/// Wortham W-14, Kozlov KZ-59, Fortune & Son Moreland 850, Wortham W-10.
pub const DEFAULT_LOADOUT: [u32; 5] = [
    0x6370_1876,
    0x7708_0F3E,
    0x5DD5_E66D,
    0xF238_661C,
    0x241C_85A2,
];

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// The file still had v0.5.2's `[keys]` hotkey lines or F5's `vehicle`: skipped, logged once.
    pub old_hotkeys: bool,
    /// Item hashes, given in this order.
    pub weapons: Vec<u32>,
    pub ammo: u32,
    /// Weapons are dropped as pickups instead of put in the inventory.
    pub weapon_pickups: bool,
    /// Vehicles tab > Spawn mode (v0.5.3): put the player in the driver's seat of a spawned vehicle, engine on.
    pub spawn_inside: bool,
    /// Settings > Ghost preview (v0.5.3, on by default): a see-through copy of the highlighted vehicle row.
    pub ghost_preview: bool,
    pub menu_side: u8,
    pub panel_opacity: f32,
    pub motion: u8,
    /// Off by default: Skip mission / Skip checkpoint patch story scripts and can clash with other mods.
    pub mission_patches: bool,
    /// Optional 64-bit model hash for World > Spawn companion (0: copy a nearby ped, or the player).
    pub companion: u64,
    /// Optional 64-bit model hash for World > Spawn prop (0: copy a nearby prop).
    pub prop: u64,
    /// The key held for NOS (a virtual-key code; Left Shift by default).
    pub nos_key: u8,
    /// `[risky] money`: Player > Money may call the game's inventory reward (ONLINE/RISKY). On by default since
    /// v0.5.0 (a missing ini or a missing key); only `money = no` turns it off.
    pub money: bool,
    /// Vehicles > More vehicle options > Auto repair (v0.5.5): on every start; a missing key means on, only
    /// `auto_repair = no` keeps it off.
    pub auto_repair: bool,
    /// v0.5.5 (acedeeno): the file has a key a menu row used to save (spawn_mode, ghost_preview, menu_side,
    /// panel_opacity, motion, mission_patches, weapon_pickups). It is not read: every row starts at its built-in
    /// default. The DLL logs one line about it.
    pub ignored_menu_keys: bool,
}

/// NOS's key when none is set: Left Shift.
pub const DEFAULT_NOS_KEY: u8 = 0xA0;

impl Default for Config {
    fn default() -> Config {
        Config {
            old_hotkeys: false,
            weapons: DEFAULT_LOADOUT.to_vec(),
            ammo: DEFAULT_AMMO,
            weapon_pickups: false,
            spawn_inside: false,
            ghost_preview: true,
            menu_side: 0,
            panel_opacity: 0.90,
            motion: 0,
            mission_patches: false,
            companion: 0,
            prop: 0,
            nos_key: DEFAULT_NOS_KEY,
            money: true,
            auto_repair: true,
            ignored_menu_keys: false,
        }
    }
}

/// A weapon by its 32-bit hash (`0x...`) or the name the game shows (any case).
fn weapon(text: &str) -> Option<u32> {
    let t = text.trim();
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        return u32::from_str_radix(&hex.replace('_', ""), 16).ok();
    }
    WEAPONS
        .iter()
        .find(|w| w.name.eq_ignore_ascii_case(t))
        .map(|w| w.hash)
}

/// The settings in `text`, and a note for each line that was not used.
pub fn parse(text: &str) -> (Config, Vec<String>) {
    let mut config = Config::default();
    let mut notes = Vec::new();
    let mut section = String::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.split(['#', ';']).next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let at = format!("{FILE_NAME} line {}", n + 1);
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.trim().to_ascii_lowercase();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            notes.push(format!("{at}: not `name = value`"));
            continue;
        };
        let (key, value) = (key.trim().to_ascii_lowercase(), value.trim());
        match (section.as_str(), key.as_str()) {
            // v0.5.2's hotkeys and F5's vehicle: removed in v0.5.3, skipped without a note.
            ("keys", _) | ("trainer", "vehicle") => config.old_hotkeys = true,
            ("trainer", "weapons") => {
                let mut list = Vec::new();
                for part in value.split(',').filter(|p| !p.trim().is_empty()) {
                    match weapon(part) {
                        Some(hash) => list.push(hash),
                        None => notes.push(format!("{at}: {:?} is not a weapon", part.trim())),
                    }
                }
                if !list.is_empty() {
                    config.weapons = list;
                }
            }
            ("trainer", "ammo") => match value.parse::<u32>() {
                Ok(ammo) => config.ammo = ammo.min(9999),
                Err(_) => notes.push(format!("{at}: ammo {value:?} is not a number")),
            },
            ("trainer", "weapon_pickups") => config.ignored_menu_keys = true,
            ("trainer", "spawn_mode") => config.ignored_menu_keys = true,
            ("trainer", "ghost_preview") => config.ignored_menu_keys = true,
            ("trainer", "menu_side") => config.ignored_menu_keys = true,
            ("trainer", "panel_opacity") => config.ignored_menu_keys = true,
            ("trainer", "motion") => config.ignored_menu_keys = true,
            ("trainer", "mission_patches") => config.ignored_menu_keys = true,
            ("trainer", "nos_key") => match value.to_ascii_lowercase().as_str() {
                "shift" | "lshift" | "left shift" => config.nos_key = DEFAULT_NOS_KEY,
                "ctrl" | "lctrl" | "left ctrl" => config.nos_key = 0xA2,
                "alt" | "lalt" | "left alt" => config.nos_key = 0xA4,
                "caps" | "capslock" => config.nos_key = 0x14,
                v if v.len() == 1 && v.as_bytes()[0].is_ascii_alphanumeric() => {
                    config.nos_key = v.as_bytes()[0].to_ascii_uppercase()
                }
                _ => notes.push(format!(
                    "{at}: nos_key {value:?} is not shift, ctrl, alt, caps or a letter"
                )),
            },
            ("trainer", "auto_repair") => match parse_bool(value) {
                Some(on) => config.auto_repair = on,
                None => notes.push(format!("{at}: auto_repair {value:?} is not on or off")),
            },
            ("risky", "money") => match parse_bool(value) {
                Some(on) => config.money = on,
                None => notes.push(format!("{at}: money {value:?} is not on or off")),
            },
            ("trainer", "companion") => match parse_model_hash(value) {
                Some(h) => config.companion = h,
                None => notes.push(format!(
                    "{at}: companion {value:?} is not a model hash or ped name"
                )),
            },
            ("trainer", "prop") => match parse_model_hash(value) {
                Some(h) => config.prop = h,
                None => notes.push(format!("{at}: prop {value:?} is not a model hash")),
            },
            _ => notes.push(format!("{at}: [{section}] {key} is not a setting")),
        }
    }
    (config, notes)
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

/// A 64-bit model hash (`0x...`) or a Character-page ped name.
fn parse_model_hash(value: &str) -> Option<u64> {
    let t = value.trim();
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        return u64::from_str_radix(&hex.replace('_', ""), 16).ok();
    }
    if let Ok(n) = t.parse::<u64>() {
        return Some(n);
    }
    crate::peds::PEDS
        .iter()
        .find(|p| p.name.eq_ignore_ascii_case(t))
        .map(|p| p.hash)
}

static INI_PATH: OnceLock<PathBuf> = OnceLock::new();
static WEAPON_PICKUPS: AtomicBool = AtomicBool::new(false);
static MISSION_PATCHES: AtomicBool = AtomicBool::new(false);
static SPAWN_INSIDE: AtomicBool = AtomicBool::new(false);
static GHOST_PREVIEW: AtomicBool = AtomicBool::new(true);

/// Remembers the ini path and the loaded pickup toggle (called once when the DLL starts).
pub fn apply(config: &Config, path: PathBuf) {
    let _ = INI_PATH.set(path);
    WEAPON_PICKUPS.store(config.weapon_pickups, Ordering::Relaxed);
    crate::knobs::MENU_SIDE.store(config.menu_side, Ordering::Relaxed);
    crate::knobs::MENU_OPACITY.set(config.panel_opacity);
    crate::knobs::MENU_MOTION.store(config.motion, Ordering::Relaxed);
    MISSION_PATCHES.store(config.mission_patches, Ordering::Relaxed);
    SPAWN_INSIDE.store(config.spawn_inside, Ordering::Relaxed);
    GHOST_PREVIEW.store(config.ghost_preview, Ordering::Relaxed);
}

/// Vehicles tab > Spawn mode: whether a spawned vehicle is entered (driver's seat, engine on).
pub fn spawn_inside() -> bool {
    SPAWN_INSIDE.load(Ordering::Relaxed)
}

/// Settings > Ghost preview: whether the highlighted vehicle row gets a see-through copy in front of the player.
pub fn ghost_preview() -> bool {
    GHOST_PREVIEW.load(Ordering::Relaxed)
}

/// Sets Spawn mode for this session only (v0.5.5: only Auto repair is saved to the ini).
pub fn set_spawn_inside(inside: bool) {
    SPAWN_INSIDE.store(inside, Ordering::Relaxed);
}

/// Sets Ghost preview for this session only (v0.5.5: only Auto repair is saved to the ini).
pub fn set_ghost_preview(on: bool) {
    GHOST_PREVIEW.store(on, Ordering::Relaxed);
}

/// Sets Auto repair and writes `auto_repair = yes|no` into `ghst-trainer.ini`.
pub fn set_auto_repair(on: bool) -> Result<(), String> {
    write_setting("auto_repair", if on { "yes" } else { "no" })
}

pub fn weapon_pickups() -> bool {
    WEAPON_PICKUPS.load(Ordering::Relaxed)
}

pub fn mission_patches() -> bool {
    MISSION_PATCHES.load(Ordering::Relaxed)
}

/// Sets the mission-script-patch opt-in for this session only (v0.5.5: only Auto repair is saved to the ini).
pub fn set_mission_patches(on: bool) {
    MISSION_PATCHES.store(on, Ordering::Relaxed);
}

/// Sets the pickup toggle for this session only (v0.5.5: only Auto repair is saved to the ini).
pub fn set_weapon_pickups(on: bool) {
    WEAPON_PICKUPS.store(on, Ordering::Relaxed);
}

/// Writes a `[trainer]` key beside the DLL (no-op until [`apply`] has the path).
pub(crate) fn write_setting(key: &str, value: &str) -> Result<(), String> {
    let path = INI_PATH
        .get()
        .ok_or("ghst-trainer.ini's path is not known yet")?;
    write_key(path, "trainer", key, value)
}

/// The folder ghst-trainer.ini is in (the folder the DLL was loaded from), once it is known.
pub fn beside_dll_dir() -> Option<PathBuf> {
    INI_PATH
        .get()
        .and_then(|p| p.parent())
        .map(Path::to_path_buf)
}

/// Updates or appends `key = value` under `[section]` in any ini `path`, leaving every other line as it was.
/// The same writer as ghst-trainer.ini's (v0.5.10: generalized for another mod's ini). A value with a line
/// break is refused.
pub fn write_ini_key(path: &Path, section: &str, key: &str, value: &str) -> Result<(), String> {
    if value.contains(['\n', '\r']) || key.contains(['=', '\n', '\r']) {
        return Err("not written: a line break or '=' in the key or value".into());
    }
    write_key(path, section, key, value)
}

/// Updates or appends `key = value` under `[section]` in `path`, leaving every other line as it was.
fn write_key(path: &Path, section: &str, key: &str, value: &str) -> Result<(), String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("{} not written ({e})", path.display())),
    };
    let want = section.to_ascii_lowercase();
    let mut out = String::new();
    let mut in_section = false;
    let mut seen_section = false;
    let mut replaced = false;
    for line in text.lines() {
        let trimmed = line.split(['#', ';']).next().unwrap_or("").trim();
        if let Some(name) = trimmed.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            if in_section && !replaced {
                out.push_str(&format!("{key} = {value}\n"));
                replaced = true;
            }
            in_section = name.trim().eq_ignore_ascii_case(&want);
            seen_section |= in_section;
        } else if in_section
            && !replaced
            && let Some((k, _)) = trimmed.split_once('=')
            && k.trim().eq_ignore_ascii_case(key)
        {
            let comment = line
                .split_once('#')
                .or_else(|| line.split_once(';'))
                .map(|(_, c)| format!(" #{c}"))
                .unwrap_or_default();
            out.push_str(&format!("{key} = {value}{comment}\n"));
            replaced = true;
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    if in_section && !replaced {
        out.push_str(&format!("{key} = {value}\n"));
        replaced = true;
    }
    if !replaced {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        if !seen_section {
            out.push_str(&format!("[{section}]\n"));
        }
        out.push_str(&format!("{key} = {value}\n"));
    }
    std::fs::write(path, out).map_err(|e| format!("{} not written ({e})", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_file_means_vipers_defaults() {
        let (c, notes) = parse("");
        assert_eq!(c, Config::default());
        assert!(notes.is_empty());
        for hash in DEFAULT_LOADOUT {
            assert!(
                WEAPONS.iter().any(|w| w.hash == hash),
                "{hash:#x} is a listed weapon"
            );
        }
    }

    #[test]
    fn the_example_file_reads_as_the_defaults() {
        let (c, notes) = parse(include_str!("../../../ghst-trainer.example.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(
            c,
            Config {
                ignored_menu_keys: true,
                ..Config::default()
            },
            "the example's saved menu-row keys are ignored, everything else is the default"
        );
    }

    #[test]
    fn a_file_sets_the_loadout_and_old_hotkey_lines_are_skipped_quietly() {
        let text = "[keys]\nspawn_vehicle = Shift+F11 # mine\nlook = off\nclear_wanted = F8\n\n[trainer]\nvehicle = Airgator Airboat 09\n\
                    weapons = duke 1922, 0x77080F3E, Laser Gun\nammo = 99999\nfoo = 1\n[other]\nx = y\nnonsense\n";
        let (c, notes) = parse(text);
        assert!(
            c.old_hotkeys,
            "v0.5.2's [keys] and vehicle lines are noticed"
        );
        assert_eq!(c.weapons, [0x6370_1876, 0x7708_0F3E]);
        assert_eq!(c.ammo, 9999);
        // Laser Gun, foo, [other] x and the line without "=": none of the old hotkey lines is a note.
        assert_eq!(notes.len(), 4, "{notes:?}");
        assert!(notes.iter().all(|n| !n.contains("line 2")
            && !n.contains("line 3")
            && !n.contains("line 4")
            && !n.contains("line 7")));
        assert!(notes[0].contains("Laser Gun"));
        assert!(!c.weapon_pickups);
        let (c, notes) = parse("[trainer]\nammo = 10\n");
        assert!(!c.old_hotkeys && notes.is_empty());
    }

    #[test]
    fn auto_repair_is_on_unless_the_ini_says_no() {
        assert!(Config::default().auto_repair);
        let (c, notes) = parse("");
        assert!(c.auto_repair && notes.is_empty(), "no file text: on");
        let (c, _) = parse("[trainer]\nammo = 100\n");
        assert!(c.auto_repair, "a missing key means on");
        let (c, notes) = parse("[trainer]\nauto_repair = no\n");
        assert!(!c.auto_repair && notes.is_empty());
        let (c, _) = parse("[trainer]\nauto_repair = yes\n");
        assert!(c.auto_repair);
        let (c, notes) = parse("[trainer]\nauto_repair = maybe\n");
        assert!(c.auto_repair, "a bad value keeps the default");
        assert_eq!(notes.len(), 1);
        let dir = std::env::temp_dir().join(format!("ghst-autorepair-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ghst-trainer.ini");
        write_key(&path, "trainer", "auto_repair", "no").unwrap();
        assert!(
            !parse(&std::fs::read_to_string(&path).unwrap())
                .0
                .auto_repair
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn menu_row_keys_saved_by_older_versions_are_ignored_and_defaults_stay() {
        let d = Config::default();
        assert!(!d.spawn_inside, "Spawn in front by default");
        assert!(d.ghost_preview, "Ghost preview on by default");
        let (c, notes) = parse(
            "[trainer]\nspawn_mode = Inside\nghost_preview = no\nweapon_pickups = yes\nmenu_side = left\npanel_opacity = 80\nmotion = off\nmission_patches = yes\n",
        );
        assert!(
            notes.is_empty(),
            "ignored quietly, one line in the log instead: {notes:?}"
        );
        assert!(c.ignored_menu_keys);
        assert_eq!(
            (
                c.spawn_inside,
                c.ghost_preview,
                c.weapon_pickups,
                c.menu_side,
                c.motion,
                c.mission_patches
            ),
            (
                d.spawn_inside,
                d.ghost_preview,
                d.weapon_pickups,
                d.menu_side,
                d.motion,
                d.mission_patches
            )
        );
        assert_eq!(c.panel_opacity, d.panel_opacity);
        let (c, _) = parse("[trainer]\nammo = 99\n");
        assert!(!c.ignored_menu_keys);
    }

    #[test]
    fn write_ini_key_writes_another_file_and_refuses_line_breaks() {
        let dir = std::env::temp_dir().join(format!("ghst-ini-other-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("Other.ini");
        std::fs::write(&path, "[Controls]\nOpenMenu=Home\nShiftUp=E\n").unwrap();
        write_ini_key(&path, "Controls", "OpenMenu", "F7").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("OpenMenu = F7"));
        assert!(text.contains("ShiftUp=E"));
        assert!(write_ini_key(&path, "Controls", "OpenMenu", "F7\nEvil=1").is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_key_updates_one_line_and_keeps_the_others() {
        let dir = std::env::temp_dir().join(format!("ghst-ini-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("ghst-trainer.ini");
        std::fs::write(
            &path,
            "[trainer]\nvehicle = sanchez\nammo = 250\n# keep me\n",
        )
        .unwrap();
        write_key(&path, "trainer", "auto_repair", "no").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("vehicle = sanchez"));
        assert!(text.contains("ammo = 250"));
        assert!(text.contains("# keep me"));
        assert!(text.contains("auto_repair = no"));
        write_key(&path, "trainer", "auto_repair", "yes").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("auto_repair = yes"));
        assert_eq!(text.matches("auto_repair").count(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn only_auto_repair_is_written_to_the_ini() {
        // Every source file of the menu and the trainer: the only call that writes a setting is set_auto_repair's.
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut sources = Vec::new();
        let mut stack = vec![dir.join("src"), dir.join("../ghst-trainer/src")];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).unwrap() {
                let path = e.unwrap().path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|x| x == "rs") {
                    sources.push((path.clone(), std::fs::read_to_string(&path).unwrap()));
                }
            }
        }
        assert!(sources.len() > 10, "sources found");
        let mut writers = Vec::new();
        for (path, text) in &sources {
            // Only the code before the file's tests counts.
            let code = text.split("#[cfg(test)]").next().unwrap_or("");
            for line in code.lines() {
                let t = line.trim();
                if t.starts_with("//") {
                    continue;
                }
                if (t.contains("write_setting(") || t.contains("write_key("))
                    && !t.starts_with("pub(crate) fn write_setting(")
                    && !t.starts_with("fn write_key(")
                    && !t.contains(", key, value)")
                {
                    writers.push(format!("{}: {t}", path.display()));
                }
            }
        }
        assert_eq!(
            writers.len(),
            1,
            "only auto_repair may be written: {writers:?}"
        );
        assert!(writers[0].contains("auto_repair"), "{writers:?}");
    }
}
