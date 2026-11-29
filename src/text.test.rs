use super::*;

#[test]
fn written_and_read_back() {
    let ai = crate::tests::small();
    let text = to_text(&ai).unwrap();
    assert!(text.starts_with("[wai]\nversion=2\nname=\"Small\"\nrace=2\noptions=0x00002D67\nworkers=opeo, opeo, ogre, ogre\nheroes=Obla, none, none\n"), "{text}");
    assert!(text.contains("\n[condition]\nindex=0\nname=\"Rich\"\ntest=OperatorCompareInteger(GetGold(), OperatorGreaterEq, \"500\")\n"), "{text}");
    assert!(text.contains("\n[target]\ntarget=5\ncreeps=0, 8, 0\ncondition=-1\n") && text.contains("unit=1HIA, 1, 1, -1\n"), "{text}");
    let back = from_text(&text);
    assert_eq!(back.errors, []);
    assert_eq!(back.ai.unwrap(), ai);
}

#[test]
fn own_conditions_and_mistakes() {
    let mut ai = crate::tests::small();
    let own = Condition { index: None, name: "Mine".into(), test: ai.conditions[0].test.clone() };
    ai.build[0].condition_index = crate::OWN_CONDITION;
    ai.build[0].condition = own.clone();
    ai.groups[0].units[0].condition_index = crate::OWN_CONDITION;
    ai.groups[0].units[0].condition = own;
    let text = to_text(&ai).unwrap();
    assert!(text.contains("condition=-2\ncondition_name=\"Mine\"\ntest=OperatorCompareInteger(") && text.contains("unit=1HIA, 1, 1, -2\nunit_name=\"Mine\"\nunit_test=OperatorCompareInteger("), "{text}");
    assert_eq!(from_text(&text).ai.unwrap(), ai);
    let bad = text.replace("race=2", "race=two").replace("[build]", "[built]");
    let errors: Vec<String> = from_text(&bad).errors.into_iter().map(|e| e.message).collect();
    assert!(errors.iter().any(|e| e.contains("\"two\" isn't a number")) && errors.iter().any(|e| e.contains("no section [built]")), "{errors:?}");
}
