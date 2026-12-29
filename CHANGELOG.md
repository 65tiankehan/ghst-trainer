# Changelog

## v0.5.11

Fix for the Vehicles > Driver Mod page, where the status pills were drawn over the row names. Nothing here was tried in the game before release; the changed rows keep their green and orange stars. No new rows, no hotkeys, and still only auto_repair is saved.

- **Driver Mod rows can be read again** (fixed). The pill at the right of a row ("Driver Mod not installed") was placed by taking the pill's own width off twice, so a long pill landed on the left, over the row name, and sometimes past the panel's left edge. "Driver Mod status" lost its name the same way. Pills are now right-aligned before the row's right-side marker.
- **A pill never covers its row name** (guard for every page). A pill is kept after the row name and its stars; if it is still too long it is shortened with "...", and the name keeps its full width.
- **Shorter pill text on the Driver Mod page**, so nothing is cut: the status row shows "Detected", "Not loaded" or "Not installed", and the setting rows show "Not installed" or "Set in its menu". Press Enter on a row for the full status, including ViceHook, or for where the setting is changed.

## v0.5.10

Driver Mod bridge (Real Driver's Mod) in the Vehicles category. Nothing here was tried in the game before release;
every new row has the green and orange stars. No new hotkeys, and GHST still saves only auto_repair.

- **Driver Mod** (new). Vehicles > Current vehicle gets a **Driver Mod** entry after More vehicle options. It opens a
  page that works with Real Driver's Mod (github.com/driftlover123/real-drivers-mod), a separate mod you install
  yourself. GHST does not include, copy or change that mod.
  - **Driver Mod status**: shows at the right of the row whether Real Driver's Mod is loaded (its file
    RealDriversMod.asi, loaded by ViceHook from any folder), installed but not loaded, or not installed, and whether
    ViceHook is present.
  - **Open Driver Mod menu**: presses the key named by `OpenMenu` in `[Controls]` of `RealDriversMod.ini` beside
    `ViceHook.log` (Home by default). Unknown or reserved names fall back to Home, as the mod does. If it is F4, GHST's
    own menu key, GHST does not press it and says so.
  - **Get Driver Mod**: names the repo page.
  - Rows for the manual gearbox, drivetrain swap, handling, tachometer, drift chase camera, and steering wheel and
    force feedback. Real Driver's Mod's documentation names no ini key for these settings, so GHST does not write
    them: each row says "set in Driver Mod's own menu", with the documented default and range in its help, and notes
    that a change applies after a restart unless the mod reads its file live. Driver Mod saves its own settings.
  - When Driver Mod is not installed, the page still opens and the rows say "Driver Mod not installed".

## v0.5.9

Fix for the instant crash when Traffic is switched off (solo, Vodka). Nothing here was tried in the game before
release; Traffic and Pedestrians keep their orange star. No new rows, no hotkeys, and still only auto_repair is saved.

- **Switching Traffic off no longer crashes the game** (fixed). The log of the crashed session ends on the line that
  says Traffic went off, and the breadcrumb file never reached the sweep's first step. Between those two points the
  only thing new in v0.5.8 was the part that switched the random trains, boats and parked-car generators off while
  Traffic was off; the density settings before it and the start of the sweep after it are the same code v0.5.7 ran
  without crashing when Traffic went off. That part is removed: Traffic off is back to density 0, the ambient range
  at 0 and the v0.5.8 sweep. The No random trains and No random boats rows are unchanged.
- **More crash breadcrumbs** (new). ghst-trainer-trace.txt now also names the update Traffic or Pedestrians goes off,
  when a sweep is due and starts, the checks on each car and person, and each of the two delete steps (made the
  script's own, then deleted), so if the game still crashes, its last line names the exact step.

## v0.5.8

Fix for the freeze while drifting with Traffic off, Pedestrians off and Auto repair on (solo, not 6M). Nothing here
was tried in the game before release; the changed rows keep their orange star. No new rows, no hotkeys, and still
only auto_repair is saved.

- **Traffic / Pedestrians off no longer delete cars and people the unsafe way** (fixed, likely cause of the freeze).
  The log of the frozen session ended in the middle of the sweeps (up to 87 cars and 200 people removed every 5 s
  while driving fast), with nothing else running. Causes found in the code: v0.5.6 removed them with the game's
  raw delete functions (the ones the one-shot Clear area uses) every 400 ms, right up to your bumper; and under the
  LARP loader a ped's vehicle does not read, so a driver sitting in a moving car counted as a ped on foot and was
  deleted out from under the car. Now:
  - removal goes through the game's script delete natives (made the script's own first, then deleted, then checked
    gone), as Kerosene's sweep does (MIT, see THIRD_PARTY.md); a vehicle's people are removed before the vehicle,
    and a vehicle is never deleted with someone still in it;
  - a ped in or getting into a vehicle is never removed on its own, and a towed or attached vehicle stays;
  - nothing within 15 m of you is touched, so what you are hitting or about to hit stays;
  - nothing is removed until it has been around for 1.5 s (cars and people still being made are left alone);
  - one sweep a second (was 400 ms), at most 6 cars and 10 people a time (was 24 and 40), and a sweep stops after
    3 ms of the frame and leaves the rest for the next.
- **Fewer cars made in the first place** (new). While Traffic is off, the random trains and boats are off and the
  parked-car generators within 200 m of you are switched off every 2 s; turning Traffic back on brings all of them
  back (trains and boats stay off if their own rows say so). The game's population-budget and garbage-truck switches
  are not in this build's native table, so they are not used.
- **Auto repair repairs only a damaged vehicle** (changed). It used to fully fix the car every half second, drifting
  or not; now it reads the body, engine and fuel-tank health and repairs only when one is below 990 of 1000, at most
  once a second. The car is still kept invincible with tyres that can't burst, as before.
