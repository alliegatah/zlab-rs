use crate::*;

#[derive(Clone)]
pub struct RawLine {
    pub fields: Vec<(String, String)>,
}

#[derive(Clone)]
pub struct PatchChange {
    pub gear: bool,
    pub id: usize,
    pub agent: String,
    pub item: String,
    pub what: String,
    pub piece: usize,
    pub key: String,
    pub log: String,
    pub log_stat: String,
    pub log_caster: String,
    pub old: Vec<f64>,
    pub old_listed: bool,
    pub new: Vec<f64>,
    pub new_listed: bool,
    pub patch: String,
    pub min_mindscape: usize,
    pub always: bool,
    pub assumes: String,
    pub timeline: Option<bool>,
    pub line: Vec<(String, String)>,
    pub line_stat: String,
    pub set: Vec<(String, String)>,
    pub da: bool,
    pub card: String,
    pub boss: String,
    pub stage: Option<f64>,
    pub effect: Vec<(String, String)>,
}

#[derive(Clone)]
pub struct PatchStep {
    pub from: String,
    pub to: String,
    pub changes: Vec<PatchChange>,
}

#[derive(Clone, Default)]
pub struct Patches {
    pub data: String,
    pub latest: String,
    pub steps: Vec<PatchStep>,
}

#[derive(Clone)]
pub struct PatchPlan {
    pub played: String,
    pub priced: String,
    pub changes: Vec<PatchChange>,
    pub held: Vec<PatchChange>,
    pub note: String,
}

pub fn version_text(v: &str) -> String {
    if let Some(x) = version_of(v) { format!("{}.{}.{}", x.0, x.1, x.2) } else { String::new() }
}
pub fn amounts(n: Node<'_>, key: &str) -> (Vec<f64>, bool) {
    let mut out: Vec<f64> = Vec::new();
    let Some(v) = n.get(key) else {
        return (out, false);
    };
    if !v.is_array() {
        if let Some(x) = v.as_f64() {
            out.push(x);
        }
        return (out, false);
    }
    let it = v.elems();
    for x in it {
        out.push(x.as_f64().unwrap_or(0.0));
    }
    (out, true)
}
pub fn raw_fields(n: Option<Node<'_>>) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    if let Some(o) = n
        && o.is_object()
    {
        let it = o.fields();
        for f in it {
            out.push((f.key(), f.value.encode()));
        }
    }
    out
}
fn encoded(n: Node<'_>, key: &str) -> String {
    if let Some(v) = n.get(key) { v.encode() } else { String::new() }
}
impl PatchChange {
    pub fn read(n: Node<'_>, label: &str) -> PatchChange {
        let (old, old_listed) = amounts(n, "old");
        let (new, new_listed) = amounts(n, "new");
        let log = object(n, "log");
        let line = object(n, "line");
        PatchChange {
            gear: word(n, "kind") == "gear",
            id: number(n, "id") as usize,
            agent: word(n, "agent"),
            item: word(n, "item"),
            what: word(n, "what"),
            piece: number(n, "piece") as usize,
            key: ["kind", "id", "card", "boss", "stage", "piece", "line", "log", "effect"].iter().copied().map(|k| encoded(n, k)).collect::<Vec<_>>().join("|"),
            log: if let Some(g) = log { word(g, "name") } else { String::new() },
            log_stat: if let Some(g) = log { word(g, "stat") } else { String::new() },
            log_caster: if let Some(g) = log { word(g, "caster") } else { String::new() },
            old,
            old_listed,
            new,
            new_listed,
            patch: label.to_string(),
            min_mindscape: number(n, "minMindscape") as usize,
            always: yes(n, "always"),
            assumes: word(n, "assumes"),
            timeline: if let Some(v) = n.get("timeline") { v.as_bool() } else { None },
            line_stat: if let Some(l) = line { word(l, "stat") } else { String::new() },
            line: raw_fields(line),
            set: raw_fields(object(n, "set")),
            da: word(n, "kind") == "da",
            card: id_text(n, "card"),
            boss: id_text(n, "boss"),
            stage: opt(n, "stage"),
            effect: raw_fields(object(n, "effect")),
        }
    }
}

