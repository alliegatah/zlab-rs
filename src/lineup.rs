use crate::*;

#[derive(Clone)]
pub struct CatalogTwo {
    pub stat: String,
    pub value: f64,
}

#[derive(Clone)]
pub struct CatalogItem {
    pub id: usize,
    pub name: String,
    pub exclusive: String,
    pub two: Option<CatalogTwo>,
}

#[derive(Clone, Default)]
pub struct Catalog {
    pub engines: Vec<CatalogItem>,
    pub discs: Vec<CatalogItem>,
}

impl Catalog {
    pub fn read(root: Node<'_>) -> Catalog {
        let mut c = Catalog::default();
        if let Some(list) = root.get("wengines") {
            let it = list.elems();
            for w in it {
                c.engines.push(CatalogItem { id: number(w, "id") as usize, name: word(w, "name"), exclusive: word(w, "exclusive").to_lowercase(), two: None });
            }
        }
        if let Some(list) = root.get("discs") {
            let it = list.elems();
            for d in it {
                let mut two: Option<CatalogTwo> = None;
                if let Some(t) = object(d, "twoPiece")
                    && let Some(ns) = t.get("numbers")
                {
                    let mut each = ns.elems();
                    if let Some(x) = each.next() {
                        two = Some(CatalogTwo { stat: word(x, "stat"), value: number(x, "value") });
                    }
                }
                c.discs.push(CatalogItem { id: number(d, "id") as usize, name: word(d, "name"), two, exclusive: String::new() });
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
        for &id in &ids {
            if self.catalog.engines.iter().any(|w| w.id == id) {
                continue;
            }
            if let Some(e) = self.engines.get(&id) {
                let class = e.class.name();
                self.catalog.engines.push(CatalogItem {
                    id,
                    name: e.name.clone(),
                    exclusive: if e.class == Class::Unset { String::new() } else { format!("{} characters", class.to_lowercase()) },
                    two: None,
                });
            }
        }
        let mut sets = self.discs.keys().copied().collect::<Vec<_>>();
        sets.sort();
        for &id in &sets {
            if self.catalog.discs.iter().any(|d| d.id == id) {
                continue;
            }
            if let Some(d) = self.discs.get(&id) {
                self.catalog.discs.push(CatalogItem { id, name: d.name.clone(), exclusive: String::new(), two: None });
            }
        }
    }

    pub fn engine_label(&self, id: usize) -> String {
        for w in &self.catalog.engines {
            if w.id == id && !w.name.is_empty() && w.name != "..." {
                return w.name.clone();
            }
        }
        format!("Engine #{id}")
    }

    pub fn disc_label(&self, id: usize) -> String {
        for d in &self.catalog.discs {
            if d.id == id {
                return d.name.clone();
            }
        }
        if id == 0 { "#null".to_string() } else { format!("#{id}") }
    }
}

#[derive(Clone)]
pub struct Candidate {
    pub engine: bool,
    pub id: usize,
    pub refine: usize,
    pub label: String,
}

impl Lab {
    pub fn default_engines(&self, n: usize) -> Vec<Candidate> {
        let me = &self.a.actors[n];
        let worn = &self.base[n].worn;
        let mut out: Vec<Candidate> = vec![Candidate {
            engine: true,
            id: worn.engine_id,
            refine: worn.refine,
            label: format!("{} R{}", self.r.engine_label(worn.engine_id), worn.refine),
        }];
        let class = if me.class == Class::Unset { String::new() } else { me.class.name().to_lowercase() };
        let name = self.a.cast.names[me.who].to_lowercase();
        for fits in [true, false] {
            for w in &self.r.catalog.engines {
                if out.len() == 16 {
                    return out;
                }
                let own = (!class.is_empty() && w.exclusive.contains(&class)) || (!name.is_empty() && w.exclusive.contains(&name));
                if own != fits || w.id == worn.engine_id {
                    continue;
                }
                out.push(Candidate { engine: true, id: w.id, refine: 5, label: format!("{} R5", self.r.engine_label(w.id)) });
            }
        }
        out
    }

    pub fn default_discs(&self, n: usize) -> Vec<Candidate> {
        let mut out: Vec<Candidate> = Vec::new();
        let four = self.base[n].worn.four_id;
        if four != 0 {
            out.push(Candidate { engine: false, id: four, refine: 0, label: format!("{} (4pc)", self.r.disc_label(four)) });
        }
        for d in &self.r.catalog.discs {
            if out.len() == 14 {
                break;
            }
            if d.id != four {
                out.push(Candidate { engine: false, id: d.id, refine: 0, label: format!("{} (4pc)", d.name) });
            }
        }
        out
    }

    fn still_prep(&self, n: usize) -> Prep {
        let count = self.a.actors[n].hits.len();
        let mut level = (*self.base[n].level).clone();
        level.kit.refringe = None;
        Prep {
            build: self.a.actors[n].build.clone(),
            worn: self.base[n].worn.clone(),
            moved: Seat {
                n,
                d: Columns::zero(count),
                ratios: Vec::new(),
                flats: Vec::new(),
                screen: [0.0; 3],
                eq_screen: [0.0; 3],
                crit_overflow: 0.0,
                level: std::sync::Arc::new(level),
                windows: Vec::new(),
                worth: Vec::new(),
            },
            notes: Vec::new(),
            assumptions: Vec::new(),
            team_notes: Vec::new(),
        }
    }

    pub fn price_alone(&self, n: usize, choice: &Choice) -> Projection {
        let mut preps: Vec<Prep> = Vec::new();
        for m in 0..self.a.actors.len() {
            if m != n {
                preps.push(self.still_prep(m));
                continue;
            }
            let mut p = self.prepare(n, choice, &Buckets::zero(self.a.actors[n].hits.len()));
            for x in self.selected_notes(n, choice) {
                p.assumptions.push(x.clone());
            }
            preps.push(p);
        }
        self.finish(&preps, n)
    }
}

impl Candidate {
    pub fn choice(&self) -> Choice {
        if self.engine {
            Choice { engine: Some(self.id), refine: Some(self.refine), ..Default::default() }
        } else {
            Choice { four: Some(self.id), ..Default::default() }
        }
    }
}

#[derive(Clone, Copy, Serialize)]
pub struct Summary {
    pub min: f64,
    pub mean: f64,
    pub median: f64,
    pub max: f64,
}

pub fn summarize(values: &[f64]) -> Summary {
    let mut v = values.iter().copied().filter(|&x| x.is_finite()).collect::<Vec<_>>();
    if v.is_empty() {
        return Summary { min: 0.0, mean: 0.0, median: 0.0, max: 0.0 };
    }
    let mut sum: f64 = 0.0;
    for &x in &v {
        sum += x;
    }
    v.sort_by(|&a, &b| up(a, b));
    Summary { min: v[0], mean: sum / v.len() as f64, median: v[v.len() / 2], max: v[v.len() - 1] }
}
#[derive(Clone, Copy, Serialize)]
pub struct Rung {
    pub value: f64,
    pub count: usize,
}

pub fn ladder(mut values: Vec<f64>) -> Vec<Rung> {
    values.sort_by(|&a, &b| up(a, b));
    let mut out: Vec<Rung> = Vec::new();
    for &v in &values {
        let last = out.len();
        if last > 0 && out[last - 1].value == v {
            out[last - 1].count += 1;
        } else {
            out.push(Rung { value: v, count: 1 });
        }
    }
    out
}
#[derive(Clone, Serialize)]
pub struct StatShown {
    pub bucket: usize,
    pub mean: f64,
    pub max: f64,
}

#[derive(Clone, Serialize)]
pub struct LineShown {
    pub stat: String,
    pub value: f64,
    pub trigger: String,
    pub duration: Option<f64>,
    pub reach: f64,
    pub uptime: f64,
    pub fires: usize,
}

#[derive(Clone, Serialize)]
pub struct EffectShown {
    pub kind: String,
    pub fires: usize,
    pub uptime: f64,
    pub mean_stacks: f64,
    pub stats: Vec<StatShown>,
    pub lines: Vec<LineShown>,
}

impl Buckets {
    pub fn shown(&self) -> Vec<StatShown> {
        let mut out: Vec<StatShown> = Vec::new();
        for k in 0..BUCKETS {
            let mut sum: f64 = 0.0;
            let mut most = f64::NEG_INFINITY;
            let mut any = false;
            for x in &self.at {
                sum += x[k];
                most = most.max(x[k]);
                any = any || x[k] != 0.0;
            }
            if any {
                out.push(StatShown { bucket: k, mean: sum / self.at.len() as f64, max: most });
            }
        }
        out
    }

    fn up_at(&self) -> Vec<bool> {
        self.at.iter().map(|x| x.iter().any(|&v| v != 0.0)).collect::<Vec<_>>()
    }
}

pub fn starts(up: &[bool]) -> usize {
    let mut k = 0;
    for i in 0..up.len() {
        if up[i] && (i == 0 || !up[i - 1]) {
            k += 1;
        }
    }
    k
}
impl Lab {
    pub fn effect_shown(&self, n: usize, effect: &Option<Effect>) -> Option<EffectShown> {
        let e = effect.as_ref()?;
        if e.lines.is_empty() {
            return None;
        }
        let me = &self.a.actors[n];
        let g = Target { hits: &me.hits, attr: me.element };
        let wear = Wear { wearer: Wearer { who: me.who, attr: me.element }, class: me.class, squad: false, stats: None, shift: None, stacks: None };
        let count = me.hits.len().max(1) as f64;
        let all = self.a.line_buckets(&g, e, &wear);
        let mut lines: Vec<LineShown> = Vec::new();
        let mut timed = false;
        let mut fires = 0;
        let mut low_timed: Option<f64> = None;
        let mut low: Option<f64> = None;
        for l in &e.lines {
            let on = self.a.line_buckets(&g, &Effect { name: e.name.clone(), key: String::new(), lines: vec![l.clone()] }, &wear).up_at();
            let mut free = l.clone();
            free.trigger = None;
            free.duration = None;
            let reach = self.a.line_buckets(&g, &Effect { name: e.name.clone(), key: String::new(), lines: vec![free] }, &wear).up_at();
            let mut reached = 0;
            let mut both = 0;
            for i in 0..reach.len() {
                if reach[i] {
                    reached += 1;
                }
                if reach[i] && on[i] {
                    both += 1;
                }
            }
            let mut trigger = String::new();
            if let Some(t) = &l.trigger {
                trigger = if !t.what.is_empty() {
                    t.what.clone()
                } else if t.on.is_empty() {
                    "trigger".to_string()
                } else {
                    t.on.clone()
                };
            }
            let x = LineShown {
                stat: l.stat.clone(),
                value: l.value,
                trigger: trigger.clone(),
                duration: l.duration,
                reach: reached as f64 / count,
                uptime: if reached > 0 { both as f64 / reached as f64 } else { 0.0 },
                fires: starts(&on),
            };
            low = Some(low.unwrap_or(x.uptime).min(x.uptime));
            if l.trigger.is_some() {
                timed = true;
                fires = fires.max(x.fires);
                low_timed = Some(low_timed.unwrap_or(x.uptime).min(x.uptime));
            }
            lines.push(x);
        }
        let up = all.up_at().into_iter().filter(|&x| x).collect::<Vec<_>>().len();
        Some(EffectShown {
            kind: if timed { "gear_timed".to_string() } else { "gear_static".to_string() },
            fires: if timed {
                fires
            } else if up > 0 {
                1
            } else {
                0
            },
            uptime: (if timed { low_timed } else { low }).unwrap_or(0.0),
            mean_stacks: up as f64 / count,
            stats: all.shown(),
            lines,
        })
    }

    fn two_shown(&self, n: usize, id: usize) -> Vec<StatShown> {
        let mut two: Option<CatalogTwo> = None;
        for d in &self.r.catalog.discs {
            if d.id == id {
                two = d.two.clone();
            }
        }
        let Some(t) = &two else {
            return Vec::new();
        };
        let me = &self.a.actors[n];
        let mut b = Buckets::zero(me.hits.len());
        let share = t.value / 100.0;
        let stat = t.stat.to_lowercase();
        for i in 0..me.hits.len() {
            match stat.as_str() {
                "crit rate" => {
                    b.at[i][CRIT_RATE] = share;
                }
                "crit dmg" => {
                    b.at[i][CRIT_DMG] = share;
                }
                "pen ratio" => {
                    b.at[i][PEN_RATIO] = share;
                }
                "anomaly proficiency" => {
                    b.at[i][AP] = t.value;
                }
                "atk" => {
                    b.at[i][ATK_PCT] = share;
                }
                "hp" => {
                    b.at[i][HP_PCT] = share;
                }
                "def" => {
                    b.at[i][DEF_PCT] = share;
                }
                "basic attack dmg" => {
                    if self.a.report.rows[me.hits[i]].has_skill_type("Basic Attack") {
                        b.at[i][DMG_BONUS] = share;
                    }
                }
                _ => {
                    if stat.ends_with(" dmg") {
                        let want = Attr::of(&stat[0..stat.len() - 4]).for_damage();
                        if want != Attr::Unset && want.reaches(self.a.info[me.hits[i]].attr.on_hit(me.element)) {
                            b.at[i][DMG_BONUS] = share;
                        }
                    }
                }
            }
        }
        b.shown()
    }
}

#[derive(Clone, Serialize)]
pub struct EngineShown {
    pub id: usize,
    pub refine: usize,
    pub label: String,
    pub base_atk: f64,
    pub stat: String,
    pub value: f64,
    pub passive: Option<EffectShown>,
    pub off_class: bool,
}

#[derive(Clone, Serialize)]
pub struct DiscShown {
    pub four_id: usize,
    pub four_label: String,
    pub two_label: String,
    pub four: Option<EffectShown>,
    pub two: Vec<StatShown>,
}

impl Lab {
    pub fn engine_shown(&self, n: usize, b: &Build) -> Option<EngineShown> {
        let e = self.r.engines.get(&b.engine)?;
        let me = &self.a.actors[n];
        let refine = b.refine.max(1).min(5);
        let off = e.class != Class::Unset && me.class != Class::Unset && e.class != me.class;
        let mut out = EngineShown {
            id: e.id,
            refine,
            label: format!("{} R{refine}", e.name),
            base_atk: e.atk,
            stat: String::new(),
            value: 0.0,
            passive: self.effect_shown(n, &self.r.engine_effect(b.engine, refine, me.class)),
            off_class: off,
        };
        if let Some(a) = &e.advanced {
            out.stat = a.stat.clone();
            out.value = js_round(a.value * 1000.0) / 10.0;
        }
        Some(out)
    }

    pub fn disc_shown(&self, n: usize, b: &Build) -> DiscShown {
        let two = if b.twos.is_empty() { 0 } else { b.twos[0] };
        DiscShown {
            four_id: b.four,
            four_label: self.r.disc_label(b.four),
            two_label: self.r.disc_label(two),
            four: self.effect_shown(n, &self.r.disc_effect(b.four, 4)),
            two: self.two_shown(n, two),
        }
    }
}

#[derive(Clone, Serialize)]
pub struct Diagnosis {
    pub hits: usize,
    pub logged: Vec<Summary>,
    pub ladders: Vec<Vec<Rung>>,
    pub engine: Vec<Option<EngineShown>>,
    pub disc: Vec<DiscShown>,
    pub parts: Vec<Summary>,
    pub baseline: f64,
    pub projected: f64,
}

impl Lab {
    fn logged_values(&self, n: usize) -> Vec<Vec<f64>> {
        let rows = self.a.report.rows.as_slice();
        let hits = self.a.actors[n].hits.as_slice();
        vec![
            hits.iter().copied().map(|i| rows[i].atk.unwrap_or(0.0)).collect::<Vec<_>>(),
            hits.iter().copied().map(|i| rows[i].dmg_bonus_pct.unwrap_or(0.0)).collect::<Vec<_>>(),
            hits.iter().copied().map(|i| rows[i].crit_dmg_pct.unwrap_or(0.0)).collect::<Vec<_>>(),
            hits.iter().copied().map(|i| rows[i].crit_rate_pct.unwrap_or(0.0)).collect::<Vec<_>>(),
            hits.iter().copied().map(|i| rows[i].pen_ratio_pct.unwrap_or(0.0)).collect::<Vec<_>>(),
            hits.iter().copied().map(|i| rows[i].res_ignore_pct.unwrap_or(0.0)).collect::<Vec<_>>(),
        ]
    }

    pub fn diagnose(&self, n: usize, choice: &Choice) -> Diagnosis {
        let p = self.price_alone(n, choice);
        let me = &self.a.actors[n];
        let built = me.build.with(choice);
        let seen = self.logged_values(n);
        let mut parts = [R_ATK, R_DMG, R_CRIT, R_RES, R_DEF]
            .iter()
            .copied()
            .map(|k| summarize(&p.rows.iter().map(|x| x.ratios[k]).collect::<Vec<_>>()))
            .collect::<Vec<_>>();
        parts.push(summarize(&p.rows.iter().map(|x| x.factor).collect::<Vec<_>>()));
        Diagnosis {
            hits: p.rows.len(),
            logged: seen.iter().map(|v| summarize(v)).collect::<Vec<_>>(),
            ladders: [2, 1, 5, 3].iter().copied().map(|k| ladder(seen[k].clone())).collect::<Vec<_>>(),
            engine: vec![self.engine_shown(n, &me.build), self.engine_shown(n, &built)],
            disc: vec![self.disc_shown(n, &me.build), self.disc_shown(n, &built)],
            parts,
            baseline: p.baseline,
            projected: p.total,
        }
    }
}

#[derive(Clone, Serialize)]
pub struct LineupRow {
    pub key: String,
    pub label: String,
    pub total: f64,
    pub baseline: f64,
    pub changed: bool,
    pub unread: Vec<String>,
    pub assumed: Vec<String>,
    pub more: Option<Diagnosis>,
}

impl Note {
    pub fn text(&self) -> String {
        format!("{}|{}|{}|{}", self.source, self.text, self.line, self.why)
    }
}

impl Projection {
    pub fn lineup(&self, key: &str, label: &str) -> LineupRow {
        LineupRow {
            key: key.to_string(),
            label: label.to_string(),
            total: self.total,
            baseline: self.baseline,
            changed: self.changed,
            unread: self.unread.iter().map(|u| u.text()).collect::<Vec<_>>(),
            assumed: self.assumptions.iter().map(|x| format!("{}|{}", x.line, x.source)).collect::<Vec<_>>(),
            more: None,
        }
    }
}

pub fn probe_lineup(a: Analysis, r: Registry, asked: Node<'_>, target: &str) -> String {
    let mut lab = Lab::open(a, r);
    lab.price_at(target);
    let mut out: Vec<LineupRow> = Vec::new();
    for n in 0..lab.a.actors.len() {
        let name = lab.a.cast.names[lab.a.actors[n].who].as_str();
        let mut list = lab.default_engines(n);
        for d in lab.default_discs(n) {
            list.push(d.clone());
        }
        for k in 0..list.len() {
            out.push(lab.price_alone(n, &list[k].choice()).lineup(&format!("{name}|{k}"), &list[k].label));
        }
        let it = asked.fields();
        for f in it {
            let c = if let Some(x) = object(f.value, name) { Choice::read(x, &lab.a.actors[n].build) } else { Choice::default() };
            let mut x = lab.price_alone(n, &c).lineup(&format!("{name}|{}", f.key()), "");
            x.more = Some(lab.diagnose(n, &c));
            out.push(x);
        }
    }
    encode(&out)
}
