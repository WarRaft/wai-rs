//! World Editor's AI files (`.wai`, a map's `war3map.wai`): what the AI
//! Editor makes an AI of, its heroes, what it builds, how it harvests,
//! what it attacks and with what; the game doesn't read it, the editor
//! makes a script (`.ai`) of it.
//!
//! The layout, worked out from the community's descriptions (wc3c.net's,
//! XGM's) and checked on Blizzard's two (`AI Scripts\GruntMaster.wai`,
//! `WyrmMonger.wai`, written back byte for byte); all integers 32 bits,
//! little endian, strings ending in a 0:
//!
//! - version (2), name, race (0 custom, 1 Human, 2 Orc, 3 Undead, 4 Night
//!   Elf), options (flags: `Options`), how many workers and buildings
//!   follow (4) and they (gold worker, wood worker, base, mine building);
//! - how many conditions, an integer (7), and the conditions: index, name,
//!   and its test (`Condition`);
//! - three heroes (0 for none), six chances (percent) of each order of
//!   them, nine lists of ten skills (hero 1 first, 2, 3; each three
//!   times: the order of the heroes);
//! - the build priorities, harvest priorities, targets (each a count and
//!   them, `Build`, `Harvest`, `Target`);
//! - repeat waves, minimum forces, initial delay; the attack groups
//!   (`Group`) and waves (`Wave`);
//! - an integer (1), the game's options for the test (flags), its speed,
//!   the map tested on, its players (`Player`), an integer (0).
//!
//! A condition's test is a condition function (`GetBooleanAnd`,
//! `OperatorCompareInteger`) and its parameters as a trigger's are stored
//! (`wtg_rs::Param`), the calls in it the trigger editor's
//! (`UI\TriggerData.txt`) and the AI editor's (`UI\AIEditorData.txt`'s
//! `[AIFunctions]`): how many parameters each takes is theirs to say.

pub mod script;
pub mod text;

use parser_rs::bin::{BinResult, Rawcode, Reader, Writer};
use wtg_rs::{Param, TriggerData};

/// The functions a `.wai`'s conditions call: the trigger editor's
/// (`TriggerData.txt`) and the AI editor's (`AIEditorData.txt`'s
/// `[AIFunctions]`, calls as `[TriggerCalls]`'s are).
pub fn functions(trigger_data: &str, ai_editor_data: &str) -> TriggerData {
    TriggerData::parse(&trigger_data_with_ai(trigger_data, ai_editor_data))
}

/// `text`'s section `from` (its lines) as a section `to` after it.
fn section_as(text: &str, from: &str, to: &str) -> String {
    let mut on = false;
    let mut out = format!("\n[{to}]\n");
    for line in parser_rs::lines::lines(text) {
        let t = line.trim();
        if t.starts_with('[') {
            on = t.eq_ignore_ascii_case(&format!("[{from}]"));
            continue;
        }
        if on {
            out += line;
            out.push('\n');
        }
    }
    out
}

/// The trigger editor's data with the AI editor's functions among its
/// calls (`[AIFunctions]` as `[TriggerCalls]`): what the AI editor's
/// conditions are read, shown and edited with.
pub fn trigger_data_with_ai(trigger_data: &str, ai_editor_data: &str) -> String {
    trigger_data.to_string() + &section_as(ai_editor_data, "AIFunctions", "TriggerCalls")
}

/// The trigger editor's strings with the AI editor's functions' phrases
/// among its calls' (`TriggerStrings.txt`'s `[AIFunctionStrings]` as
/// `[TriggerCallStrings]`).
pub fn trigger_strings_with_ai(trigger_strings: &str) -> String {
    trigger_strings.to_string() + &section_as(trigger_strings, "AIFunctionStrings", "TriggerCallStrings")
}

/// A condition: one of the list's (`index`, `name`), or one a priority
/// has of its own (an empty name).
#[derive(Debug, Clone, PartialEq)]
pub struct Condition {
    /// The list's: its index; `None` in a priority.
    pub index: Option<u32>,
    pub name: String,
    /// Its test, none for an empty one.
    pub test: Option<Test>,
}

/// A condition's test: a condition function and its parameters.
#[derive(Debug, Clone, PartialEq)]
pub struct Test {
    pub name: String,
    /// 0 when it takes no parameters (none follow).
    pub has_params: u32,
    pub params: Vec<Param>,
    /// After them: an integer (0).
    pub end: u32,
}

