//! SixM (6M) multiplayer: which menu rows are at risk there, the "may not work in 6M" note on those rows, and the
//! `sixm:` log lines for rows that fail while SixM is loaded. Research and the row-by-row audit: `plans/sixm-audit.md`.
//!
//! SixM (github.com/traidy2222/sixm, GPL-3.0; read for behaviour only, nothing copied) is a multiplayer mod loaded as
//! `sixm.dll` (and `sixm_host.dll` on runners without Larp's mod API v4) from the runner's mods folder. While a player
//! is connected to a server in free roam it keeps the game's clock stopped at the server's time and sets the server's
//! weather, puts the max wanted level at 0, and keeps time from slowing (`mods/sixm/src/combat.rs`, `slow_time.rs`).
//! Shared cars and people are SixM's own replicas: the game's `NETWORK_` natives are stubs in this build
//! (`NETWORK_REQUEST_CONTROL_OF_NETWORK_ID` does nothing, `NETWORK_HAS_CONTROL_OF_NETWORK_ID` returns true), so there
//! is no network control to ask for, and none is asked for here.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::model::{Badge, Page};

/// The note added to the help of a row that likely can't work under SixM.
pub const NOTE: &str = "May not work in 6M";

/// How a row is expected to fare under SixM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Risk {
    /// The menu's own row, or a read-out: no game state SixM touches.
    MenuOnly,
    /// Acts on you or your own car on your own client.
    LikelyWorks,
    /// Acts on a car or person that may be a SixM replica owned by another player.
    Ownership,
    /// SixM or the server sets the same thing (clock, weather, wanted level, population, time scale).
    Server,
    /// Uses story systems (story money and bank, garage records, character swap, missions, story progress).
    Story,
}

impl Risk {
    /// Likely can't work under SixM: gets the orange star and the note.
    pub fn flagged(self) -> bool {
        matches!(self, Risk::Server | Risk::Story)
    }
}

/// The risk of the row `id`.
pub fn risk(id: &str) -> Risk {
    // Lists: spawned cars are in your game only (SixM, docs/modding/native-mods.md).
    if id.starts_with("model.") || id.starts_with("weapon.") {
        return Risk::LikelyWorks;
    }
    if id.starts_with("ped.") || id.starts_with("swap.") {
        return Risk::Story;
    }
    if id.starts_with("attr.") || id.starts_with("money.add.") || id.starts_with("bank.add.") {
        return Risk::Story;
    }
    if id.starts_with("go.")
        || id.starts_with("menu.")
        || id.starts_with("settings.")
        || id.starts_with("info.")
        || matches!(
            id,
            "vehicles.spawn_mode"
                | "weapons.pickup"
                | "world.inspect"
                | "world.look"
                | "vehicle.speedo"
        )
        || id.starts_with("teleport.save")
        || matches!(id, "more.tp_save2" | "more.tp_save3")
    {
        return Risk::MenuOnly;
    }
    match id {
        // Clock, weather, wanted level, population, slow motion.
        "time.hour"
        | "time.forward"
        | "time.back"
        | "time.paused"
        | "time.system"
        | "weather.type"
        | "weather.natural"
        | "weather.freeze"
        | "more.sunrise"
        | "more.rain"
        | "more.wind"
        | "world.slow"
        | "player.never_wanted"
        | "player.wanted"
        | "player.heat_clear"
        | "more.police_ignore"
        | "more.no_cops"
        | "world.clear_area"
        | "more.traffic_on"
        | "more.traffic_level"
        | "more.peds_on"
        | "more.peds_level"
        | "more.no_trains"
        | "more.no_boats"
        | "more.peds_flee"
        | "more.everyone_ignore"
        | "world.morning"
        | "world.noon"
        | "world.evening"
        | "world.night" => Risk::Server,
        // Story systems.
        "money.status"
        | "garage.list"
        | "garage.spawn_all"
        | "garage.clear"
        | "more.veh_register"
        | "unlock.all"
        | "unlock.keep"
        | "player.relationship"
        | "player.criminal"
        | "world.skip_mission"
        | "world.skip_checkpoint"
        | "world.skip_cutscene"
        | "world.mission_patches"
        | "more.tp_other"
        | "more.bring_other" => Risk::Story,
        // Cars and people that may belong to another player.
        "more.veh_enter_nearest"
        | "more.juggernaut"
        | "world.companion"
        | "more.veh_remove_tracker"
        | "more.veh_spawn_clean" => Risk::Ownership,
        _ if id.starts_with("rim.")
            || id.starts_with("custom.")
            || id.starts_with("more.veh_")
            || id.starts_with("vehicle.")
            || id.starts_with("fuel.")
            || id.starts_with("teleport.")
            || id.starts_with("more.tp_")
            || matches!(
                id,
                "world.waypoint" | "teleport.vehicle_waypoint" | "more.nos" | "more.nitrous"
            ) =>
        {
            Risk::Ownership
        }
        _ => Risk::LikelyWorks,
    }
}

