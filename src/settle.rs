use crate::vector::*;
use crate::*;
use std::sync::Arc;

#[derive(Clone, Default)]
pub struct Level {
    pub from: usize,
    pub to: usize,
    pub same: bool,
    pub kit: SelfKit,
    pub plan: KitPlan,
    #[cfg(feature = "mindscapes")]
    pub ms: MsOwn,
    pub at: Sparse,
    #[cfg(feature = "mindscapes")]
    pub changes: Vec<(usize, HitChange)>,
    pub crit: Option<CritLanes>,
    pub scars: Option<Scars>,
}

#[derive(Clone)]
pub struct FlatHit {
    pub i: usize,
    pub old: f64,
    pub base: f64,
    pub known: f64,
    pub readable: bool,
    pub mate: Option<FlatMate>,
    pub mate_at: Option<usize>,
}

#[derive(Clone)]
pub struct Pour {
    bucket: usize,
    slope: Vec<f64>,
    start: Vec<f64>,
}

#[derive(Clone, Default)]
pub struct Pours(Vec<Pour>);

impl Pours {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn set(&mut self, count: usize, i: usize, bucket: usize, slope: f64, start: f64) {
        let at = self.0.iter().position(|x| x.bucket == bucket).unwrap_or(self.0.len());
        if at == self.0.len() {
            self.0.push(Pour { bucket, slope: lane(count, 0.0), start: lane(count, 0.0) });
        }
        self.0[at].slope[i] = slope;
        self.0[at].start[i] = start;
    }

    pub fn add(&self, d: &mut Columns, worth: &[f64]) {
        for x in &self.0 {
            let to = d.of_mut(x.bucket);
            let n = to.len();
            assert!(n.is_multiple_of(WIDE) && worth.len() >= n && x.slope.len() >= n && x.start.len() >= n);
            let (tp, wp, sp, bp) = (to.as_mut_ptr(), worth.as_ptr(), x.slope.as_ptr(), x.start.as_ptr());
            for i in (0..n).step_by(WIDE) {
                unsafe {
                    let v = Many::read_ptr(wp, i).fmadd(Many::read_ptr(sp, i), Many::read_ptr(bp, i));
                    (Many::read_ptr(tp, i) + v).write_ptr(tp, i);
                }
            }
        }
    }
}

pub struct Curve {
    above: Many,
    per: Many,
    rate: Many,
    flat: Many,
    times: Many,
    cap: Many,
    least: Many,
    below: Many,
    whole: bool,
}

impl Curve {
    pub fn of(e: &KitEffect) -> Curve {
        Curve {
            above: Many::all(e.above),
            per: Many::all(e.per),
            rate: Many::all(e.rate),
            flat: Many::all(e.flat),
            times: Many::all(e.multiplier),
            cap: Many::all(e.cap.unwrap_or(f64::INFINITY)),
            least: Many::all(e.at_least.map_or(f64::NEG_INFINITY, |x| x - 0.000000001)),
            below: Many::all(e.below),
            whole: e.whole_steps,
        }
    }

    #[inline(always)]
    pub fn at(&self, x: Many) -> Many {
        let mut steps = (x - self.above).max(Many::all(0.0)) / self.per;
        if self.whole {
            steps = (steps + Many::all(0.000000001)).floor();
        }
        x.below(self.least, self.below, (self.flat + self.rate * steps).min(self.cap) * self.times)
    }
}

#[derive(Clone)]
struct KitOp {
    pair: usize,
    input: KitInput,
    from: Vec<f64>,
    impact: Vec<f64>,
    pours: Pours,
    flats: Vec<(usize, usize, f64, f64)>,
    hits: Vec<(usize, f64)>,
}

#[derive(Clone, Default)]
pub struct KitPlan {
    #[cfg(feature = "mindscapes")]
    pub ups: Vec<Option<KitUp>>,
    pub flats: Vec<FlatHit>,
    pub init: Vec<(usize, f64)>,
    pub init_assumed: Vec<(usize, usize)>,
    pub hp_estimated: bool,
    ops: Vec<KitOp>,
    combat: [Vec<f64>; 3],
    stacks: Vec<usize>,
    #[cfg(feature = "mindscapes")]
    levelled: bool,
    windy: Vec<(usize, f64)>,
    linked: Vec<usize>,
}

