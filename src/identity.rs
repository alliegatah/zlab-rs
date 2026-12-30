use crate::*;

#[derive(Clone, Copy, Serialize, Default)]
pub struct Shares {
    pub agree: f64,
    pub replay_only: f64,
    pub measured_only: f64,
    pub differ: f64,
}

#[derive(Clone, Copy, Serialize, Default)]
pub struct Agreement {
    pub hits: usize,
    pub agree: usize,
    pub replay_only: usize,
    pub measured_only: usize,
    pub differ: usize,
    pub damage: Shares,
}

#[derive(Clone, Serialize)]
pub struct SpanCover {
    pub modifiers: Vec<String>,
    pub bare: bool,
    pub stretches: usize,
    pub spans: f64,
    pub replay: f64,
    pub both: f64,
}

#[derive(Clone, Serialize)]
pub struct Fallback {
    pub seen: String,
    pub why: String,
}

#[derive(Clone, Serialize)]
pub struct OnMate {
    pub agent: String,
    pub hits: usize,
    pub agree: usize,
}

#[derive(Clone, Serialize)]
pub struct IdentityItem {
    pub agent: String,
    pub kind: String,
    pub id: usize,
    pub name: String,
    pub refine: Option<usize>,
    pub label: String,
    pub path: String,
    pub truth: bool,
    pub hits: Option<Agreement>,
    pub cover: Option<SpanCover>,
    pub fallback: Option<Fallback>,
    pub notes: Vec<String>,
    pub team_pct: f64,
    pub own_pct: f64,
    pub per_agent: Vec<f64>,
    pub direction: String,
    pub unpriced: bool,
    pub confounded: Vec<String>,
    pub on_mates: Vec<OnMate>,
}

#[derive(Clone, Serialize)]
pub struct Moved {
    pub team: f64,
    pub per_agent: Vec<f64>,
}

#[derive(Clone, Serialize)]
pub struct Jump {
    pub agent: String,
    pub bucket: String,
    pub team_pct: f64,
    pub per_agent: Vec<f64>,
}

#[derive(Clone, Serialize)]
pub struct Worst {
    pub agent: String,
    pub kind: String,
    pub label: String,
    pub team_pct: f64,
    pub own_pct: f64,
    pub path: String,
}

#[derive(Clone, Serialize)]
pub struct Badge {
    pub pct: f64,
    pub what: String,
    pub kind: String,
}

#[derive(Clone, Serialize)]
pub struct AgentIdentity {
    pub agent: String,
    pub build_pct: f64,
    pub own_pct: f64,
    pub worst: Option<Worst>,
}

#[derive(Clone, Serialize)]
pub struct Identity {
    pub log_sources: bool,
    pub log_spans: bool,
    pub patch: String,
    pub total: f64,
    pub played: f64,
    pub items: Vec<IdentityItem>,
    pub agents: Vec<AgentIdentity>,
    pub worst: Option<Worst>,
    pub badge: Badge,
    pub total_pct: f64,
    pub total_per_agent: Vec<f64>,
    pub checked: usize,
    pub untested: Vec<String>,
    pub unpriced: Vec<String>,
    pub continuity: Vec<Jump>,
}

#[derive(Clone)]
pub struct Extras {
    pub at: Vec<Option<Buckets>>,
}

impl Extras {
    pub fn none(n: usize) -> Extras {
        Extras { at: vec![None; n] }
    }

    pub fn any(&self) -> bool {
        self.at.iter().any(|b| b.is_some())
    }

    pub fn add(&mut self, n: usize, b: &Buckets) {
        if let Some(had) = &self.at[n] {
            let mut sum = had.clone();
            sum.add(b);
            self.at[n] = Some(sum);
        } else {
            self.at[n] = Some(b.clone());
        }
    }

    pub fn take(&mut self, more: &Extras) {
        for n in 0..more.at.len() {
            if let Some(b) = &more.at[n] {
                self.add(n, b);
            }
        }
    }
}

#[derive(Clone)]
pub struct IdentityCheck {
    pub base: TeamPrice,
    pub choices: Vec<Option<Choice>>,
    pub extra: Extras,
    pub items: Vec<IdentityItem>,
    pub bare_ok: Vec<String>,
    pub sources: bool,
    pub spans: bool,
}

fn percent_over(v: f64, b: f64) -> f64 {
    if b > 0.0 { (v / b - 1.0) * 100.0 } else { 0.0 }
}
impl Lab {
    pub fn moved(&self, base: &TeamPrice, choices: &[Option<Choice>], extra: &Extras) -> Moved {
        let p = self.price_with(choices, &extra.at);
        Moved {
            team: percent_over(p.total, base.total),
            per_agent: (0..p.agents.len()).map(|n| percent_over(p.agents[n].total, base.agents[n].total)).collect::<Vec<_>>(),
        }
    }

    fn unchanged(&self) -> Vec<Option<Choice>> {
        vec![None; self.a.actors.len()]
    }
}

impl IdentityCheck {
    pub fn finish(&mut self, mut item: IdentityItem, n: usize, moved: &Option<Moved>) {
        if let Some(m) = moved {
            item.team_pct = m.team;
            item.own_pct = m.per_agent[n];
            item.per_agent = m.per_agent.clone();
        }
        item.direction = if abs(item.team_pct) < 0.000000001 {
            "exact".to_string()
        } else if item.team_pct > 0.0 {
            "higher".to_string()
        } else {
            "lower".to_string()
        };
        self.items.push(item);
    }
}