/// Which condition a priority, a target or a group's unit has.
pub const NO_CONDITION: u32 = 0xFFFF_FFFF;
/// Its own (`Condition` after it), not one of the list's.
pub const OWN_CONDITION: u32 = 0xFFFF_FFFE;

/// A build priority.
#[derive(Debug, Clone, PartialEq)]
pub struct Build {
    /// 0 (the priorities' kind: 0 build, 1 harvest, 2 target).
    pub tag: u32,
    /// 0 a unit, 1 an upgrade, 2 an expansion (`XEIA`).
    pub what: u32,
    pub id: Rawcode,
    /// 0 main, 1-9 an expansion, -3 to -11 the current mine 1-9 (`0xFFFFFFFD` ...), -1 any.
    pub town: u32,
    /// [`NO_CONDITION`], [`OWN_CONDITION`] or a condition's index.
    pub condition_index: u32,
    pub condition: Condition,
}

/// A harvest priority.
#[derive(Debug, Clone, PartialEq)]
pub struct Harvest {
    /// 1.
    pub tag: u32,
    /// 0 gold, 1 lumber.
    pub resource: u32,
    pub town: u32,
    /// How many workers (0-90), -1 all, -2 all not attacking.
    pub workers: u32,
    pub condition_index: u32,
    pub condition: Condition,
}

/// A target.
#[derive(Debug, Clone, PartialEq)]
pub struct Target {
    /// 2.
    pub tag: u32,
    /// 0 the common allied target, 1 a new expansion's place, 2 an enemy's
    /// major assault, 3 an enemy's expansion, 4 any enemy town, 5 a creep
    /// camp, 6 buying a goblin zeppelin.
    pub target: u32,
    /// A creep camp's: its least and most strength, and whether flyers may
    /// be.
    pub creeps: Option<[u32; 3]>,
    pub condition_index: u32,
    pub condition: Condition,
}

/// An attack group.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub index: u32,
    pub name: String,
    pub units: Vec<GroupUnit>,
}

/// A unit of an attack group.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupUnit {
    /// Its type; `1HIA`, `2HIA`, `3HIA` the AI's first, second, third hero.
    pub id: Rawcode,
    /// How many (0-90; -1 all), and at most.
    pub quantity: u32,
    pub max: u32,
    pub condition_index: u32,
    pub condition: Condition,
}

/// An attack wave: a group's index, a delay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wave {
    pub group: u32,
    pub delay: u32,
}

/// A player of the AI editor's test.
#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    pub index: u32,
    pub team: u32,
    /// 1 Human, 2 Orc, 8 Undead, 4 Night Elf, 32 random (the game's race flags).
    pub race: u32,
    pub color: u32,
    pub handicap: u32,
    /// 0 standard, 1 user, 3 ..., 4 custom, 12 the AI being made.
    pub ai: u32,
    /// 0 easy, 1 normal, 2 insane.
    pub difficulty: u32,
    /// A custom AI's script.
    pub script: String,
}

/// A whole `.wai`.
#[derive(Debug, Clone, PartialEq)]
pub struct Ai {
    pub version: u32,
    pub name: String,
    pub race: u32,
    pub options: u32,
    /// Gold worker, wood worker, base building, mine building.
    pub workers: Vec<Rawcode>,
    /// After the conditions' count: an integer (7).
    pub conditions_unknown: u32,
    pub conditions: Vec<Condition>,
    pub heroes: [Rawcode; 3],
    /// The chances (percent) of each order of the heroes.
    pub hero_orders: [u32; 6],
    /// Nine lists of ten skills.
    pub skills: Vec<[Rawcode; 10]>,
    pub build: Vec<Build>,
    pub harvest: Vec<Harvest>,
    pub targets: Vec<Target>,
    pub repeat_waves: u32,
    pub minimum_forces: u32,
    pub initial_delay: u32,
    pub groups: Vec<Group>,
    pub waves: Vec<Wave>,
    /// An integer (1).
    pub test_unknown: u32,
    /// The test's game options (flags) and speed.
    pub game_options: u32,
    pub game_speed: u32,
    /// The map the test is played on.
    pub map: String,
    pub players: Vec<Player>,
    /// The last integer (0).
    pub end: u32,
}

