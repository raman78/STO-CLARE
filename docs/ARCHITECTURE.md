# Architecture

How the program is put together: what runs on which thread, how a line of the
combat log becomes a number in a table, and where each concern lives.

This is the entry point for the technical docs; `docs/README.md` indexes them. It stays at the level of
modules and data flow; each subsystem with real depth has its own document,
linked from the relevant section.

## Purpose

`STO-CLARE` reads the combat log Star Trek Online writes, splits it
into fights, and reports what happened in each — damage, healing, hits, kills,
per-ability breakdowns, charts, a live overlay, and upload to the OSCR ladder.
It is a native desktop application; there is no server component of its own.

Entry point: `src/main.rs` → `eframe::run_native` → `app::App`.

## Layout

| module           | responsibility                                                       | depends on           |
|------------------|----------------------------------------------------------------------|----------------------|
| `analyzer`       | reads the log, builds `Combat`s and their metric trees               | nothing in the app   |
| `app`            | windows, tables, charts, settings, overlay, the analysis thread      | `analyzer`, `upload` |
| `upload`         | packaging and sending a combat to the OSCR ladder                    | `analyzer`           |
| `custom_widgets` | table, splitter, sliders — egui widgets the app needs and egui lacks | egui only            |
| `helpers`        | number formatting, small shared utilities                            | nothing              |

`analyzer` knows nothing about egui and never reads settings the UI owns; the
dependency runs one way only.

## Threads

```
  main thread (egui)                    analysis thread
  ──────────────────                    ───────────────
  App::update  ──── Instruction ──────►  AnalysisContext::run
      │            (crossbeam)                  │
      │                                    Analyzer::update
      │                                         │
      │  ◄──────── AnalysisInfo ─────────  Arc<Combat>
      │            (crossbeam)
      ▼
  MainTabs / CompareView / Overlay
```

`app::analysis_handling` owns the split. The UI never parses anything: it sends
an `Instruction` (refresh, fetch a combat, delete combats, change settings) and
receives an `AnalysisInfo`. Combats cross the boundary as `Arc<Combat>`, so
handing the same fight to the main window, the compare view and the overlay
costs a refcount.

Several handlers can subscribe (`AnalysisHandler::get_handler`), and each says
what it wants of a live refresh:

| flag on `HandlerContext` | what arrives on a log change | who sets it |
|--------------------------|------------------------------|-------------|
| `auto_refresh`           | `AnalysisInfo::Refreshed` — the list **and** the newest combat, which moves the view onto it | the overlay always; the main window while "Auto Refresh" is on |
| `list_refresh`           | `AnalysisInfo::CombatsListRefreshed` — the list alone | the main window, always (`App::new`) |

The watcher runs while either is set, which is why the combats list is current
whatever the setting says: that setting is about the *view* following the log,
not the list. A handler that wants both gets one message, the whole one.

Parsing is incremental — `Analyzer::update` resumes where the last call stopped,
so a live refresh only reads what the log has grown by. `Instruction::ReadOneLog`
is the exception and reads a whole file: it builds a second `Analyzer` for a log
of its own, returns the fight in it as `AnalysisInfo::OneLog`, and throws the
analyzer away. The one holding the reader's log is untouched — that is the whole
point of it (see *Runs from the ladder* below).

## From a log line to a number

```
combatlog.log
     │  Parser::parse_next            src/analyzer/parser.rs
     ▼
  Record { time, owner, source, target, ability, type, flags, value }
     │  Analyzer::process_next_record src/analyzer/mod.rs
     ├─ starts a new Combat when the gap exceeds the separation time
     ├─ interns every name                     (NameManager)
     ├─ accumulates per-NPC facts for detection (detection::CritterMeta)
     ▼
  Player::add_out_value / add_in_value
     │  routes to one of the trees, building a grouping path
     ▼
  DamageGroup / HealPool          src/analyzer/{groups,damage,heal}.rs
     │  leaves hold the raw hits/ticks, branches aggregate
     ▼
  Combat::update  → metrics, percentages, map and difficulty
     ▼
  Arc<Combat> ──► tables (MetricsTable) and charts (diagrams)
```

Key decisions along that path:

- **Names are interned.** `NameManager` maps every name to a `NameHandle`, so
  the trees compare and hash integers. Handles are only resolved to strings when
  the UI builds a row.
- **Raw values live once.** `ValuesManager` keeps a flat `Vec` of hits/ticks;
  a branch node refers to a range of it, a leaf owns its own. Charts slice that
  buffer instead of copying trees.
- **Metrics are recomputed, not incremented in place.** `Combat::update` runs
  after a batch of records and rebuilds the aggregates, which keeps an
  incremental refresh consistent with a cold read of the same log.

## The four analysis trees

Each `Player` carries damage dealt, damage taken, and three healing pools. The
healing split, and why it is three rather than two, is in
`docs/HEALING_MODEL.md`. What the log's numeric fields mean, and the one line
kind that needs look-ahead to classify, is in `docs/COMBATLOG_FORMAT.md`.

A tree node is a `DamageGroup` or `HealGroup`: a name, a metrics block, and its
children. The path a record takes into the tree is built by
`Player::build_grouping_path` from the record plus the user's grouping rules,
which is where Custom Group Rules and Source Reversal rules take effect.

A path is read **back to front**: its last segment is the level directly under
the player and its first is the leaf. `Player::add_out_value` inserts the target
at the front, which is why the deepest row of a damage tree is who was hit.

**Outgoing damage is filed twice**, into `damage_out` and
`damage_out_by_ability`, the way each heal pool holds two orders
(`docs/HEALING_MODEL.md`). The second path is the first one with the ability
split: the log writes a weapon fired in a mode as `Weapon - Mode`, and
`Player::ability_first_path` replaces the ability segment — and the custom
group over it, when one was folded in — with `Group(mode)` above
`Value(weapon)`, the weapon being the custom group's name where a rule took the
record and the part of the name before the mode otherwise. `AbilitySlot`, which
`build_grouping_path` now returns beside the path, says where the ability sits
and whether a group was folded over it, so nothing has to re-run the rules or
guess from the path's length. A pet stays above its modes; a name with no mode,
and a record a Source Reversal rule turned round, take the same path in both
trees. Both trees go through `recalculate_metrics` and the percentage pass with
the same totals, so every aggregate agrees between them.

The cost is measured: on a 181 MB log (61 combats) the second tree takes the
analyzer's peak memory from 113 MB to 195 MB, and the read time stays at 3.3 s.
`DamageTab` builds a table per order (`table`, `table_by_ability`), keeps a
separate set of ticks per order (`excluded`, `excluded_by_ability`), and its
Group by picker (`show_grouping_picker`) rebuilds the chart on a switch. Only
Damage Dealt is given the second tree; the export still writes `damage_out`.

**Sections are a view, not a third tree.** With **Sections** on, Damage Dealt
puts each player's top-level rows under three section rows: Weapons, Consoles
and abilities, Pets and summons (`analyzer::DamageSection`). The split is made
in `DamageTab::kept_damage`, after the type filter and the ticks, by
`app::damage_sections::into_sections`, so moving a row is a table rebuild and
never a re-read of the log. Each section is a `DamageGroup` built by
`damage_subset::subset_group` from the hits of its ticked rows — the same pass
the player row's own figures go through when rows are ticked off — so its DPS,
crit rate and Active time are what the analyzer would say of a group holding
exactly those rows. Its biggest hit and kills are taken from its rows, since
pooled hits carry no ability name. The rows under a section get
`damage_percentage` and `hits_percentage` of everything in the section, ticked
or not, the way they are of the whole player when the table is not split.

A section row needs a `NameHandle`, and handles come only from the fight's own
`NameManager`. `Combat::new` therefore registers the three section names
(`DamageSection::register`, flagged `NONE` so no rule can match them) before
the first record is read.

`SectionRules::section_of` files a row in this order:

1. A name the reader moved by hand: `Settings::sections`
   (`app::settings::SectionChoices`), a map from row name to section key,
   written at once by the table's right-click menu (`RowSections`). OK in
   the Settings window keeps it — see "The Settings window and what the main
   window changes meanwhile".
2. A carrier: a `Group` segment whose name carries `NameFlags::INDIRECT_SOURCE`,
   or `UNNAMED_CARRIER`. It is a pet when it is no player, owned no line that
   did something in this fight (`Combat::acted_on_its_own`, filled by
   `update_owners` from every record that is not `is_immune_or_zero`), and is
   not among what the player damaged (the leaves of their `damage_out`, the
   whole tree rather than the ticked part). Otherwise what it carried is the
   player's own ability. This is the test of `docs/SHOT_MODEL.md` §1.3.
3. A weapon by name: the part before the first ` - ` matches the word list
   in `damage_sections::weapon_name`, taken unchanged from the combat log coach
   this view follows. A group (a custom group, or a mode in the ability-first
   tree) is a weapon when its own name matches or every ability under it is
   one. Its abilities are the children that have children; the childless ones
   are targets. A row the reader moved by hand is read as they filed it at any
   depth (`SectionRules::is_weapon` asks `SectionChoices` first): in the
   ability-first tree a weapon under a mode is named only by its custom group,
   whose name may match nothing, and the move is the one way to say what it
   is. The same test decides Normal weapon fire, so a move counts there too.

Why "did something" and not "owned a line": measured over the 336 MB log, the
player's EMP Probe II owns 3 lines of its own (its explosion missing) and the
Shangri-La torpedoes 1–3, all zero or miss; every independent ship that carried
the player's effects owns real hits (from 6 for the Khitomer Alliance
Battlecruiser to 43 733 for a Sphere). A plain `NameFlags::SOURCE` test filed the
probe as an ability in 2 of the fights it flew in.

**Normal weapon fire** is a second view of the same kind, offered only with
Ability ⏵ Weapon. `damage_sections::gather_normal_fire` moves every top-level
row of `damage_out_by_ability` that is a weapon's plain fire under one row named
`analyzer::NORMAL_WEAPON_FIRE` (registered by `Combat::new` with the section
names), built by the same `row_over` the sections use. A row is plain fire
when it is none of the modes in `Player::modes` — the mode handles
`add_out_value` records whenever `ability_first_path` split a name, so a mode
row is known rather than guessed from names — has no ` - ` in its own name (a
Source Reversal row keeps its whole name), is not a carrier, and passes
`SectionRules::is_weapon`. It is applied in `DamageTab::filtered_damage`
*before* the type filter and the ticks, so the gathered row is one tickable
row, as a mode's row is; the rows under it are not ticked one by one. Since
that makes other top-level rows, it has its own tick set
(`excluded_normal_fire`, chosen by `excluded_of`), the way the two orders do.
Measured on the 336 MB log, for the reader's own player: 2.01 of 10.80 billion
(18.6%) is gathered, from 23 weapon rows.

In the table, `RowTicks::sections` being set moves the per-row ticks one level
down (`tick_depth`): the player's tick and each section's tick stand for the
rows below them (`handles_at`), and the eye hides rows under their section.
The ticks stay keyed by the rows' own handles, so turning sections on or off
keeps them.

Neither view moves the figures sideways. The Name column is as wide as the
widest row of the whole tree needs (`custom_widgets::table::widest_name`), and a
view that puts rows a level deeper would widen it by one indent.
`DamageTab::reserve_view_room` therefore keeps that indent on the rows a view
that is off would move (`MetricsTable::reserve_name_room`, which sets
`MetricsTablePart::spare_levels`, counted by `widest_with_spare_levels`): one
level on every row under the player while Sections is off, and in the
ability-first table one level on every row but the gathered one for Normal
weapon fire. Room is kept for every row rather than only the plain fire, so the
width is the same whichever way the switch is. The one thing not reserved is
the new rows' own names (*Consoles and abilities*, *Normal weapon fire*), which
are shorter than the weapon names under them in any real tree.

### What each rule may move

The log says who owned a shot (field 1) and, separately, what it passed through
on the way out — a pet, a console, an anomaly (field 3, `Record::
indirect_source`). Where a record has both an indirect source and a target,
`build_grouping_path` lays them down as `ability` then `indirect source`, so the
pet ends up over the ability it fired. Source Reversal turns that pair over.

**A custom group is laid directly over the ability segment**, never appended to
the end of the path. `build_grouping_path` tracks where the ability sits
(`ability_index`, which reversal moves) and inserts the group one place above
it. The rule says "these effect names are one weapon", so the effect level is
all it may fold:

| the record | the path, read back to front |
|------------|------------------------------|
| straight from the player | group → ability → target |
| through a pet | pet → group → ability → target |
| through a pet, reversed | group → ability → pet → target |

Appended to the end instead — which is the topmost level — the group became the
*parent of the pet*, and a pet firing a weapon of the same name as the player's
own was counted inside the player's row for that weapon. Measured on a real
Infected: The Conduit run with the maintainer's 48 rules: the row named
"Disruptor Turret" held 510 hits of which 304 were two Bird-of-Prey pets', and
the same pets kept rows of their own for the shots whose names happened not to
match the rule — so neither figure was the player's and neither was the pet's.
Across that fight 15.7% of the outgoing damage sat under a group named after a
weapon the player had not fired. Held by
`a_custom_group_does_not_swallow_a_pets_damage` and
`a_custom_group_sits_over_a_reversed_branch`.

Note that an indirect source is **not** always a pet: the log routes a player's
own procs through whatever entity carried them, including enemies. In the same
log, `Mycelial Lightning` passes through a Borg `Probe` and
`Refracting Tetryon Cascade` through a `Control Sphere`. The split the code can
make is *direct* against *through something*, which every line states; "pet" is
not a thing the log ever says.

### How a condition matches

Every rule set in the Analysis tab is built from the same part: a `MatchRule` is
an **aspect** (which name to read), a **method** (how to compare) and the text
to compare against. `MatchAspect` names the five kinds of name a record carries; `MatchMethod` is
`Equals`, `StartsWith`, `EndsWith` or `Contains`. A group matches a record when
any of its enabled conditions does — the conditions are an OR, never an AND.

**Wildcards work under every method**, rather than in a method of their own.
`wildcard_matches_anchored` treats `*` and `%` as *any run of characters* and
`?` as *exactly one*; the method supplies the two anchors and nothing else
(`MatchMethod::anchors`): `Equals` holds both ends, `StartsWith` the front,
`EndsWith` the back, `Contains` neither. So the method says *where* the pattern
sits and the pattern says what is in it, and the two do not overlap.

A fifth `Wildcard` method was written first and removed. It was justified by the
need to keep matching a literal `*` — a need that does not exist: measured over
a 138 MB log, no owner, carrier, target or ability name contains `*`, `%` or
`?`, and none of the 111 conditions in the live settings does either. It cost a
reader an extra entry in the picker and a mode switch to type a wildcard, and
bought nothing.

Two spellings of the same run rather than one, because the players who write
these rules come from two habits — file patterns and SQL — and a rule that
silently matched nothing would be indistinguishable from one that was never
applied. There is no escape character, for the same measured reason.

A pattern with no wildcard in it takes a plain-`str` path (`==`, `starts_with`,
…) and behaves exactly as its method always did. This is asked once per
condition per record, millions of times over a log, so the matcher allocates
nothing and walks the two strings in place; the fast path keeps even that off
every rule written before wildcards existed, which today is all of them.
`the_plain_path_and_the_matcher_agree_wherever_both_apply` holds the two
implementations to the same answer.

