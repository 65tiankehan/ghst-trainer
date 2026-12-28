# Third-party material in GHST Trainer (from v0.4.0; v0.5.4 and v0.5.5 rows added)

GHST Trainer is GPL-3.0-or-later. What it takes from other projects, and under which license, is below; the older
credits (Mandy, VIper, kylepelham/El1xr, KillianG/gta6-mod-sdk, the scripthook-vi NativeDB) are in
[NOTICE.md](NOTICE.md). No code is copied from zzeerrzz/kaxus-menu (GPL-2.0-only, which can't be combined with
GPL-3.0) or from modpapi/scripthook-vi's code (no license); its NativeDB data is CC BY 4.0.

| Project | License | What GHST uses | Where |
|---|---|---|---|
| [0x000NULL/vicehook](https://github.com/0x000NULL/vicehook) (ViceHook and ViceMenu), Copyright (c) 2026 Ethan Aldrich | MIT | Which natives ViceMenu calls for each row and with which arguments (`menu/menu.cpp`, lines cited per row), its NativeDB copy `data/natives-1794606036.json` (every v0.4.0 hash and argument count is checked against it; the NativeDB data is CC BY 4.0, see below). Re-written in Rust; no C++ copied. | `crates/ghst-trainer/src/game_actions/{more,fixes,nat}.rs`, `viper.rs` (fallbacks) |
| [oakboat/gta6master](https://github.com/oakboat/gta6master), Copyright (c) 2026 gta6master contributors | MIT | The money path (offsets, request layout, batches and read-back: `src/player_progress.cpp:96-268`), the attribute rank and statistic hashes (`:17-27, 162-174`), the nitrous part and fill hashes and the breath value (`src/trainer_features.cpp`), SET_PED_CAN_RAGDOLL's hash. Re-written in Rust. | `game_actions/risky.rs`, `more.rs`, `nat.rs` |
| [tsuremen2/MandyMenu](https://github.com/tsuremen2/MandyMenu) | GPL-3.0-or-later | The model request before a spawn and the warning not to poll HAS_MODEL_LOADED off a script (`src/spawn.rs:536-552`), the health cheat's handler address (compared in the log only), the game's 6-star cap (`spawn.rs:55`). | `game_actions.rs` (spawn hold), `fixes.rs` |
| [viper-community/viper](https://github.com/viper-community/viper) | GPL-3.0-or-later | As before (NOTICE.md); its cutscene force path is now also used as Skip cutscene's fallback. | `viper.rs`, `viper_port.rs` |
| [Nihtmaere/Octane](https://github.com/Nihtmaere/Octane), Copyright (c) 2026 Nihtmaere | MIT | v0.5.4: the bank deposit (`src/cash.cpp` payBank: addresses, their bytes, the transaction steps, reason 0xBC9403C8) and the unlock table method (`src/unlocks.cpp`: addresses, bytes, kinds, paid award lists, per-frame limits). Re-written in Rust. | `game_actions/kit/{bank,unlocks}.rs` |
| [ACDevkit/Kerosene](https://github.com/ACDevkit/Kerosene), Copyright (c) 2026 ACDevkit and the Kerosene contributors | MIT | v0.5.4: the deposit reason and fuel natives (minimum fuel level as infinite fuel), the part names on the Customize rows, the siren finding. Re-written in Rust. | `game_actions/kit.rs`, `nat.rs`, `leonida-menu/src/parts_data.rs` |
| [ACDevkit/Kerosene](https://github.com/ACDevkit/Kerosene), Copyright (c) 2026 ACDevkit and the Kerosene contributors | MIT | v0.5.5: the order of a character swap (free the target, switch, then reset the flags and handle the old ped; src/game.cpp switchLead and the story-ped notes). Re-written in Rust as a per-update sequence. | `game_actions/character_swap.rs` |
| [0x000NULL/vicehook](https://github.com/0x000NULL/vicehook) | MIT | v0.5.4: the add / remove part natives and part ids behind Customize. | `game_actions/kit.rs`, `parts_data.rs` |
| worldsmith by worldsmithh ([WorldSmithTrainerVI](https://github.com/worldsmithh/WorldSmithTrainerVI); read in the fork Zyder99/worldsmith-prone-firing, commit `68bdaec`) | GPL-3.0-or-later | v0.5.4: the garage method only (`core/src/garage.rs`: where the inventory keeps the vehicle slots, the item layout, the spec item name). Re-implemented; no code copied. | `game_actions/kit/garage.rs` |
| kk-nice, [ghstace/ghst-trainer PR #18](https://github.com/ghstace/ghst-trainer/pull/18) | GPL-3.0-or-later (contributed to this project) | v0.5.4: Teleport to waypoint with the vehicle: the vehicle-handle fallback, land vehicles on the ground, boats onto water. Adapted (30 m and driver checks added, the aircraft branch left out). | `game_actions/ground.rs` |
| [Nihtmaere/Octane](https://github.com/Nihtmaere/Octane), Copyright (c) 2026 Nihtmaere | MIT | v0.5.5: each model's vehicle parts and part names (`data/Octane/parts.txt`), generated into `model_parts.rs` by `tools/model_parts.py`, for the Customize rows. | `model_parts.rs`, `game_actions/custom.rs` |
| [ACDevkit/Kerosene](https://github.com/ACDevkit/Kerosene), Copyright (c) 2026 ACDevkit and the Kerosene contributors | MIT | v0.5.5: sorting a model's parts by slot with the item-slot native (`src/vehshop.cpp` modelParts), the slot names, and the four police siren parts (`src/siren.cpp`). | `game_actions/custom.rs`, `kit.rs` |
| [ACDevkit/Kerosene](https://github.com/ACDevkit/Kerosene), Copyright (c) 2026 ACDevkit and the Kerosene contributors (the change is akarakalp's pull request #111) | MIT | v0.5.6: the method behind Traffic off and Pedestrians off staying off: density held every update, the ambient vehicle range and ambient ped density held at 0, and a throttled sweep removing ambient cars or people within 100 m while sparing the player, their vehicle and what GHST made (src/world.cpp "Density None", tick and clearArea). Re-written in Rust against GHST's own engine sites; no C++ copied. | game_actions/population.rs, viper_port.rs (sweep_population), more.rs, nat.rs |
| VINCO, Copyright (c) 2026 Ethan Aldrich | MIT | v0.5.5: research only for Fully mod my gun (its Weapon Workshop fit call is marked Lab); no code used. | `game_actions/gunmod.rs` |
| NativeDB (in ViceHook's `data/` and modpapi/scripthook-vi's `names/`) | CC BY 4.0 | Native names, hashes and argument counts for build 1794606036 (1.0.2.1). | `nat.rs` |

MIT notice (ViceHook, gta6master, Octane, Kerosene):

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

## v0.5.10: Real Driver's Mod (optional, installed separately)

[driftlover123/real-drivers-mod](https://github.com/driftlover123/real-drivers-mod), Real Driver's Mod: no license is
published, and it ships only a closed binary. It is an optional mod the player installs himself. GHST's Vehicles >
Driver Mod page only looks for its loaded file and ViceHook, reads `OpenMenu` from its `RealDriversMod.ini`, and
presses that key. No code, file or asset of it is used, copied or bundled in GHST.
