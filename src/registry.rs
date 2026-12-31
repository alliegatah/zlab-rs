use crate::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Class {
    Unset,
    Attack,
    Stun,
    Anomaly,
    Support,
    Defense,
    Rupture,
    Armorer,
    Bangboo,
}

impl Class {
    pub fn of(name: &str) -> Class {
        match name {
            "Attack" => Class::Attack,
            "Stun" => Class::Stun,
            "Anomaly" => Class::Anomaly,
            "Support" => Class::Support,
            "Defense" => Class::Defense,
            "Rupture" => Class::Rupture,
            "Armorer" => Class::Armorer,
            _ => Class::Unset,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Class::Unset => "",
            Class::Attack => "Attack",
            Class::Stun => "Stun",
            Class::Anomaly => "Anomaly",
            Class::Support => "Support",
            Class::Defense => "Defense",
            Class::Rupture => "Rupture",
            Class::Armorer => "Armorer",
            Class::Bangboo => "Bangboo",
        }
    }
}

#[derive(Clone, Copy)]
pub struct AgentBase {
    pub id: usize,
    pub element: Attr,
    pub class: Class,
    pub hp: f64,
    pub atk: f64,
    pub def: f64,
    pub core_atk_pct: f64,
    pub core_hp_pct: f64,
    pub core_def_pct: f64,
    pub energy_regen: f64,
    pub mastery: f64,
    pub impact: f64,
    pub old_regen: Option<f64>,
    pub old_until: (usize, usize, usize),
}

#[derive(Clone)]
pub struct Bonus {
    pub stat: String,
    pub value: f64,
    pub attr: Attr,
}

#[derive(Clone)]
pub struct Engine {
    pub id: usize,
    pub name: String,
    pub class: Class,
    pub atk: f64,
    pub def: f64,
    pub advanced: Option<Bonus>,
    pub refines: Vec<Vec<Line>>,
    pub marks: Marks,
    pub beta: bool,
    pub standard: usize,
}

#[derive(Clone)]
pub struct Disc {
    pub id: usize,
    pub name: String,
    pub on_screen: Vec<Bonus>,
    pub two: Vec<Line>,
    pub four: Vec<Line>,
    pub marks: Marks,
    pub beta: bool,
}

#[derive(Clone)]
pub struct LogName {
    pub name: String,
    pub piece: usize,
    pub to: String,
    pub stats: Vec<String>,
    pub kits: Vec<String>,
}

#[derive(Clone)]
pub struct Marks {
    pub modifiers: Vec<(String, Vec<String>)>,
    pub log_names: Vec<LogName>,
    pub reads_steps: bool,
}

impl Default for Marks {
    fn default() -> Self {
        Marks { modifiers: Vec::new(), log_names: Vec::new(), reads_steps: true }
    }
}

#[derive(Clone)]
pub struct Registry {
    pub names: Names,
    pub agents: Map<usize, AgentBase>,
    pub engines: Map<usize, Engine>,
    pub discs: Map<usize, Disc>,
    pub main_table: [Option<Bonus>; MainStat::COUNT],
    pub roll_values: [f64; 10],
    pub slot_hp: f64,
    pub slot_atk: f64,
    pub slot_def: f64,
    pub ex_costs: Map<String, f64>,
    pub ex_free: Set<String>,
    pub ex_held: Map<String, (f64, f64)>,
    pub stun_agents: Set<String>,
    pub stun_hits: Map<String, Vec<String>>,
    pub kits: Map<usize, Kit>,
    pub kit_ids: Vec<usize>,
    pub late_potential: Map<usize, bool>,
    #[cfg(feature = "mindscapes")]
    pub mindscapes: Map<usize, Mindscapes>,
    #[cfg(feature = "mindscapes")]
    pub no_line: Vec<MsLine>,
    pub played: Option<(usize, usize, usize)>,
    pub patches: Patches,
    pub raw_gear: Map<(usize, usize), Vec<Vec<RawLine>>>,
    #[cfg(feature = "standalone")]
    pub catalog: Catalog,
}

pub const FILES: [&str; 8] =
    ["patches", "agents_registry", "da_stat_bases", "effect-registry", "gear-effects", "kit-effects", "potential-unlocks", "mindscape-effects"];

