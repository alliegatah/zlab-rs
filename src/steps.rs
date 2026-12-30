use crate::*;

pub const UNLOGGED_SUMS: usize = 256;

#[derive(Clone, Copy, PartialEq)]
pub enum Column {
    Ap,
    DmgBonus,
    CritRate,
    CritDmg,
    PenRatio,
    FlatPen,
    ResIgnore,
    Atk,
}

impl Column {
    pub fn text(self) -> &'static str {
        match self {
            Column::Ap => "anomalyProficiency",
            Column::DmgBonus => "dmgBonusPct",
            Column::CritRate => "critRatePct",
            Column::CritDmg => "critDmgPct",
            Column::PenRatio => "penRatioPct",
            Column::FlatPen => "flatPen",
            Column::ResIgnore => "resIgnorePct",
            Column::Atk => "atk",
        }
    }
}

impl Hit {
    pub fn column(&self, c: Column) -> Option<f64> {
        match c {
            Column::Ap => self.anomaly_proficiency,
            Column::DmgBonus => self.dmg_bonus_pct,
            Column::CritRate => self.crit_rate_pct,
            Column::CritDmg => self.crit_dmg_pct,
            Column::PenRatio => self.pen_ratio_pct,
            Column::FlatPen => self.flat_pen,
            Column::ResIgnore => self.res_ignore_pct,
            Column::Atk => self.atk,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Step {
    pub column: Column,
    pub u: f64,
    pub n: f64,
}

pub fn step_column(bucket: usize, screen_atk: f64) -> Option<(Column, f64)> {
    Some(match bucket {
        AP => (Column::Ap, 1.0),
        DMG_BONUS => (Column::DmgBonus, 100.0),
        CRIT_RATE => (Column::CritRate, 100.0),
        CRIT_DMG => (Column::CritDmg, 100.0),
        PEN_RATIO => (Column::PenRatio, 100.0),
        FLAT_PEN => (Column::FlatPen, 1.0),
        RES_IGNORE => (Column::ResIgnore, 100.0),
        FLAT_ATK => (Column::Atk, 1.0),
        ATK_PCT => (Column::Atk, screen_atk),
        _ => {
            return None;
        }
    })
}
impl Line {
    fn stack_limit(&self) -> f64 {
        if self.per_stack { self.max_stacks.unwrap_or(1.0).max(1.0) } else { 1.0 }
    }

    pub fn step(&self, screen_atk: f64) -> Option<Step> {
        let (column, scale) = step_column(self.bucket?, screen_atk)?;
        let u = self.value * scale;
        if u > 0.0 { Some(Step { column, u, n: self.stack_limit() }) } else { None }
    }
}

pub fn same_step(a: f64, b: f64) -> bool {
    abs(a - b) <= (abs(a) * 0.002).max(0.011)
}
impl Effect {
    pub fn windowed(&self) -> Vec<Line> {
        self.lines.iter().filter(|&l| l.bucket.is_some() && l.assumption.is_none() && l.is_windowed()).cloned().collect::<Vec<_>>()
    }
}

pub fn move_name(h: &Hit) -> String {
    let s = if h.client_name.is_empty() { h.ability.clone() } else { h.client_name.clone() };
    let mut i = s.len();
    while i > 0 && s.as_bytes()[i - 1].is_ascii_digit() {
        i -= 1;
    }
    if i < s.len() {
        if i > 0 && s.as_bytes()[i - 1] == b'#' {
            i -= 1;
        }
        while i > 0 && s.as_bytes()[i - 1].is_ascii_whitespace() {
            i -= 1;
        }
    }
    format!("{}|{}", h.skill_key(), &s[0..i])
}
#[derive(Clone)]
pub struct Between {
    pub a: usize,
    pub b: usize,
    pub seen: Vec<(i64, usize)>,
}

impl Analysis {
    fn skill_offsets(&self, series: &[usize], c: Column) -> Vec<f64> {
        let mut at = Map::<String, usize>::default();
        let mut count: Vec<usize> = Vec::new();
        let mut keys: Vec<usize> = Vec::new();
        for &i in series {
            let name = move_name(&self.report.rows[i]);
            let k = at.get(&name).copied().unwrap_or(count.len());
            if k == count.len() {
                at.insert(name, k);
                count.push(0);
            }
            count[k] += 1;
            keys.push(k);
        }
        let mut pairs: Vec<Between> = Vec::new();
        let mut pair_at = Map::<(usize, usize), usize>::default();
        for k in 1..series.len() {
            let x = &self.report.rows[series[k - 1]];
            let y = &self.report.rows[series[k]];
            if keys[k] == keys[k - 1] || y.ms() - x.ms() > 1500.0 {
                continue;
            }
            let d = js_round((y.column(c).unwrap_or(0.0) - x.column(c).unwrap_or(0.0)) * 100.0) as i64;
            for (from, to, v) in [(keys[k - 1], keys[k], d), (keys[k], keys[k - 1], -d)] {
                let p = pair_at.get(&(from, to)).copied().unwrap_or(pairs.len());
                if p == pairs.len() {
                    pairs.push(Between { a: from, b: to, seen: Vec::new() });
                    pair_at.insert((from, to), p);
                }
                let s = pairs[p].seen.iter().position(|&q| q.0 == v).unwrap_or_else(|| pairs[p].seen.len());
                if s == pairs[p].seen.len() {
                    pairs[p].seen.push((v, 0));
                }
                pairs[p].seen[s].1 += 1;
            }
        }
        let mut offset: Vec<Option<f64>> = vec![None; count.len()];
        let mut root = 0;
        for k in 1..count.len() {
            if count[k] > count[root] {
                root = k;
            }
        }
        offset[root] = Some(0.0);
        let mut queue: Vec<usize> = vec![root];
        let mut q = 0;
        while q < queue.len() {
            let from = queue[q];
            q += 1;
            for p in &pairs {
                if p.a != from || offset[p.b].is_some() {
                    continue;
                }
                let mut total = 0;
                let mut best = 0;
                for s in 0..p.seen.len() {
                    total += p.seen[s].1;
                    if p.seen[s].1 > p.seen[best].1 {
                        best = s;
                    }
                }
                let n = p.seen[best].1;
                if n < 3 || (n as f64) < 0.6 * total as f64 {
                    continue;
                }
                offset[p.b] = Some(offset[from].unwrap_or(0.0) + p.seen[best].0 as f64 / 100.0);
                queue.push(p.b);
            }
        }
        keys.iter().copied().map(|k| offset[k].unwrap_or(0.0)).collect::<Vec<_>>()
    }
}

#[derive(Clone)]
pub struct Explains {
    pub at: Vec<(f64, f64)>,
    pub u: f64,
}

impl Explains {
    pub fn of(others: &[Step], u: f64) -> Explains {
        let mut sums: Vec<(i64, usize)> = vec![(0, 0)];
        for o in others {
            let mut next: Vec<(i64, usize)> = Vec::new();
            let mut at = Map::<i64, usize>::default();
            for &s in &sums {
                for k in 0..o.n.min(6.0) as usize + 1 {
                    let x = js_round((s.0 as f64 / 1000.0 + k as f64 * o.u) * 1000.0) as i64;
                    if let Some(j) = at.get(&x).copied() {
                        if next[j].1 > s.1 + k {
                            next[j].1 = s.1 + k;
                        }
                    } else {
                        at.insert(x, next.len());
                        next.push((x, s.1 + k));
                    }
                }
            }
            next.sort_by(|&a, &b| {
                if a.1 < b.1 {
                    Ordering::Less
                } else if a.1 > b.1 {
                    Ordering::Greater
                } else {
                    Ordering::Equal
                }
            });
            next.truncate(UNLOGGED_SUMS);
            sums = next;
        }
        let mut diff = Map::<i64, usize>::default();
        for &a in &sums {
            for &b in &sums {
                let x = js_round((a.0 as f64 / 1000.0 - b.0 as f64 / 1000.0) * 1000.0) as i64;
                let c = a.1 + b.1;
                if diff.get(&x).copied().unwrap_or(1000000) > c {
                    diff.insert(x, c);
                }
            }
        }
        let mut at: Vec<(f64, f64)> = Vec::new();
        for &x in diff.keys() {
            at.push((x as f64 / 1000.0, diff.get(&x).copied().unwrap_or(0) as f64));
        }
        at.sort_by(|&a, &b| up(a.0, b.0));
        Explains { at, u }
    }

    pub fn tol(&self, v: f64) -> f64 {
        (0.003 * abs(v).max(self.u)).max(0.011)
    }

    pub fn cost(&self, r: f64) -> f64 {
        let w = self.tol(abs(r) * 1.01 + 1.0);
        let mut a = 0;
        let mut b = self.at.len();
        while a < b {
            let m = (a + b) / 2;
            if self.at[m].0 < r - w {
                a = m + 1;
            } else {
                b = m;
            }
        }
        let mut best: f64 = 0.0;
        while a < self.at.len() && self.at[a].0 <= r + w {
            let (v, c) = self.at[a];
            if c > 0.0 && abs(r - v) <= self.tol(v) && (best == 0.0 || c < best) {
                best = c;
            }
            a += 1;
        }
        best
    }
}

#[derive(Clone)]
pub struct StepRead {
    pub path: Option<Vec<usize>>,
    pub why: String,
}

impl Analysis {
    pub fn read_steps(&self, series: &[usize], c: Column, u: f64, most: usize, others: &[Step], rises: &Option<Vec<bool>>) -> StepRead {
        let x = Explains::of(others, u);
        let off = self.skill_offsets(series, c);
        let val = (0..series.len()).map(|k| self.report.rows[series[k]].column(c).unwrap_or(0.0) - off[k]).collect::<Vec<_>>();
        let states = most + 1;
        let mut cost: Vec<f64> = vec![0.0; states];
        let mut ways: Vec<usize> = vec![1; states];
        let mut back: Vec<Vec<usize>> = Vec::new();
        let none = x.tol(0.0);
        for k in 1..series.len() {
            let d = val[k] - val[k - 1];
            let mut price: Vec<f64> = Vec::with_capacity(2 * states);
            for j in 0..2 * states - 1 {
                let r = d - (j as f64 - most as f64) * u;
                let mut e: f64 = 0.0;
                if abs(r) > none {
                    let c0 = x.cost(r);
                    e = if c0 != 0.0 { (0.01 * c0).min(0.5) } else { 1.0 };
                }
                price.push(e);
            }
            let mut nc: Vec<f64> = vec![f64::INFINITY; states];
            let mut nw: Vec<usize> = vec![0; states];
            let mut nb: Vec<usize> = vec![0; states];
            for n in 0..states {
                for p in 0..states {
                    let v = cost[p] + price[n + most - p] + (if n != p { 0.000001 } else { 0.0 });
                    if v < nc[n] - 0.000000001 {
                        nc[n] = v;
                        nw[n] = ways[p];
                        nb[n] = p;
                    } else if abs(v - nc[n]) <= 0.000000001 {
                        nw[n] = (nw[n] + ways[p]).min(2);
                    }
                }
            }
            cost = nc;
            ways = nw;
            back.push(nb);
        }
        let mut best = 0;
        for n in 1..states {
            if cost[n] < cost[best] - 0.000000001 {
                best = n;
            }
        }
        let mut tied = 0;
        for &v in &cost {
            if abs(v - cost[best]) <= 0.000000001 {
                tied += 1;
            }
        }
        if tied > 1 || ways[best] > 1 {
            return StepRead { path: None, why: "its stacks are not readable from the steps".to_string() };
        }
        let mut path: Vec<usize> = vec![best; series.len()];
        let mut k = series.len() - 1;
        while k > 0 {
            path[k - 1] = back[k - 1][path[k]];
            k -= 1;
        }
        if !path.iter().any(|&n| n != path[0]) {
            return StepRead { path: None, why: "no step of its amount".to_string() };
        }
        let mut own = 0;
        let mut mixed = 0;
        let mut unexplained = 0;
        let mut risen = 0;
        let mut triggered = 0;
        for k in 1..series.len() {
            let d = val[k] - val[k - 1];
            let moved = path[k] != path[k - 1];
            let r = d - (path[k] as f64 - path[k - 1] as f64) * u;
            if path[k] > path[k - 1] {
                risen += 1;
                if let Some(list) = rises {
                    if list[k] {
                        triggered += 1;
                    }
                } else {
                    triggered += 1;
                }
            }
            if abs(d) <= none && !moved {
                continue;
            }
            if abs(r) <= none {
                own += 1;
            } else if x.cost(r) == 0.0 {
                unexplained += 1;
            } else if moved {
                mixed += 1;
            }
        }
        if unexplained > own + mixed {
            return StepRead { path: None, why: "the column moves more by other sources than by it".to_string() };
        }
        if mixed > own.max(4) {
            return StepRead { path: None, why: "its moves mostly come with another source at once".to_string() };
        }
        if risen > 0 && (triggered as f64) < 0.8 * risen as f64 {
            return StepRead { path: None, why: "its rises are not where its trigger fired".to_string() };
        }
        StepRead { path: Some(path), why: String::new() }
    }

    pub fn step_series(&self, hits: &[usize], who: usize) -> Vec<usize> {
        hits.iter().copied().filter(|&i| self.is_own_stat_hit(i, who)).collect::<Vec<_>>()
    }
}

fn first_at(times: &[f64], t: f64) -> usize {
    let mut a = 0;
    let mut b = times.len();
    while a < b {
        let m = (a + b) / 2;
        if times[m] < t {
            a = m + 1;
        } else {
            b = m;
        }
    }
    a
}
impl Analysis {
    pub fn counts_at(&self, hits: &[usize], series: &[usize], path: &[usize], times: &Option<Vec<f64>>) -> Vec<f64> {
        let at = series.iter().copied().map(|i| self.report.rows[i].ms()).collect::<Vec<_>>();
        let mut read = Set::<usize>::default();
        for &i in series {
            let _ = read.insert(i);
        }
        let mut q = 0;
        let mut out: Vec<f64> = Vec::new();
        for &i in hits {
            let h = &self.report.rows[i];
            let t = h.ms();
            while q + 1 < at.len() && at[q + 1] <= t + 0.000001 {
                q += 1;
            }
            if at[q] > t + 0.000001 {
                out.push(path[0] as f64);
                continue;
            }
            let mut n = path[q];
            if !read.contains(&i)
                && q + 1 < at.len()
                && path[q + 1] > path[q]
                && !(h.is_anomaly && (h.category == "Burn" || h.category == "Shock" || h.category == "Corruption"))
                && let Some(list) = times
            {
                let mut k = first_at(list, at[q] - 1.0);
                let mut fired = 0;
                let mut self_fired = false;
                while k < list.len() && list[k] <= t + 1.0 {
                    fired += 1;
                    self_fired = self_fired || abs(list[k] - t) <= 1.0;
                    k += 1;
                }
                if self_fired {
                    n = path[q + 1].min(path[q] + fired);
                }
            }
            out.push(n as f64);
        }
        out
    }
}

#[derive(Clone)]
pub struct TriggerTimes {
    pub times: Option<Vec<f64>>,
    pub why: String,
}

impl Analysis {
    fn trigger_times(&self, lines: &[Line], w: Wearer) -> TriggerTimes {
        if lines.iter().any(|l| l.trigger.is_none()) {
            return TriggerTimes { times: None, why: String::new() };
        }
        let mut most: Vec<(f64, usize)> = Vec::new();
        for l in lines {
            let Some(t) = &l.trigger else {
                continue;
            };
            let f = self.fired(t, w);
            if !f.unread.is_empty() && f.events.is_empty() {
                return TriggerTimes { times: None, why: format!("its trigger is not readable ({})", f.unread) };
            }
            let mut mine: Vec<(f64, usize)> = Vec::new();
            for e in &f.events {
                let k = mine.iter().position(|&m| m.0 == e.t).unwrap_or(mine.len());
                if k == mine.len() {
                    mine.push((e.t, 0));
                }
                mine[k].1 += 1;
            }
            for &m in &mine {
                let k = most.iter().position(|&x| x.0 == m.0).unwrap_or(most.len());
                if k == most.len() {
                    most.push((m.0, 0));
                }
                most[k].1 = most[k].1.max(m.1);
            }
        }
        let mut times: Vec<f64> = Vec::new();
        for &m in &most {
            for _ in 0..m.1 {
                times.push(m.0);
            }
        }
        times.sort_by(|&x, &y| up(x, y));
        TriggerTimes { times: Some(times), why: String::new() }
    }

    fn rises_of(&self, series: &[usize], times: &[f64]) -> Vec<bool> {
        let mut out: Vec<bool> = vec![true];
        for k in 1..series.len() {
            let j = first_at(times, self.report.rows[series[k - 1]].ms() - 50.0);
            out.push(j < times.len() && times[j] <= self.report.rows[series[k]].ms() + 50.0);
        }
        out
    }
}

#[derive(Clone)]
pub struct StepGroup {
    pub column: Column,
    pub u: f64,
    pub lines: Vec<Line>,
    pub k: f64,
}

#[derive(Clone)]
pub struct StepStacks {
    pub stacks: Option<Vec<Option<Vec<f64>>>>,
    pub why: String,
}

pub fn no_stacks(why: &str) -> StepStacks {
    StepStacks { stacks: None, why: why.to_string() }
}
pub fn apart(a: &Line, b: &Line) -> bool {
    (!a.not_with.is_empty() && b.modifiers.iter().any(|it| it == &a.not_with)) || (!b.not_with.is_empty() && a.modifiers.iter().any(|it| it == &b.not_with))
}
impl Analysis {
    fn step_stacks(&self, n: usize, e: &Effect, screen_atk: f64, others: &[Step]) -> StepStacks {
        let me = &self.actors[n];
        let w = Wearer { who: me.who, attr: me.element };
        let lines = e.windowed();
        if lines.is_empty() {
            return no_stacks("no windowed line");
        }
        let mut out: Vec<Option<Vec<f64>>> = Vec::new();
        for l in &e.lines {
            while out.len() <= l.n {
                out.push(None);
            }
        }
        let direct = self.step_series(&me.hits, me.who);
        let mut groups: Vec<StepGroup> = Vec::new();
        for l in &lines {
            if l.scope == Scope::Enemy {
                out[l.n] = Some(vec![0.0; me.hits.len()]);
                continue;
            }
            if l.modifier_on_target {
                return no_stacks("it sits on the struck enemy");
            }
            let Some(s) = l.step(screen_atk) else {
                return no_stacks(&format!("{} is not logged per hit", l.stat));
            };
            let g = groups.iter().position(|x| x.column == s.column && same_step(x.u, s.u)).unwrap_or(groups.len());
            if g < groups.len() {
                if groups[g].lines[0].reach != l.reach {
                    return no_stacks(&format!("two {} lines of one amount on different hits", l.stat));
                }
                if !groups[g].lines.iter().any(|x| apart(x, l)) {
                    groups[g].k += s.n;
                }
                groups[g].lines.push(l.clone());
            } else {
                groups.push(StepGroup { column: s.column, u: s.u, lines: vec![l.clone()], k: s.n });
            }
        }
        for gi in 0..groups.len() {
            let g = &groups[gi];
            if others.iter().any(|o| o.column == g.column && same_step(o.u, g.u)) {
                return no_stacks(&format!("another {} source of the same amount", g.lines[0].stat));
            }
            let series = direct
                .iter()
                .copied()
                .filter(|&i| self.report.rows[i].column(g.column).is_some() && self.receives(&g.lines[0], i, me.element, me.element))
                .collect::<Vec<_>>();
            if series.len() < 2 {
                return no_stacks("too few hits to read");
            }
            let times = self.trigger_times(&g.lines, w);
            if !times.why.is_empty() {
                return no_stacks(&times.why);
            }
            let mut more: Vec<Step> = Vec::new();
            for x in 0..groups.len() {
                if x != gi && groups[x].column == g.column {
                    more.push(Step { column: g.column, u: groups[x].u, n: groups[x].k });
                }
            }
            for o in others {
                if o.column == g.column {
                    more.push(*o);
                }
            }
            let rises: Option<Vec<bool>> = times.times.as_ref().map(|list| self.rises_of(&series, list));
            let r = self.read_steps(&series, g.column, g.u, g.k as usize, &more, &rises);
            let Some(path) = &r.path else {
                return no_stacks(&r.why);
            };
            let own = !g.lines.iter().any(|l| if let Some(t) = &l.trigger { t.on != "anomaly" || t.by != By::Own } else { true });
            let mut left = self.counts_at(&me.hits, &series, path, &(if own { times.times.clone() } else { None }));
            for l in &g.lines {
                let k = l.stack_limit();
                let mine = left.iter().copied().map(|v| v.min(k)).collect::<Vec<_>>();
                for i in 0..left.len() {
                    left[i] -= mine[i];
                }
                out[l.n] = Some(if l.per_stack {
                    mine
                } else {
                    mine.iter().copied().map(|v| if v != 0.0 { l.at_stacks.unwrap_or(1.0) } else { 0.0 }).collect::<Vec<_>>()
                });
            }
        }
        StepStacks { stacks: Some(out), why: String::new() }
    }

    pub fn measure_steps(&self, r: &Registry, n: usize, w: &Worn) -> WornMeasure {
        let mut out = WornMeasure::default();
        let atk = w.screen[0];
        let mut squad: Vec<Step> = Vec::new();
        for m in 0..self.actors.len() {
            if self.cast.same(self.actors[m].who, self.actors[n].who) {
                continue;
            }
            for s in r.squad_sources(&self.actors[m].build, self.actors[m].class) {
                for l in &s.effect.lines {
                    if l.scope == Scope::Enemy {
                        continue;
                    }
                    if let Some(x) = l.step(atk) {
                        squad.push(x);
                    }
                }
            }
        }
        for engine in [true, false] {
            let mine = if engine { w.engine.clone() } else { w.four.clone() };
            let other = if engine { w.four.clone() } else { w.engine.clone() };
            let Some(e) = &mine else {
                continue;
            };
            let label = if engine { "W-Engine" } else { "4pc" };
            let reads = if engine {
                if let Some(g) = r.engines.get(&w.engine_id) { g.marks.reads_steps } else { true }
            } else if let Some(g) = r.discs.get(&w.four_id) {
                g.marks.reads_steps
            } else {
                true
            };
            if !reads {
                out.unread.push(Note {
                    source: label.to_string(),
                    why: "estimated: replayed from its triggers (its stat steps read it worse than its replay on the logs with source columns)".to_string(),
                    text: String::new(),
                    line: String::new(),
                });
                continue;
            }
            let mut others: Vec<Step> = Vec::new();
            if let Some(o) = &other {
                for l in o.windowed() {
                    if let Some(x) = l.step(atk) {
                        others.push(x);
                    }
                }
            }
            for s in &squad {
                others.push(*s);
            }
            let found = self.step_stacks(n, e, atk, &others);
            let Some(stacks) = &found.stacks else {
                if found.why != "no windowed line" {
                    out.unread.push(Note {
                        source: label.to_string(),
                        why: format!("estimated: replayed from its triggers (its stat steps are not readable: {})", found.why),
                        text: String::new(),
                        line: String::new(),
                    });
                }
                continue;
            };
            let m = self.measured_by(n, e, stacks);
            if engine {
                out.engine = m;
            } else {
                out.four = m;
            }
        }
        out
    }
}