The methods are enumerated for the picker in exactly one place,
`MATCH_METHODS` in `app/settings/analysis.rs`, so a variant added to the enum
cannot go missing from the UI.

### Which rule wins when two of them fit

Custom grouping is the one rule set where two rules can claim the same record
and only one can have it — a record goes into one group. The winner is the one
that fits **most precisely**, chosen by `settings::most_specific_match`, not the
one that happens to be first in the list.

`Specificity` is read in three parts, most significant first: how many
characters of the name the pattern actually spells out; whether it covers the
whole name; and whether the method admits nothing else, which only `Equals`
does. The order of those three is load-bearing. Put coverage first and
`Wildcard "*"` — which covers every name and spells out nothing — outranks every
carefully written rule in the list. Leave the third out and
`Equals "Quad Cannons"` cannot be told from `Contains "Quad Cannons"`, which
spell out the same characters against that name but were written to mean
different things.

Two rules fitting equally well are settled by name, alphabetically, so the same
log read on two machines gives the same answer.

This replaced first-match-wins, and the reason is that order was carrying two
jobs at once. The list is sorted by name so a rule can be found in it
(`GroupRulesTable::sort_by_name`), which means order can no longer also decide
what the program does; and a rule imported from someone else's file has to
behave the same wherever in the list it lands, or importing is a coin toss.
Measured before the change on the maintainer's 48 rules against the 419 effect
names in a 138 MB log: four names were claimed by more than one rule, and every
one of those four was a clash between two rules **of the same name**, which file
the record identically either way. The change moved nothing.

Order-dependence is specific to custom grouping. Combat names collect every
matching rule (`filter`), and source reversal and damage exclusion ask only
whether any rule matches (`any`), so for those three the order never meant
anything.

A clash between rules of different names is surfaced rather than settled in
silence: `clashing_rules` in `app/settings/analysis.rs` checks the rules against
the selected combat and puts a ⚠ on **both** rows, naming the shared effects and
which rule takes each. Keyed by rule name, because the list is sorted and
positions move, and because two rules sharing a name are not a clash at all.

The same finding also stands in a bar under the table (`show_clash_bar`) rather
than only on the ⚠. A tooltip answers a question the reader already thought to
ask; two rules quietly fitting one effect is the case they did not, and a mark
that says nothing until pointed at is one most readers never read. The bar
counts them, spells out the selected rule's own case, and — when there is
nothing to report — says *that*, because a column with no marks in it otherwise
reads as "checked and clean" when it may mean "no combat selected".

### Where the rules live, and moving them about

The four rule sets are their own file, `STO-CLARE_Rules.toml` in the config
directory (`paths::RULES_FILE_NAME`), holding a `RuleSets`. Apart from the
settings because a set of rules is something a player copies to another machine
or hands to someone else, and the settings carry their log path, their window
size and their handle.

TOML rather than JSON, over the same serde types: this is the one file the
program expects a player to open, read and pass around, so it has to be legible
without a formatter. Each rule becomes an `[[custom_group_rules]]` header with
four `key = value` lines under it, instead of braces nested four deep — 964
lines of JSON became 860 of TOML for the same 84 rules. Nothing in the model is
lost on the way: the shape is a handful of named arrays of flat structs with
string, bool and enum fields, which is squarely inside what TOML expresses, and
the one nested case (`CombatNameRule`, a rule holding a rule) round-trips as a
sub-table. The writer orders plain values before tables on its own, so no struct
field had to move. What TOML cannot do is hold a struct inside an *array*
element without a sub-table header, and it has no null — neither occurs here,
and both would be a redesign of the model rather than a format problem.

`#[serde(flatten)]` is deliberately not used on `CombatNameRule::name_rule`,
tempting though it looks for the nesting: serde's flatten goes through an
untyped map, which cannot read the rules still embedded in a 2.7-era settings
file. Prettier output is not worth losing the carry-over.

