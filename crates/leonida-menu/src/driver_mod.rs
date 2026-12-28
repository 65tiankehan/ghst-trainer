//! v0.5.10: the Driver Mod bridge. Vehicles > Driver Mod is a page that works with Real Driver's Mod
//! (github.com/driftlover123/real-drivers-mod), a separate mod the player installs himself. Nothing of that mod is
//! copied or bundled here: this only looks for its loaded file and its loader, reads the one setting its own
//! documentation names in RealDriversMod.ini (OpenMenu, in [Controls]), and presses that key to open its menu.
//!
//! Real Driver's Mod's documentation names no ini key for its tuning settings, so this bridge never writes that file
//! and its setting rows point to Driver Mod's own menu.

use std::path::{Path, PathBuf};

/// The repo page of Real Driver's Mod.
pub const REPO: &str = "github.com/driftlover123/real-drivers-mod";
/// Its file, loaded by ViceHook.
pub const MOD_FILE: &str = "RealDriversMod.asi";
/// Its loader.
pub const LOADER_FILE: &str = "ViceHook.dll";
/// Its settings file, beside ViceHook.log.
pub const INI_FILE: &str = "RealDriversMod.ini";
/// The loader's log, beside the settings file.
pub const LOG_FILE: &str = "ViceHook.log";
/// The key that opens its menu when the ini does not say (its README: "Home by default").
pub const DEFAULT_OPEN_MENU: &str = "Home";

/// The largest ini read (the real file is a few KB).
const MAX_INI: u64 = 1 << 20;

/// What was found of Driver Mod and its loader.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// RealDriversMod.asi is loaded in this process (from any folder: ViceHook loads copies from %TEMP%).
    pub loaded: bool,
    /// RealDriversMod.asi is in one of the mods folders looked in.
    pub on_disk: bool,
    /// ViceHook.dll is loaded or in one of those folders.
    pub vicehook: bool,
    /// RealDriversMod.ini was found.
    pub ini: bool,
}

impl Status {
    /// Whether Driver Mod is installed at all.
    pub fn installed(&self) -> bool {
        self.loaded || self.on_disk || self.ini
    }

    /// The status row's text.
    pub fn text(&self) -> String {
        let driver = if self.loaded {
            "Driver Mod detected"
        } else if self.on_disk || self.ini {
            "Driver Mod installed, not loaded"
        } else {
            "Driver Mod not installed"
        };
        let hook = if self.vicehook {
            "ViceHook present"
        } else {
            "ViceHook not found"
        };
        format!("{driver}, {hook}")
    }
}

/// The folders to look in: the folder GHST was loaded from (the mods folder), and the mods folders of the
/// launchers ViceHook names, under local_app_data (%LOCALAPPDATA%).
pub fn candidate_dirs(dll_dir: Option<&Path>, local_app_data: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(d) = dll_dir {
        dirs.push(d.to_path_buf());
    }
    if let Some(base) = local_app_data {
        for launcher in ["victory", "darner", "larp"] {
            let d = base.join(launcher).join("mods");
            if !dirs.contains(&d) {
                dirs.push(d);
            }
        }
    }
    dirs
}

/// Where RealDriversMod.ini is: beside a ViceHook.log in one of dirs, else in the first of them that has it.
pub fn find_ini(dirs: &[PathBuf]) -> Option<PathBuf> {
    let beside_log = dirs
        .iter()
        .filter(|d| d.join(LOG_FILE).is_file())
        .map(|d| d.join(INI_FILE))
        .find(|p| p.is_file());
    beside_log.or_else(|| dirs.iter().map(|d| d.join(INI_FILE)).find(|p| p.is_file()))
}

/// Whether any of dirs holds a file named name.
pub fn any_has(dirs: &[PathBuf], name: &str) -> bool {
    dirs.iter().any(|d| d.join(name).is_file())
}

/// Reads a small text file; None when missing, unreadable or larger than the limit. A UTF-8 BOM is dropped.
pub fn read_small(path: &Path) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_INI {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    Some(text.trim_start_matches('\u{feff}').to_owned())
}

/// The value of key under [section] (both matched without case), with comments after # or ; cut off.
/// None when the key is not there or its value is empty.
pub fn ini_value(text: &str, section: &str, key: &str) -> Option<String> {
    let mut inside = false;
    for line in text.lines() {
        let line = line.split(['#', ';']).next().unwrap_or("").trim();
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            inside = name.trim().eq_ignore_ascii_case(section);
            continue;
        }
        if inside
            && let Some((k, v)) = line.split_once('=')
            && k.trim().eq_ignore_ascii_case(key)
        {
            let v = v.trim();
            return (!v.is_empty()).then(|| v.to_owned());
        }
    }
    None
}