impl KitInput {
    fn is_initial(self) -> bool {
        self.at() >= KitInput::InitCritRate.at() && self != KitInput::InitPen
    }
}

#[derive(Clone)]
pub struct SelfInputs {
    pub initial: [Option<f64>; 20],
    pub initial_new: [Option<f64>; 20],
    pub mastery: f64,
    pub impact: f64,
}

impl Lab {
    pub fn played_initial(&self, n: usize) -> [Option<f64>; 20] {
        let b = &self.base[n];
        let mut out = b.played.at;
        for x in [(KitInput::InitAtk, 0), (KitInput::InitHp, 1), (KitInput::InitDef, 2)] {
            if out[x.0.at()].is_none() {
                out[x.0.at()] = Some(b.worn.screen[x.1]);
            }
        }
        out
    }

    pub fn self_inputs(&self, n: usize, io: &Inputs, moved: Option<(Resources, Resources)>) -> SelfInputs {
        let mut s = SelfInputs { initial: self.played_initial(n), initial_new: io.new, mastery: 0.0, impact: 0.0 };
        for x in [(KitInput::InitAtk, 0), (KitInput::InitHp, 1), (KitInput::InitDef, 2)] {
            s.initial_new[x.0.at()] = Some(s.initial[x.0.at()].unwrap_or(0.0) + io.screen[x.1]);
        }
        if let Some((r0, r1)) = moved {
            s.mastery = r1.am - r0.am;
            s.impact = r1.impact - r0.impact;
        }
        s
    }

    fn kit_input(&self, input: KitInput, i: usize, impact: Option<f64>, initial: &[Option<f64>; 20], hp_estimated: &mut bool) -> (Option<f64>, bool, f64) {
        let h = &self.a.report.rows[i];
        match input {
            KitInput::CritRate => (h.crit_rate_pct.map(|x| x / 100.0), true, 0.0),
            KitInput::CritDmg => (h.crit_dmg_pct.map(|x| x / 100.0), true, 0.0),
            KitInput::PenRatio => (h.pen_ratio_pct.map(|x| x / 100.0), true, 0.0),
            KitInput::Ap => (h.anomaly_proficiency, true, 0.0),
            KitInput::Am => (h.anomaly_mastery, h.anomaly_mastery.is_some(), 0.0),
            KitInput::Impact => {
                let Some(v) = impact else {
                    return (None, false, 0.0);
                };
                let ratio = kv(&h.attacker_stats, "Actor_BreakStunRatio").unwrap_or_else(|| {
                    let flat = kv(&h.attacker_stats, "Actor_BreakStunDelta").unwrap_or(0.0);
                    let shown = h.impact.unwrap_or(0.0);
                    if shown > 0.0 { (v - flat) / shown - 1.0 } else { 0.0 }
                });
                (Some(v), true, 1.0 + ratio)
            }
            KitInput::Atk => (h.atk, true, 0.0),
            KitInput::Def => (h.def, h.def.is_some(), 0.0),
            KitInput::Hp => {
                if h.hp.is_none() {
                    *hp_estimated = true;
                }
                (h.hp.or(initial[KitInput::InitHp.at()]), true, 0.0)
            }
            KitInput::Mate => (Some(1.0), true, 0.0),
            KitInput::Sheer => (h.sheer_force, true, 0.0),
            _ if input.is_initial() => (initial[input.at()], true, 0.0),
            _ => (None, false, 0.0),
        }
    }

