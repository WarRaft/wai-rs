//! The text form of a `.wai`, for people to read and edit: BNI, a `[wai]`
//! section (the AI as a whole), then a section per condition, build and
//! harvest priority, target, attack group and test player, in the file's
//! order.
//!
//! ```ini
//! [wai]
//! version=2
//! name="Grunt Master"
//! race=2
//! options=0x00002D67
//! workers=opeo, opeo, ogre, ogre
//! heroes=Obla, none, none
//! hero_orders=100, 0, 0, 0, 0, 0
//! skills=AOmi, AOcr, AOcr, AOwk, AOmi, AOww, AOcr, AOmi, AOwk, AOwk
//! ...
//! repeat_waves=1
//! minimum_forces=1
//! initial_delay=0
//! wave=0, 0
//! game_options=0x00000002
//! game_speed=3
//! map="Maps\\(4)LostTemple.w3m"
//!
//! [condition]
//! index=0
//! name="Barracks 2"
//! test=GetBooleanAnd(OperatorCompareBoolean("true", OperatorEqualENE, "true"), ...)
//!
//! [build]
//! id=ogre
//! town=-1
//! condition=11
//!
//! [group]
//! index=0
//! name="All Units"
//! unit=1HIA, -1, -1, -1
//! ```
//!
//! A test (a condition's) is written as a trigger's line is
//! (`wtg_rs::text::call_text`): `Name(a, b)`, `"text"` a string, a bare
//! word a preset, `Name(...)` a call. A priority's `condition` is the
//! list's condition's index, -1 none, -2 its own: its `test` (and
//! `condition_name`) after it; a group's unit's own after its `unit=` line
//! (`unit_test`). Towns, workers and quantities are written signed (-1
//! any or all). Strings are JASS's (`wtg_rs::text::jass_string`). What's
//! always the same in the files is written only when it isn't (`tag`,
//! `conditions_unknown=7`, `test_unknown=1`, `end=0`, `test_end=0`).

use bni_rs::Document;
use bni_rs::ast::{Item, Section};
use parser_rs::bin::Rawcode;
use parser_rs::{ParseError, Span};
use wtg_rs::text::{call_text, jass_string, read_call, read_string};

use crate::{Ai, Build, Condition, Group, GroupUnit, Harvest, Player, Target, Test, Wave};

/// The first section.
pub const HEADER: &str = "wai";

fn code(c: Rawcode) -> String {
    if c.is_none() { "none".into() } else { c.to_string() }
}

fn codes(list: &[Rawcode]) -> String {
    list.iter().map(|c| code(*c)).collect::<Vec<_>>().join(", ")
}

fn signed(v: u32) -> String {
    (v as i32).to_string()
}

fn test_lines(prefix: &str, c: &Condition) -> Result<String, String> {
    let mut out = String::new();
    if !c.name.is_empty() {
        out += &format!("{prefix}name={}\n", jass_string(&c.name));
    }
    if let Some(t) = &c.test {
        out += &format!("{prefix}test={}\n", call_text(&t.name, &t.params)?);
        if t.end != 0 {
            out += &format!("{prefix}test_end={}\n", t.end);
        }
    }
    Ok(out)
}

