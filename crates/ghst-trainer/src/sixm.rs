//! Finds SixM (6M) in this process by its module names and logs `sixm: detected` or `sixm: not detected` once.
//!
//! SixM is loaded as `sixm.dll`, plus `sixm_host.dll` on runners without Larp's mod API v4
//! (github.com/traidy2222/sixm, mods/sixm/INSTALL.txt). It can be mapped after GHST (its updater hot-reloads the
//! client), so the modules are looked at again every few seconds. Loaded is not the same as connected to a server:
//! GHST cannot see that from outside SixM.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use crate::log::line as log;

static FOUND: AtomicBool = AtomicBool::new(false);
static SAID_NONE: AtomicBool = AtomicBool::new(false);
static LAST_LOOK_MS: AtomicU64 = AtomicU64::new(0);
/// How long after GHST loaded "not detected" is said, so a SixM mapped a little later is not missed.
const SETTLE_MS: u64 = 20_000;
const LOOK_EVERY_MS: u64 = 3_000;

/// Looks at the loaded modules now, at most every [`LOOK_EVERY_MS`]. Logs the outcome once.
pub fn look(since_attach_ms: u64) {
    if FOUND.load(Ordering::Relaxed) {
        return;
    }
    let last = LAST_LOOK_MS.load(Ordering::Relaxed);
    if last != 0 && since_attach_ms < last + LOOK_EVERY_MS {
        return;
    }
    LAST_LOOK_MS.store(since_attach_ms.max(1), Ordering::Relaxed);
    let names: Vec<String> = crate::hook::loaded_modules()
        .into_iter()
        .map(|(_, name)| name)
        .filter(|name| leonida_menu::sixm::is_sixm_module(name))
        .collect();
    if !names.is_empty() {
        FOUND.store(true, Ordering::Relaxed);
        leonida_menu::sixm::set_detected(true);
        log(&format!(
            "sixm: detected ({}); rows that fail from now on are logged with sixm: lines. Loaded is not the same as connected to a server",
            names.join(", ")
        ));
        log(
            "sixm: the game's network-control natives are stubs in this build (NETWORK_REQUEST_CONTROL_OF_NETWORK_ID does nothing), so no network control is requested; cars and people owned by another player may not change on your client",
        );
    } else if since_attach_ms >= SETTLE_MS && !SAID_NONE.swap(true, Ordering::Relaxed) {
        log("sixm: not detected (no sixm.dll, sixm_host.dll or sixm_game.dll loaded)");
    }
}

/// Looks for SixM on a thread of its own for the first two minutes (it may be mapped after GHST, or the game may
/// never start), then stops. Cheap: one module list every few seconds.
pub fn start() {
    let spawned = std::thread::Builder::new()
        .name("ghst-trainer-sixm".into())
        .spawn(|| {
            let started = std::time::Instant::now();
            loop {
                let ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
                look(ms);
                if FOUND.load(Ordering::Relaxed) || ms > 120_000 {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(LOOK_EVERY_MS));
            }
            if !FOUND.load(Ordering::Relaxed) && !SAID_NONE.swap(true, Ordering::Relaxed) {
                log("sixm: not detected (no sixm.dll, sixm_host.dll or sixm_game.dll loaded)");
            }
        });
    if spawned.is_err() {
        log("sixm: could not start the thread that looks for SixM; detection did not run");
    }
}