fn every_key() -> Vec<usize> {
    (0..BUCKETS).filter(|&k| k != LN_SCALE).collect::<Vec<_>>()
}
impl Analysis {
    pub fn agreement(&self, hits: &[usize], replayed: &[[f64; 23]], measured: &[[f64; 23]], keys: &[usize]) -> Agreement {
        let mut out = Agreement::default();
        for i in 0..hits.len() {
            let mut r = false;
            let mut m = false;
            let mut same = true;
            for &k in keys {
                let x = replayed[i][k];
                let y = measured[i][k];
                r = r || abs(x) > 0.000000000001;
                m = m || abs(y) > 0.000000000001;
                same = same && !(abs(x - y) > 0.000001 + 0.0001 * abs(y));
            }
            if !r && !m {
                continue;
            }
            let d = self.report.rows[hits[i]].damage;
            out.hits += 1;
            if same {
                out.agree += 1;
                out.damage.agree += d;
            } else if !m {
                out.replay_only += 1;
                out.damage.replay_only += d;
            } else if !r {
                out.measured_only += 1;
                out.damage.measured_only += d;
            } else {
                out.differ += 1;
                out.damage.differ += d;
            }
        }
        out
    }
}

impl Agreement {
    fn of_total(self, total: f64) -> Agreement {
        let mut out = self;
        let d = &self.damage;
        out.damage = if total > 0.0 {
            Shares { agree: d.agree / total, replay_only: d.replay_only / total, measured_only: d.measured_only / total, differ: d.differ / total }
        } else {
            Shares::default()
        };
        out
    }

    pub fn add(&mut self, b: Agreement) {
        self.hits += b.hits;
        self.agree += b.agree;
        self.replay_only += b.replay_only;
        self.measured_only += b.measured_only;
        self.differ += b.differ;
        self.damage.agree += b.damage.agree;
        self.damage.replay_only += b.damage.replay_only;
        self.damage.measured_only += b.damage.measured_only;
        self.damage.differ += b.damage.differ;
    }
}

fn difference(replayed: &[[f64; 23]], measured: &[[f64; 23]], keys: &[usize]) -> Option<Buckets> {
    let mut out = Buckets::zero(replayed.len());
    let mut any = false;
    for i in 0..replayed.len() {
        for &k in keys {
            let v = replayed[i][k] - measured[i][k];
            if abs(v) > 0.000000000001 {
                out.at[i][k] = v;
                any = true;
            }
        }
    }
    if any { Some(out) } else { None }
}
impl Lab {
    fn own_wear(&self, n: usize) -> Wear {
        Wear {
            wearer: Wearer { who: self.a.actors[n].who, attr: self.a.actors[n].element },
            class: self.a.actors[n].class,
            squad: false,
            stats: None,
            shift: None,
            stacks: None,
        }
    }

    pub fn replayed(&self, n: usize, e: &Effect) -> Buckets {
        self.a.line_buckets(&Target { hits: &self.a.actors[n].hits, attr: self.a.actors[n].element }, e, &self.own_wear(n))
    }

    pub fn span_cover(&self, n: usize, e: &Effect, marks: &Marks, code: &str, bare_ok: &[String]) -> Option<SpanCover> {
        let spans = self.a.team.events.spans.clone()?;
        let who = self.a.actors[n].who;
        let lines = e.windowed();
        if lines.is_empty() {
            return None;
        }
        let mut want: Vec<String> = Vec::new();
        for m in &marks.modifiers {
            if m.1.iter().any(|s| lines.iter().any(|l| if let Some(b) = l.bucket { takes_bucket(b, s) } else { false })) {
                want.push(m.0.clone());
            }
        }
        for l in &lines {
            for m in &l.modifiers {
                want.push(m.clone());
            }
        }
        let mut used: Vec<BuffSpan> = Vec::new();
        let mut bare = false;
        for loose in [false, true] {
            if !used.is_empty() {
                continue;
            }
            bare = loose;
            let mut ok: Vec<bool> = Vec::new();
            for b in &self.a.team.events.buffs {
                let ours = if loose {
                    b.prefix.is_empty() && want.iter().any(|it| it == &b.modifier) && bare_ok.contains(&b.modifier) && b.caster.is_some()
                } else if b.prefix.is_empty() {
                    code_in(&b.modifier, code)
                } else {
                    b.prefix == code
                };
                ok.push(
                    ours && !b.modifier.to_lowercase().contains("default modifier")
                        && (want.is_empty() || want.iter().any(|it| it == &b.modifier))
                        && (b.caster.is_none() || self.a.is_caster(b.caster, who)),
                );
            }
            used = spans.iter().filter(|&s| ok[s.n] && self.a.cast.same(s.holder, who)).cloned().collect::<Vec<_>>();
        }
        if used.is_empty() {
            return None;
        }
        if used.iter().any(|s| s.stat.is_empty()) {
            used.retain(|s| s.stat.is_empty());
        }
        let rep = self.replayed(n, &Effect { name: e.name.clone(), key: String::new(), lines });
        let mut all: f64 = 0.0;
        let mut in_span: f64 = 0.0;
        let mut in_replay: f64 = 0.0;
        let mut both: f64 = 0.0;
        let hits = self.a.actors[n].hits.as_slice();
        for i in 0..hits.len() {
            let h = &self.a.report.rows[hits[i]];
            if h.is_anomaly {
                continue;
            }
            let t = h.ms();
            let s = used.iter().any(|r| r.start <= t + 0.000001 && t < r.end - 0.000001);
            let p = every_key().iter().any(|&k| abs(rep.at[i][k]) > 0.000000000001);
            all += h.damage;
            if s {
                in_span += h.damage;
            }
            if p {
                in_replay += h.damage;
            }
            if s && p {
                both += h.damage;
            }
        }
        let mut modifiers: Vec<String> = Vec::new();
        for s in &used {
            let m = self.a.team.events.buffs[s.n].modifier.as_str();
            if !modifiers.iter().any(|it| it == m) {
                modifiers.push(m.to_string());
            }
        }
        let share = if all > 0.0 { 1.0 / all } else { 0.0 };
        Some(SpanCover { modifiers, bare, stretches: used.len(), spans: in_span * share, replay: in_replay * share, both: both * share })
    }
}

