use crate::*;
use std::sync::Arc;

#[derive(Clone)]
pub struct ColumnRead {
    pub engine: bool,
    pub item: String,
    pub line: Line,
    pub n: Vec<Option<f64>>,
    pub ambiguous: usize,
    pub from_hp: bool,
}

#[derive(Clone, Copy)]
pub struct Link {
    pub owner: usize,
    pub at: Option<usize>,
}

#[derive(Clone)]
pub struct Mate {
    pub n: usize,
    pub sheer: bool,
    pub rate: f64,
}

#[derive(Clone, Default)]
pub struct SelfKit {
    pub pairs: Vec<KitPair>,
    pub logged: Vec<Vec<Option<f64>>>,
    pub seen: Vec<bool>,
    pub spans: Vec<Option<Vec<f64>>>,
    pub assumed: Vec<bool>,
    pub crit_dmg: Vec<Option<f64>>,
    pub mates: Vec<Option<Mate>>,
    pub refringe: Option<KitPair>,
}

#[derive(Clone)]
pub struct Base {
    pub worn: Worn,
    pub measured: WornMeasure,
    pub own_engine: Option<Vec<Option<Vec<f64>>>>,
    pub own_four: Option<Vec<Option<Vec<f64>>>>,
    pub eq: Buckets,
    pub items: Buckets,
    pub reads: Vec<ColumnRead>,
    pub played: PlayedInputs,
    pub stats: [Option<f64>; 10],
    pub squad: Vec<SquadSource>,
    pub eq_squad: Buckets,
    pub links: Vec<Option<Link>>,
    pub times: Vec<f64>,
    pub strike: Strike,
    pub level: Arc<Level>,
    pub pairs: Vec<KitEffect>,
}

#[derive(Clone)]
pub struct Lab {
    pub a: Analysis,
    pub r: Arc<Registry>,
    pub base: Vec<Base>,
    pub place: Vec<Option<(usize, usize)>>,
    pub dealt: Vec<usize>,
    pub cols: Logs,
    pub plan: Option<PatchPlan>,
    pub cand: Option<Registry>,
    pub priced_at: String,
    pub patch_note: String,
}

#[derive(Clone, Copy)]
pub struct Logs {
    pub def: bool,
    pub res: bool,
    pub ap: bool,
    pub sheer: bool,
    pub names: bool,
    pub target_names: bool,
    pub windswept: bool,
}

impl Line {
    pub fn is_named_first(&self) -> bool {
        let Some(t) = &self.trigger else {
            return false;
        };
        t.on == "unreadable" || t.on == "shield" || t.on == "hpDrop"
    }

    pub fn reads_hp(&self) -> bool {
        if let Some(t) = &self.trigger
            && t.on == "hpDrop"
        {
            return true;
        }
        if let Some(t) = &self.when.threshold { t.name == "hp_pct" } else { false }
    }
}

impl Analysis {
    pub fn named_item(&self, hits: &[usize], piece: Piece, item: usize, who: usize, bucket: usize) -> Option<Vec<f64>> {
        let mut out: Vec<f64> = Vec::new();
        let mut seen = false;
        let fits = self.sources.names.iter().map(|n| n.piece == piece && n.item == item && self.is_caster(n.caster, who)).collect::<Vec<_>>();
        for &i in hits {
            let mut sum: f64 = 0.0;
            let mut terms = self.each_term(i);
            for t in &self.sources.lists[self.sources.target[i]] {
                terms.push((*t, false));
            }
            for (t, own) in &terms {
                if !fits[t.name] {
                    continue;
                }
                if let Some(x) = self.term_bucket(*t, *own, i)
                    && x.0 == bucket
                {
                    sum += x.1;
                    seen = true;
                }
            }
            out.push(sum);
        }
        if seen { Some(out) } else { None }
    }

