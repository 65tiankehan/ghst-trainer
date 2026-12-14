//! Vehicles > Unlocks: the vehicle parts and the weapons (with their attachments) the game keeps for a race, a
//! challenge or the story, opened in the shops. The way and every place are Octane's (by its authors, MIT,
//! src/unlocks.cpp): the game has one table of every item that can be locked and one routine all rewards go
//! through; the items still locked are given to that routine with the flags unlocked, visible and purchasable,
//! as the game does when a save loads. No challenge is completed. Paid-edition items and the story's own steps are
//! left alone; clothes are not touched. Everything is read through mem (ReadProcessMemory), which says no instead
//! of crashing when the game has just thrown a list away.
//!
//! Tested in Octane's simulator only, not in the game: the rows say back up the save first. Loading a save locks
//! them again; Keep them unlocked looks every 10 s.

use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use leonida_menu::knobs;

use crate::game_actions::Game;
use crate::log::line as log;
use crate::mem;

const TABLE: u32 = 0x0A92_2F90;
const CATALOG: u32 = 0x0ABB_75A0;
const AWARDS: u32 = 0x0ABB_81F8;
const ROUTINE: u32 = 0x0093_E830;
/// The reason the game gives while a save loads: no messages.
const LOADING: u32 = 0x781E_7A31;
/// The routine's first 28 bytes, as Octane checks them.
pub const ROUTINE_STARTS: [u8; 28] = [
    0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x44, 0x89, 0xC3, 0x48, 0x89, 0xD7, 0x48, 0x89, 0xCE, 0xE8,
    0xCA, 0x00, 0x00, 0x00, 0x84, 0xC0, 0x0F, 0x85, 0x91, 0x00,
];
/// Unlocked, visible, purchasable.
pub const OPEN: u8 = 2 | 4 | 8;
/// The awards that lock or open a paid edition's items (Octane's kPaid).
const PAID: [u32; 4] = [0x3706_22CB, 0x0014_14A1, 0x90EE_1CD2, 0x6120_37F0];
const EVERY: Duration = Duration::from_secs(10);
const RETRY: Duration = Duration::from_secs(5);
const TRIES: u32 = 12;
/// Rows read and items changed in one update.
const READS: usize = 2500;
const CHANGES: usize = 300;

/// The kinds GHST opens: vehicle parts, weapons and weapon attachments.
pub fn kind_of(item_type: u32) -> Option<&'static str> {
    match item_type {
        0x7A5E_4819 => Some("vehicle parts"),
        0xE68A_4A98 | 0xC38F_D3EF => Some("weapons and attachments"),
        _ => None,
    }
}

/// Whether the row's flags are all open.
pub fn is_open(flags: u8) -> bool {
    flags & OPEN == OPEN
}

#[derive(Default)]
enum Phase {
    #[default]
    Idle,
    /// The table's rows (item, flags address), their flags read a few thousand a frame.
    Reading {
        table: (u32, u64),
        rows: Vec<(u32, usize)>,
        locked: Vec<(u32, u8)>,
        at: usize,
    },
    Changing {
        jobs: Vec<(u32, u8)>,
        at: usize,
    },
}

#[derive(Default)]
struct State {
    /// The items that may be opened (paid editions left out), once read.
    items: Option<HashSet<u32>>,
    phase: Phase,
    next: Option<Instant>,
    tries: u32,
    off: Option<String>,
    /// A look asked for by a row (said in the footer), not only the keep's.
    told: bool,
    /// The look after the changes: only counts what stayed locked.
    verify: bool,
    opened: usize,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);
static ONCE: AtomicBool = AtomicBool::new(false);
static WORKING: AtomicBool = AtomicBool::new(false);

pub fn want_once() {
    ONCE.store(true, Ordering::Relaxed);
}

pub fn busy(keep: bool) -> bool {
    keep || ONCE.load(Ordering::Relaxed) || WORKING.load(Ordering::Relaxed)
}

/// Whether the routine is Octane's, byte for byte, on 1.0.2.1.
fn routine_gate(game: &Game) -> Result<(), String> {
    if !game.vipers_build {
        return Err("Not in this executable: the unlocks need game build 1.0.2.1 (stamp 0x6AF783D4).".into());
    }
    match mem::read_vec(game.base + ROUTINE as usize, ROUTINE_STARTS.len()) {
        Some(have) if have == ROUTINE_STARTS => Ok(()),
        _ => Err("Not in this executable: the game's reward routine is not where Octane found it.".into()),
    }
}

/// The rows' gate: the routine's bytes, and the lists not given up on.
pub fn gate(game: &Game) -> Result<(), String> {
    routine_gate(game)?;
    let st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    match st.as_ref().and_then(|s| s.off.clone()) {
        Some(why) => Err(format!("Unlocks don't work here: {why}.")),
        None => Ok(()),
    }
}