#[derive(Clone)]
pub struct NamedItem {
    pub at: Vec<[f64; 23]>,
    pub seen: Vec<bool>,
}

impl NamedItem {
    pub fn any(&self) -> bool {
        self.seen.contains(&true)
    }
}

impl Analysis {
    pub fn named_as(&self, hits: &[usize], piece: Piece, item: usize, who: usize, ownerless: bool, keys: &[usize]) -> NamedItem {
        let mut out = NamedItem { at: vec![[0.0; 23]; hits.len()], seen: vec![false; BUCKETS] };
        for i in 0..hits.len() {
            let mut terms = self.each_term(hits[i]);
            for t in &self.sources.lists[self.sources.target[hits[i]]] {
                terms.push((*t, false));
            }
            for x in &terms {
                let name = &self.sources.names[x.0.name];
                if name.piece != piece || name.item != item {
                    continue;
                }
                if !(if let Some(c) = name.caster { self.cast.same(c, who) } else { ownerless }) {
                    continue;
                }
                let Some((bucket, v)) = self.term_bucket(x.0, x.1, hits[i]) else {
                    continue;
                };
                if !keys.contains(&bucket) {
                    continue;
                }
                out.at[i][bucket] += v;
                out.seen[bucket] = true;
            }
        }
        out
    }
}

fn line_keys(e: &Effect) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for l in &e.lines {
        if let Some(b) = l.bucket
            && !out.contains(&b)
        {
            out.push(b);
        }
    }
    out
}
fn missing_note(keys: &[usize], read: &[usize]) -> String {
    let left = keys.iter().copied().filter(|&k| !read.contains(&k)).map(|k| BUCKET_NAMES[k].to_string()).collect::<Vec<_>>();
    format!("not named in the log: {} (left out of the check)", left.join(", "))
}
impl Lab {
    fn piece_item(&self, c: &mut IdentityCheck, n: usize, engine: bool, extra: &mut Extras) -> Option<String> {
        let b = &self.base[n];
        let e = (if engine { b.worn.engine.clone() } else { b.worn.four.clone() })?;
        let me = &self.a.actors[n];
        let name = self.a.cast.names[me.who].as_str();
        let id = if engine { b.worn.engine_id } else { b.worn.four_id };
        let kind = if engine { "W-Engine" } else { "4pc" };
        let measured = if engine { b.measured.engine.clone() } else { b.measured.four.clone() };
        let path = if let Some(m) = &measured {
            if m.covered.is_some() {
                "sources"
            } else if c.spans {
                "spans"
            } else {
                "steps"
            }
        } else if e.windowed().is_empty() {
            "static"
        } else {
            "replay"
        };
        let label = if engine { self.r.engine_label(id) } else { self.r.disc_label(id) };
        let mut item = IdentityItem {
            agent: name.to_string(),
            kind: kind.to_string(),
            id,
            refine: if engine { Some(b.worn.refine) } else { None },
            label: if engine { format!("{label} R{}", b.worn.refine) } else { format!("{label} 4pc") },
            name: label.clone(),
            truth: path == "sources" || path == "spans",
            path: path.to_string(),
            hits: None,
            cover: None,
            fallback: None,
            notes: Vec::new(),
            team_pct: 0.0,
            own_pct: 0.0,
            per_agent: Vec::new(),
            direction: "exact".to_string(),
            unpriced: false,
            confounded: Vec::new(),
            on_mates: Vec::new(),
        };
        let replayed = self.replayed(n, &e);
        if let Some(m) = &measured {
            item.hits = Some(self.a.agreement(&me.hits, &replayed.at, &m.at, &every_key()).of_total(me.damage));
        }
        let code = if engine { format!("{id}") } else { format!("504{id}") };
        let mut marks = Marks::default();
        if engine {
            if let Some(g) = self.r.engines.get(&id) {
                marks = g.marks.clone();
            }
        } else if let Some(g) = self.r.discs.get(&id) {
            marks = g.marks.clone();
        }
        if c.spans {
            item.cover = self.span_cover(n, &e, &marks, &code, &c.bare_ok);
        }
        if path == "replay" {
            if c.sources {
                let piece = if engine { Piece::Engine } else { Piece::Four };
                let mut seen = 0;
                for &i in &me.hits {
                    if self.a.each_term(i).iter().any(|t| self.a.sources.names[t.0.name].piece == piece && self.a.sources.names[t.0.name].item == id) {
                        seen += 1;
                    }
                }
                if seen > 0 {
                    item.fallback =
                        Some(Fallback { seen: "sources".to_string(), why: format!("{seen} of the wearer's hits name it, but no term of it was read") });
                } else {
                    item.notes.push(
                        "the log has source columns but names none of its terms on the wearer (never applied, or logged under a name its logNames lack)"
                            .to_string(),
                    );
                }
            } else if c.spans {
                if let Some(x) = &item.cover {
                    item.fallback = Some(Fallback {
                        seen: "spans".to_string(),
                        why: if x.bare {
                            format!(
                                "its buff stretches are in the log under a name without its id ({}), which the span reading does not take: the replay stands",
                                x.modifiers.join(", ")
                            )
                        } else {
                            "its buff stretches are in the log, but they do not resolve it whole (spanStacksFor): the replay stands".to_string()
                        },
                    });
                }
            } else {
                for u in &b.measured.unread {
                    if u.source == kind && item.fallback.is_none() {
                        item.fallback = Some(Fallback { seen: "steps".to_string(), why: u.why.clone() });
                    }
                }
            }
            if let Some(x) = &item.cover
                && x.bare
                && let Some(st) = self.a.span_stacks(&e, &marks, &code, &me.hits, me.who, &Set::<String>::default(), &x.modifiers)
            {
                let mut wear = self.own_wear(n);
                wear.stacks = Some(st.clone());
                let truth = self.a.line_buckets(&Target { hits: &me.hits, attr: me.element }, &e, &wear);
                item.truth = true;
                item.hits = Some(self.a.agreement(&me.hits, &replayed.at, &truth.at, &every_key()).of_total(me.damage));
                item.notes.push("priced against its stretches read under their bare names (the core prices it by replay on both sides)".to_string());
                let mut moved: Option<Moved> = None;
                if let Some(d) = difference(&replayed.at, &truth.at, &every_key()) {
                    let mut one = Extras::none(self.a.actors.len());
                    one.add(n, &d);
                    extra.add(n, &d);
                    moved = Some(self.moved(&c.base, &self.unchanged(), &one));
                }
                c.finish(item, n, &moved);
                return Some(path.to_string());
            }
        }
        if path == "replay" || path == "static" {
            item.notes.push("replayed on both sides: no reading to check against".to_string());
            c.finish(item, n, &None);
        } else {
            let mut choices = self.unchanged();
            choices[n] = Some(Choice { replay_engine: engine, replay_four: !engine, ..Default::default() });
            let moved = self.moved(&c.base, &choices, &Extras::none(self.a.actors.len()));
            c.finish(item, n, &Some(moved));
        }
        Some(path.to_string())
    }

