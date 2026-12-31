use crate::*;

#[derive(Clone)]
pub struct Conversion {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub input: String,
    pub output: String,
    pub old: Option<f64>,
    pub new: Option<f64>,
    pub exact: bool,
    pub why: String,
    pub holds: bool,
    pub caution: String,
}

#[derive(Clone)]
pub struct WeighedHit {
    pub w: f64,
    pub crit: Option<f64>,
}

#[derive(Clone)]
pub struct WeighedPool {
    pub total: f64,
    pub hits: Vec<WeighedHit>,
    pub why: String,
}

fn nothing_logged(kind: &str) -> String {
    format!("this log has no per-hit {}", if kind == "daze" { "Daze" } else { "Anomaly buildup" })
}
impl Analysis {
    fn weighed_pool(&self, n: usize, e: &KitEffect) -> WeighedPool {
        let rows = self.report.rows.as_slice();
        let weight = rows.iter().map(|h| if e.timeline == "daze" { h.daze } else { h.anomaly_buildup.unwrap_or(0.0) }).collect::<Vec<_>>();
        let team = e.scope == KitScope::Team;
        let mut hits: Vec<usize> = Vec::new();
        for m in 0..self.actors.len() {
            if !team && m != n {
                continue;
            }
            for &i in &self.actors[m].hits {
                if !rows[i].is_anomaly {
                    hits.push(i);
                }
            }
        }
        let mut out = WeighedPool { total: 0.0, hits: Vec::new(), why: String::new() };
        let mut held: Option<Vec<BuffSpan>> = None;
        if team && !e.holder_buff.is_empty() {
            let mut list: Vec<BuffSpan> = Vec::new();
            if let Some(spans) = &self.team.events.spans {
                list = spans.iter().filter(|&s| self.team.events.buffs[s.n].modifier == e.holder_buff).cloned().collect::<Vec<_>>();
            }
            if list.is_empty() {
                out.why = "every squad hit taken as holding the buff (no buff stretches)".to_string();
            } else {
                held = Some(list);
            }
        }
        for &i in &hits {
            out.total += weight[i];
        }
        if out.total <= 0.0 {
            return WeighedPool { total: 0.0, hits: Vec::new(), why: nothing_logged(&e.timeline) };
        }
        let mut element: Vec<Attr> = Vec::new();
        let mut narrow = e.hits.clone();
        if let Some(x) = &e.hits {
            element = x.element.clone();
            let mut rest = x.clone();
            rest.element = Vec::new();
            narrow = Some(rest);
        }
        for &i in &hits {
            if weight[i] == 0.0 {
                continue;
            }
            let el = self.info[i].attr.on_hit(self.info[i].agent);
            if !element.is_empty() && !element.iter().any(|&x| x.reaches(el)) {
                continue;
            }
            if !self.kit_hit(&narrow, i, &None) {
                continue;
            }
            if let Some(spans) = &held {
                let t = rows[i].ms();
                let who = self.info[i].who;
                if !spans.iter().any(|s| self.cast.same(s.holder, who) && s.start <= t + 0.000001 && t < s.end - 0.000001) {
                    continue;
                }
            }
            out.hits.push(WeighedHit { w: weight[i], crit: rows[i].crit_rate_pct.map(|p| p / 100.0) });
        }
        out
    }
}