fn condition(r: &mut Reader, data: &TriggerData, indexed: bool) -> BinResult<Condition> {
    let index = if indexed { Some(r.u32()?) } else { None };
    let name = r.cstr()?;
    let defined = r.u32()?;
    let test = if defined != 0 {
        let name = r.cstr()?;
        let has_params = r.u32()?;
        let params = if has_params != 0 {
            let n = wtg_rs::param_count(r, data, 1, &name)?;
            (0..n).map(|_| wtg_rs::read_param(r, data)).collect::<BinResult<_>>()?
        } else {
            Vec::new()
        };
        Some(Test { name, has_params, params, end: r.u32()? })
    } else {
        None
    };
    Ok(Condition { index, name, test })
}

fn write_condition(w: &mut Writer, c: &Condition) -> BinResult<()> {
    if let Some(i) = c.index {
        w.u32(i);
    }
    w.cstr(&c.name)?;
    match &c.test {
        None => w.u32(0),
        Some(t) => {
            w.u32(1);
            w.cstr(&t.name)?;
            w.u32(t.has_params);
            for p in &t.params {
                wtg_rs::write_param(w, p)?;
            }
            w.u32(t.end);
        }
    }
    Ok(())
}

fn count(r: &mut Reader) -> BinResult<usize> {
    let n = r.u32()? as usize;
    if n > r.remaining() {
        return Err(r.error(format!("{n} things, more than the bytes left")));
    }
    Ok(n)
}

/// Reads a `.wai`; `data` says how many parameters each function of its
/// conditions takes ([`functions`]).
pub fn parse(bytes: &[u8], data: &TriggerData) -> BinResult<Ai> {
    let r = &mut Reader::new(bytes);
    let version = r.u32()?;
    if version != 2 {
        return Err(r.error(format!("version {version}: only 2 is known")));
    }
    let name = r.cstr()?;
    let race = r.u32()?;
    let options = r.u32()?;
    let n = count(r)?;
    let workers = (0..n).map(|_| r.rawcode()).collect::<BinResult<_>>()?;
    let n = count(r)?;
    let conditions_unknown = r.u32()?;
    let conditions = (0..n).map(|_| condition(r, data, true)).collect::<BinResult<_>>()?;
    let heroes = [r.rawcode()?, r.rawcode()?, r.rawcode()?];
    let mut hero_orders = [0; 6];
    for o in &mut hero_orders {
        *o = r.u32()?;
    }
    let mut skills = Vec::new();
    for _ in 0..9 {
        let mut list = [Rawcode::NONE; 10];
        for s in &mut list {
            *s = r.rawcode()?;
        }
        skills.push(list);
    }
    let n = count(r)?;
    let build = (0..n)
        .map(|_| Ok(Build { tag: r.u32()?, what: r.u32()?, id: r.rawcode()?, town: r.u32()?, condition_index: r.u32()?, condition: condition(r, data, false)? }))
        .collect::<BinResult<_>>()?;
    let n = count(r)?;
    let harvest = (0..n)
        .map(|_| Ok(Harvest { tag: r.u32()?, resource: r.u32()?, town: r.u32()?, workers: r.u32()?, condition_index: r.u32()?, condition: condition(r, data, false)? }))
        .collect::<BinResult<_>>()?;
    let n = count(r)?;
    let targets = (0..n)
        .map(|_| {
            let tag = r.u32()?;
            let target = r.u32()?;
            let creeps = if target == 5 { Some([r.u32()?, r.u32()?, r.u32()?]) } else { None };
            Ok(Target { tag, target, creeps, condition_index: r.u32()?, condition: condition(r, data, false)? })
        })
        .collect::<BinResult<_>>()?;
    let repeat_waves = r.u32()?;
    let minimum_forces = r.u32()?;
    let initial_delay = r.u32()?;
    let n = count(r)?;
    let groups = (0..n)
        .map(|_| {
            let index = r.u32()?;
            let name = r.cstr()?;
            let n = count(r)?;
            let units = (0..n)
                .map(|_| Ok(GroupUnit { id: r.rawcode()?, quantity: r.u32()?, max: r.u32()?, condition_index: r.u32()?, condition: condition(r, data, false)? }))
                .collect::<BinResult<_>>()?;
            Ok(Group { index, name, units })
        })
        .collect::<BinResult<_>>()?;
    let n = count(r)?;
    let waves = (0..n).map(|_| Ok(Wave { group: r.u32()?, delay: r.u32()? })).collect::<BinResult<_>>()?;
    let test_unknown = r.u32()?;
    let game_options = r.u32()?;
    let game_speed = r.u32()?;
    let map = r.cstr()?;
    let n = count(r)?;
    let players = (0..n)
        .map(|_| {
            Ok(Player {
                index: r.u32()?,
                team: r.u32()?,
                race: r.u32()?,
                color: r.u32()?,
                handicap: r.u32()?,
                ai: r.u32()?,
                difficulty: r.u32()?,
                script: r.cstr()?,
            })
        })
        .collect::<BinResult<_>>()?;
    let end = r.u32()?;
    if r.remaining() != 0 {
        return Err(r.error(format!("{} bytes after the end", r.remaining())));
    }
    Ok(Ai {
        version,
        name,
        race,
        options,
        workers,
        conditions_unknown,
        conditions,
        heroes,
        hero_orders,
        skills,
        build,
        harvest,
        targets,
        repeat_waves,
        minimum_forces,
        initial_delay,
        groups,
        waves,
        test_unknown,
        game_options,
        game_speed,
        map,
        players,
        end,
    })
}

