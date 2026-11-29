//! Prints a `.wai`'s priorities, targets, groups and waves (`WC3_UI`: the game's UI folder).
fn main() {
    let ui = std::env::var("WC3_UI").expect("WC3_UI");
    let read = |f: &str| String::from_utf8_lossy(&std::fs::read(format!("{ui}/{f}")).unwrap()).into_owned();
    let data = wai_rs::functions(&read("TriggerData.txt"), &read("AIEditorData.txt"));
    for f in std::env::args().skip(1) {
        let ai = wai_rs::parse(&std::fs::read(&f).unwrap(), &data).unwrap();
        println!("== {f} options {:#x} workers {:?} heroes {:?} orders {:?} repeat {} min {} delay {}", ai.options, ai.workers.iter().map(|c| c.to_string()).collect::<Vec<_>>(), ai.heroes.iter().map(|c| c.to_string()).collect::<Vec<_>>(), ai.hero_orders, ai.repeat_waves, ai.minimum_forces, ai.initial_delay);
        for c in &ai.conditions { println!("cond {:?} {}", c.index, c.name) }
        for h in &ai.harvest { println!("harvest res {} town {} workers {} cond {}", h.resource, h.town as i32, h.workers as i32, h.condition_index as i32) }
        for t in &ai.targets { println!("target {} {:?} cond {}", t.target, t.creeps, t.condition_index as i32) }
        for g in &ai.groups { println!("group {} {} {:?}", g.index, g.name, g.units.iter().map(|u| (u.id.to_string(), u.quantity as i32, u.max as i32, u.condition_index as i32)).collect::<Vec<_>>()) }
        println!("waves {:?}", ai.waves);
    }
}
