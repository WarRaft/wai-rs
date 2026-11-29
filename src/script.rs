//! The script World Editor's AI Editor exports of an AI (`.ai`, JASS over
//! `common.ai`), made as it makes it: its template filled in, line for
//! line, CRLF line breaks (checked on the user's exports of Blizzard's two,
//! `tests/blizzard`, byte for byte but the date).
//!
//! What it's filled with, as the exports show it:
//!
//! - the conditions: a global `gCond_<name>` each (spaces as `_`), set in
//!   `UpdateConditions` to its test as JASS (`( a and b )`, `( a >= b )`,
//!   `GetGold(  )`, `GetUnitGoldCost( 'obar' )`: the AI editor's spaces);
//! - the options (`Ai::options`' bits, in `InitOptions`' order; Remove
//!   Injuries in the attack loop, Set Player Name in `main`);
//! - the heroes and their skills (`SetHero`, `SelectHeroes`);
//! - the build priorities: `SetBuildAll` with how many of that type in that
//!   town so far, an expansion `BuildExpansion` of the base and mine
//!   building; the harvest priorities (`HarvestGold`, `HarvestWood`);
//!   side by side the same condition one `if` (its own condition as its
//!   test);
//! - the attack groups (the waves' in their order, then the minimum
//!   forces'), the waves, the minimum forces and the targets.
//!
//! What neither export has is made as the rest suggests (and said so in
//! the README): a target of type 6 (a zeppelin), more than one order of
//! heroes, delays between waves, towns other than a current mine or any.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use parser_rs::bin::Rawcode;
use wtg_rs::Param;

use crate::{Ai, Condition, NO_CONDITION, OWN_CONDITION, Test};

/// What a condition's test is written with: each function's argument
/// types, each preset's script text, the types whose values are object ids
/// (in quotes: `'hfoo'`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Words {
    args: HashMap<String, Vec<String>>,
    presets: HashMap<String, String>,
    codes: HashSet<String>,
}

impl Words {
    /// From the game's `UI\TriggerData.txt` and `UI\AIEditorData.txt`.
    pub fn parse(trigger_data: &str, ai_editor_data: &str) -> Words {
        let mut w = Words::default();
        for (text, own) in [(trigger_data, false), (ai_editor_data, true)] {
            let mut section = String::new();
            for line in parser_rs::lines::lines(text) {
                let t = line.trim();
                if let Some(s) = t.strip_prefix('[') {
                    section = s.trim_end_matches(']').to_string();
                    continue;
                }
                if t.is_empty() || t.starts_with("//") || t.starts_with('_') {
                    continue;
                }
                let Some((key, value)) = t.split_once('=') else { continue };
                let fields: Vec<&str> = value.split(',').map(str::trim).collect();
                match (section.as_str(), own) {
                    ("TriggerConditions", false) => {
                        w.args.entry(key.to_string()).or_insert_with(|| fields.iter().skip(1).filter(|f| !f.is_empty()).map(|f| f.to_string()).collect());
                    }
                    ("TriggerCalls", false) | ("AIFunctions", true) => {
                        w.args.entry(key.to_string()).or_insert_with(|| fields.iter().skip(3).filter(|f| !f.is_empty()).map(|f| f.to_string()).collect());
                    }
                    ("TriggerParams", false) => {
                        if let Some(v) = fields.get(2) {
                            w.presets.insert(key.to_string(), v.trim_matches('"').to_string());
                        }
                    }
                    ("TriggerTypes", false) => {
                        if fields.get(4) == Some(&"integer") && key.ends_with("code") {
                            w.codes.insert(key.to_string());
                        }
                    }
                    _ => {}
                }
            }
        }
        w
    }
}

/// The comparison and arithmetic functions written as `( a op b )`.
fn is_operator(name: &str) -> bool {
    name.starts_with("OperatorCompare") || matches!(name, "OperatorInt" | "OperatorReal")
}

fn param_jass(w: &Words, p: &Param, ty: &str) -> String {
    match (&p.call, p.kind) {
        (Some(c), _) => call_jass(w, &c.name, &c.params),
        (None, 0) => w.presets.get(&p.value).cloned().unwrap_or_else(|| p.value.clone()),
        (None, _) if w.codes.contains(ty) => format!("'{}'", p.value),
        (None, _) if ty == "string" => wtg_rs::text::jass_string(&p.value),
        (None, _) => p.value.clone(),
    }
}