impl Registry {
    pub fn load(dir: &str) -> Result<Registry, Fault> {
        let mut r = Registry::empty();
        for f in FILES {
            r.add(f, &read_file(&format!("{dir}/{f}.json"))?)?;
        }
        Ok(r)
    }

    pub fn empty() -> Registry {
        Registry {
            names: Names::new(),
            agents: Map::default(),
            engines: Map::default(),
            discs: Map::default(),
            main_table: std::array::from_fn(|_| None),
            roll_values: [0.0; 10],
            slot_hp: 0.0,
            slot_atk: 0.0,
            slot_def: 0.0,
            ex_costs: Map::default(),
            ex_free: Set::default(),
            ex_held: Map::default(),
            stun_agents: Set::default(),
            stun_hits: Map::default(),
            kits: Map::default(),
            late_potential: Map::default(),
            #[cfg(feature = "mindscapes")]
            mindscapes: Map::default(),
            raw_gear: Map::default(),
            kit_ids: Vec::new(),
            #[cfg(feature = "mindscapes")]
            no_line: Vec::new(),
            played: None,
            patches: Patches::default(),
            #[cfg(feature = "standalone")]
            catalog: Catalog::default(),
        }
    }

    pub fn add(&mut self, file: &str, bytes: &[u8]) -> Result<(), Fault> {
        let doc = Doc::parse(bytes)?;
        match file {
            "patches" => {
                self.patches = Patches::read(doc.root());
            }
            "agents_registry" => {
                self.add_names(doc.root());
            }
            "da_stat_bases" => {
                self.add_bases(doc.root());
            }
            "gear-effects" => {
                self.add_gear(doc.root());
            }
            "kit-effects" => {
                self.add_kits(doc.root());
            }
            "effect-registry" => {
                self.add_resources(doc.root());
                #[cfg(feature = "standalone")]
                {
                    self.catalog = Catalog::read(doc.root());
                }
            }
            #[cfg(feature = "mindscapes")]
            "mindscape-effects" => {
                let none = Doc::parse("{}".as_bytes())?;
                self.add_mindscapes(doc.root(), none.root());
                #[cfg(feature = "standalone")]
                self.fill_catalog();
            }
            "potential-unlocks" => {
                self.add_unlocks(doc.root());
            }
            _ => {}
        }
        Ok(())
    }

    pub fn add_names(&mut self, root: Node<'_>) {
        let it = root.fields();
        for f in it {
            self.names.learn(number(f.value, "id") as usize, &f.key());
        }
    }

    fn add_bases(&mut self, root: Node<'_>) {
        if let Some(list) = root.get("agents") {
            let it = list.elems();
            for a in it {
                let id = number(a, "id") as usize;
                self.names.learn(id, &word(a, "name"));
                let mut base = AgentBase {
                    id,
                    element: Attr::of(&word(a, "element")),
                    class: Class::of(&word(a, "specialty")),
                    hp: number(a, "hp"),
                    atk: number(a, "atk"),
                    def: number(a, "def"),
                    core_atk_pct: 0.0,
                    core_hp_pct: 0.0,
                    core_def_pct: 0.0,
                    energy_regen: 0.0,
                    mastery: 0.0,
                    impact: 0.0,
                    old_until: (0, 0, 0),
                    old_regen: None,
                };
                if let Some(core) = a.get("coreStats") {
                    base.core_atk_pct = number(core, "atkPct");
                    base.core_hp_pct = number(core, "hpPct");
                    base.core_def_pct = number(core, "defPct");
                }
                self.agents.insert(id, base);
            }
        }
        if let Some(m) = root.get("mainstats") {
            let it = m.fields();
            for f in it {
                let key = f.key();
                let bonus = Bonus::from_json(f.value);
                let ms = MainStat::parse(&key);
                if ms != MainStat::None {
                    self.main_table[ms as usize] = Some(bonus);
                }
            }
        }
        if let Some(m) = root.get("rolls") {
            let it = m.fields();
            for f in it {
                let key = f.key();
                let val = f.value.as_f64().unwrap_or(0.0);
                if let Some(k) = SUB_KEYS.iter().position(|&s| s == key) {
                    self.roll_values[k] = val;
                }
            }
        }
        if let Some(m) = root.get("exEnergyCosts") {
            if let Some(list) = m.get("skills") {
                let it = list.fields();
                for f in it {
                    self.ex_costs.insert(f.key(), f.value.as_f64().unwrap_or(0.0));
                }
            }
            if let Some(list) = m.get("free") {
                let it = list.elems();
                for x in it {
                    let _ = self.ex_free.insert(x.as_str().unwrap_or_default());
                }
            }
            if let Some(list) = m.get("held") {
                let it = list.fields();
                for f in it {
                    self.ex_held.insert(f.key(), (number(f.value, "base"), number(f.value, "perHit")));
                }
            }
        }
        if let Some(m) = root.get("slotFlat") {
            self.slot_hp = number(m, "hp");
            self.slot_atk = number(m, "atk");
            self.slot_def = number(m, "def");
        }
    }
}

