# STO-CLARE — the manual

STO-CLARE reads the combat log Star Trek Online writes while you play and turns
it into tables and charts: how much damage you dealt, how much you took, what
each of your abilities contributed, who healed whom, and how one run compares to
another. This manual walks through every part of the program. If you have not
installed it yet, start with the [README](README.md).

The program never touches the game. It only reads a text file the game writes,
so nothing you do here can affect your account or your build.

---

## Before you start

Two things have to be true before any numbers appear:

1. Combat logging is switched on in the game. Type `/Combatlog 1` into the chat
   window and press Enter. **This has to be done again after every login.**
2. STO-CLARE knows where the log file is. That is the one setting you must fill
   in yourself — see [Settings → General](#general).

Then fight something, and press **Analysis of Newest Fight**.

---

## The main window

Everything lives in one window. From top to bottom:

![The Summary tab](images/summary-tab.png)

---

## Picking a combat

### The combats list

Press **☰ Combats** in the top row — or the **Tab** key — and a panel opens down
the left-hand side with every fight in your log, newest first. Double-click a
row and every tab fills in with that fight. Tab folds it away again — see
[Keyboard shortcuts](#keyboard-shortcuts).

![The combats list](images/combats-list.png)

Each row is one fight, in columns you can sort by — click a heading once to
order by it, again to turn the order round:

| Column  | What it says                                                            |
|---------|-------------------------------------------------------------------------|
| Type    | Space, ground or shuttle.                                               |
| Size    | Solo or team.                                                           |
| Content | A TFO, a patrol, and so on.                                             |
| Map     | Which map it was.                                                       |
| Level   | Normal, advanced or elite.                                              |
| Start   | The day and time the fighting began.                                    |
| Time    | How long it lasted.                                                     |
| DPS     | Your damage per second in that fight.                                   |
| Note    | The description you wrote for it, if any.                               |

**Solo** means one player in the log and **Team** more than one, which is the
same test the OSCR ladder uses, so a run of yours and one read from the ladder
say the same thing. The map, the level and the kind of content are worked out
from what happened in the fight, so you do not have to name anything yourself.

Keep the pointer on a fight's row for a couple of seconds and a pop-up gives
its full name with the time it started and ended. Where the program is unsure
about the fight, the pop-up also explains why:
which ship or object gave the map away, which checks the level passed or failed
and why, and how the ships that died voted. That covers a fight on a map the
program does not know, a level that shows only a dash, a fight where two maps
fitted, and one where the vote overruled the map's own checks. So a map the
program has never heard of reads differently from an Elite run where one kill
went missing. A fight recognized plainly gets no explanation — its name already
says everything there is.

An arrow at the start of a team fight's row folds it out and shows what each
player did:

```
▾ Space  Team  TFO  Infected: The Conduit  Elite  19.08 21:14  04:12  121.7k
      @ramanwaleczny                                                  121.7k
      @Ettenurb                                                        88.4k
```

The panel widens itself to fit the table and can be dragged wider or narrower —
out to three quarters of the window, so a wide screen can hold the whole of a
long note and a team's players open beside the fights. The quarter that is left
keeps the tabs beside it readable. The width you set is remembered, and
remembered whole: set it wide on a big screen, open the program on a small one,
and it comes back the next time there is room for it. The list keeps itself
current while you play — new fights appear as they are logged, without moving
what you are reading.

Tip: a fight that ran long can end up split across two rows. If the numbers look
far too low, check the neighbouring row.

### Whose DPS the list shows

The **DPS** column shows *your* figure for each fight. The program works out
which player you are by reading the log: your handle is in every fight in it,
where even a regular team-mate is in a fraction of them.

Where it cannot tell — a log of nothing but duo runs with the same person, or a
single fight saved on its own — the column shows the best figure of each fight
instead and is headed **Top DPS**. You can settle it yourself in
**Settings ▸ General ▸ My handle**.

### Narrowing the list

The menus in the panel — solo or team, type, level, map, deaths and what dealt
the damage — cut the list down. Each only offers what the others leave
reachable, so you cannot pick a combination that shows nothing. A menu with
nothing left to offer — every fight on screen was fought solo, say — is greyed
out rather than taken away, so the row of menus stays where you last saw it;
hover one to read why it is greyed.

The **Search** box matches three things at once: the name of a fight, the note
you wrote for it, and what was fired in it. Type `krenim` and you get the runs
where a Krenim weapon dealt damage, whoever in the fight was flying it.
**Played** narrows by when the fights were fought, with `24 h`, `7 days` and
`30 days` filling the window in for you, counting back from the newest fight in
the list. A **Clear filter** button appears once anything is set.

Click into an empty **Played** field and it fills in with the oldest — or, on
the right-hand side, the newest — fight in the list, ready to edit. Leave one
side empty for "anything before that" or "anything after that". A date typed
halfway does nothing until it is complete, so the list does not empty out under
your hands while you are still typing; while it is incomplete it is shown in
red.

#### Fights nobody died in

The last menu, **Any deaths**, asks how a fight went for the people in it rather
than what the fight was. Open it and you get a list of everyone who came through
a fight alive, with a tick box each:

```
[ No Deaths of: @ramanwaleczny ▾ ]
 ┌────────────────────────────────────┐
 │ Show fights where every ticked     │
 │ player has 0 deaths                │
 │ [ search players            ]      │
 │  Select all     Unselect all       │
 │ ────────────────────────────────── │
 │ ☑ @ramanwaleczny                   │
 │ ☐ @Ettenurb                        │
 │ ☐ @mattman147                      │
 │ ☐ @somebody                        │
 └────────────────────────────────────┘
```

Tick your own handle and the list keeps only the runs you came through without
dying once. Your handle is at the top: the list is ordered by how many fights
each player survived, and in your own log that is you.

**Tick more than one and it means all of them.** Two handles ticked gives you
the runs you *both* came through — one clean pass, not either of yours. Tick
enough people and there may be no such run at all, in which case the list comes
up empty and the strip at the bottom says so ("0 of 342 combats"); untick one
and it fills back in. The menu stays open while you tick — click anywhere else
to close it.

The **search** box narrows the names, not the fights — handy in a log with a
season of pug teams in it. **Select all** and **Unselect all** act on the names
the search has left on screen.

A fight the ticked player was not in goes with the ones they died in. The menu
answers "how did *their* runs go", and a run without them is not one of theirs.

While you are clearing the log the menu asks the opposite question — see
[Deleting fights from the log](#deleting-fights-from-the-log).

#### Finding the runs you flew something in

The **Any damage** menu asks what dealt the damage rather than how the fight
went. It lists every weapon, ability, pet and proc (a bonus effect that fires on
its own) that appears in the Damage Dealt tree of the fights on screen — the
same names you read on that tab — with a tick box each:

```
[ Dealt by: Krenim Temporal Beam Array ▾ ]
 ┌──────────────────────────────────────────────────────┐
 │ Show fights where every ticked weapon or ability     │
 │ dealt damage                                         │
 │ [ search weapons and abilities                   ]   │
 │  Select all     Unselect all                         │
 │ ──────────────────────────────────────────────────── │
 │ ☑ Krenim Temporal Beam Array                         │
 │ ☐ Omni-Directional Pahvan Proton Beam Array          │
 │ ☐ Photon Torpedo - Spread III                        │
 │ ☐ Resonance Shock                                    │
 └──────────────────────────────────────────────────────┘
```

This is how you find the evening you flew a particular build without having
written a note about it. What is at the top of the list is what you fly most: it
is ordered by how many of the fights on screen each one appears in.

**Tick more than one and it means all of them**, exactly like the deaths menu.
Ticking a beam array and a torpedo gives you the runs that fired both — which is
usually how a build is remembered. Tick two things you never flew together and
the list comes up empty and says so at the bottom; untick one and it fills back
in.

The **search** box narrows the names, not the fights. **Select all** and
**Unselect all** act on the names the search has left on screen.

The menu offers what the fights left by the *other* menus fired, so it shrinks
as you narrow elsewhere — pick a ground map and the space weapons leave the
list. If a choice you make elsewhere leaves a ticked weapon with no fights at
all, the program gives up one of the two rather than showing you an empty list:
either the tick goes, or the menu you just used jumps back to "Any". Which of
them gives way is not worth predicting — what matters is that the list comes
back.

Two things worth knowing. It counts damage by **anyone** in the fight, so in a
team run a mate's weapon puts the fight on the list too. And it lists only what
did the shooting — never who was shot at, so no Borg Spheres among the beam
arrays.

### Describing a combat so you can find it again

A list of runs on the same map, all called the same thing and told apart only by
a timestamp, is hard to read a week later. So every combat can be given a short
description of your own.

1. Open the combat.
2. Click the **Note** field, on its own line under the fight's name in the box
   above the tabs.
3. Type up to 50 characters: "new build", "no buffs", "rainbow boat", whatever
   tells you what that run was.

There is nothing to save. The description is kept with your settings and stays
with that combat:

![The box above the tabs: which fight is open, and what you called it](images/combat-note.png)

What you type is added to the line above, after a dash and in the same lettering
as the name — so the heading over all six tabs reads **[Team] [Space] [Patrol]
Trouble Over Terrh [Normal] | 2026-09-11 13:35:23 - 13:42:18 — back to the old
rotation**. It follows your typing, so you can see how the run will read while
you are still naming it.

It shows up in the list's **Note** column as well, so a whole evening reads back
by what you were flying rather than by the clock.

The counter next to the field (`0/50`) tells you how much room is left.
**Clear** beside it takes the description off again, and is only there while
there is something to take off.

Tip: this pairs with **Compare Combats** — label two runs before comparing them,
and you can tell at a glance which column is which build.

### Deleting fights from the log

**Clear Log File** at the bottom of the panel turns the list into a list of tick
boxes, all of them empty. Tick the fights you want gone — **Select all** and
**Unselect all** work in bulk — and press **Delete N ticked**. Past a single
fight it asks whether you mean it, because the log is rewritten and there is no
way back.

Nothing is ticked for you: what you tick here is what disappears, so the list
starts at "nothing" rather than asking you to untick your way to safety.

Only what you can see can be deleted: if a filter hides a ticked fight, its tick
goes with it. (Ticking fights for a comparison is the other way round — those
ticks stay, because nothing is being rewritten.)

#### While it is working

Rewriting the log takes a moment — on a log of a year's play, more than a
moment: every fight you are keeping is read out of the file, the file is written
again, and the whole thing is read back. A small window says which of the three
it is on, and how far through:

```
 ┌─ Clearing the log ─────────────┐
 │ [■■■■■■■■■░░░░░░]  412 of 799  │
 │ Reading the fights that are    │
 │ being kept                     │
 │                                │
 │  [ Cancel ]                    │
 └────────────────────────────────┘
```

**Cancel** is offered while the fights being kept are still being read — nothing
has been written yet, so stopping there leaves your log exactly as it was. Once
the file is being written the button greys out and says why: there is no half
way to stop at.

The list of fights greys out until it is done. That is not only because there is
nothing useful to click: until the log has been read back, the list on screen is
the old one, and acting on it would act on the wrong fight. It comes back by
itself, filled in from the rewritten log.

**The deaths menu turns round while you are clearing.** Browsing, it finds the
runs a player came through alive; clearing, it finds the runs they *died* in —
which is what you are usually looking for when you thin a log out. Tick your
handle, press **Clear Log File**, and the list becomes the fights you died in;
**Select all**, then **Delete**. The box says which way round it is even before
you tick anybody — **Any deaths** while you are browsing, **All fights** while
you are clearing — and the line above the names changes with it.

**Several ticks add up the other way round here.** Browsing, two handles mean
the runs you *both* came through; clearing, they mean the runs *either* of you
died in — one death by one of you is a run that did not go well, and those are
the ones you are clearing out. So the same two ticks answer the two halves of
the same question: the runs that went perfectly for everyone, and the runs
somebody has something to say about. This way round the list can never come up
empty.

Turn **Clear Log File** off again and the menu goes back to finding your clean
runs, with the same handles ticked.

### The buttons around the list

| Button                                 | What it does                                                                                                          |
|----------------------------------------|-----------------------------------------------------------------------------------------------------------------------|
| ☰ Combats                              | Opens and closes the list.                                                                                            |
| Compare Combats                        | Switches the window to the comparison — see [Comparing combats](#comparing-combats).                                  |
| Analysis of Newest Fight               | Re-reads the log and shows the fight at the end of it.                                                                |
| Always show analysis of Newest Fight   | Moves to the newest fight by itself as you play. The list stays current either way.                                   |
| Save Combat                            | Writes the fight on screen to a log file of its own, so you can keep or share it.                                     |
| Copy Combat Summary                    | Puts a short text summary on your clipboard, ready to paste into the game chat. It carries the note you wrote for it. |
| Upload                                 | Sends the fight to the OSCR ladder — see [Uploading](#uploading-to-the-oscr-ladder).                                  |
| Overlay                                | Opens the small always-on-top window — see [The overlay](#the-overlay).                                               |

### What lands on your clipboard

**Copy Combat Summary** builds a single line, ready to paste into the game chat:

```
CLA - [Solo] [Space] [TFO] Infected: The Conduit [Elite] — Cheops build (12:32.200):
[PlayerName: DPS|Dmg] / @you: 225k|169M / @teammate: 174k|130M
```

(It is one line, wrapped here to fit the page.) The name of the run comes first,
then the note you wrote for it, then how long the fight lasted. The part in
square brackets is the key: it says which numbers follow each name, in that
order.

The ⛭ beside the button decides what goes in. Untick your note if you would
rather not share it, and untick metrics you do not need — the game cuts a long
chat line off, so the fewer you send, the more likely the whole thing arrives.
Players are listed in the order of the first metric you left ticked, best first.

---

## Reading one combat

### Choosing which columns you see

The tables carry more columns than most people want at once. **Columns** at the
end of the tab row hides the ones you do not use; the button says how many are
hidden, so a missing metric is never a mystery. **Show all** brings them back.

![The Columns menu](images/columns-menu.png)

The two damage tabs share one choice and the three healing tabs share another —
they are the same table with the same metrics — and the choice is remembered
between runs.

### Saving a whole combat as a spreadsheet

**Export XLSX**, at the right-hand end of the tab row, writes the combat to a
spreadsheet you can open in Excel, LibreOffice or Google Sheets. The file holds
**one sheet per tab** — Summary, Damage Dealt, Damage Taken and the three
healing ones — each with every player, every row of the breakdown and every
metric that tab has, whether or not it is on screen. The numbers arrive as
numbers, so you can sort, total and chart them yourself.

On the two damage sheets the **Active** column becomes three columns after
Damage %: *Active (s)*, *Active %* and *Active Stretches*. They are counted with
the Gap you set on that tab's Activity chart, so the file matches what the
table showed when you saved it. *Active %* is left empty where the table shows
a dash.

### Summary

The Summary tab answers "how did this run go" in one screen: how long the fight
lasted, total damage dealt and taken, kills and deaths, and a row per player
with their DPS and totals.

Most numbers are split into **All**, **Hull** and **Shield** columns, so you can
see how much of a figure landed on hull and how much was eaten by shields. If
you prefer the compact table, turn the split off under
[Settings → General](#general).

Click any column heading to put the table in that order. The heading lights up
and carries an arrow for which way the order runs; click it again to turn it
round. That includes **Name** — click it and the rows are in alphabetical
order, which is how you find an ability whose name you know but whose size you
do not. **All**, **Hull** and **Shield** are three headings, not one: click
Shield and the table is ordered by what landed on shields alone. This works the
same way on every tab, and the order you chose stays put when you open another
combat.

### Damage Dealt

One row per player, ordered by DPS. This is where you find yours.

![The Damage Dealt tab](images/damage-dealt-tab.png)

Click the little triangle at the start of a row and it opens up into everything
that player used, ordered by contribution:

![A player's abilities, opened up](images/ability-breakdown.png)

Read across the columns for one ability:

| Column       | What it tells you                                                                                             |
|--------------|---------------------------------------------------------------------------------------------------------------|
| DPS          | Damage per second that ability contributed over the whole fight.                                              |
| Total Damage | Everything it dealt, hull and shield.                                                                         |
| Damage %     | Its share of that player's damage. Useful for spotting what is actually carrying your build.                  |
| Active       | How long it was dealing damage, as seconds, a share of the fight and a count of stretches — `118 s · 62% · 4×`. With **Group by → Ability ⏵ Weapon**, the row *Fire at Will III* says how much of the fight that mode was running. See [When each ability was doing something](#when-each-ability-was-doing-something). |
| Resistance % | How much of the target's hull soaked the hit up. A negative number means you were cutting through resistance. |
| Max One-Hit  | The single biggest hit it landed.                                                                             |
| Average Hit  | What a typical hit did.                                                                                       |

#### Whose damage sits where

Not everything under your name was fired by you. A hangar pet, a console that
spawns something, an anomaly — each gets **its own row under yours**, with what
it fired underneath that. The log names the owner of every shot, so this is
sorted out for you; nothing has to be told which pet is yours.

```
Kestrel@yourhandle                              ← everything credited to you
├── Phaser Beam Array                           ← fired by you
├── Quad Cannons                                ← your rule, over your shots
│   ├── Quad Disruptor Cannons
│   └── Quad Disruptor Cannons - Rapid Fire III
└── Bird-of-Prey (ALPHA)                        ← a pet of yours
    └── Quad Cannons                            ← the same rule, for the pet
        └── Quad Disruptor Cannons
```

So your own total includes the pet, because the pet is yours — but the pet's
damage stays in the pet's row, where you can see how much of the total it is.
Open a row to go a level deeper; the deepest level is always who was hit.

Where the game stops naming the pet, see
[The row called (Damage owner unknown)](#the-row-called-damage-owner-unknown).

#### By weapon or by ability

The game writes a weapon fired in a bridge officer mode as one name, the weapon
and the mode joined by a dash: *Phaser Beam Array - Fire at Will III*. Read by
weapon, which is how the tab opens, every weapon carries its own Fire at Will
III underneath it, and how much the mode itself was worth is spread across
them. **Group by** above the table turns that round:

| Group by             | What sits on top                    | Under it                          |
|----------------------|-------------------------------------|-----------------------------------|
| **Weapon ⏵ Ability** | the weapon (or your rule for it)    | the modes it was fired in         |
| **Ability ⏵ Weapon** | the mode — *Fire at Will III*       | every weapon fired in that mode   |

```
Kestrel@yourhandle
├── Fire at Will III                     ← every weapon's Fire at Will III
│   ├── Quad Cannons                     ← your rule's name for the weapon
│   └── Polaron Beam Array               ← no rule: the weapon's own name
├── Overload I
│   └── …
├── Quad Cannons                         ← plain fire, with no mode, stays
│   └── Quad Disruptor Cannons             where it is in the other order
├── Broadside Beam Support               ← a console, as before
└── Bird-of-Prey (ALPHA)                 ← a pet keeps its own modes,
    └── Fire at Will I                     so they are not added to yours
        └── Disruptor Beam Array
```

The figures are the same damage either way — your own row has the same total
in both — only the nesting differs. Fire at Will I and Fire at Will III are
separate rows, because the game writes them as separate names.

![Damage Dealt read by ability: Fire at Will III on top, with every weapon fired in it underneath](images/damage-by-ability.png)

Each order keeps its own ticks: a row ticked off under one is not ticked off
under the other, since they are different rows. Switching drops whatever you
had picked for the chart, because those rows are not on screen any more.

Charting a mode row shows when that mode was running: pick **Fire at Will III**
with Ctrl + click and open the **Activity** chart, and every stretch of it
across all your weapons is one lane.

Read by ability, the weapons' plain fire — shots fired in no mode at all — stays
spread over the top level, one row per weapon, among the modes and consoles.
**Normal weapon fire**, which appears beside the switch while Ability ⏵ Weapon is
on, gathers all of it into one row next to the modes:

```
Kestrel@yourhandle
├── Fire at Will III
├── Overload I
├── Normal weapon fire                   ← every weapon shot in no mode
│   ├── Quad Cannons
│   └── Photon Torpedo Launcher
└── Broadside Beam Support
```

Charted on the Activity chart beside *Fire at Will III*, it shows how much of
the fight your weapons were firing without a mode. A weapon is recognised by
the same word list the sections use (below), and by your own moves: a row you
moved to Weapons is gathered too, and a row you moved out of Weapons is not.
A pet's plain fire stays with the pet. The row is ticked as one, like a mode's row, and keeps its own ticks: what
you ticked off before gathering is as you left it when you switch back.

The switch is on Damage Dealt only. A saved spreadsheet keeps the weapon order.

#### Weapons, consoles and pets apart

**Sections**, beside Group by, splits each player's rows into three parts, each
with its own row of totals:

| Section                    | What goes in it                                                        |
|----------------------------|------------------------------------------------------------------------|
| **Weapons**                | anything whose name ends like a weapon's — *Beam Array*, *Beam Bank*, *Cannon(s)*, *Turret*, *Torpedo(es)*, *Launcher*, *Mine(s)*, *Array*, or with *Omni-Directional* in it. The part after the dash, the mode, does not count. |
| **Consoles and abilities** | everything else you fired yourself, including the procs that jumped through an enemy ship or rode on another player's or an ally's ship |
| **Pets and summons**       | your hangar pets, shuttles, drones, probes and other things you launched |

```
Kestrel@yourhandle
├── Weapons                              ← all your weapons together
│   ├── Phaser Beam Array - Fire at Will III
│   └── Photon Torpedo Launcher
├── Consoles and abilities
│   ├── Broadside Beam Support
│   └── Borg Cube                        ← your Tetryon Cascade jumping
│       └── Refracting Tetryon Cascade     through the enemy
└── Pets and summons
    └── Bird-of-Prey (ALPHA)
```

![Sections, with Pets and summons opened](images/damage-sections.png)

Something that flies on its own after you launch it is filed with the pets even
when its name ends like a weapon's. In the picture these are the *Targeted* and
*Seeking Micro-Quantum Torpedo* and the *Warp Plasma*. The program first checks
whether a row is a thing you launched, and only then reads the name.

Which ship counts as yours is worked out from the fight itself. A pet or a
device never fires anything of its own in the log, and you never shoot at it.
An enemy you shot at, another player, or an allied ship that fought on its own
is not a pet, so what your effects did through it is counted with your
consoles and abilities.

A section's figures are those of the rows in it: Weapons' DPS is all your
weapons' DPS together, and its **Active** time is how long any of your weapons
was firing. A row's **Damage %** is then its share of its section, the way every
row's share is of the row above it. Unticking a row takes it out of its
section's figures as well as yours, and the tick on a section's row takes all
of its rows in or out at once.

Sections work with both Group by orders. Read by ability, a mode such as *Fire
at Will III* is a weapon when every weapon under it is; a mode with no weapon
under it — the *Drain* of a Hellbore — is not.

**Moving a row.** When a row is in the wrong section, right-click it and pick
**move to …**. The program remembers that by the row's name, for every fight
and every player, until you right-click it again and pick **put back where the
program files it**. A row you moved says so in its right-click menu.

A move also counts where the row stands under a mode. Read by ability, a weapon
under *Fire at Will III* carries only the name of your group for it. If that
name does not end like a weapon's, moving the weapon's row to Weapons once tells
the program it is one, and the mode above it is then filed as a weapon too.

Two cases you may want to move once:

- a group of your own whose name does not end like a weapon, such as
  *Micro-Quantum Torpedoes Phalanx*, is a weapon only in fights where
  everything in it is one. In a fight where only the detonations landed, it is
  filed with the abilities.
- an ally that fired nothing of its own while your effect rode on it, which
  happens with ground mission allies, is filed as a pet.

**The columns stay put.** Sections and Normal weapon fire put rows one level
deeper, so each name is indented once more. The Name column keeps room for
that indent even while the switch is off. That room is the empty space you see
to the right of the names, and it is why the figures do not jump sideways when
you click either switch. Switching **Group by** can widen the column once,
because the other order has different names on its rows. It then stays at that
width when you switch back.

#### The row called (Damage owner unknown)

You may see a row named **(Damage owner unknown)** among your weapons. It is
real damage you are credited with, dealt by something of yours that the game
stopped naming — most often a hangar pet that was destroyed while its shots were
still in flight. Those shots keep landing for about a second, and the game
writes them without saying what fired them.

Where the fight gives enough to work it out, the damage goes to the pet that
fired it and you never see this row. It appears only when more than one of your
pets could have fired it, and picking one would be a guess. Rather than quietly
adding it to your own weapon — which would show damage from a gun you might not
even carry — it is put here and named for what it is.

It is usually small: on a four-minute run, a dozen hits out of several thousand.

### Damage Taken

The same table, for what was done to you: what hit you, how hard, and how much
your shields absorbed.

A row can also be named after the effect that hit you rather than after whoever
sent it — an enemy torpedo still flying after its launcher died is logged with
nobody credited, so the torpedo's own name is all there is to go on.

![The Damage Taken tab](images/damage-taken-tab.png)

### The three healing tabs

Healing is split into three tabs that never count the same heal twice:

| Tab              | What it holds                    |
|------------------|----------------------------------|
| Self Healing     | What you healed on yourself.     |
| Healing Ally     | What you healed on other people. |
| Healing Received | What other people healed on you. |

![A healing tab](images/healing-tab.png)

This split matters: on a normal run one gear proc healing you can be most of
your healing number, and if that is mixed in with what you did for the team, it
buries everything the team actually did.

### Reading part of a build

On the damage and healing tabs, every ability row has a tick box at the start
of it, and the player's own row carries the tick that stands for all of theirs.
Untick an ability and that player's figures are worked out again without it:

![Two abilities ticked off, and the player's figures worked out without them](images/damage-row-ticks.png)

The row you unticked stays on screen with its own numbers — it is only left out
of the player above. Everything up there is worked out from the hits that are
left, not scaled down: the resistance, critical rate and accuracy are those of
the abilities you kept, and on a healing tab the same goes for HPS and the
average heal. The chart under the table follows, so "what do my beams alone
look like, and when in the fight were they working" is a few clicks.

The table stays in the order you put it in, so a player whose figures drop can
move down it — in the picture above, the one with two abilities set aside has
slipped to third.

Ticks are that player's own. Ticking off a Phaser Beam Array under one player
says nothing about the same weapon under another. Only the rows directly under
a player carry a tick; anything deeper goes in with the row above it, which is
the row it is part of.

Tip: the tick on the player's row takes every row of theirs out at once, and
brings them all back. Half-filled means some are out.

The eye next to **Name** takes the unticked rows off the screen, leaving only
what the figures are made of. Press it again to bring them back — it only
hides them; ticking is what decides the numbers.

The same tick boxes run down a comparison, where they decide what the **Total**
is added up from — see
[Comparing only part of a run](#comparing-only-part-of-a-run).

### One damage type at a time

**☰ Type** next to the **Name** heading on the two damage tabs lists the damage
types the combat holds — Phaser, Antiproton, Plasma, Polaron, Kinetic and
whatever else was flown. Pick one and every figure on screen is of that type
alone, recalculated rather than filtered: a weapon that also procs something
else shows only the proc when you pick the proc's type. Pick as many types as
you like — the list stays open — and **Every type** puts them all back, which
is how it starts.

![The damage-type list, open](images/damage-type-picker.png)

The healing tabs have no such list: healing has no damage type.

A comparison has the same picker, next to its own **Name** heading, with more
about how a picked type is read in
[Finding what a run did differently](#finding-what-a-run-did-differently).

### The charts

The strip along the bottom follows whatever rows you have selected in the table.
Its own tabs pick what is drawn — DPS, damage, damage resistance, hits per
second, hit counts, activity — and the slider smooths the line so a spiky
graph becomes readable.

Select an ability in the table above and the chart follows it, so you can see
when in the fight it was actually doing something. Clicking a row takes that row
and everything under it; **Ctrl + click** adds one row at a time instead, so you
can put two or three abilities on the same chart and compare them. Ctrl + click
after a plain click keeps the row you clicked first, as a line of its own, and
adds the new one beside it. Ctrl-clicking a row that is already in the set
takes it back out. See
[Keyboard shortcuts](#keyboard-shortcuts).

**Right-click a row** for the two things that are otherwise fiddly:

- **copy name to clipboard** — the row's name exactly as the log spells it,
  which is what a rule's *Text to match* wants. Quicker and safer than reading
  a long ability name off the screen and typing it back in.
- **show diagrams for this** — adds that one row to the chart, the same as
  Ctrl + clicking it: just that row, not the rows underneath it, and whatever
  you had on the chart stays. A row already on the chart is left as it is, so
  this can only ever add.

#### The average over part of a fight

The figure in the table is the whole fight averaged, and a fight is rarely
even: a burst while your cooldowns are up, a lull while the next group of
enemies spawns, a slow finish on one last ship. A line chart shows those
moments, and you can measure any of them by marking it on the chart.

1. Open one of the line charts: DPS, HPS, hits per second or ticks per second.
2. Hold **Shift**.
3. Press the left mouse button where the stretch begins, drag to where it
   ends, and let go.

![A burst marked on the DPS chart, with each line's average over it](images/chart-range-average.png)

The stretch you marked is shaded, and a box in the chart's top left corner
gives its start, its end and its length in seconds, then the average of each
line over it, in that line's colour and in the legend's order. The marked
stretch stays until you click on the chart without Shift held. An ordinary
drag without Shift still moves the chart sideways, as before.

The average is counted from the hits themselves: everything the line did
between the two ends, divided by the stretch's length. It is not read off the
drawn line. The line is smoothed, and the smoothing spreads every hit a little
into the seconds around it, so the line's height inside the shaded band can
look higher or lower than the number in the box, especially near the edges.
The box is the one to trust, and moving the smoothing slider does not change
it. Mark the whole fight and the box gives the same figure as the table.

A few things decide what the box lists:

- a line you hid by clicking its name in the legend is left out;
- with more than ten lines on the chart, the box lists the first ten and says
  how many more there are;
- dragging past either end of the fight stops the stretch at that end, because
  no hit can land outside the fight.

The mark goes away when the chart is redrawn from scratch: when you open
another fight, click another row in the table, or change anything in a
comparison. Ctrl + clicking a row only adds or takes away one line, so the mark
stays and the box picks up the new line — except the first Ctrl + click after a
plain click, which turns the chart from the rows under the clicked one into
that row and the new one, and so draws it afresh. With **Auto Refresh** on, the
chart is redrawn each time the game writes more to the log, so during a fight
the mark lasts only until the next update. To measure a stretch of a fight you
are still in, switch Auto Refresh off first.

#### When each ability was doing something

The **Activity** tab draws one lane per row you have on the chart, with a bar
for every stretch in which that row hit something or healed someone. Pick the
abilities you want to set side by side — a console, Gravity Well, Fire at Will,
your pets — and you can read off whether they overlapped, how long each one
lasted, and how regularly you brought them back. Pointing at a bar gives:

```
Fire at Will III
This bar: 12.3 s – 45.6 s · 33.3 s long · 120 hits
Active: 118 s · 62% · 4 stretches
```

The second line is about that one bar. The third is the row's whole fight, the
same figures the **Active** column gives for it.

![Five rows side by side on the Activity chart](images/activity-chart.png)

The **Gap** slider decides what counts as one stretch: hits further apart than
that many seconds start a new bar. Five seconds suits most things. An ability
that hits only every few seconds can need more, or it falls apart into short
pieces; lower it to tell apart two uses that came close together. Weapons fire
nearly all the time, so their lanes are mostly one long bar.

Clicking a row charts what is under it: click *Fire at Will III* and every
weapon fired in it gets a lane of its own. **Total**, beside the slider, shows
the row you clicked instead, as one lane under its own name. Its bars are
wherever *any* of those weapons was firing, so bars that overlap become one, and
the pop-up gives how long Fire at Will III was in use in all and in how many
stretches.

![Fire at Will III clicked with Total on: one lane for the mode, all its weapons together](images/activity-total.png)

Rows picked with Ctrl + click are each a lane of their own, with or without
Total. Pick *Fire at Will III*, *Salvo I* and *Spread I* that
way, and you get three lanes, each one everything fired in that mode. The
switch stays as you set it while you pick other rows.

**Shift + drag** marks a stretch of the fight here too, as on the line charts
(see [The average over part of a fight](#the-average-over-part-of-a-fight)).
The box in the corner then gives, for each lane, how long it was active inside
the marked stretch, what share of the stretch that is, and how many of its
stretches reach into it — *Fire at Will III: 18.0 s · 72% · 2 stretches*. A
stretch that starts before the mark or runs past it counts only the part
inside. Lanes hidden in the legend are left out, and the mark goes away the
same way it does on the line charts.

The **Active** column in the damage tables counts the same stretches with the
same Gap, so the table and the chart always agree: move the slider and the
column follows. Its share is of the same time the DPS column is divided by —
on Damage Dealt, from that player's first damage to their last — so 62% means
62% of the time your DPS is measured over. The chart's pop-up gives the same
share. On the healing tabs there is no Active column, and the pop-up leaves the
share out rather than take it of some other time. A mode that fires one shot per use, Beam Overload
or a torpedo spread, lasts almost no time in the log, which is why the column
also gives the count: *2 s · 1% · 3×* is three uses, not a mode left unused.

Keep in mind what the bars are made of. The game's log records hits and heals,
never the moment you press a button or a buff lands on you, so:

- a buff that deals no damage itself — a boost to your weapons, a damage
  resistance — has no lane at all, because nothing it did reached the log;
- damage over time keeps a bar going after the moment you used the ability;
- a bar only one hit long is drawn a second wide, so it can be seen; its real
  length is in the pop-up.

On the healing tabs the **Hull** and **Shield** buttons apply here as well:
with one of them off, only that kind of heal makes a bar.

---

## Comparing combats

**Compare Combats** in the top row turns the window into a comparison. The
fights it is of are the ones you tick in the combats list beside it — the same
list you read and clear fights in, so there is no second list to keep in step
and nothing to press when you are done.

![Picking combats to compare](images/compare-pick.png)

Tick a fight and it joins the comparison there and then; untick it and it
leaves. Each ticked fight gets a number in its own colour, in the **#** column
at the very front of the list — the same number and colour its column carries in
the table and its line on the chart — and a **Player** column at the far end
saying whose figures are being read for it. A team fight holds five people's;
the picker beside the row is where you say which of them the comparison is
about.

There is no limit on how many you tick. Two runs read most clearly side by side,
but a whole evening's worth is a fair thing to ask for — see
[Averages](#one-average-instead-of-many-columns) for reading a big pile of runs
at once.

Two things to know before you tick a dozen: past eight runs the chart's line
colours start over, so two lines can share a colour — the number in the column
heading is what tells them apart. And a very wide comparison takes a moment to
build; the list says so beside the count.

**Select all** and **Unselect all** at the bottom of the list work in bulk, and
the same filters as ever narrow what you are choosing from.

**A tick survives the filters.** Picking the runs for a comparison out of a long
log usually takes more than one search — find the runs on one build and tick a
couple, then narrow to something else and tick another — so a fight that a
filter takes off the screen stays in the comparison. The count at the bottom
says how many are out of sight (`3/342 selected, 1 not on screen`), and
**Unselect all** empties the lot whether it is on screen or not. Deleting works
the other way round: see [Deleting fights from the
log](#deleting-fights-from-the-log).

![The comparison, with differences](images/compare-result.png)

One run is the **reference**: it leads the table and every other run is read
against it. It starts as the run with the best DPS, and the
**Reference** line under the toolbar changes it — the picked run moves to the
first column, keeping its own number and colour, so a comparison can read as
"against my best run" or "against the one I flew the old build in".

Every other combat gets a small coloured number next to each value: green when
it moved the better way, red when it moved the worse way. The ability breakdown is lined up group by group, so you
are comparing the same ability across runs rather than reading two lists.

The **Columns** menu decides which metrics are shown. All of the compared
combats open on the same player, so you are looking at one player's runs rather
than several people's.

Your own notes come along for the ride. Where you have written one for a run, it
is repeated under that run's column heading and on the chart — in the picture
above the two runs read "warm-up run" and "Cheops build" rather than "#1" and
"#2".

The chart underneath draws one line per run for whichever ability row you have
selected, and each run's number and note are printed in the colour of its own
line — in the list at the top, and in every column heading. Pick a column, look
for the line in the same colour.

A run keeps its colour for as long as the comparison is open, whatever you
select or tick, so the colour is a reliable way to tell one run from another.
Where a run has nothing to draw for the row you selected — it never used that
ability — its number is left in the ordinary text colour instead.

Tip: a DPS difference on its own can hide what changed — firing more often while
each hit lands softer can come out looking like nothing happened. Switch the
breakdown on in the Columns menu and each difference is split into the part that
came from landing hits more often and the part that came from each hit landing
harder. The two always add up to the whole difference.

### Taking a run out of the comparison

Every run in the list at the top has a tick box. Untick one and it leaves the
table, the averages and the chart; tick it again and it comes back. Nothing goes
through the picker, so "what do the other four look like without this one?" is
one click and one more to undo.

The runs that stay keep the number and the colour they came in with, so #4 is
still #4 with #2 taken out. Only what is ticked is counted in the averages, the
spread and the Total.

### Comparing only part of a run

Down the left of the table there is a tick box on every ability row, and one on
the **Total** row that stands for all of them. Untick a row and it drops out of
the Total above, which is worked out again without it:

![Two rows out of the Total, which says how much of the run is left in it](images/compare-row-ticks.png)

This answers questions a whole-run number cannot: how the two runs compare on
your beams alone, with the torpedo spread and the console procs set aside, or
what the run looks like without the one ability you swapped.

The rows you untick are only left out of the Total — their own numbers stay on
screen and keep their differences, so you can still see what you set aside. The
Total row says how much of the run went into it, so a part-run figure cannot be
mistaken for the whole one later, and it says the same in an exported file.

Everything is worked out again from scratch, not just the DPS: the resistance,
critical rate and accuracy shown on the Total are those of the abilities you
kept, exactly as if the rest had not been used. The chart follows too, as long
as the Total row is the one selected.

A run that used none of the abilities you ticked leaves its Total empty rather
than showing a zero, and is left off the chart — a zero would read as a run that
did nothing, when what happened is that it flew something else entirely.

The eye button next to **Name** takes the unticked rows off the screen
altogether, leaving only what the Total is made of. Press it again to bring them
back — it only hides them; ticking is what decides the Total.

Tip: the tick box on the Total row ticks everything at once, and clears
everything at once. Half-filled means some rows are out.

Your ticks last as long as the comparison. Going back to **Change selection**,
or starting a new comparison, starts again with every row counted.

### Finding what a run did differently

Two more things sit next to the tick boxes, for the question a wide comparison
is usually really about: not what these runs have in common, but what they do
not.

**Type** next to the `Name` heading lists the damage types the comparison
holds — Phaser, Antiproton, Plasma, Polaron, Disruptor, Kinetic and so on. Pick
one and the table shows **only that type's damage**: every figure in every row
is recalculated to it. A weapon group that also procs something else shows just
the proc when you pick the proc's type — "Polaron Beam Array" under `Cold` is
the few hundred DPS its Frostbite did, not the beams around it. Pick nothing and
you see everything, which is how it starts.

**Δ Spread** in the toolbar hides the rows the runs agree on, leaving what they
differ over. Two controls appear with it:

| control                | what it does                                     |
|------------------------|--------------------------------------------------|
| Damage % / DPS         | what the spread is measured in                   |
| − and + and the slider | how large a spread has to be for the row to stay |

A **Spread** column appears beside the name, holding the figure the slider is
compared against, so you can see why a row is on screen rather than only that it
is. `Mycelial Lightning` at `0, 0, 19480, 19535, 0` DPS has a spread of 19'535 —
its largest run less its smallest — and stays as long as the slider is under
that.

Measured in **Damage %** — the same figure as the column of that name — a row is
compared by how much of that run it was, so a shorter or weaker run does not
look like a different build in every row at once. Measured in **DPS**, it is
compared by what it was actually worth. The − and + buttons step by 0.1% and by
50 DPS, for when the slider is too coarse.
Neither is right for every question, so both are there, each with its own slider
setting.

A run that never used a row counts as zero, so "flew this at all" is the largest
difference there is. Rows missing from some runs say so beside the name — `(in 2
of 5)` — because "flown in two runs out of five" and "flown in all five, but
unevenly" are different findings.

The rows stay in their usual order, so a row you know from the full table is
where you left it; only the ones nobody differs over go.

Worked example, five runs of the same TFO: the full table is 71 rows, and most
of them are things every run used in much the same measure — worth seeing once,
not worth reading five times. Asking for a 3% spread leaves 14. Turn it higher
and the list keeps shrinking towards the few the runs really disagree about,
which is where a build change or a bad pull actually shows.

![Five runs of one TFO, at a 3% spread: 14 of the 71 rows are left, and the rows missing from some of the runs say so](images/compare-differences.png)

The Total above follows both of them: it counts the rows that are ticked **and**
on screen. Narrow the table to one damage type and the Total is that type's;
raise the difference slider and it is the total of what is left. What you read
is what you see.

### What one run did differently from the rest

**⚖ vs rest** answers the question a pile of runs is usually about: why is *this*
one different? Press it and a **ΔDPS vs rest** column appears beside the name:
the reference run's DPS on the row, less what the other runs averaged on it. Pick
a different run on the **Reference** line to measure that one instead. The rows are put in the order of how much they weighed.

For `Mycelial Lightning` at `0, 0, 19480, 19535, 0`, run #3 reads **+14'596** —
it did 19'480 where the others averaged 4'884 — and run #1 reads **−9'754**,
because it never used the thing at all.

The rows open ordered by the largest gain, because what a comparison is usually
being asked is what a run did *better*. Click any column heading to order by
that column instead, and click it again to turn the order round.

It reads as an account, because the figures add up: the rows sum exactly to the
difference shown on the Total. So a run that came out 47k DPS ahead of the
others might read "Ba'ul beams +32k, Broadside +11k, Phaser overload −8k" — and
those are the reasons, not a ranking of what was biggest.

A run that never used a row counts as zero for it, so "flew this at all" shows
up as the whole of that row's weight.

Hover a figure and it spells out the arithmetic — what this run did, what the
others averaged — and adds one more thing: how far out of line the row is
compared with how much the other runs disagree among themselves. A row two or
three times further out than the others' own spread is a real oddity; one at
half of it is ordinary variation.

### The runs split by damage type

**🎯 By type** in the toolbar opens a small window: one line per damage type, one
column per run, saying what share of that run the type came to. Hover a figure
for the damage behind it.

```
┌─ Damage by type ─────────────────────────────────┐
│  Damage type      #1     #2     #3     #4     #5 │
│  Phaser         32.9%  14.9%  70.3%  72.0%  62.1%│
│  AntiProton     12.4%  51.6%   0.0%   1.2%   0.0%│
│  Proton         20.8%  15.8%  16.0%  18.0%   7.0%│
│  Disruptor       9.0%   0.0%   0.0%   0.0%   0.0%│
│  Polaron         8.9%   0.0%   0.0%   0.0%   0.0%│
└──────────────────────────────────────────────────┘
```

That is one rainbow run, one antiproton run and three phaser runs, in five
lines. The types the runs differ over most are at the top; the ones they all
lean on equally sit below.

Each type opens up: the arrow beside it lists the rows it is made of, largest
first, so "Phaser 70%" turns into which beams, turrets and procs that 70% was.
A row buried under a weapon group is named with the group it came out of.

Damage dealt to shields is counted here, even though the game does not record
what flavour of energy hit a shield — the figure follows the weapon the row
belongs to. Where a row deals two types at once and there is nothing under it to
tell them apart, it is counted as **mixed** rather than dropped, so the column
still adds up to the run.

### One average instead of many columns

With more than a handful of runs on screen there are more columns than anyone
can read across. The **Averages** button beside the Columns menu folds them
together: one column per metric, averaged over every run in the comparison.

![The same comparison, averaged](images/compare-averages.png)

Every run counts once — a long fight does not weigh more than a short one. What
a run that never used an ability counts as depends on the kind of column, and
the reason is that the two kinds answer different questions.

Damage, DPS, hits and Damage % are **shares of the run**, so a run without the
ability counts as nothing for it. Fire the Kemocite proc in one run out of
three and its averaged DPS is a third of what it did in that one run. That is
what keeps the tree honest: the ability rows still add up to the Total above
them, exactly as they do in a single run. Counted the other way — averaging the
one run on its own — the rows came to more than the Total, and there was nothing
on screen to say why.

Critical %, Accuracy, Resistance, Average Hit and Max One-Hit are **rates**, and
those average only the runs the ability was actually used in. A run where a
weapon never fired has no critical rate to average in; reading it as 0% would
show a collapse that never happened.

A row that is missing from some of the runs carries a small **2/3** beside its
figure, so a number divided by runs the ability was never used in does not read
as a weak ability. Hover any averaged value and it tells you how many runs went
into it, what the runs without it counted as, and the best and worst of them.

The chart follows the same rule: instead of one line per run it draws the single
line those runs average out to, over the length of the longest of them. Chart an
ability used in one run out of three and the line is drawn at a third of its
height, so it can be compared with the Total line above it — the legend says
"average over 3 combats, flown in 1" so you can tell a rare ability from a weak
one. It is a true average and not a total — two runs of 90k DPS average to 90k,
not 180k — and the same goes for the hits charts.

The differences disappear in this mode: an average has nothing to be measured
against. Press the button again to go back to the columns.

### Saving a comparison as a spreadsheet

**Export XLSX** on the right of the same row writes what you are looking at to a
spreadsheet file you can open in Excel, LibreOffice or Google Sheets.

What lands in the file:

| In the file                                           | Not in the file                                                       |
|-------------------------------------------------------|-----------------------------------------------------------------------|
| Which runs it is of, with your notes and the player   | The coloured differences — a spreadsheet subtracts two columns itself |
| One column per metric per run, or one averaged column | The chart                                                             |
| In averages mode, how many runs each row was used in  |                                                                       |
| Every ability row, folded away on screen or not       |                                                                       |

The numbers arrive as numbers, so you can sort, total and chart them yourself.
Where a run has nothing for a row, that cell is left empty rather than filled
with a zero, so an average or a chart in the spreadsheet does not count it.

---

## The overlay

**Overlay** opens a small always-on-top window that shows the newest combat
while you play. It always follows the newest fight, whatever combat you have
open in the main window.

![The overlay](images/overlay.png)

Two buttons sit on the overlay itself, along its bottom edge:

| Button | What it does                                                                                                                              |
|--------|-------------------------------------------------------------------------------------------------------------------------------------------|
| ⛭      | Picks which columns the overlay shows. DPS is on to begin with; tick as many more as you want to watch.                                   |
| ✋      | Lets you drag the overlay around. Switch it off again and the overlay stops taking mouse clicks, so it cannot get in the way of the game. |

Away from those two buttons the overlay ignores the mouse entirely, so you can
click straight through it at whatever is behind — the game included. Only when
you move the pointer onto the buttons does it start taking clicks again.

If the overlay opens with nothing but the word "Player" in it, it has not been
given a combat yet — press **Analysis of Newest Fight** in the main window and it fills in.

### Seeing the game through it

The overlay can be made see-through, so it sits over the game without hiding a
chunk of it. Go to **Settings → Visuals** and drag **Overlay Opacity**: all the
way right is solid, all the way left is as faint as it goes. Only the overlay
changes; the main window stays as it is.

The figures themselves stay solid however faint you make the background, so you
can still read your DPS at a glance while the game shows through around it.

It never goes fully invisible, on purpose — you would have no way left to find
it and switch it off.

On Linux in a Wayland session this always works. Elsewhere it depends on your
desktop being able to draw see-through windows; if it cannot, the overlay simply
stays solid.

The overlay remembers where you put it and comes back there next time. It uses
the same colours as the main window.

On Linux in a Wayland session the overlay stays above the game even in full
screen. In an X11 session it opens as an ordinary always-on-top window, and
whether it stays above a full-screen game is up to your window manager — running
the game in windowed mode is the reliable answer there.

---

## Uploading to the OSCR ladder

**Upload** sends the selected combat to the OSCR ladder and shows you where the
run placed. When it works, the window says so in the ladder's own words and
offers a link straight to your run on the ladder site. When it does not, it now
tells you why — "Combat log is empty", or that the map and difficulty have no
ladder for that period — instead of a bare failure.

An upload can also succeed and produce no ladder entries at all. That usually
means the map and difficulty have no ladder for this period, or the ladder only
accepts solo runs.

---

## The Ladder

**Ladder** in the top row opens the standings in a window of its own, so you can
read a run in the main window while it is up. Pressing the button again puts it
away.

![The Ladder window](images/ladder-window.png)

### Finding a table

Instead of one long list of tables, five menus narrow it down:

| Menu             | What it picks                                                    |
|------------------|------------------------------------------------------------------|
| Season           | Newest first. **All seasons** searches the whole ladder at once. |
| Map              | Choosing one also settles whether it was space or ground.        |
| Space and ground | Where the fight was.                                             |
| Solo and team    | The ladder keeps separate tables for solo runs.                  |
| All levels       | Normal, Advanced, Elite, or Any for tables that are not split.   |

Each menu only offers what the other four leave reachable, so no combination you
can pick empties the list. A choice that cannot survive your next one is let go —
pick a map with no Elite table and the level goes back to all levels rather than
showing you nothing.

Under the menus is what is left: the table's name when one table matches, or how
many when several do. Several is normal when you are looking for a player rather
than a table.

### One run, one row

The ladder keeps a map's runs in several tables at once — a catch-all for the
map, one for each level, and separate ones for solo runs — and a single fight is
entered into all of the ones it qualifies for. Ask across several tables and the
same run therefore comes back two to four times, with the same figures each
time. They are folded into one row.

That row can say more than any of the originals could. A ladder entry carries no
map and no level of its own; both live on the tables it is in. So the folded row
is named from the set of them, in the same shape the program names your own
fights: `[Solo] [Space] [TFO] Hive Onslaught [Elite]`.

**Rank** is then the run's placing **in its own table**, not its position in the
answer — which is why three rows in a row can all say 1. They are firsts in three
different tables, and the name beside each says which.

**Solo** and **Team** mean what they do everywhere else: one player in the log,
or more. Solo is exact, because the ladder only admits a one-player run to a
solo table. Team is worked out by a run *not* being in any solo table — which
leaves one gap: twenty of the ladder's map-and-level combinations have no solo
table at all, and a run fought alone on one of those reads as Team, because
nothing in the ladder's data says otherwise.

**Search** finds a player by any part of their handle, and it stays put while you
narrow everything else — so you can follow one person from season to season, or
across every map at once.

### Reading a run from the ladder

Two icons sit at the end of every row: 📥 saves that run as a log file, and 🔍
opens it in the main window.

The run opens straight away, and your own log is not touched: it also appears at
the top of the list, in a colour that says it came from somewhere else, and
stays there whichever way you sort. If the list was folded away, pressing 🔍
brings it out. Read the run like any fight of your own — all the tabs, the
charts, the ability breakdown — and double-click its row any time to come back
to it. The `✕` at the end of that row takes it back out of the list.

![A run from the ladder, open in the main window](images/ladder-run.png)

You can have several runs open at once — press 🔍 on as many as you like. Each
joins the list; the one you pressed last is the one on screen. The magnifier on
a run already in your list is greyed out and does nothing.

Two things a fetched run does not do: it cannot be uploaded (it is already on the
ladder, and it is somebody else's fight), and **Save Combat** on it copies the
file it was fetched into.

### Comparing it with your own

A run from the ladder is a row of the list, so comparing it is the ordinary way:
press **Compare Combats**, tick the run, tick one or more fights of your own.

![Choosing what to compare the run against](images/ladder-compare-pick.png)

Opening a run points the list's filters at the same map and level, since that is
nearly always what you want to compare against. Widen them whenever you want
something else.

![A ladder run beside your own](images/ladder-compare.png)

The two runs are by different people, so use the **Player** column in the list to
say whose figures each column reads. A team run from the ladder holds everyone
who flew it; yours opens on you, theirs on whoever led it.

---

## Settings

**Settings** is in the top row. Nothing is applied until you press **Ok** at the
bottom.

### General

![Settings, General](images/settings-general.png)

| Setting                                  | What it does                                                                                                                                                                                                                                         |
|------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Combatlog File                           | The path to the game's `combatlog.log`. Use **Browse** to find it; it sits in `<your STO installation>\Star Trek Online\Live\logs\GameClient\`.                                                                                                      |
| Remember / Go back to default / Forget   | Keeps one log as the one to come back to — see below.                                                                                                                                                                                                |
| Merge rotating combat logs into one file | The game starts a new log every hour, so your fights end up spread over many files. With this on, they are merged back into one so everything shows up together. The originals are only removed once the merged file has been checked byte for byte. |
| Combat Separation Time                   | How long a lull has to last before the next fighting counts as a new combat.                                                                                                                                                                         |
| Auto Refresh / interval                  | Whether the numbers keep themselves current, and how often.                                                                                                                                                                                          |
| Show more decimals                       | More precision in the tables.                                                                                                                                                                                                                        |
| Show Hull and Shield as separate columns | Off gives you the compact table, with hull and shield only in the hover box.                                                                                                                                                                         |

#### A log to come back to

Reading a run from the ladder, or a single fight you saved out of the way, points
the program at another file. This is how you get back to your own without
walking the file dialog to it again.

**Remember** stores the file above as the one you come back to. **Go back to
default** puts it back whenever you have wandered off, and **Forget** drops it.
The remembered path is printed underneath in full, so it is never a guess which
file that button leads to.

Tip: the game's own hourly log rotation means the file you want is usually
`combatlog.log` with the merging option on. Remember that one, and any excursion
is one click from home.

#### Merging the hourly logs

Unless it is started with `-NoAutoRotateLogs`, the game begins a new combat log
every hour — on Windows and Linux alike — and your fights end up spread over
files named `combatlog_` and a date. With **Merge rotating combat logs into one
file** ticked, STO-CLARE joins them, in order, into one file called
`combatlog.log` in the same folder, so the combats list and the overlay see one
continuous history.

The merging works in the folder of the log you have open. With `combatlog.log`
from the game's folder open, that is the game's folder; with a single saved
fight from your downloads open, nothing in the game's folder is touched until
you go back. The file being written while you play is followed as it grows,
and an hour's file the game has finished with is removed once its copy in
`combatlog.log` has been read back and checked byte for byte.

Every line is meant to arrive exactly once, and the program would rather stop
than break that. If a step fails part way — the disk is full, or another
program, often an antivirus scan, holds `combatlog.log` — the half-written
piece is removed again. If even that is impossible, merging pauses, and a
window opens to say so:

```
┌─ Your new fights are not being added ─────────────────────────┐
│  What happened, in a few sentences.                           │
│                                                               │
│  How to fix it                                                │
│  What to do for this particular cause.                        │
│                                                               │
│  File: …                                                      │
│  System message: …                                            │
│                                                               │
│  [ Try again now ]   [ Turn merging off ]   [ Close ]         │
└───────────────────────────────────────────────────────────────┘
```

While merging is paused, the fights already in the list are safe, but fights
you play from now on do not show up. Deal with the cause the window names, then
press **Try again now** — or keep playing: it tries again whenever the game
writes to its log. **Close** puts the window away; the toolbar keeps a
**⚠ New fights not being added** button that brings it back, until merging
runs again. **Turn merging off** is the way out when the cause cannot be fixed;
your fights then stay in the hourly files.

In one case the window offers **Repair and continue** instead of **Try again
now**: when the program's own small note of how far it has merged is damaged.
That cannot be fixed by hand. Repairing throws the note away and carries on, at
the cost that one short piece of a fight may then appear twice.

### Analysis

![Settings, Analysis](images/settings-analysis.png)

You do not need this section to read your damage. It changes how rows are named
and grouped.

| Tab              | What it is for                                                                                                                                                         |
|------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Combat Names     | Your own rules for naming a combat. The list below the rules shows the maps recognised automatically, which is what is used when no rule of yours matches.             |
| Source Reversal  | Turns a group inside out: the effect on top and the pets or anomalies underneath, rather than the other way round. The Tachyon Net Drones console is the classic case. |
| Custom Grouping  | Folds several effects into one row — useful for a weapon with an extra proc, like the Advanced Piezo Beam Array and its Technical Overload.                            |
| Damage Exclusion | Leaves chosen damage out of the tables entirely.                                                                                                                       |

**Source reversal** in more detail: some damage and healing does not come
straight from you — pets, anomalies, consoles that spawn something. Those show
up as a row you can open, with the individual effects underneath. Sometimes you
want it the other way round: the effect on top, the pets underneath. That is
what a reversal rule does. The Tachyon Net Drones console is the classic case —
by default its effect is scattered over many rows, and one rule folds it into a
single row you can open. The settings ship with a ready-made example for the
starship trait Spore-Infused Anomalies; tick its "on" box to use it.

**Custom grouping** in more detail: a grouping rule folds several effects into
one row, which helps with a weapon that has an extra proc — the Advanced Piezo
Beam Array, whose Technical Overload fires alongside the beam itself. There is a
ready-made example for the Dark Matter Quantum Torpedo, again switched on with
its "on" box.

**A grouping rule works on effect names, wherever those effects sit** — under
your own row and under each of your pets alike. What it never does is move
damage from one shooter to another. If your pet carries the same weapon you do —
a Bird-of-Prey with the turrets and cannons off your own build — the rule folds
your shots into a row under you, and the pet's shots into a row of the same name
under the pet. Two rows, one name, each holding what its own shooter fired; see
the picture in [Whose damage sits where](#whose-damage-sits-where).

If you *do* want one effect gathered from everywhere it came from — your own
guns and everything that carried it — that is what a **Source Reversal** rule is
for: it puts the effect on top and the pets underneath.

A warning mark next to one of your rules means it overlaps a map that would be
recognised automatically. Your rule still wins; the mark is only there so you
know why the name is not what you expected.

#### The order of your rules

Rules are listed alphabetically by name, so a rule can be found in a long list.
Click the **Group Name** heading to turn that order round, or the **On** heading
to bring the switched-off rules to the top — handy for finding what is not doing
anything in a list of fifty. The order does not decide anything: **where two
rules catch the same effect, the more precise one takes it**, wherever either of
them sits.

The Group Name column takes whatever width the buttons leave, and gives it back
when you make the window narrower — the ✏, 🗐, ⚠ and 🗑 on each row stay
reachable rather than sliding off the edge. Squeeze the window far enough and
the names are shortened rather than the buttons lost.

"More precise" means the rule that spells out more of the name. If you have one
rule for `Phaser Wide Angle` and another for `Phaser Wide Angle Dual Heavy Beam
Bank`, the second one takes the heavy beam bank's shots — that is what you wrote
it for. An exact match beats the same words used as a fragment. A wildcard is
worth the characters it actually spells out, so `*` on its own loses to
everything.

If two rules fit an effect equally well, a warning mark ⚠ appears on both rows.
Point at it and it names the effects they share and which rule takes each. That
is nearly always a sign that one of the two was meant to be narrower. The check
runs against the combat you have selected, so select one to have it done.

#### The buttons on a rule's row

Every rule is one row, and the buttons on it are the same in all four tabs:

```
 On   Edit  Clone   Group Name                          ⚠   Delete
[✓]   [✏]   [🗐]   [ Quad Cannons              ]        ⚠    [🗑]
```

| Button | What it does |
|--------|----------------------------------------------------------------|
| ✓ On   | Switches the rule off without deleting it. An off rule changes nothing, but it is still there when you want it back. |
| ✏ Edit | Opens the rule for editing — see [Writing a rule](#writing-a-rule) below. |
| 🗐 Clone | Makes a copy of the rule, conditions and all. |
| 🗑 Delete | Removes the rule. |
| ⚠ | Not a button. It appears when another rule catches some of the same effects — point at it to see which. |

The name itself is a box you can type in directly, without opening anything.

Two of these behave in a way worth knowing, because both exist for the same
reason — a new row has no name yet, so it cannot be found by name:

**Add ✚** puts the new rule at the end of the list and highlights it. The list
is otherwise alphabetical, but a rule with no name stays at the end until you
give it one, so it does not jump somewhere else while you are still typing.

**Clone 🗐** does the same with the copy: it goes to the end and becomes the
highlighted row, so you can rename it straight away. The rule you copied does
not move, and neither does anything around it.

Nothing you do here touches your saved rules until you press **Ok**. Deleted a
rule you meant to keep, or cloned twenty by accident? **Cancel** puts everything
back as it was.

#### Keeping and sharing your rules

Your rules live in their own file, **`STO-CLARE_Rules.toml`**, next to the
settings — `~/.config/STO-CLARE` on Linux, `%APPDATA%\STO-CLARE` on Windows.
Copy that one file to another machine and your rules go with it; nothing else of
yours travels with it. It is plain text, one rule to a paragraph, so you can
open it in any editor and read what you have:

```toml
[[custom_group_rules]]
name = "Quad Phaser Cannons"
enabled = true

[[custom_group_rules.rules]]
aspect = "DamageOrHealName"
expression = "Quad Phaser Cannons"
method = "StartsWith"
enabled = true
```

That is one group — its name, whether it is switched on, and the conditions
underneath it, one block each. If you are upgrading from an older version, your rules
are moved there the first time the program starts and nothing is asked of you.

**Export…** writes a file you can keep as a backup or pass to someone else.
**Import…** reads one back. Each of the four tabs has its own pair, for that
section alone, and the pair at the top of the Analysis page covers all four at
once. Both write the same kind of file, so a file exported from one tab can be
imported at the top and the other way round.

Import **adds** to what you already have — it never clears your rules. A rule
identical to one you already have is skipped instead of being duplicated, so
importing the same file twice changes nothing. Afterwards a small window says
how many rules were added and how many were skipped. Nothing is saved until you
press **Ok**, so **Cancel** undoes an import you did not mean.

If the program cannot read your rules file, it says so at the top of the
Analysis page and puts the file aside as **`STO-CLARE_Rules_damaged.toml`**,
next to where it was. Nothing is deleted and nothing is written over it: the
rules on screen are then the ones a new installation starts with, and if you can
repair the file that was put aside, **Import…** brings your own rules straight
back.

#### A set of rules to start from

Writing rules from nothing is the slow way to begin, so a working set is
published with STO-CLARE: [`rules/STO-CLARE_Rules.toml`](rules/STO-CLARE_Rules.toml)
in the repository. (It is not in the downloaded program — fetch the one file
from there.) It is the maintainer's own set, as actually used:

| Section | Rules | What they are |
|---------|------:|-----------------------------------------------------|
| Custom Grouping | 48 | One row per weapon, gathering each weapon's firing modes and procs — quad cannons, beam arrays, torpedo launchers, consoles. |
| Damage Exclusion | 30 | Mostly switched off. They leave out things that are not your doing, such as a warp core breach or an allied NPC ship. |
| Source Reversal | 6 | Effects worth seeing gathered from every pet and console that carried them, such as Spore-Infused Anomalies. |

Most of the exclusions and some of the reversals arrive **switched off**, so
nothing is quietly left out of your numbers. Read down the list and tick the
ones you want.

Bring them in with **Import…** at the top of the Analysis page. Import adds, so
your own rules stay exactly as they are and anything you already have is
skipped rather than duplicated. Nothing is written until you press **Ok**.

Tip: you *can* instead copy the file straight into your config directory, since
it has the same name as the one the program keeps there — but that **replaces**
everything you have written. Import is the safe door, and the only one that
lets you change your mind with Cancel.

These rules are written for one player's ship. A weapon you do not fly still
does no harm — a rule that matches nothing changes nothing — so the usual way to
use them is to import the lot and delete what is not yours.

#### Writing a rule

Every rule works the same way, whichever of the four tabs it is in. Press the
✏ on its row and a window opens in the middle of the screen with the rule's name
at the top and its conditions below. Each condition says **which name to look
at**, **how to compare** and **what to compare it with**. A rule matches when
*any* one of its conditions does, so several conditions are alternatives, not
requirements.

The ways to compare:

| Method      | Matches when your text…                                 |
|-------------|----------------------------------------------------------|
| Equals      | is the whole name                                        |
| Starts with | is at the start of the name                              |
| Ends with   | is at the end of the name                                |
| Contains    | is anywhere in the name                                  |

**Wildcards work in all four methods.** A wildcard is a character that stands
for something you do not want to spell out:

| Sign | Stands for | Example | Catches |
|------|--------------------------|--------------------|-------------------------|
| `*`  | anything at all, or nothing | `Quad*Cannons`  | `Quad Disruptor Cannons`, `QuadCannons` |
| `%`  | the same as `*`          | `Quad%Cannons`     | the same names |
| `?`  | exactly one character    | `Mk ?II`           | `Mk XII`, but not `Mk II` |

`*` and `%` do the same thing on purpose. If you are used to writing one of
them, write that one — you do not have to find out which the program prefers.

The method and the wildcards answer two different questions, and it helps to
keep them apart. **The method says where your text has to sit** in the name;
**the wildcards say what may stand between its parts.** So `Starts with` with
`Quad*Cannons` means "the name begins with Quad, then anything, then Cannons" —
which catches `Quad Disruptor Cannons` and `Quad Phaser Cannons - Rapid Fire
III` alike. The same text under `Contains` would find it anywhere in the name.

Text with no wildcard in it works exactly as it always did, so none of your
existing rules change by themselves.

Capital letters matter: `cannons` does not catch `Cannons`.

There is no way to switch a wildcard off and search for a literal `*` or `%` —
and you will not need one. The game does not use those characters in the names
of anything: not a ship, not a pet, not an ability. (Checked across a 138 MB
log: not one name contains `*`, `%` or `?`.)

**The list beside your conditions** shows the names from the combat you have
selected that the rule catches right now, and it updates as you type. That is
the quickest way to check a rule: widen the pattern until the right names appear
and no others. Each heading counts what it looked at — "2 of 340" means two of
the 340 effect names in that fight matched. Click any name to copy it.

If the list stays empty, the rule is catching nothing yet; if a name you did not
expect is in it, the rule is too wide. Nothing has to be applied and no log has
to be re-read to find out.

**Esc** closes the window, and closes the box you are typing in first — see
[Keyboard shortcuts](#keyboard-shortcuts).

**List Selected Combat Occurred Names** shows every name that appeared in the
combat you are reading, which is another way to find the exact wording a rule
needs.

### Visuals

![Settings, Visuals](images/settings-visuals.png)

Pick a theme and set the interface scale. The scale is a multiplier — raise it
if the text is too small on a large screen. The themes are shown side by side in
the [README](README.md#themes).

**Colour-blind friendly chart colours** redraws the lines and bars of every
chart in a set of colours chosen to stay apart for red-green colour blindness,
which affects about one man in twelve. The ordinary set keeps neighbouring
series apart, but a chart with six or eight things on it can put two of them
side by side that look the same; this set is spaced out across the whole eight,
mostly by using light and dark rather than hue. Each theme has its own version,
so the colours still suit a dark or a light background.

Nothing else changes colour. The green and red differences in Compare and the
little status marks stay as they are — they already tell you which is which
without the colour, by the `+` or `-` in front of the number and by what the
mark says.

### Upload

![Settings, Upload](images/settings-upload.png)

The address of the ladder server. Leave it alone unless you have been told to
change it.

### Debug

![Settings, Debug](images/settings-debug.png)

Writes a diagnostic log next to your settings. Leave it off unless you are
chasing a problem or someone has asked you for the file.

**Enable Log** starts writing the moment you press OK, and the level you pick
applies just as immediately — you do not have to start the program again, which
matters when the thing you want a log of is happening right now. Turning it off
closes the file straight away.

---

## Coming from the original STO_CombatLogAnalyzer

Your naming rules, grouping rules and every other setting can be carried over,
and the original program is left working. Which route you need depends on where
your old settings live.

**If you used an older version of this program** (anything before the rename),
there is nothing to do — your settings are picked up automatically the first
time STO-CLARE starts.

**If you used the original STO_CombatLogAnalyzer**, it keeps its settings in a
file named `STO_CombatLogAnalyzer_Settings.json`, sitting in the same folder as
the program itself. Copy it across by hand:

1. Find `STO_CombatLogAnalyzer_Settings.json` in the folder you run the original
   program from.
2. Copy it — do not move it — into the STO-CLARE settings folder:
   - Linux: `~/.config/STO-CLARE/`
   - Windows: `%APPDATA%\STO-CLARE\`
3. Rename the copy to exactly `STO-CLARE_Settings.json`.
4. Start STO-CLARE.

Everything arrives: the path to your combat log, the combat separation time,
your combat naming rules, your custom grouping and source reversal rules, the
theme and interface scale, and the ladder address. Sections that did not exist
in the original simply start at their defaults.

Because you copied rather than moved the file, your original installation is
untouched and keeps working if you want to go back to it.

Tip: if you happen to keep STO-CLARE in the same folder as the original program,
you can skip the renaming — the old file is found there and read once, then
written into the settings folder under the new name.

---

## Keyboard shortcuts

Almost everything here can be done with the mouse alone. These are the keys
that save a trip to a button — and the one thing, putting several abilities on
one chart, that has no button at all:

| Key | Where | What it does |
|-----|-------|--------------------------------------------------------|
| **Alt + O** | Anywhere, the game included | Shows or hides the overlay. It reaches outside this program's own window while it is set as a global shortcut — see below. |
| **Alt + L** | Main window | Opens or closes the Ladder window. |
| **Alt + S** | Main window | Opens Settings. |
| **Alt + G** | Main window | Opens Settings straight on your custom grouping rules. |
| **Alt + C** | Main window | Opens a comparison of the fights you ticked, or leaves it. |
| **Tab** | Main window | Opens and closes the combats panel. |
| **Esc** | Any dialog | Closes it, the same as its Cancel or Close button. |
| **Esc** | While typing in a box | Leaves the box first; your text stays. Press again to close the window. |
| **Esc** | Uploading to the ladder | Breaks the upload off — see below. |
| **Ctrl + click** | A row on the damage or healing tabs | Adds that row to the selection, or takes it out again — this is how you get several abilities onto one chart. |
| **Right-click** | A row on the damage or healing tabs | Copies the row's name, or adds that one row to the chart. |
| **Shift + drag** | A DPS, HPS or per-second chart | Picks out a stretch of the fight and shows each line's average over it. A plain click clears it. |
| **Enter** | The Ladder's player search | Runs the search, the same as pressing Search. |
| **Double-click** | A row in the combats list | Opens that fight in every tab. |

The rest of this section is the detail behind those, and the two places where a
key deliberately does nothing.

### The five keys you can change

The five Alt keys at the top of the table are yours to set. Open **Settings →
Shortcuts** and you get one row per thing: the key it answers to now, and the
buttons that change it.

![Settings, Shortcuts](images/settings-shortcuts.png)

To set one, press the button showing the current key, then press the keys you
want. That is the whole of it — there is nothing to type. If you change your
mind, press Esc and the row goes back to what it was.

| Button | What it does | When it is there |
|--------|--------------|------------------|
| **Clear** | Leaves the row on no key at all | While the row has a key |
| **Reset** | Puts the row back to the key the program came with | Once you have changed that row |

**Clear** is for a combination you want gone rather than moved. Say the game
already uses Alt + C for something you need mid-fight: clear that row and the
key belongs to the game again. A cleared row shows an empty field. Press that
field and record a key whenever you want it back, or press **Reset** for the
original.

Losing a key costs you nothing but the key. Every one of these five has a button
of its own in the toolbar or an entry inside Settings, so a cleared row never
puts anything out of reach — and the combination it used to hold is nobody's
again, free for another row to take.

Above the table sits **Reset all shortcuts**, which puts every row back at once.
It asks before it does anything, and it only touches this page.

One kind of combination is turned down, and the program says so: a key with no
Ctrl, Alt or Shift, or something exotic like a punctuation key. A bare letter is
what you type into a note or a rule, and keys that move around between keyboard
layouts cannot be held reliably. Use Ctrl, Alt or Shift together with a letter,
a number or an F-key.

Anything else is recorded, **including a combination another row already has**.
Both rows keep it, both are marked with a warning sign, and a line under the
table says which of the two the key actually runs: the one higher up the table.
The other never hears the press at all. That is useful in the middle of
rearranging keys, and it is never hidden from you — you can see both rows
holding the same thing and read which one wins.

Your changes are saved when you close Settings with **Ok**, like every other
setting. Only what you actually changed is written down, so a key you never
touched keeps working even after an update moves it.

### When a row has something wrong with it

A warning sign in a row means *this row is the one the line below is about*. The
lines gather under the table, and each names its row; the sign says the same
thing under the mouse pointer, so you do not have to look down the page.

You will see one in three cases. The first is two rows holding the same
combination, where the sign is in both of them. The second is a key the program
could not take from the rest of the computer, which is the next section. The
third is rarer: if the file the program keeps your settings in has been edited
by hand and the combination there makes no sense, the row falls back to the key
it came with and the line says so. Record a key in that row and it is fixed.

There is one more line that can appear under the table, with no sign in any row,
and it is not a fault: it says your settings hold a shortcut set by a **newer
version** of STO-CLARE than the one you are running. There is nothing here to
put that key on, so it does nothing — but it is left exactly as it is, and going
back to the newer version gets it working again. **Reset all shortcuts** is what
clears it if you would rather it were gone.

### The overlay key while you are playing

**Alt + O** is the odd one out. The other four only work while STO-CLARE is the
window you are looking at — and while you are flying, it is not. So this one is
a **global shortcut**: the key belongs to STO-CLARE wherever you press it, the
game included, and the overlay comes and goes without you leaving the fight.

That is also the cost of it. While the box is ticked, nothing else on your
computer can use that combination — if the game has something on Alt + O, the
game will no longer get it. Either pick a different combination in Settings →
Shortcuts, or untick the box.

The combination only counts while you really hold its keys down. That matters
after you leave the game with Alt + Tab: on Linux the desktop sometimes forgets
to say that Alt was let go, and without this check every "o" you then typed in
a chat window or a browser would show or hide the overlay. Now the letter on its
own does nothing, and Alt + O still works as soon as you press it again.

The tick that does it is in the Overlay row itself, beside the combination, and
is labelled **Global**. Ticked and closed with Ok, the key is yours everywhere;
that is all there is to it, and the page says nothing further.

Clear the Overlay row and the tick greys out — there is no key left to take from
the desktop. It keeps your answer rather than quietly turning itself off, so
recording a combination again brings the global key straight back.

It does speak up when the answer is no, with a sign in the Overlay row and a
line under the table:

| What it says | What it means |
|--------------|---------------|
| *Could not be taken: …* | Something else on your computer already holds that combination. Pick another one in the row above. |
| *Not available here: …* | This desktop has no way to hand the program a key from outside its own window. Everything else still works as normal. |

That is deliberate: a ticked box with nothing said means it worked, and the one
thing you could not otherwise tell is a key you asked for and did not get.

On Windows the program asks the system for the combination the ordinary way, so
whether you get it depends on nothing more than whether something else already
has it — and if something does, the line under the box says so.

Tip: on Linux the program can only take the key while the older display system
(X11, which modern Linux desktops keep around for programs that need it — a
game under Proton is one) is running. It almost always is, but if you tick the
box on a freshly started desktop with nothing else open, you may see the second
line above. Start the game, then open Settings and press **Ok** again, and the
key is taken.

### Tab

Tab opens and closes the list of fights, and does nothing else. In a form, Tab
usually walks the highlight from one button to the next; here it does not,
because nothing in this program is operated that way, and the one thing you
open and close over and over is the list of fights. While you are typing in a
box it still belongs to the box.

### Esc

Esc closes a dialog exactly as its own Cancel or Close button would. Settings,
the rule-editing window, Delete combats, the occurred-names list, Damage by
type, the Ladder, a comparison, the upload and download result windows — all of
them take it.

Two things about Esc are worth knowing, because both exist so the key is never
destructive:

**A box you are typing in gets the key first.** Press Esc while writing a rule
name and you leave the box; your text is still there. Press it again and the
window closes. Without that, the key you press to get out of a field would
throw away everything else the window held.

**The innermost thing closes first.** With a small window open over a bigger
one, Esc puts away the small one and leaves the big one where it was. Press it
again for the next one out.

Where a window is reporting work in progress, Esc means *stop the work*, not
*hide the window*:

| Window | What Esc does |
|--------|-------------------------------------------------------------|
| Uploading to the ladder | Breaks the connection part way. The ladder never receives a whole file, so nothing is stored. |
| Clearing the log, fetching a run | Nothing. There is no dialog to dismiss — only the job — and abandoning a rewrite of your log halfway is not something a key press should do. |

Tip: once the last byte of an upload has gone out and the program is only
waiting for the ladder to answer, there is nothing left to stop. Esc then just
puts the window away.

## Common situations

| If you want to…                      | Do this                                                     |
|--------------------------------------|-------------------------------------------------------------|
| See only Elite runs of one map       | Use the type, level and map menus in the combats panel.     |
| See only the runs you never died in  | Open the deaths menu in that same row and tick your handle. |
| Find out what is carrying your build | Damage Dealt, open your row, read the Damage % column.      |
| Compare two runs of the same map     | Compare Combats, tick both, read the green and red numbers. |
| Watch your DPS while playing         | Open the Overlay; add more columns with ⛭.                  |
| Label a run so you find it later     | Type into the Note field under the tabs.                    |
| Share your numbers in chat           | Copy Combat Summary, then paste in the game.                |
| Keep one fight and clear the rest    | Clear Log File, untick the one you are keeping.             |
| See one ability over time            | Select its row; the charts at the bottom follow it.         |
| Measure your DPS during a burst      | Hold Shift and drag across the DPS chart over the burst.    |
| Read your beams alone                | Untick the rows you do not want; your own figures follow.   |

## What can go wrong

| Symptom                                       | Likely cause                                                              | What to do                                                                                                 |
|-----------------------------------------------|---------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------|
| The combats list is empty                     | Combat logging is off in the game                                         | Type `/Combatlog 1` in the game chat, fight something, press Analysis of Newest Fight.                                  |
| Still empty after that                        | The path to the log is wrong                                              | Settings → General: the path must end in `combatlog.log`.                                                  |
| Only your newest fights show up               | The game split the log into several files                                 | Leave log merging switched on (Settings → General), or add `-NoAutoRotateLogs` to the game's launch options. |
| A window says **Your new fights are not being added**, or **⚠ New fights not being added** shows in the toolbar | Joining the game's hourly log files hit a problem — a full disk, or another program holding `combatlog.log` — and stopped so that nothing is counted twice | The window says what to do for that cause. See [Merging the hourly logs](#merging-the-hourly-logs). |
| The overlay shows only the word "Player"      | It has not been handed a combat yet                                       | Press Analysis of Newest Fight in the main window.                                                                      |
| The overlay sits behind the game              | X11 session, or your window manager decided otherwise                     | Use a Wayland session, or run the game in windowed mode.                                                   |
| Numbers look far too low                      | The fight is split across two entries in the list                         | Check the neighbouring entry.                                                                              |
| A combat is named wrongly                     | One of your own naming rules is matching first                            | Settings → Analysis → Combat Names; a warning mark shows which rule overlaps.                              |
| The upload produced no ladder entries         | That map and difficulty have no ladder for the period, or it is solo-only | Nothing to fix; the run is still uploaded.                                                                 |
| A player's DPS is lower than the summary says | Rows are ticked off, or the table is narrowed to a damage type            | Tick the player's own row to bring every row back, and pick **Every type** in the `☰ Type` list.           |
| The list went empty after using the deaths menu | You are browsing, several players are ticked, and no fight has all of them alive | Untick all but one. While you are browsing, the menu keeps the runs *every* ticked player came through — not any of them. |
| Alt + O does nothing while you are in the game | The box that takes it from the whole desktop is unticked, or another program holds that combination | Settings → Shortcuts. The line under the tick box says which of the two it is; if it was refused, give the overlay a different combination. |
| The overlay shows or hides while you type the letter O in another program | An older version: after Alt + Tab out of the game, Linux desktops sometimes leave Alt marked as held | Update STO-CLARE; the letter alone no longer counts. If it still happens, tick **Enable Log** in Settings → Debug and report it with the log attached. |
| A key in the game stopped working since you started STO-CLARE | The overlay's combination is one the game also uses, and STO-CLARE now takes it first | Settings → Shortcuts: pick a combination the game does not need, or untick the desktop-wide box. |
| One of the Alt keys does nothing, the others work | Its combination in the settings file cannot be read | Settings → Shortcuts: the row says so and shows what is standing in for it. Press **Reset** on that row. |

## FAQ

**Q: Does this change anything in the game?**
A: No. It only reads a file the game writes.

**Q: Do I have to keep the program open while I play?**
A: No. The game writes the log whether or not STO-CLARE is running. Open it
afterwards and press Analysis of Newest Fight. Keep it open only if you want the overlay or
live numbers.

**Q: Where are my settings kept, and what are all those files?**
A: `~/.config/STO-CLARE` on Linux, `%APPDATA%\STO-CLARE` on Windows. What you
may find in there:

| File | What it is |
|------|------------|
| `STO-CLARE_Settings.json` | Everything you set in the Settings window, plus your notes on individual fights. |
| `STO-CLARE_Rules.toml` | Your naming, grouping, exclusion and reversal rules. This is the one to copy to another machine. |
| `STO-CLARE.log` | Only written while **Enable Log** is on in Debug. Safe to delete. |
| `..._damaged.json` / `..._damaged.toml` | A file STO-CLARE could not read and put aside so that nothing of yours was lost — see *Everything is back at its default* below. |
| `..._archived.json` | Your settings exactly as they were before the rules moved into their own file. Safe to delete once you are happy. |

Only the first two matter. The program writes nothing else there.

**Q: Why does one ability show as several rows?**
A: Some abilities write more than one kind of record — a beam and its proc, or a
console and the thing it spawns. A custom grouping rule folds them into one row;
see [Settings → Analysis](#analysis).

**Q: Can I start over?**
A: Delete the settings file from the folder above. The program writes a fresh
one with its defaults on the next start.

**Q: Everything is back at its default and there is a warning in Settings.**
A: Your settings file was damaged and could not be read, so STO-CLARE started as
if it were newly installed. **Nothing of yours has been deleted.** The file has
been put aside in the same folder as
`STO-CLARE_Settings_damaged.json`, and the warning at the top of the Settings
window says where it is and what the reader objected to — open it and you can
often see the damage and copy values back out. The same happens to the rules
file, and is said on the Analysis page; a rules file you manage to repair goes
back in whole with **Import…**.

Once in a while the program cannot even move the damaged file — a folder it is
not allowed to write to, a file another program is holding open. It says so, and
then it saves nothing at all until you have moved the file yourself, so that it
cannot make matters worse.

**Q: There is a file called `STO-CLARE_Settings_archived.json` in my settings
folder. Can I delete it?**
A: Yes, once you are happy. It is your settings file exactly as it was before
the rules moved into their own file, kept so that nothing was taken out of your
config without a copy remaining. Everything in it that is still a setting is in
the current file, and the rules are in `STO-CLARE_Rules.toml`.

## Where to get more help

- Report a problem or ask a question in the
  [issue tracker](https://github.com/raman78/STO-CLARE/issues).
- Every release and what changed in it is listed in
  [CHANGELOG.md](CHANGELOG.md).
</content>
