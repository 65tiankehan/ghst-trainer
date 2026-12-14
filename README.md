# GHST Trainer

A trainer menu as a drop-in mod DLL for [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA),
on an F4 menu with Pixel's Afterimage look (an ink-glass panel, ecto and sodium accents, no purple). You don't patch
VIctory: VIctory loads every DLL in its mods folder before the game starts.

Single player only. It doesn't contain or download any game files, and it doesn't go online.

Repository: <https://github.com/yrndeen/ghst-trainer> (formerly `yrndeen/leonida-trainer`; the old URL redirects).

## Install

1. Get `ghst-trainer.dll` from the latest [release](https://github.com/yrndeen/ghst-trainer/releases/latest) (or the
   `ghst-trainer` artifact of the latest [build](https://github.com/yrndeen/ghst-trainer/actions/workflows/build.yml)).
2. Copy it to `%LOCALAPPDATA%\victory\mods` (paste that into Explorer's address bar; create the `mods` folder if
   it isn't there). If you set `VICTORY_HOME`, use `%VICTORY_HOME%\mods` instead.
   **If you had `leonida-trainer.dll` there, delete it**: two trainers would both hook the game.
3. Optional: copy `ghst-trainer.example.ini` beside it as `ghst-trainer.ini` to change the loadout,
   the Spawn mode, Ghost preview and the NOS key.
4. Start the game through VIctory as usual. VIctory's console should say `Mod ghst-trainer loaded (...)`.

**Money (ONLINE/RISKY)**, from v0.5.0, is a list of preset buttons: **+$10,000, +$20,000, +$30,000, +$40,000,
+$100,000, +$200,000, +$500,000, +$1,000,000**. Pressing one adds that amount right away through the game's own
inventory reward. **Back up your save first.** If the new total would go over the game's $20,000 wallet limit, GHST
first lifts the limit (to $2,147,483,647) with the same safe write as v0.4.9's No wallet limit, which only touches
the entry when it holds $20,000 or the raised value. **Wallet & bank status** shows your cash, stash, bank and
total (read-only). The Amount picker, Add money, Set cash past $20,000 and the No wallet limit toggle are gone
from the page.

Money is **on by default** since v0.5.0: with no `ghst-trainer.ini`, or with no `money` key in it, it is on. Only
`money = no` under `[risky]` turns it off (then the rows say so). `ghst-trainer.ini` in the repo has `money = yes`.
Read "Known risks" first. Every step is in `ghst-trainer.log` (`money:` lines, with the balance before).

### Using GHST with Darner

[Darner](https://codeberg.org/TrustNo1-Coder/Darner) is VIctory's renamed successor, and it loads mods the same way. From v0.4.1, GHST
recognises Darner's copy of the game (`darner-image-*.dll`) as well as VIctory's (`victory-image-*.dll`).

1. Put `ghst-trainer.dll` in `%LOCALAPPDATA%\darner\mods`, or `%DARNER_HOME%\mods` if you set `DARNER_HOME`.
   Create the `mods` folder if it isn't there. If Darner moved an old `%LOCALAPPDATA%\victory` folder, that old
   path is now a link to the same folder.
2. The ini is optional. If you want one, `ghst-trainer.ini` goes beside the DLL, in the same `mods` folder, and
   so does `ghst-trainer.log`.
3. Start the game with Darner. Its console should say `Mod ghst-trainer loaded (...)`. The log's first line names
   the host program and the loader, and the `init:` lines say `mapped by Darner`.

Checked against Darner v2026.12.01.02's source code, but GHST v0.4.1 has **not been tried in the game under Darner** yet. If a row says `Not yet (step N of 4, ...)`, send
`ghst-trainer.log` with it: the step shows how far GHST got.

### Using GHST with LARP (CNF), through Americas Launcher or on its own

The community LARP builds (LarpCity, github.com/larpcity/larp, v1.2.3 and v1.2.4) load every `.dll` and `.asi` in
three folders at start (`apps/larp/src/mods.rs`, `load_mods`):

- `<Larp folder>\mods`, the folder with `series-x.cmd` and `bin\larp.exe` in it;
- `<Larp folder>\bin\mods`;
- `%LOCALAPPDATA%\larp\mods`.

They do **not** read `%LOCALAPPDATA%\darner\mods` or `%LOCALAPPDATA%\victory\mods`.

Americas Launcher installs the community LARP into `%LOCALAPPDATA%\CNF-Larp-Community` (AMD: `%LOCALAPPDATA%\CNF-Larp-AMD`),
and its Mods page has an "Open mods folder" button for each. The original CNF (git.gtahub.st/recklessfish/CNF-Larp,
`%LOCALAPPDATA%\CNF-Larp`) has no mods loader in its source, and Americas Launcher says its mods do not work yet.

1. Put `ghst-trainer.dll` (and `ghst-trainer.ini` if you use one) in `<Larp folder>\mods`. With Americas Launcher's
   community LARP that is `%LOCALAPPDATA%\CNF-Larp-Community\mods`. Remove any copy from the old Darner or VIctory
   mods folder, so only one copy runs.
2. Make sure `LARP_NO_MODS` is not set to `1`.
3. Start the game. LARP's console output (Americas Launcher's CNF log, or `logs\larp-*.log`) should say
   `Mod ghst-trainer loaded (...)`.
4. `ghst-trainer.log` beside the DLL starts with `ghst-trainer <version> loaded from <folder> into larp.exe (LARP (CNF): ...)`.
   From v0.4.9 GHST recognises LARP's copy of the game (`larp-image-*.dll`, in `<Larp folder>\cache\images` or
   `%LOCALAPPDATA%\larp\cache\images`) the way it recognises Darner's and VIctory's, and the `init:` line that
   finds it says `mapped by LARP`.

Not tried in the game under LARP yet.

#### Original CNF (`%LOCALAPPDATA%\CNF-Larp`): use the injector

The original CNF has no mods folder loader, so a DLL put in a `mods` folder there is not loaded. v0.4.9 adds an
injector for it, `ghst-inject.cmd` with `ghst-inject.ps1`, made the way worldsmith by worldsmithh's Trainer VI
loads there (`tools/cnf-larp-inject.cmd` / `.ps1`): it waits for `larp.exe`, then loads `ghst-trainer.dll` into
that process with a remote thread calling `LoadLibraryW`. Re-implemented; no worldsmith code is copied.

1. Make a folder for GHST anywhere, for example `%LOCALAPPDATA%\CNF-Larp\ghst\`, and put `ghst-trainer.dll`,
   `ghst-inject.cmd`, `ghst-inject.ps1` (and `ghst-trainer.ini` if you use one) in it.
2. Start the game through Americas Launcher as usual.
3. Double-click `ghst-inject.cmd`. It says `GHST: waiting for larp.exe ...` if the game is not running yet, and
   `GHST: loaded ...\ghst-trainer.dll into larp.exe (<pid>).` when it is in. You can also start the injector
   first; it waits for the game.
   - Another launcher's process: `ghst-inject.cmd victory` (or `darner`). With the default `larp`, it also
     takes `victory.exe` or `darner.exe` if those start instead.
4. `ghst-trainer.log` beside the DLL starts with `ghst-trainer <version> loaded from <folder> into larp.exe (LARP (CNF): ...)`.
   Then look for `init: chose larp-image-... (LARP's copy) as the game's image ... hooked its call ...` and
   `init: ready: the game rows work now`.
   Press F4 in the game for the menu.

The injector's other messages:

- `ghst-trainer.dll is already loaded in the game`: nothing was loaded again.
- `Windows refused access to the game process (error 5)`: the game runs as administrator; right-click
  `ghst-inject.cmd` and choose "Run as administrator".
- `is not a 64-bit DLL`: not the release's `ghst-trainer.dll`.
- `gave up: larp.exe did not start within N s`: only with `-Timeout N`.

Run it again after each game start. If GHST is loaded twice into the same game (for example from a mods folder and
by the injector), the second copy writes `another copy of ghst-trainer is already loaded in this process ...` to
its log and does nothing, so the title is hooked only once.

The injector uses only Windows' own functions. It downloads nothing and sends nothing.

**Uninstall:** delete `ghst-trainer.dll` (and `ghst-trainer.ini`, `ghst-trainer.log` if there) from the mods
folder. Nothing else is changed: no game files, no settings and no VIctory files.

## Menu keys

| Key | Pad | What it does |
|---|---|---|
| **F4** | RB + d-pad left | Open or close the menu |
| **Up / Down** (or numpad 8 / 2) | d-pad up / down | Move |
| **Left / Right** (or numpad 4 / 6) | d-pad left / right | Change a value; on a long list, a page up or down |
| **Enter** (or numpad 5) | A | Select or switch on and off |
| **Tab** (or numpad 9) | RB (on release) | Next tab |
| **Shift+Tab** (or numpad 7) | LB | Previous tab |
| **Letters, digits, space, -** | | On a searchable page (vehicles, weapons, characters): type to filter |
| | Y | Jump to the next first-letter group on a long list |
| **Backspace** (or numpad 0) | B | On a searchable page, delete the last letter of the filter; if it is empty, go back |
| **F1** | | Closes GHST's menu, so VIctory's own F1 menu gets the keys |

While the menu is open the game doesn't see these keys and buttons, so the arrows don't move the camera or the
character. On a searchable page, letters, digits, space and minus are hidden too, only while that page is open
(the live search field is always focused; same as v0.3.0). RB+d-pad left still closes the menu; that RB press
does not also change tabs (Tab Next fires on RB release, and only if Left was not held). Everything else
(WASD, the mouse, every other key) still reaches the game and VIctory. A key that closed
the menu stays hidden from the game until you let it go. While the menu is closed nothing is hidden.

## No action hotkeys

From v0.5.3 GHST has no action hotkeys: F5 to F12 and their Shift combinations are left to other mods (Vodka uses
F5 to F10). Every action is a row in the menu. Only the menu's own keys above, and the NOS key (Left Shift, `nos_key`
in `ghst-trainer.ini`), remain. An old `ghst-trainer.ini` with a `[keys]` section or a `vehicle =` line still loads; those
lines are ignored, with one line in the log.

## What's in the menu

Ten icon tabs (Pixel's Afterimage layout): **Player**, **Character**, **Weapons**, **Vehicles**, **Motorbikes**
(from v0.5.1), **Boats**, **Aircraft**, **Teleport**, **World**, **Settings**.

| Page | Rows |
|---|---|
| Player | Heal, God mode, Infinite ammo, Infinite stamina, Fast run, four proofs, No ragdoll, Wanted level (0-6), Clear wanted level and heat (from v0.5.0, replaces Clear wanted level), Never wanted; **Character** (any of 860 peds, type to filter; from v0.4.9: Switch Jason / Lucia, Play as nearest person, Yourself, then Jason, Lucia, Mandy, Vicki); Relationship status and Criminal status (1-4, or leave them to the story). v0.4.0: Invisible, Police ignore you, Everyone ignores you, Super jump, Noclip, Freeze in place, Breathe underwater, Refill vitals and armour, Explosive bullets, One-shot kills; **Attributes** (Lucia's and Jason's Health, Stamina, Melee, Focus ranks); **Money (ONLINE/RISKY)**, on unless `money = no` (from v0.5.0: preset buttons +$10,000 to +$1,000,000, which lift the $20,000 wallet limit first when needed, and Wallet & bank status; from v0.5.4: **BuckMe** +$10k / +$100k / +$1M / +$10M into the bank through the game's own deposit, see below); from v0.5.4: **Health regen** |
| Vehicles | **Spawn mode** (from v0.5.3: In front or Inside, for every spawn list, see below), Current vehicle: **Flip upright**, Boost, Invincible vehicle, Engine, More power, **More vehicle options** (v0.4.0: fix tyres, bulletproof tyres, **auto repair** (v0.5.5: on at every start, no damage at all; `auto_repair = no` in the ini keeps it off), invisible, seatbelt, doors open/shut/lock/unlock, **Clean spawned cars** (on by default: spawned cars come out not stolen, owned, unlocked, tracker part removed), **Remove tracker**, **Register vehicle** (from v0.5.1: not stolen, owned, unlocked, tracker removed and the game's ownership decorators set, worldsmith by worldsmithh's way; not added to the garage list; `register:` log lines), lights, windows, jump, instant stop, power 1-50x, top speed limit, dirt, get in the nearest, explode, **NOS** (hold Left Shift; strength 1-10), **JUGGERNAUT** (strength 1-10), **Customize** (from v0.5.4: nitrous; Max all performance, Engine, Transmission, Brakes, Suspension, Primary / Secondary / Third colour, Window tint, Neon kit, Wheel style, Rims (475, type to filter), Random custom; Stock, Neon front/sides/rear, Light colour, Livery, Body parts, Plates, Horn and Siren dimmed, see below), **My cars** (v0.5.4: list, spawn all around you, clear), **Fuel & gauges** (v0.5.4: refuel, infinite fuel, speedometer), **Unlocks** (v0.5.4: unlock race-locked items, keep unlocked); then the land models under their game class (from v0.5.1): Regular (compacts, sedans, coupes), SUVs & pickups, Muscle, Sports, Exotic (super), Classics, Off-road, Vans, buses & utility, Trucks & industrial, Emergency, Military, Trailers, Trains (type to filter; models of your `ghst-trainer-vehicles.txt` the catalog lacks come first, under Your list). Motorbikes (Motorcycles, Bicycles), Boats and Aircraft are their own tabs. |
| Weapons | **Give as pickups** toggle (kept in `ghst-trainer.ini`), Give loadout, v0.4.0's four cheat weapon sets (basic, gunslinger, heavy, stealth), then 57 weapons by group (type to filter) |
| Teleport | Teleport to waypoint (from v0.5.4 your vehicle comes along, see below), **Undo teleport** (v0.5.4), save / load / forward 10 m; v0.4.0: forward 50 m, up / down 10 m, to / bring the other protagonist, two more save slots |
| World | **Traffic and people** (v0.4.6: Game's own, Off (cleared), Low, Medium, High), Morning / Noon / Evening / Night, Freeze time, Weather (15 types, plus Extra sunny, Foggy, Smog and Windy where the game's table has them; Natural, Freeze), Slow motion, Time of day, Inspect, Clear area (ambient traffic and people within 60 m), Skip mission, Skip checkpoint on fail, Skip cutscene, **Allow mission script patches** (the same switch as in Settings), Spawn companion, Spawn prop, What am I looking at; v0.4.0: Sunrise, Traffic and People density, No NPCs, No random cops / trains / boats, People flee, Gravity, Rain, Wind, Clear screen effects, Stop camera shake, Next radio track, **Info** (position, speed, health, wanted level, updates per second in the footer) |
| Settings | Menu size, Menu side (top right by default), Panel opacity (90% default, 80-100%), Motion, **Allow mission script patches** (off by default), **Previews** (on by default: the picture box, see below), **Ghost preview** (from v0.5.3, on by default, see below), Star badges (the legend), About |

**v0.5.5 (orange: new or changed, not tried in the game yet).**
- **Auto repair** is on at every start and the vehicle takes no damage at all (`auto_repair = no` in the ini keeps it off); the manual Repair button is gone.
- **Teleport to waypoint** with your vehicle, and **Teleport vehicle to waypoint**, move the vehicle by its handle and log every step (`teleport:`, `tpveh:`).
- **Character swap** clears god mode on the new character and handles the old one (`swap:` log lines).
- Teleport > Nearest vehicle was a duplicate of Enter nearest vehicle and is removed. See CHANGELOG.md.

**v0.5.4 (all orange: new, not tried in the game yet; back up your save before BuckMe, Unlocks or My cars).**
- **BuckMe** (Money page): +$10k, +$100k, +$1M or +$10M goes into the bank through the game's own deposit
  transaction (reason 0xBC9403C8, Octane's and Kerosene's way, MIT). GHST never writes the balance; it reads it back
  for up to 3 s to confirm the deposit. It runs only when the bytes at each of Octane's 1.0.2.1 addresses match
  (`bank:` lines in the log) and is off with `money = no`.
- **Customize** fits parts with the game's add / remove part natives (ViceHook's method; part ids from ViceHook, names
  from Kerosene). The game refuses a part that isn't in the car's kit, so some choices do nothing on some cars.
- **Unlocks**: the game's unlock table opened for vehicle parts, weapons and four paid award lists (Octane's method;
  clothes left alone), once, or every 10 s with Keep unlocked. Octane tested it on a simulator only (`unlock:` lines).
- **My cars**: List my cars (read only), Spawn all my cars around me (up to 40 in a ring, three at a time, each
  linked to its garage record; where the link is refused the car stays as the same model, and the notice says how
  many) and Clear my spawned cars (only those, never the one you're in). Garage read with worldsmith by
  worldsmithh's method (`garage:` lines).
- **Fuel & gauges**: Refuel, Infinite fuel, Speedometer (bottom right, menu closed, in a vehicle). **Health regen**
  (Player): a twentieth of your most health back about every half second. **Undo teleport** (Teleport).
- **Teleport to waypoint** brings the vehicle you drive (adapted from kk-nice's PR #18): boats onto water near the
  waypoint, land vehicles onto the ground. It refuses when the vehicle is more than 30 m away, you're not the
  driver, its model can't be read, or it is an aircraft or a train.

**Spawn mode (v0.5.3).** The first row of the Vehicles tab, kept in `ghst-trainer.ini` (`spawn_mode = front|inside`),
for every spawn list. **In front** (default) leaves the vehicle beside you as before. **Inside** puts you in the
driver's seat with the engine running, with no walk or door animation, once the vehicle is placed: a boat is put on
the open water within 40 m and you are at its helm (no water nearby: no boat, as before); an aircraft is spawned on
the ground beside you and you are in the pilot's seat with the engine running (a plane that can't float is still
refused on water). Trailers and train cars are always left in front. `spawnmode:` lines in the log say what was done.

**Ghost preview (v0.5.3).** Settings > Ghost preview, on by default, kept in `ghst-trainer.ini` (`ghost_preview = yes|no`).
While a row of a spawn list is highlighted and you stand still, a see-through copy of that vehicle stands a few
metres in front of you (6 m, boats 9 m, aircraft 14 m), side-on: frozen, no collision, can't be hurt, doors locked,
never spinning, one at a time. It changes 0.3 s after the highlight stops moving, while the model loads in the
background (never more than 5 s, the game is never paused for it). It is deleted when you leave the list or close
the menu, get in a vehicle, die, a load, fade, cutscene or character switch starts, or you spawn the vehicle (the real
one is a normal vehicle; in Inside mode you are then put in it). It is made directly (VIper's vehicle creation), not
with the game's vehicle cheat, so the vehicle you spawned last is never replaced. Trains get none. The picture box
below is unchanged. `ghost:` lines in the log say what it did.

**Preview box (v0.5.1).** While a vehicle or weapon row is highlighted, a box under the menu shows its picture and
name. Nothing is spawned in the game. No pictures are in the repository or in the trainer zip. From v0.5.2 the
picture pack, `ghst-previews.zip`, is an optional separate download on the
[release page](https://github.com/ghstace/ghst-trainer/releases). Extract it into the mods folder, beside
`ghst-trainer.dll`, so you get `mods\ghst-previews\vehicles\...` and `mods\ghst-previews\weapons\...` (not
`mods\ghst-previews\ghst-previews\...`). The files are `ghst-previews\vehicles\<model>.jpg` (the model name, for
example `banshee.jpg`) and `ghst-previews\weapons\<name>.jpg` (the weapon's name in lower case with `-` for spaces
and signs, for example `duke-1922.jpg`, `hawk-little-38.jpg`). PNG, JPG and JPEG all load, tried in that order for
each name. A row with no file shows "No picture" and the file name it looked for.
Files over 8 MB or 4096 px are skipped. Settings > Previews turns the box off.

**Stars.** A small star after a row's name, and on its tab (Settings > Stars shows the legend). Any can combine:

| Star | Meaning |
|---|---|
| Green | New, and what it calls was checked (a native of the game's table, or a unit test). |
| Orange | New or changed, and still to be tried in the game. |
| Red | Broken: it failed or crashed in the game. |
| Grey | Pending: waiting on something (a dimmed row waiting for a verified native, or a feature not built yet). |

Every row, tab, option or label GHST adds or changes gets its stars in that release. v0.4.0's stars are still on its
rows. v0.4.5 adds: God mode (orange), Set cash and the four neon rows (green; Set cash orange, the neon rows grey),
Light colour (red and grey), Add money, Amount and Stars (orange). v0.4.6 adds: Traffic and people (green and orange);
Traffic density (green and orange); Pedestrian density, No NPCs, JUGGERNAUT and JUGGERNAUT strength (orange). v0.4.7
adds: Clean spawned cars, Remove tracker and Register vehicle (green and orange). v0.4.8 adds: the 14 model rows
moved to the Boats and Aircraft tabs (orange). v0.5.1 adds: the Motorbikes tab's rows, Previews and Register
vehicle (green and orange). v0.4.9 adds: No wallet limit (green and orange); the Character rows
Switch Jason / Lucia, Play as nearest person, Yourself and the ped rows (green and orange). Nothing else about the
look changed.

Every row is done by the game's own code, on the game's own thread, in one of three ways:

- **the game's script natives**, found by their handlers in any build: invincibility, stamina, proofs, ragdoll,
  the vehicle's engine, power and invincibility, teleports, and every v0.4.0 row (each hash and argument count
  checked against ViceHook's copy of the NativeDB, `data/natives-1794606036.json`, and cited in
  `crates/ghst-trainer/src/game_actions/nat.rs`); heal and the wanted level now try natives first;
- **the game's cheat system and functions found by byte patterns** (Mandy's): heal, wanted level, time, weather,
  vehicle spawns;
- **VIper's engine sites**: VIper's addresses for the 1.0.2.1 executable, used only where VIper's own bytes are
  found (at VIper's address, or for long patterns, once anywhere else): infinite ammo, fast run, weapons, repair,
  boost, waypoint, slow motion.

A row that can't work in your run stays on its page, **dimmed**, and the line at the bottom of the menu says why
(a native or a site not found in your build, no player yet, not in a vehicle). The same reasons are in the log.

To list more vehicles first on the Vehicles tab, copy `ghst-trainer-vehicles.example.txt` to
`ghst-trainer-vehicles.txt` beside the DLL and put one model name on each line.

## The log

`ghst-trainer.log` is written beside the DLL each time you play. It lists the menu key, how many of the game's code
sites and of VIper's engine sites were found (and for each one missing, why), which natives were found, every
VIper row as on or DIMMED with the reason, and every action you asked for. If something stays dimmed, look here
first.

Start-up lines begin with `init:`. They cover:
- each image the loader maps (`darner-image-*.dll` from Darner, `victory-image-*.dll` from VIctory, `larp-image-*.dll` from LARP/CNF) and which
  loader mapped it;
- which image was chosen as the game, and why (it holds the game's cheat input function);
- when the hook went in, each scan and its result;
- a line every 30 s while the game rows are not ready yet;
- whether the game has a player yet.

Until the game rows are ready, each one names the step that is missing:

| Step | Message |
|---|---|
| 1 | No `darner-image-*.dll`, `victory-image-*.dll` or `larp-image-*.dll` among the modules loaded yet |
| 2 | None of the loader's images holds the game's cheat input function |
| 3 | Scanning for the game's code, or "scan failed: ..." with what was missing |
| 4 | The game hasn't run its update through the hook yet (still loading) |
| In the world | Everything works, but the game has no player yet (loading screen, menu or cutscene) |

## Settings (environment variables, all optional)

| Variable | Effect |
|---|---|
| `VICTORY_TRAINER=0` | The DLL does nothing at all |
| `VICTORY_TRAINER_OPEN=1` | The menu starts open |
| `VICTORY_TRAINER_ACTIONS=0` | The menu opens, but the game's code is left alone (every game row dimmed) |
| `VICTORY_TRAINER_RUN="<s>:<cmd>;..."` | Commands at set times, for tests without a keyboard: `info`, `cheat <n>`, `wanted <n>`, `time <h> [m [s]]`, `hours <±n>`, `pause <0/1>`, `weather <n/name/free/freeze>`, `spawn <model>`, `god <0/1>`, `teleport <x> <y> <z>` |

## What it changes, and what it doesn't block

- **The game's code:** one call (the game's own cheat-input function, once a frame) goes through the trainer,
  which calls that function first, whatever else happens. That is all that is written to the game's code.
- **Loading:** the trainer watches DLL loads (`LdrRegisterDllNotification`) for VIctory's images. VIctory maps the
  game's executable and the game's own DLLs all as `victory-image-<hash>.dll` with the DLL flag set, so the game is
  told apart by its cheat input function being in it. Under the loader lock only that one call is found and
  redirected (no scan at all in VIper's build; one pattern otherwise); every other scan runs on its own thread
  afterwards, so no other mod or DLL waits on it. A watchdog thread also looks through the modules already loaded
  (at once, then every 2 s) in case the game was mapped before the trainer or the notification missed it, and runs a
  failed scan again every 5 s (12 times at most).
- **Input:** `GetAsyncKeyState` and `XInputGetState` in VIctory's import table go through the trainer, which calls
  what the slot held before (VIctory's, or another mod's hook) and only hides the menu's keys and buttons while
  the menu is open.
- **The window:** the menu is drawn in its own layered, transparent, click-through, no-activate tool window at the
  top right, shown only while the menu is open and the game is in front. It never takes focus or clicks.

## Running it with other menus

Don't run GHST beside ViceHook/ViceMenu, gta6master, or Leila's menu: they hook the same script update and set the
same states (wanted level, invincibility, vehicle states) every frame, so they fight over them. One trainer at a time.

## Known risks

- **Money (ONLINE/RISKY)** is on by default since v0.5.0; `money = no` under `[risky]` in `ghst-trainer.ini` turns it off. It calls three
  functions of the 1.0.2.1 executable at fixed offsets (gta6master's way: the inventory's own reward), adds at most
  $100,000 per batch, reads the balance back after each, and stops if it does not move within 5 s. The game caps
  carried cash at $20,000: GHST only adds what fits (asking for $10M with $15,000 carried adds $5,000), refuses at
  once when you are at the limit, and stops as soon as the balance reaches it. GHST does not change the limit
  itself: no source it may use says where 1.0.2.1 keeps it. The row is also
  dimmed unless all of these hold:
  - the executable's timestamp is 1.0.2.1's;
  - each address is a function's start. That means it is in code and either an entry of the unwind table starts
    there, or it is a leaf function. A leaf function is inside no entry, 16-byte aligned, right after padding or an
    entry's end, and isn't padding itself. Leaf functions have no entry, which is why v0.4.1 refused +0x2ede700.
  - the request's table lies in a data section.

  gta6master checks only that the address is in executable memory, and it catches crashes, which GHST can't.
  GHST's checks are stricter than that, but they are still not a check of the functions' bytes, so a wrong call
  would crash the game. It changes your save. Every check, including the bytes at each address, is in the log
  (`money gate:` lines).
- **Set cash past $20,000 (RISKY)** was removed from the Money page in v0.5.0, with its direct write of the cash item (the preset buttons go past $20,000 by lifting the wallet limit first).
- Customize (v0.5.4) uses the game's add / remove part natives (ViceHook's method). Still **dimmed**, each with its
  reason in the help: **Stock** (the remove native ignores the parts a paint or neon kit stands for), **Neon front,
  sides and rear** (the game's neon is one kit for every zone: use Neon kit), **Light colour** (v0.4.2 set the headlight
  colour through `_SET_LIGHTS_COLOR_FOR_ENTITY`, which the NativeDB only guesses, and the game crashed after its fifth
  use; the headlight tint part ids aren't known, so there is no safe way yet), **Livery, Body parts, Plates, Horn**
  (their parts need the game's internal part routine, which GHST doesn't call blind) and **Siren** (four parts the add
  native refuses outside a police car's kit). Nitrous (gta6master's part hash and fill native) is a native of lower
  confidence; test it.
- BuckMe (v0.5.4) and Unlocks (v0.5.4) change your save through the game's own routines at fixed 1.0.2.1 addresses,
  checked by their bytes first; back up your save before using them.
- **Traffic and people** (v0.4.6) sets both densities every update (Low 25%, Medium 50%, High 150%; the two sliders
  below it are used only on "Game's own", and only while No NPCs is off). **Off (cleared)** sets both to 0 and once
  calls `CLEAR_AREA` within 50 m with flag `0x0B5C0583` (fro-trainer saw that flag remove vehicles in game; ViceMenu's
  flag 0 cleared nothing). Whether people in that radius also go is not confirmed. Cars and people further away, or
  already spawned, go only as the game removes them, and parked cars in range may go too. No NPCs still forces both
  densities to 0. Not tried in game.
- JUGGERNAUT makes your vehicle invincible and throws vehicles within about 8 m away from it (four probes around
  it, mission vehicles left alone, each car at most once every 15 updates), and gives your speed back if a hit
  slowed you. v0.4.6: each car is woken (`ACTIVATE_PHYSICS`) before it is pushed, because a body at rest ignores
  pushes (VIper's `Entity::activate_physics` doc, `query.rs:126-129`); v0.4.2 pushed parked and idle cars without
  waking them, and every failure was swallowed without a log line. The log now shows the first 8 pushes and the first
  8 failures (`juggernaut:` lines). Not tried in game. People are not thrown (there is no ped list without the game's pools). Turning it off makes the
  vehicle damageable again.
- NOS adds forward speed while you hold Left Shift (`nos_key` in the ini), up to 90 m/s.
- Attributes set the ranks through gta6master's natives; the menu shows the last value you set, not a value read
  from the game.
- Heal sets your health to the most and fills the six vitals with natives, then runs the game's health cheat only
  if the health is still short. The log says which way ran, with the health before and after.
- The wanted rows use natives first (clear, then raise to the level with the cap at 6) and the game's own function
  if the level did not take. With Never wanted on, the most stars is set to 0; turning it off sets it back to 6.
  Setting a level while Never wanted is on says so in the footer.
- Vehicles are now spawned about 2 s after the press: the model is requested first (`REQUEST_MODEL`), so a model
  not yet in memory still spawns.
- When VIper's engine site for Infinite ammo, Fast run, Slow motion, Boost, Flip upright or Repair is not found, the
  row now uses ViceMenu's natives instead of staying dimmed (the log says which).

- **Don't use the Time rows while the game is still loading** (before you're in the world).
- VIper's engine sites are for the 1.0.2.1 executable. In another build only the long ones are looked for
  elsewhere; the rest stay dimmed.
- Invincibility and the Player toggles are re-applied every 60 game updates (a new character after dying or
  switching starts without them).
- Teleport to waypoint reads the waypoint two ways: VIper's waypoint manager, and the map's waypoint place found by
  KillianG/gta6-mod-sdk (1.0.2.1 only). The second keeps the last waypoint placed, so after you remove a waypoint it
  can still take you there unless the game's `IS_WAYPOINT_ACTIVE` says none is set. Every attempt logs all the raw
  values (`teleport: waypoint reads:`).
- Teleport to waypoint takes your vehicle (with you in it) if you're in one, else you. It holds you high above the
  waypoint while the game loads the ground there (up to about 5 s), then sets you 1 m above the first surface a
  downward probe finds, which under a bridge or in a building is the deck or the roof. If the ground doesn't load in
  time you're set on the terrain height map instead.
- A spawned vehicle is found the moment it is in the world, settled on its wheels by the game's own function, and
  set down onto the ground if it is still more than 1.5 m up. If it doesn't show up within about 5 s, it is left
  where the game put it (the log says so).
- Boats spawn only with open water within 40 m of you; otherwise they're refused and the menu says why. The game
  still spawns a boat next to you first; it's moved onto the water the moment it shows up, so a big one can appear
  beside you for a frame. On a narrow or shallow shore a big boat can sit on the bottom.
- Aircraft (except the Dodo and the Sea Sparrow, which float) aren't spawned while you're on the water.
- The Boats and Aircraft lists were picked by hand from the model names (the game's table has no class). v0.4.8
  completes them from the game's own vehicle categories: 10 boats (Blade 500, Clarion, Rugger Cretacean, Flatdeck,
  Rugger Fortune, Rugger Hemming, Nepa, Rugger Rhode, Nagasaki Tao, Torlan) moved to Boats, and 4 aircraft (Streamer
  216-C, Decker Crake, DZY 80, DZY 200) to Aircraft. The moved rows are starred orange (test it in game).
- In true exclusive fullscreen the menu wouldn't show, but VIctory only uses windowed and borderless modes.
- Pad buttons are hidden from the game only on the XInput path. With `VICTORY_GAMEPAD_SHIM=1` or a PlayStation pad
  (read over HID), the d-pad, A and B still reach the game while the menu is open.
- While the menu is open, VIctory's own F1 and F3 menus don't get the arrow keys either (press F1 to close GHST's
  menu first).
- Character is on foot only, and not while a character switch is going on or the screen is faded out. From v0.4.9
  the player takes over another ped with `CHANGE_PLAYER_TO_PED`, the way worldsmith by worldsmithh's Trainer VI
  switches characters (`core/src/swap.rs`), instead of changing the model with `SET_PLAYER_MODEL`:
  - **Switch Jason / Lucia** takes over the partner the game keeps (`GET_PARTNER_CHARACTER_HASH`,
    `VI_GET_PERSISTENT_CHARACTER`, `_GET_PERSCHAR_PED_INDEX`). Pressing it again goes back.
  - **Play as nearest person** takes over the closest living person within 10 m who is not a story character.
  - **Jason, Lucia, Mandy, Vicki** and every other ped in the list: a ped of that model is put beside you (GHST's
    companion spawn, `CREATE_PED_FROM_PARAMS`), and you take it over. If the model does not load in about 5 s, the
    menu says so and nothing is changed.
  - **Yourself** goes back into the ped you were before the first swap, and removes a ped GHST made for you to
    play as.
  A ped GHST only knows as an engine object (one it made, or one in the ped pool) is turned into the 16-byte script
  reference natives take by the title's own function for that (modpapi/scripthook-vi `vi_ecs.h:14`, 0x1402A6520),
  found by its byte pattern. Re-implemented; no worldsmith code is copied. Not tried in the game yet.
- "Give as pickups" adds the weapon as usual, then equips it and calls `DROP_PED_WEAPON`, so it lands at your feet
  (not a guaranteed point in front of you). `CREATE_PICKUP` is not used: its hashes are not known, and a wrong call
  can crash.
- Flip upright sets the vehicle's current heading again (VIper's way of righting it) and then places it on the ground.
- Clear area deletes only ambient peds and vehicles within 60 m (not you, not a mission's entities, at most 30
  vehicles and 10 people per press, as VIper does). Repeat in a crowded area.
- Spawn companion uses VIper's `CREATE_PED_FROM_PARAMS` path once the model is loaded (up to about 5 s). Spawn prop
  copies a nearby prop's model (or `prop` in the ini) and places it on the ground; props are not streamed through
  model requests.
- Skip mission and Skip checkpoint on fail patch story-script bytecode, as VIper does. They are **off until you
  turn on Allow mission script patches** in Settings (or `mission_patches = yes` in the ini), because that can
  clash with other mods. Skip mission restores the bytes after a short delay. Skip checkpoint is re-applied while
  the toggle stays on (mission scripts reload on retry). If the bytecode does not match this build, the menu says
  so and nothing is written.
- Skip cutscene uses VIper's cutscene manager path (the same as holding the skip button). If nothing could be skipped
  and mission script patches are allowed, it marks the scene skippable and tries again (VIper's force path).
- Skip checkpoint on fail stays on while no mission is loaded and says it is waiting; it is applied when a
  mission's scripts load.
- Relationship and criminal status are the game's own script commands (tiers 1-4). A pinned level is re-applied
  about every 2 s. If the story has locked or broken the relationship, the menu says so.

## Status

v0.4.1 makes GHST work under Darner. Darner names its copy of the game `darner-image-*.dll`, so v0.4.0 never found
the game there and its game rows stayed on "Not yet". The "Not yet" lines now name the missing step. Nothing else
changed, and it hasn't been tried in the game under Darner yet.

Written against VIctory-NVIDIA commit `c71899d9e862e1f3b1383f78b7f5cc42a2c2a9cf` (image loading rechecked against `5fabb46e`) and VIper's `viper-layout` for the
1.0.2.1 executable. The unit tests and the Windows build run in CI on every push. The game actions follow Mandy's
(tested in Mandy's runtime) and VIper's runtime; this DLL itself hasn't been played in the game by its authors
yet, so the VIper rows are untested in-game here. acedeeno confirmed v0.2.3's waypoint teleport in the game.

v0.4.0 adds about 90 rows done with the game's natives (see the table above), money (off by default), and fixes:
Allow mission script patches did nothing in Settings (so Skip mission and Skip checkpoint stayed dimmed); Heal only
ran the health cheat; the wanted rows needed four code sites and stopped at 5 stars; vehicles spawned before their
model was loaded; No ragdoll and the repair's clean called the wrong natives (VIper's hashes are other natives in the
NativeDB). The full list is in the v0.4.0 release notes. None of v0.4.0 has been tried in the game by its authors
yet: orange-starred rows especially need testing. A preview with the badges is at `design/ui-v0.4.0-preview.png`.

v0.3.1 paints Pixel's Afterimage look (`design/ui-v0.3.md`, `Theme::CURRENT`) and ports the remaining VIper trainer
rows that were dimmed in v0.3.0: relationship, criminal, clear area, companion, prop, look-at, skip mission, skip
checkpoint, and skip cutscene, from VIper's source with the 1.0.2.1 sites, failing safe (log and footer, no crash).
Skip mission and skip checkpoint stay opt-in (`Allow mission script patches`, off by default). VIper's example
trainer has no noclip or super-jump; those were not invented. From v0.4.9 Character takes over another ped with `CHANGE_PLAYER_TO_PED` (see Known
risks). A Dots-font preview of the menu is at `design/ui-v0.3.1-preview.png` (Windows uses Segoe UI Black).

v0.3.0 adds a Character page for any ped in the NativeDB list (searchable), a Weapons "Give as pickups" toggle
persisted in `ghst-trainer.ini`, Flip upright, and type-to-filter on the long lists. The look was collected
in one `Theme` type so this cut could swap it; v0.3.0 itself did not restyle (the spec arrived after that tag).

v0.2.3 fixes Teleport to waypoint saying "there is no waypoint on the map" with a waypoint set: in v0.2.1's log VIper's
waypoint manager was there but its blip and set flag read 0. It now falls back on the map's waypoint place
(gta6-mod-sdk's address for this build) and logs every value it reads. Boats and aircraft have their own pages, and
boats spawn only on water near you.

v0.2.2 puts spawned vehicles on the ground and redoes Teleport to waypoint as VIper's runtime does it (see Known
risks); both log each step (`spawn:` and `teleport:` lines).

v0.2.1 fixes v0.2.0's game rows staying on "Not yet: the title has not been mapped (still starting)": VIctory sets the
DLL flag on its copy of the game's executable (`crates/victory-loader/src/prepare.rs`), and v0.2.0 (like every
earlier version) skipped every image with that flag, so the game was never looked at. It also cleans the vehicle
list: NativeDB's name table matched some models to social-media handles, lines of dialogue or descriptions, and had
rows that aren't vehicles; those names are replaced or the rows dropped (`tools/vehicle_catalog.py`).

## Building

```
cargo test --workspace
cargo build --release --target x86_64-pc-windows-msvc -p ghst-trainer
```

The DLL is `target/x86_64-pc-windows-msvc/release/ghst_trainer.dll`. Rename it to `ghst-trainer.dll`.

| Crate | What it is |
|---|---|
| `crates/leonida-menu` | The menu: VIper's pages on Mandy's menu, `ghst-trainer.ini`, painting (no platform code except fonts and polling) |
| `crates/leonida-sites` | Finding the game's code: byte patterns, native handlers, VIper's engine sites, PE headers (no platform code) |
| `crates/ghst-trainer` | The DLL: `DllMain`, the key filter, the hook, the overlay window, the game actions and VIper's rows |

## License

GPL-3.0-or-later; see [LICENSE](LICENSE). See [NOTICE.md](NOTICE.md) and [THIRD_PARTY.md](THIRD_PARTY.md) for credits and what was copied from where.

Credit: **worldsmith by worldsmithh** (<https://github.com/worldsmithh/WorldSmithTrainerVI>, GPL-3.0-or-later), for the No wallet limit method (v0.4.9). No worldsmith code is copied.