/// The text form of `ai`.
pub fn to_text(ai: &Ai) -> Result<String, String> {
    let mut out = format!("[{HEADER}]\nversion={}\nname={}\nrace={}\noptions=0x{:08X}\nworkers={}\n", ai.version, jass_string(&ai.name), ai.race, ai.options, codes(&ai.workers));
    if ai.conditions_unknown != 7 {
        out += &format!("conditions_unknown={}\n", ai.conditions_unknown);
    }
    out += &format!("heroes={}\nhero_orders={}\n", codes(&ai.heroes), ai.hero_orders.map(|o| o.to_string()).join(", "));
    for list in &ai.skills {
        out += &format!("skills={}\n", codes(list));
    }
    out += &format!("repeat_waves={}\nminimum_forces={}\ninitial_delay={}\n", ai.repeat_waves, ai.minimum_forces, ai.initial_delay);
    for w in &ai.waves {
        out += &format!("wave={}, {}\n", w.group, w.delay);
    }
    if ai.test_unknown != 1 {
        out += &format!("test_unknown={}\n", ai.test_unknown);
    }
    out += &format!("game_options=0x{:08X}\ngame_speed={}\nmap={}\n", ai.game_options, ai.game_speed, jass_string(&ai.map));
    if ai.end != 0 {
        out += &format!("end={}\n", ai.end);
    }
    for c in &ai.conditions {
        out += &format!("\n[condition]\nindex={}\nname={}\n", c.index.unwrap_or(0), jass_string(&c.name));
        out += &test_lines("", &Condition { name: String::new(), ..c.clone() })?;
    }
    for b in &ai.build {
        out += "\n[build]\n";
        if b.tag != 0 {
            out += &format!("tag={}\n", b.tag);
        }
        if b.what != 0 {
            out += &format!("what={}\n", b.what);
        }
        out += &format!("id={}\ntown={}\ncondition={}\n", code(b.id), signed(b.town), signed(b.condition_index));
        out += &test_lines("condition_", &b.condition)?.replace("condition_test", "test");
    }
    for h in &ai.harvest {
        out += "\n[harvest]\n";
        if h.tag != 1 {
            out += &format!("tag={}\n", h.tag);
        }
        out += &format!("resource={}\ntown={}\nworkers={}\ncondition={}\n", h.resource, signed(h.town), signed(h.workers), signed(h.condition_index));
        out += &test_lines("condition_", &h.condition)?.replace("condition_test", "test");
    }
    for t in &ai.targets {
        out += "\n[target]\n";
        if t.tag != 2 {
            out += &format!("tag={}\n", t.tag);
        }
        out += &format!("target={}\n", t.target);
        if let Some(c) = t.creeps {
            out += &format!("creeps={}, {}, {}\n", c[0], c[1], c[2]);
        }
        out += &format!("condition={}\n", signed(t.condition_index));
        out += &test_lines("condition_", &t.condition)?.replace("condition_test", "test");
    }
    for g in &ai.groups {
        out += &format!("\n[group]\nindex={}\nname={}\n", g.index, jass_string(&g.name));
        for u in &g.units {
            out += &format!("unit={}, {}, {}, {}\n", code(u.id), signed(u.quantity), signed(u.max), signed(u.condition_index));
            out += &test_lines("unit_", &u.condition)?;
        }
    }
    for p in &ai.players {
        out += &format!(
            "\n[player]\nindex={}\nteam={}\nrace={}\ncolor={}\nhandicap={}\nai={}\ndifficulty={}\nscript={}\n",
            p.index,
            p.team,
            p.race,
            p.color,
            p.handicap,
            p.ai,
            p.difficulty,
            jass_string(&p.script)
        );
    }
    Ok(out)
}

/// What [`from_text`] read: the AI when the text has no errors, and every
/// error, in order.
#[derive(Debug, Clone, PartialEq)]
pub struct Parsed {
    pub ai: Option<Ai>,
    pub errors: Vec<ParseError>,
}

/// Is `doc` a `.wai`'s text form: is its first section `[wai]`?
pub fn is_ai_text(doc: &Document) -> bool {
    doc.sections.first().is_some_and(|s| s.name.text == HEADER)
}

/// The text form as BNI: each value the rest of its line
/// (`wtg_rs::text::parse_bni`), for [`from_bni`].
pub fn parse_bni(text: &str) -> Document {
    wtg_rs::text::parse_bni(text)
}

/// Reads the text form back.
pub fn from_text(text: &str) -> Parsed {
    from_bni(&parse_bni(text))
}

struct Read {
    errors: Vec<ParseError>,
}

fn span_of(item: &Item) -> Span {
    let start = item.key.as_ref().map_or(item.eq, |k| k.span);
    let end = item.fields.last().map_or(item.eq, |f| f.span);
    Span::new(start.start_line, start.start_col, end.end_line, end.end_col)
}

