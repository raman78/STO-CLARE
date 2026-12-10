# STO-CLARE

**C**ombat **L**og **A**nalyzer **Re**Mastered — a desktop tool that reads the
combat log Star Trek Online writes and turns it into tables and charts: damage,
healing, hits, kills, per-ability breakdowns, a live overlay, and uploads to the
OSCR ladder. It runs on Linux and Windows.

STO-CLARE grew out of
[AnotherNathan/STO_CombatLogAnalyzer](https://github.com/AnotherNathan/STO_CombatLogAnalyzer)
and everything that tool does is still here. It was renamed in version 2.0
because it has gone its own way — the original author is not involved in it and
is not the person to ask about it. The original copyright notice stays in the
licence files, where it belongs.

**[Read the manual](MANUAL.md)** for a walk through every part of the program,
with pictures.

Coming from the original STO_CombatLogAnalyzer? Your naming rules, grouping
rules and every other setting can be carried over, and your old installation
keeps working — see [Bringing your old settings
across](#bringing-your-old-settings-across).

## What you need before you start

- Star Trek Online, and a character you have fought something with.
- Combat logging switched on in the game (step 2 below).
- Nothing else — STO-CLARE is a single program with no separate runtime.

## Quick start

1. Install it (see [Install](#install)).
2. In the game's chat window, type `/Combatlog 1` and press Enter. This has to
   be done again after every login.
3. Fight something.
4. Start STO-CLARE, open **Settings** and enter the path to the game's
   `combatlog.log`. It sits in
   `<your STO installation>\Star Trek Online\Live\logs\GameClient\`.
5. Click **Ok** at the bottom of the settings window, then the refresh button.

Press **☰ Combats** in the top row — or the **Tab** key — and a panel opens down
the left with every fight in your log. Double-click one and the tabs fill in.

![The Summary tab](images/summary-tab.png)

Open a player's row on the Damage Dealt tab and you get everything they used,
ordered by how much it contributed:

![A player's abilities, opened up](images/ability-breakdown.png)

The [manual](MANUAL.md) covers the rest — comparing runs, the overlay, the
ladder, and every setting.

Tip: add the launch option `-NoAutoRotateLogs` to the game (on Steam:
right-click Star Trek Online → Properties → Launch Options) so it keeps writing
a single log file instead of splitting it. Here is a
[step-by-step guide](https://www.sto-league.com/how-to-disable-automatically-rotated-log-files/).
You can also skip this — if the log does get split, STO-CLARE merges the
pieces back together for you, on Windows and Linux alike.

---

## Install

### Linux — one command

Paste this into a terminal. It fetches the latest release, puts `sto-clare` on
your PATH and adds an applications-menu entry:

```sh
curl -fsSL https://raw.githubusercontent.com/raman78/STO-CLARE/main/install.sh | sh
```

To update later, run `sto-clare --upgrade` (or the same one-liner again).
`sto-clare --version` tells you what you have.

### Windows

Download and run the installer (`…-setup.exe`) from the Releases page. Update
with `sto-clare --upgrade` or by running a newer installer.

### From source

Install the Rust toolchain from [rust-lang.org](https://www.rust-lang.org/),
then build the release binary:

```sh
cargo build --release
```

---

## Bringing your old settings across

Nothing has to be set up twice. Which route you need depends on which program
you are coming from.

**From an older version of this program** (anything before the rename): there is
nothing to do. Your settings are copied into the new folder the first time
STO-CLARE starts.

**From the original STO_CombatLogAnalyzer:** that program keeps its settings in
a file called `STO_CombatLogAnalyzer_Settings.json`, in the same folder as the
program itself. Copy it across:

1. Find `STO_CombatLogAnalyzer_Settings.json` in the folder you run the original
   from.
2. Copy it — do not move it — into the STO-CLARE settings folder:
   `~/.config/STO-CLARE/` on Linux, `%APPDATA%\STO-CLARE\` on Windows.
3. Rename the copy to exactly `STO-CLARE_Settings.json`.
4. Start STO-CLARE.

Everything comes over: the path to your combat log, the combat separation time,
your combat naming rules, your custom grouping and source reversal rules, the
theme and interface scale, and the ladder address. Sections that did not exist
in the original start at their defaults. Because you copied the file rather than
moving it, the original installation is untouched and keeps working.

---

## Themes

Five looks, picked under Settings → Visuals. They differ in colour only — the
rounding, the edges and the shadows are the same throughout.

|                                            |                                              |
|--------------------------------------------|----------------------------------------------|
| **Light Dark** — the one it opens with     | **Dark**                                     |
| ![Light Dark](images/theme-light-dark.png) | ![Dark](images/theme-dark.png)               |
| **Nebula** — deep space and cyan           | **Frost Light** — cool daylight              |
| ![Nebula](images/theme-nebula.png)         | ![Frost Light](images/theme-frost-light.png) |
| **Light**                                  |                                              |
| ![Light](images/theme-light.png)           |                                              |

---

## What STO-CLARE adds

The tables below list what STO-CLARE brings on top of reading a combat log.
Where a change was also proposed back to the original project, an "Offered back"
column gives the pull request number. The [manual](MANUAL.md) shows all of it in
use, with pictures.

### Reading your combats

| Feature                                                                            | What it does                                                                                                                                                                                                                                                                                                                                                                |
|------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Automatic map and difficulty                                                       | A combat is named after what happened in the fight: the map, tagged as a TFO or a patrol, with its Normal, Advanced or Elite level — "[TFO] Hive Onslaught [Elite]". Your own naming rules still decide the base name.                                                                                                                                                      |
| Solo or team                                                                       | Every combat says whether you fought it alone — "[Solo] [Space] [TFO] Infected: The Conduit [Elite]" — and a menu keeps one kind or the other. The label follows the combat into a comparison, a summary pasted into chat and a saved file.                                                                                                                                 |
| [Three healing tabs](MANUAL.md#the-three-healing-tabs)                             | Healing is split into what you healed on others, what they healed on you, and what you healed on yourself, with nothing counted in two of them at once. Each can be grouped by person or by ability.                                                                                                                                                                        |
| Hull and shield side by side                                                       | Damage, hits, healing and heal ticks show their hull and shield halves as columns of their own, and a Drain column covers damage that strips shields directly. The split can be turned off under Settings → General.                                                                                                                                                        |
| Resistance you can trust                                                           | The Resistance column measures how much of your damage the target's hull soaked up. Damage to shields and shield drains are kept out of it, since other stats govern those.                                                                                                                                                                                                 |
| [A note on every combat](MANUAL.md#describing-a-combat-so-you-can-find-it-again)   | Up to 50 characters written under a combat's name — they join that name in the heading over the tabs, and follow it through the combats list, the compare view and the chat summary.                                                                                                                                                                                        |
| [Choose your columns](MANUAL.md#choosing-which-columns-you-see)                    | A Columns menu at the end of the tab row hides the metrics you never read. The damage tabs share one choice, the healing tabs another, and both are remembered.                                                                                                                                                                                                             |
| [Read part of a build](MANUAL.md#reading-part-of-a-build)                          | A tick box on every ability row decides what the player's own figures are worked out from, healing included. Untick the torpedo and the DPS, resistance, critical rate and accuracy above are those of what is left, worked out again from the hits; the chart follows, and one button hides the rows you took out.                                                         |
| [One damage type at a time](MANUAL.md#one-damage-type-at-a-time)                   | The damage tabs can be narrowed to the types you pick, so "how much of this run was phaser" is one pick. Every figure is worked out for those types alone, which is not the same as reading the rows that carry them.                                                                                                                                                       |
| Tables you can order                                                               | Click any column heading and the table is in that order; the heading says so and carries an arrow you click again to turn it round. **Name** orders alphabetically, and All, Hull and Shield each order by their own figure.                                                                                                                                                |
| [When each ability was active](MANUAL.md#when-each-ability-was-doing-something)    | An Activity chart draws a lane per row with a bar for every stretch it was hitting or healing, so a console, Fire at Will and your pets can be set side by side. **Total** shows a clicked row as one lane — Fire at Will III with all its weapons together — and an Active column gives the same figure in the table: seconds, share of the fight and number of stretches. |
| [Damage by ability](MANUAL.md#by-weapon-or-by-ability)                             | **Group by → Ability ⏵ Weapon** puts each bridge officer mode on top with the weapons fired in it underneath, so what Fire at Will III was worth is one row. **Normal weapon fire** gathers the shots fired in no mode into one row beside them.                                                                                                                            |
| [Weapons, consoles and pets apart](MANUAL.md#weapons-consoles-and-pets-apart)      | **Sections** splits your damage into Weapons, Consoles and abilities, and Pets and summons, each with its own totals. Your pets are told apart from the enemy ships your procs jumped through, and a row filed wrong is moved with a right click.                                                                                                                           |
| [The average over part of a fight](MANUAL.md#the-average-over-part-of-a-fight)     | Shift + drag across a chart marks a stretch of the fight — a burst window, one phase — and a box gives each line's average over it. On the Activity chart it gives how long each lane was active in it.                                                                                                                                                                     |
| [Save a combat as a spreadsheet](MANUAL.md#saving-a-whole-combat-as-a-spreadsheet) | One sheet per tab, with every player, every row of the breakdown and every metric it has.                                                                                                                                                                                                                                                                                   |
| Your own detection rules                                                           | A rules file next to your settings adjusts how maps and difficulties are recognised, so a new map does not have to wait for a new version.                                                                                                                                                                                                                                  |

Smaller corrections along the way: the per-second charts draw at their true
height and cover the whole fight, a player keeps one colour and one place in the
legend across every chart, the average non-critical hit is right on abilities
that score criticals on shields, stripping an enemy's shields counts as damage
rather than healing, and combats in which nobody dealt any damage are left out
of the list.

### [Comparing runs](MANUAL.md#comparing-combats)

| Feature                                                                              | What it does                                                                                                                                                                                                                                                                                                                                 |
|--------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Compare Combats                                                                      | Tick fights in the combats list and read them side by side, the breakdown lined up group by group, with green and red numbers against the reference. Ticking one adds it there and then; each carries a number and colour the table and the chart use, and its own player picker.                                                            |
| As many runs as you like                                                             | Tick any number, or **Select all** to take everything the filters have left, so a whole evening of one map goes into a single comparison.                                                                                                                                                                                                    |
| [Compare only part of a run](MANUAL.md#comparing-only-part-of-a-run)                 | A tick box on every ability row decides what the Total is added up from, so two runs can be compared on your beams alone with the rest set aside. Everything is worked out again from the hits — the resistance, critical rate and accuracy follow the DPS — and the rows you leave out can be hidden with one button.                       |
| [Find what a run did differently](MANUAL.md#finding-what-a-run-did-differently)      | One button hides the rows the runs agree on and leaves what they differ over, with a slider for how large a difference has to be and a choice of measuring it as a share of the run or in DPS. Rows missing from some runs say so. A second menu narrows the table to one damage type, so a rainbow build can be read one flavour at a time. |
| [What one run did differently](MANUAL.md#what-one-run-did-differently-from-the-rest) | Pick a run and every row says how much DPS it added to it, or cost it, against what the other runs did — biggest first, and adding up exactly to the difference on the Total.                                                                                                                                                                |
| [The runs split by damage type](MANUAL.md#the-runs-split-by-damage-type)             | A window with one line per damage type and one column per run, so a rainbow build and a single-flavour one are told apart at a glance. Damage dealt to shields is counted with the weapon that dealt it, which the game itself does not record.                                                                                              |
| [One average instead of many columns](MANUAL.md#one-average-instead-of-many-columns) | A pile of runs can be read as one averaged column per metric. Damage and DPS are averaged over every run, so the ability rows still add up to the Total; the rates — critical, accuracy, resistance — count only the runs an ability was used in. A row missing from some runs says so beside its figure.                                    |
| Where a DPS difference came from                                                     | Each difference can be split into the part that came from firing more often and the part that came from each hit landing harder. The two always add up to the whole difference.                                                                                                                                                              |
| Finding the runs to compare                                                          | The picker has the same type, level and map menus as the main window, a search box that reads your notes too, and a time range with buttons for the last 24 hours, 7 days and 30 days.                                                                                                                                                       |
| [Save a comparison as a spreadsheet](MANUAL.md#saving-a-comparison-as-a-spreadsheet) | The plain numbers, every ability row including the ones folded away on screen, and a note of which runs it is of.                                                                                                                                                                                                                            |

### [The ladder](MANUAL.md#the-ladder)

| Feature                                                               | What it does                                                                                                                                                                                                                                                                                             |
|-----------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| A window of its own                                                   | The OSCR standings open beside the main window, so you can read a run while they are up. Five menus — season, map, space or ground, solo or team, level — narrow them down, and each only offers what the other four leave reachable. **All seasons** searches the whole ladder at once.                 |
| [One run, one row](MANUAL.md#one-run-one-row)                         | A fight that is entered into several ladder tables is shown once, with its map, its level and whether it was solo all named, and its rank given as the placing in its own table.                                                                                                                         |
| [Read a run from the ladder](MANUAL.md#reading-a-run-from-the-ladder) | One press opens any run in the main window and joins it to your combats list, in a colour that says where it came from. It reads like one of yours — all the tabs, the charts, the ability breakdown. Your log is untouched, several runs can be open at once, and one button takes each back out again. |
| [Compare it with your own](MANUAL.md#comparing-it-with-your-own)      | A fetched run is a row of the list, so it is ticked into a comparison like any fight of yours. Opening one points the list's filters at the same map and level.                                                                                                                                          |
| Uploads that say what happened                                        | The Upload window gives the reason when a run cannot be used, links straight to your run on the ladder when it can, and stops waiting after a minute when the server cannot be reached.                                                                                                                  |

### The combats list and your log

| Feature                                                                                 | What it does                                                                                                                                                                                                                                                     | Offered back                                                        |
|-----------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------|
| [A table of your fights](MANUAL.md#the-combats-list)                                    | A panel down the side of the window lists every fight in the log — type, size, content, map, level, when it started, how long it ran, your DPS and your note — sortable by any of them, with each team fight foldable to show what every player did.             | —                                                                   |
| Narrow the list                                                                         | Search by name, note or what was fired in a fight, filter by type, level, map, solo or team, and narrow to when the fights were played. Each menu only offers what the others leave, so no combination shows nothing.                                            | —                                                                   |
| [Find the runs you flew something in](MANUAL.md#finding-the-runs-you-flew-something-in) | A menu of every weapon, ability, proc and pet that dealt damage in the fights on screen, most-flown first, with a tick box each — so an evening on one build can be found without having written a note about it. Tick two and you get the runs that fired both. | —                                                                   |
| Fights nobody died in                                                                   | Tick one player — you are at the top of the list — for the runs they came through alive, or several for the runs they all did. While you are clearing the log it turns round and finds the runs any of them died in, which is what you delete.                   | —                                                                   |
| Choose what to delete                                                                   | "Clear Log File" turns the list into tick boxes, so you delete exactly the ones you mean to. Select all or none, everything but the newest is ticked for you, and anything past one fight asks first.                                                            | [#7](https://github.com/AnotherNathan/STO_CombatLogAnalyzer/pull/7) |
| A list that looks after itself                                                          | It fills in when the app starts and follows the log as you play — new fights appear without moving what you are reading. The first combat in a log can be saved and deleted like any other.                                                                      | [#7](https://github.com/AnotherNathan/STO_CombatLogAnalyzer/pull/7) |
| Merged split logs                                                                       | When the game splits the combat log into hourly files — on Linux and on Windows — they are merged back into one so all your combats show up together. The originals are only removed once the merged log has been checked byte for byte, and if merging ever cannot carry on safely, it stops and says why rather than count a fight twice.                         | —                                                                   |
| [A log to come back to](MANUAL.md#a-log-to-come-back-to)                                | **Remember** stores your usual combat log, so after reading somebody else's run one button puts yours back.                                                                                                                                                      | —                                                                   |
| Names with accents                                                                      | Names containing non-English characters are shown correctly.                                                                                                                                                                                                     | —                                                                   |

### [The overlay](MANUAL.md#the-overlay)

| Feature                                                         | What it does                                                                                                                                                                               | Offered back                                                                                                                             |
|-----------------------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------------|
| Stays above the game (Linux)                                    | On Linux the overlay keeps sitting on top of the game, including in full screen.                                                                                                           | [#6](https://github.com/AnotherNathan/STO_CombatLogAnalyzer/pull/6)                                                                      |
| Works in every Linux session                                    | The Overlay button also works outside of a Wayland session. Over a full-screen game it then depends on your window manager, so a Wayland session stays the reliable one.                   | [#6](https://github.com/AnotherNathan/STO_CombatLogAnalyzer/pull/6), [#9](https://github.com/AnotherNathan/STO_CombatLogAnalyzer/pull/9) |
| Controls on the overlay                                         | The move handle and the column picker sit on the overlay itself on every system, and the rest of it stays click-through.                                                                   | [#6](https://github.com/AnotherNathan/STO_CombatLogAnalyzer/pull/6)                                                                      |
| [See the game through it](MANUAL.md#seeing-the-game-through-it) | An **Overlay Opacity** slider under Settings → Visuals fades the background while the figures stay solid.                                                                                  | —                                                                                                                                        |
| Keeps up while you work                                         | The newest combat appears the moment you open the overlay, and it keeps following the fight even with Compare Combats open.                                                                | [#7](https://github.com/AnotherNathan/STO_CombatLogAnalyzer/pull/7)                                                                      |
| Remembers where you left it                                     | Its position and whether it was open are kept between sessions, and it matches the colours of the main window. It shares the main window's graphics device, so it costs little to have up. | [#6](https://github.com/AnotherNathan/STO_CombatLogAnalyzer/pull/6)                                                                      |

### The look of it

| Feature                             | What it does                                                                                                                                                                                  |
|-------------------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Five themes                         | Light Dark, Dark, Light, **Nebula** and **Frost Light**, picked under Settings → Visuals and shown side by side [above](#themes).                                                             |
| A coat of paint                     | Rounded buttons and fields, an edge that firms up as you point at something, and shadows under the settings and popup windows. Buttons keep their size whatever the mouse is doing.           |
| Colour-blind friendly chart colours | A switch under Settings → Visuals draws the charts in a set of colours chosen to stay apart for red-green colour blindness, even with eight series at once. Each theme keeps its own version. |

### Windows and settings

| Feature                                            | What it does                                                                                                                                                                                                                                                                                                                                                       | Offered back                                                        |
|----------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------|
| The window remembers itself                        | The main window opens at the size you left it, and comes back maximised if you closed it that way. It follows your mouse smoothly while you resize it, at any interface scale, and cannot be shrunk so far that its controls no longer fit.                                                                                                                        | [#8](https://github.com/AnotherNathan/STO_CombatLogAnalyzer/pull/8) |
| Resizable Settings window                          | It can be made as tall as you like, stays on the screen when a section is expanded, and remembers its size. The Analysis rules sit in sub-tabs, so each rule table gets the window's full height.                                                                                                                                                                  | —                                                                   |
| Settings kept with your account                    | Your settings and the log file are written to the place your system keeps program settings, so the tool also works when it is installed somewhere you cannot write to. Settings from older versions are picked up automatically.                                                                                                                                   | —                                                                   |
| [Keyboard shortcuts](MANUAL.md#keyboard-shortcuts) | The overlay, the Ladder, Settings, the grouping rules and a comparison are each one key away, and every one of them can be set to a combination of your own under Settings → Shortcuts, or taken off a key altogether when the game needs that combination. **Alt + O** is taken from the whole desktop, so the overlay comes and goes while the game is in front. | —                                                                   |
| Small comforts                                     | Browse opens in the folder you last picked a log from, rules can be duplicated with one button, and a scroll bar stays clear of the bottom row of a table.                                                                                                                                                                                                         | —                                                                   |

### Installing and updating

| Feature                     | What it does                                                                                                      |
|-----------------------------|-------------------------------------------------------------------------------------------------------------------|
| One-command install (Linux) | A single command fetches the latest release, puts the program on your path and adds a menu entry.                 |
| Windows installer           | A regular setup program instead of unpacking an archive by hand.                                                  |
| Update from inside the app  | `sto-clare --upgrade` fetches and installs the newest release, and `sto-clare --version` tells you what you have. |
| Menu entry                  | The tool registers itself with your desktop, so you can start it from the applications menu.                      |

---

## Advanced settings

Under **Settings → Analysis** you can change how rows are named and grouped in
the tables — naming rules, source reversal, custom grouping and damage
exclusion. You do not need any of it to read your damage. The
[manual](MANUAL.md#analysis) explains each one, with the ready-made examples
that ship in the settings.

**A full set of rules is published with STO-CLARE**, in this repository as
[`rules/STO-CLARE_Rules.toml`](rules/STO-CLARE_Rules.toml) — the maintainer's
own, as actually used: 48 custom grouping rules that give each weapon one row
instead of one per firing mode, plus damage exclusions and source reversals.
Take it or leave it; nothing depends on it.

To use it, open **Settings → Analysis** and press **Import…** at the top of the
page. Import *adds* to whatever you already have and skips anything you have
twice, so your own rules are safe, and nothing is written until you press
**Ok**. Most of the exclusions arrive switched off, so nothing is left out of
your numbers behind your back. See
[A set of rules to start from](MANUAL.md#a-set-of-rules-to-start-from).

---

## Common situations

| If you want to…                  | Do this                                                                         |
|----------------------------------|---------------------------------------------------------------------------------|
| See only Elite runs of one map   | Use the Type / Level / Map menus under the toolbar.                             |
| Compare two runs of the same map | Open **Compare**, tick the combats, and read the green/red differences.         |
| Watch your DPS while playing     | Open **Overlay**. On Linux a Wayland session keeps it above a full-screen game. |
| Look at one ability over time    | Click its row in the table; the charts below follow your selection.             |
| Free up disk space               | Use **Clear Log File** and tick the combats you no longer need.                 |
| Start fresh                      | Delete the settings file from the folder listed in the FAQ below.               |

## What can go wrong

| Symptom                              | Likely cause                                                 | What to do                                                                             |
|--------------------------------------|--------------------------------------------------------------|----------------------------------------------------------------------------------------|
| The combats list is empty            | Combat logging is off in the game                            | Type `/Combatlog 1` in the game chat, fight something, then press refresh.             |
| Still empty after that               | The path to the log file is wrong                            | Settings → the combat log path must end in `combatlog.log`.                            |
| Only your newest fights show up      | The game split the log into several files                    | Leave log merging switched on (Settings → General), or add `-NoAutoRotateLogs` to the launch options. |
| The overlay is behind the game       | Your session is X11, or the window manager decides otherwise | Use a Wayland session, or run the game in windowed mode.                               |
| `sto-clare --upgrade` fails to write | The program is installed where your account cannot write     | Reinstall with the one-liner above, which installs under your home folder.             |
| Numbers look far too low for a run   | You are reading a combat that was cut short in the log       | Pick the neighbouring entry in the combats list; long fights can span two.             |

## FAQ

**Q: I used STO_CombatLogAnalyzer. Do I have to set everything up again?**
A: No — including your naming and grouping rules. Settings from an older version
of this program are picked up on the first start; settings from the original
program are one file copy away. See [Bringing your old settings
across](#bringing-your-old-settings-across). Either way the old installation is
left untouched, so it keeps working if you want to go back.

**Q: Where are my settings kept?**
A: In the folder your system uses for program settings: `~/.config/STO-CLARE`
on Linux, `%APPDATA%\STO-CLARE` on Windows.

**Q: Is this the same program as the original?**
A: It started as a copy of it and still does everything it does, but it is
developed separately now. Bug reports belong here, not with the original
author.

**Q: Does it change anything in the game?**
A: No. It only reads the log file the game writes.

## Where to get more help

- Report a problem or ask a question in the
  [issue tracker](https://github.com/raman78/STO-CLARE/issues).
- Every release is listed with its changes in `CHANGELOG.md`.