fn call_jass(w: &Words, name: &str, params: &[Param]) -> String {
    let types = w.args.get(name).cloned().unwrap_or_default();
    let arg = |i: usize| param_jass(w, &params[i], types.get(i).map_or("", String::as_str));
    match name {
        "GetBooleanAnd" if params.len() == 2 => format!("( {} and {} )", arg(0), arg(1)),
        "GetBooleanOr" if params.len() == 2 => format!("( {} or {} )", arg(0), arg(1)),
        n if is_operator(n) && params.len() == 3 => format!("( {} {} {} )", arg(0), arg(1), arg(2)),
        _ if params.is_empty() => format!("{name}(  )"),
        _ => format!("{name}( {} )", (0..params.len()).map(arg).collect::<Vec<_>>().join(", ")),
    }
}

/// A test as JASS: `( GetGold(  ) >= 500 )`.
pub fn test_jass(w: &Words, t: &Test) -> String {
    call_jass(w, &t.name, &t.params)
}

/// The global of the list's condition named `name`.
fn global(name: &str) -> String {
    format!("gCond_{}", name.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect::<String>())
}

/// An id as the script writes it: a hero of the AI's (`1HIA`) its global.
fn id_jass(c: Rawcode) -> String {
    match &c.0 {
        b"1HIA" => "hero_id".into(),
        b"2HIA" => "hero_id2".into(),
        b"3HIA" => "hero_id3".into(),
        _ => format!("'{c}'"),
    }
}

/// A town: any (-1), the main one (0), the current mine's k-th (`mine + k`).
fn town_jass(town: u32) -> String {
    match town as i32 {
        -1 => "-1".into(),
        t if t <= -3 => format!("mine + {}", -3 - t),
        t => t.to_string(),
    }
}

/// Lines into a block: `if (test) then` for a condition, the lines one
/// level in; side by side the same condition one block.
struct Blocks<'a> {
    ai: &'a Ai,
    words: &'a Words,
    out: String,
    /// The condition (its index) the open block is of.
    open: Option<u32>,
    indent: usize,
}

impl Blocks<'_> {
    fn test(&self, index: u32, own: &Condition) -> Option<String> {
        match index {
            NO_CONDITION => None,
            OWN_CONDITION => Some(own.test.as_ref().map_or("false".into(), |t| test_jass(self.words, t))),
            i => Some(self.ai.conditions.iter().find(|c| c.index == Some(i)).map_or(format!("gCond_{i}"), |c| global(&c.name))),
        }
    }

    /// Before a thing of condition `index` (its own `own`): the block it
    /// goes in.
    fn enter(&mut self, index: u32, own: &Condition) {
        let same = index != OWN_CONDITION && self.open == Some(index);
        if same || (index == NO_CONDITION && self.open.is_none()) {
            return;
        }
        self.close();
        if let Some(test) = self.test(index, own) {
            self.line(&format!("if ({test}) then"));
            self.indent += 1;
            self.open = Some(index);
        }
    }

    fn close(&mut self) {
        if self.open.take().is_some() {
            self.indent -= 1;
            self.line("endif");
        }
    }

    fn line(&mut self, text: &str) {
        let _ = write!(self.out, "{}{text}\r\n", "    ".repeat(self.indent));
    }

    fn blank(&mut self) {
        self.out += "\r\n";
    }
}

fn banner(out: &mut String, title: &str) {
    let _ = write!(out, "//***************************************************************************\r\n//*\r\n//*  {title}\r\n//*\r\n//***************************************************************************\r\n\r\n");
}

const RULE: &str = "//===========================================================================\r\n";

/// Lines of the template as they are.
fn fixed(out: &mut String, text: &str) {
    for line in text.lines() {
        out.push_str(line);
        out.push_str("\r\n");
    }
}