    pub fn squad_stacks(&self, hits: &[usize], who: usize, piece: Piece, item: usize, e: &Effect) -> Option<Vec<Option<Vec<f64>>>> {
        if !hits.iter().any(|&i| !self.report.rows[i].attacker_stat_sources.is_empty()) {
            return None;
        }
        let mut out: Vec<Option<Vec<f64>>> = Vec::new();
        for l in &e.lines {
            while out.len() <= l.n {
                out.push(None);
            }
        }
        let mut any = false;
        for l in &e.lines {
            let Some(bucket) = l.bucket else {
                continue;
            };
            if !l.column_step.is_empty() || !l.is_named_first() {
                continue;
            }
            if l.scope != Scope::Squad && l.scope != Scope::Teammates && l.scope != Scope::OnField {
                continue;
            }
            if e.lines.iter().any(|x| x.n != l.n && x.bucket == Some(bucket)) || l.value <= 0.0 {
                continue;
            }
            let Some(sums) = self.named_item(hits, piece, item, who, bucket) else {
                continue;
            };
            out[l.n] = Some(
                sums.iter()
                    .copied()
                    .map(|x| {
                        if x <= 0.0 {
                            0.0
                        } else if l.per_stack {
                            js_round(x / l.value).max(1.0)
                        } else {
                            1.0
                        }
                    })
                    .collect::<Vec<_>>(),
            );
            any = true;
        }
        if any { Some(out) } else { None }
    }

    pub fn worn_item(&self, n: usize, e: &Effect, measured: Option<&Measured>, wear: &Wear, source: &str, mut gates: Option<&mut Vec<Gate>>) -> Buckets {
        let me = &self.actors[n];
        let g = Target { hits: &me.hits, attr: me.element };
        let mut out = Buckets::zero(me.hits.len());
        let Some(m) = measured else {
            out.take(&self.line_parts(&g, e, wear, gates), source);
            return out;
        };
        if m.replayed.is_empty() {
            out.at = m.at.clone();
        } else {
            let mut replays: Vec<Gate> = Vec::new();
            let rep = self.line_parts(&g, e, wear, Some(&mut replays));
            for i in 0..out.at.len() {
                for k in 0..BUCKETS {
                    out.at[i][k] = if m.replayed[i] & (1 << k) != 0 { rep.at[i][k] } else { m.at[i][k] };
                }
            }
            for u in &rep.unread {
                out.unread.push(Note { source: source.to_string(), text: u.text.clone(), line: u.line.clone(), why: u.why.clone() });
            }
            if let Some(list) = gates.as_deref_mut() {
                for mut x in replays {
                    x.slots.retain(|s| m.replayed[s.i] & (1 << s.bucket) != 0);
                    list.push(x);
                }
            }
        }
        if let Some(c) = m.covered {
            let missing = e
                .lines
                .iter()
                .filter(|&l| if let Some(b) = l.bucket { !l.on_screen && l.scope != Scope::Enemy && c & (1 << b) == 0 } else { false })
                .cloned()
                .collect::<Vec<_>>();
            if !missing.is_empty() {
                out.take(&self.line_parts(&g, &Effect { name: e.name.clone(), key: String::new(), lines: missing }, wear, gates), source);
            }
        }
        out
    }

    pub fn worn_buckets(
        &self,
        n: usize,
        w: &Worn,
        engine: &Option<Measured>,
        four: &Option<Measured>,
        fixed: bool,
        shift: &Option<Shift>,
        own_engine: &Option<Vec<Option<Vec<f64>>>>,
        own_four: &Option<Vec<Option<Vec<f64>>>>,
    ) -> Buckets {
        let me = &self.actors[n];
        let mut out = Buckets::zero(me.hits.len());
        if fixed {
            self.add_fixed(&mut out, w, &me.hits, me.element);
        }
        let mut wear = Wear {
            wearer: Wearer { who: me.who, attr: me.element },
            class: me.class,
            shift: shift.clone(),
            stacks: own_engine.clone(),
            squad: false,
            stats: None,
        };
        if let Some(e) = &w.engine {
            out.join(self.worn_item(n, e, engine.as_ref(), &wear, "W-Engine", None));
        }
        wear.stacks = own_four.clone();
        if let Some(e) = &w.four {
            out.join(self.worn_item(n, e, four.as_ref(), &wear, "4pc", None));
        }
        wear.stacks = None;
        for e in &w.two_effects {
            out.join(self.worn_item(n, e, None, &wear, "2pc", None));
        }
        out
    }
}