impl Bonus {
    pub fn from_json(n: Node<'_>) -> Bonus {
        Bonus { stat: word(n, "stat"), value: number(n, "value"), attr: Attr::of(&word(n, "element")) }
    }
}

pub fn screen_bonuses(lines: Node<'_>) -> Vec<Bonus> {
    let mut out: Vec<Bonus> = Vec::new();
    let it = lines.elems();
    for l in it {
        if is_screen_line(l) {
            out.push(Bonus::from_json(l));
        }
    }
    out
}
impl Marks {
    pub fn read(n: Node<'_>) -> Marks {
        let mut m = Marks { reads_steps: if let Some(v) = n.get("steps") { v.as_bool().unwrap_or(true) } else { true }, ..Default::default() };
        if let Some(list) = object(n, "modifiers") {
            let it = list.fields();
            for f in it {
                m.modifiers.push((f.key(), texts(list, &f.key())));
            }
        }
        if let Some(list) = n.get("logNames") {
            let it = list.elems();
            for e in it {
                m.log_names.push(LogName {
                    name: word(e, "name"),
                    piece: number(e, "piece") as usize,
                    to: word(e, "to"),
                    stats: texts(e, "stats"),
                    kits: texts(e, "kits"),
                });
            }
        }
        m
    }
}

impl Registry {
    fn add_resources(&mut self, root: Node<'_>) {
        let Some(list) = root.get("agents") else {
            return;
        };
        let it = list.elems();
        for a in it {
            let id = number(a, "id") as usize;
            let Some(b) = object(a, "baseStats") else {
                continue;
            };
            let Some(mut base) = self.agents.get(&id).copied() else {
                continue;
            };
            base.energy_regen = number(b, "energyRegen");
            base.mastery = number(b, "anomalyMastery");
            base.impact = number(b, "impact");
            if let Some(old) = object(a, "previousBaseStats") {
                base.old_regen = opt(old, "energyRegen");
                base.old_until = version_of(&word(old, "maxPatch")).unwrap_or((0, 0, 0));
            }
            self.agents.insert(id, base);
        }
    }

    fn add_unlocks(&mut self, root: Node<'_>) {
        let Some(list) = object(root, "agents") else {
            return;
        };
        let it = list.fields();
        for f in it {
            self.late_potential.insert(number(f.value, "id") as usize, !word(f.value, "since").is_empty());
        }
    }

    fn add_kits(&mut self, root: Node<'_>) {
        let Some(list) = root.get("agents") else {
            return;
        };
        let it = list.fields();
        for f in it {
            let id = parse_count(&f.key()).unwrap_or(0);
            self.kit_ids.push(id);
            self.kits.insert(id, Kit::read(f.value));
        }
    }

    #[cfg(feature = "mindscapes")]
    fn add_mindscapes(&mut self, root: Node<'_>, none: Node<'_>) {
        let Some(list) = root.get("agents") else {
            return;
        };
        self.no_line = vec![MsLine::read(none, none, false)];
        let it = list.fields();
        for f in it {
            self.mindscapes.insert(parse_count(&f.key()).unwrap_or(0), Mindscapes::read(f.value, none));
        }
    }