    fn kit_plan(&self, n: usize, kit: &SelfKit) -> KitPlan {
        let me = &self.a.actors[n];
        let b = &self.base[n];
        let rows = self.a.report.rows.as_slice();
        let hits = me.hits.as_slice();
        let count = hits.len();
        let mut out = KitPlan {
            #[cfg(feature = "mindscapes")]
            ups: kit.pairs.iter().map(|p| if p.old.is_none() && !p.e.always { self.kit_up(n, &p.e) } else { None }).collect(),
            combat: std::array::from_fn(|_| lane(count, 1.0)),
            stacks: (0..kit.pairs.len())
                .filter(|&k| {
                    let p = &kit.pairs[k];
                    p.e.output == "critStacks" && p.old.is_some() && p.new.is_some() && p.e.crit_stat.is_some()
                })
                .collect(),
            #[cfg(feature = "mindscapes")]
            levelled: kit.pairs.iter().any(|p| p.e.output == "baseFlat" && p.new.as_ref().is_some_and(|e| e.by_mindscape)),
            windy: (0..count).filter(|&i| rows[hits[i]].takes_windswept()).map(|i| (i, rows[hits[i]].windswept_taken_mult.unwrap_or(1.0))).collect(),
            linked: (0..count).filter(|&i| b.links[i].is_some()).collect(),
            ..Default::default()
        };
        for (k, p) in kit.pairs.iter().enumerate() {
            if p.e.output != "initialAtk" {
                continue;
            }
            let start = me.start.as_ref().map_or(0.0, |s| s.atk.unwrap_or(0.0));
            let mut assumed = 0;
            for i in 0..count {
                let h = &rows[hits[i]];
                if h.is_anomaly || !self.a.kit_hit(&p.e.hits, hits[i], &None) {
                    continue;
                }
                if start <= 0.0 {
                    assumed += 1;
                }
                if b.strike.takes_init[i] {
                    let live = h.atk.unwrap_or(0.0);
                    out.init.retain(|x| x.0 != i);
                    out.init.push((i, if start > 0.0 && live > 0.0 { live / start } else { 1.0 }));
                }
            }
            if assumed > 0 {
                out.init_assumed.push((k, assumed));
            }
        }
        let times = Some(b.times.clone());
        let impacts = self.a.live_impacts(hits);
        let live = live_direct(rows, hits);
        let at = (0..count).map(|i| if rows[hits[i]].is_anomaly { live[i].unwrap_or(i) } else { i }).collect::<Vec<_>>();
        for i in 0..count {
            for k in 0..3 {
                out.combat[k][i] = 1.0 + self.a.combat[hits[at[i]]][k];
            }
        }
        let initial = self.played_initial(n);
        let mut named: Vec<Option<f64>> = vec![None; count];
        let mut slot: Vec<Option<usize>> = vec![None; count];
        for (k, p) in kit.pairs.iter().enumerate() {
            let e = &p.e;
            let base_flat = e.output == "baseFlat";
            if (e.bucket.is_none() && !base_flat && !e.is_hit_output()) || (e.input == KitInput::Mate && kit.mates[k].is_none()) {
                continue;
            }
            let mut op =
                KitOp { pair: k, input: e.input, from: lane(count, 0.0), impact: Vec::new(), pours: Pours::default(), flats: Vec::new(), hits: Vec::new() };
            if e.input == KitInput::Impact {
                op.impact = lane(count, 0.0);
            }
            for i in 0..count {
                let h = &rows[hits[i]];
                if (e.bucket.is_some_and(is_snapshot) && b.links[i].is_some())
                    || !self.a.kit_hit(&e.hits, hits[i], &times)
                    || (p.old.is_none() && e.up_uncrit && h.crit)
                {
                    continue;
                }
                let (from, moves, impact) = self.kit_input(e.input, hits[at[i]], impacts[at[i]], &initial, &mut out.hp_estimated);
                let fo = if let Some(x) = &p.old {
                    let Some(v) = x.value(from) else {
                        continue;
                    };
                    v
                } else {
                    0.0
                };
                if p.new.is_some() && !moves {
                    continue;
                }
                op.from[i] = from.unwrap_or(0.0);
                if e.input == KitInput::Impact {
                    op.impact[i] = impact;
                }
                let Some(raw) = e.bucket else {
                    if !e.always {
                        continue;
                    }
                    let part = if base_flat && kit.seen[k] {
                        let Some(l) = kit.logged[k][i] else {
                            continue;
                        };
                        Some((l, true))
                    } else if e.named_only {
                        continue;
                    } else if base_flat && e.split {
                        let Some(s) = h.split_flat(0.0) else {
                            continue;
                        };
                        if let Some(m) = &kit.mates[k] {
                            let want = m.rate * self.mate_stat(m.n, m.sheer, h).unwrap_or(0.0);
                            if want <= 0.0 || abs(s.flat - want) > 0.02 * want {
                                continue;
                            }
                        }
                        Some((s.flat, true))
                    } else if base_flat {
                        Some((fo, false))
                    } else {
                        None
                    };
                    let Some((flat, is_named)) = part else {
                        op.hits.push((i, fo));
                        continue;
                    };
                    let at = *slot[i].get_or_insert_with(|| {
                        out.flats.push(FlatHit { i, old: 0.0, base: 0.0, known: 0.0, readable: false, mate: None, mate_at: None });
                        out.flats.len() - 1
                    });
                    let f = &mut out.flats[at];
                    f.old += flat;
                    if !is_named {
                        op.flats.push((at, i, 1.0, 0.0));
                        continue;
                    }
                    op.flats.push(if fo > 0.0 { (at, i, flat / fo, 0.0) } else { (at, i, 0.0, flat) });
                    named[i] = Some(named[i].unwrap_or(0.0) + flat);
                    if let Some(m) = &kit.mates[k] {
                        f.mate = Some(FlatMate { mate: m.n, sheer: m.sheer, flat });
                        f.mate_at = self.a.latest_direct(&self.a.actors[m.n].hits, h.time_sec);
                    }
                    continue;
                };
                let (slope, start) = if let Some(s) = &kit.spans[k] {
                    (s[i], -s[i] * fo)
                } else if kit.seen[k] {
                    match kit.logged[k][i] {
                        Some(l) if fo > 0.0 => (l / fo, -l),
                        Some(l) if e.always && abs(l) < 0.000000001 => (1.0, -fo),
                        _ => continue,
                    }
                } else {
                    #[cfg(feature = "mindscapes")]
                    let up = out.ups[k].as_ref().filter(|u| u.unread.is_empty());
                    #[cfg(not(feature = "mindscapes"))]
                    let up: Option<&()> = None;
                    if let Some(u) = up {
                        #[cfg(feature = "mindscapes")]
                        if !u.on[i] {
                            continue;
                        }
                        #[cfg(not(feature = "mindscapes"))]
                        let _ = u;
                        (1.0, -fo)
                    } else if !e.named_only && (e.always || kit.assumed[k]) {
                        (1.0, -fo)
                    } else {
                        continue;
                    }
                };
                let bucket = bucket_on(raw, h);
                op.pours.set(count, i, bucket, slope, start);
            }
            if !(op.pours.is_empty() && op.flats.is_empty() && op.hits.is_empty()) {
                out.ops.push(op);
            }
        }
        for f in out.flats.iter_mut() {
            let h = &rows[hits[f.i]];
            let split = h.split_flat(f.old);
            f.base = h.base_damage.unwrap_or(0.0);
            f.known = f.old;
            if let Some(s) = &split
                && s.from_modifiers
            {
                f.base = s.base;
                f.known = s.flat;
            }
            if let Some(v) = named[f.i] {
                f.known = v;
            }
            f.readable = (split.is_some() || named[f.i].is_some()) && f.base > 0.0 && f.known > 0.0 && f.known < f.base;
        }
        out
    }