impl Lab {
    pub fn gear_conversions(&self, n: usize, choice: &Choice) -> Vec<Conversion> {
        let me = &self.a.actors[n];
        let effects = self.a.kit_effects(&self.r, n, me.build.mindscape, true, me.played_potential(&self.r));
        let mut out: Vec<Conversion> = Vec::new();
        if effects.is_empty() {
            return out;
        }
        let b = &self.base[n];
        let built = me.build.with(choice);
        let worn = Worn::of(&built, &self.r, me.class);
        let s0 = self.r.resources(&me.build);
        let s1 = self.r.resources(&built);
        let crit = worn.shown(CRIT_RATE, true) - b.worn.shown(CRIT_RATE, true);
        let first_crit = b.played.at[KitInput::InitCritRate.at()];
        for e in &effects {
            let mut why: Vec<String> = Vec::new();
            if !e.inexact.is_empty() {
                why.push(e.inexact.clone());
            }
            if !e.assumes.is_empty() {
                why.push(format!("assumed {}", e.assumes));
            }
            let mut x0: Option<f64> = None;
            let mut x1: Option<f64> = None;
            match e.input {
                KitInput::InitCritRate => {
                    x0 = first_crit;
                    x1 = plus(x0, crit);
                    if me.start.is_none() {
                        why.push("initial CRIT Rate from the least buffed hit (no starting stats)".to_string());
                    }
                }
                KitInput::InitEr => {
                    if let Some(s) = s0 {
                        x0 = Some(s.er);
                    }
                    if let Some(s) = s1 {
                        x1 = Some(s.er);
                    }
                }
                KitInput::InitAm => {
                    if let Some(s) = s0 {
                        x0 = Some(s.am);
                    }
                    if let Some(s) = s1 {
                        x1 = Some(s.am);
                    }
                }
                KitInput::Am => {
                    x0 = b.played.at[KitInput::Am.at()];
                    x1 = x0;
                    if let Some(p) = s0
                        && let Some(q) = s1
                    {
                        x1 = plus(x0, q.am - p.am);
                    }
                }
                KitInput::InitAtk => {
                    x0 = b.played.at[KitInput::InitAtk.at()];
                    x1 = if b.worn.known { plus(x0, worn.screen[0] - b.worn.screen[0]) } else { x0 };
                    if me.start.is_none() {
                        why.push("initial ATK from the build (no starting stats)".to_string());
                    }
                }
                _ => {}
            }
            let mut c = Conversion {
                id: e.id.clone(),
                label: e.label.clone(),
                kind: e.timeline.clone(),
                input: e.input.text().to_string(),
                output: e.output.clone(),
                old: None,
                new: None,
                exact: false,
                why: String::new(),
                holds: false,
                caution: String::new(),
            };
            if let Some(h) = &e.holds_with
                && let Some(x) = first_crit
            {
                let mates = (0..self.a.actors.len()).filter(|&m| m != n).map(|m| self.a.actors[m].id).collect::<Vec<_>>();
                let there = !h.0.iter().any(|&id| !mates.contains(&id));
                if there && x.min(x + crit) >= h.1 - 0.000000001 {
                    c.holds = true;
                    c.caution = h.2.clone();
                }
            }
            if e.output == "impact" || e.output == "am" {
                let v0 = e.value(x0);
                let v1 = e.value(x1);
                if v0.is_none() || v1.is_none() {
                    why.push(format!("{} not available", e.input.text()));
                } else {
                    c.old = v0;
                    c.new = v1;
                }
            } else {
                let pool = self.a.weighed_pool(n, e);
                if !pool.why.is_empty() {
                    why.push(pool.why.clone());
                }
                if pool.total > 0.0 {
                    let mut v0: f64 = 0.0;
                    let mut v1: f64 = 0.0;
                    let mut missing = 0;
                    let live = e.input == KitInput::CritRate;
                    for h in &pool.hits {
                        let f0 = e.value(if live { h.crit } else { x0 });
                        let f1 = e.value(if live { plus(h.crit, crit) } else { x1 });
                        if f0.is_none() || f1.is_none() {
                            missing += 1;
                            continue;
                        }
                        v0 += h.w * f0.unwrap_or(0.0);
                        v1 += h.w * f1.unwrap_or(0.0);
                    }
                    if missing > 0 {
                        why.push(format!("{missing} hits without the input left out"));
                    }
                    c.old = Some(v0 / pool.total);
                    c.new = Some(v1 / pool.total);
                }
            }
            c.exact = why.is_empty() && c.old.is_some();
            c.why = why.join("; ");
            out.push(c);
        }
        out
    }

