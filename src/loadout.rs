use crate::*;

#[derive(Clone, Default, PartialEq)]
pub struct Substats {
    pub crit_rate: f64,
    pub crit_dmg: f64,
    pub atk_pct: f64,
    pub ap: f64,
    pub hp_pct: f64,
    pub def_pct: f64,
    pub flat_atk: f64,
    pub flat_hp: f64,
    pub flat_def: f64,
    pub flat_pen: f64,
}

#[derive(Clone, Default)]
pub struct Build {
    pub agent: usize,
    pub engine: usize,
    pub refine: usize,
    pub mindscape: usize,
    pub potential: Option<f64>,
    pub four: usize,
    pub twos: Vec<usize>,
    pub mains: Vec<String>,
    pub subs: Substats,
    pub empty: Vec<usize>,
}

#[derive(Clone)]
pub struct Screen {
    pub base_atk: f64,
    pub atk_pct: f64,
    pub flat_atk: f64,
    pub hp_pct: f64,
    pub flat_hp: f64,
    pub def_pct: f64,
    pub flat_def: f64,
    pub atk: f64,
    pub hp: f64,
    pub def: f64,
}

fn main_stat(key: usize) -> &'static str {
    match key {
        20103 => "CRIT Rate",
        21103 => "CRIT DMG",
        12102 => "ATK%",
        31203 => "AP",
        11102 => "HP%",
        13102 => "DEF%",
        23103 => "PEN Ratio",
        12202 => "Impact",
        30502 => "ER",
        31402 => "AM",
        31503 | 31603 | 31703 | 31803 | 31903 | 32303 => "DMG%",
        _ => "",
    }
}
impl Substats {
    pub fn add(&mut self, key: usize, n: f64) {
        match key {
            20103 => {
                self.crit_rate += n;
            }
            21103 => {
                self.crit_dmg += n;
            }
            12102 => {
                self.atk_pct += n;
            }
            31203 => {
                self.ap += n;
            }
            11102 => {
                self.hp_pct += n;
            }
            13102 => {
                self.def_pct += n;
            }
            12103 => {
                self.flat_atk += n;
            }
            11103 => {
                self.flat_hp += n;
            }
            13103 => {
                self.flat_def += n;
            }
            23203 => {
                self.flat_pen += n;
            }
            _ => {}
        }
    }
}

pub fn loose(n: Node<'_>, key: &str) -> f64 {
    let Some(v) = n.get(key) else {
        return 0.0;
    };
    if let Some(x) = v.as_f64() {
        return x;
    }
    if let Some(s) = v.as_str() {
        return parse_number(s.trim()).unwrap_or(0.0);
    }
    0.0
}
pub fn level(n: Node<'_>, key: &str) -> Option<f64> {
    let v = n.get(key)?;
    if v.is_null() {
        return None;
    }
    Some(if v.is_object() { loose(v, "level") } else { loose(n, key) })
}
impl Build {
    pub fn all(loadout: Node<'_>, r: &Registry) -> Result<Vec<Build>, Fault> {
        let Some(avatars) = loadout.get("avatars") else {
            return Err(NotALog { why: "the loadout file has no \"avatars\" list".to_string() }.into());
        };
        let mut out: Vec<Build> = Vec::new();
        let it = avatars.elems();
        for a in it {
            out.push(Build::from_json(a, r));
        }
        Ok(out)
    }