impl Patches {
    pub fn read(root: Node<'_>) -> Patches {
        let mut out = Patches { data: word(root, "data"), latest: word(root, "latest"), ..Default::default() };
        let Some(list) = root.get("patches") else {
            return out;
        };
        let it = list.elems();
        for p in it {
            let mut step = PatchStep { from: word(p, "from"), to: word(p, "to"), changes: Vec::new() };
            let label = if word(p, "label").is_empty() { step.to.clone() } else { word(p, "label") };
            if let Some(changes) = p.get("changes") {
                let each = changes.elems();
                for c in each {
                    step.changes.push(PatchChange::read(c, &label));
                }
            }
            out.steps.push(step);
        }
        out
    }
}

fn put_field(fields: &mut Vec<(String, String)>, key: &str, value: &str) {
    for k in 0..fields.len() {
        if fields[k].0 == key {
            fields[k].1 = value.to_string();
            return;
        }
    }
    fields.push((key.to_string(), value.to_string()));
}
impl Patches {
    pub fn plan(&self, played: &str, target: &str) -> PatchPlan {
        let to = match target {
            "" | "played" => played.to_string(),
            "latest" => {
                if self.latest.is_empty() {
                    played.to_string()
                } else {
                    self.latest.clone()
                }
            }
            _ => target.to_string(),
        };
        let mut out = PatchPlan { played: played.to_string(), priced: played.to_string(), changes: Vec::new(), held: Vec::new(), note: String::new() };
        if to.is_empty() || to == played {
            return out;
        }
        if played.is_empty() {
            out.note = "the log does not say which patch it was played on".to_string();
            return out;
        }
        let mut merged: Vec<PatchChange> = Vec::new();
        let mut at = played.to_string();
        while at != to {
            let k = self.steps.iter().position(|x| x.from == at).unwrap_or(self.steps.len());
            if k == self.steps.len() {
                out.note = format!("no patch data from {at} to {to}");
                return out;
            }
            for c in &self.steps[k].changes {
                let m = merged.iter().position(|x| x.key == c.key).unwrap_or(merged.len());
                if m == merged.len() {
                    merged.push(c.clone());
                    continue;
                }
                let mut next = c.clone();
                next.old = merged[m].old.clone();
                next.old_listed = merged[m].old_listed;
                next.patch = merged[m].patch.clone();
                if next.min_mindscape == 0 {
                    next.min_mindscape = merged[m].min_mindscape;
                }
                next.always = next.always || merged[m].always;
                if next.timeline.is_none() {
                    next.timeline = merged[m].timeline;
                }
                if next.assumes.is_empty() {
                    next.assumes = merged[m].assumes.clone();
                }
                next.set = merged[m].set.clone();
                for s in &c.set {
                    put_field(&mut next.set, &s.0, &s.1);
                }
                merged[m] = next;
            }
            at = self.steps[k].to.clone();
        }
        for c in &merged {
            if c.timeline == Some(true) {
                out.held.push(c.clone());
            } else {
                out.changes.push(c.clone());
            }
        }
        out.priced = to;
        out
    }
}

pub fn raw_lines(list: Option<Node<'_>>) -> Vec<RawLine> {
    let mut out: Vec<RawLine> = Vec::new();
    if let Some(ls) = list {
        let it = ls.elems();
        for l in it {
            out.push(RawLine { fields: raw_fields(Some(l)) });
        }
    }
    out
}
impl RawLine {
    pub fn get(&self, key: &str) -> String {
        for f in &self.fields {
            if f.0 == key {
                return f.1.clone();
            }
        }
        String::new()
    }
}

fn at_refine(list: &[f64], listed: bool, refine: usize) -> Option<f64> {
    if !listed {
        return if list.is_empty() { None } else { Some(list[0]) };
    }
    if refine <= list.len() { Some(list[refine - 1]) } else { None }
}
impl PatchChange {
    fn move_lines(&self, lines: &mut Vec<RawLine>, refine: usize) -> bool {
        let Some(old) = at_refine(&self.old, self.old_listed, refine) else {
            return false;
        };
        let Some(new) = at_refine(&self.new, self.new_listed, refine) else {
            return false;
        };
        let mut any = false;
        for i in 0..lines.len() {
            if self.line.iter().any(|s| lines[i].get(&s.0) != s.1) {
                continue;
            }
            let value = parse_number(&lines[i].get("value")).unwrap_or(f64::INFINITY);
            if abs(value - old) >= 0.000000001 {
                continue;
            }
            for s in &self.set {
                put_field(&mut lines[i].fields, &s.0, &s.1);
            }
            put_field(&mut lines[i].fields, "value", &format!("{new}"));
            any = true;
        }
        any
    }
}

