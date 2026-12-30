use crate::*;

pub const INFLICT_GAP: f64 = 3.0;

pub const SAME_APPLICATION: f64 = 0.1;

pub const FILL_LEAD: f64 = 0.6;

pub const VEIL_SAME_OPEN: f64 = 100.0;

#[derive(Clone)]
pub struct Given {
    pub key: String,
    pub values: Vec<Option<f64>>,
    pub listed: bool,
}

#[derive(Clone, Serialize)]
pub struct BossAssumed {
    pub stage: String,
    pub param: String,
    pub label: String,
    pub value: Vec<f64>,
    pub default: Vec<f64>,
    pub given: bool,
    pub estimate: bool,
    pub upper_bound: bool,
    pub bound: String,
    pub note: String,
    pub warning: String,
    pub per_stun: Vec<f64>,
    pub late: f64,
}

impl BossAssumed {
    pub fn at(&self, i: usize) -> f64 {
        self.value[i.min(self.value.len() - 1)]
    }
}

#[derive(Clone)]
pub struct StageTimeline {
    pub series: Vec<(String, Vec<f64>)>,
    pub assumed: Vec<BossAssumed>,
    pub unseen: Vec<String>,
}

impl StageTimeline {
    pub fn find(&self, name: &str) -> Option<usize> {
        for i in 0..self.series.len() {
            if self.series[i].0 == name {
                return Some(i);
            }
        }
        None
    }
}

#[derive(Clone, Copy)]
pub struct Point {
    pub t: f64,
    pub v: f64,
}

#[derive(Clone)]
pub struct Steps {
    pub points: Vec<Point>,
}

impl Steps {
    pub fn of(mut points: Vec<Point>) -> Steps {
        points.sort_by(|a, b| up(a.t, b.t));
        Steps { points }
    }