    pub fn choice_inputs(&self, n: usize, choice: &Choice) -> Inputs {
        let me = &self.a.actors[n];
        let b = &self.base[n];
        let built = me.build.with(choice);
        let worn = Worn::of(&built, &self.r, me.class);
        self.r.inputs(&me.build, &b.worn, &b.played, &Some((built, worn)))
    }

    pub fn potential_conversions(&self, n: usize, choice: &Choice) -> Vec<Conversion> {
        let me = &self.a.actors[n];
        let p0 = me.played_potential(&self.r);
        let p1 = choice.priced_potential().unwrap_or(p0);
        if p0 == p1 {
            return Vec::new();
        }
        let at0 = self.a.kit_effects(&self.r, n, me.build.mindscape, true, p0);
        let at1 = self.a.kit_effects(&self.r, n, me.build.mindscape, true, p1);
        let io = self.choice_inputs(n, choice);
        let mut out: Vec<Conversion> = Vec::new();
        for leaving in [true, false] {
            let from = if leaving { at0.clone() } else { at1.clone() };
            let other = if leaving { at1.clone() } else { at0.clone() };
            for e in &from {
                if (e.min_potential.is_none() && e.max_potential.is_none()) || e.value_unknown || other.iter().any(|x| x.id == e.id) {
                    continue;
                }
                let at = if leaving { io.old[e.input.at()] } else { io.new[e.input.at()] };
                let amount = e.value(if e.rate == 0.0 { Some(0.0) } else { at });
                out.push(Conversion {
                    id: e.id.clone(),
                    label: e.label.clone(),
                    kind: e.timeline.clone(),
                    input: e.input.text().to_string(),
                    output: e.output.clone(),
                    old: if leaving { amount } else { Some(0.0) },
                    new: if leaving { Some(0.0) } else { amount },
                    exact: false,
                    why: format!("Potential P{p0} -> P{p1}{}", if e.inexact.is_empty() { String::new() } else { format!("; {}", e.inexact) }),
                    holds: false,
                    caution: String::new(),
                });
            }
        }
        out
    }

    pub fn timeline_conversions(&self, n: usize, choice: &Choice) -> Vec<Conversion> {
        let mut out = self.gear_conversions(n, choice);
        for c in self.potential_conversions(n, choice) {
            out.push(c.clone());
        }
        out
    }

    pub fn kit_conversions(&self, n: usize, choice: &Choice) -> Vec<Conversion> {
        let io = self.choice_inputs(n, choice);
        let mut out: Vec<Conversion> = Vec::new();
        for p in self.a.kit_pairs(&self.r, n, &Some(choice.clone())) {
            let e = p.new.clone().unwrap_or_else(|| p.e.clone());
            if e.input == KitInput::None || e.input == KitInput::Mate {
                continue;
            }
            let k = e.input.at();
            let v0: Option<f64> = if let Some(x) = &p.old { x.value(io.old[k]) } else { Some(0.0) };
            let v1: Option<f64> = if let Some(x) = &p.new { x.value(io.new[k]) } else { Some(0.0) };
            out.push(Conversion {
                id: e.id.clone(),
                label: e.label.clone(),
                kind: String::new(),
                input: e.input.text().to_string(),
                output: e.output.clone(),
                old: v0,
                new: v1,
                exact: true,
                why: String::new(),
                holds: false,
                caution: String::new(),
            });
        }
        for c in self.timeline_conversions(n, choice) {
            out.push(c.clone());
        }
        out.retain(|c| {
            if let Some(x) = c.old
                && let Some(y) = c.new
            {
                abs(y - x) > 0.000001 * abs(x).max(1.0)
            } else {
                false
            }
        });
        out
    }
}

pub const MS_KINDS: [&str; 6] = ["energy", "daze", "buildup", "other", "newHits", "unpriced"];