fn read_moved(text: &str) -> Result<(Vec<Line>, Vec<Bonus>), Fault> {
    let doc = Doc::parse(text.as_bytes())?;
    Ok((lines_of(doc.root()), screen_bonuses(doc.root())))
}
fn parsed(lines: &[RawLine]) -> (Vec<Line>, Vec<Bonus>) {
    let items =
        lines.iter().map(|l| format!("{{{}}}", l.fields.iter().map(|f| format!("\"{}\":{}", f.0, f.1)).collect::<Vec<_>>().join(","))).collect::<Vec<_>>();
    read_moved(&format!("[{}]", items.join(","))).unwrap_or_else(|_| (Vec::new(), Vec::new()))
}
impl Registry {
    pub fn patch_gear(&mut self, changes: &[PatchChange]) -> bool {
        let mut any = false;
        for c in changes {
            if !c.gear {
                continue;
            }
            let key = (c.piece, c.id);
            let Some(mut raw) = self.raw_gear.get(&key).cloned() else {
                continue;
            };
            any = true;
            let mut moved: Vec<bool> = Vec::new();
            for level in 0..raw.len() {
                moved.push(c.move_lines(&mut raw[level], level + 1));
            }
            if c.piece == 0 {
                if let Some(mut e) = self.engines.get(&c.id).cloned() {
                    for level in 0..raw.len() {
                        if moved[level] {
                            e.refines[level] = parsed(&raw[level]).0;
                        }
                    }
                    self.engines.insert(c.id, e);
                }
            } else if moved.contains(&true)
                && let Some(mut d) = self.discs.get(&c.id).cloned()
            {
                let (lines, shown) = parsed(&raw[0]);
                if c.piece == 4 {
                    d.four = lines;
                } else {
                    d.two = lines;
                    d.on_screen = shown;
                }
                self.discs.insert(c.id, d);
            }
            self.raw_gear.insert(key, raw);
        }
        any
    }

    pub fn played_plan(&self, played: &str) -> Option<PatchPlan> {
        let now = version_of(played)?;
        let data = version_of(&self.patches.data)?;
        if !older(data, now) {
            return None;
        }
        let mut to = self.patches.data.clone();
        loop {
            let k = self.patches.steps.iter().position(|x| x.from == to).unwrap_or(self.patches.steps.len());
            if k == self.patches.steps.len() {
                break;
            }
            let next = version_of(&self.patches.steps[k].to).unwrap_or(now);
            if older(now, next) {
                break;
            }
            to = self.patches.steps[k].to.clone();
        }
        if to == self.patches.data {
            return None;
        }
        Some(self.patches.plan(&self.patches.data, &to))
    }
}

#[derive(Clone)]
pub struct Repriced {
    pub at: Vec<[f64; 23]>,
    pub seen: Vec<bool>,
    pub off: Vec<Option<f64>>,
}

impl PatchChange {
    pub fn label(&self) -> String {
        format!("{}: {} ({})", self.item, self.what, self.patch)
    }
}

impl Lab {
    pub fn patch_logged(&self, hits: &[usize], changes: &[PatchChange], wearer: Option<usize>) -> Repriced {
        let a = &self.a;
        let mut out = Repriced { at: vec![[0.0; 23]; hits.len()], seen: vec![false; changes.len()], off: vec![None; changes.len()] };
        for i in 0..hits.len() {
            for (t, own) in a.each_term(hits[i]) {
                let name = &a.sources.names[t.name];
                for k in 0..changes.len() {
                    let c = &changes[k];
                    if c.log.is_empty() || !name.bare.starts_with(&c.log) || (!c.log_stat.is_empty() && a.sources.stats[t.stat].text != c.log_stat) {
                        continue;
                    }
                    if let Some(o) = name.caster {
                        if !c.log_caster.is_empty() {
                            if !self.r.names.same(&self.r.names.canonical(&c.log_caster), &a.cast.names[o]) {
                                continue;
                            }
                        } else if let Some(w) = wearer
                            && !a.cast.same(o, w)
                        {
                            continue;
                        }
                    } else if !c.log_caster.is_empty() {
                        continue;
                    }
                    let Some((bucket, v)) = a.term_bucket(t, own, hits[i]) else {
                        continue;
                    };
                    let at = c.old.iter().position(|&o| abs(abs(t.value) - abs(o)) < 0.001 * abs(o).max(1.0)).unwrap_or(c.old.len());
                    if at == c.old.len() || c.old[at] == 0.0 {
                        out.off[k] = Some(t.value);
                        continue;
                    }
                    out.seen[k] = true;
                    out.at[i][bucket] += v * (c.new[at] / c.old[at] - 1.0);
                }
            }
        }
        out
    }
}

