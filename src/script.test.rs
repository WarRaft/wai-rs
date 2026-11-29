use super::*;

/// The game's UI folder (`WC3_UI`): the trigger editor's and AI editor's
/// data the scripts are written with.
fn words_and_data() -> Option<(Words, wtg_rs::TriggerData)> {
    let ui = std::env::var("WC3_UI").ok()?;
    let read = |f: &str| String::from_utf8_lossy(&std::fs::read(std::path::Path::new(&ui).join(f)).unwrap()).into_owned();
    let (t, a) = (read("TriggerData.txt"), read("AIEditorData.txt"));
    Some((Words::parse(&t, &a), crate::functions(&t, &a)))
}

/// World Editor's exports of Blizzard's two (`tests/blizzard`) made again,
/// byte for byte but the date.
#[test]
#[ignore]
fn as_world_editor_exports_them() {
    let Some((words, data)) = words_and_data() else { return };
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/blizzard");
    for name in ["GruntMaster", "WyrmMonger"] {
        let ai = crate::parse(&std::fs::read(dir.join(format!("{name}.wai"))).unwrap(), &data).unwrap();
        let theirs = String::from_utf8(std::fs::read(dir.join(format!("{name}.ai"))).unwrap()).unwrap();
        let date = theirs.lines().find_map(|l| l.strip_prefix("//   Date: ")).unwrap().trim_end();
        let ours = script(&ai, &words, date);
        if ours != theirs {
            let (a, b): (Vec<&str>, Vec<&str>) = (ours.split("\r\n").collect(), theirs.split("\r\n").collect());
            let at = a.iter().zip(&b).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()));
            panic!("{name}: line {}:\n ours:   {:?}\n theirs: {:?}\n(lines {} and {})", at + 1, a.get(at), b.get(at), a.len(), b.len());
        }
    }
}