/// Why a row may not work under SixM, for the log.
pub fn why(risk: Risk) -> &'static str {
    match risk {
        Risk::MenuOnly | Risk::LikelyWorks => "no SixM conflict known for this row",
        Risk::Ownership => {
            "the car or person may be a SixM replica owned by another player; the game's network-control natives are stubs in this build"
        }
        Risk::Server => {
            "SixM or the server sets this itself while you are connected (clock, weather, wanted level, population or time scale)"
        }
        Risk::Story => {
            "this row uses story systems (story save, money, bank, garage, leads, missions) that a SixM free-roam session may not run"
        }
    }
}

/// Marks every row that likely can't work under SixM: orange star, and the note in its help. Nothing is disabled.
pub fn mark(pages: &mut [Page]) {
    for item in pages.iter_mut().flat_map(|p| p.items.iter_mut()) {
        if item.header || !risk(item.id).flagged() {
            continue;
        }
        item.badge = item.badge.with(Badge::TEST);
        if !item.help.contains(NOTE) {
            let text = if item.help.is_empty() {
                format!("{NOTE}.")
            } else {
                format!("{} {NOTE}.", item.help)
            };
            item.help = crate::tree::leak(text);
        }
    }
}

static DETECTED: AtomicBool = AtomicBool::new(false);

/// Whether a SixM module was found in this process.
pub fn detected() -> bool {
    DETECTED.load(Ordering::Relaxed)
}

pub fn set_detected(on: bool) {
    DETECTED.store(on, Ordering::Relaxed);
}

/// Whether a loaded module's file name is one of SixM's.
pub fn is_sixm_module(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    matches!(
        name.as_str(),
        "sixm.dll" | "sixm_host.dll" | "sixm_game.dll"
    )
}

/// A row was used: an immediate refusal (`Err`) is logged with `sixm:` while SixM is loaded.
pub fn note_apply(id: &str, result: &Result<Option<String>, String>) {
    if let Err(reason) = result
        && detected()
    {
        crate::knobs::log(&format!("sixm: {id} failed: {reason} [{}]", why(risk(id))));
    }
}

/// The title's thread could not do a request: logged with `sixm:` while SixM is loaded.
pub fn note_request_failed(request: &str, reason: &str) {
    if detected() {
        crate::knobs::log(&format!("sixm: request {request} not done: {reason}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sixm_modules_are_known_by_name() {
        for n in ["sixm.dll", "SIXM.DLL", "sixm_host.dll", "sixm_game.dll"] {
            assert!(is_sixm_module(n), "{n}");
        }
        for n in ["ghst-trainer.dll", "sixmoon.dll", "larp.exe", "sixm"] {
            assert!(!is_sixm_module(n), "{n}");
        }
    }

    #[test]
    fn rows_are_classed_by_what_sixm_touches() {
        assert_eq!(risk("time.hour"), Risk::Server);
        assert_eq!(risk("world.slow"), Risk::Server);
        assert_eq!(risk("more.traffic_on"), Risk::Server);
        assert_eq!(risk("player.wanted"), Risk::Server);
        assert_eq!(risk("bank.add.10000"), Risk::Story);
        assert_eq!(risk("swap.lead"), Risk::Story);
        assert_eq!(risk("ped.00000000000000ab"), Risk::Story);
        assert_eq!(risk("more.veh_register"), Risk::Story);
        assert_eq!(risk("custom.livery"), Risk::Ownership);
        assert_eq!(risk("rim.00000001"), Risk::Ownership);
        assert_eq!(risk("model.adder"), Risk::LikelyWorks);
        assert_eq!(risk("player.god"), Risk::LikelyWorks);
        assert_eq!(risk("menu.scale"), Risk::MenuOnly);
        assert_eq!(risk("teleport.save"), Risk::MenuOnly);
    }

    #[test]
    fn flagged_rows_keep_working_and_get_the_orange_star_and_the_note() {
        let mut pages = crate::tree::pages();
        let mut flagged = 0;
        for item in pages.iter().flat_map(|p| p.items.iter()) {
            if item.header {
                continue;
            }
            if risk(item.id).flagged() {
                flagged += 1;
                assert!(item.badge.has(Badge::TEST), "{} orange", item.id);
                assert!(item.help.contains(NOTE), "{} note", item.id);
                assert!(!item.badge.has(Badge::PENDING), "{} not grey", item.id);
            } else {
                assert!(!item.help.contains(NOTE), "{} has no note", item.id);
            }
        }
        assert!(flagged > 30, "{flagged}");
        // Marking twice adds the note once.
        mark(&mut pages);
        for item in pages.iter().flat_map(|p| p.items.iter()) {
            assert!(item.help.matches(NOTE).count() <= 1, "{}", item.id);
        }
    }
}
