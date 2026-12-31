use crate::*;

#[derive(Clone, Copy)]
pub struct Picks {
    pub mindscape: usize,
    pub engine: usize,
    pub refine: usize,
    pub four: usize,
    pub two: usize,
}

#[derive(Clone, Serialize)]
pub struct Item {
    pub id: usize,
    pub name: String,
}

#[derive(Clone, Default)]
pub struct Catalog {
    pub engines: Vec<Item>,
    pub discs: Vec<Item>,
}

impl Catalog {
    pub fn read(root: Node<'_>) -> Catalog {
        let mut c = Catalog::default();
        if let Some(list) = root.get("wengines") {
            for w in list.elems() {
                c.engines.push(Item { id: number(w, "id") as usize, name: word(w, "name") });
            }
        }
        if let Some(list) = root.get("discs") {
            for d in list.elems() {
                c.discs.push(Item { id: number(d, "id") as usize, name: word(d, "name") });
            }
        }
        c
    }
}

impl Registry {
    pub fn fill_catalog(&mut self) {
        for w in self.catalog.engines.iter_mut() {
            if (w.name.is_empty() || w.name == "...")
                && let Some(e) = self.engines.get(&w.id)
            {
                w.name = e.name.clone();
            }
        }
        let mut ids = self.engines.keys().copied().collect::<Vec<_>>();
        ids.sort();
        for id in ids {
            if !self.catalog.engines.iter().any(|w| w.id == id)
                && let Some(e) = self.engines.get(&id)
            {
                self.catalog.engines.push(Item { id, name: e.name.clone() });
            }
        }
        let mut sets = self.discs.keys().copied().collect::<Vec<_>>();
        sets.sort();
        for id in sets {
            if !self.catalog.discs.iter().any(|d| d.id == id)
                && let Some(d) = self.discs.get(&id)
            {
                self.catalog.discs.push(Item { id, name: d.name.clone() });
            }
        }
    }
}

#[derive(Clone, Serialize)]
pub struct PageRow {
    pub name: String,
    pub played: String,
    pub priced: String,
    pub change: String,
}

#[derive(Clone, Serialize)]
pub struct View {
    pub status: String,
    pub agents: Vec<String>,
    pub agent: String,
    pub mindscape: usize,
    pub engine: usize,
    pub refine: usize,
    pub four: usize,
    pub two: usize,
    pub engines: Vec<Item>,
    pub sets: Vec<Item>,
    pub rows: Vec<PageRow>,
    pub unread: Vec<String>,
}

impl Lab {
    pub fn agent_name(&self, n: usize) -> String {
        self.a.cast.names[self.a.actors[n].who].clone()
    }

    pub fn agent_at(&self, name: &str) -> Option<usize> {
        for n in 0..self.a.actors.len() {
            if !self.a.actors[n].hits.is_empty() && (name.is_empty() || self.agent_name(n).to_lowercase() == name.to_lowercase()) {
                return Some(n);
            }
        }
        None
    }

    pub fn worn_picks(&self, n: usize) -> Picks {
        let b = &self.a.actors[n].build;
        Picks { mindscape: b.mindscape, engine: b.engine, refine: b.refine, four: b.four, two: if b.twos.is_empty() { 0 } else { b.twos[0] } }
    }
}

impl Picks {
    pub fn choice(self, worn: Picks) -> Choice {
        let mut c = Choice::default();
        if self.mindscape != worn.mindscape {
            c.mindscape = Some(self.mindscape);
        }
        if self.engine != worn.engine || self.refine != worn.refine {
            c.engine = Some(self.engine);
            c.refine = Some(self.refine);
        }
        if self.four != worn.four {
            c.four = Some(self.four);
        }
        if self.two != worn.two {
            c.twos[0] = Some(self.two);
        }
        c
    }
}