#[cfg(feature = "mindscapes")]
impl NewPrice {
    fn is_read(&self, up: bool) -> bool {
        if self.zero.is_some() || self.in_line || self.burn_ticks.is_some() {
            return true;
        }
        if up { self.rider.is_some() || self.direct.is_some() || self.fired.is_some() || self.copy.is_some() } else { self.drop.is_some() }
    }
}

#[cfg(feature = "mindscapes")]
impl Mindscapes {
    pub fn timeline_kinds(&self, from: usize, to: usize) -> Vec<String> {
        let mut kinds = Set::<String>::default();
        let up = to > from;
        for k in self.between(from.min(6), to.min(6)) {
            let Some(level) = &self.levels[k] else {
                continue;
            };
            for t in &level.timeline {
                let _ = kinds.insert(t.kind.clone());
            }
            if level.new_hits.iter().any(|x| !x.price.is_read(up)) {
                let _ = kinds.insert("newHits".to_string());
            }
            if level.lines.iter().any(|l| l.mode == Mode::None || (up && !l.a.up_unpriced.is_empty())) {
                let _ = kinds.insert("unpriced".to_string());
            }
        }
        MS_KINDS.iter().copied().filter(|&k| kinds.contains(k)).map(|k| k.to_string()).collect::<Vec<_>>()
    }
}

#[cfg(feature = "probes")]
#[derive(Clone, Serialize)]
pub struct ConversionRow {
    pub key: String,
    pub id: String,
    pub label: String,
    pub kind: String,
    pub input: String,
    pub output: String,
    pub old: Option<f64>,
    pub new: Option<f64>,
    pub exact: bool,
    pub why: String,
    pub holds: bool,
    pub caution: String,
}

#[cfg(feature = "probes")]
impl Conversion {
    pub fn row(&self, key: &str) -> ConversionRow {
        ConversionRow {
            key: format!("{key}|{}", self.id),
            id: self.id.clone(),
            label: self.label.clone(),
            kind: self.kind.clone(),
            input: self.input.clone(),
            output: self.output.clone(),
            old: self.old,
            new: self.new,
            exact: self.exact,
            why: self.why.clone(),
            holds: self.holds,
            caution: self.caution.clone(),
        }
    }
}

#[cfg(feature = "probes")]
pub fn probe_conversions(a: Analysis, r: Registry, asked: Node<'_>) -> String {
    let lab = Lab::open(a, r);
    let mut out: Vec<ConversionRow> = Vec::new();
    let it = asked.fields();
    for f in it {
        for n in 0..lab.a.actors.len() {
            let m = &lab.a.actors[n];
            let name = lab.a.cast.names[m.who].as_str();
            let c = if let Some(x) = object(f.value, name) { Choice::read(x, &m.build) } else { Choice::default() };
            for x in lab.timeline_conversions(n, &c) {
                out.push(x.row(&format!("{}|{name}|all|{}", f.key(), x.why.starts_with("Potential P"))));
            }
            let moved = lab.kit_conversions(n, &c);
            for k in 0..moved.len() {
                out.push(moved[k].row(&format!("{}|{name}|moved|{k}", f.key())));
            }
        }
    }
    let blank = Conversion {
        id: String::new(),
        label: String::new(),
        kind: String::new(),
        input: String::new(),
        output: String::new(),
        old: None,
        new: None,
        exact: false,
        why: String::new(),
        holds: false,
        caution: String::new(),
    };
    for id in lab.r.mindscapes.keys().copied().collect::<Vec<_>>() {
        let m = match lab.r.mindscapes.get(&id) {
            Some(v) => v,
            None => continue,
        };
        for from in 0..7 {
            for to in 0..7 {
                let mut x = blank.row(&format!("{from}-{to}|{id}"));
                x.kind = m.timeline_kinds(from, to).join(" ");
                out.push(x);
            }
        }
    }
    encode(&out)
}