impl Repriced {
    pub fn report(&self, changes: &[PatchChange], k: usize, notes: &mut Vec<Note>) {
        if let Some(v) = self.off[k] {
            notes.push(Note {
                source: changes[k].label(),
                why: format!("logged {}, not a value the patch changes; priced as played", plain(v)),
                text: String::new(),
                line: String::new(),
            });
        } else if !self.seen[k] {
            notes.push(Note {
                source: changes[k].label(),
                why: "not named in this log; priced as played".to_string(),
                text: String::new(),
                line: String::new(),
            });
        }
    }
}

impl Lab {
    pub fn patch_stacks(&self, n: usize, m: &Measured, from: &Option<Effect>, to: &Option<Effect>) -> Option<Measured> {
        let Some(stacks) = &m.stacks else {
            return None;
        };
        let Some(x) = from else {
            return None;
        };
        let Some(y) = to else {
            return None;
        };
        if x.lines.len() != y.lines.len() {
            return None;
        }
        let mut moved = false;
        for i in 0..x.lines.len() {
            moved = moved || (x.lines[i].stat == y.lines[i].stat && x.lines[i].value != y.lines[i].value);
        }
        if !moved {
            return None;
        }
        let me = &self.a.actors[n];
        let wear =
            Wear { wearer: Wearer { who: me.who, attr: me.element }, class: me.class, stacks: Some(stacks.to_vec()), squad: false, stats: None, shift: None };
        let b = self.a.line_buckets(&Target { hits: &me.hits, attr: me.element }, y, &wear);
        Some(Measured { at: b.at, stacks: Some(stacks.to_vec()), covered: None, replayed: Vec::new() })
    }
}

#[derive(Clone)]
pub struct PatchedRun {
    pub engine: Option<Measured>,
    pub four: Option<Measured>,
    pub kit: Option<Vec<[f64; 23]>>,
    pub notes: Vec<Note>,
}

impl Lab {
    pub fn patched_run(&self, n: usize, plan: &PatchPlan, c: &Worn, engine: Option<Measured>, four: Option<Measured>, ms_to: usize) -> PatchedRun {
        let mut out = PatchedRun { engine, four, kit: None, notes: Vec::new() };
        let me = &self.a.actors[n];
        let w = &self.base[n].worn;
        for is_engine in [true, false] {
            let (piece, id) = if is_engine { (0, w.engine_id) } else { (4, w.four_id) };
            let list = plan.changes.iter().filter(|&x| x.gear && x.piece == piece && x.id == id).cloned().collect::<Vec<_>>();
            let held = if is_engine { out.engine.clone() } else { out.four.clone() };
            let Some(m) = &held else {
                continue;
            };
            if list.is_empty() {
                continue;
            }
            let next: Option<Measured>;
            if m.stacks.is_some() {
                next = self.patch_stacks(
                    n,
                    m,
                    &(if is_engine { w.engine.clone() } else { w.four.clone() }),
                    &(if is_engine { c.engine.clone() } else { c.four.clone() }),
                );
                if next.is_none() {
                    continue;
                }
            } else {
                let mut p = self.patch_logged(&me.hits, &list, Some(me.who));
                for k in 0..list.len() {
                    let mut replayed = false;
                    if let Some(cov) = m.covered
                        && let Some(b) = bucket_of_stat(&list[k].line_stat)
                    {
                        replayed = cov & (1 << b) == 0;
                    }
                    if !replayed {
                        p.report(&list, k, &mut out.notes);
                    }
                }
                for i in 0..p.at.len() {
                    for k in 0..BUCKETS {
                        p.at[i][k] += m.at[i][k];
                    }
                }
                next = Some(Measured { at: p.at, covered: m.covered, replayed: Vec::new(), stacks: None });
            }
            if is_engine {
                out.engine = next;
            } else {
                out.four = next;
            }
        }
        let kit =
            plan.changes.iter().filter(|&x| !x.gear && !x.da && !(self.a.is_agent(n, x.id, &x.agent) && ms_to < x.min_mindscape)).cloned().collect::<Vec<_>>();
        if kit.is_empty() {
            return out;
        }
        let mut p = self.patch_logged(&me.hits, &kit, None);
        let unnamed =
            !me.hits.iter().any(|&i| !self.a.report.rows[i].attacker_stat_sources.is_empty() || !self.a.report.rows[i].hit_modifier_sources.is_empty());
        let mine = (0..kit.len()).filter(|&k| self.a.is_agent(n, kit[k].id, &kit[k].agent) && me.build.mindscape >= kit[k].min_mindscape).collect::<Vec<_>>();
        for &k in &mine {
            let x = &kit[k];
            if !unnamed || !x.always {
                continue;
            }
            let last = x.old.len() - 1;
            let step = x.new[last] - x.old[last];
            for i in 0..me.hits.len() {
                if let Some(b) = self.a.stat_term(&x.log_stat, step, me.hits[i]) {
                    p.at[i][b.0] += b.1;
                }
            }
            out.notes.push(Note {
                source: x.label(),
                why: format!(
                    "assumed {} on every hit: this log names no buff sources",
                    if x.assumes.is_empty() { "at its last level" } else { x.assumes.as_str() }
                ),
                text: String::new(),
                line: String::new(),
            });
        }
        for &k in &mine {
            if !unnamed || !kit[k].always {
                p.report(&kit, k, &mut out.notes);
            }
        }
        out.kit = Some(p.at);
        out
    }
}

