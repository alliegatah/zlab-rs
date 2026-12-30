use crate::vector::*;
use crate::*;

#[derive(Clone)]
pub struct GainPoint {
    pub t: f64,
    pub impact: f64,
    pub ratio: f64,
    pub on: bool,
    pub flat: f64,
}

#[derive(Clone)]
pub struct GainRead {
    pub points: Vec<GainPoint>,
    pub expiry: f64,
    pub buff: f64,
    pub shift: f64,
}

impl GainRead {
    pub fn at(&self, t: f64) -> Option<(f64, f64)> {
        if t < self.points[0].t - 0.000001 {
            return None;
        }
        let mut lo = 0;
        let mut hi = self.points.len() - 1;
        while lo < hi {
            let m = (lo + hi).div_ceil(2);
            if self.points[m].t <= t + 0.000001 {
                lo = m;
            } else {
                hi = m - 1;
            }
        }
        let p = &self.points[lo];
        if t - p.t > self.expiry {
            return None;
        }
        let next = p.ratio + (if p.on { self.buff } else { 0.0 });
        Some((p.impact, ((p.impact - p.flat) / (1.0 + p.ratio) + self.shift) * (1.0 + next) + p.flat))
    }
}

impl Analysis {
    fn held_spans(&self, name: &str, who: usize) -> Vec<BuffSpan> {
        let Some(spans) = &self.team.events.spans else {
            return Vec::new();
        };
        spans
            .iter()
            .filter(|&s| s.stat.is_empty() && self.team.events.buffs[s.n].modifier == name && self.cast.same(s.holder, who))
            .cloned()
            .collect::<Vec<_>>()
    }
}

impl Lab {
    fn gain_read(&self, n: usize, e: &KitEffect, choice: &Choice, shift: f64) -> Option<GainRead> {
        let g = e.gain.clone()?;
        let me = &self.a.actors[n];
        let rows = self.a.report.rows.as_slice();
        let windows = self.a.held_spans(&g.window, me.who);
        if windows.is_empty() {
            return None;
        }
        let buffs: Vec<BuffSpan> = if g.engine_log.is_empty() { Vec::new() } else { self.a.held_spans(&g.engine_log, me.who) };
        let old = self.buff_value(&g, me.build.engine, 1, me.class);
        let mut new = old;
        if let Some(id) = choice.engine {
            new = self.buff_value(&g, id, choice.refine.unwrap_or(1), me.class);
        }
        let mut hits = me.hits.iter().copied().filter(|&i| self.a.is_own_stat_hit(i, me.who)).collect::<Vec<_>>();
        hits.sort_by(|&x, &y| up(rows[x].ms(), rows[y].ms()));
        let has_live = hits.iter().any(|&i| rows[i].daze_requested.is_some() && rows[i].daze_impact.is_some());
        let live = self.a.live_impacts(&hits);
        let mut shown: Vec<f64> = Vec::new();
        for &i in &hits {
            if let Some(v) = rows[i].impact {
                shown.push(v);
            }
        }
        let base = middle(shown).unwrap_or(0.0);
        if base <= 0.0 {
            return None;
        }
        let mut points: Vec<GainPoint> = Vec::new();
        for w in &windows {
            let mut k: f64 = 0.0;
            for j in 0..hits.len() {
                let h = &rows[hits[j]];
                let t = h.ms();
                if t < w.start - 0.000001 || t >= w.end - 0.000001 {
                    continue;
                }
                k += 1.0;
                let on = buffs.iter().any(|r| r.start <= t + 0.000001 && t < r.end - 0.000001);
                if has_live {
                    let Some(v) = live[j] else {
                        continue;
                    };
                    let flat = kv(&h.attacker_stats, "Actor_BreakStunDelta").unwrap_or(0.0);
                    let screen = if h.impact.unwrap_or(0.0) > 0.0 { h.impact.unwrap_or(0.0) } else { base };
                    points.push(GainPoint {
                        t,
                        impact: v,
                        ratio: kv(&h.attacker_stats, "Actor_BreakStunRatio").unwrap_or_else(|| (v - flat) / screen - 1.0),
                        on,
                        flat,
                    });
                } else {
                    let ratio = (if on { old } else { 0.0 }) + g.max.min(g.per_hit * k);
                    points.push(GainPoint { t, impact: base * (1.0 + ratio), ratio, on, flat: 0.0 });
                }
            }
        }
        if points.is_empty() {
            return None;
        }
        points.sort_by(|x, y| up(x.t, y.t));
        Some(GainRead { points, expiry: if g.duration > 0.0 { g.duration * 1000.0 } else { f64::INFINITY }, buff: new - old, shift })
    }

