# GHST Trainer v0.5.7: SixM (6M) audit

Generated from the menu tree on `feat/v0.5.7-sixm` (from origin/main 5e6b63d, v0.5.6). Every row of all 18 pages is classed. Nothing here was tried in the game under SixM: there is no SixM log from acedeeno yet, so every class is an expectation from the sources, not a test result.

## What SixM is (sources)

- **traidy2222/sixm** (GPL-3.0-or-later), "Multiplayer for Larp, as a mod": https://github.com/traidy2222/sixm . Players copy `sixm.dll` and `sixm_host.dll` into the Larp runner's mods folder (typically `bin/mods`), start the runner with mods enabled, and press F8 to pick a server (README; `mods/sixm/INSTALL.txt`; `docs/players/getting-started.md`). `sixm_host.dll` is a "standalone mod API host for Larp-derived DLL loaders"; runners that already have SixM API v4 start the client themselves. An optional `SixM-Windows-Launcher.zip` exists. Latest release p11.196 (build 191), Dec 14 2026 11:37 AM ET.
- Vodka is one of the runners SixM lists (`.github/ISSUE_TEMPLATE/bug_report.yml`: Stock larp, Vodka, LarpCity, Another fork or loader), and SixM's render code mentions VODKA with DLSS frame generation (`crates/sixm-egui/src/hook.rs`). Vodka v0.7.1 loads `.dll` / `.asi` mods from `mods\` beside `vodka.exe` (https://github.com/skuza-oss/vodka README, "Mods"). So Vodka can stay the loader; SixM is two more DLLs beside GHST. Whether Vodka + SixM + GHST together have been tested by anyone: unknown.
- Other projects also use the name SixM: the sixm.win launcher (https://github.com/PlaySixM/launcher, launcher source MPL-2.0, runtime binaries only, Larp 1.3.0, F8 menu; its player guide says "SixM Online supports the optional Kerosene 0.11.0-alpha" and "Changes made through Kerosene can stay local to your game": https://sixm.win/docs/player-alpha/), getsixm.com, and CodingRule/SixM which says it moved to ReVIvedMP. Which one acedeeno runs is **unknown**. The module names of the sixm.win build are unknown (closed binaries); detection looks for `sixm.dll`, `sixm_host.dll` and `sixm_game.dll` (the last from https://github.com/XmYx/sixm-releases).

## How SixM treats the game (traidy2222/sixm source and docs)

- **Networking is SixM's own.** "The game has no netcode we can use (its network natives are stubs)" (`mods/sixm/REPLICATION.md`). Shared things have one owner; everyone else shows a clone driven by the owner's state. "A car you create is in your game only; for one that everyone sees, use `spawn_car` in a resource" (`docs/modding/native-mods.md`).
- **Clock, weather, wanted level.** While connected in free roam, "the game's own clock is stopped and set to the server's every second", the server's weather is applied, and "No wanted level while connected (the game's max is put back after)" (`mods/sixm/src/combat.rs`, `apply_world`). In a race the race's own time, weather and traffic apply. Story mode on a server keeps the game's own clock and weather (`mods/sixm/src/story.rs`).
- **Slow motion.** Online, SixM hooks the five time-speed stores and stores 1.0 instead (`mods/sixm/src/slow_time.rs`).
- **Population.** Free-roam hosts can limit traffic and pedestrians (`docs/players/playing.md`). With the server's ambient off, SixM zeroes ped and traffic density every frame (`combat.rs`). A follower client suppresses local traffic near its source and replaces it with replicas (`mods/sixm/src/npcs.rs`, `docs/world/01-population.md`). So GHST's density writes and its sweep compete with SixM's.
- **Client mods.** SixM documents native DLL mods beside it (`docs/modding/native-mods.md`) and has server resources in Luau. It does not document blocking other mods' natives or script threads. No anti-cheat behaviour was found in the docs read; unknown for sure.
- **Other menus.** No GitHub mod menu was found that states SixM support, except sixm.win's note about Kerosene 0.11.0-alpha (above).

## Network control