    pub fn level_of(&self, n: usize, kit: SelfKit, to: usize, same: bool) -> Level {
        let me = &self.a.actors[n];
        let from = me.build.mindscape;
        let rows = self.a.report.rows.as_slice();
        #[cfg(feature = "mindscapes")]
        let ms = self.mindscape_own(n, to);
        let mut scar_hits: Vec<&Hit> = Vec::new();
        if !self.base[n].strike.scars.is_empty() {
            scar_hits = me.hits.iter().map(|&i| &rows[i]).collect();
            for i in 0..rows.len() {
                if rows[i].ours && rows[i].category == "MaimWound" && self.a.info[i].who != me.who && self.place[i].is_none_or(|at| at.0 != n) {
                    scar_hits.push(&rows[i]);
                }
            }
        }
        #[cfg(feature = "mindscapes")]
        let (at, changes, crit) = (
            ms.at.as_ref().map_or_else(Sparse::default, |x| Sparse::of_rows(x)),
            ms.changes.iter().enumerate().filter(|(_, c)| c.drop || c.copies > 0 || !c.riders.is_empty()).map(|(i, c)| (i, c.clone())).collect(),
            if ms.unforced.contains(&true) { Some(CritLanes::of(rows, &me.hits, me.class == Class::Armorer, &ms.unforced)) } else { None },
        );
        #[cfg(not(feature = "mindscapes"))]
        let (at, crit) = (Sparse::default(), None);
        Level {
            from,
            to,
            same,
            plan: self.kit_plan(n, &kit),
            kit,
            at,
            #[cfg(feature = "mindscapes")]
            changes,
            crit,
            scars: Scars::of(&scar_hits, &self.a.report.game_version, from, to),
            #[cfg(feature = "mindscapes")]
            ms,
        }
    }