impl Read {
    fn err(&mut self, item: &Item, message: impl Into<String>) {
        let span = span_of(item);
        let end_col = if span.end_line == span.start_line { span.end_col.max(span.start_col + 1) } else { span.start_col + 1 };
        self.errors.push(ParseError { message: message.into(), line: span.start_line, col: span.start_col, end_col });
    }

    /// A number: decimal (signed: -1 is 0xFFFFFFFF) or `0x` hex.
    fn int(&mut self, item: &Item) -> u32 {
        let t = item.value_text();
        let t = t.trim();
        let v = match t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
            Some(h) => u32::from_str_radix(h, 16).ok(),
            None => t.parse::<u32>().ok().or_else(|| t.parse::<i32>().ok().map(|v| v as u32)),
        };
        v.unwrap_or_else(|| {
            self.err(item, format!("{t:?} isn't a number"));
            0
        })
    }

    fn ints(&mut self, item: &Item, n: usize) -> Vec<u32> {
        let t = item.value_text();
        let parts: Vec<&str> = t.split(',').map(str::trim).collect();
        let vals: Option<Vec<u32>> = parts.iter().map(|p| p.parse::<u32>().ok().or_else(|| p.parse::<i32>().ok().map(|v| v as u32))).collect();
        match vals.filter(|v| n == 0 || v.len() == n) {
            Some(v) => v,
            None => {
                self.err(item, format!("{} numbers, comma-separated", if n == 0 { "some".to_string() } else { n.to_string() }));
                vec![0; n]
            }
        }
    }

    fn code(&mut self, text: &str, item: &Item) -> Rawcode {
        let t = text.trim();
        if t == "none" {
            return Rawcode::NONE;
        }
        Rawcode::parse(t).unwrap_or_else(|| {
            self.err(item, format!("{t:?} isn't an id: four characters, `none`, or 0x and eight hex digits"));
            Rawcode::NONE
        })
    }

    fn codes(&mut self, item: &Item, n: usize) -> Vec<Rawcode> {
        let t = item.value_text();
        let list: Vec<Rawcode> = t.split(',').map(|p| self.code(p, item)).collect();
        if n != 0 && list.len() != n {
            self.err(item, format!("{n} ids, comma-separated"));
            return vec![Rawcode::NONE; n];
        }
        list
    }

    fn string(&mut self, item: &Item) -> String {
        read_string(&item.value_text()).unwrap_or_else(|| {
            self.err(item, "a string in quotes, as JASS writes one");
            String::new()
        })
    }

    fn test(&mut self, item: &Item) -> Option<Test> {
        match read_call(&item.value_text()) {
            Ok((name, params)) => Some(Test { name, has_params: u32::from(!params.is_empty()), params, end: 0 }),
            Err(e) => {
                self.err(item, e);
                None
            }
        }
    }

    /// A section's items with keys, an unknown key said.
    fn items<'a>(&mut self, s: &'a Section, keys: &[&str]) -> Vec<(String, &'a Item)> {
        let mut out = Vec::new();
        for item in &s.items {
            let Some(k) = item.key.as_ref() else { continue };
            if !keys.contains(&k.text.as_str()) {
                self.err(item, format!("[{}] has no {:?}: {}", s.name.text, k.text, keys.join(", ")));
                continue;
            }
            out.push((k.text.clone(), item));
        }
        out
    }
}

fn empty() -> Condition {
    Condition { index: None, name: String::new(), test: None }
}