    pub fn from_json(a: Node<'_>, r: &Registry) -> Build {
        let mut b = Build {
            agent: loose(a, "avatar_id") as usize,
            engine: 0,
            refine: 1,
            mindscape: level(a, "mindscape").unwrap_or(0.0) as usize,
            potential: level(a, "potential"),
            four: 0,
            twos: Vec::new(),
            mains: vec![String::new(), String::new(), String::new()],
            subs: Substats::default(),
            empty: Vec::new(),
        };
        if let Some(w) = a.get("weapon") {
            b.engine = loose(w, "id") as usize;
            let refine = loose(w, "refine") as usize;
            if refine > 0 {
                b.refine = refine;
            }
        }
        let mut sets: Vec<(usize, usize)> = Vec::new();
        if let Some(discs) = a.get("drive_discs") {
            let it = discs.elems();
            for d in it {
                let set = loose(d, "id") as usize / 100 * 100;
                let mut known = false;
                for s in sets.iter_mut() {
                    if s.0 == set {
                        s.1 += 1;
                        known = true;
                    }
                }
                if !known {
                    sets.push((set, 1));
                }
                let slot_no = loose(d, "slot") as usize;
                if let Some(props) = d.get("properties") {
                    let each = props.elems();
                    let mut first = true;
                    for p in each {
                        let key = loose(p, "key") as usize;
                        if first {
                            first = false;
                            if (4..=6).contains(&slot_no) {
                                b.mains[slot_no - 4] = main_stat(key).to_string();
                            }
                        } else {
                            b.subs.add(key, loose(p, "add_value"));
                        }
                    }
                }
            }
        }
        sets.sort_by(|&x, &y| if x.0 < y.0 { Ordering::Less } else { Ordering::Greater });
        for &s in &sets {
            let id = if r.discs.contains_key(&s.0) { s.0 } else { 0 };
            if s.1 >= 4 && b.four == 0 {
                b.four = id;
            } else if s.1 >= 2 {
                b.twos.push(id);
            }
        }
        b
    }
}

impl Screen {
    pub fn add(&mut self, stat: &str, value: f64) {
        match stat {
            "atkPct" => {
                self.atk_pct += value;
            }
            "hpPct" => {
                self.hp_pct += value;
            }
            "defPct" => {
                self.def_pct += value;
            }
            "flatAtk" => {
                self.flat_atk += value;
            }
            "flatHp" => {
                self.flat_hp += value;
            }
            "flatDef" => {
                self.flat_def += value;
            }
            _ => {}
        }
    }
}

impl Registry {
    pub fn roll(&self, stat: &str) -> f64 {
        self.rolls.get(stat).copied().unwrap_or(0.0)
    }
}

impl Screen {
    pub fn of(b: &Build, r: &Registry) -> Option<Screen> {
        let base = r.agents.get(&b.agent)?;
        let mut s = Screen {
            base_atk: 0.0,
            atk_pct: base.core_atk_pct,
            flat_atk: 0.0,
            hp_pct: base.core_hp_pct,
            flat_hp: 0.0,
            def_pct: base.core_def_pct,
            flat_def: 0.0,
            atk: 0.0,
            hp: 0.0,
            def: 0.0,
        };
        let mut w_atk: f64 = 0.0;
        let mut w_def: f64 = 0.0;
        if let Some(e) = r.engines.get(&b.engine) {
            w_atk = e.atk;
            w_def = e.def;
            if let Some(a) = &e.advanced {
                s.add(&a.stat, a.value);
            }
        }
        for m in &b.mains {
            if let Some(main) = r.mainstats.get(m) {
                s.add(&main.stat, main.value);
            }
        }
        s.atk_pct += b.subs.atk_pct * r.roll("atk_pct");
        s.flat_atk += b.subs.flat_atk * r.roll("flat_atk");
        s.hp_pct += b.subs.hp_pct * r.roll("hp_pct");
        s.flat_hp += b.subs.flat_hp * r.roll("flat_hp");
        s.def_pct += b.subs.def_pct * r.roll("def_pct");
        s.flat_def += b.subs.flat_def * r.roll("flat_def");
        let mut worn: Vec<usize> = vec![b.four];
        for &t in &b.twos {
            if !worn.contains(&t) {
                worn.push(t);
            }
        }
        for &id in &worn {
            if let Some(d) = r.discs.get(&id) {
                for l in &d.on_screen {
                    s.add(&l.stat, l.value);
                }
            }
        }
        s.base_atk = base.atk + w_atk;
        s.atk = s.base_atk * (1.0 + s.atk_pct) + (if b.empty.contains(&2) { 0.0 } else { r.slot_atk }) + s.flat_atk;
        s.hp = base.hp * (1.0 + s.hp_pct) + (if b.empty.contains(&1) { 0.0 } else { r.slot_hp }) + s.flat_hp;
        s.def = (base.def + w_def) * (1.0 + s.def_pct) + (if b.empty.contains(&3) { 0.0 } else { r.slot_def }) + s.flat_def;
        Some(s)
    }
}