    fn two_item(&self, c: &mut IdentityCheck, n: usize, e: &Effect, extra: &mut Extras) {
        let me = &self.a.actors[n];
        let id = parse_count(&e.key[1..e.key.find("-").unwrap_or(e.key.len())]).unwrap_or(0);
        let keys = line_keys(e);
        let label = self.r.disc_label(id);
        let mut item = IdentityItem {
            agent: self.a.cast.names[me.who].clone(),
            kind: "2pc".to_string(),
            id,
            refine: None,
            label: format!("{label} 2pc"),
            name: label.clone(),
            path: "replay".to_string(),
            truth: false,
            hits: None,
            cover: None,
            fallback: None,
            notes: Vec::new(),
            team_pct: 0.0,
            own_pct: 0.0,
            per_agent: Vec::new(),
            direction: "exact".to_string(),
            unpriced: false,
            confounded: Vec::new(),
            on_mates: Vec::new(),
        };
        if keys.is_empty() {
            item.path = "static".to_string();
            item.notes.push("no damage line".to_string());
            c.finish(item, n, &None);
            return;
        }
        let replayed = self.replayed(n, e);
        let mut logged: Vec<usize> = Vec::new();
        if c.sources {
            logged = me.hits.clone();
        }
        let named = self.a.named_as(&logged, Piece::Two, id, me.who, true, &keys);
        if !named.any() {
            item.path = if e.windowed().is_empty() { "static".to_string() } else { "replay".to_string() };
            item.notes.push(if c.sources { "the log names none of its terms".to_string() } else { "no source columns: replayed on both sides".to_string() });
            c.finish(item, n, &None);
            return;
        }
        let read = keys.iter().copied().filter(|&k| named.seen[k]).collect::<Vec<_>>();
        if read.len() < keys.len() {
            item.notes.push(missing_note(&keys, &read));
        }
        item.path = "sources".to_string();
        item.truth = true;
        item.hits = Some(self.a.agreement(&me.hits, &replayed.at, &named.at, &read).of_total(me.damage));
        let mut moved: Option<Moved> = None;
        if let Some(d) = difference(&replayed.at, &named.at, &read) {
            let mut one = Extras::none(self.a.actors.len());
            one.add(n, &d);
            extra.add(n, &d);
            moved = Some(self.moved(&c.base, &self.unchanged(), &one));
        }
        c.finish(item, n, &moved);
    }