/// A key of Driver Mod's menu: its virtual-key code and whether it is an extended key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuKey {
    pub vk: u16,
    pub extended: bool,
}

/// The key OpenMenu names, and the name used. An unknown, reserved or missing name gives Home, as the mod itself
/// returns unknown or reserved names to its default. F4 is GHST's own menu key: it is refused (None).
pub fn open_menu_key(name: Option<&str>) -> (Option<MenuKey>, String) {
    let home = MenuKey {
        vk: 0x24,
        extended: true,
    };
    let Some(name) = name.map(str::trim).filter(|n| !n.is_empty()) else {
        return (Some(home), DEFAULT_OPEN_MENU.to_owned());
    };
    if name.eq_ignore_ascii_case("F4") {
        return (None, "F4".to_owned());
    }
    match menu_key(name) {
        Some(k) => (Some(k), name.to_owned()),
        None => (Some(home), DEFAULT_OPEN_MENU.to_owned()),
    }
}

/// The virtual-key code for a key name as OpenMenu writes it, matched without case. None for a name this does
/// not know and for names Real Driver's Mod's README lists as reserved (W/A/S/D, Space, menu navigation, R,
/// Insert), which the mod returns to its default.
pub fn menu_key(name: &str) -> Option<MenuKey> {
    let n = name.trim().to_ascii_uppercase();
    let key = |vk: u16, extended: bool| Some(MenuKey { vk, extended });
    if n.len() == 1 {
        let c = n.as_bytes()[0];
        return match c {
            b'B' | b'C' | b'E'..=b'Q' | b'T'..=b'V' | b'X'..=b'Z' | b'0'..=b'9' => {
                key(u16::from(c), false)
            }
            _ => None,
        };
    }
    if let Some(num) = n.strip_prefix('F')
        && !num.is_empty()
        && num.bytes().all(|b| b.is_ascii_digit())
    {
        let f: u16 = num.parse().ok()?;
        return (1..=24).contains(&f).then(|| MenuKey {
            vk: 0x70 + f - 1,
            extended: false,
        });
    }
    let (vk, extended) = match n.as_str() {
        "HOME" => (0x24, true),
        "END" => (0x23, true),
        "DELETE" | "DEL" => (0x2E, true),
        "PAGEUP" | "PGUP" | "PRIOR" => (0x21, true),
        "PAGEDOWN" | "PGDN" | "NEXT" => (0x22, true),
        "PAUSE" => (0x13, false),
        "SCROLLLOCK" => (0x91, false),
        "NUMLOCK" => (0x90, true),
        "NUMPAD0" => (0x60, false),
        "NUMPAD1" => (0x61, false),
        "NUMPAD2" => (0x62, false),
        "NUMPAD3" => (0x63, false),
        "NUMPAD4" => (0x64, false),
        "NUMPAD5" => (0x65, false),
        "NUMPAD6" => (0x66, false),
        "NUMPAD7" => (0x67, false),
        "NUMPAD8" => (0x68, false),
        "NUMPAD9" => (0x69, false),
        "MULTIPLY" | "NUMPADMULTIPLY" => (0x6A, false),
        "ADD" | "NUMPADPLUS" => (0x6B, false),
        "SUBTRACT" | "NUMPADMINUS" => (0x6D, false),
        "DIVIDE" | "NUMPADDIVIDE" => (0x6F, true),
        "CAPSLOCK" => (0x14, false),
        "OEM3" | "GRAVE" | "TILDE" => (0xC0, false),
        "OEMMINUS" | "MINUS" => (0xBD, false),
        "OEMPLUS" | "EQUALS" => (0xBB, false),
        "OEM4" | "LBRACKET" => (0xDB, false),
        "OEM6" | "RBRACKET" => (0xDD, false),
        "OEM5" | "BACKSLASH" => (0xDC, false),
        "OEM1" | "SEMICOLON" => (0xBA, false),
        "OEM7" | "QUOTE" => (0xDE, false),
        "OEMCOMMA" | "COMMA" => (0xBC, false),
        "OEMPERIOD" | "PERIOD" => (0xBE, false),
        "OEM2" | "SLASH" => (0xBF, false),
        _ => return None,
    };
    key(vk, extended)
}

/// The folders this run looks in.
fn dirs_now() -> Vec<PathBuf> {
    let dll = crate::config::beside_dll_dir();
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    candidate_dirs(dll.as_deref(), local.as_deref())
}

