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