    fn buff_value(&self, g: &ImpactAtGain, engine: usize, refine: usize, class: Class) -> f64 {
        if g.engine == 0 || engine != g.engine {
            return 0.0;
        }
        let Some(e) = self.r.engine_effect(engine, refine, class) else {
            return 0.0;
        };
        for l in &e.lines {
            if l.stat == "impactPct" && l.trigger.is_some() {
                return l.value;
            }
        }
        0.0
    }
}

#[derive(Clone)]
pub struct WindowCounts {
    pub counts: Vec<f64>,
    pub why: String,
}

impl Lab {
    fn kit_window(&self, e: &KitEffect, owner: usize, target: usize, value: f64) -> Option<WindowCounts> {
        let a = &self.a;
        let me = &a.actors[target];
        if let Some(s) = &a.team.events.spans
            && !s.is_empty()
        {
            if !e.spans {
                return None;
            }
            let c = a.kit_spans(e, a.actors[owner].who, &me.hits)?;
            if !c.iter().any(|&n| n != 0.0) {
                return None;
            }
            return Some(WindowCounts {
                counts: c,
                why: "estimated: read from the buff stretches (this log names no buff sources), at the formula amount".to_string(),
            });
        }
        let bucket = e.bucket?;
        if !e.read_steps || bucket == ATK_PCT || value <= 0.0 {
            return None;
        }
        let (column, scale) = step_column(bucket, 0.0)?;
        let u = value * scale;
        let series = a.step_series(&me.hits, me.who).into_iter().filter(|&i| a.report.rows[i].column(column).is_some()).collect::<Vec<_>>();
        if series.len() < 2 {
            return None;
        }
        let mut others: Vec<Step> = Vec::new();
        let screen = self.base[target].worn.screen[0];
        for m in 0..a.actors.len() {
            for x in &self.base[m].pairs {
                if (m == owner && x.id == e.id) || x.output != e.output {
                    continue;
                }
                if !(x.scope == KitScope::Team || (x.scope == KitScope::Teammates && m != target) || (x.scope == KitScope::Own && m == target)) {
                    continue;
                }
                let v = x.value(self.base[m].played.at[x.input.at()]).unwrap_or(0.0);
                if v > 0.0 {
                    others.push(Step { column, u: v * scale, n: x.instances });
                }
            }
            let mut lines: Vec<Line> = Vec::new();
            if m == target {
                for o in [self.base[m].worn.engine.clone(), self.base[m].worn.four.clone()] {
                    if let Some(x) = &o {
                        for l in x.windowed() {
                            lines.push(l.clone());
                        }
                    }
                }
            } else {
                for s in &self.base[m].squad {
                    for l in &s.effect.lines {
                        if l.scope != Scope::Enemy {
                            lines.push(l.clone());
                        }
                    }
                }
            }
            for l in &lines {
                if let Some(s) = l.step(screen)
                    && s.column == column
                {
                    others.push(s);
                }
            }
        }
        if others.iter().any(|o| same_step(o.u, u)) {
            return None;
        }
        let path = a.read_steps(&series, column, u, e.instances.max(1.0) as usize, &others, &None).path?;
        Some(WindowCounts {
            counts: a.counts_at(&me.hits, &series, &path, &None),
            why: format!(
                "estimated: read from {}'s {} steps (this log names no buff sources), at the formula amount",
                a.cast.names[me.who],
                if column == Column::Atk { "ATK" } else { column.text() }
            ),
        })
    }
}

#[derive(Clone)]
pub struct KitCtx {
    pub owner: usize,
    pub choice: Choice,
    pub pairs: Vec<KitPair>,
    pub io: Inputs,
    pub times: Vec<f64>,
}

impl Lab {
    pub fn kit_ctx(&self, owner: usize, choice: &Choice) -> KitCtx {
        let me = &self.a.actors[owner];
        let b = &self.base[owner];
        let built = me.build.with(choice);
        let worn = Worn::of(&built, &self.r, me.class);
        let mut pairs = self.a.kit_pairs(&self.r, owner, &Some(choice.clone()));
        pairs.retain(|p| p.e.scope != KitScope::Own);
        KitCtx { owner, choice: choice.clone(), pairs, io: self.r.inputs(&me.build, &b.worn, &b.played, &Some((built, worn))), times: b.times.clone() }
    }

