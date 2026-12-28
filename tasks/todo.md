# v0.5.10: Driver Mod bridge (Real Driver's Mod) in the Vehicle category (acedeeno, Dec 28 2026)

Branch feat/driver-mod-bridge off origin/main df7f50d (v0.5.9). PR to main; no merge, no release.
Real Driver's Mod (github.com/driftlover123/real-drivers-mod) has no license and ships a closed binary: nothing of it
is copied, bundled or inspected. Only its README.txt, repo README and CHANGELOG are read. acedeeno installs it himself.

- [x] Read toolchain (Rust 1.98.1, x86_64-pc-windows-msvc), CI (test, clippy -D warnings, release DLL), menu tree, config write_key.
- [x] Read RDM's README.txt for documented settings, ranges and ini key names.
- [x] Vehicles tab: one "Driver Mod" entry (Current vehicle group) opening a Driver Mod page.
- [x] Page: status row (RDM loaded or not, ViceHook present or not), Open Driver Mod menu (sends the OpenMenu key from
      RealDriversMod.ini [Controls], default Home), Get Driver Mod (repo page), the six groups as rows.
- [x] Find RealDriversMod.ini beside ViceHook.log / the mods folder. Generalize write_key for another ini file.
- [x] Not installed: no crash, rows say "Driver Mod not installed".
- [x] Every new row/header: green + orange stars. Nothing greyed out. No new hotkeys. No duplicates. Look unchanged.
- [x] Unit tests: ini read, key-name parsing, path finding, write_key on another file.
- [x] cargo test, clippy -D warnings (host + Windows target), fmt check, Windows DLL build (box or CI).
- [x] Version 0.5.10, CHANGELOG, THIRD_PARTY/NOTICE line, README line.
- [x] Self-review, push, open PR.

---

# v0.5.9: instant crash when Traffic is switched off (acedeeno, Dec 14 2026)

- [x] Read the crash log and trace: log ends on the Traffic off line; trace never reached the sweep's first step.
- [x] Compare with the v0.5.7 log on the same image: Traffic off, density natives and sweep start ran fine there.
- [x] Remove the only new v0.5.8 code between those points (trains/boats/parked-car generators while Traffic is off).
- [x] Breadcrumbs: the update Traffic/Pedestrians go off, sweep due/start, each car/person's checks, each delete step.
- [x] Verify: cargo test, clippy (host and x86_64-pc-windows-msvc, -D warnings), CI on the PR.
- [ ] In game (acedeeno): Traffic off no longer crashes; if it does, the trace's last line names the step.

# v0.5.6: Traffic / Pedestrians off stay off (acedeeno, Dec 14 2026)

Branch fix/v0.5.6-traffic (worktree /workspace/gta6-port/ghst-v056) off origin/main 9865b37 (v0.5.5). No merge, tag or
release: acedeeno says yes first. Not testable in game from the box: "built + unit-tested + Windows CI".

- [x] Root cause: more.rs keep_more only held the density natives (new spawns only); nothing removed what was there.
- [x] Method: Kerosene Density None (MIT): density + ambient range held every update, throttled sweep of ambient
      cars / people within 100 m; ViceHook, Octane, VINCO only hold density (checked).
- [x] population.rs (pure logic + tests), viper_port.rs sweep_population, more.rs wiring, two natives in nat.rs.
- [x] Never swept: player, their vehicle, what GHST made (registry by pointer + id), swap's hidden ped, non-ambient.
- [x] CHANGELOG 0.5.6, THIRD_PARTY, NOTICE, version 0.5.6.
- [ ] cargo clippy / test (host + Windows target), deslop, code-review-gate, PR, CI.

---

# v0.5.5: auto repair, waypoint with vehicle, character swap, menu audit (acedeeno, Dec 14 2026)

Branch `feat/v0.5.5` (worktree /workspace/gta6-port/ghst-v055) off origin/main e84aad5 (v0.5.4 released). No tag, no
release, no merge: acedeeno approves the release. Nothing here can be tried in game from the box: every item is
"built + unit-tested + Windows CI", in-game status unknown until acedeeno tests.