impl Ai {
    /// The file's bytes, as [`parse`] reads them.
    pub fn to_bytes(&self) -> BinResult<Vec<u8>> {
        let mut writer = Writer::new();
        let w = &mut writer;
        w.u32(self.version);
        w.cstr(&self.name)?;
        w.u32(self.race);
        w.u32(self.options);
        w.u32(self.workers.len() as u32);
        for c in &self.workers {
            w.rawcode(*c);
        }
        w.u32(self.conditions.len() as u32);
        w.u32(self.conditions_unknown);
        for c in &self.conditions {
            write_condition(w, c)?;
        }
        for h in self.heroes {
            w.rawcode(h);
        }
        for o in self.hero_orders {
            w.u32(o);
        }
        for list in &self.skills {
            for s in list {
                w.rawcode(*s);
            }
        }
        w.u32(self.build.len() as u32);
        for b in &self.build {
            w.u32(b.tag);
            w.u32(b.what);
            w.rawcode(b.id);
            w.u32(b.town);
            w.u32(b.condition_index);
            write_condition(w, &b.condition)?;
        }
        w.u32(self.harvest.len() as u32);
        for h in &self.harvest {
            w.u32(h.tag);
            w.u32(h.resource);
            w.u32(h.town);
            w.u32(h.workers);
            w.u32(h.condition_index);
            write_condition(w, &h.condition)?;
        }
        w.u32(self.targets.len() as u32);
        for t in &self.targets {
            w.u32(t.tag);
            w.u32(t.target);
            if let Some(c) = t.creeps {
                c.iter().for_each(|v| w.u32(*v));
            }
            w.u32(t.condition_index);
            write_condition(w, &t.condition)?;
        }
        w.u32(self.repeat_waves);
        w.u32(self.minimum_forces);
        w.u32(self.initial_delay);
        w.u32(self.groups.len() as u32);
        for g in &self.groups {
            w.u32(g.index);
            w.cstr(&g.name)?;
            w.u32(g.units.len() as u32);
            for u in &g.units {
                w.rawcode(u.id);
                w.u32(u.quantity);
                w.u32(u.max);
                w.u32(u.condition_index);
                write_condition(w, &u.condition)?;
            }
        }
        w.u32(self.waves.len() as u32);
        for v in &self.waves {
            w.u32(v.group);
            w.u32(v.delay);
        }
        w.u32(self.test_unknown);
        w.u32(self.game_options);
        w.u32(self.game_speed);
        w.cstr(&self.map)?;
        w.u32(self.players.len() as u32);
        for p in &self.players {
            for v in [p.index, p.team, p.race, p.color, p.handicap, p.ai, p.difficulty] {
                w.u32(v);
            }
            w.cstr(&p.script)?;
        }
        w.u32(self.end);
        Ok(writer.into_bytes())
    }
}

#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;