- **Crash breadcrumbs** (new). Before each risky step (a sweep's pool read, each batch of deletes, a repair) GHST
  writes the step to ghst-trainer-trace.txt beside the log, so if the game freezes or crashes its last line names
  what was running. The next start copies those steps into ghst-trainer.log as crash-trace: lines, and while
  playing a crash-trace: line also goes into the log at most every 5 s.
- **Nothing is greyed out any more** (changed). A row that cannot work in this game build (for example Skip cutscene,
  whose lock function is not in this build) stays enabled with an orange star, and its note says "May not work
  here:" and why. Pressing it calls nothing, shows the reason and logs a menu: line. While the game is still loading,
  rows show the loading reason without a star.

## v0.5.7

SixM (6M) multiplayer: GHST now says in the log whether SixM is loaded, logs every row that fails while it is
loaded with a `sixm:` line and the reason, and marks the rows that likely can't work there. Nothing was tried in
the game under SixM before this. No menu look change, no new rows, no hotkeys, and still only auto_repair is saved.

- **SixM detection.** A thread looks for `sixm.dll`, `sixm_host.dll` or `sixm_game.dll` among the loaded modules
  for the first two minutes and logs `sixm: detected (...)` or, after 20 s, `sixm: not detected` once. Loaded is not
  the same as connected to a server; GHST cannot see that from outside SixM.
- **Failures logged.** While SixM is loaded, a row the menu refuses is logged as `sixm: <row> failed: <reason>`,
  and a request the title's thread could not do as `sixm: request <request> not done: <reason>`. A row that SixM
  quietly undoes afterwards (clock, weather, wanted level) does not fail, so it is not logged; those rows carry the
  note instead.
- **No network control request.** The network-control natives exist in the 1.0.2.1 table but are stubs in this
  build (the request does nothing, the check always says yes), so none is called. The log says so once when SixM
  is detected.
- **Rows that likely can't work in 6M** (clock, weather, rain, wind, wanted level and police, traffic and
  pedestrians, slow motion, story money and bank, garage and register vehicle, character swap and the character
  list, mission skips, attributes, story status) stay enabled, get the orange star and end their help with
  "May not work in 6M." The row-by-row audit is in `plans/sixm-audit.md`.
- SixM (traidy2222/sixm, GPL-3.0) was read for how it behaves; no code was copied.

## v0.5.6

Fix for one thing: Traffic and Pedestrians set to off now keep the streets empty. The changed rows keep their orange
star (test it in the game). Nothing here was tried in the game before release. Nothing else changed: no menu look,
no new rows, no hotkeys, and both rows still start on at Medium every game start and are not saved.

- **Traffic off / Pedestrians off stay off** (fixed). Cause, from the code (no in-game log yet): v0.5.5 only gave the
  game a density of 0 every update. The game's density settings change how many *new* cars and people it makes, not
  the ones already there, and nothing ever removed those, so cars and people were still around and kept coming back.
  Now, for as long as a row is off: the density is held at 0 every update (as before), the range new cars are made
  in (Traffic) and the ambient people density (Pedestrians) are held at 0 too, and every 400 ms the ambient cars or
  people within 100 m are removed (at most 24 cars and 40 people a time, so a crowd goes over a few sweeps, not in
  one hitch). The removal is the one Clear area uses. Never removed: you, your vehicle and who is in it (and the last vehicle you used, even parked), vehicles and
  people GHST made (spawned vehicles, the companion, a swapped-in character), the story character a swap left beside
  you, story characters and vehicles, and a vehicle with a non-random driver. Traffic off also removes the people
  driving the traffic; Pedestrians off alone leaves them in their cars, Traffic off alone leaves people on foot.
  Switching a row back on stops all of this at once and hands the game its own density back. Low and High keep
  holding their density every update. Log lines: `traffic:` / `peds:` for each state change and for what the sweeps
  removed (at most one line a kind every 5 s), and `traffic: sweep not done:` if a sweep cannot run (first 5 only).
  The method is Kerosene's Density None (MIT, see THIRD_PARTY.md), re-written in Rust.
- Parked cars and ambient police cars should count as traffic and be removed by the sweep too (not confirmed). Cars and people far from you
  (more than 100 m) are left alone until you get closer.
- Not done: the game's random trains and boats are not part of these rows (Vehicles has its own rows for them).

## v0.5.5

Every new or changed row has the orange star (test it in the game). Nothing here was tried in the game before
release. No hotkeys were added: every feature is a menu row.

- **Auto repair** (changed). Vehicles > More vehicle options > Auto repair is **on every time the game starts**, and
  now means the vehicle takes **no damage at all**: it repairs and also keeps the vehicle invincible and its tyres
  from bursting, re-applied on every update, so a vehicle you get into later is covered too. It is separate from
  God mode (yours stays off by default). Turn it off in the row and it stays off: the choice is kept in
  `ghst-trainer.ini` as `auto_repair = no`; a missing key means on. `autorepair:` log lines.
- **Repair & clean removed** (changed). The manual Repair button on the first Vehicles page is gone. Cause, from the
  code (no in-game log yet): it called the game's request-fix routine once and never read the result back, so when
  the game ignored the request nothing showed. Auto repair re-applies the natives continuously.
- **Teleport to waypoint with your vehicle** (changed). The vehicle is now moved by its handle through the game's
  set-coordinates native, the one Forward 50 m and Up 10 m use for your vehicle, instead of only the engine's own
  position setter, which refuses a vehicle whose setter it does not know. An unreadable driver or place no longer
  refuses a vehicle the ped's own info names (the 30 m check stays for a vehicle found only by its handle; another
  driver still refuses). The same move is used by Teleport vehicle to waypoint. Every step is logged with
  `teleport:` / `tpveh:` lines: the pointer, the handle, the model key, the driver and your ped, the distance, which
  gate refused, and which way of moving worked.
