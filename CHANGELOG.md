# Change Log

## unreleased

### Fixes
- the letter of the desktop-wide overlay shortcut, typed alone in another window after leaving the game with Alt+Tab, no longer shows or hides the overlay (Linux)

## v2.12.0

### Other Changes
- the ground Task Force Operation "Bird Cage" is now recognized automatically. Its level is not shown yet: that needs an Advanced run to compare against the Elite one

### Fixes
- with the game's hourly log files being joined into one, fights could appear in that file several times over, partly repeated, so their damage came out far too high — on Windows above all, while a fight was still going on. Each line is now joined in once. A log already affected keeps its repeated lines; a fresh one is clean
- if joining those files ever runs into a full disk or a file held open by another program, a window now says so — what is wrong, what to do about it, with a button to try again or to turn joining off — instead of new fights silently not turning up. Joining picks up again by itself once the problem is gone

## v2.11.0

### Major Changes
- a new **Activity** chart on the damage and healing tabs shows when each ability was actually doing something: one lane per charted row, with a bar for every stretch in which it hit or healed. A console, Gravity Well, Fire at Will and the pets set side by side show whether they overlapped and how regularly each came back. A **Gap** slider sets how long a pause has to be before a new bar starts. A clicked row gives a lane for each thing under it; **Total** shows the row itself as one lane instead — Fire at Will III with all its weapons together. Pointing at a bar gives that stretch and the row's Active figures, and Shift + drag marks a stretch of the fight and says how long each lane was active in it. The bars come from hits and heals, so a buff that deals no damage of its own does not appear

- **Damage Dealt** can now be read by ability as well as by weapon. **Group by → Ability ⏵ Weapon** puts each bridge officer mode on top — Fire at Will III, Overload I — with every weapon fired in that mode underneath, so what a mode was worth is one row instead of being spread across every weapon. Plain fire, consoles and pets stay where they are, and a pet's modes are kept apart from the player's own. Each order has its own ticks. Charting a mode row on the Activity chart shows when that mode was running

- a new **Active** column on the damage tabs gives how long each row was dealing damage: seconds, the share of the time the DPS is measured over, and how many separate stretches — *Fire at Will III 118 s · 62% · 4×*. It counts exactly what the Activity chart draws and follows its Gap slider, and the spreadsheet export carries it as three columns: seconds, share and number of stretches

- **Sections** on Damage Dealt splits each player's rows into Weapons, Consoles and abilities, and Pets and summons, each with its own totals and Active time — showing at a glance how much of the damage came from weapons, and how long any of them was firing. A player's own pets are told apart from the enemy ships and allies their procs jumped through. A row in the wrong section can be moved with a right click, and the program remembers it for every fight

- read by ability, **Damage Dealt** can gather every weapon shot fired in no bridge officer mode into one row, **Normal weapon fire**, beside Fire at Will, Overload and the other modes — what plain fire was worth and, on the Activity chart, how long the weapons fired without a mode

### Fixes
- Ctrl + clicking a row after clicking another one keeps the first row on the chart instead of dropping it
- a column hidden, a note typed or a Compare choice made while the Settings window was open is no longer undone when OK is pressed
- marking a stretch of a chart no longer shows "-0" as the average of a player who did nothing in it

## v2.10.0

### Major Changes
- where the program is unsure which map or level a fight was, keeping the pointer on its row in the combats list for a couple of seconds now explains why: which ship or object gave the map away, which checks for each level passed or failed — naming the ship that was killed the wrong number of times, or had too little hull — and how the ships that died voted on the level. A level that shows only a dash now says why, so a map the program does not know yet can be told apart from a run where a kill went missing. Fights recognized without doubt get no explanation, since their name already says it all

- the DPS, HPS and other per-second charts can now give the average over any part of a fight. Dragging across a chart with Shift held marks a stretch of it: the stretch is shaded and a box in the corner gives how long it is and each line's average over it — what a burst window or one phase of a fight was worth, rather than the whole fight's figure. The average comes from the hits themselves, so the smoothing slider does not move it. A plain click clears it, and an ordinary drag still moves the chart

- a shortcut can now be taken off a key entirely, not only moved to another one. Each row on **Settings → Shortcuts** has a **Clear** button that leaves it on no key, which is what to reach for when a combination is needed by the game instead — the row goes empty, the key belongs to the game again, and everything it did is still a button away. Recording a key in that row brings it back, and **Reset** returns the one the program came with. A new **Reset all shortcuts** puts the whole page back at once, after asking

- a combination another shortcut already uses is now accepted instead of turned down. Both rows keep it and both are marked, and a line under the table says which of the two the key actually runs — the one higher up the page. Refusing it used to report a clash the table could not show, and the row a key had just been pressed in looked as though nothing had happened

### Other Changes
- the pop-up with a fight's full name and times now waits until the pointer has rested on the row for a couple of seconds, instead of opening over every row the pointer crosses
- when comparing fights, the Spread figure on an opened-up row is now measured against the whole fight, the same as the rows above it. It used to be measured against the row it hangs under, so the same number meant different things depending on how deep the tree had been opened and two rows could not be held side by side. The rows the slider keeps or hides, and the order they come in, are unchanged
- a shortcut that has something wrong with it is now marked in its own row, with the explanation under the table naming the row it belongs to — a page with two warnings on it no longer leaves sentences to be matched to rows by eye
- the buttons in a shortcut row no longer slide sideways while that row is waiting for a key press, which could move Clear out from under the pointer
- the Global tick greys out while the overlay's row is empty, rather than staying on for a key that no longer exists. It remembers the choice, so recording a combination again brings the desktop-wide key straight back
- shortcuts saved by a newer version of STO-CLARE than the one running are left alone rather than being taken over, and the page says plainly that they are there and do nothing here

## v2.9.0

### Major Changes
- the overlay can be switched on and off **without leaving the game**. Its shortcut is marked **Global**, which means Alt+O belongs to STO-CLARE wherever it is pressed, so the overlay comes and goes mid-fight instead of after a trip to the taskbar. It can be switched off again, and while it is on nothing else on the desktop can use that combination — the game included — so the one to pick is a combination the game's own keybinds do not need
- five things now answer a key: the overlay (Alt+O), the Ladder window (Alt+L), Settings (Alt+S), the custom grouping rules inside Settings (Alt+G), and a comparison of the ticked fights (Alt+C)
- every one of those keys can be changed, on the new **Settings → Shortcuts** page — one row per shortcut, with the Global tick beside the overlay's. Pressing the button that shows a combination records the next keys pressed, and that is the whole of it; there is nothing to type. A combination another shortcut already answers is turned down by name rather than quietly taking it over, and only what was changed is written to the settings, so a key left alone keeps working after an update moves it. If the global key could not be taken — another program already holds it — the page says so instead of leaving a tick that does nothing

### Other Changes
- windows that stand over the work now open in the middle of the program instead of stacking towards its top-left corner: Settings, the list of names a rule matches, the damage-type summary, and the upload and download reports. They can still be dragged anywhere

## v2.8.0

