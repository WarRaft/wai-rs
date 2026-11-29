# wai-rs

World Editor's AI files: `.wai` (a map's `war3map.wai`), what the AI
Editor makes an AI of: its heroes and their skills, what it builds, how it
harvests, what it attacks and with what groups and waves, and the test it
plays. The game doesn't read it: the editor makes a script (`.ai`) of it.

```rust
let data = wai_rs::functions(&trigger_data_txt, &ai_editor_data_txt);
let ai = wai_rs::parse(&bytes, &data)?;
assert_eq!(ai.to_bytes()?, bytes);
```

## The layout

No one description has it whole; this one is wc3c.net's and XGM's
(community specs) corrected on Blizzard's own two, `AI Scripts\GruntMaster.wai`
and `WyrmMonger.wai`, which it writes back byte for byte (the ignored test
`blizzards_written_back`: `WAI_DIR`, `WC3_UI`). Integers are 32 bits,
little endian; strings end in a 0; ids are four bytes.

| What | |
|------|--|
| version | 2 (the only one known) |
| name, race, options | race 0 custom, 1 Human, 2 Orc, 3 Undead, 4 Night Elf; options flags |
| workers | a count (4), then gold worker, wood worker, base, mine building |
| conditions | a count, an integer (7), then each: index, name, its test |
| heroes | three ids (0 none); six chances (percent), one per order of them; nine lists of ten skills |
| build priorities | a count, each: 0, what (0 unit, 1 upgrade, 2 expansion `XEIA`), id, town, condition index, a condition of its own |
| harvest priorities | a count, each: 1, resource (0 gold, 1 lumber), town, workers, condition index, condition |
| targets | a count, each: 2, target (0-6), **for 5 (a creep camp) only** three integers (least, most strength, flyers), condition index, condition |
| waves | repeat waves, minimum forces, initial delay; groups (a count, each: index, name, units: id, quantity, max, condition index, condition); waves (a count, each: group, delay) |
| the test | an integer (1), game options, game speed, the map, players (a count, each: index, team, race, color, handicap, AI, difficulty, a script), an integer (0) |

What the descriptions had wrong: a priority's own condition has its name
(empty) too, only no index; a target's creep fields are there for a creep
camp alone; a condition's test ends with an integer (0).

A condition's test is a condition function (`GetBooleanAnd`,
`OperatorCompareInteger` ...) and its parameters stored as a trigger's
(The Frozen Throne's `war3map.wtg`: `wtg_rs::Param`); the calls in it are
the trigger editor's (`UI\TriggerData.txt`) and the AI editor's
(`UI\AIEditorData.txt`'s `[AIFunctions]`, `functions`), which say how many
parameters each takes.

## The text form

`text::to_text`, `text::from_text`: BNI, a `[wai]` section (the AI as a
whole), then a section per condition, build and harvest priority, target,
attack group and test player, in the file's order. A condition's test is a
trigger's line (`wtg_rs::text::call_text`:
`GetBooleanAnd(condition:OperatorCompareInteger(GetGold(), OperatorGreaterEq, "500"), ...)`);
a priority's `condition` is the list's index, -1 none, -2 its own (its
`test` after it); towns, workers and quantities signed. Blizzard's two go
through it byte for byte as well.

`tests/blizzard`: Blizzard's two `.wai` and the scripts World Editor 1.26
exported of them (`.ai`, CRLF: kept as they are, `.gitattributes`), for
the script this crate is to make.

## The script

`script::script(&ai, &words, date)`: the `.ai` World Editor's AI Editor
exports (JASS over `common.ai`), its template filled in line for line, CRLF
line breaks; `script::Words::parse(trigger_data, ai_editor_data)` the
functions' argument types and the presets' script text its conditions are
written with. Byte for byte as World Editor 1.26 exported Blizzard's two,
but the date (the ignored test `as_world_editor_exports_them`, `WC3_UI`).

How the exports fill it in:

- the conditions a global each, `gCond_<name>` (spaces `_`), set in
  `UpdateConditions` to the test: `( a and b )`, `( a >= b )`, `( a + b )`
  (comparisons, `OperatorInt`, `GetBooleanAnd`/`Or`), the AI editor's
  spaces (`GetGold(  )`, `GetUnitGoldCost( 'obar' )`), an object's id in
  quotes by its type (a `...code` type), presets as their script text;
- the options' bits in `InitOptions`' order (Melee 0x1 `SetMeleeAI`,
  Defend 0x8000, Random Paths 0x4000, Target Heroes 0x2, Repair 0x4, Heroes
  Flee 0x8, Units Flee 0x10, Groups Flee 0x20, Mega Targets 0x40, Ignore
  Injured 0x80, Take Items 0x100, Slow Chopping 0x200, Captain Changes
  0x400, Smart Artillery 0x800); Remove Injuries 0x1000 in the attack loop,
  Set Player Name 0x2000 in `main`;
- `SetHero`: each order (1-3) every hero with its skills, hero h's list
  for order o the `h * 3 + o`th;
- build priorities: `SetBuildAll` with how many of that type in that town
  so far, `hero_id`, `hero_id2`, `hero_id3` for the AI's heroes, a town
  `-1` any, `mine + k` the current mine's k-th; an expansion
  `BuildExpansion( base, mine building )`; side by side the same condition
  one `if`;
- harvest priorities: a number of workers, all (`allWood`) or all not
  attacking (`allWood - awWood`, then only when more than 0);
- the attack groups numbered the waves' in their order, then the minimum
  forces'; a unit's quantity, or all (`GetUnitCountDone`) less its most when
  that's given; the minimum forces in `HaveMinimumAttackers`; as many waves
  as there are, the last repeated;
- targets: a block of code each, the next one's comment after it, a block
  of the same condition shared.

Not in either export, made as the rest suggests: a target buying a goblin
zeppelin (6), more than one order of the heroes (by chance:
`GetRandomInt`), delays between waves (`AttackWaveDelay`), a town of an
expansion (1-9), the Melee option off, Buy Items (taken as 0x10000).