impl Buckets {
    pub fn join(&mut self, more: Buckets) {
        self.add(&more);
        self.unread.extend(more.unread);
    }

    pub fn take(&mut self, more: &Buckets, source: &str) {
        self.add(more);
        for u in &more.unread {
            self.unread.push(Note { source: source.to_string(), text: u.text.clone(), line: u.line.clone(), why: u.why.clone() });
        }
    }
}

impl Analysis {
    fn column_reads(&self, r: &Registry, n: usize, w: &Worn) -> Vec<ColumnRead> {
        let mut out: Vec<ColumnRead> = Vec::new();
        let me = &self.actors[n];
        let rows = self.report.rows.as_slice();
        for engine in [true, false] {
            let effect = if engine { w.engine.clone() } else { w.four.clone() };
            let Some(e) = &effect else {
                continue;
            };
            for l in &e.lines {
                if l.column_step != "critRatePct" && l.column_step != "sheerDmgMult" {
                    continue;
                }
                if !l.is_named_first() && !l.reads_hp() {
                    continue;
                }
                let crit = l.column_step == "critRatePct";
                let unit: f64 = if crit { 100.0 } else { 1.0 };
                let step = l.value * unit;
                if step <= 0.0 {
                    continue;
                }
                let most = if l.per_stack { l.max_stacks.unwrap_or(1.0) } else { 1.0 };
                let mut others: Vec<(f64, f64)> = Vec::new();
                for o in [w.engine.clone(), w.four.clone()] {
                    if let Some(x) = &o {
                        let same_item = x.key == e.key;
                        for y in &x.lines {
                            if !(same_item && y.n == l.n) && y.stat == l.stat && (y.trigger.is_some() || y.conditional || y.duration.is_some()) {
                                others.push((y.value * unit, if y.per_stack { y.max_stacks.unwrap_or(1.0) } else { 1.0 }));
                            }
                        }
                    }
                }
                for x in &w.two_effects {
                    for y in &x.lines {
                        if y.stat == l.stat && (y.trigger.is_some() || y.conditional || y.duration.is_some()) {
                            others.push((y.value * unit, if y.per_stack { y.max_stacks.unwrap_or(1.0) } else { 1.0 }));
                        }
                    }
                }
                for m in 0..self.actors.len() {
                    if m == n {
                        continue;
                    }
                    for s in r.squad_sources(&self.actors[m].build, self.actors[m].class) {
                        for y in &s.effect.lines {
                            if y.stat == l.stat {
                                others.push((y.value * unit, if y.per_stack { y.max_stacks.unwrap_or(1.0) } else { 1.0 }));
                            }
                        }
                    }
                }
                let sums = stacked_sums(&others, 4096);
                let tol: f64 = if crit { 0.05 } else { 0.001 };
                let mut base: Option<f64> = None;
                let mut fixed = Buckets::zero(me.hits.len());
                if crit {
                    if let Some(s) = me.start {
                        base = s.crit_rate;
                    }
                    if base.is_none() {
                        base = least(&me.hits.iter().copied().map(|i| rows[i].crit_rate_pct).collect::<Vec<_>>());
                    }
                } else {
                    self.add_fixed(&mut fixed, w, &me.hits, me.element);
                }
                let mut ambiguous = 0;
                let mut read: Vec<Option<f64>> = Vec::new();
                for k in 0..me.hits.len() {
                    let h = &rows[me.hits[k]];
                    let v = if crit { h.crit_rate_pct } else { h.sheer_dmg_mult };
                    let b = if crit { base } else { Some(1.0 + fixed.at[k][SHEER_PCT]) };
                    if h.is_anomaly || v.is_none() || b.is_none() || !self.receives(l, me.hits[k], me.element, me.element) {
                        read.push(None);
                        continue;
                    }
                    let mut fits: Vec<f64> = Vec::new();
                    let mut j: f64 = 0.0;
                    while j <= most {
                        let left = v.unwrap_or(0.0) - b.unwrap_or(0.0) - j * step;
                        if sums.iter().any(|&x| abs(left - x) < tol) {
                            fits.push(j);
                        }
                        j += 1.0;
                    }
                    if fits.len() == 1 {
                        read.push(Some(fits[0]));
                    } else {
                        ambiguous += 1;
                        read.push(None);
                    }
                }
                let from_hp = l.reads_hp() && me.hits.iter().any(|&i| !rows[i].is_anomaly && rows[i].attacker_hp_pct.is_some());
                out.push(ColumnRead { engine, item: e.name.clone(), line: l.clone(), n: read, ambiguous, from_hp });
            }
        }
        out
    }

