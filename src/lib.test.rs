use super::*;

const TRIGGER_DATA: &str = "[TriggerConditions]\nOperatorCompareInteger=0,integer,ComparisonOperator,integer\n[TriggerCalls]\nOperatorInt=0,0,integer,integer\n";
const AI_EDITOR_DATA: &str = "[AIFunctions]\nGetGold=1,0,integer\n";

pub(crate) fn small() -> Ai {
    let param = |kind, value: &str| Param { kind, value: value.into(), has_call: 0, call: None, after_call: None, is_array: 0, index: None };
    let gold = Param {
        kind: 2,
        value: "GetGold".into(),
        has_call: 1,
        call: Some(wtg_rs::Call { kind: 3, name: "GetGold".into(), has_params: 1, params: Vec::new() }),
        after_call: Some(0),
        is_array: 0,
        index: None,
    };
    let test = Test { name: "OperatorCompareInteger".into(), has_params: 1, params: vec![gold, param(0, "OperatorGreaterEq"), param(3, "500")], end: 0 };
    let empty = Condition { index: None, name: String::new(), test: None };
    Ai {
        version: 2,
        name: "Small".into(),
        race: 2,
        options: 0x2d67,
        workers: vec![Rawcode(*b"opeo"), Rawcode(*b"opeo"), Rawcode(*b"ogre"), Rawcode(*b"ogre")],
        conditions_unknown: 7,
        conditions: vec![Condition { index: Some(0), name: "Rich".into(), test: Some(test) }],
        heroes: [Rawcode(*b"Obla"), Rawcode::NONE, Rawcode::NONE],
        hero_orders: [100, 0, 0, 0, 0, 0],
        skills: vec![[Rawcode(*b"AOmi"); 10]; 9],
        build: vec![Build { tag: 0, what: 0, id: Rawcode(*b"ogru"), town: 0xFFFF_FFFF, condition_index: 0, condition: empty.clone() }],
        harvest: vec![Harvest { tag: 1, resource: 0, town: 0xFFFF_FFFD, workers: 5, condition_index: NO_CONDITION, condition: empty.clone() }],
        targets: vec![
            Target { tag: 2, target: 1, creeps: None, condition_index: NO_CONDITION, condition: empty.clone() },
            Target { tag: 2, target: 5, creeps: Some([0, 8, 0]), condition_index: NO_CONDITION, condition: empty.clone() },
        ],
        repeat_waves: 1,
        minimum_forces: 1,
        initial_delay: 0,
        groups: vec![Group { index: 0, name: "All".into(), units: vec![GroupUnit { id: Rawcode(*b"1HIA"), quantity: 1, max: 1, condition_index: NO_CONDITION, condition: empty }] }],
        waves: vec![Wave { group: 0, delay: 0 }],
        test_unknown: 1,
        game_options: 2,
        game_speed: 3,
        map: "Maps\\(4)LostTemple.w3m".into(),
        players: vec![Player { index: 0, team: 0, race: 32, color: 0, handicap: 100, ai: 3, difficulty: 1, script: String::new() }],
        end: 0,
    }
}

#[test]
fn written_and_read_back() {
    let data = functions(TRIGGER_DATA, AI_EDITOR_DATA);
    let ai = small();
    let bytes = ai.to_bytes().unwrap();
    assert_eq!(parse(&bytes, &data).unwrap(), ai);
    // A function the editor's data doesn't know: said.
    let none = functions("", "");
    assert!(parse(&bytes, &none).unwrap_err().to_string().contains("OperatorCompareInteger"));
    let mut longer = bytes.clone();
    longer.push(0);
    assert!(parse(&longer, &data).unwrap_err().to_string().contains("1 bytes after the end"));
}

/// Blizzard's `.wai`s (`WAI_DIR`: a folder of them; `WC3_UI`: the game's
/// `UI` folder) written back byte for byte.
#[test]
#[ignore]
fn blizzards_written_back() {
    let (Ok(dir), Ok(ui)) = (std::env::var("WAI_DIR"), std::env::var("WC3_UI")) else { return };
    let read = |f: &str| String::from_utf8_lossy(&std::fs::read(std::path::Path::new(&ui).join(f)).unwrap()).into_owned();
    let data = functions(&read("TriggerData.txt"), &read("AIEditorData.txt"));
    let mut n = 0;
    for e in std::fs::read_dir(dir).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("wai"))) {
        let bytes = std::fs::read(e.path()).unwrap();
        let ai = parse(&bytes, &data).unwrap_or_else(|err| panic!("{}: {err}", e.path().display()));
        assert_eq!(ai.to_bytes().unwrap(), bytes, "{}", e.path().display());
        // And through the text form.
        let text = text::to_text(&ai).unwrap();
        let back = text::from_text(&text);
        assert_eq!(back.errors, [], "{}", e.path().display());
        assert_eq!(back.ai.unwrap().to_bytes().unwrap(), bytes, "{}: the text\n{text}", e.path().display());
        n += 1;
    }
    assert!(n > 0);
}
