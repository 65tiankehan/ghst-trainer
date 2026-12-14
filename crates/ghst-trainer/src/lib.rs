//! GHST Trainer: VIper's trainer menu, on Mandy's F4 trainer, as a drop-in DLL for VIctory-NVIDIA and Darner (its
//! renamed successor). Both load every DLL in their mods folder (`%LOCALAPPDATA%\darner\mods`, or
//! `%LOCALAPPDATA%\victory\mods`) before the title runs (`apps/{darner,victory}/src/play.rs`, `load_mods`); this
//! one, on load:
//!
//! 1. starts its log, `ghst-trainer.log` beside the DLL ([`log`]);
//! 2. reads `ghst-trainer.ini` (saved settings, Give loadout's weapons) and keeps the menu's keys and pad buttons
//!    from the title while it is open ([`keys`]);
//! 3. waits for the loader to map the title and then finds and hooks the title's code ([`hook`],
//!    [`game_actions`]);
//! 4. starts the menu's thread (`leonida_menu`) and the window it is shown in ([`overlay`]).
//!
//! `VICTORY_TRAINER=0` turns all of it off; deleting the DLL removes it.
//!
//! Copyright (C) 2026 the ghst-trainer authors, after ProjectLeonida/mandy (see NOTICE.md).
//! GPL-3.0-or-later.

#[cfg(windows)]
mod game_actions;
pub mod ghost;
pub mod hook;
pub mod imports;
pub mod init;
pub mod keys;
pub mod log;
#[cfg(windows)]
mod mem;
pub mod overlay;
pub mod place;
#[cfg(windows)]
mod single;
#[cfg(windows)]
mod sixm;
pub mod vehicles;

#[cfg(windows)]
mod dll {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStringExt as _;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::path::PathBuf;

    use leonida_menu::knobs::{self, PlayerHook};
    use windows_sys::Win32::Foundation::HINSTANCE;
    use windows_sys::Win32::System::LibraryLoader::{
        DisableThreadLibraryCalls, GetModuleFileNameW,
    };
    use windows_sys::Win32::System::SystemServices::DLL_PROCESS_ATTACH;

    use crate::log::line as log;
    use crate::{game_actions, hook, keys, overlay, vehicles};

    /// The folder this DLL was loaded from.
    fn folder(module: HINSTANCE) -> Option<PathBuf> {
        let mut buf = vec![0u16; 32768];
        // SAFETY: our own module's file name into a buffer of that many characters.
        let len =
            unsafe { GetModuleFileNameW(module, buf.as_mut_ptr(), buf.len() as u32) } as usize;
        (len > 0 && len < buf.len())
            .then(|| PathBuf::from(std::ffi::OsString::from_wide(&buf[..len])))
            .and_then(|path| path.parent().map(PathBuf::from))
    }

    fn player_position() -> Result<[f32; 3], String> {
        game_actions::teleports_ready()?;
        game_actions::position()
            .ok_or_else(|| "Not yet: the player's place has not been read yet.".into())
    }

    /// The title's own teleport places the player once; nothing has to hold it there.
    fn player_teleport(to: [f32; 3], _hold_ms: u32) -> Result<String, String> {
        game_actions::teleport(to)
    }

    /// `ghst-trainer.ini` beside the DLL: saved settings and Give loadout's weapons (the defaults without it).
    fn load_config(dir: &std::path::Path) {
        let file = dir.join(leonida_menu::config::FILE_NAME);
        let config = match std::fs::read_to_string(&file) {
            Ok(text) => {
                let (config, notes) = leonida_menu::config::parse(&text);
                for note in notes {
                    log(&format!("{}: {note}", leonida_menu::config::FILE_NAME));
                }
                log(&format!("{} read", file.display()));
                config
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                leonida_menu::config::Config::default()
            }
            Err(e) => {
                log(&format!(
                    "{} not read ({e}); the defaults are used",
                    file.display()
                ));
                leonida_menu::config::Config::default()
            }
        };
        log(
            "keys: F4 opens the menu; no action hotkeys (removed in v0.5.3, every action is on its menu row)",
        );
        if config.old_hotkeys {
            log(&format!(
                "{}: its [keys] lines and vehicle are from before v0.5.3 and are ignored",
                leonida_menu::config::FILE_NAME
            ));
        }
        if config.ignored_menu_keys {
            log(&format!(
                "{}: keys that menu rows used to save (spawn_mode, ghost_preview, menu_side, panel_opacity, motion, mission_patches, weapon_pickups) are ignored since v0.5.5; every row starts at its default, and only auto_repair is read and saved",
                leonida_menu::config::FILE_NAME
            ));
        }
        leonida_menu::config::apply(&config, file);
        game_actions::configure(config);
    }

    fn attach(module: HINSTANCE) {
        let Some(dir) = folder(module) else { return };
        crate::log::init(&dir.join(crate::log::FILE_NAME));
        knobs::provide_log(crate::log::line);
        let host = std::env::current_exe()
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "an unknown program".into());
        log(&format!(
            "ghst-trainer {} loaded from {} into {host} ({})",
            env!("CARGO_PKG_VERSION"),
            dir.display(),
            hook::host_loader(&host)
        ));
        if !crate::single::claim() {
            log(
                "another copy of ghst-trainer is already loaded in this process (for example from a mods folder and from ghst-inject.cmd): this copy does nothing",
            );
            return;
        }
        if !leonida_menu::enabled() {
            log("VICTORY_TRAINER=0: off; nothing of the title or of VIctory is changed");
            return;
        }
        let (models, notes) = vehicles::load(&dir);
        for note in notes {
            log(&note);
        }
        if let Some(models) = models {
            leonida_menu::tree::set_vehicle_models(&models);
        }
        load_config(&dir);
        leonida_menu::picture::set_dir(&dir);
        keys::install();
        crate::sixm::start();
        game_actions::provide();
        knobs::provide_player(PlayerHook {
            ready: game_actions::teleports_ready,
            position: player_position,
            heading: game_actions::heading,
            teleport: player_teleport,
        });
        if game_actions::switched_off() {
            game_actions::set_off("VICTORY_TRAINER_ACTIONS=0: the title's code is left as it is");
        } else {
            hook::watch_images();
            game_actions::watchdog();
        }
        leonida_menu::start();
        overlay::start();
    }

    #[unsafe(no_mangle)]
    extern "system" fn DllMain(module: HINSTANCE, reason: u32, _reserved: *mut c_void) -> i32 {
        if reason == DLL_PROCESS_ATTACH {
            // SAFETY: our own module; it needs no thread notifications.
            unsafe { DisableThreadLibraryCalls(module) };
            // Nothing of ours may unwind into the loader.
            if catch_unwind(AssertUnwindSafe(|| attach(module))).is_err() {
                log("starting failed (a panic); the trainer does nothing more");
            }
        }
        1
    }
}