Settings files written before the split keep their rules inside them, so the
four fields of `AnalysisSettings` are `#[serde(default, skip_serializing)]`:
still read from a settings file that has them, never written back.
`Settings::load_rules` does the move on the **first start**, not on the first Ok
— a player who never opens Settings would otherwise be left with rules in the
old place — and the settings file is then rewritten without them, with its
original kept aside. See [Rules still living in a settings
file](#rules-still-living-in-a-settings-file).

A rules file that exists but cannot be read is never treated as an empty one.
That would discard every rule its owner wrote while looking exactly like a fresh
install. It is put aside instead and the program starts from the shipped set —
see [A config file that cannot be read](#a-config-file-that-cannot-be-read). The
Analysis tab says so at the top (`Settings::rules_file_problem`) every time the
tab is opened, not once at start-up, because the rules on screen are then not
the ones that were in the file and editing them is working on the wrong copy.

`version` is written and checked: a file from a newer build is refused with
`RulesFileError::FromANewerVersion` rather than half-read.

**Export and Import** write and read that same shape, for one section or for all
four, so a file exported from a section can be imported into the whole tab and
the other way round — a reader never has to know there are two kinds. Import
**adds**; it never replaces. A rule identical to one already held is skipped and
counted, and the report says both numbers: doubling every rule on a second
import leaves a list nobody can read, and dropping them without a word leaves
the reader unsure the file was read at all. Nothing reaches disk until Ok, so
Cancel undoes an import.

### The rules tables

Both tables in Settings → Analysis are the program's own
`custom_widgets::table::Table`, not a third-party widget. That was tested:
`egui_extras::TableBuilder` was tried for exactly this and abandoned, because
each of the three things it was picked for had to be worked around.
`Column::remainder` — the feature that makes a column take the leftover width —
cannot be used here, since egui_extras will not let such a column fall below
`max_used_widths`, and the contents are a text field that fills the column; the
column pins its own floor at last frame's width and never gives ground.
`remainder` and `resizable` are also mutually exclusive there. The trial and its
reasoning are on the abandoned `try/standard-rules-tables` branch; do not
re-derive it.

Two behaviours the tables have to keep, both of which took several attempts:

- **The name column carries the difference between what the table wants and the
  width it has** (`Table::stretch_column`, `stretch_to_fill`). Widening the
  window hands it the spare width; narrowing it takes the shortfall back out of
  the same column, down to `NAME_COLUMN_MIN_WIDTH`. The floor is that hard
  minimum and *not* the longest name in the list: pinned at the longest name the
  column stops giving ground, and the table pushes the row's buttons off the
  edge. A name is still readable cut short; a button that is not there cannot be
  pressed.
- **Anything that decides a width must be computed, never read back off a drawn
  row.** A row that does not fit is drawn clipped, so a width measured from it
  is the width it was *cut to*: a table asked how much room it needs would
  answer with however little it was given, whoever asked would allow that, and
  the two would agree on a size that hides the last columns. Two attempts at
  the shrinking behaviour measured, and both left the fault in place. Nothing
  here reads a width back from what was drawn, and nothing added later should.

`a_narrower_window_takes_the_width_out_of_the_name_column` holds the first;
`the_name_column_takes_the_width_the_window_has_over` holds the other end of
the same behaviour.

**Ordering.** The heading of the On column and the heading of the name column
order the list; the rest hold one button apiece and there is nothing to order
them by. `RuleColumn` names the two, `sortable` draws a heading that reads as a
heading but rims under the pointer and carries the sort mark, and
`GroupRulesTable::sort_by_name` applies the order. The state is
`SortState<RuleColumn>` — the same type the damage tables use, so the two cannot
drift apart.

Two properties the ordering has to keep, and why:

- A rule with no name yet sorts to the end whichever way the order runs. It was
  just added by ✚ and cannot be found by name, so it has to stay where it was
  put.
- Names settle every tie, which makes the order total. Without that, rows that
  compare equal shuffle between frames.

Sorting is skipped entirely while a field has focus or a dialog is open, or a
row would slide out from under the cursor halfway through being renamed.

### Trying a rule against a real fight

A rule is edited in a centred modal opened by the ✏ on its row
(`GroupRulesTable::show_edit_dialog`), and beside its conditions the dialog
lists the names in the **selected combat** that those conditions currently pick
out (`show_matches_pane`). The list is gathered *after* the conditions are drawn
in the same frame, so a character typed into a pattern is already reflected in
it rather than a keystroke behind.

Every aspect the rule set offers is reported with a count — `12 of 340` — even
when it matches nothing. A rule that catches nothing otherwise looks exactly
like one that was never evaluated, and that ambiguity is what sends a player
back to re-reading the log to find out which it was.

Escape is asked through `custom_widgets::dialog::escape_closes` rather than
egui's `ModalResponse::should_close`, which consumes the key without regard for
what holds the keyboard: pressing Escape to leave a half-written rule name would
otherwise shut the dialog on the way out. See `custom_widgets/dialog.rs` for the
ordering rule between nested dialogs.

Two things about the dialog's geometry are load-bearing, and both were found by
the dialog opening empty:

- **The modal is given a size instead of taking one.** An `egui::Modal` is an
  area sized by what it holds. A table inside one that asks for a fixed height
  gets it, the modal grows to match, and the next frame there is that much more
  room to ask for — the dialog grew by one row per frame without end, and on the
  frame right after it opened the budget collapsed to a few dozen points and the
  conditions table could not draw a single row. `show_edit_dialog` pins both
  dimensions (`EDIT_DIALOG_WIDTH`, `EDIT_DIALOG_HEIGHT`, capped to the screen)
  and the contents then divide a fixed budget. `the_dialog_holds_its_size_
  instead_of_growing_every_frame` holds it.
- **Each half is given a top-down layout explicitly.** `Ui::allocate_ui` hands a
  child the layout its parent is in, and the two halves sit in the left-to-right
  layout that puts them side by side — so the conditions table was laid out
  *beside* its own heading, on whatever width the heading left over, and its
  rows fell outside the half and were clipped. Column headings are drawn outside
  the table's scroll area and kept appearing, which is what made the dialog look
  merely empty rather than broken. Held by
  `a_conditions_row_is_drawn_beside_the_pane`.

`EDIT_DIALOG_WIDTH` is not a round number picked for looks: a settled conditions
table measures 751 points and the pane takes `MATCHES_PANE_WIDTH`.

A column's width comes from what its cells measure, so a field that has to be
wide before anything is typed into it claims that width through
`TableRow::measured_cell` rather than through `TextEdit::desired_width` — a
`TextEdit` is never wider than the room it is given, so asking the field made a
new rule's name box 73 points wide and left the claim unmade.

That claim is only a floor for the first frame. The name column and the
pattern column are then handed whatever the view has left over, through
`Table::stretch_column`: a table sized purely to its contents ends in a narrow
box beside an expanse of empty window. Stretching only ever adds, is skipped
when the columns already overflow the view, and is measured against the view
rather than against what was drawn — judged by its drawn width a table would be
widened until it filled the view, found to fill it, and would swing between the
two every frame. `frozen_widths` documents the same trap from the narrowing
side. A name longer than the filled column scrolls inside its own field rather
than pushing the table past the window, which would put the row's buttons out
of reach.

### Who a shot belongs to

Which entity a record is filed under is not simply read off the line. One shot
is written as up to two lines and the game names the carrier on only one of
them, so the answer comes from the shot and, for one shape, from the whole
fight:

| the line | where the answer comes from |
|---|---|
| names a carrier | itself |
| carries the `*` placeholder | itself — the owner fired it |
| leaves the source pair **blank** | `Combat::who_fired`, from what this fight has seen that event id do |

`Parser::look_ahead_over_shot` pairs a shot's shield line with its damage line
so the first two cases carry across both halves; `Combat::update_carrier_
evidence` accumulates the third. Where the fight proves a carrier fired it but
cannot say which, the record lands in a row of its own named
`(Damage owner unknown)` (`UNNAMED_CARRIER`).

**`docs/SHOT_MODEL.md` is the whole of it** — field meanings, the pairing rules,
the decision diagram, what was measured against 100 other players' logs, and
what is still unresolved. Anything in this section is a summary of that.

## Map and difficulty

`analyzer::detection` derives `(map, difficulty)` from which curated NPCs
appeared and how much hull damage they took — the log carries no map marker at
all. Rules live in `src/analyzer/detection_rules.json`, and a file of the same
name next to the settings overrides it without a rebuild. See
`docs/DIFFICULTY_DETECTION.md` and the measurements in
`docs/DETECTION_SAMPLES.md`. Every step of the decision is kept with the combat;
where the map or level is in doubt, the combats panel adds it to the row's
tooltip, which opens after a 2 s hover (`app/detection_explanation.rs`), so a fight left
without a level says why.

## UI

| area                        | module                   | notes                                                            |
|-----------------------------|--------------------------|------------------------------------------------------------------|
| shell, toolbar, menus       | `app/mod.rs`             | owns `MainTabs`, `CompareView`, the runs off the ladder, the overlay handle |
| the list of fights          | `app/combats_list.rs`    | the side panel: one table of combats, and the cells every list of them is drawn from |
| per-combat tabs             | `app/main_tabs`          | Summary, Damage Dealt/Taken, the three healing tabs              |
| which fight is open         | `app/main_tabs/combat_header.rs` | the box above the tabs: its name with the note in it, and the field the note is written in |
| tables                      | `app/main_tabs/tables`   | one generic `MetricsTable<T>` driven by a static column list     |
| part of a tree              | `app/damage_subset.rs`   | the figures of a set of rows, for the ticks and the type pickers |
| charts                      | `app/main_tabs/diagrams` | Gauss-filtered per-second graphs and time-sliced bar charts      |
| compare                     | `app/compare`            | several combats side by side, averaged, or written to a workbook |
| spreadsheet export          | `app/export.rs`          | the workbook writer both the compare view and the tabs use       |
| which columns are shown     | `app/settings/columns.rs`| per table kind, and what the picker in the tab row writes         |
| settings                    | `app/settings`           | split into analysis settings (invalidate the parse) and the rest |
| how it looks                | `app/theme.rs`           | the themes on offer, the app's own colours, the text sizes       |
| overlay                     | `app/overlay`            | separate always-on-top window; see `docs/OVERLAY.md`             |
| the structural keys         | `custom_widgets/dialog.rs`, `app/mod.rs` | Escape closes a dialog, Tab folds the combats panel; see below |
| the shortcuts               | `app/shortcuts`          | the keys the reader may rebind, and the one held against the whole desktop; see `docs/SHORTCUTS.md` |

### The keyboard

Two kinds of key, and the difference is whether the reader may change it.

**Escape and Tab are structural** — they are what the window *is*, not a
preference, and both had to be taken off egui before they could mean anything
here. They are the rest of this section.

**Everything else is a shortcut** the reader can rebind in Settings →
Shortcuts: the overlay, the ladder, the settings, the grouping rules, a
comparison. `app/shortcuts` owns the table, `App::act_on` makes the same call
the matching button does, and the overlay's key is additionally taken from the
whole desktop so it answers while the game is in front. **`docs/SHORTCUTS.md`
is the whole of it** — what is stored and why an unreadable entry costs one
shortcut rather than the settings file, which grab is used on which platform
and what was measured to pick it, and what the Settings tab refuses.

What belongs in this map is the ordering: the shortcuts are asked **at the end
of the frame**, after everything on screen has had its chance at the key, and
they *take* the event rather than reading it — the same discipline as below. A
dialog, or the row in the Shortcuts tab that is recording a new combination,
therefore answers first, and a key being bound never also runs what it is bound
to.

**Escape closes a dialog.** `custom_widgets::dialog::escape_closes` is the one
place that answers it, and every dialog asks it rather than reading the key
itself. Its module documentation is the source of truth for *how* — that the
key is taken rather than read, why a focused field has to give it up first and
why that question is answered from the previous pass, and which windows
deliberately do not take it. Do not restate any of that here; it is a page long
and it is next to the code it constrains.

What belongs in this map is the consequence for anyone adding a dialog: **ask
`escape_closes` from inside the window's own contents**, not beside them. Order
of asking is what decides which of several open windows closes, so a window
drawn inside another asks first and therefore closes first. A dialog that
checks the key on its own — including egui's `ModalResponse::should_close` —
takes it without regard for what holds the keyboard, and the ordering breaks.

**Tab folds the combats panel.** egui handles Tab itself in `Focus::begin_pass`
and offers no way to switch the focus walk off, so the key is removed from the
event stream before egui sees it: `App::raw_input_hook` runs ahead of
`Context::run_ui`, and `take_tab_presses` strips plain Tab (modified Tab is left
alone — it is not the focus walk and may mean something to the window manager).
The hook yields the key untouched whenever anything holds focus, so Tab still
belongs to a text field being typed in.

The panel is toggled at the *end* of the frame rather than in the hook, because
the hook runs before any widget exists and the panel's state is owned by the
UI. `app::tab_tests` covers the stripping.

Three conventions worth knowing before changing a table or a chart:

- **A toggle is a button, not a `selectable_label`.** `custom_widgets::toggle`
  offers `Ui::steady_toggle` / `Ui::steady_toggle_value`, and the tab strips,
  chart pickers and toolbar toggles use them. egui's own pair draws no frame
  while resting and works the button's inner margin out as `button_padding -
  the frame's stroke width`, which only comes out even when the resting state
  has no stroke — egui's themes have none, this app's do (`glassify`). The
  widget was therefore two points narrower resting than hovered, and pointing
  at one nudged the rest of the row along. The frame is now drawn in every
  state; `egui_s_own_selectable_label_is_what_moves` holds the diagnosis, and
  fails if a future egui fixes it. List rows inside a `ComboBox` or a context
  menu are left as they were: they are not a row of buttons, and nothing sits
  beside them to be pushed.

- **A hidden column is a setting, not a rebuild.** `ColumnVisibility` (in the
  settings, keyed by `TableKind` — summary, damage, heal) records what the user
  **hid**, so a metric added later is on screen rather than missing from a list
  written before it existed. `MetricsTable::show` and `SummaryTable::show` take
  a `shown` predicate and gather the visible columns per frame, so the picker
  in the tab row takes effect at once. The two damage tabs share a kind and the
  three healing tabs share another, because they are the same table. That
  button is rimmed in the theme's `hyperlink_color` (`main_tabs::accent_rim`)
  to tell it from the tabs beside it — colour only, since a wider stroke would
  come off the button's inner margin and bring the size shift back.

- **Columns are data.** A table is a `&'static [ColumnDescriptor<T>]`; a column
  carries its label, its sort function and its render function. A metric that
  splits into hull and shield uses `shield_hull_col!`, which adds the two extra
  cells that the split-columns setting shows. Each half carries its own `sort`,
  so All, Hull and Shield order by their own figure; ordering all three by the
  total made two of the three headings a lie.

- **One heading control, drawn once.** `metrics_table::show_sortable_header` is
  what every heading in `MetricsTable` and in `SummaryTable` is made of, so the
  two cannot drift apart. A heading is its column's whole cell — every line of
  it, the metric name included where that column carries one — painted with
  `table::draw_cell_visuals`, the fill-when-picked, rim-under-the-pointer look a
  pickable cell has rather than a button frame. What must *not* happen is one
  control over a whole split group: All, Hull and Shield are three columns and
  three cells, so pointing at one says which of the three is about to order the
  rows. The sort mark sits against the right-hand edge of the cell, on the line
  the label is on.

  A column whose header carries buttons — Name, with the eye and the type picker
  — uses `table::show_sortable_header_cell` instead: the cell still orders the
  rows, and the buttons are drawn on top of it, so egui hands a click on one of
  them to that button and everything else to the heading. There the mark follows
  the word rather than sitting at the edge, which is where the buttons are.

  Which heading is in charge lives in `SortState<ColumnKey>` (`custom_widgets::
  table`): `ColumnKey` is the metric plus which half, `natural` is which way the
  order runs, and `marker` returns one of `SORT_MARKERS` (`⏷`/`⏶`). A second
  click on the same heading reverses the rows rather than sorting them again — a
  column knows one order (largest first, or smallest where small is the good
  end), and the other way round is that one turned over. Rebuilding a table
  carries the state across (`MetricsTable::take_state_from`,
  `SummaryTable::take_state_from`) and re-applies it, so ticking a row off or
  opening another combat does not undo the order the reader chose. Neither takes
  the state of a table that has picked no column — that is the empty table a tab
  is born with, and taking it left the first real table sorted with no heading
  saying so.

- **A heading keeps room for a mark it has not got.** `show_sort_marker` draws
  the mark against the right-hand edge of the heading — where the numbers under
  it end, so it is looked for in one place down the row rather than wherever a
  name happens to finish — and `heading_width` reserves `sort_marker_width` in
  every heading whether or not it is carrying one. Laying the mark out with the
  label made a column widen the moment it took charge of the order, shifting
  every column right of it. `MetricsTable`, `SummaryTable` and the comparison's
  headers all measure this way.

- **Every table knows where its rows stop naming themselves.** That line is the
  *divide* (`Divide`), and a table asks for it with the number of columns before
  it. Two things hang off it, and a table can take the first alone or both:

  | Asked with                    | The rule at the divide | The columns before it |
  |-------------------------------|------------------------|-----------------------|
  | `Table::divided_after(n)`     | drawn                  | scroll with the rest  |
  | `Table::frozen_columns(n)`    | drawn                  | stay on screen        |
  | neither (the default)         | no divide at all       | —                     |

  `MetricsTable` and the comparison freeze two columns, the tick and the name;
  the summary divides after one, its player's name, and freezes nothing — it is
  five rows of one player each and is not dragged far, so holding the name on
  screen would only cost the figures beside it room in a small window. Every
  other table in the program asks for neither and is drawn exactly as it was.

- **The tick and the Name stay on screen; everything right of them scrolls.**
  Frozen columns keep to the left edge of the view however far the table is
  dragged, the way a spreadsheet freezes the panes left of a split. Before it, a
  table dragged to its right-hand columns was a screen of figures with nothing
  saying what any row was of.

  There is one scroll area and one pass over the rows, not a second table pinned
  beside the first. A frozen cell is laid out where it always was, in the
  table's own coordinates, and then pushed back to the right by exactly what the
  body has been scrolled (`Divide::shift`), which lands it at the view's left
  edge whatever the reader has dragged. The columns that scroll are **clipped**
  to the right of the strip (`Divide::clip_at`), so they pass under the
  frozen ones rather than over them: they are drawn first, and painting order
  inside a layer is call order, so clipping is what puts them behind. It also
  settles the pointer, because egui narrows a widget's interaction rectangle to
  the clip rectangle it was added under (`Ui::interact`) — a cell hidden behind
  the strip stops sensing clicks there, and the tick box and the tree arrow keep
  theirs.

  Drawing the strip into a layer of its own — the obvious alternative — does not
  work in egui: only layers created as an `Area` are entered into
  `Areas::order`, `hit_test` walks nothing else, and `Context::layer_id_at`
  answers with the layer below. The frozen cells would have been drawn on top
  and been unclickable, and the wheel would have stopped scrolling the table
  whenever the pointer was over the names.

  The shift is measured as the distance between the view's left edge and where
  the rows were actually laid out, not read off `scroll_area::State` — that one
  already has this frame's wheel added to it, and a frozen column pushed by a
  distance the rows were not moved by drifts away from them for as long as the
  wheel turns. The header is shifted by the same number, so the two stay level.

- **The divide is drawn to be seen, and nothing else may draw a boundary
  there.** Its rule (`FREEZE_RULE_WIDTH`, `FREEZE_RULE_ACCENT`) is twice the
  width of the rules between ordinary columns and in the theme's accent rather
  than its faint separator grey. Where the columns before it are frozen it is
  also the seam the table folds along — what is left of it stays, what is right
  of it goes under it — and drawn like every other rule it read as one more line
  in a row of them, with nothing saying why the figures stopped travelling
  there. The
  accent is `hyperlink_color`, faded, for the reason `theme::section_frame`
  gives: it is the one colour all seven themes declare bright enough for their
  own background, where a fixed grey would suit two of them.

  `show_group_separator` — the narrow cell that opens a split column group so
  three same-looking numbers from neighbouring metrics do not run together —
  returns without drawing when `TableRow::opens_after_divide` says it would land
  against the divide. It has to
  skip the *cell*, not merely its contents: an empty column still takes a rule
  on each side from `draw_separators`, which is how one boundary came to be
  three lines inside twenty points. The question is asked at the same point of
  the same sequence of cells in the header and in every row, so the two cannot
  answer differently and put the columns out of step.

- **A tree column is sized by the whole tree, not by what is open.** Measured
  from the rows on screen, the Name column grew the moment a branch was opened
  and took every figure in the table sideways with it — under the reader who
  had just clicked the arrow. `table::widest_name` walks the whole tree once and
  reports what its deepest, longest-named row needs for its indent and its name;
  every row then claims that for the column whether or not that row is drawn
  (`MetricsTable::widest_name`, `Comparison::widest_name`, both worked out on
  the first frame after a rebuild, because measuring a name takes the fonts).

  What `widest_name` leaves out is the open/close arrow and the gap after it.
  That is the same on every row, so the row being drawn measures it for real —
  its own width, less its own indent and name — and nothing has to assume what a
  button comes to under the current theme. The arrow is the one part of the cell
  whose width is not ours to predict: `Button::selectable` takes its size from
  the theme's padding.

- **A frozen strip is held to a share of the view.** A frozen column never
  leaves the screen, so a long name would permanently crowd out the figures it
  is read against — which is why only a *frozen* column is held to a share at
  all; one that scrolls away with the rest is keeping nothing off the screen, so
  cutting a name short in it would buy nothing. `frozen_widths` holds the strip
  to `FROZEN_MAX_SHARE` (40%)
  by taking the excess off the widest column in it, and the cells that can be
  cut short are drawn with `show_truncated`, which reports what the label was
  short of so the column can widen again when the room comes back — a width
  measured off a truncated label is the width it was cut *to*, and a column
  measured that way could never grow. The whole name is on the tooltip whenever
  it was cut.

  Two floors: what the column's own **heading** claimed (`ColumnState::floor`,
  fed by the header row only), because the eye and the type picker sit there and
  a heading cut off is a table that cannot be worked, and `FROZEN_MIN_WIDTH`.
  A small window therefore ends up with a strip over its share rather than with
  a column of nothing.

  Whether to narrow at all is asked of what the columns *claim*, never of what
  they were drawn at, and only when the table does not fit the view — a table
  judged by its drawn width could be narrowed until it fitted, found to fit, let
  out again, and the widths would swing between the two every frame.

- **A chart is dragged sideways, never up and down.** Every chart scales its y
  axis to the data (`auto_bounds`, `include_y`), so moving it vertically only
  slides the lines out of a frame that was already the right size. `Plot` takes
  `PAN_SIDEWAYS_ONLY` (`diagrams::common`) for both `allow_scroll` and
  `allow_drag`; the wheel is a vertical gesture, so it now does nothing on a
  chart rather than scrolling the picture away.

- **Nothing in a `PopupButton` may ask for all the width on offer.** The window
  is sized to what it holds, and `ui.separator()` takes whatever it is given —
  which in an auto-sized window is the width of the screen. The damage-type
  pickers opened as a banner across the window until their separators became
  `add_space`.

- **A range picked on a per-second chart is averaged from the values, not
  from the line.** `ValuePerSecondGraph` holds the range (`selection`) and
  picks it up from a primary drag made with Shift held, through
  `track_range_selection` (`diagrams/common.rs`), which the Activity chart
  uses as well: there the box gives each lane's active time inside the range
  (`active_within` — the parts of its stretches inside it, and how many
  stretches reach into it), against the range's length. While Shift is down, or
  a selection drag is under way, the pan is off (`allow_drag` gets
  `Vec2b::FALSE`), so the drag is not also moving the chart. The plot's
  response is read inside its build closure, where it already carries this
  frame's input, so the shaded `Span` follows the pointer without a frame's
  lag. The ends are clamped to the fight, and a plain click clears the range.
  `GraphLine::average_over` sums the series' values inside the range and
  divides by its length. The line is a Gaussian smoothing and spills over both
  ends of any range, so an average read off it would move with the smoothing
  slider. The range is half-open, so ranges laid end to end count each value
  once, except where it reaches the fight's end — the time of the last value —
  so that the whole fight averages to the total over the duration, as the
  tables have it. The summary box (`show_range_summary`) lists the series in
  legend order and colour, up to `RANGE_SUMMARY_MAX_SERIES` and then a count
  of the rest. It leaves out what the legend hid; it reads that from
  `PlotMemory::hidden_items`, which is why the plot and each line carry an
  explicit id (`line_id`). The range lives on the graph itself, so whatever
  builds a new `DamageDiagrams` / `HealDiagrams` drops it: opening another
  combat, selecting another row, and — with Auto Refresh on — every
  `AnalysisInfo::Refreshed`, which rebuilds the tabs each time the log grows.
  Ctrl + click on a damage or heal tab row adds or removes one series
  (`add_line` / `remove_line`) and keeps the range. The compare view always
  rebuilds its chart (`Comparison::rebuild_diagram`), so any change there —
  another row, a tick, the averages toggle — drops it.
- **The Activity chart is a lane per series, built from the same data sets as
  the others.** `ActivityChart` (`diagrams/activity_chart.rs`) sits in both
  `DamageDiagrams` and `HealDiagrams` and is fed, added to and trimmed exactly
  like the other charts, so whatever rows the table hands the chart become its
  lanes. `activity_windows` splits a series' value times into stretches: a value
  more than the gap after the previous one opens a new stretch. The gap is the
  tab's own (`activity_gap_s`, slider `show_activity_gap_setting`, default
  `DEFAULT_ACTIVITY_GAP_S`) and travels with the time slice and the filter
  through `from_data`, `add_data` and `update`. The compare view passes the
  default and does not offer the chart. A point counts as activity when its
  count is above zero — `HitsCount` for damage, `HealTicksCount` for heals — so
  the heal tabs' Hull/Shield picker narrows the lanes as it narrows the lines.
  Lanes are drawn as horizontal `BarChart`s with `base_offset` at the stretch's
  start, first lane at the top, names on the y axis through a spacer that puts
  one mark on each lane. A stretch of one value has no length and is drawn
  `MIN_DRAWN_LENGTH_S` wide; its tooltip gives the real extent.
  The tooltip is drawn by the chart, not by egui_plot: a `BarChart` writes its
  element text as plain text at the bar's far corner (`corner_value`), which
  on a long horizontal bar is nowhere near the pointer. The lanes therefore
  give egui_plot an empty element text, and after the plot is drawn
  `bar_under` finds the bar nearest the pointer within the style's
  `interact_radius`; when egui_plot's `hovered_plot_item` is that lane — so
  the highlight and the tooltip agree, and the legend gets none —
  `show_pointer_tooltip` opens a `Tooltip` anchored at the pointer, the way
  egui_plot shows the line charts' (`rulers_and_tooltip_at_value`). The
  vertical bar charts (`values_chart`, `damage_resistance_chart`) still use
  the corner text; their bars are narrow, so the corner is close to the
  pointer. What a stretch
  is *not*: the log has no line for an ability being switched on or a buff
  landing, so a stretch is when a series hit or healed, and a damage-free buff
  has no lane.

  A plain click on a row (`TableSelectionEvent::Group`) charts its sub-rows,
  one lane each. A Ctrl + click on another row after it
  (`TableSelectionEvent::KeepGroupAndAdd`) keeps the first row, as one lane of
  its own taken from `activity_whole`, beside the new one, rather than
  starting the selection again from the new row. The tab's **Total** switch (`activity_total`, drawn by
  `show_activity_gap_setting` beside the slider and passed to
  `ActivityChart::show` each frame) draws the clicked row instead: the
  selection is built with `with_activity_whole`, which hands the chart the
  row's own data set (`ActivityChart::whole`), and `ActivityChart::shown`
  picks it over the lanes. A row's hits are all the hits under it, so its
  stretches are the time any of its sub-rows was active, counted once. Rows
  picked with Ctrl + click (`Single`, `AddSingle`) are already one lane per
  row, each that row's own hits, so there is no `whole` and Total changes
  nothing. The switch lives in the tab rather than the chart because the chart
  is built again on every rebuild.

  The **Active** column of the damage tables states the same figure, and is
  worked out by the same two functions so the two cannot disagree:
  `series_windows` (the stretches of a prepared data set, counted as the chart
  counts them) and `active_time` (their total, its share of a given time, and
  their number). `DamageTablePartData::set_active` builds the row's
  `PreparedDamageDataSet` exactly as a chart lane is built — immune hits out —
  and puts it through both. The share is of the time the row's DPS is divided
  by, so the two columns are read against one clock: the player's
  `combat_time` on Damage Dealt and `active_time` on Damage Taken, the same
  ranges `Player::recalculate_metrics` hands each tree (`DamageTab::time_base`,
  worked out per player into `player_time_s`; `for_each_part_mut` says which
  player each row is under). A player with no such time gets a dash, not 0%.
  Misses count as activity and fall outside `combat_time`, but measured over
  every row of a 181 MB log (36 413 rows, both tabs and both nestings) no share
  came out above 100% by more than floating-point rounding. The chart's
  tooltip gives the same share: the time it is of travels with the series as
  `PreparedDataSet::active_base_s`, set by `with_active_base` from the row
  (`DamageTablePartData::active_base_s`, recorded by `set_active`) or, for the
  player lanes, from `player_time_s` through `from_damage_groups`. Where no
  Active column stands behind a series — the healing tabs — it is `None` and
  the share is left out. Column and tooltip write the figure through one
  `ActiveText`, so they cannot drift apart. The gap is the tab's slider,
  which the table cannot see when it is built, so `DamageTab::update_active`
  fills the column in after every rebuild and again whenever the slider moves,
  over the rows already built (`MetricsTable::for_each_part_mut`) rather than
  by rebuilding them, which would fold the tree; `MetricsTable::reapply_sort`
  then puts the rows back in order if the column is what they are ordered by.
  Measured on the largest combat of a 181 MB log (20 599 hits, both nestings):
  a slider step costs 3.7 ms, the rebuild it avoids 7.6 ms.