The 1.0.2.1 natives table (ViceHook's copy, MIT, `data/natives-1794606036.json`) lists `NETWORK_REQUEST_CONTROL_OF_NETWORK_ID` (0xD050042F598F4C99) and `NETWORK_HAS_CONTROL_OF_NETWORK_ID` (0x1FDEAE79B2C9F8F0). SixM's native reference marks both **stub** in this build: the request "does nothing", the check "returns true" (https://github.com/traidy2222/sixm/blob/main/crates/larp-mod-api/natives/reference/NETWORK.md). GHST's `nat.rs` has no NETWORK_ native. So v0.5.7 does **not** request network control: the call would do nothing, and the check would always say yes. Ownership rows stay enabled; a failure is logged with `sixm:`.

## Classes

| Class | Meaning | Orange star + "May not work in 6M" |
|---|---|---|
| Menu only (likely works) | Menu settings, navigation, read-outs, saved positions | no |
| Likely works | Acts on you or your own client; no SixM conflict known | no |
| Needs ownership | Acts on a car, or moves you with your car; in SixM that car may be a replica owned by another player, and spawned cars are local only | no |
| Likely overridden by SixM / server | Clock, weather, rain, wind, wanted level, police, population, slow motion | yes |
| Story-only systems | Story money and bank, garage records, register vehicle, character swap and ped models, leads, missions, story progress, unlocks | yes |

## Counts

| Page | Rows | Menu only (likely works) | Likely works | Needs ownership | Likely overridden by SixM / server | Story-only systems |
|---|---|---|---|---|---|---|
| 0 Player | 27 | 3 | 17 | 0 | 5 | 2 |
| 1 Character | 863 | 0 | 0 | 0 | 0 | 863 |
| 2 Weapons | 66 | 1 | 65 | 0 | 0 | 0 |
| 3 Vehicles | 250 | 2 | 243 | 5 | 0 | 0 |
| 4 Motorbikes | 27 | 0 | 27 | 0 | 0 | 0 |
| 5 Boats | 32 | 0 | 32 | 0 | 0 | 0 |
| 6 Aircraft | 23 | 0 | 23 | 0 | 0 | 0 |
| 7 Teleport | 15 | 3 | 0 | 10 | 0 | 2 |
| 8 World | 33 | 5 | 5 | 1 | 18 | 4 |
| 9 Settings | 9 | 9 | 0 | 0 | 0 | 0 |
| 10 Weather | 3 | 0 | 0 | 0 | 3 | 0 |
| 11 Time of day | 4 | 0 | 0 | 0 | 4 | 0 |
| 12 Customize | 35 | 1 | 0 | 34 | 0 | 0 |
| 13 Info | 5 | 5 | 0 | 0 | 0 | 0 |
| 14 Attributes | 8 | 0 | 0 | 0 | 0 | 8 |
| 15 Money | 13 | 0 | 0 | 0 | 0 | 13 |
| 16 More vehicle options | 35 | 2 | 2 | 25 | 0 | 6 |
| 17 Rims | 475 | 0 | 0 | 475 | 0 | 0 |
| **All** | **1923** | **31** | **414** | **550** | **30** | **898** |

Rows stay enabled in every class. Nothing is greyed out.

## Riskiest rows

- Traffic, Traffic level, Pedestrians, Pedestrian level, Clear area, No random police/trains/boats, People flee: SixM runs its own population and replicas, and may put density back every frame.
- Morning, Noon, Evening, Night, Sunrise, Hour, Hour forward/back, Freeze time, Sync with system, Weather, Natural, Freeze weather, Rain, Wind: the server's clock and weather are written every second while connected in free roam.
- Slow motion: SixM forces the time speed back to 1.0 while online.
- Wanted level, Never wanted, Clear wanted level and heat, Police ignore you, Everyone ignores you: max wanted level is held at 0 while connected.
- Money presets, BuckMe, Wallet & bank status, My cars, Register vehicle, unlocks: story save systems; SixM free roam uses its own save.
- Character page (Switch Jason / Lucia, Play as nearest person, Yourself, every ped), Go to / Bring the other protagonist, Attributes, Relationship and Criminal status, mission and cutscene skips: story systems; SixM has its own character models (F3).
- Customize, rims, current-vehicle rows, waypoint teleport with the car: fine on a car you drive or spawned yourself; unknown on a car another player owns.

## Every row

### Page 0: Player (27 rows)

| Row id | Label | Class | Note added |
|---|---|---|---|
| `player.god` | God mode | Likely works |  |
| `player.never_wanted` | Never wanted | Likely overridden by SixM / server | yes |
| `player.heat_clear` | Clear wanted level and heat | Likely overridden by SixM / server | yes |
| `player.heal` | Heal | Likely works |  |
| `player.ammo` | Infinite ammo | Likely works |  |
| `go.money` | Money (ONLINE/RISKY) | Menu only (likely works) |  |
| `player.stamina` | Infinite stamina | Likely works |  |
| `player.fast_run` | Fast run | Likely works |  |
| `player.proof_bullet` | Bulletproof | Likely works |  |
| `player.proof_fire` | Fireproof | Likely works |  |
| `player.proof_explosion` | Explosion-proof | Likely works |  |
| `player.proof_fall` | No fall damage | Likely works |  |
| `player.no_ragdoll` | No ragdoll | Likely works |  |
| `go.character` | Character | Menu only (likely works) |  |
| `player.relationship` | Relationship status | Story-only systems | yes |
| `player.criminal` | Criminal status | Story-only systems | yes |
| `player.wanted` | Wanted level | Likely overridden by SixM / server | yes |
| `more.invisible` | Invisible | Likely works |  |
| `more.police_ignore` | Police ignore you | Likely overridden by SixM / server | yes |
| `more.everyone_ignore` | Everyone ignores you | Likely overridden by SixM / server | yes |
| `more.super_jump` | Super jump | Likely works |  |
| `more.noclip` | Noclip | Likely works |  |
| `more.freeze` | Freeze in place | Likely works |  |
| `more.breath` | Long breath | Likely works |  |
| `more.armour` | Refill vitals and armour | Likely works |  |
| `player.regen` | Health regen | Likely works |  |
| `go.attributes` | Attributes | Menu only (likely works) |  |

### Page 1: Character (863 rows)

| Row id | Label | Class | Note added |
|---|---|---|---|
| `swap.lead` | Switch Jason / Lucia | Story-only systems | yes |
| `swap.nearest` | Play as nearest person | Story-only systems | yes |
| `ped.yourself` | Yourself | Story-only systems | yes |
| `ped.*` | Every character in the list (ped.<hash>), 860 rows | Story-only systems | yes |

### Page 2: Weapons (66 rows)

| Row id | Label | Class | Note added |
|---|---|---|---|
| `more.explosive` | Explosive bullets | Likely works |  |
| `more.one_shot` | One-shot kills | Likely works |  |
| `weapons.full_mod` | Fully mod my gun | Likely works |  |
| `weapons.pickup` | Give to | Menu only (likely works) |  |
| `weapons.loadout` | Give loadout | Likely works |  |
| `more.weapons_basic` | Weapon set: Basic | Likely works |  |
| `more.weapons_gunslinger` | Weapon set: Gunslinger | Likely works |  |
| `more.weapons_heavy` | Weapon set: Heavy | Likely works |  |
| `more.weapons_stealth` | Weapon set: Stealth | Likely works |  |
| `weapon.*` | Every weapon in the list (weapon.<hash>), 57 rows | Likely works |  |

### Page 3: Vehicles (250 rows)

| Row id | Label | Class | Note added |
|---|---|---|---|
| `vehicles.spawn_mode` | Spawn mode | Menu only (likely works) |  |
| `vehicle.flip` | Flip upright | Needs ownership |  |
| `vehicle.boost` | Boost | Needs ownership |  |
| `vehicle.god` | Invincible vehicle | Needs ownership |  |
| `vehicle.engine` | Engine | Needs ownership |  |
| `vehicle.power` | More power | Needs ownership |  |
| `go.vehicle_more` | More vehicle options | Menu only (likely works) |  |
| `model.*` | Every vehicle in the spawn list (model.<name>), 243 rows | Likely works |  |

### Page 4: Motorbikes (27 rows)

| Row id | Label | Class | Note added |
|---|---|---|---|
| `model.*` | Every vehicle in the spawn list (model.<name>), 27 rows | Likely works |  |

### Page 5: Boats (32 rows)

| Row id | Label | Class | Note added |
|---|---|---|---|
| `model.*` | Every vehicle in the spawn list (model.<name>), 32 rows | Likely works |  |

### Page 6: Aircraft (23 rows)

| Row id | Label | Class | Note added |
|---|---|---|---|
| `model.*` | Every vehicle in the spawn list (model.<name>), 23 rows | Likely works |  |

### Page 7: Teleport (15 rows)

| Row id | Label | Class | Note added |
|---|---|---|---|
| `world.waypoint` | Teleport to waypoint | Needs ownership |  |
| `teleport.vehicle_waypoint` | Teleport vehicle to waypoint | Needs ownership |  |
| `teleport.save` | Save position | Menu only (likely works) |  |
| `teleport.load` | Saved position | Needs ownership |  |
| `teleport.undo` | Undo teleport | Needs ownership |  |
| `teleport.forward` | Forward 10 m | Needs ownership |  |
| `more.tp_fwd50` | Forward 50 m | Needs ownership |  |
| `more.tp_up` | Up 10 m | Needs ownership |  |
| `more.tp_down` | Down 10 m | Needs ownership |  |
| `more.tp_other` | Go to the other protagonist | Story-only systems | yes |
| `more.bring_other` | Bring the other protagonist | Story-only systems | yes |
| `more.tp_save2` | Save position 2 | Menu only (likely works) |  |
| `more.tp_load2` | Position 2 | Needs ownership |  |
| `more.tp_save3` | Save position 3 | Menu only (likely works) |  |
| `more.tp_load3` | Position 3 | Needs ownership |  |

### Page 8: World (33 rows)

| Row id | Label | Class | Note added |
|---|---|---|---|
| `world.clear_area` | Clear area | Likely overridden by SixM / server | yes |
| `more.traffic_on` | Traffic | Likely overridden by SixM / server | yes |
| `more.traffic_level` | Traffic level | Likely overridden by SixM / server | yes |
| `more.peds_on` | Pedestrians | Likely overridden by SixM / server | yes |
| `more.peds_level` | Pedestrian level | Likely overridden by SixM / server | yes |
| `world.morning` | Morning | Likely overridden by SixM / server | yes |
| `world.noon` | Noon | Likely overridden by SixM / server | yes |
| `world.evening` | Evening | Likely overridden by SixM / server | yes |
| `world.night` | Night | Likely overridden by SixM / server | yes |
| `time.paused` | Freeze time | Likely overridden by SixM / server | yes |
| `go.weather` | Weather | Menu only (likely works) |  |
| `world.slow` | Slow motion | Likely overridden by SixM / server | yes |
| `world.skip_mission` | Skip mission | Story-only systems | yes |
| `world.skip_checkpoint` | Skip checkpoint on fail | Story-only systems | yes |
| `world.skip_cutscene` | Skip cutscene | Story-only systems | yes |
| `world.mission_patches` | Allow mission script patches | Story-only systems | yes |
| `go.time` | Time of day | Menu only (likely works) |  |
| `world.inspect` | Inspect | Menu only (likely works) |  |
| `world.companion` | Spawn companion | Needs ownership |  |
| `world.prop` | Spawn prop | Likely works |  |
| `world.look` | What am I looking at | Menu only (likely works) |  |
| `more.sunrise` | Sunrise | Likely overridden by SixM / server | yes |
| `more.no_cops` | No random police | Likely overridden by SixM / server | yes |
| `more.no_trains` | No random trains | Likely overridden by SixM / server | yes |
| `more.no_boats` | No random boats | Likely overridden by SixM / server | yes |
| `more.peds_flee` | People flee | Likely overridden by SixM / server | yes |
| `more.gravity` | Gravity | Likely works |  |
| `more.rain` | Rain | Likely overridden by SixM / server | yes |
| `more.wind` | Wind | Likely overridden by SixM / server | yes |
| `more.clear_effects` | Clear screen effects | Likely works |  |
| `more.stop_shake` | Stop camera shake | Likely works |  |
| `more.next_radio` | Next radio track | Likely works |  |
| `go.info` | Info | Menu only (likely works) |  |

### Page 9: Settings (9 rows)

| Row id | Label | Class | Note added |
|---|---|---|---|
| `menu.scale` | Menu size | Menu only (likely works) |  |
| `menu.side` | Menu side | Menu only (likely works) |  |
| `menu.opacity` | Panel opacity | Menu only (likely works) |  |
| `menu.motion` | Motion | Menu only (likely works) |  |
| `settings.mission_patches` | Allow mission script patches | Menu only (likely works) |  |
| `settings.previews` | Previews | Menu only (likely works) |  |
| `settings.ghost` | Ghost preview | Menu only (likely works) |  |
| `settings.badges` | Stars | Menu only (likely works) |  |
| `settings.about` | About | Menu only (likely works) |  |

### Page 10: Weather (3 rows)

| Row id | Label | Class | Note added |
|---|---|---|---|
| `weather.type` | Weather | Likely overridden by SixM / server | yes |
| `weather.natural` | Natural | Likely overridden by SixM / server | yes |
| `weather.freeze` | Freeze weather | Likely overridden by SixM / server | yes |

### Page 11: Time of day (4 rows)

| Row id | Label | Class | Note added |
|---|---|---|---|
| `time.hour` | Hour | Likely overridden by SixM / server | yes |
| `time.forward` | Hour forward | Likely overridden by SixM / server | yes |
| `time.back` | Hour back | Likely overridden by SixM / server | yes |
| `time.system` | Sync with system | Likely overridden by SixM / server | yes |

### Page 12: Customize (35 rows)

| Row id | Label | Class | Note added |
|---|---|---|---|
| `more.nitrous` | Nitrous | Needs ownership |  |
| `custom.max_all` | Max all performance | Needs ownership |  |
| `custom.engine` | Engine | Needs ownership |  |
| `custom.transmission` | Transmission | Needs ownership |  |
| `custom.brakes` | Brakes | Needs ownership |  |
| `custom.suspension` | Suspension | Needs ownership |  |
| `custom.primary` | Primary colour | Needs ownership |  |
| `custom.secondary` | Secondary colour | Needs ownership |  |
| `custom.paint3` | Third colour | Needs ownership |  |
| `custom.tint` | Window tint | Needs ownership |  |
| `custom.neon_colour` | Neon kit | Needs ownership |  |
| `custom.wheels` | Wheel style | Needs ownership |  |
| `go.rims` | Rims | Menu only (likely works) |  |
| `custom.random` | Random custom | Needs ownership |  |
| `custom.stock` | Stock | Needs ownership |  |
| `custom.neon_front` | Neon front | Needs ownership |  |
| `custom.neon_sides` | Neon sides | Needs ownership |  |
| `custom.neon_rear` | Neon rear | Needs ownership |  |
| `custom.light_colour` | Light colour | Needs ownership |  |
| `custom.livery` | Livery | Needs ownership |  |
| `custom.body` | Body parts | Needs ownership |  |
| `custom.plates` | Plates | Needs ownership |  |
| `custom.horn` | Horn | Needs ownership |  |
| `custom.siren` | Siren | Needs ownership |  |
| `custom.tires` | Tires | Needs ownership |  |
| `custom.spoiler` | Spoiler | Needs ownership |  |
| `custom.bumpers` | Bumpers | Needs ownership |  |
| `custom.hood` | Hood | Needs ownership |  |
| `custom.skirts` | Side skirts | Needs ownership |  |
| `custom.exhaust` | Exhaust | Needs ownership |  |
| `custom.roof` | Roof | Needs ownership |  |
| `custom.interior` | Interior | Needs ownership |  |
| `custom.seats` | Seats | Needs ownership |  |
| `custom.tail_tint` | Tail light tint | Needs ownership |  |
| `custom.pearlescent` | Pearlescent | Needs ownership |  |

### Page 13: Info (5 rows)

| Row id | Label | Class | Note added |
|---|---|---|---|
| `info.position` | Position | Menu only (likely works) |  |
| `info.speed` | Speed | Menu only (likely works) |  |
| `info.health` | Health | Menu only (likely works) |  |
| `info.wanted` | Wanted level | Menu only (likely works) |  |
| `info.fps` | FPS | Menu only (likely works) |  |

### Page 14: Attributes (8 rows)

| Row id | Label | Class | Note added |
|---|---|---|---|
| `attr.0.0` | Health | Story-only systems | yes |
| `attr.0.1` | Stamina | Story-only systems | yes |
| `attr.0.2` | Melee | Story-only systems | yes |
| `attr.0.3` | Focus | Story-only systems | yes |
| `attr.1.0` | Health | Story-only systems | yes |
| `attr.1.1` | Stamina | Story-only systems | yes |
| `attr.1.2` | Melee | Story-only systems | yes |
| `attr.1.3` | Focus | Story-only systems | yes |

### Page 15: Money (13 rows)

| Row id | Label | Class | Note added |
|---|---|---|---|
| `money.add.10000` | +$10,000 | Story-only systems | yes |
| `money.add.20000` | +$20,000 | Story-only systems | yes |
| `money.add.30000` | +$30,000 | Story-only systems | yes |
| `money.add.40000` | +$40,000 | Story-only systems | yes |
| `money.add.100000` | +$100,000 | Story-only systems | yes |
| `money.add.200000` | +$200,000 | Story-only systems | yes |
| `money.add.500000` | +$500,000 | Story-only systems | yes |
| `money.add.1000000` | +$1,000,000 | Story-only systems | yes |
| `money.status` | Wallet & bank status | Story-only systems | yes |
| `bank.add.10000` | +$10,000 to BuckMe | Story-only systems | yes |
| `bank.add.100000` | +$100,000 to BuckMe | Story-only systems | yes |
| `bank.add.1000000` | +$1,000,000 to BuckMe | Story-only systems | yes |
| `bank.add.10000000` | +$10,000,000 to BuckMe | Story-only systems | yes |

### Page 16: More vehicle options (35 rows)

| Row id | Label | Class | Note added |
|---|---|---|---|
| `more.veh_fix_tyres` | Fix tyres | Needs ownership |  |
| `more.veh_tyres` | Bulletproof tyres | Needs ownership |  |
| `more.veh_autorepair` | Auto repair | Needs ownership |  |
| `more.veh_invisible` | Invisible vehicle | Needs ownership |  |
| `more.veh_seatbelt` | Seatbelt | Needs ownership |  |
| `more.veh_doors_open` | Open doors | Needs ownership |  |
| `more.veh_doors_shut` | Shut doors | Needs ownership |  |
| `more.veh_lock` | Lock doors | Needs ownership |  |
| `more.veh_unlock` | Unlock doors | Needs ownership |  |
| `more.veh_spawn_clean` | Clean spawned cars | Needs ownership |  |
| `more.veh_remove_tracker` | Remove tracker | Needs ownership |  |
| `more.veh_register` | Register vehicle | Story-only systems | yes |
| `more.veh_lights` | Lights | Needs ownership |  |
| `more.veh_windows_down` | Windows down | Needs ownership |  |
| `more.veh_windows_up` | Windows up | Needs ownership |  |
| `more.veh_jump` | Vehicle jump | Needs ownership |  |
| `more.veh_stop` | Instant stop | Needs ownership |  |
| `more.veh_power` | Power multiplier | Needs ownership |  |
| `more.veh_speed_limit` | Top speed limit | Needs ownership |  |
| `more.veh_dirt` | Dirt | Needs ownership |  |
| `more.veh_enter_nearest` | Enter nearest vehicle | Needs ownership |  |
| `more.veh_explode` | Explode vehicle | Needs ownership |  |
| `more.nos` | NOS | Needs ownership |  |
| `more.nos_strength` | NOS strength | Likely works |  |
| `more.juggernaut` | JUGGERNAUT | Needs ownership |  |
| `more.juggernaut_strength` | JUGGERNAUT strength | Likely works |  |
| `go.customize` | Customize | Menu only (likely works) |  |
| `garage.list` | List my cars | Story-only systems | yes |
| `garage.spawn_all` | Spawn all my cars around me | Story-only systems | yes |
| `garage.clear` | Clear my spawned cars | Story-only systems | yes |
| `fuel.refuel` | Refuel | Needs ownership |  |
| `fuel.infinite` | Infinite fuel | Needs ownership |  |
| `vehicle.speedo` | Speedometer | Menu only (likely works) |  |
| `unlock.all` | Unlock all car parts & weapons | Story-only systems | yes |
| `unlock.keep` | Keep them unlocked | Story-only systems | yes |

### Page 17: Rims (475 rows)

| Row id | Label | Class | Note added |
|---|---|---|---|
| `rim.*` | Every rim (rim.<part>), 475 rows | Needs ownership |  |