    pub fn level(&self, n: usize, choice: &Choice) -> Arc<Level> {
        let me = &self.a.actors[n];
        let to = self.r.priced_mindscape(me, &Some(choice.clone()));
        let played = me.played_potential(&self.r);
        if to == me.build.mindscape && choice.priced_potential().unwrap_or(played) == played {
            return self.base[n].level.clone();
        }
        Arc::new(self.level_of(n, self.a.self_kit(&self.r, n, &Some(choice.clone()), &self.base[n].times), to, false))
    }

    pub fn settle(&self, n: usize, m: &mut Seat, s: &SelfInputs, notes: Option<&mut Vec<Note>>) {
        self.settle_hits(n, m, s, notes);
        self.window_shares_into(m);
    }

    fn settle_hits(&self, n: usize, m: &mut Seat, s: &SelfInputs, notes: Option<&mut Vec<Note>>) {
        let level = m.level.clone();
        let plan = &level.plan;
        let count = m.d.n;
        #[cfg(feature = "mindscapes")]
        match &level.ms.ratios {
            Some(x) => m.ratios[..count].copy_from_slice(x),
            None => m.ratios.fill(1.0),
        }
        #[cfg(not(feature = "mindscapes"))]
        m.ratios.fill(1.0);
        if m.d.uses(LN_SCALE) {
            for i in 0..count {
                let ln = m.d.get(i, LN_SCALE);
                if ln != 0.0 {
                    m.ratios[i] *= ln.exp();
                }
            }
            m.d.of_mut(LN_SCALE).fill(0.0);
        }
        m.flats.clear();
        m.flats.resize(plan.flats.len(), 0.0);
        let mut worth = std::mem::take(&mut m.worth);
        if !plan.ops.is_empty() && worth.len() != padded(count) {
            worth.resize(padded(count), 0.0);
        }
        for op in &plan.ops {
            let p = &level.kit.pairs[op.pair];
            let scalar = op.input == KitInput::Mate || op.input.is_initial();
            let next = if op.input == KitInput::Mate { Some(1.0) } else { s.initial_new[op.input.at()] };
            let still = level.same && scalar && (op.input == KitInput::Mate || next == s.initial[op.input.at()]);
            if still && op.flats.is_empty() {
                continue;
            }
            match &p.new {
                None => worth.fill(0.0),
                Some(e) if scalar => {
                    let Some(v) = e.value(next) else {
                        continue;
                    };
                    worth.fill(v);
                }
                Some(e) => self.kit_worth(op, e, m, s, &plan.combat, &mut worth),
            }
            op.pours.add(&mut m.d, &worth);
            for &(at, i, slope, start) in &op.flats {
                m.flats[at] += worth[i] * slope + start;
            }
            if op.hits.is_empty() {
                continue;
            }
            let mut shift: f64 = 0.0;
            if p.changed
                && let Some(x) = &p.old
                && let Some(y) = &p.new
            {
                shift = y.crit_dmg - x.crit_dmg;
            }
            for &(i, fo) in &op.hits {
                m.ratios[i] *= p.e.hit_ratio(fo, worth[i], level.kit.crit_dmg[op.pair], shift, &self.a.report.rows[self.a.actors[n].hits[i]]);
            }
        }
        m.worth = worth;
        if m.d.uses(WIND_TAKEN) {
            let mut under = false;
            for &(i, w) in &plan.windy {
                let mut add = m.d.get(i, WIND_TAKEN);
                if w + add < 1.0 - 0.000001 {
                    under = true;
                    add = 1.0 - w;
                }
                m.ratios[i] *= (w + add) / w;
            }
            if under && let Some(notes) = notes {
                notes.push(note(
                    "Windswept",
                    "estimated: the combined bonuses exceed the logged windswept_taken_multiplier, so only the logged bonus was removed",
                ));
            }
        }
        for &i in &plan.linked {
            for k in 0..BUCKETS {
                if is_snapshot(k) {
                    m.d.set(i, k, 0.0);
                }
            }
        }
        #[cfg(feature = "mindscapes")]
        if plan.levelled
            && let Some(x) = &level.ms.ratios
        {
            for (f, new) in plan.flats.iter().zip(m.flats.iter_mut()) {
                if *new > 0.0 && x[f.i] > 0.0 {
                    *new /= x[f.i];
                }
            }
        }
        if m.d.uses(CRIT_RATE) {
            let hits = self.a.actors[n].hits.as_slice();
            for &k in &plan.stacks {
                let e = &level.kit.pairs[k].e;
                let moved = (0..count).map(|i| self.a.report.rows[hits[i]].crit_rate_pct.map(|_| m.d.get(i, CRIT_RATE))).collect::<Vec<_>>();
                let to = m.d.of_mut(e.crit_stat.unwrap_or(CRIT_DMG));
                for (i, v) in self.a.crit_stack_shift(e, hits, &moved).into_iter().enumerate() {
                    to[i] += v;
                }
            }
        }
    }