- **Charts are anchored to the combat, not to the series.** Every data set spans
  the whole fight, so a player who only started healing a minute in still draws
  from the start and several series share bucket boundaries.
- **Every chart orders its series the same way** — by `PreparedDataSet::
  total_value`, largest first (`ValuesChart::sort`, `ValuePerSecondGraph::sort`,
  `DamageResistanceChart::sort`). Series colours are handed out by that order
  (`theme::series_color`), so any chart that ordered its series differently gave
  the same player a different colour and a different place in the legend.
- **The per-second charts are a kernel density estimate, so the kernel has to
  integrate to one.** It is cut at `KERNEL_CUTOFF_SIGMAS` (4 σ) and divided by
  the mass inside that cut, which makes the line's height independent of the
  smoothing setting. The line still dips where the kernel hangs over the start
  or the end of the fight — that is inherent to smoothing a finite record, and
  it shows up at smoothing widths comparable to the length of the fight.
- **Bold text needs its own font.** egui's `RichText::strong()` only picks a
  brighter colour, and the fonts epaint bundles have no bold face. `app/fonts`
  embeds `assets/fonts/Ubuntu-Bold.ttf` — the matching weight of the Ubuntu-Light
  epaint uses — as the family `FontFamily::Name("Ubuntu-Bold")` and binds it on
  the main context in `App::new`; `main_tabs::common::bold_text` is how widgets
  ask for it. epaint panics on a family that is not bound, so any further egui
  context that wants bold text has to call `fonts::install` too (the overlay
  context does not use it). The compare table uses the same face for anything it
  draws in a colour — `header_lines` and `delta_text` — because those colours are
  hues rather than steps in brightness, and on the light face they land as *less*
  ink than the plain text they sit beside.

Settings changes are gated by cost: only `analysis` invalidates the `Analyzer`
and forces a re-read of the log; a `general` change just rebuilds the views,
because formatting is baked into the row strings when a table is built.

The `combat_notes` section (`app/settings/combat_notes.rs`) holds the user's own
short description per combat, and it is repeated wherever a combat is named: the
combats list (whose search box reads it), and the parts of a comparison that name
a run — its chart and its column headers (see below). It is keyed by the
combat's **start time**, which `CombatSummary` carries. The start time is the
only identifier the log itself fixes — `Combat::identifier` carries whatever the
name rules or the map detection produced, so a rename would orphan the notes.
Changing `combat_separation_time_seconds` re-cuts the log into different combats
and does orphan them; there is no key that survives that.

#### The box above the tabs — `app/main_tabs/combat_header.rs`

`CombatHeader` is where a note is written, and it stands above the tabs rather
than inside one of them because it is true of all six: four of them are a table
of figures with nothing else on screen saying which fight they are of.

It draws two lines inside one `Frame::group`. The first is `CombatHeader::title`
— `Combat::identifier` (name, date, the times it ran between) with the note after
an em dash, in the same heading face, because the note is as much *which fight
this is* as the map name. It is built from the field being edited rather than
from the settings, so the heading follows the typing. The second is the field
itself, with the character counter and a **Clear** button that is only there
while there is something to clear.

Two things that look incidental and are not:

- `ui.set_min_width(ui.available_width())` inside the frame. egui paints a frame
  around its content's `min_rect`, so two stacked lines end the box wherever the
  longer of them ends — a ragged edge that moves with the length of the fight's
  name, in a window of full-width tables. Held by
  `the_box_is_as_wide_as_what_it_stands_over`.
- The write schedule. A keystroke writes the note into the settings **in memory**
  and the file is written when the field loses focus, so typing does not rewrite
  the settings file per character. **Clear** writes the file there and then: it
  is a deliberate act with nothing to leave afterwards. That asymmetry is why the
  header's tests can call `show` without touching the reader's real settings —
  one pass over an empty `RawInput` gains no focus, loses none, and clicks
  nothing.

### Reading part of a tree — `app/damage_subset`