impl Analysis {
    pub fn is_agent(&self, n: usize, id: usize, name: &str) -> bool {
        self.actors[n].id == id || self.cast.is(self.actors[n].who, name)
    }

    pub fn stat_term(&self, stat: &str, value: f64, i: usize) -> Option<(usize, f64)> {
        let s = StatName::of(stat);
        if s.lock != Attr::Unset && self.info[i].attr != Attr::Unset && !s.lock.reaches(self.info[i].attr) {
            return None;
        }
        Some((bucket_on(s.bucket?, &self.report.rows[i]), if s.flips { -value } else { value }))
    }
}

fn moved_value(c: &PatchChange, value: f64) -> Option<f64> {
    let at = c.old.iter().position(|&o| abs(o - value) < 0.000000001).unwrap_or(c.old.len());
    if at < c.new.len() && at < c.old.len() { Some(c.new[at]) } else { None }
}
impl Lab {
    pub fn line_at_patch(&self, n: usize, level: &MsLevel, l: &Line) -> Option<f64> {
        let Some(plan) = &self.plan else {
            return None;
        };
        let Some(bucket) = l.bucket else {
            return None;
        };
        for c in &plan.changes {
            if c.gear || c.log.is_empty() || !self.a.is_agent(n, c.id, &c.agent) {
                continue;
            }
            if !level.log_names.iter().any(|x| x.raw.starts_with(&c.log)) || log_bucket(&c.log_stat) != Some(bucket) {
                continue;
            }
            if let Some(v) = moved_value(c, l.value) {
                return Some(v);
            }
        }
        None
    }

    pub fn stun_at_patch(&self, n: usize, p: &StunPart) -> StunPart {
        let mut out = p.clone();
        let Some(plan) = &self.plan else {
            return out;
        };
        for c in &plan.changes {
            if c.gear || c.log.is_empty() || c.log != p.name || (!c.log_stat.is_empty() && c.log_stat != p.stat) || !self.a.is_agent(n, c.id, &c.agent) {
                continue;
            }
            if let Some(v) = moved_value(c, p.at) {
                out.at = v;
                return out;
            }
        }
        out
    }

    pub fn price_at(&mut self, target: &str) {
        let plan = self.r.patches.plan(&version_text(&self.a.report.game_version), target);
        self.cand = None;
        self.priced_at = plan.priced.clone();
        self.patch_note = plan.note.clone();
        if plan.changes.iter().any(|c| c.gear) {
            let mut r = (*self.r).clone();
            if r.patch_gear(&plan.changes) {
                self.cand = Some(r);
            }
        }
        self.plan = if plan.changes.is_empty() { None } else { Some(plan) };
    }
}