    fn squad_item(&self, c: &mut IdentityCheck, n: usize, s: &SquadSource, extra: &mut Extras) {
        let me = &self.a.actors[n];
        let (piece, id) = key_piece(&s.key);
        let keys = line_keys(&s.effect);
        let engine = piece == Piece::Engine;
        let label = if engine { self.r.engine_label(id) } else { self.r.disc_label(id) };
        let mut item = IdentityItem {
            agent: self.a.cast.names[me.who].clone(),
            kind: "squad".to_string(),
            id,
            refine: if engine { Some(self.base[n].worn.refine) } else { None },
            label: format!(
                "{label}{} on teammates",
                if engine {
                    format!(" R{}", self.base[n].worn.refine)
                } else if piece == Piece::Four {
                    " 4pc".to_string()
                } else {
                    " 2pc".to_string()
                }
            ),
            name: label.clone(),
            path: "replay".to_string(),
            truth: false,
            hits: None,
            cover: None,
            fallback: None,
            notes: Vec::new(),
            team_pct: 0.0,
            own_pct: 0.0,
            per_agent: Vec::new(),
            direction: "exact".to_string(),
            unpriced: false,
            confounded: Vec::new(),
            on_mates: Vec::new(),
        };
        let count = self.a.actors.len();
        let worn_by = (0..count).filter(|&m| m != n && self.base[m].squad.iter().any(|x| x.key == s.key)).collect::<Vec<_>>();
        if !worn_by.is_empty() {
            item.notes.push(format!(
                "also worn by {}: not checked on them",
                worn_by.iter().copied().map(|m| self.a.cast.names[self.a.actors[m].who].clone()).collect::<Vec<_>>().join(", ")
            ));
        }
        let mut named: Vec<(usize, NamedItem)> = Vec::new();
        let mut seen: Vec<bool> = vec![false; BUCKETS];
        if c.sources {
            for m in 0..count {
                if m == n || worn_by.contains(&m) {
                    continue;
                }
                let x = self.a.named_as(&self.a.actors[m].hits, piece, id, me.who, worn_by.is_empty(), &keys);
                if !x.any() {
                    continue;
                }
                for k in 0..BUCKETS {
                    seen[k] = seen[k] || x.seen[k];
                }
                named.push((m, x));
            }
        }
        if named.is_empty() {
            item.notes.push(if c.sources {
                "the log names none of its terms on teammates".to_string()
            } else {
                "no source columns: replayed on both sides".to_string()
            });
            c.finish(item, n, &None);
            return;
        }
        let read = keys.iter().copied().filter(|&k| seen[k]).collect::<Vec<_>>();
        if read.len() < keys.len() {
            item.notes.push(missing_note(&keys, &read));
        }
        let mut sum = Agreement::default();
        let mut damage: f64 = 0.0;
        let mut one = Extras::none(count);
        for x in &named {
            let t = &self.a.actors[x.0];
            let worked: Vec<Worked> = vec![Worked { wearer: n, key: s.key.clone(), effect: s.effect.clone(), stats: self.base[n].stats }];
            let replayed = self.a.squad_buckets(&t.hits, t.element, Some(x.0), &worked, &Vec::new());
            let h = self.a.agreement(&t.hits, &replayed.at, &x.1.at, &read);
            sum.add(h);
            damage += t.damage;
            item.on_mates.push(OnMate { agent: self.a.cast.names[t.who].clone(), hits: h.hits, agree: h.agree });
            if let Some(d) = difference(&replayed.at, &x.1.at, &read) {
                one.add(x.0, &d);
                extra.add(x.0, &d);
            }
        }
        item.path = "sources".to_string();
        item.truth = true;
        item.hits = Some(sum.of_total(damage));
        let mut moved: Option<Moved> = None;
        if one.any() {
            moved = Some(self.moved(&c.base, &self.unchanged(), &one));
        }
        c.finish(item, n, &moved);
    }
}

impl Mode {
    fn is_stat(self) -> bool {
        self == Mode::Line || self == Mode::Named || self == Mode::AnomalyCrit
    }
}

impl Lab {
    fn not_checked(&self, n: usize, level: &MsLevel, l: &MsLine) -> String {
        let bucket = if l.mode == Mode::AnomalyCrit { ANOM_CRIT_DMG } else { l.line.bucket.unwrap_or(BUCKETS) };
        let named = l.mode == Mode::Named;
        let mut blind = !self.cols.target_names;
        if blind && self.cols.names {
            let names = if named { self.named_spec(l, None).names } else { level.names_for(bucket, false, false, None) };
            blind = level.names_for(bucket, true, named, None).iter().any(|x| names.iter().any(|it| it == x));
        }
        if !blind {
            return String::new();
        }
        if named || l.a.measure_only {
            return "this log cannot name it".to_string();
        }
        if !l.up.is_empty() && self.read_up(n, &l.up[0]).unread.is_empty() {
            return String::new();
        }
        let Some(t) = &l.shaped.trigger else {
            return String::new();
        };
        let f = self.a.fired(t, Wearer { who: self.a.actors[n].who, attr: self.a.actors[n].element });
        if f.unread.is_empty() { String::new() } else { format!("this log cannot name it and its trigger is not readable from the log ({})", f.unread) }
    }

