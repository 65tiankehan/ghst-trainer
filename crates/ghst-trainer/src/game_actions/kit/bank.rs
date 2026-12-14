//! Player > Money > BuckMe bank: money paid into the BuckMe account through the game's own deposit, the
//! transaction the game makes when you're paid (Octane by its authors, MIT, src/cash.cpp payBank, from Kerosene's
//! published notes, MIT). The balance is never written: the game's ledger finds the slots with room, a transaction
//! gets one entry per slot, and the game commits it. What goes over the account's limit isn't added.
//!
//! The functions are at fixed places of 1.0.2.1, so the rows are dimmed unless the executable is that build and the
//! first eight bytes at each place are the ones Octane checks. Rust has no SEH: a wrong place on a build that passed
//! would crash the game, which is why every byte check must pass first. Off with money = no under [risky].

use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use leonida_menu::knobs;

use super::dollars;
use crate::game_actions::{Game, read_u32};
use crate::log::line as log;
use crate::mem;

/// The money item, the BuckMe account and the reason "you were paid".
const MONEY: u32 = 0x7C40_7083;
const ACCOUNT: u32 = 0x545A_A73A;
const REASON: u32 = 0xBC94_03C8;

/// Octane's places (cash.cpp kGame), in its order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Place {
    Inventory,
    Holds,
    Account,
    Room,
    Begin,
    Entry,
    Add,
    Drop,
    Commit,
    Free,
}
/// Each function's place and the first eight bytes Octane checks there.
pub(super) const PLACES: [(u32, u64); 10] = [
    (0x050A_B0D0, 0x0000_17E8_28EC_8348),
    (0x00B1_EF00, 0x00A0_EC81_4853_5756),
    (0x0333_8D40, 0x0787_E858_058B_4856),
    (0x008F_8C70, 0x5756_5441_5641_5741),
    (0x02EC_2410, 0x8D48_D089_28EC_8348),
    (0x02EB_A520, 0x5355_5756_5641_5741),
    (0x015A_4F20, 0xEC81_4853_5756_5641),
    (0x00BF_E920, 0x4853_5756_5641_5741),
    (0x00DA_ABA0, 0x4820_EC83_4853_5756),
    (0x04D9_C130, 0xCCCC_CC00_0000_1BE9),
];
/// Globals: the player, the "no transaction" number and the new item's 16 bytes.
pub(super) const PLAYER: u32 = 0x0AB5_6E38;
const NO_TRANSACTION: u32 = 0x0AB3_CD80;
const NEW_ITEM: u32 = 0x0ABB_6900;
/// How long the balance is watched for the deposit to show.
const WAIT: Duration = Duration::from_secs(3);

/// A place money can go, and how much of the amount it takes (Octane's Slot).
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Slot {
    owner: u64,
    item: u64,
    more: [u64; 2],
    takes: i64,
    spare: u64,
    id: u32,
    end: u32,
}
/// Four slots of its own; with more, the game takes memory for them.
#[repr(C)]
struct Slots {
    room: u32,
    count: u32,
    first: *mut Slot,
    own: [Slot; 4],
}
const _: () = assert!(size_of::<Slot>() == 0x38);
const _: () = assert!(std::mem::offset_of!(Slot, takes) == 0x20);
const _: () = assert!(std::mem::offset_of!(Slot, id) == 0x30);
const _: () = assert!(std::mem::offset_of!(Slots, own) == 0x10);

#[repr(C, align(16))]
struct Entry([u8; 0x240]);
#[repr(C, align(16))]
struct Item([u8; 16]);

/// The checks of place_gate, done once.
static CHECKED: OnceLock<Result<(), String>> = OnceLock::new();
/// A deposit the game took, its balance watched: (before, asked, when).
static PENDING: Mutex<Option<(i64, i64, Instant)>> = Mutex::new(None);

pub fn busy() -> bool {
    PENDING.lock().is_ok_and(|p| p.is_some())
}

/// Whether the eight bytes at each place are Octane's (the build checked first).
pub(super) fn places_match(vipers_build: bool, read: impl Fn(u32) -> Option<u64>) -> Result<(), String> {
    if !vipers_build {
        return Err("the executable is not 1.0.2.1 (stamp 0x6AF783D4)".into());
    }
    for (i, &(rva, starts)) in PLACES.iter().enumerate() {
        match read(rva) {
            Some(have) if have == starts => {}
            have => {
                return Err(format!(
                    "the game's function {i} at +{rva:#x} starts {have:#018x?}, not {starts:#018x}"
                ));
            }
        }
    }
    Ok(())
}

/// The BuckMe rows' gate: the money ini, the build and Octane's bytes.
pub fn gate(game: &Game) -> Result<(), String> {
    if !crate::game_actions::viper::config().money {
        return Err("Off: money = no is set under [risky] in ghst-trainer.ini; remove it or set money = yes to allow it (story mode only; it changes your save).".into());
    }
    place_gate(game)
}