/// The script of `ai`, its header saying it was made at `date` (World
/// Editor's `Sun Nov 29 10:44:57 2026`).
pub fn script(ai: &Ai, words: &Words, date: &str) -> String {
    let mut out = String::new();
    let o = |bit: u32| ai.options & bit != 0;
    let tf = |bit: u32| if ai.options & bit != 0 { "true" } else { "false" };
    let _ = write!(
        out,
        "{RULE}// \r\n// {}\r\n// \r\n//   Warcraft III AI script\r\n//   Generated by the Warcraft III World Editor\r\n//   Date: {date}\r\n// \r\n{RULE}\r\n",
        ai.name
    );
    // Globals.
    banner(&mut out, "Global Variables");
    out += "globals\r\n";
    let var = |out: &mut String, ty: &str, name: &str, value: &str| {
        let _ = write!(out, "    {ty:<24}{name:<27}= {value}\r\n");
    };
    for (n, v) in [("attackWave", "1"), ("nextDelay", "0"), ("awGold", "0"), ("awWood", "0")] {
        var(&mut out, "integer", n, v);
    }
    if !ai.conditions.is_empty() {
        out += "\r\n    // Conditions\r\n";
        for c in &ai.conditions {
            var(&mut out, "boolean", &global(&c.name), "false");
        }
    }
    out += "endglobals\r\n\r\n";
    // Utility functions.
    banner(&mut out, "Utility Functions");
    let (gold, wood) = (ai.workers.first().copied().unwrap_or(Rawcode::NONE), ai.workers.get(1).copied().unwrap_or(Rawcode::NONE));
    out += RULE;
    fixed(
        &mut out,
        "function CheckLastCommand takes boolean pop returns integer
    local integer cmd = GetLastCommand()
    if (pop) then
        call PopLastCommand(  )
    endif
    return cmd
endfunction
",
    );
    out += "\r\n";
    out += RULE;
    fixed(
        &mut out,
        "function CheckLastCommandData takes boolean pop returns integer
    local integer data = GetLastData()
    if (pop) then
        call PopLastCommand(  )
    endif
    return data
endfunction
",
    );
    out += "\r\n";
    out += RULE;
    fixed(
        &mut out,
        "function TotalFoodProduced takes nothing returns integer
    return GetPlayerState(ai_player,PLAYER_STATE_RESOURCE_FOOD_CAP)
endfunction
",
    );
    out += "\r\n";
    out += RULE;
    fixed(
        &mut out,
        "function ExpansionNeeded takes nothing returns boolean
    return take_exp
endfunction
",
    );
    out += "\r\n";
    out += RULE;
    fixed(
        &mut out,
        "function BuildExpansion takes integer hallID, integer mineID returns nothing
    if (HallsCompleted(hallID)) then
        call SetBuildExpa( TownCount(hallID) + 1, mineID )
    endif
endfunction
",
    );
    out += "\r\n";
    out += RULE;
    fixed(
        &mut out,
        "function CurrentAttackWave takes nothing returns integer
    return attackWave
endfunction
",
    );
    out += "\r\n";
    out += RULE;
    fixed(
        &mut out,
        "function ResetAttackUnits takes nothing returns nothing
    set awGold = 0
    set awWood = 0
    call InitAssaultGroup(  )
endfunction
",
    );
    out += "\r\n";
    out += RULE;
    let _ = write!(
        out,
        "function AddAttackUnit takes integer minQty, integer maxQty, integer unitID returns nothing\r\n    // Track attacking gold workers\r\n    if (unitID == '{gold}') then\r\n        set awGold = awGold + minQty\r\n    endif\r\n\r\n    // Track attacking wood workers\r\n    if (unitID == '{wood}') then\r\n        set awWood = awWood + minQty\r\n    endif\r\n\r\n    call SetAssaultGroup( minQty, maxQty, unitID )\r\nendfunction\r\n\r\n"
    );
    // Options.
    banner(&mut out, "Basic Options");
    out += RULE;
    out += "function InitOptions takes nothing returns nothing\r\n";
    if o(0x1) {
        out += "    call SetMeleeAI(  )\r\n";
    }
    for (call, bit) in [
        ("SetDefendPlayer", 0x8000),
        ("SetRandomPaths", 0x4000),
        ("SetTargetHeroes", 0x2),
        ("SetPeonsRepair", 0x4),
        ("SetHeroesFlee", 0x8),
        ("SetHeroesBuyItems", 0x1_0000),
        ("SetUnitsFlee", 0x10),
        ("SetGroupsFlee", 0x20),
        ("SetWatchMegaTargets", 0x40),
        ("SetIgnoreInjured", 0x80),
        ("SetHeroesTakeItems", 0x100),
        ("SetSlowChopping", 0x200),
        ("SetCaptainChanges", 0x400),
        ("SetSmartArtillery", 0x800),
    ] {
        let _ = write!(out, "    call {call}( {} )\r\n", tf(bit));
    }
    out += "endfunction\r\n\r\n";
    // Conditions.
    banner(&mut out, "Conditions");
    out += RULE;
    out += "// Updates the values of all preset conditions\r\n";
    out += RULE;
    out += "function UpdateConditions takes nothing returns nothing\r\n";
    for c in &ai.conditions {
        let test = c.test.as_ref().map_or("false".into(), |t| test_jass(words, t));
        let _ = write!(out, "    set {} = {test}\r\n", global(&c.name));
    }
    out += "endfunction\r\n\r\n";
    // Heroes.
    banner(&mut out, "Heroes");
    out += RULE;
    out += "// Stores hero ID and skills\r\n";
    out += RULE;
    out += "function SetHero takes integer order, integer heroid returns nothing\r\n";
    let heroes: Vec<(usize, Rawcode)> = ai.heroes.iter().copied().enumerate().filter(|(_, h)| !h.is_none()).collect();
    for order in 0..heroes.len() {
        let n = order + 1;
        let suffix = if n == 1 { String::new() } else { n.to_string() };
        let _ = write!(out, "    {}if (order == {n}) then\r\n        set hero_id{suffix} = heroid\r\n", if order == 0 { "" } else { "else" });
        for (i, (h, hero)) in heroes.iter().enumerate() {
            let _ = write!(out, "        {}if (heroid == '{hero}') then\r\n", if i == 0 { "" } else { "else" });
            let skills = ai.skills.get(h * 3 + order).copied().unwrap_or([Rawcode::NONE; 10]);
            for (level, s) in skills.iter().enumerate() {
                let _ = write!(out, "            set skills{n}[{:>2}] = '{s}'\r\n", level + 1);
            }
        }
        if !heroes.is_empty() {
            out += "        endif\r\n";
        }
    }
    if !heroes.is_empty() {
        out += "    endif\r\n";
    }
    out += "endfunction\r\n\r\n";
    out += RULE;
    out += "// Selects hero IDs for three possible heroes\r\n";
    out += RULE;
    out += "function SelectHeroes takes nothing returns nothing\r\n    local integer roll = GetRandomInt(1,100)\r\n";
    // The orders of the heroes (1 2 3, 1 3 2, 2 1 3 ...), by chance.
    const ORDERS: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
    let chances: Vec<(usize, u32)> = ai.hero_orders.iter().copied().enumerate().filter(|(_, p)| *p > 0).collect();
    let set_heroes = |out: &mut String, order: [usize; 3], indent: &str| {
        let mut slot = 0;
        for h in order {
            if let Some((_, hero)) = heroes.iter().find(|(i, _)| *i == h) {
                slot += 1;
                let _ = write!(out, "{indent}call SetHero( {slot}, '{hero}' )\r\n");
            }
        }
    };
    if chances.len() <= 1 {
        set_heroes(&mut out, ORDERS[chances.first().map_or(0, |c| c.0)], "    ");
    } else {
        let mut sum = 0;
        for (k, (i, p)) in chances.iter().enumerate() {
            sum += p;
            let _ = write!(out, "    {}if (roll <= {sum}) then\r\n", if k == 0 { "" } else { "else" });
            set_heroes(&mut out, ORDERS[*i], "        ");
        }
        out += "    endif\r\n";
    }
    out += "endfunction\r\n\r\n";
    out += RULE;
    out += "// Returns the hero skill for the given hero and level\r\n";
    out += RULE;
    fixed(
        &mut out,
        "function ChooseHeroSkill takes nothing returns integer
    local integer curHero = GetHeroId()
    local integer level = GetHeroLevelAI()

    if (level > max_hero_level) then
        set max_hero_level = level
    endif

    if (curHero == hero_id) then
        return skills1[level]
    elseif (curHero == hero_id2) then
        return skills2[level]
    elseif (curHero == hero_id3) then
        return skills3[level]
    endif
    return 0
endfunction
",
    );
    out += "\r\n";
    // Building and harvesting.
    banner(&mut out, "Building and Harvesting");
    out += RULE;
    out += "// Specifies building priorities for workers\r\n";
    out += RULE;
    out += "function BuildPriorities takes nothing returns nothing\r\n    local integer mine = TownWithMine()\r\n";
    let mut b = Blocks { ai, words, out: String::new(), open: None, indent: 1 };
    let mut counts: HashMap<(u32, Rawcode, u32), u32> = HashMap::new();
    for p in &ai.build {
        b.enter(p.condition_index, &p.condition);
        match p.what {
            2 => {
                let base = ai.workers.get(2).copied().unwrap_or(Rawcode::NONE);
                let mine = ai.workers.get(3).copied().unwrap_or(Rawcode::NONE);
                b.line(&format!("call BuildExpansion( '{base}', '{mine}' )"));
            }
            what => {
                let n = counts.entry((what, p.id, p.town)).or_insert(0);
                *n += 1;
                let kind = if what == 1 { "BUILD_UPGRADE" } else { "BUILD_UNIT" };
                let line = format!("call SetBuildAll( {kind}, {n}, {}, {} )", id_jass(p.id), town_jass(p.town));
                b.line(&line);
            }
        }
    }
    b.close();
    out += &b.out;
    out += "endfunction\r\n\r\n";
    out += RULE;
    out += "// Specifies harvesting priorities for workers\r\n";
    out += RULE;
    let _ = write!(
        out,
        "function HarvestPriorities takes nothing returns nothing\r\n    local integer mine = TownWithMine()\r\n    local integer allGold = GetUnitCountDone('{gold}')\r\n    local integer allWood = GetUnitCountDone('{wood}')\r\n    local integer numWorkers\r\n"
    );
    let mut b = Blocks { ai, words, out: String::new(), open: None, indent: 1 };
    for h in &ai.harvest {
        b.enter(h.condition_index, &h.condition);
        let (all, attacking, call) = if h.resource == 0 { ("allGold", "awGold", "HarvestGold") } else { ("allWood", "awWood", "HarvestWood") };
        let town = if h.resource == 0 { town_jass(h.town) } else { "mine".to_string() };
        match h.workers as i32 {
            -1 | -2 => {
                let n = if h.workers as i32 == -1 { all.to_string() } else { format!("{all} - {attacking}") };
                b.line(&format!("set numWorkers = {n}"));
                b.line("if (numWorkers > 0) then");
                b.indent += 1;
                b.line(&format!("call {call}( {town}, numWorkers )"));
                b.indent -= 1;
                b.line("endif");
            }
            n => {
                b.line(&format!("set numWorkers = {n}"));
                b.line(&format!("call {call}( {town}, numWorkers )"));
            }
        }
    }
    b.close();
    out += &b.out;
    out += "endfunction\r\n\r\n";
    out += RULE;
    out += "// Determines all building and harvesting assignments for workers\r\n";
    out += RULE;
    fixed(
        &mut out,
        "function WorkerAssignment takes nothing returns nothing
    loop
        call UpdateConditions(  )

        // Harvesting
        call ClearHarvestAI(  )
        call HarvestPriorities(  )

        // Building
        call InitBuildArray(  )
        call BuildPriorities(  )

        call Sleep( 2 )
    endloop
endfunction
",
    );
    out += "\r\n";
    // Attacking.
    banner(&mut out, "Attacking");
    // The groups: the waves', in their order, then the minimum forces'.
    let mut groups: Vec<u32> = Vec::new();
    for w in &ai.waves {
        if !groups.contains(&w.group) {
            groups.push(w.group);
        }
    }
    if !groups.contains(&ai.minimum_forces) {
        groups.push(ai.minimum_forces);
    }
    let group = |index: u32| ai.groups.iter().find(|g| g.index == index);
    let waves = ai.waves.len();
    out += RULE;
    out += "// Returns true if the minimum forces for an attack exist\r\n";
    out += RULE;
    let _ = write!(out, "function HaveMinimumAttackers takes nothing returns boolean\r\n    local integer count\r\n\r\n    // Check for attack wave limit\r\n    if (attackWave > {waves}) then\r\n        return false\r\n    endif\r\n\r\n");
    if let Some(g) = group(ai.minimum_forces) {
        let _ = write!(out, "    // Attack Group: {}\r\n", g.name);
        let mut b = Blocks { ai, words, out: String::new(), open: None, indent: 1 };
        for u in &g.units {
            b.enter(u.condition_index, &u.condition);
            b.line(&format!("set count = GetUnitCountDone( {} )", id_jass(u.id)));
            b.line(&format!("if (count < {}) then", u.quantity as i32));
            b.indent += 1;
            b.line("return false");
            b.indent -= 1;
            b.line("endif");
        }
        b.close();
        out += &b.out;
    }
    out += "    return true\r\nendfunction\r\n\r\n";
    out += RULE;
    out += "// Assigns units to attack based on the given attack group\r\n";
    out += RULE;
    out += "function PrepareAttackGroup takes integer groupID returns nothing\r\n    local integer all\r\n\r\n";
    for (k, index) in groups.iter().enumerate() {
        let Some(g) = group(*index) else { continue };
        let n = k + 1;
        let _ = write!(out, "{}// Attack Group #{n}: {}\r\n", if k == 0 { "    " } else { "        " }, g.name);
        let _ = write!(out, "    {}if (groupID == {n}) then\r\n", if k == 0 { "" } else { "else" });
        let mut b = Blocks { ai, words, out: String::new(), open: None, indent: 2 };
        for u in &g.units {
            b.enter(u.condition_index, &u.condition);
            let id = id_jass(u.id);
            if u.quantity as i32 == -1 {
                b.line(&format!("set all = GetUnitCountDone( {id} )"));
                if u.max as i32 != -1 {
                    b.line(&format!("set all = all - {}", u.max as i32));
                    b.line("if (all < 0) then");
                    b.indent += 1;
                    b.line("set all = 0");
                    b.indent -= 1;
                    b.line("endif");
                }
                b.line(&format!("call AddAttackUnit( all, all, {id} )"));
            } else {
                let q = format!("{},", u.quantity as i32);
                let m = format!("{},", u.max as i32);
                b.line(&format!("call AddAttackUnit( {q:<5}{m:<5}{id} )"));
            }
        }
        b.close();
        out += &b.out;
        out += "\r\n";
    }
    if !groups.is_empty() {
        out += "    endif\r\n";
    }
    out += "endfunction\r\n\r\n";
    out += RULE;
    out += "// Prepares an attack group based on the current attack wave\r\n";
    out += RULE;
    out += "function PrepareForces takes nothing returns nothing\r\n";
    for (k, w) in ai.waves.iter().enumerate() {
        let n = groups.iter().position(|g| *g == w.group).map_or(0, |p| p + 1);
        let _ = write!(out, "    {}if (attackWave == {}) then\r\n        call PrepareAttackGroup( {n} )\r\n", if k == 0 { "" } else { "else" }, k + 1);
    }
    if !ai.waves.is_empty() {
        out += "    endif\r\n";
    }
    out += "endfunction\r\n\r\n";
    out += RULE;
    out += "// Sleep delays for each attack wave\r\n";
    out += RULE;
    out += "function AttackWaveDelay takes integer inWave returns nothing\r\n    if (inWave < nextDelay) then\r\n        return\r\n    endif\r\n\r\n";
    let delayed: Vec<(usize, u32)> = ai.waves.iter().enumerate().filter(|(_, w)| w.delay > 0).map(|(k, w)| (k + 1, w.delay)).collect();
    for (k, (wave, delay)) in delayed.iter().enumerate() {
        let _ = write!(out, "    {}if (inWave == {wave}) then\r\n        call Sleep( {delay} )\r\n", if k == 0 { "" } else { "else" });
    }
    if !delayed.is_empty() {
        out += "    endif\r\n\r\n";
    }
    out += "    set nextDelay = inWave + 1\r\nendfunction\r\n\r\n";
    out += RULE;
    out += "// Advances attack wave counter\r\n";
    out += RULE;
    let _ = write!(
        out,
        "function AttackWaveUpdate takes nothing returns nothing\r\n    call AttackWaveDelay( attackWave )\r\n    set attackWave = attackWave + 1\r\n    if (attackWave > {waves}) then\r\n        set attackWave = {waves}\r\n        set nextDelay = attackWave + 1\r\n    endif\r\nendfunction\r\n\r\n"
    );
    out += RULE;
    out += "// Basic attack functionality\r\n";
    out += RULE;
    fixed(
        &mut out,
        "function AttackTarget takes unit target, boolean addAlliance returns nothing
    if (target == null) then
        return
    endif
    if (addAlliance) then
        call SetAllianceTarget( target )
    endif
    call FormGroup( 3, true )
    call AttackMoveKillA( target )
    if (not addAlliance) then
        call SetAllianceTarget( null )
    endif
endfunction
",
    );
    out += "\r\n";
    out += RULE;
    out += "// Initiates an attack based on target priorities\r\n";
    out += RULE;
    fixed(
        &mut out,
        "function LaunchAttack takes nothing returns nothing
    local unit target = null
    local boolean setAlly = true

    // Don't launch any attack while town is threatened
    if (TownThreatened()) then
        call Sleep( 2 )
        return
    endif
",
    );
    out += "\r\n    // Target Priority #1\r\n";
    let mut b = Blocks { ai, words, out: String::new(), open: None, indent: 1 };
    for (k, t) in ai.targets.iter().enumerate() {
        b.enter(t.condition_index, &t.condition);
        b.line("if (target == null) then");
        b.indent += 1;
        match t.target {
            0 => {
                b.line("set target = GetAllianceTarget()");
                b.line("if (target != null) then");
                b.line("    set setAlly = false");
                b.line("endif");
            }
            1 => {
                b.line("set target = GetExpansionFoe()");
                b.line("if (target != null) then");
                b.line("    set take_exp = false");
                b.line("endif");
            }
            2 => b.line("set target = GetMegaTarget()"),
            3 => b.line("set target = GetEnemyExpansion()"),
            4 => {
                b.line("set target = GetEnemyExpansion()");
                b.line("if (target == null) then");
                b.line("    call StartGetEnemyBase(  )");
                b.line("    loop");
                b.line("        exitwhen (not WaitGetEnemyBase())");
                b.line("        call SuicideSleep( 1 )");
                b.line("    endloop");
                b.line("    set target = GetEnemyBase()");
                b.line("endif");
            }
            5 => {
                let [least, most, flyers] = t.creeps.unwrap_or([0, 0, 0]);
                b.line(&format!("set target = GetCreepCamp( {least}, {most}, {} )", if flyers != 0 { "true" } else { "false" }));
            }
            // Not in the exports: buying a goblin zeppelin.
            _ => b.line("call PurchaseZeppelin(  )"),
        }
        b.indent -= 1;
        b.line("endif");
        b.blank();
        if k + 1 < ai.targets.len() {
            b.line(&format!("// Target Priority #{}", k + 2));
        }
    }
    b.close();
    out += &b.out;
    fixed(
        &mut out,
        "    // Attack the target and increment attack wave
    if (target != null) then
        call AttackTarget( target, setAlly )
        call AttackWaveUpdate(  )
    else
        // If no target was found, sleep a bit before trying again
        call Sleep( 20 )
    endif
endfunction
",
    );
    out += "\r\n";
    out += RULE;
    out += "// Determines all attacking assignments\r\n";
    out += RULE;
    let _ = write!(
        out,
        "function AttackAssignment takes nothing returns nothing\r\n    call StaggerSleep( 0, 2 )\r\n    if (attackWave == 1) then\r\n        call AttackWaveDelay( {} )\r\n    endif\r\n    loop\r\n        loop\r\n            call UpdateConditions(  )\r\n            exitwhen (HaveMinimumAttackers() and not CaptainRetreating())\r\n            call Sleep( 2 )\r\n        endloop\r\n",
        ai.initial_delay
    );
    if o(0x1000) {
        out += "        call RemoveInjuries(  )\r\n";
    }
    out += "        call ResetAttackUnits(  )\r\n        call PrepareForces(  )\r\n        call LaunchAttack(  )\r\n    endloop\r\nendfunction\r\n\r\n";
    // Main.
    banner(&mut out, "Main Entry Point");
    out += RULE;
    out += "function main takes nothing returns nothing\r\n    call InitAI(  )\r\n";
    if o(0x2000) {
        let _ = write!(out, "    call SetPlayerName( ai_player, {} )\r\n", wtg_rs::text::jass_string(&ai.name));
    }
    out += "    call InitOptions(  )\r\n    call SelectHeroes(  )\r\n    call CreateCaptains(  )\r\n    call SetHeroLevels( function ChooseHeroSkill )\r\n\r\n    call Sleep( 0.1 )\r\n    call StartThread( function WorkerAssignment )\r\n    call StartThread( function AttackAssignment )\r\n    call PlayGame(  )\r\nendfunction\r\n\r\n";
    out
}

#[cfg(test)]
#[path = "script.test.rs"]
mod tests;