    fn kit_worth(&self, op: &KitOp, e: &KitEffect, m: &Seat, s: &SelfInputs, combat: &[Vec<f64>; 3], out: &mut [f64]) {
        let curve = Curve::of(e);
        let stat = |k: usize, i: usize| {
            let pct = Many::read(m.d.of(k * 2), i);
            Many::all(m.screen[k]) * (Many::read(&combat[k], i) + pct) + Many::all(m.eq_screen[k]) * pct + Many::read(m.d.of(k * 2 + 1), i)
        };
        let rupture = self.a.actors[m.n].class == Class::Rupture;
        for i in (0..out.len()).step_by(WIDE) {
            let add = match op.input {
                KitInput::CritRate => Many::read(m.d.of(CRIT_RATE), i),
                KitInput::CritDmg => Many::read(m.d.of(CRIT_DMG), i),
                KitInput::PenRatio => Many::read(m.d.of(PEN_RATIO), i),
                KitInput::Ap => Many::read(m.d.of(AP), i),
                KitInput::Am => Many::all(s.mastery),
                KitInput::Impact => Many::all(s.impact) * Many::read(&op.impact, i),
                KitInput::Atk => stat(0, i),
                KitInput::Def => stat(2, i),
                KitInput::Hp => stat(1, i),
                KitInput::Sheer if rupture => Many::read(m.d.of(FLAT_SHEER), i) + Many::all(0.3) * stat(0, i) + Many::all(0.1) * stat(1, i),
                KitInput::Sheer => Many::read(m.d.of(FLAT_SHEER), i),
                _ => Many::all(0.0),
            };
            curve.at(Many::read(&op.from, i) + add).write(out, i);
        }
    }
}