    fn mindscape_item(&mut self, n: usize, rec: &Mindscapes, k: usize) -> Option<(IdentityItem, Extras)> {
        let level = rec.levels[k].clone()?;
        if !level.lines.iter().any(|l| l.mode.is_stat()) {
            return None;
        }
        let mut blank = self.r.no_line[0].clone();
        blank.mode = Mode::None;
        blank.unsupported = "identity: not a stat line".to_string();
        let mut only = level.clone();
        only.new_hits = Vec::new();
        only.timeline = Vec::new();
        only.lines = level.lines.iter().map(|l| if l.mode.is_stat() { l.clone() } else { blank.clone() }).collect::<Vec<_>>();
        let holder = self.a.cast.names[self.a.actors[n].who].clone();
        let mut ids: Vec<String> = Vec::new();
        let mut other: Vec<String> = Vec::new();
        for i in 0..level.lines.len() {
            let l = &level.lines[i];
            if l.mode.is_stat() {
                ids.push(l.named_id(k, i));
            } else if l.mode != Mode::None && l.mode != Mode::Level && l.mode != Mode::Kit && l.mode != Mode::EmberScar {
                other.push(l.named_id(k, i));
            }
        }
        let mut item = IdentityItem {
            agent: holder.clone(),
            kind: "Mindscape".to_string(),
            id: k,
            name: format!("M{k}"),
            refine: None,
            label: format!("{holder} M{k} ({})", ids.join(", ")),
            path: "replay".to_string(),
            truth: false,
            hits: None,
            cover: None,
            fallback: None,
            notes: Vec::new(),
            team_pct: 0.0,
            own_pct: 0.0,
            per_agent: Vec::new(),
            direction: "exact".to_string(),
            unpriced: false,
            confounded: Vec::new(),
            on_mates: Vec::new(),
        };
        if !other.is_empty() {
            item.notes.push(format!("not checked (their recipe reads the log both ways): {}", other.join(", ")));
        }
        let mut logged = false;
        let mut replayed = false;
        for i in 0..level.lines.len() {
            let l = &level.lines[i];
            if !l.mode.is_stat() {
                continue;
            }
            let id = l.named_id(k, i);
            let bucket = if l.mode == Mode::AnomalyCrit { ANOM_CRIT_DMG } else { l.line.bucket.unwrap_or(BUCKETS) };
            let mut spec: Option<NamedSpec> = None;
            if l.mode == Mode::Named {
                spec = Some(self.named_spec(l, None));
            }
            let measured = self.is_measured(&only, bucket, self.a.actors[n].who, &spec, None);
            if measured {
                logged = true;
            } else {
                replayed = true;
            }
            if l.mode == Mode::Named && l.up.is_empty() {
                item.unpriced = true;
                item.notes.push(format!("{id}: not priced going up (its window is not readable): comes off and is not put back"));
            } else if !l.a.up_unpriced.is_empty() {
                item.unpriced = true;
                item.notes.push(format!("{id}: not priced going up: {}", l.a.up_unpriced));
            } else if !measured {
                let why = self.not_checked(n, &only, l);
                if !why.is_empty() {
                    item.unpriced = true;
                    item.notes.push(format!("{id}: {why}, so it does not come off going down: not checked"));
                }
            }
        }
        item.path = if logged && replayed {
            "mixed".to_string()
        } else if logged {
            "sources".to_string()
        } else {
            "replay".to_string()
        };
        item.truth = logged;
        let holder_id = self.a.actors[n].id;
        let mut levels: Vec<Option<MsLevel>> = vec![None; 7];
        levels[k] = Some(only);
        std::sync::Arc::make_mut(&mut self.r).mindscapes.insert(holder_id, Mindscapes { name: rec.name.clone(), levels, skill: rec.skill.clone() });
        let mut extra = Extras::none(self.a.actors.len());
        for t in 0..self.a.actors.len() {
            let mut sum = Buckets::zero(self.a.actors[t].hits.len());
            for down in [true, false] {
                let r = if down { self.mindscape_lines(n, t, k, k - 1, t != n, None) } else { self.mindscape_lines(n, t, k - 1, k, t != n, None) };
                if let Some(x) = &r {
                    for i in 0..sum.at.len() {
                        for b in every_key() {
                            sum.at[i][b] += x.at[i][b];
                        }
                    }
                }
            }
            let mut any = false;
            for i in 0..sum.at.len() {
                for b in 0..BUCKETS {
                    if abs(sum.at[i][b]) < 0.000000000001 {
                        sum.at[i][b] = 0.0;
                    } else {
                        any = true;
                    }
                }
            }
            if any {
                extra.add(t, &sum);
            }
        }
        std::sync::Arc::make_mut(&mut self.r).mindscapes.insert(holder_id, rec.clone());
        Some((item, extra))
    }

    fn mindscape_items(&mut self, c: &mut IdentityCheck, n: usize) {
        let Some(rec) = self.r.mindscapes.get(&self.a.actors[n].id).cloned() else {
            return;
        };
        let run = self.a.actors[n].build.mindscape;
        for k in 1..run + 1 {
            let plan = self.plan.clone();
            self.plan = None;
            let found = self.mindscape_item(n, &rec, k);
            self.plan = plan;
            let Some((item, extra)) = &found else {
                continue;
            };
            if !item.unpriced {
                c.extra.take(extra);
            }
            let mut moved: Option<Moved> = None;
            if extra.any() {
                moved = Some(self.moved(&c.base, &self.unchanged(), extra));
            }
            c.finish(item.clone(), n, &moved);
        }
    }

    fn nudged(&self, c: &IdentityCheck, n: usize, keys: &[usize]) -> Option<Moved> {
        let mut b = Buckets::zero(self.a.actors[n].hits.len());
        for i in 0..b.at.len() {
            for &k in keys {
                b.at[i][k] = 0.000000001;
            }
        }
        let mut one = Extras::none(self.a.actors.len());
        one.add(n, &b);
        let p = self.moved(&c.base, &self.unchanged(), &one);
        if abs(p.team) < 0.01 && !p.per_agent.iter().any(|&v| abs(v) >= 0.01) { None } else { Some(p) }
    }