    fn links_of(&self, n: usize) -> Vec<Option<Link>> {
        let me = &self.actors[n];
        let mut out: Vec<Option<Link>> = Vec::new();
        for &i in &me.hits {
            let mut link: Option<Link> = None;
            if let Some(o) = self.owners.owner[i]
                && !self.cast.same(o.who, me.who)
            {
                for m in 0..self.actors.len() {
                    if link.is_some() || !self.cast.same(self.actors[m].who, o.who) {
                        continue;
                    }
                    let mut at: Option<usize> = None;
                    let root = self.owners.root[i];
                    if let Some(x) = root {
                        at = self.actors[m].hits.iter().position(|&y| y == x);
                    }
                    if at.is_none() {
                        let from = if let Some(x) = root { x } else { self.owners.seen[i].unwrap_or(i) };
                        at = self.latest_direct(&self.actors[m].hits, self.report.rows[from].time_sec);
                    }
                    link = Some(Link { owner: m, at });
                }
            }
            out.push(link);
        }
        out
    }

    pub fn self_kit(&self, r: &Registry, n: usize, choice: &Option<Choice>, times: &[f64]) -> SelfKit {
        let me = &self.actors[n];
        let mut out = SelfKit::default();
        for p in self.kit_pairs(r, n, choice) {
            if p.e.output == "refringeCoeff" && out.refringe.is_none() {
                out.refringe = Some(p.clone());
            }
            if p.e.scope != KitScope::Own {
                continue;
            }
            let log: Option<KitLog> = if let Some(e) = &p.old { self.kit_log(e, me.who) } else { None };
            let logged = me.hits.iter().copied().map(|i| self.logged_kit(&log, i)).collect::<Vec<_>>();
            let seen = logged.iter().any(|&v| v.is_some());
            let plain_bucket = p.e.bucket.is_some();
            let mut spans: Option<Vec<f64>> = None;
            let mut assumed = false;
            if !self.sources.any
                && !seen
                && plain_bucket
                && let Some(e) = &p.old
            {
                spans = self.kit_spans(e, me.who, &me.hits);
                assumed = spans.is_none() && !e.logs.is_empty() && !p.e.always;
            }
            out.crit_dmg.push(if p.e.output == "anomalyCritRate" && p.old.is_some() {
                self.logged_anomaly_crit(&p.e.hits, &me.hits, &Some(times.to_vec()))
            } else {
                None
            });
            let mut mate: Option<Mate> = None;
            if p.e.input == KitInput::Mate && n > 0 {
                for &m in &p.e.mate {
                    if m.0 == self.actors[n - 1].class {
                        mate = Some(Mate { n: n - 1, sheer: m.1 == Live::Sheer, rate: m.2 });
                    }
                }
            }
            out.mates.push(mate);
            out.logged.push(logged);
            out.seen.push(seen);
            out.spans.push(spans);
            out.assumed.push(assumed);
            out.pairs.push(p.clone());
        }
        out
    }
}

impl Lab {
    pub fn open(a: Analysis, r: Registry) -> Lab {
        Lab::open_shared(a, Arc::new(r))
    }