### Major Changes
- damage from a pet whose name the game stopped writing is no longer filed as the player's own weapon fire. When a hangar pet is destroyed its shots keep landing for another second, and the game writes those lines with the source field simply blank — which used to read as "the player fired this", so a weapon that is not even on the ship showed up as a row of the player's own damage. Those lines now sit under the pet that fired them, worked out from what the rest of the fight says about that same weapon. The pet's row is inside the player's own, so the player's total is the same as it was — what changed is where the damage sits within it. Where several pets could have fired it, the damage goes to a row called **(Damage owner unknown)** rather than being guessed at. An effect the player applied and something else set off — Kemocite, Khitomer Shield, Mycelial Lightning — stays on the player's own rows, because those really are fired by the player
- damage that arrives with nobody named as its source is now listed under the name of what landed. An enemy torpedo already in flight when its launcher died writes a line the game leaves unsigned; those hits used to pile up in Damage Taken under a row called "unknown". The row now carries the name of the torpedo, or whatever else landed, which is the only thing such a line says about where it came from
- the damage pets do to shields is now counted as theirs. The game writes a shot as two lines — one for the shields, one for the hull — and for hangar pets it names the pet on only one of them, so half of every shot they fired was being counted as the player's. That is how a weapon that is not even on the ship could appear as a row of the player's own damage. Both halves now go to whoever fired the shot, so a pet's row finally shows its full damage. Where the log genuinely cannot say who fired — a shot with no hull line, or one that several sources arrived on at once — nothing is guessed and the figure stays where it was
- a pet's damage no longer lands in the row named after the player's own weapon. A grouping rule folds effects together, but it used to fold the shooter in with them: if a pet carried the same turret or torpedo as the player's build, its shots were counted inside the player's row for that weapon, while the shots whose names happened not to match the rule stayed under the pet — so the same pet sat in two places in the tree and neither figure was really anybody's. Pets now keep everything they fired under their own row, grouping rules still fold their effects there, and the player's row holds what the player fired. On a real Infected: The Conduit run this moved 15.7% of the outgoing damage back where it came from. A Source Reversal rule is still the way to gather one effect from every source at once
- the Name column stays on screen when a table is dragged sideways. On the damage and healing tabs and in a comparison, the tick box and the name now hold still at the left while the figures slide past them, so a table read at its far right still says what every row is of instead of being a screen of unlabelled numbers. A coloured line marks where the names end and the figures begin — on the summary too, where the table does not need holding still but the boundary is worth seeing — and it replaces the run of three faint lines that used to stand there. The Name column is also sized for the whole tree from the start, so opening a row no longer widens it and shunts every figure in the table sideways. If the window is too narrow for the widest name, the name is shortened rather than allowed to crowd out the figures, and the whole of it is on the tooltip
- a rule can now be tried against a real fight while it is being written. Press the ✏ on any rule in Settings → Analysis and it opens in a window in the middle of the screen, with the names from the selected fight listed beside its conditions — updating as the text is typed, so widening a pattern until the right names appear and no others is the whole job. Each heading counts what it looked at, so "0 of 340" says the rule catches nothing rather than leaving it unclear whether it ran at all, and any name in the list can be clicked to copy it. The old box under the ✏ opened wherever there happened to be room and shut itself the moment one of its own drop-downs was touched
- where two grouping rules catch the same effect, the more precise one now takes it — whichever of them sits higher in the list. The rule that spells out more of the name wins, an exact match beats the same words used as a fragment, and a lone `*` loses to everything. So a rule for `Phaser Wide Angle Dual Heavy Beam Bank` takes those shots even though a broader `Phaser Wide Angle` rule is listed above it. Previously the higher rule simply won, which meant dragging a row could quietly change the figures, and a rule copied from someone else worked or not depending on where it was pasted. If two rules fit an effect equally well, both rows get a ⚠, and a line under the table counts them and spells out the case of the selected rule — so it can be seen without hunting for a tooltip. When nothing clashes it says that too
- rules can be exported to a file and imported back. Every tab in Settings → Analysis has its own **Export…** and **Import…**, and the pair at the top of the page covers all four at once — both write the same kind of file, so one exported from a tab can be imported at the top and the other way round. Import adds to the rules already held and never clears them, a rule identical to one already there is skipped rather than duplicated, and a small window afterwards says how many were added and how many skipped. Nothing is saved until Ok is pressed, so Cancel undoes an import made by mistake
- the rules now live in their own file, `STO-CLARE_Rules.toml`, next to the settings. Copying that one file to another machine takes the rules with it — the log path, window size and handle stay behind. It is plain text laid out one rule to a paragraph, so it opens in any editor and reads without picking through brackets. Nothing is asked for on upgrade: the rules are moved there the first time the program starts, and the old settings file is kept beside the new one exactly as it was, so nothing is taken away

### Other Changes
- a working set of rules is published with STO-CLARE, as `STO-CLARE_Rules.toml` in the repository. It is the maintainer's own: 48 custom grouping rules that give each weapon one row instead of one per firing mode, plus damage exclusions and source reversals. Import on the Analysis page brings it in — it adds to the rules already held rather than replacing them, and most of the exclusions arrive switched off, so nothing leaves the figures without being ticked first
- rules are listed alphabetically by name, so one can be found in a long list, and **the headings order the list** — click Group Name to turn the order round, or On to bring the switched-off rules to the top. The up and down arrows are gone: the order no longer decides anything. A rule just added stays at the end until it is given a name, and the list does not reshuffle while a name is being typed
- the last two columns of the rules tables finally have headings, so the warning mark and the bin say what they are
- rules can match with wildcards, in all four match methods. `*` and `%` both mean "anything at all here" and `?` means "exactly one character", so one condition — `Starts with` `Quad*Cannons` — stands for every firing mode of a weapon instead of one condition per name. The method still only says where the text has to sit; text with no wildcard in it works exactly as before, so existing rules are unaffected
- the Group Name and Text to match boxes now fill the width of the window. A rule or condition just added by the ✚ button used to appear as a field a few characters across beside an expanse of empty window, and had to be widened by hand before it could be read. The Settings window can no longer be dragged narrower than the tables it holds
- **Tab** folds the list of fights in and out. It used to walk the highlight from one button to the next, which is not how anything here is operated; now it is the key for the one thing done over and over. While text is being typed in a field it still belongs to the field
- **Esc** stops an upload that is under way. The connection is broken part way, so the ladder never sees a whole file and stores nothing. Once the last byte has gone out and the program is only waiting for the answer, there is nothing left to stop — pressing it then just puts the window away
- **Esc** closes a dialog, the same way its Cancel or Close button does. Works in Settings, the rule-editing boxes, Delete combats, the occurred-names list, Damage by type, the Ladder window, a comparison, and the upload and download result windows. Pressing it while typing in a field leaves the field first and keeps the dialog open, so a half-written rule name is not thrown away by the key pressed to get out of it. The windows that report work in progress — clearing the log, fetching a run — do not take it, because there the only thing to stop is the work itself

### Fixes
- a damaged settings or rules file no longer costs anything. A file the program cannot read — a disk that filled up mid-write, an edit with one character wrong — used to be read as "nothing was ever set": everything came back at its default and the next Ok wrote those defaults over the file, taking the log path, the handle, the theme and the chosen columns with it. STO-CLARE now puts the file aside under a name that says so, next to where it was, and starts as if it were newly installed. Nothing is deleted and nothing is written over: the file can be opened, values copied back out of it, or repaired — and a repaired rules file goes straight back in with Import. The Settings window says which file it was, where it is now, and what the reader objected to. In the one case where the file cannot even be moved out of the way, the program leaves it completely alone and does not save at all until it has been moved by hand
- on Linux, the overlay comes back by itself after the screen has been locked. It could go while its button was still lit, and nothing but switching that button off and on brought it back — the program now notices the moment the desktop takes the overlay away and puts it back where it was, still following the same fight. If it cannot be kept on screen at all, the button switches itself off rather than going on claiming an overlay that is not there

## v2.7.0

### Major Changes
- the combats list can be narrowed to the runs a weapon or an ability was flown in. The new **Any damage** menu lists every weapon, ability, pet and proc that dealt damage in the fights on screen — the names off the Damage Dealt tab — with a tick box each, the most-flown at the top, and a search box for a log with a year of gear in it. Ticking two means both, so an evening of the Krenim beams with the wide-angle torpedo is two ticks. The **Search** box above the menus reads the same names, so typing `krenim` finds those runs without a menu being opened at all. It counts what anyone in the fight fired, and lists only what did the shooting — never what it was shot at