/// [`from_text`] of a document already parsed ([`parse_bni`]). Its BNI
/// errors come first.
pub fn from_bni(doc: &Document) -> Parsed {
    let mut r = Read { errors: doc.errors.clone() };
    for item in &doc.preamble {
        r.err(item, format!("a field outside a section: the file starts with [{HEADER}]"));
    }
    let mut ai = Ai {
        version: 2,
        name: String::new(),
        race: 0,
        options: 0,
        workers: vec![Rawcode::NONE; 4],
        conditions_unknown: 7,
        conditions: Vec::new(),
        heroes: [Rawcode::NONE; 3],
        hero_orders: [0; 6],
        skills: Vec::new(),
        build: Vec::new(),
        harvest: Vec::new(),
        targets: Vec::new(),
        repeat_waves: 0,
        minimum_forces: 0,
        initial_delay: 0,
        groups: Vec::new(),
        waves: Vec::new(),
        test_unknown: 1,
        game_options: 0,
        game_speed: 0,
        map: String::new(),
        players: Vec::new(),
        end: 0,
    };
    let Some((head, rest)) = doc.sections.split_first().filter(|(h, _)| h.name.text == HEADER) else {
        let span = doc.sections.first().map_or(Span::new(1, 1, 1, 2), |s| s.name.span);
        r.errors.push(ParseError { message: format!("the file starts with [{HEADER}]"), line: span.start_line, col: span.start_col, end_col: span.end_col.max(span.start_col + 1) });
        return Parsed { ai: None, errors: r.errors };
    };
    const HEAD: [&str; 19] = [
        "version", "name", "race", "options", "workers", "conditions_unknown", "heroes", "hero_orders", "skills", "repeat_waves", "minimum_forces", "initial_delay", "wave", "test_unknown", "game_options", "game_speed", "map", "end", "",
    ];
    for (key, item) in r.items(head, &HEAD[..18]) {
        match key.as_str() {
            "version" => ai.version = r.int(item),
            "name" => ai.name = r.string(item),
            "race" => ai.race = r.int(item),
            "options" => ai.options = r.int(item),
            "workers" => ai.workers = r.codes(item, 0),
            "conditions_unknown" => ai.conditions_unknown = r.int(item),
            "heroes" => ai.heroes = r.codes(item, 3).try_into().expect("three"),
            "hero_orders" => ai.hero_orders = r.ints(item, 6).try_into().expect("six"),
            "skills" => ai.skills.push(r.codes(item, 10).try_into().expect("ten")),
            "repeat_waves" => ai.repeat_waves = r.int(item),
            "minimum_forces" => ai.minimum_forces = r.int(item),
            "initial_delay" => ai.initial_delay = r.int(item),
            "wave" => {
                let v = r.ints(item, 2);
                ai.waves.push(Wave { group: v[0], delay: v[1] });
            }
            "test_unknown" => ai.test_unknown = r.int(item),
            "game_options" => ai.game_options = r.int(item),
            "game_speed" => ai.game_speed = r.int(item),
            "map" => ai.map = r.string(item),
            _ => ai.end = r.int(item),
        }
    }
    if ai.skills.len() != 9 {
        let span = head.name.span;
        r.errors.push(ParseError { message: format!("[{HEADER}] has {} skills= lines: nine (three heroes, each three times)", ai.skills.len()), line: span.start_line, col: span.start_col, end_col: span.end_col });
    }
    // A priority's own condition: its name and test.
    let own = |r: &mut Read, key: &str, item: &Item, c: &mut Condition| match key {
        "condition_name" => c.name = r.string(item),
        "test" => c.test = r.test(item),
        _ => {
            let end = r.int(item);
            if let Some(t) = &mut c.test {
                t.end = end;
            }
        }
    };
    for s in rest {
        match s.name.text.as_str() {
            "condition" => {
                let mut c = Condition { index: Some(0), name: String::new(), test: None };
                for (key, item) in r.items(s, &["index", "name", "test", "test_end"]) {
                    match key.as_str() {
                        "index" => c.index = Some(r.int(item)),
                        "name" => c.name = r.string(item),
                        k => own(&mut r, k, item, &mut c),
                    }
                }
                ai.conditions.push(c);
            }
            "build" => {
                let mut b = Build { tag: 0, what: 0, id: Rawcode::NONE, town: u32::MAX, condition_index: u32::MAX, condition: empty() };
                for (key, item) in r.items(s, &["tag", "what", "id", "town", "condition", "condition_name", "test", "test_end"]) {
                    match key.as_str() {
                        "tag" => b.tag = r.int(item),
                        "what" => b.what = r.int(item),
                        "id" => b.id = r.code(&item.value_text(), item),
                        "town" => b.town = r.int(item),
                        "condition" => b.condition_index = r.int(item),
                        k => own(&mut r, k, item, &mut b.condition),
                    }
                }
                ai.build.push(b);
            }
            "harvest" => {
                let mut h = Harvest { tag: 1, resource: 0, town: u32::MAX, workers: 0, condition_index: u32::MAX, condition: empty() };
                for (key, item) in r.items(s, &["tag", "resource", "town", "workers", "condition", "condition_name", "test", "test_end"]) {
                    match key.as_str() {
                        "tag" => h.tag = r.int(item),
                        "resource" => h.resource = r.int(item),
                        "town" => h.town = r.int(item),
                        "workers" => h.workers = r.int(item),
                        "condition" => h.condition_index = r.int(item),
                        k => own(&mut r, k, item, &mut h.condition),
                    }
                }
                ai.harvest.push(h);
            }
            "target" => {
                let mut t = Target { tag: 2, target: 0, creeps: None, condition_index: u32::MAX, condition: empty() };
                for (key, item) in r.items(s, &["tag", "target", "creeps", "condition", "condition_name", "test", "test_end"]) {
                    match key.as_str() {
                        "tag" => t.tag = r.int(item),
                        "target" => t.target = r.int(item),
                        "creeps" => t.creeps = Some(r.ints(item, 3).try_into().expect("three")),
                        "condition" => t.condition_index = r.int(item),
                        k => own(&mut r, k, item, &mut t.condition),
                    }
                }
                ai.targets.push(t);
            }
            "group" => {
                let mut g = Group { index: 0, name: String::new(), units: Vec::new() };
                for (key, item) in r.items(s, &["index", "name", "unit", "unit_name", "unit_test", "unit_test_end"]) {
                    match key.as_str() {
                        "index" => g.index = r.int(item),
                        "name" => g.name = r.string(item),
                        "unit" => {
                            let t = item.value_text();
                            let parts: Vec<&str> = t.split(',').collect();
                            if parts.len() != 4 {
                                r.err(item, "an id, quantity, most, condition (-1 none, -2 its own)");
                                continue;
                            }
                            let id = r.code(parts[0], item);
                            let n: Vec<u32> = parts[1..].iter().map(|p| p.trim().parse::<i32>().map(|v| v as u32).unwrap_or(0)).collect();
                            g.units.push(GroupUnit { id, quantity: n[0], max: n[1], condition_index: n[2], condition: empty() });
                        }
                        k => match g.units.last_mut() {
                            Some(u) => own(&mut r, k.trim_start_matches("unit_").replace("name", "condition_name").as_str(), item, &mut u.condition),
                            None => r.err(item, format!("{k} goes after a unit= line")),
                        },
                    }
                }
                ai.groups.push(g);
            }
            "player" => {
                let mut p = Player { index: 0, team: 0, race: 0, color: 0, handicap: 100, ai: 0, difficulty: 1, script: String::new() };
                for (key, item) in r.items(s, &["index", "team", "race", "color", "handicap", "ai", "difficulty", "script"]) {
                    match key.as_str() {
                        "index" => p.index = r.int(item),
                        "team" => p.team = r.int(item),
                        "race" => p.race = r.int(item),
                        "color" => p.color = r.int(item),
                        "handicap" => p.handicap = r.int(item),
                        "ai" => p.ai = r.int(item),
                        "difficulty" => p.difficulty = r.int(item),
                        _ => p.script = r.string(item),
                    }
                }
                ai.players.push(p);
            }
            other => {
                let span = s.name.span;
                r.errors.push(ParseError {
                    message: format!("no section [{other}]: condition, build, harvest, target, group, player"),
                    line: span.start_line,
                    col: span.start_col,
                    end_col: span.end_col,
                });
            }
        }
    }
    let ai = r.errors.is_empty().then_some(ai);
    Parsed { ai, errors: r.errors }
}

#[cfg(test)]
#[path = "text.test.rs"]
mod tests;