impl Lab {
    pub fn view(&self, n: usize, p: Picks) -> View {
        let count = self.a.actors.len();
        let mut choices: Vec<Option<Choice>> = Vec::new();
        for k in 0..count {
            choices.push(if k == n { Some(p.choice(self.worn_picks(n))) } else { None });
        }
        let team = self.price(&choices);
        let own = &team.agents[n];
        let absent = (0..count).filter(|&k| self.a.actors[k].hits.is_empty()).map(|k| self.agent_name(k)).collect::<Vec<_>>();
        let mut unread: Vec<String> = Vec::new();
        for u in &own.unread {
            let line = [u.source.clone(), u.text.clone(), u.why.clone()].iter().filter(|&x| !x.is_empty()).cloned().collect::<Vec<_>>().join(": ");
            if !unread.iter().any(|it| it == &line) {
                unread.push(line);
            }
        }
        let name = self.agent_name(n);
        let sec = self.a.duration_sec;
        View {
            status: if absent.is_empty() {
                String::new()
            } else {
                format!("No hits in this log from {}. Check that both files are from the same battle.", absent.join(", "))
            },
            agents: (0..count).filter(|&k| !self.a.actors[k].hits.is_empty()).map(|k| self.agent_name(k)).collect::<Vec<_>>(),
            mindscape: p.mindscape,
            engine: p.engine,
            refine: p.refine,
            four: p.four,
            two: p.two,
            engines: self.r.engines_for(self.a.actors[n].class, &[self.a.actors[n].build.engine, p.engine]),
            sets: self.r.sets(),
            rows: vec![page_row("Team", team.baseline, team.total, sec), page_row(&name, own.baseline, own.total, sec)],
            agent: name,
            unread,
        }
    }

    pub fn no_hits(&self) -> bool {
        self.agent_at("").is_none()
    }
}

pub const NO_HITS: &str = "No Agent in the loadout file has a hit in this combat log. Are they from the same battle?";

impl Registry {
    pub fn engines_for(&self, class: Class, kept: &[usize]) -> Vec<Item> {
        let mut out: Vec<Item> = Vec::new();
        for &id in self.engines.keys() {
            if let Some(e) = self.engines.get(&id)
                && (e.class == class || kept.contains(&e.id))
            {
                out.push(Item { id: e.id, name: e.name.clone() });
            }
        }
        by_name(&mut out);
        out
    }

    pub fn sets(&self) -> Vec<Item> {
        let mut list = self.catalog.discs.clone();
        by_name(&mut list);
        let mut out: Vec<Item> = vec![Item { id: 0, name: "None".to_string() }];
        out.extend(list);
        out
    }
}

pub fn by_name(list: &mut Vec<Item>) {
    list.sort_by(|a, b| name_order(&a.name, &b.name));
}
pub const MARKS: &str = " _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";