### Other Changes
- the combats panel can be dragged out to three quarters of the window. It used to stop at a fixed width that was generous on a laptop and a cage on a wide screen, where there is room to hold the whole of a long note and a team's players open beside the fights. The quarter left over is what keeps the tabs beside it readable, and a width set on a big screen is remembered whole — the program opened on a smaller one gives it back the next time there is room for it
- the number a ticked fight carries in a comparison leads the combats list, in front of the tick boxes, where a column of numbers is read down rather than hunted for at the end of each row. Its room is held open whether or not a comparison is being put together, so starting one no longer slides every column of the list sideways
- the note written for a fight is now part of its name. It stands at the end of the line above the tabs, after a dash and in the same lettering as the name, so every tab is read under the run's own description and not only under the map it was flown on. The field itself has moved to its own line under that name — with a **Clear** button beside the counter, there while there is something to clear

### Fixes
- a fight ticked for a comparison stays ticked while the list is narrowed. Ticking a run and then filtering or searching for the next one used to quietly drop the first — so a comparison built out of two searches ended up holding only the last fight ticked. The count at the bottom now says how many ticked fights are off screen. Clearing the log still works the other way round, on purpose: only what is on screen can be deleted
- the lines between a table's columns travel with the table when it is dragged sideways. They used to stay put on the screen while the figures slid past underneath, so the lines ended up running down the middle of the numbers instead of between them. Affects every table in the program
- with **Averages** on in a comparison, the ability rows add up to the Total again. An ability used in only some of the runs was averaged over those runs alone while the Total was averaged over all of them, so the rows came to more than the figure above them with nothing on screen saying why. Damage, DPS, hits and Damage % now count a run without an ability as nothing for it; the rates — critical, accuracy, resistance, average hit, largest hit — still count only the runs it was used in, because a run where a weapon never fired has no rate to average in. A row missing from some of the runs carries a small **2/3** beside its figure, and hovering it says what the runs without it counted as and what the row itself did in the runs it was in. The averaged chart line is drawn to the same scale, and the spreadsheet gains a column saying how many runs each row was used in

## v2.6.0

### Other Changes
- the combats list can be narrowed to the fights nobody died in. The new **Any deaths** menu lists the players in the log with a tick box each — the log's owner at the top — and leaves only the runs every ticked player came through with no deaths. A search box and **Select all** / **Unselect all** keep it manageable in a log full of pug teams
- that same menu turns round while the log is being cleared, where it finds the fights the ticked players **died** in — so thinning a log down to the runs worth keeping is one handle ticked, **Clear Log File**, **Select all**, delete. Ticking several people adds up the other way round there too: browsing keeps the runs they all came through, clearing keeps the runs any of them died in
- **Clear Log File** no longer ticks every fight but the newest. The boxes start empty, so what is ticked is what goes — **Select all** is still there for clearing a log out wholesale

### Fixes
- the magnifier in the Ladder window opens the run it sits on, which is what it has always said it does — until now it only added it to the list and left it to be found there. The combats list is brought out to receive it if it was folded away, and is filtered to the fights worth comparing it against
- a run in the Ladder window is named the way every other fight in the program is named — **[Team] [Space] [TFO] Hive Onslaught [Elite]**. Those rows still spelled it the old way, with "(Space)" sitting in the middle, so the same run changed shape the moment it joined the combats list
- the **Note** column keeps room for a whole note whether or not one has been written, so the first note written no longer shoves every column beside it sideways. The room is the same the note field under the tabs gives
- the menus above the list stay where they are. The size and deaths menus used to disappear when there was nothing for them to offer, which moved every menu beside them; they are greyed out in place now, and say why on hover
- clearing the log says what it is doing. A window reports which of the three steps it is on — reading the fights being kept, writing the file again, reading it back — and counts its way through the first of them, with **Cancel** offered while stopping still leaves the log untouched. The list of fights waits, greyed out, until the new one is in: it used to sit there showing fights that had already gone, with nothing saying anything was happening

## v2.5.0

### Major Changes
- the log's fights are a **table down the side of the window** instead of a drop-down: map, what kind of content it was, space or ground, solo or team, level, when it started, how long it ran, the DPS of the account the log belongs to, and the description written for it. Any column puts the list in order, a team fight folds out to show what every player did, and the panel widens itself to fit. A double-click on a fight reads it. It opens folded away — the **☰ Combats** button in the toolbar brings it out
- the list keeps itself current as the log grows. New fights appear as they are logged **without moving what is on screen**; "Auto Refresh", now **Always show analysis of Newest Fight**, is only about whether the window follows the newest fight
- the list knows whose DPS to show. The account is worked out from the log — one handle is in every fight in it, where even a regular team-mate is in a fraction of them — so the DPS column is the right one without being told. Where the log cannot say, it shows the best figure of each fight and says so, and **Settings ▸ General ▸ My handle** settles it
- a comparison is picked in that same list. Ticking a fight joins it to the comparison there and then, unticking takes it out — no separate list to pick from, and no button to press at the end. Each ticked fight carries a number in its own colour, the one its column and its chart line use, and a **Player** column for whose figures are being read from it
- a run fetched from the ladder is now a fight in the list like any other, in a colour that says where it came from. **The log stays open beside it**, several runs can be open at once, and each is ticked into a comparison, read and taken back out the ordinary way. The mode the program used to enter — and the button to leave it — are gone
- clearing the log is done in the list too: one button turns it into tick boxes, everything but the newest is ticked to begin with, and anything past a single fight asks first. The separate Delete Combats window is gone
- which fight is on screen — its name, the day and the times it ran between, and the description written for it — now sits in a box above the tabs, so all six tabs say what they are of

### Other Changes
- the fights can be narrowed by when they were played, from the same list, with 24 h / 7 days / 30 days to fill the window in
- a fight's name reads in the same order as the columns: where it was fought, who fought it, what kind of content, which map, at which level
- the run a comparison is of is named where it is ticked, so the line above the table counting how many runs were showing somebody else is gone — the **Player** column says it, per run
- the magnifier in the Ladder window is spent once its run is in the list, and no longer throws away a fetch already running when pressed twice
- a run fetched from the ladder is not offered for upload — it is already on the ladder, and it is somebody else's fight
- the Upload settings call the program by its name

### Fixes
- the Debug settings no longer ask for the program to be started again. Logging has taken effect at **Ok** since 2.3.0; the line above the switch still said otherwise
- the magnifier in the Ladder window opens the run on the row it sits in. A fight entered into several of the ladder's tables is shown once, and the button was reading its run from the list before that folding — so it opened a different run than the row named, or one already on screen, in which case nothing happened at all
- comparing a run from the ladder against several of the log's own no longer loses some of them. Which ones went missing depended on the order they were picked in
- the hourglass in the toolbar comes down when the program is done. It could stay up for good after a refresh nothing had asked for
- a fight left open stays open while the list refreshes underneath it, even as fights are added or deleted

## v2.4.1

### Other Changes
- the **Damage by type** window is the size of its table. Two runs of a handful of damage types no longer open in a pane wide enough for a dozen, and a dozen no longer have to be scrolled sideways in a window with room to spare beside it; opening a damage type or comparing more runs resizes it there and then. Past the size of the program's own window it stops growing and the table scrolls inside, as before

### Fixes
- the warning above a comparison is about the run everything is measured against, and names the odd runs by the numbers their columns carry. It was worked out against whichever run came first in the list, so once the reference could be moved it could report a run as "not showing" a player who is not the one being compared against — and it counted runs that had been taken out of the comparison
- the **Damage by type** window shows a column per run that is in the comparison. A run taken out of it left an empty column behind, headed with a number no run carries
- the description written for a run stays with that run in a comparison. Where the run everything is measured against was not the first one in the list, the descriptions slid one run along — the list at the top, the column headings, the chart legend and the **Damage by type** window all named a run after another run's build, so a run could be studied under the wrong name