    fn jumps(&self, c: &IdentityCheck) -> Vec<Jump> {
        let mut out: Vec<Jump> = Vec::new();
        let single: Vec<usize> = vec![PEN_RATIO, FLAT_PEN, DEF_SHRED, RES_IGNORE];
        let rest = every_key().into_iter().filter(|&k| !single.contains(&k)).collect::<Vec<_>>();
        for n in 0..self.a.actors.len() {
            if self.nudged(c, n, &every_key()).is_none() {
                continue;
            }
            let mut tried = single.clone();
            if self.nudged(c, n, &rest).is_some() {
                for &k in &rest {
                    tried.push(k);
                }
            }
            for &k in &tried {
                if let Some(p) = self.nudged(c, n, &[k]) {
                    out.push(Jump {
                        agent: self.a.cast.names[self.a.actors[n].who].clone(),
                        bucket: BUCKET_NAMES[k].to_string(),
                        team_pct: p.team,
                        per_agent: p.per_agent.clone(),
                    });
                }
            }
        }
        out
    }

    fn item_keys(&self, n: usize, it: &IdentityItem) -> Vec<usize> {
        let w = &self.base[n].worn;
        let mut out: Vec<usize> = Vec::new();
        let all = it.kind == "squad" || it.kind == "build";
        let mut effects: Vec<Effect> = Vec::new();
        if (all || it.kind == "W-Engine")
            && let Some(e) = &w.engine
        {
            effects.push(e.clone());
        }
        if (all || it.kind == "4pc")
            && let Some(e) = &w.four
        {
            effects.push(e.clone());
        }
        if all || it.kind == "2pc" {
            for e in &w.two_effects {
                effects.push(e.clone());
            }
        }
        for e in &effects {
            for k in line_keys(e) {
                if !out.contains(&k) {
                    out.push(k);
                }
            }
        }
        if it.kind == "Mindscape"
            && let Some(rec) = self.r.mindscapes.get(&self.a.actors[n].id)
            && let Some(level) = &rec.levels[it.id]
        {
            for l in &level.lines {
                if let Some(b) = l.line.bucket
                    && !out.contains(&b)
                {
                    out.push(b);
                }
            }
        }
        out
    }
}

fn worst_of(items: &[IdentityItem], agent: &str) -> Option<Worst> {
    let mut out: Option<Worst> = None;
    for x in items {
        if x.kind == "build" || x.unpriced || (!agent.is_empty() && x.agent != agent) {
            continue;
        }
        if let Some(w) = &out
            && abs(x.team_pct) <= abs(w.team_pct)
        {
            continue;
        }
        out = Some(Worst {
            agent: x.agent.clone(),
            kind: x.kind.clone(),
            label: x.label.clone(),
            team_pct: x.team_pct,
            own_pct: x.own_pct,
            path: x.path.clone(),
        });
    }
    out
}
fn times_in(names: &[String], m: &str) -> usize {
    let mut k = 0;
    for x in names {
        if *x == m {
            k += 1;
        }
    }
    k
}
impl Lab {
    pub fn bare_names(&self) -> Vec<String> {
        let mut gear: Vec<(bool, usize)> = Vec::new();
        for b in &self.base {
            let mut list: Vec<(bool, usize)> = vec![(true, b.worn.engine_id), (false, b.worn.four_id)];
            for &t in &b.worn.twos {
                list.push((false, t));
            }
            for &x in &list {
                if x.1 != 0 && !gear.iter().any(|&y| y.0 == x.0 && y.1 == x.1) {
                    gear.push(x);
                }
            }
        }
        let mut names: Vec<String> = Vec::new();
        for &g in &gear {
            let mut marks = Marks::default();
            if g.0 {
                if let Some(e) = self.r.engines.get(&g.1) {
                    marks = e.marks.clone();
                }
            } else if let Some(d) = self.r.discs.get(&g.1) {
                marks = d.marks.clone();
            }
            for m in &marks.modifiers {
                names.push(m.0.clone());
            }
        }
        let mut logs: Vec<String> = Vec::new();
        for &id in &self.r.kit_ids {
            if let Some(k) = self.r.kits.get(&id) {
                for e in &k.effects {
                    if !e.logs.is_empty() {
                        logs.push(e.logs.join(","));
                    }
                }
            }
        }
        names.iter().filter(|&m| times_in(&names, m) == 1 && !logs.iter().any(|l| m.starts_with(l) || l.starts_with(m))).cloned().collect::<Vec<_>>()
    }