    pub fn open_shared(a: Analysis, mut r: Arc<Registry>) -> Lab {
        if let Some(plan) = r.played_plan(&a.report.game_version) {
            Arc::make_mut(&mut r).patch_gear(&plan.changes);
        }
        let mut base: Vec<Base> = Vec::new();
        let stale = a.stale_names();
        for n in 0..a.actors.len() {
            let me = &a.actors[n];
            let worn = Worn::of(&me.build, &r, me.class);
            let measured = a.measure_worn(&r, n, &worn, stale);
            let own_engine: Option<Vec<Option<Vec<f64>>>> =
                if let Some(e) = &worn.engine { a.squad_stacks(&me.hits, me.who, Piece::Engine, worn.engine_id, e) } else { None };
            let own_four: Option<Vec<Option<Vec<f64>>>> =
                if let Some(e) = &worn.four { a.squad_stacks(&me.hits, me.who, Piece::Four, worn.four_id, e) } else { None };
            let times = a.direct_times(&me.hits);
            base.push(Base {
                eq: a.worn_buckets(n, &worn, &measured.engine, &measured.four, true, &None, &own_engine, &own_four),
                items: a.worn_buckets(n, &worn, &measured.engine, &measured.four, false, &None, &None, &None),
                reads: a.column_reads(&r, n, &worn),
                played: a.played_inputs(&r, n, &worn),
                stats: a.wearer_stats(n, &None),
                squad: r.squad_sources(&me.build, me.class),
                eq_squad: Buckets::zero(0),
                links: a.links_of(n),
                strike: Strike::default(),
                level: Arc::new(Level::default()),
                pairs: a.kit_effects(&r, n, me.build.mindscape, false, me.played_potential(&r)),
                times,
                worn,
                measured,
                own_engine,
                own_four,
            });
        }
        let mut place: Vec<Option<(usize, usize)>> = vec![None; a.report.rows.len()];
        for n in 0..a.actors.len() {
            for k in 0..a.actors[n].hits.len() {
                place[a.actors[n].hits[k]] = Some((n, k));
            }
        }
        let mut cols = Logs { def: false, res: false, ap: false, sheer: false, names: a.sources.any, target_names: false, windswept: false };
        for h in &a.report.rows {
            if !h.ours {
                continue;
            }
            cols.def = cols.def || h.def_mult.is_some();
            cols.res = cols.res || h.res_mult.is_some();
            cols.ap = cols.ap || h.anomaly_proficiency_mult.is_some();
            cols.sheer = cols.sheer || h.sheer_dmg_mult.is_some();
            cols.target_names = cols.target_names || !h.target_stat_sources.is_empty();
            cols.windswept = cols.windswept || (!h.is_anomaly && h.windswept_taken_mult.unwrap_or(0.0) > 0.0);
        }
        let dealt = (0..a.report.rows.len()).filter(|&i| a.report.rows[i].ours).collect::<Vec<_>>();
        let mut lab = Lab { dealt, a, r, base, place, cols, plan: None, cand: None, priced_at: String::new(), patch_note: String::new() };
        let mut sources: Vec<Worked> = Vec::new();
        for n in 0..lab.a.actors.len() {
            for s in &lab.base[n].squad {
                sources.push(Worked { wearer: n, key: s.key.clone(), effect: s.effect.clone(), stats: lab.base[n].stats });
            }
        }
        let mut squads: Vec<Buckets> = Vec::new();
        for n in 0..lab.a.actors.len() {
            let m = &lab.a.actors[n];
            squads.push(lab.a.squad_buckets(&m.hits, m.element, Some(n), &sources, &lab.base[n].squad.iter().map(|s| s.key.clone()).collect::<Vec<_>>()));
        }
        for n in 0..squads.len() {
            lab.base[n].eq_squad = squads[n].clone();
        }
        for n in 0..lab.a.actors.len() {
            let mut eq = lab.base[n].eq.clone();
            let mut worn = Buckets::zero(eq.at.len());
            lab.apply_columns(n, &lab.base[n].worn, &Choice::default(), &mut eq, &mut worn, [false; 2], None);
            let strike = lab.strike_of(n, &eq.at.iter().map(|x| x[SHEER_PCT]).collect::<Vec<_>>());
            lab.base[n].strike = strike;
            let kit = lab.a.self_kit(&lab.r, n, &None, &lab.base[n].times);
            let level = lab.level_of(n, kit, lab.a.actors[n].build.mindscape, true);
            lab.base[n].level = Arc::new(level);
        }
        lab
    }
}