## v2.4.0

### Major Changes
- a comparison can now be about part of a run instead of all of it. Every ability row has a tick box beside it, and the Total above is added up from the rows left ticked — so two runs can be compared on the beams alone, with the torpedo spread and the console procs set aside. Everything is worked out again from the hits, not only the DPS: the resistance, critical rate and accuracy on the Total are those of the abilities that stayed in, and the chart follows. The Total says how much of the run went into it, on screen and in a saved spreadsheet, and the button beside **Name** hides the rows left out
- the tables in the main window have tick boxes too, healing included, the way a comparison does. Unticking an ability works the player's own figures out again without it — DPS, resistance and crit rate for damage, HPS and average heal for healing — and the chart under the table follows, so "what do the beams alone look like" is a few clicks. The player's own row carries the tick that stands for all of theirs — half filled while only some are in, exactly like the Total row of a comparison — and the eye beside the Name heading hides what is unticked
- a comparison is read against a chosen run. It starts on the run with the best DPS — the natural thing to measure a set of attempts against — and the **Reference** line under the toolbar moves it to any other. The picked run leads the table, every difference beside a figure is against it, and **⚖ vs rest** measures it, so there is one answer to "compared to what" instead of two. A run keeps its own number and colour wherever it stands, so nothing on the chart or in the list changes colour when the reference moves
- a comparison can say what one run did differently from the rest. With the run picked, every row gets a figure beside its name for how much DPS it added to that run, or cost it, against what the other runs did with the same row — biggest gain first, since what is usually being looked for is what a run did better. The figures add up exactly to the difference on the Total, so it reads as an account of where the run's DPS came from rather than a ranking. Hovering one spells out the arithmetic and says how far out of line the row is against how much the other runs disagree among themselves
- a comparison can now show only what the runs did *differently*. One button hides every row the runs agree on and puts a **Spread** figure beside the rest — the largest run on that row less the smallest — with a slider for how much spread a row needs to stay, measured either as a share of the run or in plain DPS. What is left is what one run flew and the others did not, or leaned on far harder. A row missing from some of the runs says so, since "flown in two runs out of five" and "flown in all five, unevenly" are different things. A rainbow build beside a single-flavour one comes down to the handful of rows they really differ over
- the rows of a comparison can be narrowed to picked damage types — phaser, antiproton, plasma, kinetic and whatever else the runs hold — from a list beside the Name heading. Any number of them: the list stays open, the table follows each pick, and one button puts every type back. A rainbow build can then be read one flavour at a time, or two
- the damage tabs in the main window can be narrowed to picked damage types, from the same list a comparison has: every figure is then worked out for those types alone, so "how much of this run was phaser" is one pick
- a comparison can be split by damage type in a window of its own — one line per type, one column per run, saying what share of the run each came to. Each type opens up to show the beams, turrets and procs it is made of, largest first. One rainbow run beside three phaser ones is five lines instead of a hunt through the table. Damage dealt to shields is counted with the weapon that dealt it, which the game does not record on the shield hit itself

### Other Changes
- a run can be taken out of a comparison and put back from the list at the top, without going through the picker again — the quickest way to ask what the others look like without it. The runs that stay keep the number and the colour they came in with
- a column heading is clickable across the whole of it, both of its lines, rather than only the strip with the word in it. The Name column orders the rows too, A to Z and back — in the main window's tables, in the Summary tab's player list and in a comparison. Looking for an ability by name no longer means reading down a list ordered by size
- every table now says what it is ordered by, and the Hull and Shield columns order by their own figures rather than by the total beside them. The column doing the ordering is highlighted and carries an arrow for which way it runs, and clicking its heading again turns the order round — in the main window's tables, which sorted on click but never showed it, and in a comparison, where the columns could not be sorted at all. The arrow stands at the right-hand edge of its column, where the numbers under it end, so it is found in one place along the row of headings; the room for it is there from the start, so putting a table in order no longer widens a column and shifts everything to the right of it
- the list a comparison is picked from is a proper table now: the description written for a run has a column of its own instead of being tacked onto the end of the combat's name, and clicking anywhere on a row picks that run, not only the tick box
- the Summary tab opens ordered by DPS rather than by damage dealt, which is the order the damage tabs already opened in. A long fight can pile up more damage than a short one while going slower, so damage dealt put the wrong run at the top
- narrowing a comparison to one damage type now shows that type's damage, not the whole row it was part of: every figure is worked out again for the type alone, so a beam group that also procs cold reads as the proc when cold is the type asked for. The Total follows, and so does hiding the rows the runs agree on — the Total always counts what is ticked and on screen
- a run keeps one colour for as long as a comparison is open. The colours used to be handed out by size, so they swapped around whenever the numbers behind them moved — now the colour is simply which run it is, in the list at the top, in the column headings and on the chart
- **Compare selected** now carries the accent rim the program uses for the button that does something, so it is not read as one more of the tick-and-untick buttons around it
- scroll bars now look and behave the way they do in a browser: always visible instead of thinning to a sliver until the pointer comes near, thinner and quieter than before, and sitting hard against the edge of what they scroll. The one that needed finding most was the horizontal bar under a table too wide for the window — the bar nobody knew was there
- a table's scroll bars now sit at the edges of the space the table is in, the way a browser does it: the vertical one against the right-hand edge and the horizontal one along the bottom. On a wide comparison the vertical bar could not be found at all — it was pinned to the right-hand edge of the table itself, well off the screen — so a table too tall to fit could only be moved with the wheel. Column headings stay put at the top and follow the columns exactly as before when the table is dragged sideways
- the numbers in a comparison line up. A column showing a difference beside its value pushed that value left by however wide the difference happened to be, so no two runs' figures started at the same place; the differences now have a column of their own and both are aligned right, under one heading naming the run
- the lists of runs — the one a comparison is picked from and the one inside it — are striped and light up under the pointer, the way the tables do. Picking the right line out of an evening's runs of the same map no longer means counting rows
- a comparison's column headings now behave like the ones in the main window: pointing at one lights up the lines naming that run, not the metric name above them, and the run's own line fills in when it is the one ordering the rows. The line naming the run no longer has its bottom half cut off by the table below
- the coloured writing in a comparison reads clearly now. The headings naming each run and the +/- figures beside its values are set in a heavier face: in a run's own colour on the thin lettering the program writes in, they came out fainter than the plain numbers next to them, when they are the parts meant to catch the eye
- a chart no longer slides up and down under the wheel. Its height always fits what it draws, so moving it vertically only pushed the lines out of view; dragging it sideways along the time axis still works
- the damage-type list no longer opens as a banner across the window. It is as wide as the words in it
- scroll bars sit at the edge of the panel they belong to instead of against the text. In Settings they were tucked behind the last column of a rules table or beside the longest map name, with an empty stretch of window to their right; the same went for the list of runs a comparison is picked from, the list of runs inside one, and the list of combats whose notes can be deleted. In the list inside a comparison the bar could not be reached at all, because the line explaining the reference run ran past the right-hand edge and took the bar with it — that line is now cut off where the pane ends
- the settings window no longer shows a horizontal scroll bar under contents that fit. Every tab drew one for the few points the vertical bar had taken away
- tooltips sit against what they explain rather than floating a few points below it, so it is never in doubt which row or button one belongs to

### Fixes
- unticking a row in a comparison no longer closes the program. It happened whenever the run everything is measured against was not the one at the front of the table — the picked reference, or any comparison a run had been taken out of
- numbers whose decimals rounded up now read correctly. A figure like 8.972 was shown as 8.0 instead of 9.0 — about one number in twenty at a single decimal — everywhere the program prints one: the tables, the overlay, the summary pasted into chat and the spreadsheets

## v2.3.0