    pub fn at(&self, t: f64) -> f64 {
        let mut lo = 0;
        let mut hi = self.points.len();
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.points[mid].t <= t {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        if lo > 0 { self.points[lo - 1].v } else { 0.0 }
    }
}

#[derive(Clone, Copy)]
pub struct BossSpan {
    pub a: f64,
    pub b: f64,
}

fn coverage(spans: &[BossSpan]) -> Steps {
    let mut list = spans.iter().filter(|&s| s.b > s.a).copied().collect::<Vec<_>>();
    list.sort_by(|x, y| up(x.a, y.a));
    let mut merged: Vec<BossSpan> = Vec::new();
    for s in &list {
        let n = merged.len();
        if n > 0 && s.a <= merged[n - 1].b {
            merged[n - 1].b = merged[n - 1].b.max(s.b);
        } else {
            merged.push(*s);
        }
    }
    let mut points: Vec<Point> = Vec::new();
    for s in &merged {
        points.push(Point { t: s.a, v: 1.0 });
        if s.b < f64::INFINITY {
            points.push(Point { t: s.b, v: 0.0 });
        }
    }
    Steps::of(points)
}
#[derive(Clone)]
pub struct BossGain {
    pub t: f64,
    pub n: f64,
    pub key: String,
}

pub fn refresh_all(gains: &[BossGain], max: f64, duration: f64) -> Steps {
    let mut list = gains.to_vec();
    list.sort_by(|a, b| up(a.t, b.t));
    let mut points: Vec<Point> = Vec::new();
    let mut held: f64 = 0.0;
    let mut until: Option<f64> = None;
    for g in &list {
        if g.t >= until.unwrap_or(-f64::INFINITY) {
            if let Some(u) = until {
                points.push(Point { t: u, v: 0.0 });
            }
            held = 0.0;
        }
        held = max.min(held + g.n);
        until = Some(g.t + duration);
        points.push(Point { t: g.t, v: held });
    }
    if let Some(u) = until {
        points.push(Point { t: u, v: 0.0 });
    }
    Steps::of(points)
}
#[derive(Clone)]
pub struct Timed {
    pub at: Steps,
    pub held: Vec<f64>,
}

pub fn expire(ends: &mut Vec<f64>, points: &mut Vec<Point>, until: f64) {
    while !ends.is_empty() && ends[0] <= until {
        let at = ends[0];
        let left = ends.iter().copied().filter(|&e| e > at).collect::<Vec<_>>();
        *ends = left;
        points.push(Point { t: at, v: ends.len() as f64 });
    }
}
fn timed_stacks(gains: &[BossGain], clears: &[f64], max: f64, s: &DaSeries) -> Timed {
    let mut events: Vec<(f64, f64, bool)> = gains.iter().map(|g| (g.t, g.n, false)).collect::<Vec<_>>();
    for &t in clears {
        events.push((t, 0.0, true));
    }
    events.sort_by(|&a, &b| if a.0 != b.0 { up(a.0, b.0) } else { up(if a.2 { 1.0 } else { 0.0 }, if b.2 { 1.0 } else { 0.0 }) });
    let mut points: Vec<Point> = Vec::new();
    let mut held: Vec<f64> = Vec::new();
    let mut ends: Vec<f64> = Vec::new();
    for &e in &events {
        expire(&mut ends, &mut points, e.0);
        if e.2 {
            held.push(ends.len() as f64);
            ends.clear();
        } else {
            let mut i: f64 = 0.0;
            while i < e.1 {
                if ends.len() as f64 >= max {
                    let _ = ends.remove(0);
                }
                ends.push(e.0 + s.duration);
                i += 1.0;
            }
            if s.refresh_all {
                ends.fill(e.0 + s.duration);
            }
        }
        points.push(Point { t: e.0, v: ends.len() as f64 });
    }
    expire(&mut ends, &mut points, f64::INFINITY);
    Timed { at: Steps::of(points), held }
}
#[derive(Clone)]
pub struct Inflicted {
    pub t: f64,
    pub kind: String,
    pub attr: Attr,
}

fn inflicted_attr(kind: &str) -> Attr {
    match kind {
        "Burn" => Attr::Fire,
        "Shock" => Attr::Electric,
        "Corruption" => Attr::Ether,
        "Assault" => Attr::Physical,
        "Shatter" => Attr::Ice,
        "Windswept" | "Vortex" => Attr::Wind,
        _ => Attr::Unset,
    }
}
impl Analysis {
    fn inflicted(&self, dealt: &[usize]) -> Vec<Inflicted> {
        let rows = self.report.rows.as_slice();
        let mut fills: Vec<Inflicted> = Vec::new();
        for i in 0..rows.len() {
            let h = &rows[i];
            let got = h.anomaly_buildup.unwrap_or(0.0);
            if got > 0.0 && h.buildup_requested.unwrap_or(0.0) - got > 0.01 {
                fills.push(Inflicted { t: h.time_sec, kind: String::new(), attr: self.info[i].attr.base() });
            }
        }
        fills.sort_by(|x, y| up(x.t, y.t));
        if let Some(record) = &self.team.events.anomaly_buffs
            && !record.is_empty()
        {
            return inflicted_from_buffs(record, &fills, if dealt.is_empty() { None } else { Some(rows[dealt[dealt.len() - 1]].time_sec) });
        }
        if !fills.is_empty() {
            return fills;
        }
        let mut last: Vec<(String, f64)> = Vec::new();
        let mut out: Vec<Inflicted> = Vec::new();
        for &i in dealt {
            let h = &rows[i];
            if !h.is_anomaly {
                continue;
            }
            let attr = inflicted_attr(&h.category);
            if attr == Attr::Unset || h.tags.split("|").collect::<Vec<_>>().contains(&"Alice_TriggerBuffAttack") {
                continue;
            }
            let at = last.iter().position(|x| x.0 == h.category).unwrap_or(last.len());
            if at == last.len() {
                last.push((h.category.clone(), h.time_sec));
                out.push(Inflicted { t: h.time_sec, kind: h.category.clone(), attr });
            } else {
                if h.time_sec - last[at].1 > INFLICT_GAP {
                    out.push(Inflicted { t: h.time_sec, kind: h.category.clone(), attr });
                }
                last[at].1 = h.time_sec;
            }
        }
        out.iter().filter(|&e| e.kind != "Vortex" || !out.iter().any(|o| o.kind != "Vortex" && abs(o.t - e.t) < SAME_APPLICATION)).cloned().collect::<Vec<_>>()
    }
}

fn inflicted_from_buffs(record: &[AnomalyBuff], fills: &[Inflicted], last: Option<f64>) -> Vec<Inflicted> {
    let mut used = vec![false; fills.len()];
    for b in record {
        let mut own = fills.len();
        for i in 0..fills.len() {
            if !used[i] && fills[i].t <= b.t + 0.05 && fills[i].t > b.t - FILL_LEAD {
                own = i;
            }
        }
        if own < fills.len() {
            used[own] = true;
        }
    }
    let mut out: Vec<Inflicted> = Vec::new();
    for b in record {
        let end = b.end.unwrap_or(f64::INFINITY);
        out.push(Inflicted { t: b.t, kind: String::new(), attr: b.attr });
        if b.refreshes <= 0.0 {
            continue;
        }
        let left = (0..fills.len()).filter(|&i| !used[i] && fills[i].t > b.t && fills[i].t < end).collect::<Vec<_>>();
        let same = left.iter().copied().filter(|&i| fills[i].attr == b.attr.base()).collect::<Vec<_>>();
        let again = if same.len() as f64 >= b.refreshes { same } else { left };
        let last_t = end.min(last.unwrap_or(b.t));
        for i in 0..b.refreshes as usize {
            let t = if again.len() as f64 >= b.refreshes { fills[again[i]].t } else { b.t + ((i + 1) as f64 * (last_t - b.t)) / (b.refreshes + 1.0) };
            out.push(Inflicted { t, kind: String::new(), attr: b.attr });
        }
    }
    out.sort_by(|x, y| up(x.t, y.t));
    out
}
impl Analysis {
    fn maims(&self, dealt: &[usize]) -> Vec<f64> {
        let mut out: Vec<f64> = Vec::new();
        let mut last: Option<f64> = None;
        for &i in dealt {
            let h = &self.report.rows[i];
            if h.category != "MaimWound" {
                continue;
            }
            if let Some(l) = last
                && h.time_sec - l <= INFLICT_GAP
            {
            } else {
                out.push(h.time_sec);
            }
            last = Some(h.time_sec);
        }
        out
    }