Two views let a reader take rows out: the main window's tables (the player's own
row is of the rows ticked under it) and a comparison (its Total is, see
[Picking what the Total is of](#picking-what-the-total-is-of)). Both ask the same
question — what would these figures be if only these rows counted — and neither
can answer it by arithmetic on the columns: a percentage does not add, and
resistance, crit rate and accuracy are ratios of hit counts. The one place that
answers it is `app/damage_subset.rs`. It pools the hits of the rows that are
left and puts them back through the pass `DamageGroup::recalculate_metrics`
makes over a branch, so what comes out is what the analyzer would have said
about a group holding exactly those rows.

```
group.sub_groups()
   │  drop the rows that are out       (subset_hits, player_damage_without)
   ▼
Vec<Hit>
   │  DamageMetrics::calc_and_apply_delta            (subset_group)
   │  DamageMetrics::recalculate_time_based_metrics(metrics_duration(..))
   ▼
DamageGroup { hits: Hits::Leaf(..), .. }
```

| function                          | answers                                                                         |
|-----------------------------------|---------------------------------------------------------------------------------|
| `subset_hits`                     | the kept rows' hits, pooled, or `None` when none of them are there at all        |
| `subset_group`                    | a `DamageGroup` standing for a pool of hits, every metric recalculated from them |
| `player_damage_without`           | one player's outgoing damage without the named rows                             |
| `player_heal_without`             | the same for one heal pool, from `HealTick`s                                     |
| `damage_of_types` (`TypeFilter`)  | the tree rebuilt from what was dealt in the picked damage types                  |
| `metrics_duration`                | the seconds a rebuilt metric is divided by                                       |

What holds across both callers:

- **The result is recalculated, never subtracted.** The one thing that is *not*
  recomputed is `damage_percentage`: it stays a share of the combat's whole
  outgoing damage (`Combat::total_damage_out`), because the column means the
  same filtered or not — how much of the fight this is.
- **An absent combat is `None`; a player who ticked everything off is zero.**
  `subset_hits` and `damage_of_types` answer `None` when the rows are not there
  at all, and the comparison leaves that column empty and off the chart — a zero
  would read as a run that did nothing rather than one that flew something else.
  `player_damage_without` and `player_heal_without` always hand back a group,
  zeroed when every row is out: that player is still on screen with every tick
  box they had, and one click brings the figures back.
- **A rebuilt group keeps every row under it**, ticked and unticked alike: its
  `sub_groups` are the whole of the original's. They are what the ticks are
  *of*: dropping the unticked ones would take their tick boxes off the screen and
  leave the row above without the count that tells all/some/none apart.
- **Each pool is divided by the duration the analyzer divides it by** —
  `Player::combat_time` for outgoing damage, `Player::active_time` for healing,
  both through `metrics_duration`. The charts' `combat_duration_seconds` is a
  different question and would state a DPS nothing else in the program agrees
  with.
- **Percentages down a rebuilt tree are set by hand** (`set_child_percentages`):
  the analyzer's own pass is `pub(super)`, and a rebuilt group has nobody to have
  set them. The top row's share is of the whole fight, each row below of its
  parent, which is what the analyzer states.
- **A picked type is applied before the ticks**, since the type decides what the
  rows even are: `DamageTab::kept_damage` filters by type first and reads the
  ticks over what is left. (The comparison reaches the same end by two different
  routes — see [Which rows are on screen](#which-rows-are-on-screen).)

**The main window's side of it.** `RowTicks` (`main_tabs/tables/metrics_table.rs`)
is the tick column plus the two buttons in the `Name` header, and the tabs own
the state it edits:

| state                | owner                          | what it is                                                     |
|----------------------|--------------------------------|-----------------------------------------------------------------|
| `excluded`           | `DamageTab`, `HealTab`         | per player, the rows that are out — one tick tree each          |
| `hide_unticked`      | `DamageTab`, `HealTab`         | the `👁`: unticked rows off the screen, out of the figures either way |
| `types`, `all_types` | `DamageTab`                    | the `☰ Type` picker; `HealTab` passes `all_types: &[]`, healing having no damage type |

| decision | why |
|----------|-----|
| the ticks are keyed by `NameHandle`, not by the name | a grouping rule can give a group the name of an ability it collects, and then two different rows read the same; ticking one would take both. The comparison keys by name instead — it aligns its runs by name, so a handle from one combat means nothing in the next |
| one tick tree per player | two players who both flew a Phaser Beam Array can have it ticked off for one and in for the other |
| ticks only at two levels | `RowTicks::show_cell`: the player's row carries the tri-state tick that stands for all of theirs, the rows directly under it carry their own, deeper there is none. A branch's hits are the whole branch's, so a row goes in with what it is part of |
| the table and the chart are built from one function | `DamageTab::rebuild` feeds `kept_damage` to both, so a chart cannot end up drawing rows the table has taken out. `MetricsTable::take_state_from` carries the open tree and the sort order across that rebuild |
| `MetricsTable::new_base` takes a `Cow<G>` | the unfiltered case — nothing ticked off, no type picked — borrows the analyzer's own group and copies nothing |

Open question: `excluded` is keyed by handles from the open combat, and
`MainTabs::update` does not clear it when another combat arrives, so ticks made
on one combat land on whatever rows happen to hold those handles in the next.
`types` does not have the problem (it holds type names). Nobody has decided
whether the ticks should be dropped on a combat change or translated through the
names.

### The numbers that were chosen — `app/tuning.rs`

Sizes, limits and the room the window leaves for things live in one module, with
the reason each has the value it has. A number that falls out of the code — an
index, a divisor, a count — stays where it is used; a number settled by
measuring the program or by taste goes here, so a maintainer has one file to
open rather than a grep to run.

| what | value | changing it |
|------|-------|-------------|
| `ROW_HEIGHT`, `HEADER_HEIGHT` | 25.0 | the combats table's rows |
| `PANEL_MIN_WIDTH` | 260.0 | how far the panel can be dragged in before the table is a column of ellipses |
| `PANEL_AUTO_WIDTH` | 1200.0 | how wide it will size *itself* to fit its table before it stops and scrolls |
| `PANEL_MAX_SHARE` | 0.75 | how much of the window the reader may **drag** it across — the ceiling the panel does not set for itself |
| `CELL_SPACING` | 3.0 | the gap either side of a cell in that table |
| `PLAYER_PICKER_WIDTH` | 130.0 | the "whose figures" picker in a comparison |
| `BADGE_PADDING`, `ARROW_SIZE` | 4.0, 14×14 | a run's number badge, the fold-out arrow |
| `DEATHS_MENU_WIDTH` / `_HEIGHT` | 230.0 / 260.0 | the deaths checklist popup |
| `DEALT_BY_MENU_WIDTH` | 360.0 | the what-dealt-the-damage checklist; wider because a full weapon name is longer than a handle |
| `PICKER_MIN_WIDTH` | 60.0 | the floor `fitting` squeezes a filter picker to |
| `JOB_WINDOW_WIDTH` | 260.0 | the window that reports clearing the log |
| `MAX_NOTE_CHARS` | 50 | re-exported, not defined here: it truncates what is **stored**, so it lives with the store that enforces it (`settings::CombatNotes::set`) |

`note_width(ui)` is the one *rule* in there rather than a raw number:
`glyph_width('0') × MAX_NOTE_CHARS × NOTE_WIDTH_SLACK`, measured from the font in
use so it holds at any UI scale. Both places that show a note ask for it — the
field under the tabs where one is written, and `CombatColumn::Note`, which
**reserves** it whether or not there is a note to show. Sized to its rows the
column was a sliver on a log nobody had written in, and the first note anybody
wrote moved every column beside it.

Measured cost: **440 points** of panel width at the default scale
(`print_column_widths`, the last figure in each row it prints). That is most of
the headroom `PANEL_AUTO_WIDTH` had: with a run from the ladder in the list —
which adds the column its `✕` sits in — and a comparison being picked, the
panel reaches the cap and its table scrolls sideways. Anything that has to be
photographed beside the panel no longer fits at 1280×720, which is why
`demo/screenshots.sh` folds the panel away before shooting `ladder-run`.

The slack is a judgement, not a guarantee: the face is proportional, so fifty
`M`s are wider than the room reserved and would still push the column out. Fifty
characters of prose fit, which is what a note is.

### Saying what the thread is doing — `app/job.rs`

`is_busy` (an `AtomicBool`) is enough for a refresh: it takes as long as it
takes and cannot be interrupted, and the toolbar hourglass is the whole of what
there is to say. Clearing the log is not that. It reads every kept fight out of
the file, replaces the file and reads the whole thing back, and until that
finishes **the window is showing a list of fights that no longer exist**.

`JobStatus` is an `Arc` of atomics shared with the drawing thread, read once per
frame (`AnalysisHandler::job_progress`) rather than sent down the info channel —
the worker only reaches that channel between instructions, so progress would
arrive in one burst at the end.

| `Phase` | counted | cancellable | why |
|---------|---------|-------------|-----|
| `CopyingKept` | yes, `done`/`total` fights | **yes** | nothing has been written; giving up leaves the log as it was |
| `RewritingLog` | no | no | `rewrite_file` replaces the file in one step (temp → `sync_data` → `rename`); there is no half way to stop at |
| `ReadingLogAgain` | no | no | this is what puts the new list on screen; stopping it leaves the window on a log that no longer exists |

`total == 0` is what makes the window draw a spinner instead of a bar it would
have to make up. The cancel flag is checked by the worker
(`JobStatus::cancelled`), not by the button: a press outside `CopyingKept` is
kept but not acted on.

**The status is cleared by the run loop**, beside `set_is_busy(false)`, not by
`keep_combats`. Both of that function's aborts — a fight that cannot be read out
of the log, a cancelled deletion — return early, and clearing it where the
phases are set would leave the window holding a bar for work nobody is doing.

Two things follow from a deletion being in flight:

| what | why |
|------|-----|
| the combats list is drawn disabled (`CombatsListView::locked`) | a fight is asked for **by its place in the list**, and the list on screen is the one from before the rewrite. A second delete, or a double-click, would hand the analyzer positions that mean something else by the time it reads them |
| the window keeps repainting (`request_repaint_after`) | nothing is sent from the thread during a phase, so the progress would otherwise stand still at whatever the last click drew |

The rest of the window is left alone deliberately: reading the fight already on
screen is safe, so this is a plain `Window`, not a `Modal` with a backdrop.

Covered by tests in `app/analysis_handling.rs` that run a real deletion against
a synthetic log in a scratch directory: a rewrite that keeps a subset, deleting
**every** fight (the empty-log case), an index the list no longer holds, and a
cancel — each asserting the log's bytes and that the context still reads it
afterwards.

### The list of fights — `app/combats_list.rs`

One table of combats, drawn in a side panel and used for everything that picks a
fight. There is no second list anywhere: the compare view carried a picker of its
own until 2.5, and two lists of the same fights disagreed about which of them was
filtered how.

What travels from the analysis thread is `CombatSummary`
(`analyzer/combat_summary.rs`), one value per fight — name, identifier, map,
content type, environment, difficulty, solo, start, duration, the players with
their DPS and how often each was killed, and what dealt the damage — sent as
`Arc<[CombatSummary]>`. It replaced six `Vec`s indexed alongside each other,
where one list left behind read the wrong entry for every combat after it.

`CombatSummary::abilities` is the one field that is not a column of the table:
it is `Combat::abilities`, shared rather than copied, and is what lets the list
be searched and narrowed by what was flown. Two things fix where it is worked
out:

- **In `Combat::update`, not in `summary`.** A refresh — several a minute, with
  auto-refresh on — builds a summary for every fight in the log, while the tree
  behind this changes only when the fight itself does. Measured on 26 real
  fights: 156 µs to walk the trees, and the 91 distinct names came to 2 KB, so
  the cost is small either way; the point is that it does not grow with the log
  on every tick.
- **Branches only, never leaves.** `Player::add_damage` inserts the target at
  index 0 of every grouping path, so the deepest segment of the tree is who was
  hit and everything above it is what did the hitting. Taking every row would
  offer Borg Spheres beside the beam arrays in a menu meant for builds. The
  regression test is `a_combat_says_what_was_fired_in_it_and_not_what_at`.

`PlayerSummary::deaths` is the same count `Combat::total_deaths` adds up over
everyone (`player.damage_in.kills`), kept per player because the list filters by
it.

**A fight is named by `start`.** Indices are only ever used to ask the analyzer
for a combat; anything the list has to match — a tick, a fold-out, the row a
comparison's slot belongs to — uses the start time, because the list is live (a
fight with no damage in it is dropped as it grows) and because a run off the
ladder is not in the analyzer's list at all.

| what | held in | keyed by |
|------|---------|----------|
| ticked for deletion | `CombatsPanel::to_delete` (`FxHashSet`) | start |
| ticked for a comparison | `CombatsPanel::to_compare` (`Vec`, in tick order) | start |
| folded-out player lists | `CombatsPanel::unfolded` | start |
| the run each comparison slot is of | `ComparisonSlot::start` | start |

`to_compare` is a `Vec` and not a set because its order *is* the numbering: the
badge a row carries is its position in it, and the comparison is built in that
order, so its columns and colours follow the order the reader ticked.

The panel has three modes on one mechanism — browse, `Clearing`, `Comparing` —
and which one is on is **asked of the window every frame** (`CombatsListView::comparing`)
rather than remembered: copied at the click, folding the list away left the panel
browsing while the window was still comparing.

Decisions worth keeping:

| decision | why |
|----------|-----|
| ticks are pruned **per mode**, not by one rule | `Clearing` prunes `to_delete` to what is on screen: that button rewrites the log irreversibly, so nothing a filter is hiding may go with it. `Comparing` prunes `to_compare` only to what the log still holds, because building a comparison out of a long log takes more than one search — tick two Krenim runs, narrow to something else, tick a third — and pruning by the filters unticked the earlier ones as the reader worked. Nothing is at risk there: a comparison of runs not on screen is exactly what was asked for. `ListCounts::hidden` says how many are out of sight, since the rows cannot. The runs off the ladder count as present under both rules — they are rows of this list, and the filters do not reach them |
| columns of short words have a fixed width (`CombatColumn::widest`) | so the same column is the same width in every list, and a column of four-letter words does not take as much room as the map name beside it |
| the panel is exactly as wide as its table | `fitting_width` measures the table (`table::table_content_width`) and the panel is pinned to it until the reader drags the edge, after which their width is remembered and only a drag changes it — read back every frame, an empty table (a log still being read) overwrote it |
| widening *itself* and being *widened* have different ceilings | `fitting_width` stops at `PANEL_AUTO_WIDTH` (a fixed 1200, the longest map name beside every other column): nobody asked for a list that swallows the window. `draggable_max` — what the reader may pull it to — is `PANEL_MAX_SHARE` of the window instead, so a wide screen gives a wide list and a laptop does not pretend to. A fixed ceiling did both jobs and was a cage on a 2560-wide screen, where the point of dragging it out is to have the note column and a team's players open beside the fights. Measured on a 1900-wide window: the panel is drawn 1421 px across, where the fixed ceiling stopped it at 1200 |
| the fold-out arrow is always drawn, invisible where there is nothing to fold | `Ui::add_visible` keeps the geometry identical; room measured out beside it instead was room of a different size, and the column drew two points wider or narrower depending on which rows were in it |
| a run's number is a badge, not coloured text | several series colours vanish into the blue of a picked row; `theme::badge_colors` fills a patch with the run's colour and picks black or white for the number, taking the fill a shade further where neither reaches 3:1 |

#### The filter menus — `app/combat_filter.rs`

`CombatFilter` is the row of pickers above the table. It is asked about one
`CombatEntry` at a time — a borrowed view of a `CombatSummary`, built through
`From`, so nothing is copied per frame and the two cannot drift apart.
`CombatsPanel::matches` asks it per combat; `CombatsPanel::show_contents` hands
it the whole list as `&[CombatEntry]` so each menu can work out what to offer.

| part | what it asks | empty value |
|------|--------------|-------------|
| `solo` | one player in the log — the ladder's test, `Combat::is_solo` | `None` |
| `environment` | the detected map's curated environment (Space, Ground, …) | `None` |
| `difficulty` | `DifficultyFilter`; its `Unknown` catches a map whose tier did not resolve, which would otherwise be invisible under every setting | `Any` |
| `map` | `CombatSummary::base_name` — with the `[TFO]` prefix, since that is what naming rules are written against | `None` |
| `deaths_of` + `deaths` | a fact about the *players* in the fight, not about the fight: which handles, and which of the two questions they are being asked | empty set |
| `dealt_by` | what has to have dealt damage in it, by the name the damage tree gives it (`CombatSummary::abilities`); several are `and`ed, since a build is remembered by a pair of things | empty set |

Four of them narrow by what a fight **was**; the deaths menu narrows by how it
**went** and `dealt_by` by what was flown in it, and those two are the ones whose
answer depends on more than the combat's own columns.

Every menu offers only what the others leave reachable — `options(combats,
dimension)` re-runs the filter with that one dimension cleared — and
`drop_impossible_choices` gives up a choice the rest have made unreachable. The
invariant: **no combination reachable through the menus leaves the list empty**,
with one deliberate exception below.

A picker with nothing to offer is **drawn disabled, not hidden**
(`Ui::add_enabled_ui`, with a `disabled_hover` saying why): the size picker
where every fight on screen was fought the same way, the deaths menu where
nobody answers its question. They used to be left out, and a picker that comes
and goes moves every picker beside it — the row is read by where things are.
The cost is that the combo box then sits in a child `Ui` whose id egui chooses,
so `show_deaths` writes its popup's id into `Ui::data` under
`deaths_popup_key(id)` for anything outside that needs to find it.

#### The deaths menu

A checklist of handles rather than a picker, because the question is often about
more than one player — a team's clean runs — and a tick box says "and this one
too" where a drop-down says "instead of that one".

`deaths_of` is a `BTreeSet<String>` of handles; `deaths` is a `DeathsFilter`
saying which way they read. A handle answers for a fight when it is **present
in it** with a death count the direction wants (`DeathsFilter::matches`); how
several handles add up is the direction's too (`DeathsFilter::matches_all`):

| `DeathsFilter` | keeps | set by |
|----------------|-------|--------|
| `Without` (default) | fights **every** ticked handle is in with `deaths == 0` | browsing, and while a comparison is being picked |
| `With` | fights **any** ticked handle is in with `deaths > 0` | `PanelMode::Clearing` |

The quantifier turns round with the direction, and that is the point of it: the
two are complements. Ticking a group, `Without` is "the runs that went perfectly
for all of them" and `With` is "the runs somebody has something to say about",
so between them they split the fights those players were all in. `matches_all`
holds both, and special-cases the empty set — `all` over nothing is true and
`any` over nothing is false, so a menu with no ticks in it would otherwise hide
the whole log the moment the panel started clearing.

The direction is not a control of its own: `CombatsPanel::show_contents` sets it
from the mode each frame and bumps `filter_generation` when it changes. Clearing
the log is a list of fights **to delete**, and the fights worth deleting are the
ones somebody died in — the same ticks, asked the other way round, so the list
is always showing what the mode acts on.

Four decisions sit behind the rest of it:

| decision | why |
|----------|-----|
| `Without` `and`s the ticks | "no deaths of @me and @friend" is one question about one run they both had a clean pass at. `or` there would answer a question nobody asks |
| `With` `or`s them | one death by one of them is a run that did not go well, and that is what is being cleared out. It also means this direction **cannot** come back empty: every offered handle has fights behind it, and the union keeps them |
| a fight the handle was not in does **not** pass, either direction | the menu asks how *their* runs went; a run without them is not an answer. Under `With` it also stops a fight being lined up for deletion because a ticked player was absent from it |
| the direction follows the mode instead of being a third state | a checkbox for "invert" is a second thing to notice; the box's own label and the line above the list already say which question is being asked — including with nothing ticked (`Any deaths` / `All fights`), which is the moment the change is easiest to miss |

Turning the menu round re-reads who it can offer: `options` collects the handles
that answer the *current* direction, so a player who never died is not offered
while clearing, and `drop_impossible_choices` gives up their tick rather than
leaving it holding an empty list.

Entering `Clearing` ticks **nothing**. It used to seed `to_delete` with every
fight on screen but the newest; a pre-ticked list makes unticking-to-safety the
work, on a button whose next press rewrites the log, and turning the deaths menu
round would have seeded it from a list that no longer means the same thing.
`Select all` covers the bulk case from the safe end.

`Without` is the one filter here that **may leave the list empty** — the
exception to the invariant above. `and`ed ticks the reader made deliberately are not
something to undo behind their back, so a set of handles with no clean run
between them narrows to nothing and the footer count (`ListCounts::text`) says
so until one is unticked. `drop_impossible_choices` still drops a handle that
survives nothing at all under the *other* menus, which is the case the cascade
exists for (a refresh, a deleted fight) rather than a choice the reader made.

The rows are ordered by how many fights on screen each handle answers for
(`by_fights_matched`), which floats the log's owner to the top without the
filter being told whose log it is. The popup is a `ComboBox` with
`PopupCloseBehavior::CloseOnClickOutside` — a tick is not a choice made and done
with — under a wrapped `deaths_prompt` line saying what the ticks do, since a
column of handles does not say it and the box is too narrow to. The label is
wrapped explicitly because a popup lays its contents out with wrapping off
(`TextWrapMode::Extend`), which would widen the whole menu to one long line.

The text in the search box lives in `Ui::data`, not in the filter: it narrows
the *menu*, and a filter that changed as it was typed in would have the table
re-measured (`filter_generation`) on every keystroke.

#### The menu of what dealt the damage

`show_dealt_by` is the deaths menu's shape applied to `CombatSummary::abilities`
— a checklist with a search box and the two buttons — for the same two reasons:
the question is usually about a *pair* of things (the weapons a build is
remembered by), and a log holds more names than a menu can be read down. The
rows are ordered by `by_fights_matched` as well, so what the reader flies most
leads the list. It is a separate function rather than a shared widget: the two
menus are alike today, but the deaths menu carries a direction that turns its
quantifier round and this one does not, and folding both into one widget would
put that difference inside it.

The ticks `and`: `matches` requires **every** ticked name to be among the
fight's. It therefore shares `Without`'s exception — two things never flown
together narrow to nothing, and `drop_impossible_choices` only gives up a name
that nothing on screen fired at all.

It reads what **anyone** in the fight fired, not only the reader: `abilities` is
collected over every player, so a team-mate's weapon puts a fight on the list.
Deliberate — the alternative needs the set kept per player and answers a
different question in a duo log, where the analyzer cannot always say whose log
it is (`detect_log_owner`).

`DEALT_BY_MENU_WIDTH` is wider than the deaths menu's: a real weapon name runs
to "Omni-Directional Trilithium-Enhanced Phaser Beam Array", and a name wrapped
over two lines beside a tick box cannot be read down a column.

The search box in the *panel* (not this menu) reads these names too, through
`contains_ignore_case` — a case-blind `contains` that allocates nothing, because
`CombatsPanel::visible` runs over every fight on every frame and a
`to_lowercase()` per name there would copy the log's whole ability set sixty
times a second.

### Comparing several combats — `app/compare`

`CompareView` (`app/compare/mod.rs`) is the table and nothing else: the fights it
is of are ticked in the combats list, and every change of those ticks rebuilds
it. `ListAction::Compare` carries the ticked start times; `App::compare_fights`
splits them into runs it holds already and fights the analyzer has to be asked
for (`Instruction::GetCombats`), remembers the order in `App::pending_compare`,
and `App::build_comparison` puts the two together in that order once the answer
arrives.

Rebuilding rather than dropping a slot is deliberate: numbering from one each
time is what keeps unticking one fight and ticking another from walking the
numbers — and the colours with them — up and up.

What the list needs back from a comparison is `CompareView::slots()`:
`ComparisonSlot { start, player }`, one per run. The number and the colour are
the list's own (see above); only *whose figures are being read* is the
comparison's to say, and `Comparison::set_player` takes a start time and a
handle to change it.

### Runs from the ladder — `App::ladder_runs`

The magnifier in the Ladder window (`upload/records.rs`) fetches a run into a
scratch file and hands the path to `App::open_ladder_run`, which asks for it with
`Instruction::ReadOneLog`. The answer is kept as a `LadderRun { path, combat,
summary }` and shown as a row at the top of the list, in `Palette::busy`, with a
`✕` that drops it. Several can be open at once.

Until 2.5 a run *replaced* the analyzer's log for as long as it was on screen.
Everything that had to be carried across that switch — the reader's own fights,
captured beforehand; a third log composed from the run and the fights it was
compared against; a mode to be in and a way out — meant the same fight had three
different indices depending on which of the three logs was being counted, and
every bug in the feature was one of those three confused for another. Holding the
run beside the log removed the class.

| what a run is not | why |
|-------------------|-----|
| uploadable | it is already on the ladder, and it is somebody else's fight (`App::showing_ladder_run` gates the Upload button) |
| cut out of the reader's log when saved | it *is* a log of one fight — `App::save_shown_combat` copies the file it was fetched into |
| filtered by the list's menus | it is not a fight out of the log those menus narrow; it leads the list whatever the headings sort by |

What the magnifier does is split between the press and the answer, and the two
halves are deliberate:

| when | what | why |
|------|------|-----|
| at the press (`App::open_ladder_run`) | `CombatsPanel::open` | reading the log takes a moment, and the panel opening is what answers the press. With the list folded away, adding a run to it changed nothing anybody could see |
| when the fight arrives (`AnalysisInfo::OneLog`) | `suggest_filter`, then `open_combat` | the run goes on screen because that is what the button says it does — it was pressed on a row of its own, and a row added to a list for the reader to find is a step the label already promised away. The filter is pointed at the reader's own runs of the same map and level, which is what a fetched run is nearly always fetched for |

Pressing it on several runs leaves the last one on screen and the rest a
double-click away in the list.

One thing the ladder window must be told: which runs are already open
(`Records::show(.., already_open)`), so the magnifier on one of them is drawn
spent and takes no click. The click used to land even on the greyed label, and a
second press threw away the fetch already running.

#### What a selected combat costs

Nothing caps the selection: there is no maximum, and none of the two limits
below is enforced. What gives way instead is stated in the list's footer by
`compare::selection_hint` (`MANY_COMBATS`, `COLORS_RUN_OUT_AT`), because both
limits are gradual:

| past | what happens | why |
|------|--------------|-----|
| 8 combats  | chart line colours start over | `theme::series_color` cycles a palette of eight |
| 50 combats | a word about build time and width | a column per combat per metric |

`AnalysisContext::get_combats` deep-clones each `Combat` (its `HitsManager`
included), and `build_series` copies the hits of every tree node it builds —
`Values::Branch` is a range into the manager, but `SeriesData` holds a
`Vec<Hit>`, so a combat's hits are copied once per tree level.

Measured on a real log (18 combats, release build): `Hit` is 40 bytes, the
heaviest run — a 7½-minute Infected Space Elite — carries 24 673 hits, and one
such combat in a comparison costs **≈ 3.4 MB** (1.0 MB of clone, 2.4 MB of
series copies). All 18 at once came to 26 MB. Holding `Values<Hit>` in
`SeriesData` and resolving it against the slot's manager at chart time would
remove the 2.4 MB share, but at that scale it buys little and the charts have no
automated coverage to catch a mistake with; the copies stay.

#### What a big comparison does to the layout

The compare view is drawn straight into the central panel; nothing around it
scrolls vertically. The table scrolls sideways on its own
(`ScrollArea::horizontal`), so more columns only ever means more scrolling. Two
panes share the height — the table and the chart — with one draggable boundary.

There used to be a third: a legend, one row per combat, which at 34 runs filled a
720-point window and pushed the table and the chart past the bottom edge. It is
gone; which runs a comparison is of, in what colour, under what number and read
for which player is said in the combats list, on the rows they were ticked on.

The tick and the `Name` column do not scroll away with the rest: this table asks
for `Table::frozen_columns(2)`, so however far right a reader drags a
thirty-combat comparison, every row still says what it is of. See "The tick and
the Name stay on screen" above for how that is drawn. The averages toggle
remains the other answer to a table too wide to read — it replaces the columns
rather than pinning any.

**A heading can stand over a group of columns.** `TableRow::spanning_cell` draws
one cell across several, which is what a comparison's headings use: a run's
value and its difference against the reference are two columns so that both line
up, but they are one metric of one run and take one heading. The group's columns
keep the widths their numbers need; only a heading wider than the group hands
the surplus to the group's first column — and it claims that width on *every*
frame, not only when it does not fit. Claiming nothing while it happened to fit
let the column shrink back to its numbers on the next frame, and the width
oscillated (`a_spanning_heading_widens_the_group_under_it` pins it). The width a
heading needs is returned by the closure rather than read off `min_rect`: a
heading is laid out without wrapping, and text drawn past its rectangle never
reaches `min_rect`.

No rule is drawn between columns of a group (`ColumnState::merged_with_next`,
cleared by `State::ungroup` at the start of every frame so a table that stops
grouping does not keep the last frame's groups). A rule through the middle of a
heading is what makes one heading read as two, which is what the split looked
like even once the heading spanned both columns.

**A column index is not a slot index.** `Comparison::slots` is every run the
comparison was built from, in the order they were picked; `numbers` maps a
*column* to the slot it holds, and `columns_in_play` puts the reference first.
Anything read per run — the note, the number, the colour, `CompareNode::dps` —
has to be indexed by the right one of the two. They were the same number while
columns were slots in order, so mixing them cost nothing; making the reference
lead broke that, and a column was labelled with the first run's note while
`⚖ vs rest` measured a combat nobody had picked. `note_of_column` and
`number_of` take a column and do the mapping; `CompareNode::impact` takes a
column, since a node holds its figures per column.

**The comparison's headers are the main window's headers.** A column header is
three lines — the metric, the combat's number, the note — and only the lines
naming the combat take the click (`show_header_cell`), drawn with the same
`draw_cell_visuals` fill and the same `show_sort_marker` placement as
`MetricsTable`. The metric's name spans its whole group of columns, so lighting
it up said nothing about which column was about to order the rows. The header's
height comes from `ui.text_style_height` rather than a hand-counted constant: at
17 points a line, the note line had its bottom half cut off by the first row.

**A table scrolls itself, both ways, and draws its header last.**
`custom_widgets::table` used to scroll only vertically and be wrapped in a
`ScrollArea::horizontal` by every caller. That put the vertical bar in the wrong
place: with the horizontal direction disabled and auto-shrink off, egui sizes
the inner rect as `inner.max(content_size.x)`, so the bar was pinned to the
right-hand edge of the *table* — hundreds of points off screen on a wide
comparison — and with the solid (non-floating) bar style the cross range came
out inverted and nothing was drawn at all.

`Table` now uses one `ScrollArea::both`, so both bars sit at the edges of the
view. The header cannot live inside that area or it would scroll off the top, so
the call order is inverted:

```rust
Table::new(ui)
    .header(height)              // keeps the room
    .body(ROW_HEIGHT, |t| { … }) // draws the rows, settles the offset
    .header_row(|r| { … });      // draws the header into the kept room
```

The room `header` keeps is the narrower of the columns' own width and the width
of the view — never the space on offer, and never wider than what is on screen. The overlay sizes its window to what its table asks for,
so a header that took the available width grew the window, which then offered
more — the overlay ran away across the screen. Reserving the columns' full width
instead pushed the scroll area past the right-hand edge on a wide comparison,
and took the vertical bar with it; hence the narrower of the two. `HeaderSlot::header_row` shifts
the header by the offset the body settled on *this* frame, clips it vertically
to that band and horizontally to the view. Drawing the header first —
the obvious order — could only ever use the previous frame's offset, and the
headings would lag behind their columns while the table was dragged. The two
closures also cannot be alive at once: both borrow the table's own state, which
is the other reason `header` takes no closure.

**A scrolling list must not be wider than its pane.** Every vertical
`ScrollArea` in the program carries `auto_shrink([false, true])` so its bar sits
at the edge of the pane rather than against the longest line in it. That only
holds while the content fits: with `direction_enabled[0] == false` and
`auto_shrink[0] == false`, egui sizes the inner rect as
`inner.max(content_size.x)` (`scroll_area.rs`), so one over-long line widens the
whole area and carries the vertical bar off the right-hand edge with it. That is
what hid the bar of the comparison's own list of runs, back when it had one. Any
label
that can outgrow its pane is `Label::truncate()`d — except in the combats list,
where nothing wraps or truncates (`TextWrapMode::Extend`): a cell that wraps
asks for less width than its text needs, and the panel sizes itself to its
table, so a long map name would have folded and the panel settled around the
fold.

#### Picking what the Total is of

The table's first column is a tick per row, and the Total row is added up from
the ticked ones only. `Comparison::excluded` holds the names of the rows that
are out; `refresh_total` rebuilds the Total row — its cells, its averages, its
chart series and its name — whenever that set changes.

Only the rows directly under Total carry a tick. A branch's hits are the whole
branch's (`Values::Branch` is a range over the slot's `HitsManager`), so a row
goes in with everything under it; a tick deeper in the tree would mean re-adding
every branch above it on every click, for a granularity the damage tree already
expresses as a row of its own.

Per slot, the rows named in `Comparison::excluded` are dropped and the rest
pooled and recalculated by `app/damage_subset` — `subset_hits`, `subset_group`,
`metrics_duration(&player.combat_time)`, described in
[Reading part of a tree](#reading-part-of-a-tree--appdamage_subset) along with
the invariants that hold there. The synthetic group it hands back is fed to the
same `build_row` and `build_series` the tree is built with, so a filtered Total
carries deltas, averages and a chart series like any other row, and nothing
downstream knows it was filtered.

| decision | why |
|----------|-----|
| with nothing excluded the row is rebuilt from `player.damage_out` instead | float addition is not associative, and an unfiltered Total should be the analyzer's own figure to the last digit rather than the pieces added back in another order |
| the ticks are held by row name, not by node id | a column change or another player rebuilds the tree and hands out fresh ids; the reader's selection has no reason to survive one and not the other |
| a tick is not also a chart selection | the tick sits inside a `selectable_row`, so it clicks the row as well. `CompareNode::show` drops any click whose pointer landed in the tick cell (`show_tick` returns its `Rect`) — not only one that changed a tick, since aiming at a box and missing it by two points would otherwise chart that row |
| the row is renamed `Total (k of n rows)` while filtered | the one way this can mislead is a filtered figure read as the run's own DPS — on screen and in the exported sheet alike |

The `👁` toggle in the `Name` header (`Comparison::hide_unticked`, `is_hidden`)
only takes the unticked rows off the screen; they are out of the Total either
way. Neither it nor the ticks are persisted: `CompareSettings` holds the
columns, the breakdown and the averages, and a fresh `Comparison` starts with
every row ticked.

#### Which rows are on screen

Three filters decide it, `and`ed in `is_hidden`, and all three apply only to the
rows directly under Total — the level the ticks are at, and the level a reader
compares builds at.

| filter | state | what it asks |
|--------|-------|--------------|
| `👁` in the `Name` header | `hide_unticked` | only the rows the Total is added up from |
| `☰ Type` in the `Name` header | `types` | only the rows that dealt one of these damage types |
| `Δ Spread` in the toolbar | `show_differences`, `difference_measure`, `share_threshold` / `dps_threshold` | only the rows the combats disagree over |

The type picker is **not** a view filter: picking a type rebuilds the tree from
a copy of the player's damage holding only what was dealt in it
(`damage_subset::damage_of_types`, kept per slot in `Comparison::of_type` and
reached through the local `of_type`). So `Polaron Beam Array` under `Cold` shows
the 60k its Frostbite proc did, not the 4.3M the beams did around it, and every
column of that row — DPS, resistance, criticals — is of the proc, having been
recomputed from its hits. Which level of the tree that rebuild happens at, and
why the percentages have to be set by hand afterwards, is in
[Reading part of a tree](#reading-part-of-a-tree--appdamage_subset).

`CompareNode::damage_types` is the union of `DamageGroup::damage_types` over the
slots. The analyzer already keeps `Shield` out of a group that has a real type
(`add_damage_type_non_pool`) — the log carries no energy type for a hit on
shields, only for one on hull — so a row's types are its weapon types, and a
group holding several weapons carries all of theirs. The picker offers only what
the comparison actually holds (`all_damage_types`).

A difference is `spread`: the row's largest value across the combats less its
smallest, **counting a combat that does not have the row as zero**. That zero is
the point — a row flown in two runs out of five is the difference being looked
for, and treating the absence as missing data would rank it as agreement. What
"value" means is the reader's choice, and neither answer is right on its own:

| measure | value per slot | why |
|---------|----------------|-----|
| `Share` | `CompareNode::shares` — the row's damage over the player's whole damage in that combat, so the threshold is in percentage points | a shorter or weaker run does not read as a different build in every row at once |
| `Dps` | `dps.all` | what the row was actually worth, whatever share of the run it came to |

Each carries its own threshold, from zero up: a number that means something in
percentage points means nothing in DPS, and the bottom of either scale has to
mean "hide nothing". The figure itself is shown in a `Spread` column, so the
threshold is visible rather than an invisible rule the table obeys.

`shares` is worked out in `build_level` against `LevelContext::run_totals` — the
player's whole damage per slot, held still all the way down the recursion — and
is deliberately **not** the `Damage %` column beside it. That column is the
analyzer's `damage_percentage`, which is of the row above; below the first level
the two therefore differ, and a Spread whose scale changed with depth could not
be read across rows, which is the whole point of a column the reader sorts and
thresholds by. At the first level they coincide, the row above being the run.
The filter and the sort only ever act on the first level (`is_hidden` returns
`false` for `parent_depth != 0`, `sort_rows` reorders `total.sub_nodes` alone),
so this changes no threshold and no ordering — only what an expanded sub-row
reports. Under a damage-type filter the denominator is the filtered player group
returned by `parents`, matching what `set_child_percentages` states for the rows
above it.

Two decisions worth keeping:

- **The order does not change.** Rows stay sorted by the reference combat's DPS,
  as they are with the toggle off, so a row known from the full table is where it
  was. The alternative — largest difference first — makes the toggle a different
  table rather than the same one with rows taken out.
- **A row missing from some combats says so** (`missing_from`, "(in 2 of 5)").
  "Flown in two runs out of five" and "flown in all five, unevenly" are different
  findings, and the numbers in the columns do not tell them apart at a glance.

Measured on five runs of one map: at a 3 pp threshold the tree drops from 25 rows
to 9, and at 18.5 pp to the two the runs really differ over — the antiproton
beams of one build and the phaser group of the other.

**The Total is added up from the rows that are ticked *and* on screen**
(`rows_left_out_of_the_total`). A figure the reader has filtered away is not
part of what they are reading, so narrowing to one damage type gives the Total
of that type, and raising the difference threshold gives the Total of what is
left. The two filters therefore reach the Total by different routes: the type
through the tree it is built from, the differences through which rows are
summed.

#### What one combat did differently

Both of these put their column **beside the name**, before the metrics. They
were at the far end, behind every metric of every combat, which on a wide
comparison is a screen or two of sideways scrolling: the reader saw the rows
reordered and no reason for it, which is exactly the report that came back.

`⚖ vs rest` puts a column beside the name saying what each row added to
one combat, or cost it, against the other combats in the comparison
(`CompareNode::impact`, `Comparison::impact_slot`). The rows under Total are
then ordered by how much they weighed either way (`sort_rows`) — the ranking is
the point of the column, unlike the differences toggle, which is a filter and
deliberately leaves the order alone.

The reference is the **mean** of the other combats, and that is not a matter of
taste:

```
impact(row) = dps(row, this combat) - mean(dps(row, other combats))
Σ impact(row) = impact(Total)      exactly, because a mean is additive
```

A median is steadier against one odd run but sums to nothing, and a column whose
figures do not add up to the one above them invites arithmetic that is wrong.
What a median is good for is said separately, in the tooltip:
`CompareNode::typicality` reports `(value − median) / MAD` over the other
combats — the median absolute deviation standing in for a standard deviation,
since a comparison holds a handful of runs and one odd one drags a mean and an
SD far enough to hide everything else. It is `None` when the others agree
exactly, or when there are fewer than two of them to disagree.

A combat without the row counts as zero on both measures: not having flown
something is exactly the difference being looked for.

#### The damage-type summary

`🎯 By type` opens a window of its own (`Comparison::show_type_summary`) holding
one row per damage type and one column per combat, each cell the share of that
combat the type came to. A window rather than another panel: the table and the
chart already divide the screen, and this is read once and put away.

`damage_by_type` walks the tree and **descends until a row has a single type**,
putting that whole row's damage under it (`collect_types`). Descending is what
makes the figure whole: the log gives no energy type for a hit on *shields*,
only for one on hull, so counting log lines by type loses a fifth to a quarter
of the damage to a `Shield` bucket. A row knows what weapon it is, and its
shield damage goes with it.

| case | where it lands | why |
|------|----------------|-----|
| one type | that type | the ordinary row |
| several types, sub-rows below | split among its sub-rows | a group of several weapons is told apart by what is under it |
| several types, nothing below | `mixed` | a proc that deals two types at once and has no rows to split |
| no type at all | `untyped` | the shares are meant to add up to the run, so nothing is quietly dropped |

Each type carries the rows it was built from (`TypeRow::parts`, largest first),
which the window unfolds under it — the question after "these two runs differ on
phaser" is always "on which phaser". A row nested under a group is named with
its path (`Beams › Phaser Array`), since a bare leaf name is not always enough
to place it.

Rows are sorted by `spread` — largest disagreement between the combats first,
since a type every run leaned on equally is the one thing this window has
nothing to say about — and by name where two are equally far apart, the rows
coming out of an `FxHashMap`.

#### Averages

`build_row` returns both shapes of a row in one pass: a `SlotCell` per combat,
and a `Vec<Option<AverageCell>>` — one entry per configured column, averaged
across the slots. The average is always built (a division per column), so
`CompareSettings::show_averages` is a redraw and not a rebuild.

Every combat counts once — never weighted by how long a run was or how much it
dealt, so the column states what the numbers above it average out to.

What a run the row was never flown in counts as depends on the metric, decided
by `CompareMetric::adds_up`:

| Kind | Metrics | Divisor | Why |
|---|---|---|---|
| adds up | DPS, Total Damage, Damage %, Hits, Hits/s, Base DPS | every run of the comparison | in one run the rows come to the row above them, so their averages have to as well |
| ratio | Resistance %, Critical %, Flanking %, Accuracy %, Average Hit, Max One-Hit | the runs that have the row | a run in which an ability never fired has no rate to average in, and a zero would report a collapse that never happened |

The divisor for the first kind is `runs_in_play` — the columns whose player has
a damage tree at all, *not* the column count, since a run the player is absent
from has no figure on the Total either. It is computed once per rebuild and
passed down `build_level` unchanged, so every depth divides by the same number;
recounting per level would make a branch's children sum to something other than
the branch. `Comparison::refresh_total` counts it off the whole trees rather
than off the ticked subsets, for the same reason.

This is a correctness property and not a matter of taste. Measured on a
three-run comparison of one map: with the ratio rule applied to DPS as well, the
ability rows came to 679'617 against a Total of 661'229 — the whole 18'388 gap
being one ability flown in a single run, divided by that run alone. The
regression test is `the_rows_average_out_to_the_row_above_them`.

`AverageCell` carries both counts (`count`, `runs`) plus `over_all_runs`, so a
diluted figure can say so instead of reading as a bad run: the table draws a weak
`count/runs` beside any partial row, `average_tooltip` states what the missing
runs counted as and what the row did in the runs it was in, and the spreadsheet
export — which has no tooltip to hover — leads the averaged metrics with an
`In combats` column (`CompareNode::present_in`).

Averaged columns belong to every combat at once, so in that mode the note line
and the ΔDPS breakdown columns are suppressed (`Comparison::show_table`): both
are about one combat measured against the reference.

The chart follows the toggle too (`average_series`): one line instead of one per
combat. Every combat's hits are pooled onto a single axis — a hit already
carries its offset from the start of its own combat — and every figure is scaled
by `1/runs`, the same divisor the metrics that add up use, so a branch's line and
the Total's line stay on one scale; charting a row against its own runs while the
Total was charted against all of them drew two lines that do not compare. The
charts are linear in the point values (a smoothed sum for the per-second lines, a
bucketed sum for the bars), so the pooled-and-scaled series **is** the mean of
the individual lines at every point, not an approximation. `average_label` says
which runs the line is of ("average over 3 combats, flown in 1"), since a line
drawn at a third of its height cannot show whether the ability is rare or weak.
The window is the longest of the pooled combats, so no hit falls outside it; the
tail is then an average of fewer runs than the head, which is unavoidable when
runs differ in length.

Two consequences worth knowing:

- `PreparedHitValue::hits_count` is `f64`, not `u64`. A hit out of a combat
  contributes a whole 1.0, but a hit inside an average contributes `1/n` —
  without that, the hits-per-second and hits-count charts would draw the runs
  added up rather than averaged.
- The averaged series is built from `PreparedHit` points through
  `PreparedDataSet::base_new` rather than from `Hit`s through
  `PreparedDamageDataSet::new`, because the count only exists on the prepared
  point. `average_series` therefore repeats that constructor's `ValueFlags::
  IMMUNE` filter.

#### The workbook export

`app/export.rs` owns the layout and takes a `&[Sheet]`, one worksheet each. The
compare view hands it one sheet; the main window hands it six —
`main_tabs::export::all_sheets` builds one per tab, named after the tab
(`MainTab::name`, which a test holds to Excel's rules for a sheet name). Both
fill a `Sheet` from the analyzer's groups rather than from the built tables,
since a table cell holds text and a spreadsheet wants a number.
`Comparison::export_sheet` builds the compare view's data.
The damage sheets add the Active column as three numbers (`ACTIVE_COLUMNS`,
placed after `ACTIVE_AFTER`), worked out by `tables::active_of_hits` — the
same function `DamageTablePartData::set_active` uses — at each tab's own gap
(`ActivityGaps`, read off `DamageTab::activity_gap_s` when the file is
written) and against the time each player's DPS is divided by. The sheet is the table on screen minus the deltas — a spreadsheet can
subtract two of its own columns, and a delta arrives as text nothing can
compute with.

| decision | why |
|----------|-----|
| `MetricCell::value` carries the raw `f64` beside the formatted text | a workbook wants a number it can add up, not `"1.2M"` |
| every row of the tree is written, `open` or not, ticked or not | the file is the comparison; a spreadsheet has its own way of hiding rows |
| a filtered Total goes in under its `Total (k of n rows)` name | the file states what its top row is of, since the ticks that made it are not in there |
| a missing value writes no cell at all | a zero would average and chart as a real number |
| the name column is indented with spaces | survives a copy into anything else, unlike a cell indent |
| `Column::decimals` mirrors `CompareMetric::precision` | the file rounds the way the table does |

#### One combat, one name and one colour across a comparison

`Comparison` (`app/compare/compare_table.rs`) keeps the notes of its slots in
`notes`, refreshed from the settings every frame — the chart bakes its series
names in when it is built, so a note written while a comparison is up has to be
noticed and the chart rebuilt for it.

| where             | what it shows                                  | built by                    |
|-------------------|------------------------------------------------|-----------------------------|
| chart series name | `"<slot> — <note>"`, or the slot number alone  | `chart_label`               |
| column header     | metric name / `#<slot>` / note, on three lines | `header_lines` → `LayoutJob` |
| the combats list  | a badge with the run's number, in its colour   | `combats_list::show_number_badge` |

The header is a `LayoutJob` rather than a string because its parts differ in
colour: the **number and the note** are drawn in the
colour of that combat's line on the chart, while what stands between them is
not — the metric name belongs to the whole group of columns, and the identifier
is long enough that a whole row of it in a chart colour reads as a warning.
A combat's colour is `theme::series_color(slot)` — its own, and fixed. The
charts otherwise colour a series by where it sorted (by total, largest first),
which is what the ability rows of one fight want and the wrong thing for
combats: the row ticks under Total change every combat's total, so a colour
taken from that order moved on every click, and moved at random once several
totals were equal at zero. `Comparison::rebuild_diagram` therefore pins each
series with `PreparedDataSet::with_color`, and `slot_colors` states the same
colour for the table without asking the chart. A slot the charted row is absent
from still gets `None`, and its number and note stay in the ordinary text
colour.

The note line is only added when some combat in the comparison carries one, and
the header height follows (`header_height`: two lines of the body font, three
with notes). The table reserves that height before it draws anything, so it is
measured from the font in use rather than assumed — a line taller than the
reserve had its bottom half cut off by the row below, which is asserted in a
test.

### Why eframe/winit, and not SDL3

Parked on 2026-08-02, after it was built far enough to judge. The branch
`experiment/sdl3` carries a working replacement of eframe/winit with a
hand-rolled SDL3 + egui-wgpu driver (`src/platform.rs`, ~360 lines): winit
leaves the dependency graph entirely and the app runs on Linux/Wayland, with
cursors, maximised-state persistence, the window icon and the Windows/macOS
paths still to do.

It is not merged, and should not be without a reason that is missing today. It
trades a maintained window layer for one we own, and until the Windows path
follows it means **two** window stacks side by side. The one real pain — an
overlay that stays above a full-screen game on Wayland — is already solved by
the layer-shell backend (`docs/OVERLAY.md`), which does not touch this choice.
The branch stays as a record; revisit only if winit blocks something users ask
for.

### One place for the look — `app/theme.rs`

Everything about how the app looks is declared in that one module and reaches
the screen through `theme::apply`, which the settings window calls at startup
and whenever the choice changes.

| what                | where                | note                                                                                                                                                                                     |
|---------------------|----------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| the themes on offer | `THEMES`             | one entry per theme: the `Theme` variant, its label, its `Visuals`, its `Palette`. The settings tab lists the registry, so adding a theme is a variant plus an entry — both in this file |
| widget colours      | `Visuals` per entry  | egui's own: backgrounds, strokes, selection                                                                                                                                              |
| the material        | `glassify` + `Glass` | the shape every theme shares: corner radii, the rim on each widget state, the window and popup shadows                                                                                   |
| the app's colours   | `Palette`            | what egui does not know about: the compare deltas, the warning mark, the status/upload marks, and the chart series                                                                       |
| text sizes          | `TEXT_SIZES`         | spelled out rather than inherited from egui, so the sizes are one table                                                                                                                  |

Colour and material are kept apart on purpose. Every entry's `Visuals` function
ends in `glassify`, so the app is made of one material throughout and the themes
differ only in colour — but `glassify` changes **shape only**. It never touches
a fill (`bg_fill`, `weak_bg_fill`, `faint_bg_color`), because those are what set
a drop-down, a text box or a table row apart from the page behind them;
replacing them with translucent panes looks like glass and reads like fog. The
accent it paints a pressed rim with is the theme's own `hyperlink_color`, the
one colour every theme already declares as bright enough for its background.
`a_field_stands_out_from_the_page_in_every_theme` holds that line: a resting
field has to differ from `panel_fill` by at least 15 of perceived brightness.

A corollary for the radius: a checkbox is about 14 points across and shares
`WidgetVisuals::corner_radius` with buttons, so the widget radius stays at 4 —
rounder turns every checkbox into a radio button.

Two things follow from `Theme` being stored in the settings file by variant
name: a variant may be **added but never renamed**, and both of egui's
light/dark slots get the same style — the app follows its own setting, not the
desktop's preference.

Which theme is active is a process-wide value (`ACTIVE`), so `theme::palette()`
works from any call site, including the overlay's separate egui context.

The series palette is eight hues validated as a set — lightness band, chroma
floor, and separation between neighbouring hues under normal vision and under
protanopia, deuteranopia and tritanopia — with a step for a dark surface and a
step for a light one. Past eight the order starts again: how many series a chart
holds is the user's choice, and every chart names its series in the legend and
on hover, so colour is never the only thing telling two apart.

### The colour-blind series

That validation covers **neighbouring** hues, which is what a chart of two or
three series draws. Across the whole eight the ordinary palette does collapse
for a dichromat — its blue against its violet is ΔE 2 under protanopia, its aqua
against its magenta ΔE 5 — and a chart of eight abilities draws all of them.

`Palette::color_blind_series` is a second set for that case, switched on by
`visuals.color_blind_series` in the settings and reaching the charts through
`theme::set_color_blind_series` → the `COLOR_BLIND` flag → `theme::series()`.
The flag sits beside `ACTIVE` and for the same reason: the overlay draws from
these colours in its own egui context.

|                          | ordinary                 | colour-blind              |
|--------------------------|--------------------------|---------------------------|
| worst pair, protanopia   | ΔE 2 (dark) / 16 (light) | ΔE 17 (dark) / 21 (light) |
| worst pair, deuteranopia | ΔE 5 (dark) / 14 (light) | ΔE 16 (dark) / 19 (light) |

Both sets are Okabe–Ito, the published colour-blind-safe eight, with the two
changes our surfaces force: on a dark plate its blue is lightened (2.0:1 against
the "Light Dark" chart plate at its published value) and its black becomes a
light neutral; on a white plate its yellow is replaced by a dark red rather than
darkened, because darkening walks it into the orange — for a dichromat those two
differ only in lightness.

The floors are asserted in `theme.rs`'s tests, which carry a Viénot/Brettel
dichromat simulation and a CIELAB distance, so retuning either palette cannot
quietly undo this. One test states the *relation* — the colour-blind set must be
further apart than the ordinary one — rather than a second absolute number.

Only the series move. `improve`/`worse` and the status marks keep their green
and red: a delta carries its `+`/`-` sign and a mark its word, so colour is not
what carries the meaning there.

## Log files on disk

STO rotates its combat log every hour, on Windows and Linux alike, unless the
game is started with `-NoAutoRotateLogs`: each hour gets a new
`combatlog_<timestamp>.log`. `app/log_consolidation` (the *consolidator*)
joins them into one `combatlog.log` in the same folder, so the overlay and the
combats list see one continuous history. It is on by default
(`AnalysisSettings::consolidate_combatlog`) and works in the folder of the log
the analyzer is reading — `set_analyzer` builds it from the parent of
`combatlog_file`, so a saved fight opened from elsewhere leaves the game's
folder alone until the reader goes back. A rotated file opened directly is
passed as `protected` and is neither merged nor deleted.

Combats carry their byte range in the log (`Combat::log_pos`), which is what
Save Combat and combat deletion slice with — so the merged file has to hold
every source byte exactly once, in order. Everything below serves that.

### One pass

`Consolidator::tick` runs from `AnalysisContext::tick_consolidator`, once when
the analyzer is built and at the start of every refresh — and while merging
is on, the directory watcher turns the game's writes into refreshes, at most
one per auto-refresh interval. A pass:

1. **Cuts off a stray copy first** (`cut_off_stray`, see below). While one is
   recorded and cannot be cut, the pass ends here.
2. **Lists the rotated files** (`combatlog_*.log`, case-insensitive). The one
   with the newest modification time is *active* — the game is still writing
   it; the rest are *complete*.
3. **Merges each complete file, oldest first** (ordered by its first record's
   timestamp; `merge_complete`): appends it from 0, or from the mirror offset
   if it was the active file last pass, then deletes it — but only if its
   length is still what was measured before the copy. A file that grew was
   still being finished by the game; deleting it would lose those lines, so
   the append is undone and the next pass takes it whole.
4. **Mirrors the active file** from the mirror offset to the length measured
   at the start of the copy (`append_verified` → `append_range`). The file
   grows while it is copied; the bytes past that length are the next pass's.
5. **Saves the state** (below) with the new offset.

Every append (`append_range`) is flushed, synced and read back against the
source (`verify_range`) before anything trusts it. On any failure the merged
file is cut back to its length before the append (`roll_back`), so a retry
starts clean.

`roll_back` opens a write handle of its own. The append handle cannot do it on
Windows: std opens append handles without `FILE_WRITE_DATA`, which changing a
file's length requires (std's `OpenOptions` access-mode mapping for Windows), so
`set_len` through it always fails there. That, together with step 4 copying to
end of file instead of to the measured length, is GitHub issue #1: every pass
during a fight "failed" because the file had grown, the rollback failed, the
offset stayed, and the next pass appended the same stretch again — saved
combats held repeated blocks — 64.9% more damage in the reported fight. The test
`an_append_handle_cannot_change_a_files_length_on_windows` measures the std
behaviour on Windows; it runs in `.github/workflows/windows-tests.yml` (see
`DISTRIBUTION.md`), since nothing else runs tests there.

### The state file

`.cla-consolidation` beside the logs, written through a temp file and a rename:

| Line | Content | Absent |
|------|---------|--------|
| 1 | name of the active file being mirrored | nothing mirrored yet |
| 2 | mirror offset: how many of its bytes are in `combatlog.log` | — |
| 3 | `stray <clean_len> <dirty_len>` or `stray <clean_len> -` | no stray copy |

Line 3 is optional and newer than the rest; versions before it read two lines
and ignore it. The format is pinned by `the_state_file_format_is_pinned`.

### When a failed append cannot be undone

If `roll_back` itself fails (a full disk, another program holding the file),
the merged file ends past `clean_len` with bytes no offset accounts for, and
any further append would repeat them. The consolidator records the stray copy
in line 3 — so a restart does not forget it — appends nothing, and step 1 of
every later pass tries the cut again. Once it succeeds, merging carries on.

The cut is made only if the file still has `dirty_len`, the length the failed
pass left. Deleting combats or clearing the log rewrites `combatlog.log`
(`keep_combats`), and the bytes past `clean_len` are then fights, not the stray
copy; the record is dropped with a warning instead. `dirty_len` is `-` when the
length could not be read after the failure; the first later look stands in for
it. A line 3 that does not parse pauses merging too: it can be read neither as
"clean" nor as a place to cut.

### Telling the reader

While paused, `Consolidator::pause` holds a `MergePause`: the file, the
system's message, and a `PauseCause` sorted by what the reader can do.

| `PauseCause` | From | Window's advice |
|---|---|---|
| `DiskFull` | `StorageFull`, `QuotaExceeded` | free space |
| `HeldByAnotherProgram` | Windows errors 32 / 33 (sharing, lock violation; std gives them no `ErrorKind`) | close the program, let the scan finish |
| `NotAllowed` | `PermissionDenied` | read-only file, ownership; on Windows also a holding program |
| `DamagedNote` | line 3 unreadable | **Repair and continue** |
| `Other` | anything else | the system's message |

`AnalysisContext::tick_consolidator` copies it after every pass into a value
shared with every `AnalysisHandler` (`merge_pause()`). `app/merge_pause` turns
it into a window, **Your new fights are not being added**, because what the
reader would otherwise see is only an absence, and every cause lies where only
they can deal with it. It opens by itself once per pause — a window back on
every refresh would be shut unread — and a toolbar button, **⚠ New fights not
being added**, stays as long as the pause does and reopens it.

The window returns the reader's choice as a `MergePauseAction`, and
`App::answer_merge_pause` acts on it:

| Button | Action |
|---|---|
| **Try again now** | a list-only refresh (`refresh_combats_list`), so the view does not move |
| **Repair and continue** (damaged note only) | `Instruction::RepairMergeNote` → `Consolidator::repair_damaged_note` drops line 3, then a list refresh; one stray piece may then stay |
| **Turn merging off** | applied as OK in Settings would, and into the settings window's working copy (`SettingsWindow::merging_turned_off`) so an OK there does not turn it back on |
| **Close** | hides the window; the toolbar button stays |

The widget's buttons are tested by clicking them (`egui_kittest`, the tests in
`app/merge_pause.rs`); the repair path through the analysis thread by
`a_paused_merge_is_published_for_the_window`. `App::answer_merge_pause` is not
under test — building an `App` in a test reads and writes the real settings.

### What it looks like in the log

| Line (`STO-CLARE.log`) | Meaning |
|---|---|
| `WARN combatlog consolidation: <error>` | an append failed and was undone; the next pass retries |
| `WARN … '<file>' grew from A to B bytes while being merged; retrying` | step 3: a complete file was still being finished |
| `ERROR combatlog consolidation paused: an append to … could not be undone …` | stray copy recorded; window opens |
| `INFO combatlog consolidation: cut '<file>' back to N bytes; merging resumes` | the stray copy is gone |
| `WARN combatlog consolidation: '<file>' changed (now …) before its stray bytes …` | file rewritten meanwhile; record dropped, nothing cut |
| `ERROR combatlog consolidation paused: unreadable third line …` | damaged note |

## Where things are written

The settings, the rules and the log go to the per-user config directory
(`~/.config/STO-CLARE` on Linux, `%APPDATA%` on Windows), with the old
next-to-the-executable location read as a fallback. See
`app/settings/app_settings.rs` and `app/logging.rs`.

**Every name written there is declared in `helpers::paths` and nowhere else**,
so renaming one is a single edit rather than a hunt through the tree — including
the suffixes a file gets when it is put aside (`paths::DAMAGED`,
`paths::ARCHIVED`). That module also carries the directory over from the
pre-2.0 name on the first start.

### The Settings window and what the main window changes meanwhile

The Settings window edits a working copy (`SettingsWindow::modified_settings`),
taken when it opens, and OK replaces the live settings with it. The window is
not modal, so the main window stays usable while it is open, and some parts of
the settings are changed only there: the columns shown (`Settings::columns`,
the Columns menu), the notes on fights (`combat_notes`, the box above the tabs),
Compare's own state (`compare`) and the rows moved between sections
(`sections`). Taking the whole working copy on OK would silently undo every such
change made while the window was open — a note typed, then gone.

`keep_what_the_window_does_not_edit` in `app/settings/mod.rs` therefore copies
those four parts from the live settings into the working copy just before it
is applied. A new part of the settings that the main window changes and the
Settings window does not belongs in that function, and in its test
(`ok_keeps_what_the_main_window_changed_meanwhile`). The window geometry and the
overlay's state are kept another way: `App` holds them outside the settings and
writes them in on saving and on exit (`App::save_window_geometry`,
`App::on_exit`).

### A config file that cannot be read

**A file that will not parse is not the same as a file that is not there**, and
both config files are read that way (`Settings::read_at`, `Settings::rules_from`).
Treating the first as the second is the worst outcome available: every default
comes back, the window looks like a fresh installation, and the next Ok writes
those defaults over what was still in the file. One stray character would cost
the player their log path, handle, theme, columns and every rule, with nothing
said at any point.

So there are three cases, not two:

| on disk | what happens |
|---------|--------------|
| no file | a fresh installation; the defaults, quietly |
| a file that parses | used |
| a file that does not parse | **put aside**, and the program carries on as a fresh installation would |

Put aside, not deleted and not written over. "Unreadable" is this program's
opinion, not something its owner agreed to: they can very likely still read the
file, lift values back out of it, or repair it — and for the rules file,
**Import…** then takes it back whole. `paths::set_aside` renames it to
`STO-CLARE_Settings_damaged.json` (`..._2`, `..._3` if that is taken, because
`fs::rename` overwrites silently on Linux and a second mishap must not erase the
evidence of the first). The Settings window says what happened and where the
file went, in the message the reading itself produced — the UI adds only the ⚠,
because what became of the file depends on whether it could be moved and a fixed
preamble there would contradict the half that knows.

The refusal to write survives for exactly one case: the file could not even be
moved (a read-only directory, no permission). Writing then would finish what the
damage started, so `ConfigFileProblem::blocks_writing` stops `save` and the
message tells the reader to move or repair it themselves. `blocks_writing` also
covers the pre-1.6 file beside the executable, which is only ever read: a broken
one is reported and otherwise left exactly where it is.

`Settings::load_or_default` is memoized for the process, and that is load-bearing
rather than an optimisation. Four parts of the app load the settings at start-up
— window geometry, logger, app state, Settings dialog — and a damaged file put
aside by the first is simply *gone* to the second, which would see a fresh
installation and report nothing. The dialog loads last, so it is precisely the
caller whose warning would go missing.

`save_rules_at`, `save_at` and `take_the_rules_out_of_the_settings_at` take the
path they write to rather than asking for it. That is for the tests: a refusal
asserted against the real config directory passes whether the guard holds or
not, because a write that got through would land there and not in the file the
test is watching.

### Rules still living in a settings file

Before 2.8 the rules were a part of the settings. Two cases arrive at a build
that keeps them apart, and both end the same way — with the rules in their own
file, the settings rewritten without them, and the settings **as they were**
kept beside them as `STO-CLARE_Settings_archived.json`:

- **No rules file yet.** `Settings::rules_from` writes one from what the settings
  were carrying (`Settings::rules_the_settings_carried`).
- **A rules file already there.** It wins; the copy in the settings is not read.
  It is still archived rather than simply dropped, because it may hold something
  the rules file does not.

The copy is what makes the rewrite safe to do without asking, and
`take_the_rules_out_of_the_settings` will not rewrite anything if the copy
cannot be made. One setting living in two places is a question about which of
them is true, asked at every start and answered by whichever was written last —
so it is worth ending, but not at the price of an unasked-for edit to somebody's
config.

"Did the settings carry rules" is noted while reading and cannot be worked out
later from the rules in hand: on a fresh installation those are the shipped
defaults, which came from the binary and not from anyone's file. That
distinction is also why a damaged or missing rules file starts from the shipped
set rather than an empty one — those include the rules that give fights their
names, and an empty start would leave every fight unnamed.

### Guards on the file formats, for the next release

Both files are read with unknown keys ignored, which is what lets a file written
by an older build still open — and also what makes a **renamed** field vanish
without a word, read as "the player never set that". Four tests make that a
decision rather than an accident:

| test | what it pins |
|------|--------------|
| `the_shape_of_the_rules_file_is_pinned` | the rules file written out in full, every field and every `MatchAspect`/`MatchMethod` variant |
| `the_published_rules_file_still_reads` | `rules/STO-CLARE_Rules.toml`, the example the manual tells players to Import — nothing else in the suite opens it |
| `the_sections_of_the_settings_file_are_pinned` | the ten section names of the settings file |
| `only_the_sections_that_always_existed_are_required` | which sections a settings file cannot be read without: `analysis`, `auto_refresh`, `debug`, `visuals`. A newly required section would refuse every file already written |

The first of those carries the instructions for what to do when it fails, which
is the point of it: an added field with `#[serde(default)]` is backward
compatible and only the text needs updating, while a renamed or removed one is
not, and needs `RULES_FILE_VERSION` raised and the published file converted.
A round-trip test cannot stand in for any of this — write-then-read passes
happily with a field renamed on both sides, which is exactly what was checked
when these were written.

Logging is opt-in (Debug → **Enable Log**) and mirrors to stderr at `Info` and to
`STO-CLARE.log` at the chosen level. `log::set_logger` only takes effect once per
process, so `app/logging.rs` installs one router at startup and the settings
apply path swaps what it forwards to — the switch and the level therefore take
effect on **OK**, not at the next start, and switched off it closes the file and
drops `log::max_level()` to `Off` so every call site skips its formatting.

## Related documents

| document                       | scope                                                 |
|--------------------------------|-------------------------------------------------------|
| `docs/COMBATLOG_FORMAT.md`     | what the log's fields mean, and their sources         |
| `docs/HEALING_MODEL.md`        | the three healing pools and the two grouping orders   |
| `docs/DIFFICULTY_DETECTION.md` | how map and difficulty are derived                    |
| `docs/DETECTION_SAMPLES.md`    | the measurements behind the difficulty tiers          |
| `docs/OVERLAY.md`              | the always-on-top overlay, including the Wayland path |
| `docs/SHORTCUTS.md`            | the keys the reader can rebind, and the desktop-wide one |
| `docs/LADDER_UPLOAD.md`        | uploading a combat to the OSCR ladder                 |
| `docs/DISTRIBUTION.md`         | packaging and releases                                |