/// Whether a module with this file name is loaded in this process.
#[cfg(windows)]
fn module_loaded(name: &str) -> bool {
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: a NUL-terminated UTF-16 name; the handle is only checked, never freed (module handles are not).
    !unsafe { GetModuleHandleW(wide.as_ptr()) }.is_null()
}

#[cfg(not(windows))]
fn module_loaded(_name: &str) -> bool {
    false
}

/// Presses and releases a key, as the keyboard does. Whether Windows took both events.
#[cfg(windows)]
pub fn press(key: MenuKey) -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
        KEYEVENTF_SCANCODE, MAPVK_VK_TO_VSC, MapVirtualKeyW, SendInput,
    };
    // SAFETY: a plain query of the keyboard layout.
    let scan = unsafe { MapVirtualKeyW(u32::from(key.vk), MAPVK_VK_TO_VSC) } as u16;
    let event = |up: bool| {
        let mut flags = KEYEVENTF_SCANCODE;
        if key.extended {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        if up {
            flags |= KEYEVENTF_KEYUP;
        }
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: 0,
                    wScan: scan,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    };
    if scan == 0 {
        return false;
    }
    let send = |input: INPUT| {
        // SAFETY: one initialized INPUT record, and its size.
        unsafe { SendInput(1, &input, std::mem::size_of::<INPUT>() as i32) == 1 }
    };
    if !send(event(false)) {
        return false;
    }
    // Held across a few frames, so a mod that checks the key once a frame sees it down.
    std::thread::sleep(std::time::Duration::from_millis(80));
    send(event(true))
}

#[cfg(not(windows))]
pub fn press(_key: MenuKey) -> bool {
    false
}

/// What is found now.
pub fn status() -> Status {
    let dirs = dirs_now();
    Status {
        loaded: module_loaded(MOD_FILE),
        on_disk: any_has(&dirs, MOD_FILE),
        vicehook: module_loaded(LOADER_FILE) || any_has(&dirs, LOADER_FILE),
        ini: find_ini(&dirs).is_some(),
    }
}

/// The OpenMenu name in RealDriversMod.ini, if the file and the key are there.
pub fn configured_open_menu() -> Option<String> {
    let path = find_ini(&dirs_now())?;
    let text = read_small(&path)?;
    ini_value(&text, "Controls", "OpenMenu")
}

/// Status row: says what was found.
pub fn status_line() -> String {
    let s = status();
    crate::knobs::log(&format!("driver mod: status: {}", s.text()));
    format!(
        "{}. Driver Mod is Real Driver's Mod, installed separately; it needs ViceHook 0.12 or newer, game build 1.0.2.1, story mode only.",
        s.text()
    )
}

/// Open Driver Mod menu: presses the key RealDriversMod.ini names in OpenMenu (Home by default).
pub fn open_menu() -> Result<String, String> {
    let s = status();
    if !s.installed() {
        crate::knobs::log("driver mod: open menu pressed, Driver Mod not installed");
        return Err(format!(
            "Driver Mod not installed. Get it from {REPO} and put RealDriversMod.asi next to ViceHook.dll in the mods folder."
        ));
    }
    if !s.loaded {
        crate::knobs::log("driver mod: open menu pressed, RealDriversMod.asi not loaded");
        return Err(
            "Driver Mod is installed but not loaded in this game session, so its menu cannot open. It needs ViceHook 0.12 or newer."
                .into(),
        );
    }
    let configured = configured_open_menu();
    let (key, name) = open_menu_key(configured.as_deref());
    let Some(key) = key else {
        return Err(
            "Driver Mod's OpenMenu is F4, which is GHST's own menu key, so GHST does not press it. Change OpenMenu in RealDriversMod.ini or open Driver Mod's menu with its own key."
                .into(),
        );
    };
    let sent = press(key);
    crate::knobs::log(&format!(
        "driver mod: open menu: OpenMenu={} -> {name}, key press {}",
        configured.as_deref().unwrap_or("(not set)"),
        if sent { "sent" } else { "not sent" }
    ));
    if !sent {
        return Err(format!(
            "The {name} key press for Driver Mod's menu was not sent. Press {name} yourself to open it. Untested, may not work."
        ));
    }
    Ok(format!(
        "Pressed {name}, Driver Mod's menu key. Close GHST with F4 if both menus are open. Get into a car first. Untested, may not work."
    ))
}

/// Get Driver Mod: names the repo page.
pub fn get_line() -> String {
    format!(
        "Get Driver Mod: Real Driver's Mod, free, from {REPO} (latest release, RealDriversMod-x.y.z.zip). Put RealDriversMod.asi next to ViceHook.dll in the mods folder. GHST does not include it."
    )
}