### Major Changes
- the ladder browser is now a window of its own, called **Ladder**, so you can read a run in the main window while the standings are up. Instead of scrolling one long list of tables, five menus narrow it down — season, map, space or ground, solo or team, and level — and each menu only offers what the others leave reachable, so no choice you can make empties the list. Picking a map settles space or ground with it. **All seasons** searches the whole ladder at once, and a player search stays put while you narrow everything else
- any run on the ladder can be opened in the main window with everything the program shows — all the tabs, the charts, the ability breakdown — from the 🔍 beside it. Your own log is not touched: a mark at the top says whose fight you are looking at, and one button puts yours back
- every fight now says whether you fought it alone: names read `[Solo] [TFO] Infected: The Conduit (Space) [Elite]` or `[Team] …`, and a menu beside the type, level and map filters keeps one kind or the other. The test is the ladder's own — one player in the log — so a run of yours and one read from the ladder say the same thing. It follows the name everywhere: the combats list, a comparison, a summary pasted into chat, a spreadsheet, the name of a saved log
- searching the ladder across maps or seasons shows each run once instead of two to four times. A fight is entered into several tables at once — the catch-all for its map, the one for its level, the solo one — and those rows are identical, so they are folded into one. The folded row can say more than any of them could: it names the map, the level and whether it was solo, none of which a single ladder row carries. Its rank is the placing in its own table, so three rows saying 1 are three firsts in three tables, and the name beside each says which
- a run from the ladder can be compared with your own fights. Press Compare Combats with one open and it is already in the comparison, with your own list narrowed to the same map and level, since that is nearly always what you want to compare against
- Compare Combats is no longer limited to three runs. Any number can be ticked, and **Select all** ticks everything the filters have left in the list, so a whole evening of Infected Space goes into one comparison. Past eight runs the chart's line colours start over, and a very wide comparison takes a moment to build — the picker says so before it is built
- a comparison can be read as one averaged column per metric instead of one column per run, which is what makes a pile of runs readable at all. Every run counts once, and a run that never used an ability is left out of that ability's average rather than counted as a zero; hovering an average says how many runs went into it, and the best and worst of them. The chart follows: one line for what the runs average out to, over the length of the longest of them — an average and not a total, so two runs of 90k DPS come out at 90k
- a comparison can be saved as a spreadsheet, ready to sort, total or chart anywhere else. The file holds the plain numbers without the coloured differences, every ability row including the ones folded away on screen, and a note of which runs it is of

### Other Changes
- when an upload cannot be used, the Upload window now says why — "Combat log is empty", or that the map and difficulty have no ladder — instead of a bare failure. A successful upload says so in the ladder's own words and offers a link straight to your run on the ladder site. An upload that cannot reach the server now gives up after a minute rather than leaving the window saying "uploading..." for good
- rotating combat logs are merged into one file on Windows as well, not only on Linux. STO starts a new log every hour on every system unless the launcher is given `-NoAutoRotateLogs`, which most players have never heard of — so half of them were being left to hunt through a folder of hourly files for no reason
- Settings → General remembers one combat log to come back to. Reading somebody else's run, or a single fight saved out of the way, means pointing the program at another file; **Remember** stores yours and **Go back to default** puts it back, with the path printed in full so it is never a mystery
- a whole combat can be saved as a spreadsheet from the main window, one sheet per tab: Summary, Damage Dealt, Damage Taken and the three healing ones, each with every player, every row of the breakdown and every metric it has — not only the columns that fit on screen
- the main window's tables have a **Columns** menu of their own, at the end of the tab row: hide the metrics you never read, and the button says how many are hidden so a missing column is never a mystery. It carries the theme's own accent colour, so it does not read as a seventh tab. The two damage tabs share their choice and the three healing tabs share theirs, and it is remembered between runs
- **Copy Combat Summary** puts the note you wrote for the run after its name, so a summary pasted into the game chat says which build it was. It can be switched off next to the other elements in the ⛭ menu
- the summary reads more clearly in chat: it now goes `[PlayerName: DPS|Dmg] / @you: 436k|41.5M / @teammate: 210k|20.1M`, with the key in brackets and a colon after each name, instead of a bare `Name DPS` in front of entries that used a space
- the ⛭ next to **Copy Combat Summary** — and the ✏ in the naming rules — work as switches now: they stay lit while their little window is up, and pressing them again puts it away. Before, the only way to close one was to click somewhere else entirely
- pointing at a button no longer nudges it and everything next to it sideways. The tab strips, the chart pickers and the toolbar toggles are now ordinary buttons that light up when picked, and they keep their size whatever the mouse is doing
- the compare picker can be narrowed to when the runs were played, down to the minute, with buttons for the last 24 hours, 7 days and 30 days. Clicking into an empty field fills it with the oldest or newest run in the list, ready to edit
- the list of runs above a comparison scrolls inside itself once there are more than six of them, instead of pushing the table and the chart off the bottom of the window — where nothing could scroll to them
- **Compare selected** moved to a line of its own, below the buttons that only tick and untick
- a ticked run no longer vanishes from the compare list when the filters stop matching it — narrowing the level to Elite used to hide an Advanced run that was still going into the comparison, with no way to see or untick it. It now stays on screen with a warning mark beside it

### Fixes
- turning on **Enable Log** under Settings → Debug starts writing the log the moment you press OK, and the level you pick applies just as immediately. It used to wait for the program to be started again — by which time whatever you wanted a log of had been and gone. Turning it off closes the file straight away too
- opening and closing the overlay's column list no longer makes the overlay jump. With the overlay near the bottom of the screen, where the list has to open upwards, closing it flashed the whole overlay — list and all — a step down the screen, and opening it could flash the list below the overlay for a moment first. It now opens and closes in one clean step, with the figures and the two icons staying exactly where they were, however fast you click it

## v2.2.0

### Other Changes
- when comparing runs, the note you wrote for a run now follows it through the whole comparison: it labels the run's line on the chart and sits under its column heading in the table, so you read "Cheops build" against "FAW build" instead of "#1" against "#2"
- a run's number and note in a comparison are printed in the colour of that run's line on the chart — in the list at the top and in every column heading — so a column and a line can be paired up at a glance
- **Settings → Visuals** has a **Colour-blind friendly chart colours** switch. Charts then draw their lines and bars in a set of colours chosen to stay apart for red-green colour blindness, which the ordinary set only manages between neighbouring series — on a chart with six or eight things drawn at once, two of them could look the same. Each theme keeps its own version, so the colours still suit a dark or a light background. Nothing else changes colour: the +/- differences in Compare and the status marks already say which is which in words and signs


### Fixes
- the overlay keeps following the fight while you have Compare Combats open. It used to stop dead the moment you opened a comparison and only pick up again after you closed it, so the figures on screen were whatever they had been minutes earlier

## v2.1.1

### Fixes
- the Overlay button switches the overlay off again. Since 2.1.0 it came straight back the instant it was closed, so the button looked like it did nothing

## v2.1.0

### Major Changes
- there is now a manual: a walk through every part of the program with pictures — reading a run, comparing two of them, the overlay, the ladder and every setting — linked from the readme
- the program has been given a coat of paint: rounded buttons and fields, a lit edge that firms up as you point at something, and shadows under the settings and popup windows. The colours are the ones you already know — every theme keeps its own — and fields still stand out from the page behind them as clearly as before
- two new themes to pick from under Settings → Visuals: **Nebula**, deep space blue with a cyan highlight, and **Frost Light**, a cool daylight look. The readme shows all five side by side
- the overlay carries its own buttons on every system now, not just on Linux: the column picker and the move handle sit on the overlay itself instead of in the main window, and you can still click straight through the rest of it at the game behind
- the overlay can be made see-through, so it stops covering a chunk of the game. Settings → Visuals has an **Overlay Opacity** slider; the figures stay solid however faint you make the background, so your DPS is still readable at a glance. It turns out the overlay was never actually see-through before: it asked to be, but the setting was being thrown away before it reached the screen