- **Character swap** (changed). After a swap your god mode no longer sticks and the character you left no longer
  walks off home. Kerosene's sequence (MIT) is followed step by step, each step logged with `swap:`: the target is
  freed first; after the switch the new character's invincibility, damage flags and damage multipliers are set from
  your God mode setting (off by default); the old character's invincibility is cleared, and a story character left
  behind when you take a non-lead body is hidden and kept beside you, while after Jason / Lucia it is watched for
  walking away and logged. Whether this cures it is unknown until tried in the game.
- **Menu** (changed). Teleport > Nearest vehicle was an exact duplicate of Vehicles > More vehicle options > Enter
  nearest vehicle and is removed (the Vehicle row stays and still counts for Undo teleport). A menu test now fails on
  a repeated row id or a new repeated label.

- **Most-used rows moved to the top** (changed). Player: God mode, Never wanted, Clear wanted level and heat, Heal,
  Infinite ammo, Money, Infinite stamina, Fast run. Weapons: Explosive bullets and One-shot kills, moved there from
  Player (same ids). Teleport: Teleport to waypoint first. World: Clear area first. Everything else keeps its order.
- **Traffic and pedestrians** (changed). Four rows after Clear area: Traffic (on/off), Traffic level (Low / Medium /
  High), Pedestrians (on/off), Pedestrian level. They start on at Medium (the game's own density) every game start and
  are not kept in the ini. Whether off removes cars or people already spawned is not tried in game.
- **Only auto repair is saved** (changed). No other menu row writes `ghst-trainer.ini` any more, and the keys older
  versions saved for menu rows are ignored (logged once). Every row starts at its built-in default each game start.
- **Register vehicle** (changed). It now also links the vehicle to a garage record of the same model you already own,
  the link My cars uses, because the flags alone left the mod shop saying the vehicle isn't registered. If you own no
  car of that model there is no record to link. Steps are logged with `register:`. Untested in game.
- **Fully mod my gun** (new, Weapons). Enabled with an orange star. No surveyed menu for build 1.0.2.1 shows a weapon
  part fitted in game (VINCO's Weapon Workshop marks its fit call Lab), so the press changes nothing, logs `gun mod:`
  and says so. The random pick (one valid part per slot, a random finish) is tested.
- **Customize page** (changed). No row is dimmed any more. Stock, Neon front / sides / rear, Light colour, Livery,
  Body parts, Plates, Horn and Siren are enabled with orange stars and say "untested, may not work". Livery, body,
  plates, siren, light colour and the new rows step through the parts of that kind that the car's model has in its
  kits: the model lists and names are Octane's `data/Octane/parts.txt` (MIT, generated into `model_parts.rs`), and
  each part's slot is asked of the game with the item-slot native, Kerosene's way (MIT). The previous part the row
  put on is taken off first. Stock takes off the parts GHST put on that vehicle. Neon zones switch the whole neon
  (the game's neon is one kit) and off asks SUPPRESS_NEONS_ON_VEHICLE. Horn steps through parts whose names say horn,
  a guess. New rows, categories Kerosene's Mod Shop has: Tires, Spoiler, Bumpers, Hood, Side skirts, Exhaust, Roof,
  Interior, Seats, Tail light tint, Pearlescent. Every step is logged with `custom:`.

## v0.5.4

Every new row has the orange star (new, test it in the game). Nothing here was tried in the game before release; back
up your save before using BuckMe, Unlocks or My cars. No hotkeys were added: every feature is a menu row.

- **BuckMe bank** (new). Money page > BuckMe: **+$10k**, **+$100k**, **+$1M**, **+$10M**, one press each. The money
  goes in through the game's own bank deposit transaction (reason 0xBC9403C8), the way Octane's payBank and Kerosene
  do it (both MIT, re-written in Rust): the inventory's transaction is opened, the deposit entry added and committed,
  and the balance is read back for up to 3 s to confirm it rose. GHST never writes the balance. It runs only when the
  bytes at each of Octane's addresses for build 1.0.2.1 are found, and only while the Money page is allowed
  (`money = no` turns it off). `bank:` log lines.
- **Full car customization** (changed). Vehicles > More vehicle options > Customize now fits parts through the
  game's add / remove part natives (ViceHook's method, part ids from ViceHook, names from Kerosene, both MIT):
  Max all performance, Engine, Transmission, Brakes, Suspension, Primary, Secondary and Third colour, Window tint,
  Neon kit (one colour, every zone), Wheel style, a searchable **Rims** page (475 by shop name) and Random custom.
  Still dimmed, each with its reason in the help: Stock (the remove native ignores the parts a paint or neon kit
  stands for), Neon front / sides / rear (the game's neon is one kit for every zone), Light colour (v0.4.2's crash;
  the headlight tint part ids aren't known), Livery, Body parts, Plates and Horn (their parts need the game's internal
  part routine, which GHST doesn't call blind) and Siren (four parts the add native refuses outside a police kit).
- **Unlocks** (new). Vehicles > More vehicle options > Unlocks: **Unlock race-locked items** (one press) and **Keep
  unlocked** (re-applies every 10 s). The game's unlock table is set to open for the catalog's vehicle parts and
  weapons and for four paid award lists, Octane's method (unlocks.cpp, MIT, re-written), limited per frame; clothes
  are left alone. It runs only when Octane's unlock routine bytes are found. Octane tested this on a simulator only.
  `unlock:` log lines.
- **My cars** (new). Vehicles > More vehicle options > My cars: **List my cars** (read only: the garage's cars by
  model, in the log and a notice), **Spawn all my cars around me** (up to 40, in a ring around you, three models at a
  time, models loaded in the background, each car made directly like the ghost preview and then linked to its garage
  record) and **Clear my spawned cars** (only the cars it spawned, never the one you're in). The garage is read with
  worldsmith by worldsmithh's method (GPL-3.0-or-later, method only, re-implemented). If a car can't be linked to its
  record, it stays as the same model in the ring, and the notice and log say how many. `garage:` log lines.
- **Fuel & gauges** (new): **Refuel**, **Infinite fuel** (the game's minimum fuel level kept at full, Kerosene's
  native) and **Speedometer**: a small panel at the bottom right in the menu's look (speed in mph), shown only while
  the menu is closed and you're in a vehicle.
- **Health regen** (new, Player): while on, your health climbs back by a twentieth of its maximum every half second,
  never while dead.
- **Undo teleport** (new, Teleport): goes back to where you were before the last teleport (each teleport row records
  it).
- **Teleport to waypoint** (changed; adapted from PR #18 by kk-nice): when you drive, your vehicle comes with you,
  found by its handle when its pointer can't be read; boats are put on water near the waypoint; land vehicles on the
  ground. It refuses, with a notice, when the vehicle is more than 30 m from you, you're not the driver, its model
  can't be read, or it is an aircraft or a train. kk-nice's aircraft branch is left out.

## v0.5.3

- **No more action hotkeys** (changed). F5 (spawn vehicle), F6 (give weapons), Shift+F5 (clear wanted), Shift+F6
  (never wanted), Shift+F10 (God mode), F10 (spawn companion), F11 (spawn prop), F12 (inspect) and Shift+F12 (what am
  I looking at) are gone with their code (`leonida-menu/src/hotkeys.rs`), their `[keys]` lines in the ini and their
  mentions in the menu help and README, so they no longer clash with Vodka's F5 to F10. Every action stays on its
  menu row. The menu's own keys (F4 and navigation), F1 handing the keys back to VIctory and the NOS key stay. An
  old `ghst-trainer.ini` with a `[keys]` section or a `vehicle =` line loads without an error; those lines are ignored with
  one log line. Settings > Hotkeys is gone.
- **Spawn mode** (new; orange, test it in the game). The first row of the Vehicles tab: **In front** (default, as
  before) or **Inside**: once the spawned vehicle is placed you are put in the driver's seat with the engine running,
  no animation. It applies to every spawn list (Vehicles, Motorbikes, Boats, Aircraft). Boats: set on the open water
  within 40 m, you at the helm. Aircraft: on the ground beside you, you in the pilot's seat, engine on (a plane that
  can't float is still refused on water). Trailers and train cars always stay in front. Kept in the ini as
  `spawn_mode = front|inside`; `spawnmode:` log lines. Clean spawned cars and Inside share one lookup of the spawned car.
- **Ghost preview** (new; orange, test it in the game). Settings > Ghost preview, on by default, kept as
  `ghost_preview = yes|no`. While a spawn-list row is highlighted and you stand still, a see-through (alpha 110),
  frozen, collision-free, invincible, locked copy of that vehicle stands in front of you (6 m; boats 9 m, aircraft
  14 m), side-on and never spinning; only one exists. It switches 0.3 s after the highlight settles; the model is
  asked for in the background and given up after 5 s, never blocking a frame. It is deleted when you leave the list
  or close the menu, get in a vehicle, die, a load, fade, cutscene or character switch starts, or you spawn (the real
  vehicle is normal; Inside mode then puts you in it). The picture box (Settings > Previews) is unchanged.
  The ghost is created directly with VIper's vehicle creation (`viper-rt` `create_vehicle`, GPL-3.0-or-later,
  re-written) rather than the spawn path real vehicles use: the game's vehicle cheat keeps one cheat vehicle and
  loads models synchronously, so a cheat-spawned ghost would have deleted the car you spawned last and could stall a
  frame. Trains get no ghost. `ghost:` log lines.

## v0.5.2

- **13 vehicle names corrected** (changed; green and orange). ScriptHook VI's name table gives some models another
  vehicle's standout name, a standout's description or the wrong maker. Each is now the name in gta6master's
  `data/vehicles.tsv` (joined by model key), which agrees with the GTA Wiki's "Vehicles in GTA VI" list:
  phantom3 "Burnished Alvino" → "'81 JoBuilt Phantom Custom", slamvan "Glitterbomb APOC" → "'56 Vapid Slamvan",
  cypher "Cypher (custom Pegassi Vitello)" → "Übermacht Cypher", shuttle "Shuttle (custom Progen Emerus)" → "Vapid
  Shuttle", nepa "Nepa (custom '85 Dinka Blista)" → "Dingus Nepa", dubsta "Ambergris Torlan" → "Benefactor Dubsta",
  guardiantx2 "Ambrosia" → "Vapid Guardian TX2", yosemite1500 "Interstate Ambulance" → "Declasse Yosemite 1500",
  alvinov1 "Security (alvinov1)" → "Principe Alvino V1", ambulance2 "Ambulance 2" → "Interstate Ambulance",
  dorado "HVY Dorado" → "Bravado Dorado", intruder "BF Intruder" → "Karin Intruder", willard "Willard" → "Willard
  Transient". The list is still sorted by name, each model is listed once, and each stays under its game-class header
  (phantom3 Trucks & industrial, slamvan Muscle).
- **Picture pack as a separate release download.** The picture pack (`ghst-previews.zip`: 312 of 325 vehicles and 53
  of 57 weapons, all JPG) is attached to the release as its own download, not in the trainer zip and not in git.
  Settings > Previews and the README say to extract it into the mods folder, beside `ghst-trainer.dll`, so you get
  `mods\ghst-previews\vehicles\...` and `mods\ghst-previews\weapons\...`.

## v0.5.1

- **The in-world preview is gone.** v0.5.0's floating, spinning copy of the highlighted vehicle (spawned a few
  metres ahead) is removed with all its code (`game_actions/preview.rs`, the per-update hook, the menu's selection
  channel): nothing is spawned, frozen or left behind for a preview any more.
- **Preview box under the menu** (Settings > Previews, on by default; green and orange). While a vehicle or weapon
  row is highlighted, a box 12 px under the menu shows the picture and the row's name, laid out as
  `mockups/preview-vehicle.png` (480 x 320: PREVIEW header with the stars and Vehicle / Weapon, the picture fitted
  in a 464 x 216 well with rounded corners, the caption strip). It is painted on the CPU into the menu's own window;
  pictures are decoded by GDI+ (PNG, JPG, BMP; `gdiplus.dll` loaded on first use). **No pictures ship**, in git or
  in the release: put your own in `ghst-previews\vehicles\<model>.png` and `ghst-previews\weapons\<name>.png`
  beside the DLL (weapon names in lower case, `-` for spaces and signs: `duke-1922.png`). A row without a file shows
  "No picture" and the file it looked for. `ghst-previews/` is in `.gitignore`.
- **Motorbikes tab** (new, between Vehicles and Boats): Motorcycles (19) and Bicycles (8), green and orange. The tab
  bar narrows its pitch to fit ten tabs; the tab has its own icon.
- **Vehicles tab split by the game's own class** (gta6master's PS5 catalog, `category_en`, all 325 models matched):
  Regular (compacts, sedans, coupes) 52, SUVs & pickups 43, Muscle 15, Sports 13, Exotic (super) 7, Classics 9,
  Off-road 6, Vans, buses & utility 33, Trucks & industrial 21, Emergency 4, Military 3, Trailers 28, Trains 9. The
  game has no luxury class, so there is no Luxury group. Headers hide while you type, so search lists every model.
  Models of `ghst-trainer-vehicles.txt` the catalog lacks come first under Your list. Every model is on exactly one
  tab, once (tested). `classes::TRAINS` gains airmule, metromule and tankercar (Teleport vehicle leaves them alone).
- **Register vehicle fixed** (green and orange). Cause: it only cleared the stolen flag, set the owned-by-player
  flag, unlocked and removed the tracker, then told you to drive into a Paint & Spray; nothing the game keeps as
  ownership was changed, and its one log line said `spawnclean: register:`. Now it also does what worldsmith by
  worldsmithh's `garage::legitimize` does on a car (re-implemented, credited in NOTICE.md): the owned decorator
  `0x05C88851` and `0x2819DF1C` on, `0xEFBEAB71` off (`DECOR_SET_BOOL`), `_0x61DEA2C9752A9062 (vehicle, false)` and
  `SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER`, reads the decorators and the stolen flag back, and says "Registered" only
  if the car reads not stolen with the owned decorator on. Each step is a `register:` log line. Not done: adding the
  car to your garage list (worldsmith's inventory record needs functions at fixed offsets not verified for 1.0.2.1).

## v0.5.0

Trainer VI features GHST was missing, worldsmith by worldsmithh's methods re-implemented in GHST's own code (no
worldsmith code copied; credited in NOTICE.md). All new or changed rows are green and orange: test them in game.

- **God mode: damage-multiplier fallback.** God mode now also sets the player's 19 damage multipliers to 0 (back
  to 1 when off) with the title's `Ped_SetDamageMultiplier` (VIper's `PED_SET_DAMAGE_MULTIPLIER`, +0x04BE3640,
  found by VIper's bytes), as worldsmith's `set_god` does when `SET_ENTITY_INVINCIBLE` is not enough. Both paths are
  logged; God mode only fails if both fail.
- **Police: one new row**, **Clear wanted level and heat** (worldsmith's `clear_all`: the police incident, the
  law's records on you and your vehicle, police reports). **Duplicate sweep:** the old **Clear wanted level** row
  is removed and its hotkey Shift+F5 (ini `clear_wanted`, unchanged) now runs Clear wanted level and heat. The
  **Wanted level** number (0-6) stays; the separate **+1 star** and **Max wanted** rows were dropped because the
  number already reaches 0-6.
- **Duplicate native constants:** `SET_ENTITY_HEADING` is now defined once (in `viper.rs`), and
  `IS_SCREEN_FADED_OUT` and `IS_CUTSCENE_PLAYING` once (in `character_swap.rs`); preview and teleport vehicle use
  those. Earlier, 7 other repeats were merged.
- **Money: preset buttons.** Player > Money is now eight buttons, **+$10,000, +$20,000, +$30,000, +$40,000,
  +$100,000, +$200,000, +$500,000, +$1,000,000**, each added at once through the game's inventory reward, and
  **Wallet & bank status**. If the new total would pass the $20,000 wallet limit, the limit is lifted first with
  the same safe write as v0.4.9's No wallet limit (only from $20,000 or the raised value). Removed from the page:
  the Amount picker, Add money, Set cash past $20,000 (dropped as redundant: the presets now go past $20,000 by
  themselves) and the No wallet limit toggle (its logic is internal now). `money:` log lines give the before
  balance and each step.
- **Money is on by default.** A missing `ghst-trainer.ini`, or an ini without the key, leaves Money on; only
  `money = no` under `[risky]` shows the gate message. The repo ships `ghst-trainer.ini` with `money = yes`, but
  the release zip is built by the workflow, which this token cannot change, so the zip still has only the example
  ini (also set to `money = yes`).
- **Teleport > Teleport vehicle to waypoint.** While you drive a land vehicle (not a boat, aircraft or train),
  moves the vehicle with you inside to the nearest road node to the map waypoint
  (`GET_CLOSEST_VEHICLE_NODE_WITH_HEADING`, corroborated, 7 slots), facing the road, on the ground, speed 0. Uses
  the same waypoint read as Teleport to waypoint. If no road node is found it refuses (safer than dropping the car
  on unknown ground). `tpveh:` log lines.
- **Settings > Previews** (on by default). While a vehicle list row is highlighted, a frozen, non-collidable,
  invincible copy of that vehicle floats 6 m in front of you and spins slowly (30 degrees a second). It waits
  350 ms for the selection to settle, asks for the model first, and is removed when the selection changes, you
  leave the list, close the menu, move more than 3 m, get in a vehicle, or a cutscene or fade starts. At most one
  preview. Weapon rows get no preview (no weapon-object creator in the NativeDB, no object delete in GHST). The
  5 probes of tasks/todo.md are logged as `preview: probe 1..5`. The Afterimage look is unchanged.

## v0.4.9

From acedeeno: on the LARP (CNF) build through Americas Launcher, the mod menu did not show up.

- **LARP (CNF) support.** LARP maps its copy of the game as `larp-image-<16 hex>.dll`
  (`crates/larp-loader/src/prepare.rs`, `PreparedImage::file_name`). GHST only knew `darner-image-*` and
  `victory-image-*`, so under LARP it never found the game and every game row stayed at
  `Not yet (step 1 of 4, the game's image)`. `larp-image-*` is now recognised too, and the log's first line names
  LARP when the host program is `larp.exe`. Darner and VIctory are unchanged.
- **New row: Player > Money > No wallet limit (RISKY)** (green and orange). The way worldsmith by worldsmithh lifts
  the cash limit (`core/src/wallet.rs`): the cash item's definition has a table of 16-byte limit entries, and the
  wallet slot `0xF8248DC6` holds $20,000. GHST finds that entry through the cash item it already locates for Set
  cash (no new fixed addresses), checks it holds $20,000, and writes `0x7FFFFFFF`; off puts $20,000 back. Any other
  value is left alone. Add money uses the raised limit while the row is on, so it no longer stops at $20,000 on
  GHST's side. Whether the game's own reward then goes past $20,000 is not known yet. Same `money = yes` switch;
  `no wallet limit` lines in the log.
- **Injector for the Original CNF** (`tools/ghst-inject.cmd` + `tools/ghst-inject.ps1`, in the zip). acedeeno is on
  the Original CNF (`%LOCALAPPDATA%\CNF-Larp`), which has no mods loader. The injector waits for `larp.exe`
  (another name with `ghst-inject.cmd <exe>`; by default it also takes `victory.exe` or `darner.exe`) and loads
  `ghst-trainer.dll` from its own folder into it with a remote thread calling `LoadLibraryW`. It says plainly when
  the DLL is missing, already loaded, not 64-bit, or when Windows refuses access (game running as administrator).
  `-Timeout <s>` stops waiting. worldsmith by worldsmithh's method (`tools/cnf-larp-inject.*` in Trainer VI),
  re-implemented; credited in the script headers and NOTICE.md. Windows' own functions only; no downloads.
- **One copy per game.** If GHST is loaded twice into the same process (a mods folder and the injector), the second
  copy logs `another copy of ghst-trainer is already loaded in this process ...` and does nothing: no second hook,
  keys or menu (`crates/ghst-trainer/src/single.rs`, a named mutex `Local\ghst-trainer-<pid>`).
- **Character: take over another ped, worldsmith by worldsmithh's way** (`core/src/swap.rs`). acedeeno confirmed the
  old Character swap (`SET_PLAYER_MODEL`) is broken. The Character tab now has, first:
  - **Switch Jason / Lucia**: takes over the partner the game keeps (`CHANGE_PLAYER_TO_PED` on the partner ped found
    through `GET_PARTNER_CHARACTER_HASH` -> `VI_GET_PERSISTENT_CHARACTER` -> `_GET_PERSCHAR_PED_INDEX`). Press again
    to go back.
  - **Play as nearest person**: the closest living person within 10 m who is not a story character.
  - **Yourself**: back into the ped you were before the first swap; a ped GHST made for you to play as is removed.
  - **Jason, Lucia, Mandy, Vicki** (Vicki is pinned now) and the rest of GHST's ped list, kept: a ped of that model is
    put beside you (GHST's companion spawn) and you take it over.
  A ped that GHST only has as an engine object is turned into the script reference natives take by the title's own
  function (modpapi/scripthook-vi `vi_ecs.h:14`, 0x1402A6520, found by its pattern; `EntityMakeRef`). Set cash's
  story-mode check still reads your model. Re-implemented; no worldsmith code is copied. Tests: the record of your
  own ped and of made peds across swaps. Stars: Switch Jason / Lucia, Play as nearest person, Yourself and the ped
  rows, green and orange.

## v0.4.8

Includes everything from v0.4.7, which was never released (the tag v0.4.7 stays as it is).

From acedeeno: spawned cars show a tracker icon and Paint & Spray will not register them.

- **New row: Vehicles > More vehicle options > Clean spawned cars** (green and orange; **on by default**). When a car the
  trainer spawned shows up, GHST marks it not stolen (`SET_VEHICLE_IS_STOLEN`, corroborated) and owned by you
  (`SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER`, corroborated; fro-trainer's "Mark as owned, not stolen",
  `trainer.hpp:1924-1929`, MIT). It also unlocks it (`SET_VEHICLE_DOORS_LOCKED` 1, corroborated) and removes its
  tracker part. The log has a `spawnclean:` line with what it read before and after (stolen, sprayable, lock,
  tracker part).
  - The tracker as a part: the game scripts use the literal "tracker" (`0x8C570222`) next to the vehicle part natives,
    and "integrated_tracker" (`0x3A402C7E`) next to the part remover and adder (modpapi `script_hashes.tsv:5066,
    2051`). gta6master uses the same remover for nitrous (`trainer_features.cpp:36`). Inferred, not yet seen in game.
- **New row: Remove tracker** (green and orange): the same clean on the car you're in.
- **New row: Register vehicle** (green and orange): the same clean, then drive into a Paint & Spray. The game has no
  registration native; the shop does the registering. This readies the car for it.
- **Preview box: not built.** A live 3D preview inside a box under the menu needs a render target, and the game's
  native table has none. A world-placed "window" preview is planned in `tasks/todo.md` with the probes it needs first.

- **Boats and helicopters left in the Vehicles tab** (acedeeno: "there's some boats and helicopters still in the car
  tab of vehicles"). The Boats and Aircraft lists in `classes.rs` were picked by hand and missed 14 models. They are
  now completed from the game's own vehicle categories (the 24 categories of the PS5 menu's vehicle table, as exported
  by gta6master, MIT, `analysis/ps5-vehicle-catalog.csv`; joined to our model names by model key):
  - Moved to **Boats** (10): blade500 (Blade 500), clarion (Clarion), cretacean (Rugger Cretacean), flatdeck
    (Flatdeck), fortune (Rugger Fortune), hemming (Rugger Hemming), nepa (Nepa), rhode (Rugger Rhode), tao (Nagasaki
    Tao), torlan (Torlan). Boats now has 32 models, the same number the category table has under Boats.
  - Moved to **Aircraft** (4): 216cstreamer (Streamer 216-C, Planes), crake (Decker Crake), dzy80 (DZY 80), dzy200 (DZY
    200) (Helicopters). Aircraft now has 23, the same as the table's Helicopters (12) plus Planes (11).
  - Trains (train, traincar2, freight, freightcar, freightgrain, metromule, metrotrain2, tankercar, airmule) have no
    tab and stay in Vehicles.
  - Test: `no_boat_helicopter_or_plane_is_left_in_the_vehicles_tab_and_each_is_in_its_own` walks all three tabs.
  - Stars: the 14 moved model rows (orange). The Boats and Aircraft tabs show orange from them.
- Stars: Clean spawned cars, Remove tracker and Register vehicle (green and orange); 14 moved model rows (orange).

## v0.4.6

- **New row: World > Traffic and people** (green and orange). One choice for traffic and pedestrians: Game's own, Off
  (cleared), Low (25%), Medium (50%), High (150%).
  - Every update it calls the game's per-frame density natives (`SET_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME`,
    `SET_RANDOM_VEHICLE_...` and `SET_PARKED_VEHICLE_...`, all corroborated; `SET_SCENARIO_PED_DENSITY_...`,
    corroborated; `SET_PED_DENSITY_...`, inferred-medium, the same native the existing Pedestrian density row already
    uses; all take one float, same as ViceMenu `menu.cpp:316-322`). On Game's own the two density sliders apply as
    before. No NPCs still forces both to 0, even if this row is Low, Medium or High.
  - Off (cleared) also calls `CLEAR_AREA` once (position, 50 m). ViceMenu's flag 0 (`menu.cpp:558`) was seen in game
    to change nothing (fro-trainer coverage.md:208, runs 33 and 52). The flag shipped scripts use most often,
    `0x0B5C0583`, removed the vehicles within the radius (fro-trainer run 54). Whether it also removes people is not
    confirmed. Cars and people further away go only as the game removes them. The help text says so.
- **JUGGERNAUT** (orange; acedeeno: "does not work at all"; v0.4.2 log: `Juggernaut on` at 1665.157 s, nothing after).
  - The throw never woke the cars it pushed. VIper's docs: a body at rest ignores pushes until woken
    (`Entity::activate_physics`, `query.rs:126-129`). Parked and idle cars, nearly all of them, did not move.
  - Each car is now woken with `ACTIVATE_PHYSICS` (NativeDB: corroborated, one entity; VIper's hash
    `0x0F1DF8CF8EFCEE52` in `viper-layout/src/game.rs:2152`) before the push.
  - Failures inside JUGGERNAUT were thrown away with no log line. The log now has `juggernaut:` lines for the first 8
    pushes (vehicle, distance, push) and the first 8 failures.
  - Not proven: the log shows no failure either way, so this is the strongest explanation, not a confirmed one.
- Stars: Traffic and people (green and orange); Traffic density (green and orange; help now says when it applies);
  Pedestrian density and No NPCs (orange; help updated); JUGGERNAUT and its strength (orange, changed).

## v0.4.5

From acedeeno's v0.4.2 log (neon crash) and requests:

- **Neon.** The v0.4.2 row "Neon" called `SUPPRESS_NEONS_ON_VEHICLE` (NativeDB: inferred-medium), which hides neons
  and cannot turn one on. The row "Light colour" next to it called `_SET_LIGHTS_COLOR_FOR_ENTITY` (NativeDB:
  "guide"), which sets the **headlight** colour. That is why changing the "neon colour" changed the headlights. The
  log has "Neon on" at 1679.7 s, five light colours (Black, Red, Orange, Yellow, Green) at 1681.7-1692.9 s, and then
  nothing: the game was gone after the last one. The cause of the crash itself is not proven (the native's argument
  types are only a guess).
  - New rows **Neon front, Neon sides, Neon rear** and **Neon colour**: dimmed. The game's native table has no native to
    turn a zone on or set a neon colour, and VIper, KillianG, gta6master and fro-trainer have none either.
  - The old Neon and Light colour rows are gone; the Light colour row is back as a dimmed row and calls nothing.
  - The vehicle Dirt row was checked: `SET_VEHICLE_DIRT_LEVEL` is corroborated (gta6master calls the same hash with a
    vehicle and a float), our call passes the same, and the log shows no use of it. No change.
- **God mode.** The Player row "Invincible" is now "God mode" (same behaviour). The ini key stays `invincible`, so
  existing ini files keep working; only its comment changed.
- **Stars.** The menu's star system now has four colours, which can combine: green = new and checked, orange = new or
  changed (test it in the game), red = broken, grey = pending. v0.4.5 stars what it touched and what is untested from
  v0.4.3 and v0.4.4: God mode (orange); Set cash (green and orange); Add money, Amount and Stars (orange); the four neon
  rows (green and grey); Light colour (red and grey). Settings > Stars shows the legend.

## v0.4.4

acedeeno asked for cash past the game's $20,000 limit ("make the limit 2m").

- **New row: Player > Money > Set cash past $20,000 (RISKY).** Back up your save first.
  - Writes the cash item's amount itself and adds the chosen Amount, up to $2,000,000. This is KillianG's way
    (gta6-mod-sdk `src/game/wallet.cpp` and `docs/build-6AF783D4.md`, MIT; credited in NOTICE.md).
  - Off unless `money = yes`. Dimmed unless the Money gate passes and all eleven functions it uses start with
    KillianG's 12-byte signatures for 1.0.2.1 (`set cash gate:` lines). Jason or Lucia only.
  - Writes nothing unless the item's amount, the game's balance (+0xb1ef00) and the game's cash (+0xb7c9e0)
    agree. Logs all three before, right after, and 5 s later, and says whether the game kept the amount.
  - Posts the HUD's "wallet updated" message as the game does; the HUD may redraw only on the next purchase.
  - Not tried in game: whether the game keeps, spends, saves or resets cash over $20,000.
- Add money (the game's reward) is unchanged: it still stops at $20,000.

## v0.4.3

From acedeeno's v0.4.2 log: the first money batch arrived, later ones never did, and the balance read stayed at
$20,000. The game caps carried cash at $20,000.

- **Money stops at the game's $20,000 cash limit.**
  - A request now adds only what fits under the limit: with $15,000 carried, $10M adds $5,000.
  - At the limit, it is refused at once with "the player already carries $X, the game's $20000 cash limit"
    instead of a batch that never arrives and 10 s of "Money is still being added".
  - It stops as soon as the balance reaches the limit, and waits 5 s (was 10 s) for a batch that does not show.
  - The limit is not raised. acedeeno asked for $2,000,000. No source GHST may use (gta6master, KillianG's SDK and
    menu, fro-trainer, VIper, Z-ROX, the native DB) says where 1.0.2.1 keeps or checks the limit, and GHST does
    not patch the game's memory on a guess.
- **Start-up log:** when the host is `victory.exe`, the first line no longer says VIctory: Darner can run under
  that name. The `init:` line that finds the image names the loader from the image's name (`darner-image-*` or
  `victory-image-*`).

## v0.4.2

Based on acedeeno's v0.4.1 log under Darner: the game was found and hooked and the rows were on, but money was
refused and the log stopped at 19.5 s.

- **Money gate.**
  - v0.4.1 required each of the three money addresses to start an entry of the executable's unwind table
    (`.pdata`), and refused the inventory getter at +0x2ede700.
  - Leaf functions (no stack, no saved registers) never have an unwind entry. This executable has them: KillianG's
    SDK lists +0x4380 (`ret`) and +0x8d04c0. So that check could refuse a correct address.
  - The .pdata section itself is fine: the same table placed 6,805 native handlers in that log.
  - An address now also passes as a leaf function's start: in code, inside no entry, 16-byte aligned, after padding,
    a `ret` or an entry's end, and not padding itself. An address inside a function is still refused.
  - Money is still off unless `money = yes`, and the build stamp must still be 1.0.2.1's.
  - The log now has a `money gate:` line for the .pdata table (size and entries) and for each address: section,
    entry, nearest entries below and above, the byte before it and the 16 bytes from it.
  - This is not a byte comparison: a wrong address can still crash the game.
- **Start-up log.**
  - A line the first time the game's update goes through the hook (seconds since GHST loaded).
  - A line once a player exists.
  - Every 30 s (10 times at most), the update count while there are no updates or no player yet.
  - The scan's "not found: the update step that reads the cheat buttons" now says it is expected: GHST's hook
    rewrote that call before the scan.
  - The keys lines say "the host program" instead of "victory.exe".

## v0.4.1

Runs under Darner (VIctory's renamed successor). Not tried in the game under Darner yet.

- **Fix: game rows stayed on "Not yet" under Darner.**
  - Cause: GHST only recognised VIctory's copy of the game, `victory-image-<hash>[-p<hash>].dll`. Darner names it
    `darner-image-<hash>.dll` or `darner-image-<hash>-p<hash>.dll` (`darner-loader/src/prepare.rs`,
    `PreparedImage::file_name`).
  - Fix: both names are now accepted, and the hash part must be hex. Unit tests cover both loaders, the `-p`
    variants, and names that must be refused (`.exe`, `darner.exe`, empty or non-hex hashes, other DLLs).
- **Clearer start-up log.**
  - The log's first line names the host program and the loader.
  - Each `init:` line about an image says which loader mapped it (Darner or VIctory).
  - A line says when the game first has no player, and when one turns up.
- **"Not yet" says which step is missing:**
  1. the game's image;
  2. the hook;
  3. the scan;
  4. the game's update through the hook;
  5. in the world (no player yet).

  Step 1 also says how many modules were loaded when GHST last looked.
- README: a "Using GHST with Darner" section, and where to switch money on (`money = yes` under `[risky]` in
  `ghst-trainer.ini`; the example ini ships in the zip).

No other feature, offset or the menu's look changed.

## v0.4.0

See the [v0.4.0 release notes](https://github.com/yrndeen/ghst-trainer/releases/tag/v0.4.0).