    fn is_friend(&self, r: &Registry, target: &str) -> bool {
        let name = r.names.canonical(target);
        !target.is_empty() && self.actors.iter().any(|m| self.cast.names[m.who] == name)
    }

    pub fn edges(&self, r: &Registry, dealt: &[usize]) -> StunEdges {
        if let Some(e) = &self.team.events.stun_edges {
            return e.clone();
        }
        let mut out = StunEdges { starts: Vec::new(), ends: Vec::new(), from_hits: true, late: 0.0 };
        let mut targets: Vec<(String, f64, bool)> = Vec::new();
        let mut which: Vec<usize> = Vec::new();
        for &i in dealt {
            let h = &self.report.rows[i];
            let at = targets.iter().position(|t| t.0 == h.target).unwrap_or(targets.len());
            if at == targets.len() {
                targets.push((h.target.clone(), 0.0, self.is_friend(r, &h.target)));
            }
            targets[at].1 += h.damage;
            which.push(at);
        }
        let mut main: Option<usize> = None;
        for k in 0..targets.len() {
            if targets[k].0.is_empty() || targets[k].2 {
                continue;
            }
            if let Some(m) = main
                && targets[k].1 <= targets[m].1
            {
                continue;
            }
            main = Some(k);
        }
        let mut stunned = false;
        let mut before: Option<f64> = None;
        for k in 0..dealt.len() {
            let h = &self.report.rows[dealt[k]];
            if !h.target.is_empty() && (targets[which[k]].2 || (main.is_some() && main != Some(which[k]))) {
                continue;
            }
            if h.during_stun != stunned {
                if h.during_stun {
                    out.starts.push(h.time_sec);
                } else {
                    out.ends.push(h.time_sec);
                }
                if let Some(b) = before {
                    out.late = out.late.max(h.time_sec - b);
                }
            }
            stunned = h.during_stun;
            before = Some(h.time_sec);
        }
        out
    }
}

impl StunEdges {
    pub fn spans(&self) -> Vec<BossSpan> {
        let mut out: Vec<BossSpan> = Vec::new();
        for i in 0..self.starts.len() {
            let next = if i + 1 < self.starts.len() { self.starts[i + 1] } else { f64::INFINITY };
            let mut end = next;
            for &x in &self.ends {
                if x > self.starts[i] {
                    if x <= next {
                        end = x;
                    }
                    break;
                }
            }
            out.push(BossSpan { a: self.starts[i], b: end });
        }
        out
    }
}

impl DaEstimate {
    fn fit(&self, v: Option<f64>, fallback: f64) -> f64 {
        let mut x = v.unwrap_or(fallback);
        if let Some(m) = self.min {
            x = m.max(x);
        }
        if let Some(m) = self.max {
            x = m.min(x);
        }
        x
    }
}

#[derive(Clone)]
pub struct Reader {
    pub stage: String,
    pub model: StackModel,
    pub given: Vec<Given>,
    pub anomaly_team: bool,
    pub assumed: Vec<BossAssumed>,
    pub read: Vec<(String, usize)>,
}

impl Reader {
    pub fn estimate(&mut self, key: &str, per_stun: bool) -> usize {
        let mut none = DaEstimate {
            key: key.to_string(),
            label: key.to_string(),
            default: vec![0.0],
            listed: false,
            anomaly_team: None,
            min: None,
            max: None,
            note: String::new(),
        };
        for e in &self.model.estimates {
            if e.key == key {
                none = e.clone();
            }
        }
        let d = none;
        let defaults = per_stun && d.listed;
        let fallback = if self.anomaly_team
            && !defaults
            && let Some(x) = d.anomaly_team
        {
            x
        } else if d.listed && !per_stun {
            0.0
        } else {
            d.default[0]
        };
        let mut asked: Vec<Option<f64>> = Vec::new();
        let mut listed = false;
        for g in &self.given {
            if g.key == key {
                asked = g.values.clone();
                listed = g.listed && !g.values.is_empty();
            }
        }
        let mut value: Vec<f64> = Vec::new();
        let mut given = false;
        if per_stun && listed {
            given = true;
            for &v in &asked {
                value.push(d.fit(v, fallback));
            }
        } else {
            if !asked.is_empty()
                && let Some(v) = asked[0]
            {
                given = true;
                value.push(d.fit(Some(v), fallback));
            } else if defaults {
                for &v in &d.default {
                    value.push(d.fit(Some(v), fallback));
                }
            } else {
                value.push(fallback);
            }
        }
        let mut out = BossAssumed {
            stage: self.stage.clone(),
            param: key.to_string(),
            label: d.label.clone(),
            value,
            default: if defaults { d.default.iter().copied().map(|v| d.fit(Some(v), fallback)).collect::<Vec<_>>() } else { vec![fallback] },
            given,
            estimate: true,
            note: d.note.clone(),
            upper_bound: false,
            bound: String::new(),
            warning: String::new(),
            per_stun: Vec::new(),
            late: 0.0,
        };
        if listed && !per_stun {
            out.warning = format!("one value for the whole fight: the list's first entry ({}) is used", plain(out.value[0]));
        }
        self.assumed.push(out);
        self.assumed.len() - 1
    }