### Other Changes
- the readme now spells out how to bring your settings over from the original Combat Log Analyzer, step by step. Your naming rules, grouping rules, log path and the rest all come across, and your old installation is left working
- the icon shows up where the desktop puts it too: in the window's own frame, in the task switcher and on the taskbar. On a Wayland desktop it was a generic "unknown application" mark, because the entry the desktop keeps for the program was filed under a different name than the one the window gives — the two agree now
- the lettering on the icon is black, and the mark itself is no longer partly see-through — against a dark desktop it used to take on the colour behind it instead of standing on its own tile

## v2.0.1

### Other Changes
- the icon has a new look: the mark is now made of glass, lit from above, on a deep blue tile, with CLA written across the whole width so it can be read at a glance instead of squinting at a small caption

## v2.0.0

### Major Changes
- the program is now called **STO-CLARE** — Combat Log Analyzer ReMastered. It reads the same logs and does everything it did before; what changes is the name it goes by, the icon it shows and the fact that it is developed on its own from here on. It began as a fork of AnotherNathan's Combat Log Analyzer, which is said plainly in the readme and in both licence files, and that credit is not going anywhere
- your settings come with you. The first time the renamed program starts it copies everything it used to keep — the log path, your naming and grouping rules, window size, the lot — into its own folder. The old installation is left exactly as it was, so it still runs if you want to go back to it
- the program has an icon of its own: a black Starfleet delta on a deep blue field, over a red CLA nameplate. It replaces the one inherited from the original tool, in the window, on the taskbar, in the applications menu and in the Windows installer
- the menu entry, the taskbar name and the update command now read STO-CLARE. On Linux the entry left behind by the old name is cleared away once it no longer points at a program that is there; on Windows the setup replaces the old installation in place and removes the old shortcut. Updating from inside the program is `sto-clare --upgrade`

### Other Changes
- charts draw their series in a fixed set of eight colours, picked so that neighbouring ones stay apart for colour-blind readers as well, instead of colours worked out on the spot. Each theme has its own version of them, so the lines keep their bite on a light background as well as on a dark one
- the Light theme now colours the rest of what the program paints, not only its windows: the green and red differences in Compare, the warning marks in the settings and the little status symbols were all tuned for a dark background and washed out on a light one
- pointing at a bar in the Summary chart shows the same framed box the other charts show, which turns over at the edge of the window instead of being cut off. The old label always grew upwards from the bar, so on the topmost bar it crossed the top of the chart and half of it was lost
- charts no longer slide left and right when the numbers beside them change size. Room is kept for a figure up to a million, so switching a healing chart between Hull and Shield — an order of magnitude apart — leaves the graph where it was
- the smoothing slider now stops where smoothing still tells you something about the fight: a sixteenth of its length, never less than the 6 seconds it offered before and never more than 60. A long TFO can therefore be smoothed across whole phases from the slider, while on a one-minute patrol a setting that would flatten the whole line into its own edges is out of reach
- the Hull and Shield switches above the healing charts are buttons that stay lit while on, matching the chart and tab switches around them, instead of check boxes

### Fixes
- the DPS, HPS and per-second hit charts now draw at their true height. The smoothing setting used to pull the whole line down as well as smooth it — a little at the default, several percent at the widest the slider offers, and by more than half at the widest value the box accepts — so the chart disagreed with the DPS in the table
- a player keeps one colour and one place in the legend across every chart of a tab. The bar charts sorted them by size while the line charts left them in whatever order the analysis happened to produce, so the same person could be blue on one chart and red on the next
- the two damage charts in Summary no longer call their value "DPS" when it is a damage total. They say Damage Dealt and Damage Taken
- the healing charts follow the Hull and Shield switches when a row is picked in the table. A chart drawn for a selection always started with both halves added together, whatever the switches said, until something else was touched
- taking a series off a per-second chart lets it shrink back. The chart kept room for the line that was removed
- expanding a row now orders its parts on the chart by their own size. Every part carried the total of the row above it instead, so their order was arbitrary

## v1.8.1

### Major Changes
- every combat can carry a short note of your own, up to 50 characters, written in the Summary tab under the combat's name. The note then follows the combat everywhere it is listed — the combats dropdown in the main window, the pick list in Compare Combats and the legend above the comparison table — so four runs of the same map on the same evening stop looking alike. The search box in Compare finds combats by their note too. Notes are remembered between sessions. A note stays with the fight it was written for unless you change how long a pause splits one combat from the next, which re-cuts the log into different combats

### Fixes
- the combats list in the main window is wider, so a combat's name, date and note fit on one line without the entry being cut short
- the list in Compare Combats now starts with the newest combat, like the dropdown in the main window does. It used to start with the oldest, so the runs just played sat at the very bottom of the whole log
- Compare Combats now shows the runs you have just played. The list was the one read when the program last refreshed, and while comparing there is no Refresh button to be found, so combats finished in the meantime were missing. It is now re-read when the view opens and when you go back to picking combats. Combats added this way also arrive with their map, environment and level, so they are no longer dropped by an active filter

### Other Changes
- the healing tabs now start with Self Healing, followed by Healing Ally and Healing Received
- the totals of a split value are now printed in a genuinely bold typeface, heading included. They were only a slightly brighter shade before, which next to the Hull and Shield numbers was easy to miss
- Self Healing no longer offers a "Group by" choice. There is nobody else involved in a heal you did to yourself, so both settings listed the same abilities in the same order, and the only thing the switch could move was the odd heal that came through a pet or a hologram. The tab now always lists abilities, with that pet or hologram underneath the one it carried
- scroll bars no longer cover the table when the pointer comes near them. They used to grow over the content, so the left-right bar hid the bottom row of the table above it; now they have a lane of their own just outside it

## v1.8.0

### Major Changes
- the Compare view can break down each DPS difference into where it came from: the share that came from firing more often and the share that came from each hit landing harder. The two always add up to the whole difference, so a build that trades rate for hit size — or the other way round — stops looking like it changed nothing. Switched on in the Columns menu, alongside the other columns. Hovering either share shows both and their sum, because when the two point opposite ways each on its own can be far larger than the difference they add up to
- healing is now split into three tabs that no longer overlap: Healing Ally (what you healed on others), Healing Received (what others healed on you) and Self Healing (what you healed on yourself, including your own trait and gear procs). Anything you healed on yourself used to be counted in both of the old healing tabs at once, which on a typical run meant a single shield proc accounted for almost all of the healing shown in both — hiding what your team actually did for you and what you did for them

### Fixes
- the combats dropdown shows about fifteen entries again instead of three. Combat names grew when the map's environment and level were added to them, so they wrapped onto two or three lines each inside a list that was too narrow, and only a few of those blocks fitted
- comparing combats now opens on the same player in each of them. Each combat used to be opened on its own highest-DPS player, and in a team that is rarely the same person, so the differences compared one player against another instead of one player's runs — which read as random. Changing the player on the reference combat moves the others to the same player too. If a combat did not include that player it keeps its own top one, and a warning above the table says the numbers are from different people
- charts now cover the whole fight. Every line used to start at its own first event and stop at its last, so a healing chart began only at the first heal and several lines on one chart did not line up; bars were also offset by a fraction of a slice and preceded by a run of empty ones
- attacks on an enemy's shields are no longer counted as healing. Some abilities — `Chain Conduit Capacitor` and plain beam arrays among them — write their shield hit in a form the game also uses for shield repairs, so they showed up as if you had been healing the enemies you were shooting. On a typical run over half of what the healing tab listed as done to others was really damage
- the Resistance % column and chart now show what they claim to: the target's hull resistance. They used to mix in the damage dealt to the target's shields, which is stopped by a different stat entirely (shield hardness), so the figure came out far too favourable — on a typical run it read -36% where the real value was around -56%. Shield drains are left out as well, since those are resisted by yet another stat
- the Upload button now always says what happened: it used to do nothing at all, without any message, when the combat could not be read back from the log file, and an upload that produced no ladder entries showed an empty window
- uploads are now written to the log file (when logging is enabled in the settings), including the reason the server gave for rejecting one