fn u16_at(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}
fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap_or_default())
}
fn u64_at(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap_or_default())
}

/// A list whose address and u16 length stand in a game object (Octane's readList).
fn list(object: usize, address_at: usize, count_at: usize, row: usize) -> Option<Vec<u8>> {
    let rows = mem::read_u64(object + address_at)? as usize;
    let count = mem::read_vec(object + count_at, 2).map(|b| u16_at(&b, 0))? as usize;
    if count == 0 {
        return None;
    }
    mem::read_vec(rows, count * row)
}

/// The catalog's items of the kinds GHST opens, less every item a paid edition's award holds.
pub fn openable(catalog: &[(u32, u32)], paid: &HashSet<u32>) -> HashSet<u32> {
    catalog
        .iter()
        .filter(|(id, t)| kind_of(*t).is_some() && !paid.contains(id))
        .map(|(id, _)| *id)
        .collect()
}

impl Game {
    fn held(&self, place: u32) -> usize {
        mem::read_u64(self.base + place as usize).unwrap_or(0) as usize
    }

    /// The table's size, count and rows' address, when it reads as a table.
    fn table_now(&self) -> Option<(u32, u64)> {
        let at = self.held(TABLE);
        let b = mem::read_vec(at, 16)?;
        let (size, count, rows) = (u32_at(&b, 0), u32_at(&b, 4), u64_at(&b, 8));
        (at != 0 && size != 0 && size <= 1 << 18 && count != 0 && count <= size).then_some((size, rows))
    }

    /// The items that may be opened: the catalog read, the paid editions' awards read.
    fn read_items(&self) -> Result<HashSet<u32>, String> {
        let (catalog, awards) = (self.held(CATALOG), self.held(AWARDS));
        let rows = list(catalog, 0x58, 0x60, 0x68).ok_or("the catalog does not read")?;
        let award_rows = list(awards, 0x18, 0x20, 0x70).ok_or("the awards do not read")?;
        let items: Vec<(u32, u32)> = rows.as_chunks::<0x68>().0.iter().map(|r| (u32_at(r, 0x10), u32_at(r, 0x18))).collect();
        let mut paid = HashSet::new();
        let mut seen = 0;
        for a in award_rows.as_chunks::<0x70>().0 {
            if !PAID.contains(&u32_at(a, 0)) {
                continue;
            }
            seen += 1;
            let n = u16_at(a, 0x38) as usize;
            if n == 0 {
                continue;
            }
            let held = mem::read_vec(u64_at(a, 0x30) as usize, n * 0x18).ok_or("an award's items do not read")?;
            paid.extend(held.as_chunks::<0x18>().0.iter().map(|e| u32_at(e, 0)));
        }
        if seen != PAID.len() || paid.is_empty() {
            return Err("the game's list of awards is another one".into());
        }
        let open = openable(&items, &paid);
        log(&format!(
            "unlock: {} vehicle parts, weapons and attachments may be opened; {} items of a paid edition left out",
            open.len(),
            paid.len()
        ));
        if open.is_empty() {
            return Err("no vehicle part or weapon was found in the catalog".into());
        }
        Ok(open)
    }

    /// The routine: one item given these flags (Octane's change()).
    ///
    /// # Safety
    /// On the title's thread; the gate passed.
    unsafe fn unlock_item(&self, item: u32, flags: u8) {
        #[repr(C)]
        struct What {
            item: u32,
            flags: u32,
            more: u32,
        }
        let what = What { item, flags: u32::from(flags), more: 0 };
        let table = self.held(TABLE);
        if table != 0 {
            // SAFETY: the game's reward routine at a place whose 28 bytes were checked: (table, what, reason).
            unsafe {
                std::mem::transmute::<usize, unsafe extern "win64" fn(usize, *const What, u32)>(
                    self.base + ROUTINE as usize,
                )(table, &what, LOADING);
            }
        }
    }