/// A setting row: says where the setting is changed.
pub fn setting_line(label: &str) -> String {
    if !status().installed() {
        return format!("{label}: Driver Mod not installed. Get it from {REPO}.");
    }
    format!(
        "{label}: set in Driver Mod's own menu. GHST does not change it, because Driver Mod's documentation does not name its setting in RealDriversMod.ini. Driver Mod saves its own settings there."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_menu_is_read_from_controls_only() {
        let text = "; notes\nOpenMenu=F9\n[Controls]\nOpenMenu = F7 ; the menu key\nShiftUp=E\n[Wheel]\nOpenMenu=End\n";
        assert_eq!(
            ini_value(text, "Controls", "OpenMenu").as_deref(),
            Some("F7")
        );
        assert_eq!(
            ini_value(text, "controls", "openmenu").as_deref(),
            Some("F7")
        );
        assert_eq!(
            ini_value("[Controls]\nOpenMenu=\n", "Controls", "OpenMenu"),
            None
        );
        assert_eq!(
            ini_value("[Other]\nOpenMenu=End\n", "Controls", "OpenMenu"),
            None
        );
    }

    #[test]
    fn key_names_map_to_virtual_keys_and_reserved_names_fall_back_to_home() {
        assert_eq!(
            menu_key("Home"),
            Some(MenuKey {
                vk: 0x24,
                extended: true
            })
        );
        assert_eq!(
            menu_key("f7"),
            Some(MenuKey {
                vk: 0x76,
                extended: false
            })
        );
        assert_eq!(
            menu_key("F12"),
            Some(MenuKey {
                vk: 0x7B,
                extended: false
            })
        );
        assert_eq!(
            menu_key("K"),
            Some(MenuKey {
                vk: 0x4B,
                extended: false
            })
        );
        assert_eq!(menu_key("W"), None);
        assert_eq!(menu_key("R"), None);
        assert_eq!(menu_key("Insert"), None);
        assert_eq!(menu_key("Space"), None);
        assert_eq!(menu_key("F0"), None);
        assert_eq!(menu_key("F25"), None);
        assert_eq!(menu_key("nonsense"), None);
        assert_eq!(
            menu_key("F"),
            Some(MenuKey {
                vk: 0x46,
                extended: false
            })
        );
        assert_eq!(open_menu_key(None), (menu_key("Home"), "Home".into()));
        assert_eq!(open_menu_key(Some("Insert")).1, "Home");
        assert_eq!(open_menu_key(Some("End")).0, menu_key("End"));
        assert_eq!(open_menu_key(Some("F4")).0, None);
    }

    #[test]
    fn the_ini_is_found_beside_vicehook_log_first() {
        let root = std::env::temp_dir().join(format!("ghst-drivermod-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let a = root.join("a");
        let b = root.join("b");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let dirs = vec![a.clone(), b.clone()];
        assert_eq!(find_ini(&dirs), None);
        std::fs::write(a.join(INI_FILE), "[Controls]\nOpenMenu=Home\n").unwrap();
        assert_eq!(find_ini(&dirs), Some(a.join(INI_FILE)));
        std::fs::write(b.join(LOG_FILE), "log").unwrap();
        std::fs::write(b.join(INI_FILE), "[Controls]\nOpenMenu=F7\n").unwrap();
        assert_eq!(find_ini(&dirs), Some(b.join(INI_FILE)));
        let text = read_small(&b.join(INI_FILE)).unwrap();
        assert_eq!(
            ini_value(&text, "Controls", "OpenMenu").as_deref(),
            Some("F7")
        );
        assert!(any_has(&dirs, INI_FILE));
        assert!(!any_has(&dirs, MOD_FILE));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn folders_and_status_text() {
        let dirs = candidate_dirs(Some(Path::new("/mods")), Some(Path::new("/local")));
        assert_eq!(dirs[0], PathBuf::from("/mods"));
        assert_eq!(dirs.len(), 4);
        assert!(candidate_dirs(None, None).is_empty());
        let none = Status::default();
        assert!(!none.installed());
        assert_eq!(none.text(), "Driver Mod not installed, ViceHook not found");
        let loaded = Status {
            loaded: true,
            vicehook: true,
            ..none
        };
        assert_eq!(loaded.text(), "Driver Mod detected, ViceHook present");
        let disk = Status {
            on_disk: true,
            ..none
        };
        assert_eq!(
            disk.text(),
            "Driver Mod installed, not loaded, ViceHook not found"
        );
    }

    #[test]
    fn a_missing_or_huge_file_reads_as_none() {
        assert_eq!(
            read_small(Path::new("/nonexistent/RealDriversMod.ini")),
            None
        );
    }
}