### Other Changes
- hovering a damage or healing value no longer pops up a box repeating its hull and shield halves while those have columns of their own — the box covered the numbers next to it. Turn the columns off and the hover box comes back, since it is then the only way to see the split
- the healing tabs group correctly when a heal came through a pet or a console: picking "Ability first" used to put the pet on top instead, so a team mate healed by your hangar pet appeared under the pet's name rather than the ability's
- Self Healing no longer repeats your own name as a level of the tree — there is nobody else involved, so the abilities sit directly under you, and the switch above the table offers "Source" (the console, trait or proc it came from) instead of "Person"
- the healing charts have Hull and Shield switches above them, both on by default, so healing can be looked at as one total or split into what restored hull and what restored shields
- the "Healing Done" tab is now called "Healing Ally", which says what it holds without having to read the tooltip
- the outgoing damage table has a Drain column: damage that strips shields directly rather than through an attack, which no stat that applies to the rest mitigates
- the Compare table is easier to read across: a rule separates each metric's group of columns, the combat numbers are written "#1 (ref)", "#2" and so on to match the legend above, and every header explains what its column holds. A line above the table says what the small coloured number beside each value is
- the Compare view now filters exactly like the main window: the same three pickers for type, level and map, narrowing each other the same way, with the search box above them. The level is a dropdown there too rather than a row of buttons, and it offers Normal and Unknown as well. The map filter uses the combat's own name instead of picking it back out of the displayed label, so a naming rule whose name contains brackets is no longer cut in half
- the total of a split metric is now bold, so it stands out from the Hull and Shield columns beside it
- the hull and shield halves of a value now have their own columns instead of only showing when you hover: damage, hits, healing and heal ticks all show how much went into hull and how much into shields, for every ability. It can be turned off again under Settings → General
- the healing tabs can now be grouped either way round, with a switch above the table: by person first (who healed you, then with what) or by ability first (what was used, then on whom)
- the damage tabs are now called "Damage Dealt" and "Damage Taken" instead of "Outgoing" and "Incoming", and the summary uses the same wording
- new installs now split combats on a 60 second gap instead of 90, matching the value the OSCR server uses when it reads an uploaded log (existing settings are left alone)
- ground Task Force Operations now show their difficulty too, including Normal — previously only space maps did
- rules can now be duplicated with the 🗐 button next to the bin, in both the rule lists and their conditions — the copy appears right below the original and is selected, ready to be renamed
- the list of auto-detected maps grows with the window as well, sharing the height with the naming rules above it: each may take up to half, and whichever needs less gives the rest to the other
- the rule tables in the Analysis settings now grow with the window: making it taller shows more rules instead of leaving empty space below them
- the Analysis settings are now split into sub-tabs (Combat Names, Source Reversal, Custom Grouping, Damage Exclusion) instead of four sections stacked one under another, so each rule table gets the window's full height and shows about twice as many rows
- combats now show whether the map is a space or a ground map, in parentheses after the name (e.g. "[TFO] Into the Hive (Ground)")
- the Task Force Operations "Into the Hive", "Undine Assault" and "Undine Infiltration" are now recognized automatically
- combats in which nobody dealt any damage are no longer listed — standing around on a social map writes fall damage and self-buffs, and each burst of those used to show up as its own empty combat
- the Task Force Operations "Pahvo Dissension", "Khitomer in Stasis", "Battle of Korfez", "Peril Over Pahvo", "Brotherhood of the Sword", "Breach", "Iuppiter Iratus" and "Devil's Heart" are now recognized automatically
- "Peril Over Pahvo" is no longer reported as the patrol "Rescue and Search" — both send the same Mokai ships, so each is now recognized by its own mission objects instead, the last one always shown as Elite since that is the only level it offers
- "Battle at the Binary Stars" now shows its level (Normal, the only one it offers), and its name is spelled the way the wiki does

## v1.7.0

### Major Changes
- the Advanced / Elite level is now worked out from how tough the enemy ships actually were, using one measure that applies to every space map — so the level shows up on far more maps, including ones whose numbers were never collected individually. Normal is recognized as well, though that part is still experimental

