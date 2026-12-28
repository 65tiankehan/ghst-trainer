# Notices and attribution

GHST Trainer (formerly leonida-trainer) is free software under the GNU General Public License, version 3 or (at your option) any later
version (`GPL-3.0-or-later`); the full text is in [LICENSE](LICENSE). It comes with NO WARRANTY.

It is a port, not original work. Almost all of the menu and the game actions are copied from, or closely follow,
the projects below. Each copied file keeps its original header and has a "Modified 2026-11-30 for
leonida-trainer" or "for GHST Trainer" note saying what changed. Files without that note in `crates/leonida-menu/src` are unchanged
copies.

## ProjectLeonida/mandy ("Leonida Continued"), GPL-3.0-or-later

<https://github.com/ProjectLeonida/mandy>, commit `17d4795931c72e0c6b6378d6d9babe2368dc292c`. The trainer menu
and its game actions were written by **NotRexed** (Mandy commits `12cbaab99`, `cfc7cff56`, `b6c06f9ec`, `7b7d36a31`,
`0ed5c935d`, `68a13c4d5`, `6dae2ac1d`). Mandy continues NotRexed's
[Leonida](https://github.com/ProjectLeonida/Leonida); the earlier history belongs to NotRexed and the contributors
listed there.

| Here | From Mandy |
|---|---|
| `crates/leonida-menu/src/{model,input,paint,font,gdi,poll}.rs` | `d3d12/crates/leonida-menu/src/`, unchanged |
| `crates/leonida-menu/src/{lib,app,knobs,tree,actions}.rs` | `d3d12/crates/leonida-menu/src/`, modified |
| `crates/leonida-sites/src/sites.rs` | `d3d12/crates/leonida-loader/src/game_actions.rs`, modified |
| `crates/leonida-sites/src/natives.rs` | `d3d12/crates/leonida-loader/src/natives.rs`, modified |
| `crates/leonida-sites/src/pattern.rs` | the `Pattern` type of `d3d12/crates/leonida-loader/src/vipatch.rs` only (none of its game patches) |
| `crates/ghst-trainer/src/game_actions.rs` | `d3d12/apps/leonida/src/game_actions.rs`, modified |
| `crates/ghst-trainer/src/mem.rs` | the `mem` module of `d3d12/apps/leonida/src/player.rs` |

## viper-community/viper, GPL-3.0-or-later

<https://github.com/viper-community/viper>. GHST Trainer copies VIper's trainer (`mods/examples/trainer`): its
pages, rows, numbers (fast run 1.5, slow motion 0.3, boost 50 m/s, more power 50 %, 250 rounds) and hotkeys (moved
off VIctory's keys; removed in v0.5.3). From `crates/viper-layout/src/game.rs`: the engine sites in `crates/leonida-sites/src/engine.rs`
(names, addresses, bytes and the offsets used with them), the weather names and hashes, and the hashes and argument
shapes of the script commands in `crates/ghst-trainer/src/game_actions/viper.rs`; from `crates/viper-rt/src/engine.rs`
and `crates/viper/src/{game,vehicles,ped_state}.rs`: how each row is done (v0.5.3's Ghost preview re-writes
`create_vehicle` and the world insert of `add_entity_to_world_and_wake`, `crates/ghst-trainer/src/game_actions/ghost.rs`) (re-written here for this DLL's call
path). Files with VIper's material say so in their header.

## kylepelham / El1xr, GPL-3.0

The call context of the title's native handlers and the form of a model's key (the low 64 bits of
MurmurHash3_x64_128 of the lower-cased name) are kylepelham/El1xr's findings (`modmenu/natives.rs`,
`modmenu/names.rs`), as credited in Mandy's `docs/mod-menu.md`. MurmurHash3 itself is Austin Appleby's
public-domain algorithm, written here from its definition.

## modpapi/scripthook-vi native database, CC BY 4.0

`crates/leonida-menu/src/catalog.rs` (the vehicle and weapon lists) is generated from its `names/vehicles.tsv` and
`names/weapons.tsv` (build 1794606036, Xbox 1.0.2.1), changed as its header says. `crates/leonida-menu/src/peds.rs`
is generated from `names/ped_models.tsv` of the same build (props and animation names dropped; hashes are the
table's `mm3_lo64`). The native hashes in
`game_actions.rs` (PLAYER_PED_ID, SET_ENTITY_INVINCIBLE, SET_ENTITY_COORDS,
GET_ENTITY_COORDS, CLEAR_PLAYER_WANTED_LEVEL, and IS_WAYPOINT_ACTIVE in `game_actions/ground.rs`) and the model and
pickup path (`REQUEST_MODEL`, `HAS_MODEL_LOADED`, `SET_PLAYER_MODEL`, `SET_MODEL_AS_NO_LONGER_NEEDED`,
`GET_ENTITY_MODEL`, `IS_PED_IN_ANY_VEHICLE`, `GET_ENTITY_HEADING`, `SET_ENTITY_HEADING`, `SET_CURRENT_PED_WEAPON`;
`DROP_PED_WEAPON` is VIper's hash) and what their arguments are come from modpapi/scripthook-vi's
native database (Creative Commons Attribution 4.0), as cited in Mandy, except `DROP_PED_WEAPON`, which is from
VIper's `viper-layout`.

## KillianG/gta6-mod-sdk, MIT

<https://github.com/KillianG/gta6-mod-sdk>, commit `8a48ccc`, MIT License, Copyright (c) 2026 KillianG. No code is
copied. The map waypoint's address for the 1.0.2.1 executable (`image+0x076CFCE0`: x, y, ground z; documented in
its `docs/build-6AF783D4.md`) is its finding, used in `crates/leonida-sites/src/engine.rs` (`waypoint::MAP_PLACE_RVA`).

From v0.4.4, Player > Money > Set cash past $20,000 (`crates/ghst-trainer/src/game_actions/risky/wallet.rs`) follows
its `src/game/wallet.cpp` and the "Wallet" section of `docs/build-6AF783D4.md` (read at commit `b862f47`): the cash
item and its layout (`currency_cash` 0x7C407083, amount at `+0x18`, definition at `+0x38`), the eleven function
addresses and their 12-byte signatures, the inplace-callback layout, the scan of the cash items and the HUD update
are KillianG's work; the Rust is GHST's. Its licence:

> MIT License
>
> Copyright (c) 2026 KillianG
>
> Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
> documentation files (the "Software"), to deal in the Software without restriction, including without limitation
> the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and
> to permit persons to whom the Software is furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all copies or substantial portions of
> the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO
> THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
> AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF
> CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
> IN THE SOFTWARE.

## VIctory-NVIDIA, GPL-3.0-or-later

<https://github.com/trustno1-coder/VIctory-NVIDIA>, read at commit `c71899d9e862e1f3b1383f78b7f5cc42a2c2a9cf`.
No code of VIctory is copied here. The trainer relies on how VIctory loads mods (`apps/victory/src/play.rs`,
`load_mods`), how it maps the title (`crates/victory-loader/src/windows.rs`, `victory-image-<hash>.dll`) and how it
reads input (`crates/victory-hle/src/modules/gameinput.rs`).

## worldsmith by worldsmithh (WorldSmithTrainerVI), GPL-3.0-or-later

<https://github.com/worldsmithh/WorldSmithTrainerVI>, commit `ef4f3ca`. No worldsmith code is copied. From v0.4.9
GHST uses one method of worldsmith's: its "No wallet limit" (`core/src/wallet.rs`), which finds the wallet slot
`0xF8248DC6` in the cash item definition's table of 16-byte limit entries (table at `+0x40`, count at `+0x48`) and
lifts the $20,000 there to `0x7FFFFFFF`. GHST re-wrote it in its own code, reaching the definition through the cash
item it already finds for Set cash.

Also from v0.4.9, two more of worldsmith's methods, re-implemented in GHST's own code:
- **Injector for the Original CNF** (`tools/ghst-inject.cmd`, `tools/ghst-inject.ps1`), after worldsmith's
  `tools/cnf-larp-inject.cmd` / `.ps1`: wait for `larp.exe`, then load the DLL into it with `OpenProcess`,
  `VirtualAllocEx` + `WriteProcessMemory` of the UTF-16 path and `CreateRemoteThread` on `LoadLibraryW`.
- **Character switch** (`crates/ghst-trainer/src/game_actions/character_swap.rs`), after worldsmith's
  `core/src/swap.rs`: take over another ped with `CHANGE_PLAYER_TO_PED` (`_0x0AB768C90340657C`); the other lead
  through `GET_PARTNER_CHARACTER_HASH` -> `VI_GET_PERSISTENT_CHARACTER` -> `_GET_PERSCHAR_PED_INDEX`; nearest
  living non-story person within 10 m; a ped of a chosen model made beside you; back into your own ped.

worldsmith's `NOTICE.md` asks that any use of its methods credit "worldsmith by worldsmithh"; this section, the
README, the injector scripts' headers and the file headers of
`crates/ghst-trainer/src/game_actions/risky/wallet.rs` and `crates/ghst-trainer/src/game_actions/character_swap.rs`
do.

## What is not here

No game files, keys, executables, addresses of a run or code of the title are in this repository. The title's
code is found at run time by byte patterns (Mandy's) and VIper's published site bytes, in the user's own copy, on
the user's PC. The vehicle and weapon names are the game's display strings as listed in the native database
above; they belong to their owners.

## v0.4.0: ViceHook/ViceMenu (MIT), gta6master (MIT), MandyMenu (GPL-3.0-or-later)

From v0.4.6, World > Traffic and people > Off uses `CLEAR_AREA` with flag `0x0B5C0583`. That flag, and the finding that
flag 0 clears nothing, are from [fraustiz/fro-trainer](https://github.com/fraustiz/fro-trainer) (MIT, Copyright (c)
2026 Fraustiz): `nativedb/db/1794606036/coverage.md:208` and the comment at `samples/trainer/trainer.hpp` on
`world.cleararea`. No code is copied.


The same table as [THIRD_PARTY.md](THIRD_PARTY.md) (kept here too, since the release zip carries NOTICE.md):

| Project | License | What GHST uses | Where |
|---|---|---|---|
| [0x000NULL/vicehook](https://github.com/0x000NULL/vicehook) (ViceHook and ViceMenu), Copyright (c) 2026 Ethan Aldrich | MIT | Which natives ViceMenu calls for each row and with which arguments (`menu/menu.cpp`, lines cited per row), its NativeDB copy `data/natives-1794606036.json` (every v0.4.0 hash and argument count is checked against it; the NativeDB data is CC BY 4.0, see below). Re-written in Rust; no C++ copied. | `crates/ghst-trainer/src/game_actions/{more,fixes,nat}.rs`, `viper.rs` (fallbacks) |
| [oakboat/gta6master](https://github.com/oakboat/gta6master), Copyright (c) 2026 gta6master contributors | MIT | The money path (offsets, request layout, batches and read-back: `src/player_progress.cpp:96-268`), the attribute rank and statistic hashes (`:17-27, 162-174`), the nitrous part and fill hashes and the breath value (`src/trainer_features.cpp`), SET_PED_CAN_RAGDOLL's hash. From v0.4.8: the vehicle categories (Boats, Helicopters, Planes) of `analysis/ps5-vehicle-catalog.csv`, used as facts to sort the Boats and Aircraft tabs. Re-written in Rust. | `game_actions/risky.rs`, `more.rs`, `nat.rs` |
| [tsuremen2/MandyMenu](https://github.com/tsuremen2/MandyMenu) | GPL-3.0-or-later | The model request before a spawn and the warning not to poll HAS_MODEL_LOADED off a script (`src/spawn.rs:536-552`), the health cheat's handler address (compared in the log only), the game's 6-star cap (`spawn.rs:55`). | `game_actions.rs` (spawn hold), `fixes.rs` |
| [viper-community/viper](https://github.com/viper-community/viper) | GPL-3.0-or-later | As before (NOTICE.md); its cutscene force path is now also used as Skip cutscene's fallback. | `viper.rs`, `viper_port.rs` |
| NativeDB (in ViceHook's `data/` and modpapi/scripthook-vi's `names/`) | CC BY 4.0 | Native names, hashes and argument counts for build 1794606036 (1.0.2.1). | `nat.rs` |

MIT notice (ViceHook, gta6master):

> Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
> documentation files (the "Software"), to deal in the Software without restriction, including without limitation
> the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and
> to permit persons to whom the Software is furnished to do so, subject to the following conditions: The above
> copyright notice and this permission notice shall be included in all copies or substantial portions of the
> Software. THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT
> LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
> SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
> OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
> DEALINGS IN THE SOFTWARE.

From v0.5.0, more of worldsmith's methods, re-implemented in GHST's own code:
- **God mode fallback** (`crates/ghst-trainer/src/game_actions/god.rs`), after worldsmith's `set_god`
  (`core/src/player.rs`): the ped's 19 damage multipliers set to 0 / 1.
- **Clear wanted level and heat** (`crates/ghst-trainer/src/game_actions/heat.rs`), after worldsmith's `clear_all`
  (`core/src/wanted.rs`): the same natives in the same order.

From v0.5.1, one more of worldsmith's methods, re-implemented in GHST's own code:
- **Register vehicle** (`crates/ghst-trainer/src/game_actions/more.rs`, `register_vehicle`), after worldsmith's
  `garage::legitimize` (`core/src/garage.rs`): the owned decorator `0x05C88851` and `0x2819DF1C` set, `0xEFBEAB71`
  cleared with `DECOR_SET_BOOL`, then `_0x61DEA2C9752A9062 (vehicle, false)` and
  `SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER`. worldsmith's inventory record for the car (its garage functions at fixed
  offsets) is not used: those offsets are not verified for this build.

From v0.5.1, gta6master's `analysis/ps5-vehicle-catalog.csv` (MIT, above) also gives the game class of every
catalog model (`category_en`, all 24 classes), used as facts to group the Vehicles and Motorbikes tabs
(`crates/leonida-menu/src/classes.rs`, `GAME_CLASS`).

No GTA Wiki or game picture is in the repository or the release: the preview box reads pictures the player adds in
`ghst-previews` beside the DLL (ignored by git).

From v0.5.4, one more of worldsmith's methods, re-implemented in GHST's own code:
- **My cars** (`crates/ghst-trainer/src/game_actions/kit/garage.rs`), after worldsmith's garage reader
  (`core/src/garage.rs`, read in the fork Zyder99/worldsmith-prone-firing, commit `68bdaec`): the vehicle slots
  `slotid_vehicle_0` to `39` in the player's inventory, the group and item layout, and the
  `vehiclespec_<model>_base_spec_item` name. No worldsmith code is copied.

## v0.5.4: Octane (MIT), Kerosene (MIT), kk-nice's PR #18

See [THIRD_PARTY.md](THIRD_PARTY.md): Octane (Copyright (c) 2026 Nihtmaere) for the bank deposit and unlocks,
Kerosene (Copyright (c) 2026 ACDevkit and the Kerosene contributors) for the fuel natives and part names, ViceHook
for the part natives, and kk-nice's PR #18 for Teleport to waypoint with the vehicle. All re-written in Rust under
their MIT notices (quoted in THIRD_PARTY.md).

## v0.5.6: Kerosene (MIT), Traffic and Pedestrians off

Traffic off and Pedestrians off stay off by holding the density natives every update, the ambient vehicle range and
ambient ped density at 0, and sweeping the ambient cars and people near the player every 400 ms. The method is
Kerosene's "Density None" (Copyright (c) 2026 ACDevkit and the Kerosene contributors, MIT; its change is akarakalp's
pull request #111; see THIRD_PARTY.md), re-written in Rust in `crates/ghst-trainer/src/game_actions/population.rs`
and `viper_port.rs`. ViceHook and VINCO (MIT) were read for the same rows; they only hold the density natives.
Nothing was copied from any of them.

## v0.5.5: Kerosene (MIT), character swap

The order of the character swap (free the target, switch, reset the new character's flags, handle the old ped) follows
Kerosene's `switchLead` (Copyright (c) 2026 ACDevkit and the Kerosene contributors, MIT; see THIRD_PARTY.md),
re-written in Rust in `crates/ghst-trainer/src/game_actions/character_swap.rs`. Octane (MIT) and worldsmith by
worldsmithh were read for the same part; nothing was copied from them.

## v0.5.10: Real Driver's Mod (no license, optional, installed separately)

Vehicles > Driver Mod works with Real Driver's Mod (https://github.com/driftlover123/real-drivers-mod), which the
player installs himself. No code of it is used (see THIRD_PARTY.md).