    fn combat_atk_at(&self, n: usize) -> Vec<(f64, f64)> {
        let mut out = self.a.own_hits(n).into_iter().map(|i| (self.a.report.rows[i].ms(), self.a.combat[i][0])).collect::<Vec<_>>();
        out.sort_by(|&x, &y| up(x.0, y.0));
        out
    }
}

fn atk_at(list: &[(f64, f64)], t: f64) -> f64 {
    if list.is_empty() {
        return 0.0;
    }
    let mut k = 0;
    for i in 0..list.len() {
        if list[i].0 <= t + 0.000001 {
            k = i;
        }
    }
    list[k].1
}
impl Lab {
    pub fn kit_ext(&self, ctx: &[KitCtx], target: usize) -> Buckets {
        let me = &self.a.actors[target];
        let mut out = Buckets::zero(me.hits.len());
        let sourced = me.hits.iter().any(|&i| !self.a.report.rows[i].attacker_stat_sources.is_empty());
        for c in ctx {
            for p in &c.pairs {
                if p.e.scope == KitScope::Teammates && c.owner == target {
                    continue;
                }
                self.kit_pair_ext(c, p, target, sourced, &mut out);
            }
        }
        out
    }

    pub fn kit_pair_ext(&self, c: &KitCtx, p: &KitPair, target: usize, sourced: bool, out: &mut Buckets) {
        let a = &self.a;
        let rows = a.report.rows.as_slice();
        let me = &a.actors[target];
        let owner = &a.actors[c.owner];
        let e = &p.e;
        if e.output == "refringeCoeff" || e.output == "none" {
            return;
        }
        if (!e.target.is_empty() && !e.target.contains(&me.class)) || e.not_target.contains(&me.class) {
            return;
        }
        let source = format!("{}: {}", a.cast.names[owner.who], e.label);
        let mut old = p.old.clone();
        if p.changed
            && p.old.is_some()
            && let Some(x) = &p.new
            && x.by_mindscape
        {
            old = Some(x.clone());
        }
        let x_old = c.io.old[e.input.at()];
        let x_new = c.io.new[e.input.at()];
        let hit_out = e.is_hit_output();
        if me.class == Class::Bangboo && e.output != "windTaken" && (hit_out || (e.hits.is_some() && e.always) || !sourced) {
            return;
        }
        let flat_out = e.output == "baseFlat";
        let was: Option<f64> = if let Some(x) = &old { x.value(x_old) } else { Some(0.0) };
        let now: Option<f64> = if let Some(x) = &p.new { x.value(x_new) } else { Some(0.0) };
        if was.is_none() || now.is_none() || (e.bucket.is_none() && !hit_out && !flat_out) {
            out.unread.push(Note { source: source.clone(), why: format!("{} not available", e.input.text()), text: String::new(), line: String::new() });
            return;
        }
        let fo = was.unwrap_or(0.0);
        let fun = now.unwrap_or(0.0);
        let mut gain: Option<GainRead> = None;
        if e.input == KitInput::Impact {
            let mut shift: f64 = 0.0;
            if let Some(q) = x_new
                && let Some(w) = x_old
            {
                shift = q - w;
            }
            gain = self.gain_read(c.owner, e, &c.choice, shift);
        }
        let named = !e.logs.is_empty() && sourced;
        let mut dx: f64 = 0.0;
        if let Some(q) = x_new
            && let Some(w) = x_old
        {
            dx = q - w;
        }
        let inverted = e.invert && named && p.old.is_some();
        if gain.is_none() && abs(fun - fo) < 0.000000001 && !(inverted && abs(dx) > 0.000000000001) {
            return;
        }
        let mut crit_shift: f64 = 0.0;
        if p.changed
            && let Some(x) = &p.old
            && let Some(y) = &p.new
        {
            crit_shift = y.crit_dmg - x.crit_dmg;
        }
        if e.output == "windTaken" {
            if !self.cols.windswept {
                out.unread.push(Note {
                    source: source.clone(),
                    why: "not priced: this log has no windswept_taken_multiplier".to_string(),
                    text: String::new(),
                    line: String::new(),
                });
                return;
            }
            for i in 0..me.hits.len() {
                if !rows[me.hits[i]].takes_windswept() {
                    continue;
                }
                if !self.cols.target_names || fo <= 0.0 {
                    out.at[i][WIND_TAKEN] += fun - fo;
                } else if let Some(l) = a.target_amount(me.hits[i], &e.logs[0], "WindDirectDamageTakeRatio", owner.who) {
                    out.at[i][WIND_TAKEN] += l * (fun / fo - 1.0);
                }
            }
            return;
        }
        let unit = me
            .hits
            .iter()
            .copied()
            .map(|i| {
                if !a.keys[i].own_unit {
                    1.0
                } else if c.owner == target {
                    e.own_unit.unwrap_or(0.0)
                } else {
                    0.0
                }
            })
            .collect::<Vec<_>>();
        let mut scale: f64 = 1.0;
        if p.old.is_some() && !e.logs.is_empty() {
            scale = self.r.logged_scale(owner, &e.logs[0]);
        }
        let times = Some(c.times.clone());
        if e.hits.is_some() && e.always && !named && !flat_out {
            let cd: Option<f64> = if e.output == "anomalyCritRate" { a.logged_anomaly_crit(&e.hits, &me.hits, &times) } else { None };
            let mut seen = false;
            for i in 0..me.hits.len() {
                let row = me.hits[i];
                if !a.kit_hit(&e.hits, row, &times) {
                    continue;
                }
                seen = true;
                if let Some(k) = e.bucket
                    && !hit_out
                {
                    out.at[i][bucket_on(k, &rows[row])] += (fun - fo) * unit[i] * scale;
                    continue;
                }
                if unit[i] == 0.0 {
                    continue;
                }
                let r = e.hit_ratio(fo, fun, cd, crit_shift, &rows[row]);
                if r > 0.0 {
                    out.at[i][LN_SCALE] += r.ln();
                }
            }
            if seen && !e.assumes.is_empty() {
                out.unread.push(Note { source: source.clone(), why: format!("assumed {}", e.assumes), text: String::new(), line: String::new() });
            }
            return;
        }
        let absent = if sourced { "not named in this log" } else { "not priced: this log names no buff sources" };
        if (hit_out || flat_out) && !named {
            if flat_out || e.named_only {
                out.unread.push(Note { source: source.clone(), why: absent.to_string(), text: String::new(), line: String::new() });
            }
            return;
        }
        let bucket = e.bucket.unwrap_or(LN_SCALE);
        if let Some(g) = &gain
            && !sourced
            && p.old.is_some()
            && let Some(spec) = &e.gain
            && let Some(spans) = &a.team.events.spans
        {
            let held = spans
                .iter()
                .filter(|&s| s.stat.is_empty() && a.team.events.buffs[s.n].modifier == e.logs[0] && a.is_caster(a.team.events.buffs[s.n].caster, owner.who))
                .cloned()
                .collect::<Vec<_>>();
            if !held.is_empty() {
                let m = self.r.logged_scale(owner, &e.logs[0]);
                let cap = if spec.max_stacks > 0.0 { spec.max_stacks } else { f64::INFINITY };
                for i in 0..me.hits.len() {
                    let row = me.hits[i];
                    if !a.kit_hit(&e.hits, row, &times) {
                        continue;
                    }
                    let t = rows[row].ms();
                    let mut n: f64 = 0.0;
                    for s in &held {
                        if s.start <= t + 0.000001 && t < s.end - 0.000001 && a.cast.same(s.holder, a.info[row].who) {
                            n += 1.0;
                        }
                    }
                    n = cap.min(n);
                    if n == 0.0 {
                        continue;
                    }
                    let Some((v0, v1)) = g.at(t) else {
                        continue;
                    };
                    out.at[i][bucket_on(bucket, &rows[row])] += n * m * (value_or_zero(&p.new, v1) - value_or_zero(&old, v0)) * unit[i];
                }
                let how = if spec.estimated.is_empty() {
                    "the stacks from the buff stretches, the owner's Impact at each gain from its window's stretches".to_string()
                } else {
                    spec.estimated.clone()
                };
                out.unread.push(Note {
                    source: source.clone(),
                    why: format!("estimated: {how} (this log names no buff sources)"),
                    text: String::new(),
                    line: String::new(),
                });
                return;
            }
        }
        if e.named_only && !named {
            out.unread.push(Note { source: source.clone(), why: absent.to_string(), text: String::new(), line: String::new() });
            return;
        }
        if !sourced
            && !e.logs.is_empty()
            && let Some(x) = &p.old
            && let Some(w) = self.kit_window(x, c.owner, target, fo)
        {
            for i in 0..me.hits.len() {
                out.at[i][bucket_on(bucket, &rows[me.hits[i]])] += w.counts[i] * (fun - fo) * unit[i] * scale;
            }
            out.unread.push(Note { source: source.clone(), why: w.why.clone(), text: String::new(), line: String::new() });
            return;
        }
        if !named {
            for i in 0..me.hits.len() {
                out.at[i][bucket_on(bucket, &rows[me.hits[i]])] += (fun - fo) * unit[i] * scale;
            }
            out.unread.push(Note {
                source: source.clone(),
                why: if sourced {
                    "assumed up on every hit (no log name to measure it by)".to_string()
                } else {
                    "assumed up on every hit (this log names no buff sources)".to_string()
                },
                text: String::new(),
                line: String::new(),
            });
            return;
        }
        let Some(first) = &p.old else {
            out.unread.push(Note {
                source: source.clone(),
                why: "not in the run (Mindscape), window unknown".to_string(),
                text: String::new(),
                line: String::new(),
            });
            return;
        };
        if inverted
            && gain.is_none()
            && !hit_out
            && !flat_out
            && let Some(x) = &old
            && let Some(op) = self.inverted(c.owner, p, x, x_old, target)
        {
            let mut d = Columns::zero(me.hits.len());
            op.add(&mut d, c.io.moved(e.input));
            for i in 0..me.hits.len() {
                for k in 0..BUCKETS {
                    out.at[i][k] += d.get(i, k);
                }
            }
            return;
        }
        let mut reach = e.hits.clone();
        if let Some(r) = &reach {
            let mut any_time = r.clone();
            any_time.after_owner_hit = None;
            reach = Some(any_time);
        }
        let mut cd: Option<f64> = None;
        let mut rate_shift: f64 = 0.0;
        if e.output == "anomalyCritRate" {
            cd = a.logged_anomaly_crit(&e.hits, &me.hits, &times);
            if let Some(x) = &p.new {
                rate_shift += x.uncapped(x_new);
            }
            if let Some(x) = &old {
                rate_shift -= x.uncapped(x_old);
            }
        }
        let mut logged_flat: f64 = 0.0;
        if let Some(f) = first.logged_flat
            && owner.build.mindscape >= f.1
        {
            logged_flat = f.0;
        }
        let invert_scale = if inverted { self.r.logged_scale(owner, &first.logs[0]) } else { 1.0 };
        let combat: Vec<(f64, f64)> = if inverted && e.input == KitInput::Atk { self.combat_atk_at(c.owner) } else { Vec::new() };
        let log = a.kit_log(first, owner.who);
        for i in 0..me.hits.len() {
            let row = me.hits[i];
            let h = &rows[row];
            if !a.kit_hit(&reach, row, &None) {
                continue;
            }
            let Some(l) = a.logged_kit(&log, row) else {
                continue;
            };
            let mut v0 = fo;
            let mut v1 = fun;
            let mut at: Option<(f64, f64)> = None;
            if let Some(g) = &gain {
                at = g.at(h.ms());
            }
            if let Some(x) = at {
                v0 = value_or_zero(&old, x.0);
                v1 = value_or_zero(&p.new, x.1);
            } else if inverted
                && let Some(x) = &old
                && let Some(q) = x.input_at(l, invert_scale, x_old)
            {
                v0 = x.value(Some(q)).unwrap_or(0.0);
                v1 = value_or_zero(&p.new, q + (if e.input == KitInput::Atk { c.io.screen[0] * (1.0 + atk_at(&combat, h.ms())) } else { dx }));
            }
            if flat_out {
                let base = h.base_damage.unwrap_or(0.0);
                if base > 0.0 && v0 > 0.0 {
                    let r = 1.0 + l * (v1 / v0 - 1.0) / base;
                    if r > 0.0 {
                        out.at[i][LN_SCALE] += r.ln();
                    }
                }
            } else if hit_out {
                let next = if e.output == "anomalyCritRate" {
                    l + rate_shift
                } else if v0 > 0.0 {
                    l * v1 / v0
                } else {
                    l
                };
                let r = e.hit_ratio(l, next, cd, crit_shift, h);
                if r > 0.0 {
                    out.at[i][LN_SCALE] += r.ln();
                }
            } else if logged_flat != 0.0 {
                if v0 + logged_flat > 0.0 {
                    out.at[i][bucket_on(bucket, h)] += l * (v1 - v0) / (v0 + logged_flat);
                }
            } else if v0 > 0.0 {
                out.at[i][bucket_on(bucket, h)] += l * (v1 / v0 - 1.0);
            }
        }
    }
}