- [x] Auto repair on by default, vehicle takes no damage (invincible + no burst tyres), ini `auto_repair` (missing = on).
      Verify: config test (default on, bad value keeps default), more.rs gate lists SET_ENTITY_INVINCIBLE.
- [x] Remove manual Repair row (`vehicle.repair`) and `Feat::Repair`. Verify: tree tests, clippy.
- [x] Waypoint with vehicle: move by handle (SET_ENTITY_COORDS native) as well as the engine setter; unread driver or
      place no longer refuses a pointer-found vehicle; log every step. Verify: waypoint_plan tests.
- [x] Character swap: Kerosene's order, flags reset from the God setting, old ped cleared / hidden / watched, all logged.
      Verify: helper tests; behaviour in game unknown.
- [x] Menu audit: menu-tree.md (v055-notes), exact duplicate removed (Teleport > Nearest vehicle), test for repeats.
- [x] Version 0.5.5, CHANGELOG, README, NOTICE, THIRD_PARTY, ini files.
- [ ] deslop + code-review-gate, commit, push, Windows CI green.

---

# v0.5.4: BuckMe, full car customization, unlocks, my cars ring, safe extras + PR #18 (acedeeno, Dec 14 2026)

Branch `feat/v0.5.4` (worktree /workspace/gta6-port/ghst-v054) off origin/main f647749. v0.5.3 (spawn toggle, ghost,
no mod hotkeys) is built elsewhere: rebase onto it when tag v0.5.3 is on main, keeping its behaviour (no hotkeys).
Every new row: orange star (new/changed rows also green where the tree's convention adds it); rows that can't work
stay dimmed with the honest reason (grey). No new hotkeys, no ini hotkey keys. Nothing here can be tried in game on
the box: every item below is "built + unit-tested", in-game status unknown until acedeeno tests.

## 1. BuckMe bank deposit (Octane cash.cpp payBank + Kerosene 0.12.0 notes, MIT)
- [x] Gate: build stamp 0x6AF783D4 and the first 8 bytes of every function Octane checks (inventory 0x50AB0D0,
      account 0x3338D40, room 0x8F8C70, begin 0x2EC2410, entry 0x2EBA520, add 0x15A4F20, drop 0xBFE920,
      commit 0xDAABA0, free 0x4D9C130) + money not "no" in the ini. Verify: unit test of the gate with fake bytes.
- [x] Deposit = the game's own transaction (room -> begin -> entry/add/drop per slot -> commit), reason 0xBC9403C8,
      bucket 0x545AA73A, item 0x7C407083. Never a balance write. Before/after read with the bank getter 0xB7C910
      (the status row's). Verify: code review vs Octane cash.cpp:101-142; struct layout asserts (Slot 0x38, Slots own @0x10).
- [x] Rows on Player > Money: +$10,000 / +$100,000 / +$1,000,000 / +$10,000,000 to BuckMe, hint says back up the save.
      Verify: tree test (ids, labels, orange, preset values).

## 2. Full car customization (ViceHook vehicle-parts research + ViceMenu Looks, MIT)
- [x] Use the add-part native _0xF8D9720AB9633C40 (already N::VEHICLE_PART_ADD) with ViceMenu's part ids
      (spawnlist.h kLooks / perflist.h kPerf, regenerated into leonida-menu/src/parts_data.rs by tools/parts_data.py).
      The native takes the lock and runs the game's add itself (+0x4ABE000 -> +0x3D1E490 -> apply +0x3D1E560); GHST
      does not write the catalogue's "alone" byte (no SEH in Rust). Verify: ids match the source tables (test counts).
- [x] Un-dim: primary / secondary / third paint (premix, 11 named each), window tint (20 named), neon kit (4),
      wheel style (14), rims (475 named, own searchable page), performance steppers (engine 44, transmission 3,
      brakes 8, suspension 60), Max performance (every Engine/Motor Upgrade Stage 4 + Transmission Level 3: the
      native's kit check keeps the one made for this car), Random. Verify: tree tests + no duplicate ids.
- [x] Stay dimmed with reasons: Stock (preset layers can't be removed by the native), neon front/sides/rear (the
      game's neon is one kit), light colour (old native crashed; a Headlight Tint slot exists but no part ids known),
      livery, body parts, plates, horn, siren (need the game's add routine + item definitions, not done blind).

## 3. Unlock race-locked stuff (Octane unlocks.cpp, MIT)
- [x] Port the reader/compare/change state machine for vehicle parts + weapons (clothes left out), paid editions
      left alone, routine 0x93E830 (28-byte prologue check), globals 0xA922F90 / 0xABB75A0 / 0xABB81F8, all reads
      through ReadProcessMemory, at most 300 changes and 2500 reads per frame. Verify: unit tests of the pure
      parts (kind filter, row parsing, job list).
- [x] Rows: "Unlock all car parts & weapons" (one pass) + "Keep them unlocked" toggle (every 10 s). Hint: simulator
      tested only, back up the save, loading a save locks again.

## 4. My cars (method of worldsmith by worldsmithh, garage.rs, GPL: reimplemented, not copied)
- [x] List my cars (read-only): inventory via 0x50AB0D0(ped+0x9C), item groups, slots joaat("slotid_vehicle_k")
      k=0..39, model from joaat("vehiclespec_<model>_base_spec_item"), record key at item+0x68. Logs models + count.
- [x] Spawn all my cars around me: ring math (radius from count, nose to the middle), cap 40, batches of 3 distinct
      models: REQUEST_MODEL then a 2 s hold (async, never blocks), the title's spawn, find each new car in the pool,
      move it to its ring slot, settle it, then link + apply its record (natives 0x2EC787B5B6839B3A /
      0xDE70272384A816A7) so it's the owned car with its look. Stops and says so if the game's spawn removes the
      previous car. "Clear my spawned cars" deletes only cars this row made (not the one you sit in).
      Verify: unit tests for ring placement, batching, item-hash -> model mapping.

## 5. Safe extras
- [x] Fuel: Refuel + Infinite fuel (Kerosene fuel.cpp natives). Verify: native slot counts vs NativeDB json.
- [x] Health regen toggle (5% of max every 0.5 s while hurt).
- [x] Speedometer overlay toggle: small panel in the menu's Afterimage style (same ring, glass, header, ecto line),
      bottom right, menu closed only, mph. Verify: render test writes a PNG; I look at it.
- [x] Undo teleport: the place before the last teleport, noted on the game thread right before each teleport row.
- [x] PR #18 (kk-nice) adapted: vehicle handle fallback (PLAYER_PED_ID + GET_VEHICLE_PED_IS_USING) with the 30 m check
      and a driver check, land vehicle comes along, boats onto water; refuse when the model can't be read; no
      aircraft branch. Credit kk-nice in commit + changelog. No comment/merge/close on PR #18.

## Done-gates
- [x] cargo test --workspace --locked; cargo clippy --workspace --all-targets --locked --target x86_64-pc-windows-msvc
      -- -D warnings. The release DLL is built by CI on windows-latest (build.yml); the box has no MSVC linker, so the
      DLL comes from a workflow_dispatch run on feat/v0.5.4 (artifact), not a local build.
- [x] deslop pass, code-review-gate GO/NO-GO, findings fixed.
- [x] README credits (Octane, Kerosene, ViceHook MIT; worldsmith method; kk-nice), CHANGELOG, NOTICE; no Mandy/VIper/GTA 6 in README.
- [x] Rebased onto v0.5.3 (main 4b500f8).

---

# v0.4.7: live preview box (feasibility) and clean spawned cars

## Step 1: preview box feasibility (acedeeno: a live 3D preview of anything that can be spawned, under the menu)

Verdict: **a true preview rendered inside a 2D box under the menu is not possible with what we have.** A world-placed
"window" preview is possible in principle but needs in-game probes before it is built. Nothing was built for the
preview in v0.4.7.

Why (evidence, NativeDB `natives-1794606036.json`, line : name : hash : confidence):
- No render-target or off-screen natives. There is no REGISTER_NAMED_RENDERTARGET, GET_NAMED_RENDERTARGET_RENDER_ID,
  DRAW_SPRITE or CREATE_CAM-to-texture path in the 6829 natives. Only `1143 SET_TEXT_RENDER_ID 0xD72A98A81AAF321E`
  (corroborated) exists, with nothing to get an id from. GHST draws its own panel (`leonida-menu/src/paint.rs`), so it
  cannot draw a game model into that panel without a render target.
- Script cameras exist and are corroborated: `86 CREATE_CAMERA 0x15B993B9A8320786`, `87 CREATE_CAMERA_WITH_PARAMS
  0xD81D29F467466460`, `914 SET_CAM_ACTIVE 0x9EC7FF3778D6A435`, `847 RENDER_SCRIPT_CAMS 0x1B6BD1B0CCD7EE98`,
  `793 POINT_CAM_AT_ENTITY 0xF8B2C59E03D79819`, `122 DESTROY_CAM 0x2802AEBAB1981F49`. Z-ROX shows them working in game
  (`docs/writing-a-mod.md:396-412`, `mods/examples/first-person-toggle`). But a script camera takes the **whole
  screen**, not a box. That would be a showroom view, not a preview under the menu.
- Spawning a real preview entity for each highlighted row:
  - Vehicles: GHST's only working path is the title's cheat spawn (`game_actions.rs:772-826`). It gives no handle, it
    places the car itself, and it needs a 2 s model hold. Every highlight would spawn a real car (with the tracker
    problem below). `VI_CREATE_VEHICLE_ASYNC 0xE964952958DEF7B3` (line 1451) is inferred-medium with 14 unknown
    ("any") arguments. Not safe to call blind.
  - Peds: `create_ped` (VIper engine sites, `viper_port.rs:1000-1076`) works but needs the model loaded first
    (`REQUEST_MODEL 0x9DB903CF05D701C5` line 856 and `HAS_MODEL_LOADED 0x622A2E49ED7C4747` line 476, both
    corroborated). Cleanup is `Engine::PedDelete`.
  - Props: `create_object` (`Engine::ObjectCreateAt`) works, but GHST has **no object delete**: no engine site, and
    `DELETE_OBJECT 0x78DD3D9C6CE6EBD9` (line 118, corroborated) needs a script handle GHST cannot get from a
    pointer. A preview prop would leak on every row change.
  - Weapons: no weapon-object creator is in the table (no CREATE_WEAPON_OBJECT), so there is nothing to preview.
- Entity state natives that a preview would use are all corroborated: `186 FREEZE_ENTITY_POSITION
  0x294E68AB82610485`, `969 SET_ENTITY_COLLISION 0xF6BAC47309907DF6` and `961 SET_ENTITY_ALPHA 0xE2618458F20896D4`
  (both seen working by fro-trainer, coverage.md:230-232), `976 SET_ENTITY_HEADING 0xBA3B9AE430D463F9`,
  `972 SET_ENTITY_COORDS_NO_OFFSET 0x53E25C7ADC65CCAE`, `963 SET_ENTITY_AS_MISSION_ENTITY 0xF7D1A79123E63D77`,
  `115 DELETE_ENTITY 0x42E65B68B32C7387`, `120 DELETE_VEHICLE 0x73B58F071DF56F62`, `119 DELETE_PED
  0x066C9A3A33F10EBF`, `1019 SET_MODEL_AS_NO_LONGER_NEEDED 0xD742B065B5269106`, `313 GET_MODEL_DIMENSIONS
  0x2FAB58182347222A`, `264-266 GET_FINAL_RENDERED_CAM_COORD/FOV/ROT`.
- No reference trainer has a preview. VIper, KillianG, fro-trainer, ViceMenu and gta6master have none. jamubc's
  `examples/preview.rs` renders the *menu* off-line, not a game model.

The one credible design (for a later version, after probes):
- "Window" preview: the box under the menu is drawn as a frame with a see-through middle. A frozen, collision-off,
  rotating preview entity is placed in the world on the camera ray through the box centre. Its distance is fitted
  from GET_MODEL_DIMENSIONS and the rendered camera FOV, so it appears inside the box.
- Limits: the world shows behind it; walls can hide it; a car needs about 15-20 m to fit a box 1/5 of the screen
  wide. Peds and vehicles only, with props and weapons showing "No preview".

Plan (each needs an in-game probe first; none done):
- [ ] Probe 1: can GHST turn a pointer it spawned (create_ped, the spawn watch's vehicle) into a script handle?
      GET_CLOSEST_VEHICLE at the vehicle's own place works for vehicles (used by Clean spawned cars below). Peds need
      a similar way. Verify: log the handle and GET_ENTITY_COORDS of it matching the pointer's position.
- [ ] Probe 2: FREEZE_ENTITY_POSITION + SET_ENTITY_COLLISION(off) + SET_ENTITY_HEADING each frame on a spawned car.
      Verify: the car turns in place, with no physics and nothing hits it, for 60 s.
- [ ] Probe 3: delete on row change and on menu close (Engine::VehicleDelete / Engine::PedDelete); 100 changes in a
      row. Verify: the pool counts in the log go back to the start value; no crash.
- [ ] Probe 4: model never loads (bad hash). Verify: the box shows "No preview" after the wait (MODEL_WAIT); nothing
      is spawned; log `preview: model ... did not load`.
- [ ] Probe 5: the screen-ray placement with GET_FINAL_RENDERED_CAM_*. Verify by a screenshot: the entity sits in the
      box at 1080p and 1440p.
- [ ] Then build behind a default-on toggle with `preview:` logs, green + orange stars, the box styled with the
      existing Afterimage palette/borders/fonts.
- [ ] Risks to keep in the plan: pool limits (one preview entity at most, deleted before the next); the cheat spawn
      giving a tracked/stolen car; the 2 s model hold making browsing laggy; occlusion; a preview left behind if the
      DLL unloads (delete on unload too).

## Read-only scan: trackers, keys, locks, ignition, hotwire (for "tracker removal" and "key cloner")

NativeDB line : name : hash : confidence. "Seen" means fro-trainer's coverage.md saw it work in game.
- Locks:
  - `1176 SET_VEHICLE_DOORS_LOCKED 0xF8A2AA2669087595` corroborated, seen (coverage.md:241). GHST already uses it.
  - `421 GET_VEHICLE_DOOR_LOCK_STATUS 0xB0DB962C379802EB` corroborated, seen (coverage.md:222).
  - `1177 SET_VEHICLE_DOORS_LOCKED_FOR_ALL_PLAYERS 0x56B70723DC7E6882` corroborated.
  - `1178 SET_VEHICLE_DOORS_LOCKED_FOR_PLAYER 0x047290F0CA65715E` corroborated (argument types unknown).
  - `1201 SET_VEHICLE_INDIVIDUAL_DOORS_LOCKED 0x6A33BF09560E28AE` corroborated.
  - `425 GET_VEHICLE_INDIVIDUAL_DOOR_LOCK_STATUS 0xE972168150B97EF6` inferred-medium.
  - `420 GET_VEHICLE_DOORS_LOCKED_FOR_PLAYER 0xBE533EC3A71E2B6E` inferred-medium.
  - `949 SET_DONT_ALLOW_PLAYER_TO_ENTER_VEHICLE_IF_LOCKED_FOR_PLAYER 0x36FC48F69C23E0DD` corroborated.
  - `648 IS_PED_TRYING_TO_ENTER_A_LOCKED_VEHICLE 0x201A0973BB2D72A2` corroborated.
- Stolen / owned:
  - `1206 SET_VEHICLE_IS_STOLEN 0x200DA36593CD037E` corroborated.
  - `708 IS_VEHICLE_STOLEN 0x14E9193CDDCCA2CF` inferred-medium.
  - `1196 SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER 0x12C6863A44A5C057` corroborated.
  - `1215 SET_VEHICLE_NOT_STEALABLE_AMBIENTLY 0xA654094DF6368F51` corroborated.
  - fro-trainer has a "Mark as owned, not stolen" row using both setters (`trainer.hpp:1924-1929`). It is not in its
    coverage list (not seen).
- Ignition: `1187 SET_VEHICLE_ENGINE_ON 0x3465D18749B305EB` corroborated; `1207
  SET_VEHICLE_KEEP_ENGINE_ON_WHEN_ABANDONED 0x17C5DC7CEAB64580` corroborated.
- Hotwire and keys: **no native**. There is no SET_VEHICLE_NEEDS_TO_BE_HOTWIRED or IS_VEHICLE_..._HOTWIRED in the
  6829, and no key or keyfob native. GET_KEY_FOR_ENTITY_IN_ROOM and GET_ROOM_KEY_FROM_ENTITY are interiors. A key
  cloner would need the game's script data (unknown).
- Tracker: there is no named tracker native. Evidence that the tracker is a **vehicle part**:
  - The game scripts' literal "tracker" (joaat `0x8C570222`; modpapi `names/script_hashes.tsv:5066`, 74 uses in 30
    programs) sits next to `_0x5F92584040AFFA8B` (line 3304, unnamed; entity, int -> int) and `_0xBAF45734DD937C4E`
    (line 4936).
  - "integrated_tracker" (`0x3A402C7E`, tsv:2051, 22 uses in 14 programs) sits next to `_0xBAF45734DD937C4E` and
    `_0xF8D9720AB9633C40`.
  - gta6master (MIT, `src/trainer_features.cpp:36`) uses those two as `mod_remove` and `mod_add`, the vehicle part
    remover and adder (GHST's nitrous uses them already).
  - Confidence: inferred (literal co-occurrence plus a known part API), not seen in game.
- Blips (a map tracker icon could also be a blip): `199 GET_BLIP_FROM_ENTITY 0x4292902F92D3BE57` corroborated (takes
  entity + a hash, meaning unknown), `812 REMOVE_BLIP 0xB8555AB50D3C3625` corroborated, `DOES_BLIP_EXIST
  0xBF7F4C4E327D05E8` corroborated, `BLIP_ADD_FOR_ENTITY 0x2591839EDC08B3D0` corroborated (first argument a blip-type
  hash). Not used: without the tracker's blip-type hash this would be a guess.
- Decorators (script flags on entities): `103 DECOR_EXIST_ON`, `104 DECOR_GET_BOOL`, `105 DECOR_GET_INT`, `109
  DECOR_REMOVE` corroborated; setters guide-order-conflict. The decor names the scripts use for vehicles are unknown.
- Paint & Spray: `707 IS_VEHICLE_SPRAYABLE 0x72A056E47F0055EC` inferred-medium (read only). There is no registration
  native; the literal "register" (`0x344F0278`, tsv:1842) has 2 uses and no natives next to it; "respray"
  (`0x3DA728A6`, tsv:2158) is a ped blackboard flag.

## v0.4.7 build: clean spawned cars (acedeeno: spawned cars show a tracker icon and can't be registered at Paint & Spray)

- [x] `more.veh_spawn_clean` "Clean spawned cars" (toggle, **on by default**; green + orange). When the spawn watch
      finds and places a trainer-spawned car (`ground.rs` `keep_spawn`), GHST gets its handle with
      GET_CLOSEST_VEHICLE at the car's own place (3 m). It then calls SET_VEHICLE_IS_STOLEN(false),
      SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER(true) and SET_VEHICLE_DOORS_LOCKED(1). It removes the tracker part: the
      part read in the "tracker" category if it looks like a hash, and "integrated_tracker". It logs `spawnclean:`
      with the before and after state (stolen, sprayable, lock, tracker part).
      Verify in game: spawn a car; no tracker icon; the log line shows `stolen false` after and the tracker part
      changed; Paint & Spray accepts it for registration.
- [x] `more.veh_remove_tracker` "Remove tracker" (action, green + orange): the same clean on the car you're in.
      Verify: on a car with the tracker icon (a stolen or spawned car), the icon goes; log `spawnclean: remove tracker`.
- [x] `more.veh_register` "Register vehicle" (action, green + orange): the same clean, then a note to drive into a
      Paint & Spray. No native registers a car; the game does that at the shop. Verify: after it, Paint & Spray
      offers registration.
- [x] Tests: `the_clean_car_rows_are_on_the_vehicle_page_with_both_stars` (leonida-menu);
      `the_tracker_hashes_are_the_scripts_literals` (ghst-trainer, Windows CI).
- [ ] In-game confirmation of all three (acedeeno). If the tracker icon stays, the next step is the blip path
      (GET_BLIP_FROM_ENTITY with the blip-type hash, once found).


# v0.4.0: all features, money, fixes (acedeeno: "i want all the features ... money features too", "include all the fixes too")

Ground rules: every native id / RVA re-checked in the cloned sources (ViceHook `data/natives-1794606036.json`,
MandyMenu `spawn.rs`, gta6master `src/*.cpp`, KillianG) and cited file:line in code; offset rows gated by the
1.0.2.1 stamp 0x6AF783D4 plus a structural check of each RVA; money and other risky rows default OFF in the ini,
marked ONLINE/RISKY, every step logged. Afterimage look untouched; new rows use existing components.
No ViceMenu/Leila/kaxus code copied except MIT/GPL-3 with attribution (THIRD_PARTY.md).

## Fixes (root-caused)
- [x] Settings > Allow mission script patches did nothing (fell through `set`) -> mission rows stayed dimmed.
      Verify: unit test `the_mission_patches_toggle_really_turns_them_on_and_off` (red, then green).
- [x] Heal: title cheat 2 only, never checked. Natives first (SET_ENTITY_HEALTH to GET_ENTITY_MAX_HEALTH + vitals,
      ViceMenu menu.cpp:121-128), cheat as fallback; log path + before/after health; cheat slot-2 RVA vs MandyMenu.
- [x] Wanted level / clear / never wanted: site path aborted when the wanted state did not read and was dimmed
      when any wanted site was missing; row max 5 (game max 6). Native path (GET_PLAYER_WANTED_LEVEL,
      CLEAR_PLAYER_WANTED_LEVEL, SET_MAX_WANTED_LEVEL, VI_RAISE_PLAYER_WANTED_LEVEL = MandyMenu's
      SET_PLAYER_WANTED_LEVEL handler 0x3E91DB0); before/after logged; never-wanted footer.
- [x] No ragdoll called SET_PED_CAN_ARM_IK (VIper's hash 0xEC4B37BE93C4B292); NativeDB/gta6master: 0xA95AB1D54ED7C88F.
- [x] Repair's clean called SKIP_TIME_IN_PLAYBACK_RECORDED_VEHICLE (0xAB0EAE71BC5183FC); dirt is 0x116EA2F58A73CB9F.
- [x] Vehicle spawn without a model hold: REQUEST_MODEL then a timed hold before the spawn (MandyMenu spawn.rs:447-458, 536-552).
- [x] VIper engine-site rows fall back to ViceMenu natives when the site is missing (ammo, fast run, slow motion,
      boost, flip, repair).
- [x] Skip cutscene: forced retry when nothing was skippable and mission patches are on; skip checkpoint keeps waiting
      for the script to load and says so.

## Features (natives verified in the NativeDB json; dimmed + log line when a handler is not found)
- [x] Player: invisible, police/everyone ignore, super jump, noclip, freeze, long breath, refill armour (vitals),
      explosive bullets, one-shot kills.
- [x] Weapons: the four cheat weapon sets.
- [x] Vehicles: fix tyres, bulletproof tyres, auto repair, invisible, seatbelt, doors, locks, lights, windows,
      explode, jump, instant stop, power multiplier, top speed limit, dirt, enter nearest, NOS (hold key + strength),
      nitrous part (gta6master), JUGGERNAUT (+ strength); Customize page: rows with no GTA VI native shown dimmed.
- [x] Teleport: forward 50 m, up/down 10 m, nearest vehicle, other protagonist (go/bring), slots 2 and 3.
- [x] World: traffic/ped density, No NPCs, gravity, rain, wind, no random cops/trains/boats, peds flee, 6:00 sunrise,
      extra weather names only if in the game's table.
- [x] Info page: position, speed, health, wanted, FPS in the footer.
- [x] Money (ONLINE/RISKY, default off): gta6master's inventory reward route, gated by stamp + unwind-table function
      starts, batches <= 100000 with read-back, all logged.

## Verify
- [x] cargo fmt --check; cargo clippy --workspace --all-targets -D warnings; cargo test --workspace (exit codes)
- [x] cargo check/clippy --target x86_64-pc-windows-msvc locally; CI builds the DLL on the PR
- [x] deslop pass, code-review-gate GO
- [ ] README / NOTICE / THIRD_PARTY / example ini; version 0.4.0; PR, merge, tag, release with SHA256