fn place_of(c: u8) -> usize {
    if c.is_ascii_alphanumeric() {
        return 100 + (if c.is_ascii_lowercase() { c - 32 } else { c }) as usize;
    }
    for i in 0..MARKS.len() {
        if MARKS.as_bytes()[i] == c {
            return i;
        }
    }
    300 + c as usize
}
pub fn name_order(a: &str, b: &str) -> Ordering {
    let short = a.len().min(b.len());
    for i in 0..short {
        let x = place_of(a.as_bytes()[i]);
        let y = place_of(b.as_bytes()[i]);
        if x != y {
            return if x < y { Ordering::Less } else { Ordering::Greater };
        }
    }
    if a.len() != b.len() {
        return if a.len() < b.len() { Ordering::Less } else { Ordering::Greater };
    }
    for i in 0..short {
        if a.as_bytes()[i] != b.as_bytes()[i] {
            return if a.as_bytes()[i] > b.as_bytes()[i] { Ordering::Less } else { Ordering::Greater };
        }
    }
    Ordering::Equal
}
fn page_row(name: &str, played: f64, priced: f64, sec: f64) -> PageRow {
    PageRow {
        name: name.to_string(),
        played: count(js_round(played / sec)),
        priced: count(js_round(priced / sec)),
        change: change_text(if played != 0.0 { (priced / played - 1.0) * 100.0 } else { 0.0 }),
    }
}
pub fn change_text(x: f64) -> String {
    let hundredths = js_round(abs(x) * 100.0) as usize;
    let sign = if x > 0.0 {
        "+"
    } else if x < 0.0 {
        "-"
    } else {
        ""
    };
    let rest = hundredths % 100;
    format!("{sign}{}.{}{rest}%", hundredths / 100, if rest < 10 { "0" } else { "" })
}
impl View {
    pub fn table(&self) -> String {
        let mut out = if self.status.is_empty() { String::new() } else { format!("{}\n\n", self.status) };
        let engine = self.engines.iter().filter(|&e| e.id == self.engine).map(|e| e.name.clone()).collect::<Vec<_>>();
        let four = self.sets.iter().filter(|&s| s.id == self.four).map(|s| s.name.clone()).collect::<Vec<_>>();
        let two = self.sets.iter().filter(|&s| s.id == self.two).map(|s| s.name.clone()).collect::<Vec<_>>();
        out.push_str(&format!(
            "{} M{}, {}, 4-piece {}, 2-piece {}\n\n",
            self.agent,
            self.mindscape,
            if engine.is_empty() { "no W-Engine".to_string() } else { format!("{} R{}", engine[0], self.refine) },
            if four.is_empty() { "?" } else { four[0].as_str() },
            if two.is_empty() { "?" } else { two[0].as_str() }
        ));
        out.push_str(&format!("{}{}{}{}\n", left("DPS", 18), right("Run", 14), right("This build", 14), right("Change", 10)));
        for r in &self.rows {
            out.push_str(&format!("{}{}{}{}\n", left(&r.name, 18), right(&r.played, 14), right(&r.priced, 14), right(&r.change, 10)));
        }
        if !self.unread.is_empty() {
            out.push_str("\nNot priced\n");
            for u in &self.unread {
                out.push_str(&format!("- {u}\n"));
            }
        }
        out
    }
}

pub const PICKED: [&str; 6] = ["agent", "mindscape", "engine", "refine", "four", "two"];

pub fn asks_page(args: &[String]) -> bool {
    PICKED.iter().any(|&p| !option(args, p).is_empty())
}
impl Lab {
    pub fn asked(&self, args: &[String]) -> Result<(usize, Picks), Fault> {
        if self.no_hits() {
            return Err(NotALog { why: NO_HITS.to_string() }.into());
        }
        let who = option(args, "agent");
        let Some(n) = self.agent_at(&who) else {
            return Err(NotALog { why: format!("no Agent called {who} has a hit in this log") }.into());
        };
        let mut p = self.worn_picks(n);
        let engines = &self.r.catalog.engines;
        let sets = self.r.sets();
        p.mindscape = level_of(&option(args, "mindscape"), p.mindscape);
        p.refine = level_of(&option(args, "refine"), p.refine);
        p.engine = gear_named(engines, &option(args, "engine"), p.engine)?;
        p.four = gear_named(&sets, &option(args, "four"), p.four)?;
        p.two = gear_named(&sets, &option(args, "two"), p.two)?;
        Ok((n, p))
    }
}

fn level_of(text: &str, worn: usize) -> usize {
    if text.is_empty() { worn } else { parse_count(&text.to_lowercase().replace("m", "").replace("r", "")).unwrap_or(worn) }
}
fn gear_named(list: &[Item], text: &str, worn: usize) -> Result<usize, Fault> {
    if text.is_empty() {
        return Ok(worn);
    }
    for x in list {
        if format!("{}", x.id) == text || x.name.to_lowercase() == text.to_lowercase() {
            return Ok(x.id);
        }
    }
    Err(NotALog { why: format!("no gear called {text}") }.into())
}