pub struct Inverted {
    e: Option<KitEffect>,
    from: Vec<f64>,
    per: Vec<f64>,
    pub pours: Pours,
}

impl Inverted {
    pub fn add(&self, d: &mut Columns, moved: f64) {
        let mut worth = lane(d.n, 0.0);
        if let Some(e) = &self.e {
            let (curve, moved) = (Curve::of(e), Many::all(moved));
            for i in (0..worth.len()).step_by(WIDE) {
                curve.at(Many::read(&self.from, i) + Many::read(&self.per, i) * moved).write(&mut worth, i);
            }
        }
        self.pours.add(d, &worth);
    }
}

impl Inputs {
    pub fn moved(&self, input: KitInput) -> f64 {
        if input == KitInput::Atk {
            return self.screen[0];
        }
        self.new[input.at()].zip(self.old[input.at()]).map_or(0.0, |(q, w)| q - w)
    }
}

impl Lab {
    pub fn inverted(&self, owner: usize, p: &KitPair, old: &KitEffect, was: Option<f64>, target: usize) -> Option<Inverted> {
        let a = &self.a;
        let (me, from, e, first) = (&a.actors[target], &a.actors[owner], &p.e, p.old.as_ref()?);
        let bucket = e.bucket?;
        let count = me.hits.len();
        let scale = self.r.logged_scale(from, &first.logs[0]);
        let logged_flat = first.logged_flat.filter(|f| from.build.mindscape >= f.1).map_or(0.0, |f| f.0);
        let combat = if e.input == KitInput::Atk { self.combat_atk_at(owner) } else { Vec::new() };
        let fo = old.value(was)?;
        let log = a.kit_log(first, from.who);
        let mut out = Inverted { e: p.new.clone(), from: lane(count, 0.0), per: lane(count, 0.0), pours: Pours::default() };
        let reach = e.hits.clone().map(|r| KitHits { after_owner_hit: None, ..r });
        for (i, &row) in me.hits.iter().enumerate() {
            if !a.kit_hit(&reach, row, &None) {
                continue;
            }
            let Some(l) = a.logged_kit(&log, row) else {
                continue;
            };
            let h = &a.report.rows[row];
            let mut v0 = fo;
            if let Some(q) = old.input_at(l, scale, was) {
                v0 = old.value(Some(q)).unwrap_or(0.0);
                out.from[i] = q;
                out.per[i] = if e.input == KitInput::Atk { 1.0 + atk_at(&combat, h.ms()) } else { 1.0 };
            }
            let to = bucket_on(bucket, h);
            if logged_flat != 0.0 {
                if v0 + logged_flat > 0.0 {
                    let k = l / (v0 + logged_flat);
                    out.pours.set(count, i, to, k, -k * v0);
                }
            } else if v0 > 0.0 {
                out.pours.set(count, i, to, l / v0, -l);
            }
        }
        Some(out)
    }
}

fn value_or_zero(e: &Option<KitEffect>, x: f64) -> f64 {
    if let Some(k) = e { k.value(Some(x)).unwrap_or(0.0) } else { 0.0 }
}
impl Registry {
    pub fn logged_scale(&self, m: &Actor, name: &str) -> f64 {
        let mut out: f64 = 1.0;
        let Some(rec) = self.mindscapes.get(&m.id) else {
            return out;
        };
        for k in rec.between(0, m.build.mindscape) {
            if let Some(level) = &rec.levels[k] {
                for l in &level.lines {
                    if l.recipe == "scaleLogged" && l.a.name == name && l.a.factor != 0.0 {
                        out *= l.a.factor;
                    }
                }
            }
        }
        out
    }
}