    fn add_gear(&mut self, root: Node<'_>) {
        if let Some(list) = root.get("wengines") {
            let it = list.fields();
            for f in it {
                let mut e = Engine {
                    id: number(f.value, "id") as usize,
                    name: word(f.value, "name"),
                    class: Class::any_case(&word(f.value, "specialty")),
                    atk: 0.0,
                    def: 0.0,
                    advanced: None,
                    refines: Vec::new(),
                    marks: Marks::read(f.value),
                    beta: yes(f.value, "beta"),
                    standard: if word(f.value, "rarity") == "S" && !word(f.value, "name").eq_ignore_ascii_case("sol exuvia") { 1 } else { 5 },
                };
                if let Some(r5) = f.value.get("refines") {
                    for level in ["1", "2", "3", "4", "5"] {
                        e.refines.push(if let Some(ls) = r5.get(level) { lines_of(ls) } else { Vec::new() });
                    }
                }
                if let Some(b) = f.value.get("base") {
                    e.atk = number(b, "atk");
                    e.def = number(b, "def");
                }
                if let Some(b) = f.value.get("advanced")
                    && b.is_object()
                {
                    e.advanced = Some(Bonus::from_json(b));
                }
                if self.patches.steps.iter().any(|s| s.changes.iter().any(|c| c.gear && c.piece == 0 && c.id == e.id))
                    && let Some(r5) = f.value.get("refines")
                {
                    self.raw_gear.insert((0, e.id), ["1", "2", "3", "4", "5"].iter().copied().map(|level| raw_lines(r5.get(level))).collect::<Vec<_>>());
                }
                self.engines.insert(e.id, e);
            }
        }
        if let Some(list) = root.get("discs") {
            let it = list.fields();
            for f in it {
                let mut d = Disc {
                    id: number(f.value, "id") as usize,
                    name: word(f.value, "name"),
                    on_screen: Vec::new(),
                    two: if let Some(ls) = f.value.get("twoPiece") { lines_of(ls) } else { Vec::new() },
                    four: if let Some(ls) = f.value.get("fourPiece") { lines_of(ls) } else { Vec::new() },
                    marks: Marks::read(f.value),
                    beta: yes(f.value, "beta"),
                };
                if let Some(lines) = f.value.get("twoPiece") {
                    d.on_screen = screen_bonuses(lines);
                }
                for piece in [2, 4] {
                    if self.patches.steps.iter().any(|s| s.changes.iter().any(|c| c.gear && c.piece == piece && c.id == d.id)) {
                        self.raw_gear.insert((piece, d.id), vec![raw_lines(f.value.get(if piece == 4 { "fourPiece" } else { "twoPiece" }))]);
                    }
                }
                self.discs.insert(d.id, d);
            }
        }
        if let Some(stun) = root.get("causeStunHits") {
            if let Some(list) = stun.get("agents") {
                let it = list.elems();
                for a in it {
                    let _ = self.stun_agents.insert(a.as_str().unwrap_or_default());
                }
            }
            if let Some(hits) = stun.get("hits") {
                let it = hits.fields();
                for f in it {
                    let mut names: Vec<String> = Vec::new();
                    let each = f.value.elems();
                    for n in each {
                        names.push(n.as_str().unwrap_or_default());
                    }
                    self.stun_hits.insert(f.key(), names);
                }
            }
        }
    }
}

pub fn present(n: Node<'_>, key: &str) -> bool {
    if let Some(v) = n.get(key) { !v.is_null() } else { false }
}
pub fn is_screen_line(l: Node<'_>) -> bool {
    let stat = word(l, "stat");
    let scope = word(l, "scope");
    match stat.as_str() {
        "atkPct" | "flatAtk" | "hpPct" | "flatHp" | "defPct" | "flatDef" => {}
        _ => {
            return false;
        }
    }
    if present(l, "trigger") || present(l, "hits") {
        return false;
    }
    if !scope.is_empty() && scope != "self" {
        return false;
    }
    if let Some(c) = l.get("condition")
        && c.is_object()
    {
        let it = c.fields();
        for f in it {
            if !(f.key() == "specialty") {
                return false;
            }
        }
    }
    true
}
