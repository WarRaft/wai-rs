# wai-rs

World Editor's AI files (`.wai`, a map's `war3map.wai`): the AI Editor's
AI — heroes and skills, what it builds and harvests, targets, attack groups
and waves, its test game. The game doesn't read it; the editor exports a
script (`.ai`) of it, which this crate makes too.

## At a glance

- **Code:** `src/lib.rs` (`functions`, `parse`, `to_bytes`), `src/text.rs`
  (`to_text`, `from_text`), `src/script.rs` (`script`, `Words::parse`).
- **Build / test:** `cargo test`; ignored tests `blizzards_written_back`
  (`WAI_DIR`, `WC3_UI`) and `as_world_editor_exports_them` (`WC3_UI`).
  `tests/blizzard`: Blizzard's `GruntMaster.wai`, `WyrmMonger.wai` and the
  `.ai` World Editor 1.26 exported of them (CRLF kept: `.gitattributes`).
- **Use:** `let data = wai_rs::functions(&trigger_data_txt,
  &ai_editor_data_txt); let ai = wai_rs::parse(&bytes, &data)?;`
- **Related:** wtg-rs (`Param`, `text::call_text`).

## Rules

- **Byte for byte** on Blizzard's two: binary, text, and the script (but
  the date).
- A condition's test is a condition function and its parameters stored as
  a trigger's (TFT `war3map.wtg`: `wtg_rs::Param`); its calls are the
  trigger editor's (`UI\TriggerData.txt`) and the AI editor's
  (`UI\AIEditorData.txt` `[AIFunctions]`), which give parameter counts.

## Reference: binary

wc3c.net's and XGM's descriptions corrected on Blizzard's two files.
Integers 32-bit little-endian, strings NUL-ended, ids four bytes.

| What | |
|------|--|
| version | 2 (the only one known) |
| name, race, options | race 0 custom, 1 Human, 2 Orc, 3 Undead, 4 Night Elf; options flags |
| workers | a count (4), then gold worker, wood worker, base, mine building |
| conditions | a count, an integer (7), then each: index, name, its test |
| heroes | three ids (0 none); six chances (percent), one per order; nine lists of ten skills |
| build priorities | a count, each: 0, what (0 unit, 1 upgrade, 2 expansion `XEIA`), id, town, condition index, its own condition |
| harvest priorities | a count, each: 1, resource (0 gold, 1 lumber), town, workers, condition index, condition |
| targets | a count, each: 2, target (0-6), **for 5 (creep camp) only** three integers (least, most strength, flyers), condition index, condition |
| waves | repeat waves, minimum forces, initial delay; groups (a count, each: index, name, units: id, quantity, max, condition index, condition); waves (a count, each: group, delay) |
| the test | an integer (1), game options, speed, map, players (a count, each: index, team, race, color, handicap, AI, difficulty, script), an integer (0) |

The descriptions had wrong: a priority's own condition has its (empty)
name too, only no index; creep fields only for a creep camp; a
condition's test ends with an integer (0).

## Reference: text

BNI: `[wai]` (the AI as a whole), then a section per condition, build and
harvest priority, target, attack group and test player, in file order. A
test is a trigger's line (`GetBooleanAnd(condition:OperatorCompareInteger(GetGold(), OperatorGreaterEq, "500"), ...)`);
a priority's `condition` is the list's index, -1 none, -2 its own (`test`
after it); towns, workers, quantities signed.

## Reference: the script

`script::script(&ai, &words, date)`: World Editor's `.ai` (JASS over
`common.ai`), its template filled in line for line, CRLF.
`Words::parse(trigger_data, ai_editor_data)`: argument types and presets'
script text. How the exports fill it:

- conditions a global each, `gCond_<name>` (spaces `_`), set in
  `UpdateConditions`: `( a and b )`, `( a >= b )`, `( a + b )`; the AI
  editor's spaces (`GetGold(  )`, `GetUnitGoldCost( 'obar' )`); an
  object's id quoted by its type (a `...code` type); presets as script
  text;
- option bits in `InitOptions`' order: Melee 0x1 `SetMeleeAI`, Defend
  0x8000, Random Paths 0x4000, Target Heroes 0x2, Repair 0x4, Heroes Flee
  0x8, Units Flee 0x10, Groups Flee 0x20, Mega Targets 0x40, Ignore Injured
  0x80, Take Items 0x100, Slow Chopping 0x200, Captain Changes 0x400, Smart
  Artillery 0x800; Remove Injuries 0x1000 in the attack loop, Set Player
  Name 0x2000 in `main`;
- `SetHero`: each order (1-3) every hero with skills, hero h's list for
  order o the `h * 3 + o`th;
- build: `SetBuildAll` with the count of that type in that town so far,
  `hero_id`/`hero_id2`/`hero_id3`; town `-1` any, `mine + k` the current
  mine's k-th; expansion `BuildExpansion( base, mine building )`;
  neighbours with the same condition share one `if`;
- harvest: a number of workers, all (`allWood`), or all not attacking
  (`allWood - awWood`, only when > 0);
- attack groups numbered as the waves' in order, then minimum forces'; a
  unit's quantity, or all (`GetUnitCountDone`) less its max when given;
  minimum forces in `HaveMinimumAttackers`; as many waves as there are, the
  last repeated;
- targets: a code block each, the next one's comment after it, a block of
  the same condition shared.

Not in either export, made as the rest suggests: a goblin zeppelin target
(6), several hero orders (`GetRandomInt`), delays between waves
(`AttackWaveDelay`), an expansion's town (1-9), Melee off, Buy Items
(taken as 0x10000).