    pub fn shared(&mut self, key: &str) -> usize {
        for x in &self.read {
            if x.0 == key {
                return x.1;
            }
        }
        let at = self.estimate(key, true);
        self.read.push((key.to_string(), at));
        at
    }

    fn boss_times(&mut self, key: &str, spans: &[BossSpan]) -> Vec<f64> {
        let at = self.shared(key);
        let mut out: Vec<f64> = Vec::new();
        for &v in &self.assumed[at].value {
            let mut t = v;
            for s in spans {
                if v >= s.a && v < s.b {
                    t = s.b;
                    break;
                }
            }
            if t < f64::INFINITY {
                out.push(t);
            }
        }
        out
    }

    pub fn gains(&mut self, g: &DaGrant, spans: &[BossSpan], inflicted: &[Inflicted], maims: &[f64], disorders: &[f64]) -> Vec<BossGain> {
        let n = if g.count == 0.0 { 1.0 } else { g.count };
        match g.on.as_str() {
            "time" => self.boss_times(&g.estimate, spans).into_iter().map(|t| BossGain { t, n, key: String::new() }).collect::<Vec<_>>(),
            "afterStun" => {
                let mut out: Vec<BossGain> = Vec::new();
                for i in 0..g.stuns.min(spans.len()) {
                    if spans[i].b == f64::INFINITY {
                        continue;
                    }
                    let at = self.shared(&g.estimate);
                    out.push(BossGain { t: spans[i].b + self.assumed[at].at(0), n, key: String::new() });
                }
                out
            }
            "stun" => spans.iter().map(|s| BossGain { t: s.a, n, key: String::new() }).collect::<Vec<_>>(),
            "beforeStun" => {
                let at = self.shared(&g.estimate);
                self.assumed[at].per_stun = (0..spans.len()).map(|i| self.assumed[at].at(i)).collect::<Vec<_>>();
                let mut out: Vec<BossGain> = Vec::new();
                for i in 0..spans.len() {
                    for k in 0..self.assumed[at].at(i).round() as usize {
                        out.push(BossGain { t: spans[i].a - k as f64 * g.every, n: 1.0, key: String::new() });
                    }
                }
                out
            }
            "anomaly" => inflicted
                .iter()
                .filter(|&e| !g.skip.iter().any(|it| it == &e.kind))
                .map(|e| BossGain { t: e.t, n, key: e.attr.name().to_string() })
                .collect::<Vec<_>>(),
            "maim" => maims.iter().copied().map(|t| BossGain { t, n, key: "Maim".to_string() }).collect::<Vec<_>>(),
            "disorder" => disorders.iter().copied().map(|t| BossGain { t, n, key: String::new() }).collect::<Vec<_>>(),
            _ => Vec::new(),
        }
    }
}

impl Analysis {
    pub fn stage_timeline(&self, r: &Registry, stage: &DaStage, given: &[Given]) -> Option<StageTimeline> {
        let Some(m) = &stage.model else {
            return None;
        };
        let rows = self.report.rows.as_slice();
        let dealt = (0..rows.len()).filter(|&i| rows[i].ours).collect::<Vec<_>>();
        let mut all: f64 = 0.0;
        let mut anomaly: f64 = 0.0;
        for &i in &dealt {
            all += rows[i].damage;
            if rows[i].is_anomaly {
                anomaly += rows[i].damage;
            }
        }
        let mut out = StageTimeline { series: Vec::new(), assumed: Vec::new(), unseen: Vec::new() };
        let mut read = Reader {
            stage: stage.name.clone(),
            model: m.clone(),
            given: given.to_vec(),
            anomaly_team: all > 0.0 && anomaly / all >= 0.5,
            assumed: Vec::new(),
            read: Vec::new(),
        };
        let max = if stage.max.unwrap_or(1.0) == 0.0 { 1.0 } else { stage.max.unwrap_or(1.0) };
        let last = if dealt.is_empty() { 0.0 } else { rows[dealt[dealt.len() - 1]].time_sec };
        let mut edges: Option<StunEdges> = None;
        let needs_edges = match m.kind.as_str() {
            "cadence" | "triggers" | "perfectCounter" | "stunGrants" | "intoFlames" => true,
            "marks" => m.opens_on_stun,
            _ => false,
        };
        if needs_edges {
            edges = Some(self.edges(r, &dealt));
        }
        let starts: Vec<f64> = if let Some(e) = &edges { e.starts.clone() } else { Vec::new() };
        let ends: Vec<f64> = if let Some(e) = &edges { e.ends.clone() } else { Vec::new() };
        let spans: Vec<BossSpan> = if let Some(e) = &edges { e.spans() } else { Vec::new() };
        match m.kind.as_str() {
            "cadence" => {
                out.fill(self, &dealt, "stacks", &cadence_steps(m, &spans, max, last));
            }
            "marks" => {
                let length = m.window.unwrap_or(f64::INFINITY);
                let mut events: Vec<(f64, bool)> = self.inflicted(&dealt).into_iter().map(|e| (e.t, false)).collect::<Vec<_>>();
                for &t in &starts {
                    events.push((t, true));
                }
                events.sort_by(|&x, &y| if x.0 != y.0 { up(x.0, y.0) } else { down(if x.1 { 1.0 } else { 0.0 }, if y.1 { 1.0 } else { 0.0 }) });
                let mut windows: Vec<BossSpan> = Vec::new();
                let mut marks: f64 = 0.0;
                for &e in &events {
                    let n = windows.len();
                    let on = n > 0 && e.0 < windows[n - 1].b;
                    if e.1 {
                        if on {
                            windows[n - 1].b = e.0 + length;
                        } else {
                            windows.push(BossSpan { a: e.0, b: e.0 + length });
                        }
                        marks = 0.0;
                    } else if !on {
                        marks += 1.0;
                        if marks >= m.marks {
                            windows.push(BossSpan { a: e.0, b: e.0 + length });
                            marks = 0.0;
                        }
                    }
                }
                out.fill(self, &dealt, "stacks", &coverage(&windows));
            }
            "triggers" => {
                let inflicted = self.inflicted(&dealt);
                let maims = self.maims(&dealt);
                let disorders =
                    dealt.iter().copied().filter(|&i| rows[i].is_anomaly && rows[i].category == "Disorder").map(|i| rows[i].time_sec).collect::<Vec<_>>();
                for s in &m.series {
                    out.trigger(self, &dealt, s, max, &mut read, &spans, &inflicted, &maims, &disorders);
                }
            }
            "hardened" => {
                let mut events: Vec<(f64, bool)> = self.inflicted(&dealt).into_iter().map(|e| (e.t, true)).collect::<Vec<_>>();
                let mut t = m.every;
                while t <= last {
                    events.push((t, false));
                    t += m.every;
                }
                events.sort_by(|&x, &y| if x.0 != y.0 { up(x.0, y.0) } else { up(if x.1 { 1.0 } else { 0.0 }, if y.1 { 1.0 } else { 0.0 }) });
                let mut windows: Vec<BossSpan> = Vec::new();
                let mut n: f64 = 0.0;
                for &e in &events {
                    if !e.1 {
                        n = m.stacks.min(n + 1.0);
                    } else if n > 0.0 {
                        n -= 1.0;
                        windows.push(BossSpan { a: e.0, b: e.0 + (if m.window.unwrap_or(0.0) == 0.0 { 20.0 } else { m.window.unwrap_or(20.0) }) });
                    }
                }
                out.fill(self, &dealt, "stacks", &coverage(&windows));
            }
            "perfectCounter" => {
                let at = read.estimate("perfectCounterSec", false);
                let counter = read.assumed[at].at(0);
                let mut first = f64::INFINITY;
                for &t in &starts {
                    if t >= counter {
                        first = t;
                        break;
                    }
                }
                out.fill(self, &dealt, "stacks", &Steps { points: vec![Point { t: counter, v: 1.0 }] });
                out.fill(self, &dealt, "stunned", &Steps { points: vec![Point { t: first, v: 1.0 }] });
            }
            "stunGrants" => {
                let mut gains = starts.iter().copied().map(|t| BossGain { t, n: 0.0, key: String::new() }).collect::<Vec<_>>();
                for g in &m.grants {
                    if g.estimate.is_empty() {
                        for k in 0..gains.len() {
                            gains[k].n += g.count;
                        }
                        continue;
                    }
                    let at = read.estimate(&g.estimate, true);
                    read.assumed[at].per_stun = (0..starts.len()).map(|i| read.assumed[at].at(i)).collect::<Vec<_>>();
                    for k in 0..gains.len() {
                        gains[k].n += read.assumed[at].at(k);
                    }
                }
                out.fill(self, &dealt, "stacks", &refresh_all(&gains, max, m.duration));
            }
            "veil" => {
                if let Some(v) = &self.team.events.veils {
                    out.fill(self, &dealt, "stacks", &coverage(&v.iter().map(|s| BossSpan { a: s.start / 1000.0, b: s.end / 1000.0 }).collect::<Vec<_>>()));
                } else {
                    out.unseen.push("no Ether Veil spans in this log".to_string());
                }
            }
            "veilStacks" => {
                let mut times: Option<Vec<f64>> = None;
                if let Some(v) = &self.team.events.veil_marks {
                    times = Some(v.iter().map(|x| x.t / 1000.0).collect::<Vec<_>>());
                } else if let Some(v) = &self.team.events.veils {
                    times = Some(veil_opens(v));
                }
                if let Some(mut list) = times {
                    list.sort_by(|&x, &y| up(x, y));
                    out.fill(self, &dealt, "stacks", &Steps::of((0..list.len()).map(|i| Point { t: list[i], v: max.min((i + 1) as f64) }).collect::<Vec<_>>()));
                } else {
                    out.unseen.push("no Ether Veil events in this log".to_string());
                }
            }
            "dissonance" => {
                let window = if m.window.unwrap_or(0.0) == 0.0 { 10.0 } else { m.window.unwrap_or(10.0) };
                let mut point: Vec<f64> = vec![-f64::INFINITY; self.cast.names.len()];
                let mut points: f64 = 0.0;
                let mut until = -f64::INFINITY;
                let mut on: Vec<f64> = vec![0.0; rows.len()];
                let mut seen = String::new();
                let mut at_friend = false;
                for &i in &dealt {
                    let h = &rows[i];
                    let who = self.info[i].who;
                    if h.target != seen {
                        seen = h.target.clone();
                        at_friend = self.is_friend(r, &seen);
                    }
                    if !h.is_anomaly && !at_friend && h.time_sec - point[who] >= m.point_every {
                        point[who] = h.time_sec;
                        points += 1.0;
                        if points >= m.points {
                            points = 0.0;
                            until = h.time_sec + window;
                        }
                    }
                    if h.time_sec < until {
                        on[i] = 1.0;
                    }
                }
                out.series.push(("dissonant".to_string(), on));
                out.fill(
                    self,
                    &dealt,
                    "transmutation",
                    &coverage(&self.inflicted(&dealt).into_iter().map(|e| BossSpan { a: e.t, b: e.t + m.transmutation }).collect::<Vec<_>>()),
                );
            }
            "intoFlames" => {
                let at = read.estimate("galeScorcherAfterStunSec", false);
                let after = read.assumed[at].at(0);
                let mut events: Vec<(f64, bool)> = ends.iter().copied().map(|t| (t + after, true)).collect::<Vec<_>>();
                for e in self.inflicted(&dealt) {
                    events.push((e.t, false));
                }
                events.sort_by(|&x, &y| up(x.0, y.0));
                let mut flames: Vec<Point> = Vec::new();
                let mut lost: Vec<BossGain> = Vec::new();
                let mut n: f64 = 0.0;
                for &e in &events {
                    if e.1 {
                        n = m.set_stacks;
                    } else if n > 0.0 {
                        n -= 1.0;
                        lost.push(BossGain { t: e.0, n: 1.0, key: String::new() });
                    }
                    flames.push(Point { t: e.0, v: n });
                }
                out.fill(self, &dealt, "intoFlames", &Steps::of(flames));
                out.fill(self, &dealt, "flamesLost", &refresh_all(&lost, m.lost_max, m.lost_duration));
            }
            _ => {
                out.unseen.push(format!("unknown stack model \"{}\"", m.kind));
            }
        }
        out.assumed = read.assumed.clone();
        if let Some(x) = &m.not_counted {
            out.assumed.push(BossAssumed {
                stage: stage.name.clone(),
                param: "notCounted".to_string(),
                label: x.label.clone(),
                value: Vec::new(),
                upper_bound: x.bound == "upper",
                bound: x.bound.clone(),
                note: x.note.clone(),
                default: Vec::new(),
                given: false,
                estimate: false,
                warning: String::new(),
                per_stun: Vec::new(),
                late: 0.0,
            });
        }
        if let Some(e) = &edges
            && e.from_hits
            && !(e.starts.is_empty() && e.ends.is_empty())
        {
            let late = (e.late * 100.0).round() / 100.0;
            out.assumed.push(BossAssumed {
                stage: stage.name.clone(),
                param: "stunEdges".to_string(),
                label: "Stun starts and ends".to_string(),
                value: Vec::new(),
                late,
                note: format!(
                    "No Stun timer passed: each Stun starts at its first hit in Stun and ends at the first hit after it, up to {} s after the game's own edge",
                    plain(late)
                ),
                default: Vec::new(),
                given: false,
                estimate: false,
                upper_bound: false,
                bound: String::new(),
                warning: String::new(),
                per_stun: Vec::new(),
            });
        }
        Some(out)
    }
}

impl StageTimeline {
    pub fn fill(&mut self, a: &Analysis, dealt: &[usize], name: &str, steps: &Steps) {
        let mut v: Vec<f64> = vec![0.0; a.report.rows.len()];
        for &i in dealt {
            v[i] = steps.at(a.report.rows[i].time_sec);
        }
        self.series.push((name.to_string(), v));
    }
}

fn cadence_steps(m: &StackModel, spans: &[BossSpan], max: f64, last: f64) -> Steps {
    let mut points: Vec<Point> = Vec::new();
    let mut held: f64 = 0.0;
    let mut from: f64 = 0.0;
    let mut open = false;
    for s in spans {
        let mut k: f64 = 1.0;
        while held < max && from + k * m.cadence < s.a {
            held += 1.0;
            points.push(Point { t: from + k * m.cadence, v: held });
            k += 1.0;
        }
        if m.gain_on_stun && held < max {
            held += 1.0;
            points.push(Point { t: s.a, v: held });
        }
        if s.b == f64::INFINITY {
            open = true;
            continue;
        }
        held = 0.0;
        from = s.b;
        points.push(Point { t: s.b, v: 0.0 });
    }
    if !open {
        let mut k: f64 = 1.0;
        while held < max && from + k * m.cadence <= last {
            held += 1.0;
            points.push(Point { t: from + k * m.cadence, v: held });
            k += 1.0;
        }
    }
    Steps::of(points)
}
fn veil_opens(veils: &[VeilSpan]) -> Vec<f64> {
    let mut last: Vec<(Option<usize>, f64)> = Vec::new();
    let mut out: Vec<f64> = Vec::new();
    for v in veils {
        let at = last.iter().position(|&x| x.0 == v.caster).unwrap_or(last.len());
        if at == last.len() {
            last.push((v.caster, v.start));
            out.push(v.start / 1000.0);
        } else {
            if v.start - last[at].1 > VEIL_SAME_OPEN {
                out.push(v.start / 1000.0);
            }
            last[at].1 = v.start;
        }
    }
    out
}
impl StageTimeline {
    pub fn trigger(
        &mut self,
        a: &Analysis,
        dealt: &[usize],
        s: &DaSeries,
        max: f64,
        read: &mut Reader,
        spans: &[BossSpan],
        inflicted: &[Inflicted],
        maims: &[f64],
        disorders: &[f64],
    ) {
        let cap = if s.max == 0.0 { max } else { s.max };
        let mut gains: Vec<BossGain> = Vec::new();
        for g in &s.grants {
            for x in read.gains(g, spans, inflicted, maims, disorders) {
                gains.push(x.clone());
            }
        }
        let mut clears: Vec<f64> = Vec::new();
        if !s.clear_at.is_empty() {
            for x in spans {
                clears.push(if s.clear_at == "stunStart" { x.a } else { x.b });
            }
        }
        if !s.clear_estimate.is_empty() {
            for x in read.boss_times(&s.clear_estimate, spans) {
                clears.push(x);
            }
        }
        let mut finite = clears.iter().copied().filter(|&x| x < f64::INFINITY).collect::<Vec<_>>();
        finite.sort_by(|&x, &y| up(x, y));
        let mut parts: Vec<Timed> = Vec::new();
        if s.per_attribute == 0.0 {
            if !gains.is_empty() {
                parts.push(timed_stacks(&gains, &finite, cap, s));
            }
        } else {
            let mut keys: Vec<String> = Vec::new();
            for g in &gains {
                if !keys.iter().any(|it| it == &g.key) {
                    keys.push(g.key.clone());
                }
            }
            for k in &keys {
                parts.push(timed_stacks(&gains.iter().filter(|&g| g.key == *k).cloned().collect::<Vec<_>>(), &finite, s.per_attribute, s));
            }
        }
        let mut v: Vec<f64> = vec![0.0; a.report.rows.len()];
        for &i in dealt {
            let mut n: f64 = 0.0;
            for p in &parts {
                n += p.at.at(a.report.rows[i].time_sec);
            }
            v[i] = cap.min(n);
        }
        self.series.push((s.name.clone(), v));
        if s.stun_series.is_empty() {
            return;
        }
        let mut held: Vec<f64> = vec![0.0; a.report.rows.len()];
        for &i in dealt {
            let at = a.report.rows[i].time_sec;
            let k = spans.iter().position(|x| at >= x.a && at < x.b).unwrap_or(spans.len());
            if k == spans.len() {
                continue;
            }
            let mut n: f64 = 0.0;
            for p in &parts {
                n += p.held[k];
            }
            held[i] = cap.min(n);
        }
        self.series.push((s.stun_series.clone(), held));
    }
}