    pub fn identity(&mut self) -> Identity {
        let count = self.a.actors.len();
        let spans = if let Some(s) = &self.a.team.events.spans { !s.is_empty() } else { false };
        let mut c = IdentityCheck {
            base: self.price(&self.unchanged()),
            choices: self.unchanged(),
            extra: Extras::none(count),
            items: Vec::new(),
            bare_ok: self.bare_names(),
            sources: self.cols.names,
            spans,
        };
        for n in 0..count {
            let mut extra = Extras::none(count);
            let mut forced = false;
            let mut replays = Choice::default();
            for engine in [true, false] {
                let Some(path) = self.piece_item(&mut c, n, engine, &mut extra) else {
                    continue;
                };
                if engine {
                    replays.replay_engine = true;
                } else {
                    replays.replay_four = true;
                }
                forced = forced || (path != "replay" && path != "static");
            }
            for e in self.base[n].worn.two_effects.clone() {
                self.two_item(&mut c, n, &e, &mut extra);
            }
            for s in self.base[n].squad.clone() {
                self.squad_item(&mut c, n, &s, &mut extra);
            }
            self.mindscape_items(&mut c, n);
            let mut choices = self.unchanged();
            if forced {
                choices[n] = Some(replays.clone());
                c.choices[n] = Some(replays);
            }
            let name = self.a.cast.names[self.a.actors[n].who].clone();
            let build = IdentityItem {
                label: format!("{name}: whole build"),
                agent: name,
                kind: "build".to_string(),
                id: 0,
                name: "whole build".to_string(),
                refine: None,
                path: "mixed".to_string(),
                truth: false,
                hits: None,
                cover: None,
                fallback: None,
                notes: Vec::new(),
                team_pct: 0.0,
                own_pct: 0.0,
                per_agent: Vec::new(),
                direction: "exact".to_string(),
                unpriced: false,
                confounded: Vec::new(),
                on_mates: Vec::new(),
            };
            let mut moved: Option<Moved> = None;
            if forced || extra.any() {
                moved = Some(self.moved(&c.base, &choices, &extra));
            }
            c.finish(build, n, &moved);
            c.extra.take(&extra);
        }
        let jumps = self.jumps(&c);
        if !jumps.is_empty() {
            for it in c.items.iter_mut() {
                if abs(it.team_pct) < 0.000000001 {
                    continue;
                }
                for n in 0..count {
                    if self.a.cast.names[self.a.actors[n].who] != it.agent {
                        continue;
                    }
                    it.confounded = self
                        .item_keys(n, it)
                        .into_iter()
                        .filter(|&k| jumps.iter().any(|j| j.bucket == BUCKET_NAMES[k]))
                        .map(|k| BUCKET_NAMES[k].to_string())
                        .collect::<Vec<_>>();
                }
                if !it.confounded.is_empty() {
                    it.notes.push(format!("its error includes the projection's jump at no change in {} (see continuity)", it.confounded.join(", ")));
                }
            }
        }
        let mut total = Moved { team: 0.0, per_agent: Vec::new() };
        if c.choices.iter().any(|x| x.is_some()) || c.extra.any() {
            total = self.moved(&c.base, &c.choices, &c.extra);
        }
        let worst = worst_of(&c.items, "");
        let mut badge = Badge { pct: 0.0, what: String::new(), kind: String::new() };
        if let Some(w) = &worst {
            badge = Badge { pct: w.team_pct, what: format!("{}: {}", w.agent, w.label), kind: w.kind.clone() };
        }
        let mut top: Option<usize> = None;
        for k in 0..jumps.len() {
            if top.is_none() || abs(jumps[k].team_pct) > abs(jumps[top.unwrap_or(0)].team_pct) {
                top = Some(k);
            }
        }
        if let Some(k) = top
            && (worst.is_none() || abs(jumps[k].team_pct) > abs(badge.pct))
        {
            badge = Badge {
                pct: jumps[k].team_pct,
                what: format!("{}: no-change {} moves the price", jumps[k].agent, jumps[k].bucket),
                kind: "continuity".to_string(),
            };
        }
        let mut agents: Vec<AgentIdentity> = Vec::new();
        for m in &self.a.actors {
            let name = self.a.cast.names[m.who].as_str();
            for x in &c.items {
                if x.kind == "build" && x.agent == name {
                    agents.push(AgentIdentity { agent: name.to_string(), build_pct: x.team_pct, own_pct: x.own_pct, worst: worst_of(&c.items, name) });
                }
            }
        }
        let ranked = c.items.iter().filter(|&x| x.kind != "build" && !x.unpriced).cloned().collect::<Vec<_>>();
        let mut checked = 0;
        for x in &ranked {
            if x.truth || x.path == "steps" {
                checked += 1;
            }
        }
        Identity {
            log_sources: c.sources,
            log_spans: spans,
            patch: if let Some(p) = &self.plan { p.priced.clone() } else { String::new() },
            total: c.base.total,
            played: c.base.baseline,
            agents,
            worst,
            badge,
            total_pct: total.team,
            total_per_agent: total.per_agent.clone(),
            checked,
            untested: ranked
                .iter()
                .filter(|&x| !x.truth && x.path != "steps" && x.path != "static")
                .map(|x| format!("{}|{}|{}|{}", x.agent, x.kind, x.label, x.path))
                .collect::<Vec<_>>(),
            unpriced: c.items.iter().filter(|&x| x.unpriced).map(|x| format!("{}|{}|{}", x.agent, x.kind, x.label)).collect::<Vec<_>>(),
            continuity: jumps,
            items: c.items,
        }
    }
}

#[derive(Clone, Serialize)]
pub struct IdentityRow {
    pub key: String,
    pub item: Option<IdentityItem>,
    pub all: Option<Identity>,
}

pub fn probe_identity(a: Analysis, r: Registry, target: &str) -> String {
    let mut lab = Lab::open(a, r);
    lab.price_at(target);
    let mut all = lab.identity();
    let mut out: Vec<IdentityRow> = Vec::new();
    for k in 0..all.items.len() {
        out.push(IdentityRow { key: format!("{k}"), item: Some(all.items[k].clone()), all: None });
    }
    all.items = Vec::new();
    out.push(IdentityRow { key: "all".to_string(), item: None, all: Some(all) });
    encode(&out)
}