/// The build and Octane's bytes (also the garage's inventory gate).
pub(super) fn place_gate(game: &Game) -> Result<(), String> {
    CHECKED
        .get_or_init(|| {
            let r = places_match(game.vipers_build, |rva| mem::read_u64(game.base + rva as usize));
            log(&format!("bank: the game's deposit functions checked: {r:?}"));
            r
        })
        .clone()
        .map_err(|why| format!("Not in this executable: {why}."))
}

impl Game {
    fn place(&self, p: Place) -> usize {
        self.base + PLACES[p as usize].0 as usize
    }

    /// The player's inventory, as the game gives it (Octane's inventory()).
    ///
    /// # Safety
    /// On the title's thread; place_gate passed.
    pub(super) unsafe fn inventory_of_player(&self) -> Result<usize, String> {
        let player = mem::read_u64(self.base + PLAYER as usize).unwrap_or(0) as usize;
        if player < 0x10000 {
            return Err("there is no player".into());
        }
        let id = read_u32(player + 0x9C).ok_or("the player's inventory id does not read")?;
        // SAFETY: the game's function at a place whose bytes were checked: (inventory id) -> inventory.
        let inv = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(u32) -> usize>(self.place(Place::Inventory))(id)
        };
        if inv < 0x10000 {
            return Err("the player's inventory was not given".into());
        }
        Ok(inv)
    }

    /// What the BuckMe account holds.
    ///
    /// # Safety
    /// As inventory_of_player.
    unsafe fn buckme(&self) -> Result<i64, String> {
        // SAFETY: forwarded; (inventory, item, account) -> amount, as Octane's bankBalance.
        unsafe {
            let inv = self.inventory_of_player()?;
            let holds = std::mem::transmute::<usize, unsafe extern "win64" fn(usize, u32, u32) -> i64>(
                self.place(Place::Holds),
            );
            Ok(holds(inv, MONEY, ACCOUNT))
        }
    }

    /// BuckMe: one deposit through the game's ledger.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn bank_deposit(&self, amount: i64, frame: u64) -> Result<String, String> {
        gate(self)?;
        if busy() {
            return Err("the last deposit is still being checked".into());
        }
        // SAFETY: forwarded; the gate passed.
        let before = unsafe { self.buckme() }?;
        let paid = unsafe { self.pay(amount) };
        log(&format!(
            "update {frame}: bank: {} asked for, BuckMe before {}: {paid:?}",
            dollars(amount),
            dollars(before)
        ));
        match paid? {
            Paid::Yes => {
                *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some((before, amount, Instant::now()));
                Ok(format!("bank: {} paid in; watching the balance", dollars(amount)))
            }
            Paid::Full => {
                knobs::notify("BuckMe: your account is at its limit.", true);
                Ok("bank: no room in the account (at its limit)".into())
            }
        }
    }

    /// Octane's payBank: slots with room, one transaction, an entry per slot, committed.
    ///
    /// # Safety
    /// On the title's thread; the gate passed.
    unsafe fn pay(&self, amount: i64) -> Result<Paid, String> {
        // SAFETY: the game's functions at places whose bytes were checked, with Octane's arguments; every buffer is
        // ours and as long as Octane's.
        unsafe {
            let inv = self.inventory_of_player()?;
            let account = std::mem::transmute::<usize, unsafe extern "win64" fn(u32) -> usize>(
                self.place(Place::Account),
            )(ACCOUNT);
            let ledger = mem::read_u64(inv + 0x198).unwrap_or(0) as usize;
            if ledger < 0x10000 || account < 0x10000 {
                return Err("the ledger or the account was not found".into());
            }
            let mut slots = Box::new(Slots {
                room: 4,
                count: 0,
                first: std::ptr::null_mut(),
                own: [Slot::default(); 4],
            });
            let own = slots.own.as_mut_ptr();
            slots.first = own;
            let room = std::mem::transmute::<
                usize,
                unsafe extern "win64" fn(usize, u32, i64, *mut Slots, usize, usize) -> u8,
            >(self.place(Place::Room));
            let found = room(ledger, MONEY, amount, &mut *slots, account, 0) != 0;
            let begin = std::mem::transmute::<usize, unsafe extern "win64" fn(usize, u32, u8) -> usize>(
                self.place(Place::Begin),
            );
            let entry = std::mem::transmute::<
                usize,
                unsafe extern "win64" fn(*mut Entry, u32, i64, *const Slot, u32, u8, u32, *const Item, u64, u8),
            >(self.place(Place::Entry));
            let add = std::mem::transmute::<usize, unsafe extern "win64" fn(usize, *mut Entry, u8)>(
                self.place(Place::Add),
            );
            let drop = std::mem::transmute::<usize, unsafe extern "win64" fn(*mut Entry)>(self.place(Place::Drop));
            let mut deal = 0usize;
            let mut left = amount;
            let mut result = Ok(Paid::Full);
            let count = if found { slots.count as usize } else { 0 };
            for i in 0..count {
                if left <= 0 {
                    break;
                }
                let slot = *slots.first.add(i);
                if slot.id == 0 || slot.owner == 0 || slot.item == 0 || slot.takes <= 0 {
                    continue;
                }
                if deal == 0 {
                    deal = begin(ledger, REASON, 0);
                    if deal == 0 {
                        result = Err("the game opened no transaction".to_owned());
                        break;
                    }
                }
                let part = slot.takes.min(left);
                left -= part;
                let mut item = Item([0; 16]);
                if !mem::read(self.base + NEW_ITEM as usize, &mut item.0) {
                    result = Err("the new item's bytes do not read".to_owned());
                    break;
                }
                let mut buf = Box::new(Entry([0; 0x240]));
                entry(&mut *buf, MONEY, part, &slot, slot.id, 0, REASON, &item, 0, 1);
                add(deal, &mut *buf, 0);
                drop(&mut *buf);
            }
            if deal != 0 {
                let none = read_u32(self.base + NO_TRANSACTION as usize)
                    .ok_or("the no-transaction number does not read")?;
                let mut number = none;
                if read_u32(deal + 0x16C).unwrap_or(0) != 0 {
                    let commit = std::mem::transmute::<usize, unsafe extern "win64" fn(usize, *mut u32, *mut usize)>(
                        self.place(Place::Commit),
                    );
                    commit(ledger, &mut number, &mut deal);
                } else {
                    // Nothing in it: thrown away through its own table (slot 0x18), as the game and Octane do.
                    let table = mem::read_u64(deal).unwrap_or(0) as usize;
                    let toss = mem::read_u64(table + 0x18).unwrap_or(0) as usize;
                    if toss != 0 {
                        std::mem::transmute::<usize, unsafe extern "win64" fn(usize, i32)>(toss)(deal, 1);
                    }
                }
                if result.is_ok() {
                    result = if number == none {
                        Err("the game did not commit the transaction".to_owned())
                    } else {
                        Ok(Paid::Yes)
                    };
                }
            }
            if !slots.first.is_null() && slots.first != own {
                std::mem::transmute::<usize, unsafe extern "win64" fn(*mut Slot)>(self.place(Place::Free))(slots.first);
            }
            result
        }
    }

    /// Each update after a deposit: the balance read until it rises, for up to 3 s.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn keep_bank(&self, frame: u64) {
        let mut pending = PENDING.lock().unwrap_or_else(|e| e.into_inner());
        let Some((before, asked, at)) = *pending else { return };
        // SAFETY: forwarded; the gate passed before the deposit.
        let now = unsafe { self.buckme() }.unwrap_or(before);
        if now <= before && at.elapsed() < WAIT {
            return;
        }
        *pending = None;
        let came = now - before;
        let line = if came <= 0 {
            "BuckMe: the game didn't take the payment; try again outside a mission.".to_owned()
        } else if came < asked {
            format!("BuckMe: {} added; your account is at its limit now.", dollars(came))
        } else {
            format!("BuckMe: {} added.", dollars(came))
        };
        log(&format!("update {frame}: bank: {} -> {}: {line}", dollars(before), dollars(now)));
        knobs::notify(line, came <= 0);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Paid {
    Yes,
    Full,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_deposit_needs_the_build_and_every_one_of_octanes_bytes() {
        let right = |rva: u32| PLACES.iter().find(|p| p.0 == rva).map(|p| p.1);
        assert!(places_match(true, right).is_ok());
        assert!(places_match(false, right).is_err());
        let one_off = |rva: u32| right(rva).map(|b| if rva == 0x00DA_ABA0 { b ^ 1 } else { b });
        assert!(places_match(true, one_off).unwrap_err().contains("+0xdaaba0"));
        assert!(places_match(true, |_| None).is_err());
    }

    #[test]
    fn the_places_are_octanes() {
        assert_eq!(PLACES[Place::Inventory as usize].0, 0x050A_B0D0);
        assert_eq!(PLACES[Place::Account as usize].0, 0x0333_8D40);
        assert_eq!(PLACES[Place::Room as usize].0, 0x008F_8C70);
        assert_eq!(PLACES[Place::Begin as usize].0, 0x02EC_2410);
        assert_eq!(PLACES[Place::Entry as usize].0, 0x02EB_A520);
        assert_eq!(PLACES[Place::Add as usize].0, 0x015A_4F20);
        assert_eq!(PLACES[Place::Drop as usize].0, 0x00BF_E920);
        assert_eq!(PLACES[Place::Commit as usize].0, 0x00DA_ABA0);
        assert_eq!((MONEY, ACCOUNT, REASON), (0x7C40_7083, 0x545A_A73A, 0xBC94_03C8));
    }
}