### Other Changes
- more maps are recognized automatically: the patrol "The Ninth Rule", the Task Force Operations "Tzenkethi Front" and "Defense of Starbase One", and all five Red Alert events (Borg, Tholian, Tzenkethi, Elachi, Na'kuhl)
- "The Ninth Rule" is recognized whichever enemy faction it rolls, even when a single run mixes two of them
- Red Alerts and "Defense of Starbase One" always show as Normal, since that is the only level they offer
- the overlay now remembers whether it was open, and reopens itself on the next start

### Fixes
- Red Alert: Tholian is no longer reported as Azure Nebula Rescue, and the other Red Alerts no longer mix with the regular maps that field the same enemy ships
- maps recognized by a friendly or mission ship are no longer missed when that ship happens to take no damage during the fight — such combats used to show up as plain "Combat"
- applying settings is much faster when nothing about the analysis changed: the combat log is no longer re-read from scratch, which used to stall the program after moving the overlay
- the ⚠ mark that flags a naming rule overlapping an auto-detected map now also appears when the rule's name carries an extra annotation instead of exactly matching the map name

## v1.6.1
### Fixes
- on Linux the overlay works again outside of a Wayland session: under X11 the Overlay button used to do nothing at all, and now opens the overlay window as it does on Windows (over a full-screen game it still depends on your window manager — a Wayland session remains the reliable one)
- the remembered window size no longer shrinks a little on every start when the UI scale is set to anything other than 100%
- resizing the main window while the Settings window is open no longer makes the log be analyzed again for no reason

### Other Changes
- the window size is remembered in a new place in the settings, so the first start after this update opens the window at its default size once and remembers it again from then on

## v1.6.0

### Major Changes
- added a Compare Combats view: several combats (across all logs in a folder) can be selected and compared side by side, with each part of the damage breakdown lined up group by group and shown as green/red +/- deltas against the first combat; the compared columns are configurable and remembered, and any ability branch can be charted across the compared combats
- combats now show their map and difficulty automatically, worked out from what actually happened in the fight rather than the name: a combat with no matching name rule shows the detected map — tagged [TFO] or [Patrol] — with its Advanced / Elite level in brackets (e.g. "[TFO] Hive Onslaught [Elite]") instead of just "Combat", and the level is added on top of combats a name rule already names. A wide set of Task Force Operations and patrols is recognized, including ones whose enemy faction is randomized and fights that split into pieces. Name rules still decide the base name (they no longer need to add the level themselves), and the settings list the auto-detected maps and flag any name rule that overlaps one

### Other Changes
- the Compare Combats difficulty filter (Advanced / Elite) and the difficulty shown on each combat now come from what actually happened in the fight rather than the combat's name
- a detection rules file placed next to the settings can refresh or tweak how maps and difficulties are recognized, without waiting for a new build

### Fixes
- the Settings window can now be made as tall as wanted (it was capped before), stays within the screen even when a section is expanded, and remembers its size between sessions
- fixed the average non-critical hit damage showing a wrong value on some runs (abilities that scored criticals on shields were miscounted)

## v1.5.3
### Other Changes
- the overlay now shares the main window's graphics device instead of creating a second one, so it uses a little less memory

### Fixes
- opening "Clear Log File" no longer jumps the main view to the newest combat — the combat you were looking at stays open while the delete list refreshes

## v1.5.2
### Other Changes
- opening "Clear Log File" now refreshes the combats list automatically, so it always shows every combat currently in the log

### Fixes
- the combats list now shows the latest combat after pressing "Refresh Now" or reloading a log, even while the overlay is running (previously it could stay stuck on an earlier combat)

## v1.5.1
### Major Changes
- the "Clear Log File" button now opens a list of every combat with checkboxes, so you can pick exactly which combats to delete (with select all / none, and everything but the newest selected by default)

### Other Changes
- the combats list now shows about 15 combats at once and scrolls when there are more
- the combats list loads automatically when the app starts, without pressing "Refresh Now"
- the overlay shows the latest combat immediately when you open it
- on Linux, the live view keeps updating during play even when reading the merged combat log

### Fixes
- with auto refresh on, the view no longer refreshes when nothing changed, so an expanded damage breakdown stays open while you browse
- the oldest combat in a log can now be saved and deleted (previously it could not be read back)

## v1.5.0
### Major Changes
- the overlay now stays on top of the game on Linux, even during full-screen play
- on Linux, combat logs that get split into many files are now automatically merged into a single combat log, so all of your combats show up together (originals are only removed after the merged log is verified byte-for-byte, so nothing is lost)
- decreased the decimal count of most numbers to reduce used space (can be changed to be like before in the settings)

### Other Changes
- the overlay's move and column-picker controls now live on the overlay itself
- the overlay remembers where you left it and matches the look of the main window
- the main window now remembers its size and whether it was maximized, resizes more smoothly, and has a larger minimum size
- the "Browse" button now opens in the folder you last picked a combat log from

### Fixes
- fixed auto refresh stopping to work when changing the logs path

## v1.4.0
### Major Changes
- added "total crit damage", "total non-crit damage", "average crit hit" and "average non-crit hit" damage metrics
- added new diagrams:
  - Hits per Second
  - Hits count
  - Heals per Second
  - Heals count
  
### Other Changes
- added TFO detection rules to default settings
  - Belly of the Beast
  - Kobayashi Maru
  - Devil's Heart
  - Royal Flush
  - Guillotine

### Fixes
- fixed "Pull Together, Fall Apart" not showing up (and any other powers, that show up the same way in the log)
- fixed a rare bug where a log entry was dropped (only observed on Linux)
- fixed CLAs debug log level not being respected

## v1.3.0
### Major Changes
- the ability to upload runs to the OSCR-Server and display them
- the overlay can now be used independent of the auto refresh setting

### Other Changes
- the auto refresh setting can now be set down to 0.1s via the settings slider (this was possible previously but only by editing the value directly)

### Fixes
- fixed that Overlay would not update if the main window was minimized
- fixed damage resistance summary copy not being labeled correctly

## v1.2.1
### Fixes
- fixed Overlay size being incorrect when the monitor scale is any value other than 100% (windows setting)

## v1.2.0
### Major Changes
- added an overlay to the tool
  - can be configured what numbers are displayed
  - can be freely moved with the mouse or docked in the current location (mouse clicks will go through the window)
- added damage out exclusion rules to the settings
  - this can be useful for ignoring things that may cause the combat time to be extended such as warp core explosions from pets
  - or it can be used to remove things from the log that wish to not be included in your DPS numbers
- in the details analysis tabs, you can now freely select multiple rows to be displayed in the diagrams, by holding the CTRL key while selecting table rows

### Fixes
- max one hit tooltips on the damage out table shows the damage source instead of the target
- combat duration % in the summary table show the actual % instead of the duration in time
- fixed damage resistance chart displaying no negative numbers on the y axis
- fixed crash when toggling auto refresh without having a valid log file path

### Other Changes
- file dialogs are now modal
- added the ability to enable/disable auto refresh without opening the settings window
- added more TFO combat names to the default settings
  - Battle of Wolf 359
  - Vault: Ensnared
- added the ability to drag on drop log files into the parser
- added the ability to clear the log without opening the settings window 

### Internal Changes
- updated eframe + egui

## v1.1.0
### Major Changes
- added the kill counts to damage tables
  - by hovering on the a kills table cell a detailed list is displayed, that shows what was killed or what caused the death
- the summary table now also contains separate player and NPC kill counts
- the damage out table can now be expanded one level more to display, to what target damage was dealt
- added more combat names to the default settings
  - Best Served Cold
  - Battle of the Binary Stars
  - Red Alert: Tholian
  - Battle of Korfez

### Other Changes
- added the ability to move rules up and down in the analysis tab of the settings
- the tool version is now displayed in the window title
- fixed a bug that caused the last bar of a bar chart part to be dropped entirely
- a line a DPS graph now has at least the length of 1 second so that it is clearly visible

### Internal Changes
- updated eframe + egui
- added value and name managers to reduce memory usage slightly

## v1.0.0
### Major Changes
- added incoming and outgoing healing tabs with some diagrams

### Other Changes
- fixed a bug that prevented table columns from shrinking in order to fit its content
- added more TFO names to the default settings
- added more clarifications on what the numbers for certain columns mean
- the rows in the summary table are now also selectable for better visualization
- fixed a bug that caused the damage numbers in the diagrams to be doubled when something is selected in the table
- added hits per second numbers
- added hit percentage numbers
- added misses and accuracy numbers
- added damage type infos
- improved status indication
  - it now shows if there was an error when trying to parse the log
  - when hover over the status icon the log file size is displayed
- added the ability to detect additional infos of a combat such as its difficulty (ISE detection has been added as well)
- changed the terminology for "Sub-Source" to "Indirect Source"
- added a little helper window to display all occurred names of a combat to simplify the creation of combat name rules
- removed plasma storm and distributed targeting again from the default settings as these are by far not the only ones with this hull and shield damage split issue
- fixed an issue where for hull ticks, the number for all ticks was displayed
- added an icon to the app
- various small improvements here and there
- disabled log creation in the default settings

### Major Changes
- added the ability to copy a combat summary to the clipboard
- added the ability to save combats
- added damage resistance metrics and a chart

## v0.3.0
### Major Changes
- added the ability to copy a combat summary to the clipboard
- added the ability to save combats
- added damage resistance metrics and a chart

### Other Changes
- added the ability to select the entire row in the damage tables instead of only the entry name
- fixed a bug that would cause the DPS graph to have incorrect spikes at the beginning of a line
- added base damage and DPS metrics
- fixed not being able to parse logs with non player characters (e.g. Boffs)
- tweaked light dark theme
- fixed a crash when entering 0 into the time slice text edit of a chart
- added distributed targeting and plasma storm to default sub source reversal rules
  - these are really weird since shield and hull damage are reported entirely separately in the log, in order to combat their weirdness they were added to the default settings
- added some more TFO names to the default settings
- renamed the settings file to STO_CombatLogAnalyzer_Settings.json to make it more clear that this file belongs to the parser
- integrated the default settings into the exe for people who copy around only the exe, so that they do not loose the default TFO name detection
- some small tweaks to UI here and there

### Internal Changes
- updated eframe + egui
- switched all tables to custom table and removed egui_extras
  - this fixes any sizing bugs that were present in egui_extras
  - and this allows now for supporting the selection of table rows
- cargo update

## v0.2.1 (29.01.2023)
### Fixes
- fixed some abilities (e.g. concentrate firepower) not being counted as outgoing damage

## v0.2.0 (28.01.2023)
### Major changes
- added a new Theme (Light Dark)
- added Summary tab
- added DPS, Damage and Summary diagrams

### Other Changes
- do not count direct self damage (e.g. from fly her apart) as output damage
- added average shield and hull hit metrics via tooltip
- restrict minimum window size

### Fixes
- fixed some incoming damage sources (e.g. CF or some DOTs) not being counted


## v0.1.0 (05.01.2023)
First work in progress release.

Contains basic damage in and out tables.