    /// One step of the unlocks, every update while busy.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn keep_unlocks(&self, frame: u64, keep: bool) {
        let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
        let st = guard.get_or_insert_with(State::default);
        if st.off.is_some() {
            ONCE.store(false, Ordering::Relaxed);
            WORKING.store(false, Ordering::Relaxed);
            return;
        }
        let now = Instant::now();
        match std::mem::take(&mut st.phase) {
            Phase::Changing { jobs, mut at } => {
                let end = (at + CHANGES).min(jobs.len());
                for &(item, flags) in &jobs[at..end] {
                    // SAFETY: forwarded; the gate passed when the look began.
                    unsafe { self.unlock_item(item, flags) };
                }
                at = end;
                if at < jobs.len() {
                    st.phase = Phase::Changing { jobs, at };
                } else {
                    st.opened = jobs.len();
                    st.verify = true;
                    st.next = Some(now + Duration::from_millis(500));
                    log(&format!("update {frame}: unlock: {} items given to the game's reward routine", jobs.len()));
                }
                return;
            }
            Phase::Reading { table, rows, mut locked, mut at } => {
                let end = (at + READS).min(rows.len());
                for &(item, flags_at) in &rows[at..end] {
                    let Some(b) = mem::read_vec(flags_at, 1) else {
                        self.unlock_retry(st, now, "a row's flags did not read");
                        return;
                    };
                    if !is_open(b[0]) {
                        locked.push((item, b[0] | OPEN));
                    }
                }
                at = end;
                if at < rows.len() {
                    st.phase = Phase::Reading { table, rows, locked, at };
                    return;
                }
                if self.table_now() != Some(table) {
                    self.unlock_retry(st, now, "a save was loaded while reading");
                    return;
                }
                let line = if st.verify {
                    st.verify = false;
                    if locked.is_empty() {
                        format!("Unlocks: {} items opened. Open the shop again to see them.", st.opened)
                    } else {
                        format!("Unlocks: {} opened, {} stayed locked.", st.opened.saturating_sub(locked.len()), locked.len())
                    }
                } else if locked.is_empty() {
                    "Unlocks: nothing is locked.".to_owned()
                } else {
                    log(&format!("update {frame}: unlock: {} of {} rows locked; opening them", locked.len(), rows.len()));
                    st.phase = Phase::Changing { jobs: locked, at: 0 };
                    return;
                };
                log(&format!("update {frame}: unlock: {line}"));
                if st.told {
                    knobs::notify(line, false);
                    st.told = false;
                }
                st.next = Some(now + EVERY);
                WORKING.store(false, Ordering::Relaxed);
                return;
            }
            Phase::Idle => {}
        }
        let asked = ONCE.swap(false, Ordering::Relaxed);
        if asked {
            st.told = true;
            st.next = None;
        }
        let due = st.next.is_none_or(|at| now >= at);
        if !due || !(asked || keep || st.verify || WORKING.load(Ordering::Relaxed)) {
            return;
        }
        if let Err(why) = routine_gate(self) {
            st.off = Some(why.clone());
            knobs::notify(why, true);
            return;
        }
        WORKING.store(true, Ordering::Relaxed);
        if st.items.is_none() {
            match self.read_items() {
                Ok(items) => st.items = Some(items),
                Err(why) => {
                    self.unlock_retry(st, now, &why);
                    return;
                }
            }
        }
        let items = st.items.as_ref().map_or_else(HashSet::new, Clone::clone);
        let Some(table) = self.table_now() else {
            self.unlock_retry(st, now, "the table does not read");
            return;
        };
        let Some(raw) = mem::read_vec(table.1 as usize, table.0 as usize * 16) else {
            self.unlock_retry(st, now, "the table's rows do not read");
            return;
        };
        let rows: Vec<(u32, usize)> = raw
            .as_chunks::<16>().0.iter()
            .map(|r| (u32_at(r, 0), u64_at(r, 8) as usize))
            .filter(|(item, _)| *item != 0 && items.contains(item))
            .collect();
        st.tries = 0;
        st.phase = Phase::Reading { table, rows, locked: Vec::new(), at: 0 };
    }

    fn unlock_retry(&self, st: &mut State, now: Instant, why: &str) {
        st.phase = Phase::Idle;
        st.tries += 1;
        log(&format!("unlock: not read this time ({why}); try {} of {TRIES}", st.tries));
        if st.tries >= TRIES {
            let line = format!("the game's lists can't be read ({why})");
            knobs::notify(format!("Unlocks don't work here: {line}."), true);
            st.off = Some(line);
            WORKING.store(false, Ordering::Relaxed);
        } else {
            st.next = Some(now + RETRY);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_and_weapons_open_clothes_and_paid_items_stay() {
        let catalog = [
            (1, 0x7A5E_4819),
            (2, 0xE68A_4A98),
            (3, 0xC38F_D3EF),
            (4, 0xC228_6F01),
            (5, 0xB9B4_0A57),
            (6, 0x7A5E_4819),
            (7, 0x1234_5678),
        ];
        let paid: HashSet<u32> = [6].into();
        let open = openable(&catalog, &paid);
        assert_eq!(open, [1, 2, 3].into());
    }

    #[test]
    fn open_means_all_three_flags() {
        assert!(is_open(OPEN));
        assert!(is_open(OPEN | 1));
        assert!(!is_open(2 | 4));
        assert_eq!(OPEN, 14);
    }

    #[test]
    fn the_routine_bytes_are_octanes() {
        assert_eq!(ROUTINE_STARTS.len(), 28);
        assert_eq!(&ROUTINE_STARTS[..4], &[0x56, 0x57, 0x55, 0x53]);
        assert_eq!((TABLE, CATALOG, AWARDS, ROUTINE), (0x0A92_2F90, 0x0ABB_75A0, 0x0ABB_81F8, 0x0093_E830));
    }
}
