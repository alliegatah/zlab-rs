use crate::*;

pub const ROUNDING: f64 = 0.006;

pub const GAUGE_SHARE: f64 = 0.9;

pub const NEAR: f64 = 0.0001;

#[derive(Clone, Copy)]
pub struct Part {
    pub hit: usize,
    pub w: f64,
}

#[derive(Clone)]
pub struct BuildupWindow {
    pub parts: Vec<Part>,
    pub atk: f64,
    pub dmg: f64,
}

#[derive(Clone)]
pub struct Windows {
    pub list: Vec<BuildupWindow>,
    pub of: Vec<Option<usize>>,
}

#[derive(Clone, Copy)]
pub struct HitInfo {
    pub who: usize,
    pub actor: Option<usize>,
    pub attr: Attr,
    pub logged: Attr,
    pub agent: Attr,
    pub overridden: bool,
    pub cause_stun: Option<bool>,
}

#[derive(Clone)]
pub struct Gauge {
    pub boss: f64,
    pub open: Vec<Part>,
    pub last_proc: String,
    pub marked: bool,
    pub since_mark: Vec<Part>,
    pub last_marked: Vec<Part>,
    pub fill: f64,
    pub pre: f64,
}

impl Attr {
    pub fn is_standard(self) -> bool {
        match self {
            Attr::Physical | Attr::Fire | Attr::Ice | Attr::Electric | Attr::Ether | Attr::Wind => true,
            _ => false,
        }
    }

    fn gauge(self) -> f64 {
        match self.base() {
            Attr::Physical => 4500.0,
            Attr::Wind => 1875.0,
            _ => 3750.0,
        }
    }

    fn variant(self, agent: Attr) -> Attr {
        let v = if agent == Attr::Unset { self } else { self.on_hit(agent) };
        match v {
            Attr::Frost | Attr::AuricInk | Attr::HonedEdge => v,
            _ => self,
        }
    }
}

fn gauge_attr(h: &Hit, i: HitInfo) -> Attr {
    if i.attr != Attr::Unset {
        return i.attr.base().variant(i.agent);
    }
    if h.is_anomaly {
        let by_name: Attr = match h.category.to_lowercase().as_str() {
            "burn" => Attr::Fire,
            "shock" => Attr::Electric,
            "assault" => Attr::Physical,
            "shatter" => Attr::Ice,
            "corruption" => Attr::Ether,
            "windswept" => Attr::Wind,
            _ => Attr::Unset,
        };
        if by_name != Attr::Unset {
            return by_name.variant(i.agent);
        }
        for t in h.tags.split("|") {
            let a = Attr::of(t);
            if a.is_standard() {
                return a.variant(i.agent);
            }
        }
        return Attr::Unset;
    }
    if i.agent == Attr::Unset { Attr::Unset } else { i.agent.base().variant(i.agent) }
}
fn weighs(i: HitInfo) -> bool {
    if i.actor.is_none() || i.overridden {
        return false;
    }
    let own = i.agent.base();
    if !own.is_standard() || i.attr == Attr::Unset {
        return true;
    }
    i.attr.base() == own
}
pub fn dmg_of(v: Option<f64>) -> Option<f64> {
    let x = v?;
    Some((x * 10000.0).round() / 10000.0)
}
impl Hit {
    fn is_proc(&self) -> bool {
        if !self.is_anomaly {
            return false;
        }
        let c = self.category.to_lowercase();
        if c.contains("disorder") || c.contains("abloom") || c.contains("luminize") {
            return false;
        }
        let s = format!("{} {}", self.tags, self.ability).to_lowercase();
        !(s.contains("extraelementabnormal") || s.contains("abloom") || s.contains("luminize"))
    }
}

fn means(hits: &[Hit], parts: &[Part]) -> Option<(f64, f64)> {
    let mut total: f64 = 0.0;
    let mut atk: f64 = 0.0;
    let mut dmg: f64 = 0.0;
    for p in parts {
        total += p.w;
        atk += p.w * hits[p.hit].atk.unwrap_or(0.0);
        dmg += p.w * dmg_of(hits[p.hit].dmg_bonus_mult).unwrap_or(1.0);
    }
    if total > 0.0 { Some((atk / total, dmg / total)) } else { None }
}
fn span_of(hits: &[Hit], parts: &[Part], proc: &Hit) -> (usize, usize) {
    let atk = proc.atk.unwrap_or(0.0);
    if !(atk > 0.0) {
        return (0, parts.len());
    }
    let dmg = dmg_of(proc.dmg_bonus_mult);
    let mut end = parts.len();
    while end >= 1 {
        let mut total: f64 = 0.0;
        let mut a: f64 = 0.0;
        let mut d: f64 = 0.0;
        let mut best: Option<usize> = None;
        let mut s = end;
        while s > 0 {
            s -= 1;
            let p = &parts[s];
            total += p.w;
            a += p.w * hits[p.hit].atk.unwrap_or(0.0);
            d += p.w * dmg_of(hits[p.hit].dmg_bonus_mult).unwrap_or(1.0);
            if abs(a / total - atk) > atk * NEAR {
                continue;
            }
            if let Some(want) = dmg
                && !(abs(d / total - want) < NEAR)
            {
                continue;
            }
            best = Some(s);
        }
        if let Some(from) = best {
            return (from, end);
        }
        end -= 1;
    }
    (0, parts.len())
}
fn tilt(q: &[f64], x: &[Vec<f64>]) -> Option<Vec<f64>> {
    let k = x[0].len();
    let mut l: Vec<f64> = vec![0.0; k];
    for _ in 0..60 {
        let mut p: Vec<f64> = Vec::new();
        let mut z: f64 = 0.0;
        for j in 0..q.len() {
            let mut s: f64 = 0.0;
            for d in 0..k {
                s += l[d] * x[j][d];
            }
            let v = q[j] * s.exp();
            z += v;
            p.push(v);
        }
        if !(z > 0.0) || !z.is_finite() {
            return None;
        }
        let mut m: Vec<f64> = vec![0.0; k];
        for j in 0..p.len() {
            for a in 0..k {
                m[a] += p[j] / z * x[j][a];
            }
        }
        let mut worst: f64 = 0.0;
        for &v in &m {
            worst = worst.max(abs(v));
        }
        if worst < 0.000000001 {
            return Some(p.iter().copied().map(|v| v / z).collect::<Vec<_>>());
        }
        let mut c: Vec<f64> = vec![0.0; 4];
        for j in 0..p.len() {
            for a in 0..k {
                for b in 0..k {
                    c[a * 2 + b] += p[j] / z * (x[j][a] - m[a]) * (x[j][b] - m[b]);
                }
            }
        }
        if k == 1 {
            if !(c[0] > 0.000000000001) {
                return None;
            }
            l[0] -= m[0] / c[0];
        } else {
            let det = c[0] * c[3] - c[1] * c[2];
            if !(abs(det) > 0.00000000000001) {
                return None;
            }
            l[0] -= (c[3] * m[0] - c[1] * m[1]) / det;
            l[1] -= (c[0] * m[1] - c[2] * m[0]) / det;
        }
    }
    None
}
pub fn estimate(hits: &[Hit], parts: &[Part], proc: &Hit) -> Vec<f64> {
    let q = parts.iter().map(|p| p.w).collect::<Vec<_>>();
    let atk = proc.atk.unwrap_or(0.0);
    let dmg = dmg_of(proc.dmg_bonus_mult);
    let mut cols: Vec<Vec<f64>> = Vec::new();
    if atk > 0.0 {
        cols.push(parts.iter().map(|p| (hits[p.hit].atk.unwrap_or(0.0) - atk) / 1000.0).collect::<Vec<_>>());
    }
    if let Some(d) = dmg {
        cols.push(parts.iter().map(|p| dmg_of(hits[p.hit].dmg_bonus_mult).unwrap_or(1.0) - d).collect::<Vec<_>>());
    }
    let tries: Vec<Vec<usize>> = if cols.len() == 2 {
        vec![vec![0, 1], vec![1], vec![0]]
    } else if cols.len() == 1 {
        vec![vec![0]]
    } else {
        Vec::new()
    };
    for t in &tries {
        let mut x: Vec<Vec<f64>> = Vec::new();
        for j in 0..parts.len() {
            x.push(t.iter().copied().map(|c| cols[c][j]).collect::<Vec<_>>());
        }
        let mut flat = true;
        for row in &x {
            for &v in row {
                flat = flat && abs(v) < 0.000001;
            }
        }
        if flat {
            return q;
        }
        if let Some(w) = tilt(&q, &x) {
            return w;
        }
        if t.len() != 1 {
            continue;
        }
        let mut on = 0;
        let mut low = true;
        let mut high = true;
        for row in &x {
            if abs(row[0]) < 0.000001 {
                on += 1;
            }
            low = low && row[0] > -0.000001;
            high = high && row[0] < 0.000001;
        }
        if on > 0 && (low || high) {
            return (0..q.len()).map(|j| if abs(x[j][0]) < 0.000001 { q[j] } else { 0.0 }).collect::<Vec<_>>();
        }
    }
    q
}
impl BuildupWindow {
    pub fn fits(&self, h: &Hit) -> bool {
        let atk = h.atk.unwrap_or(0.0);
        if !(atk > 0.0) || abs(self.atk - atk) > atk * NEAR {
            return false;
        }
        if let Some(d) = dmg_of(h.dmg_bonus_mult) { abs(self.dmg - d) < NEAR } else { true }
    }
}

pub fn latest(list: &[BuildupWindow], h: &Hit) -> Option<usize> {
    let mut j = list.len();
    let stop = j.saturating_sub(40);
    while j > stop {
        j -= 1;
        if list[j].fits(h) {
            return Some(j);
        }
    }
    None
}
fn closed(hits: &[Hit], parts: &[Part], proc: Option<usize>) -> Option<BuildupWindow> {
    let mut total: f64 = 0.0;
    for p in parts {
        if p.w > 0.0 {
            total += p.w;
        }
    }
    if !(total > 0.0) {
        return None;
    }
    let kept = parts.iter().filter(|&p| p.w > 0.0).map(|p| Part { hit: p.hit, w: p.w / total }).collect::<Vec<_>>();
    if let Some(i) = proc {
        return Some(BuildupWindow { parts: kept, atk: hits[i].atk.unwrap_or(0.0), dmg: dmg_of(hits[i].dmg_bonus_mult).unwrap_or(1.0) });
    }
    let m = means(hits, &kept)?;
    Some(BuildupWindow { parts: kept, atk: m.0, dmg: m.1 })
}
impl Windows {
    pub fn find(hits: &[Hit], info: &[HitInfo]) -> Windows {
        let mut fought = Set::<String>::default();
        for h in hits {
            if h.ours && !fought.contains(&h.target) {
                let _ = fought.insert(h.target.clone());
            }
        }
        let mut keys = Map::<String, usize>::default();
        let mut gauges: Vec<Gauge> = Vec::new();
        let mut key: Vec<Option<usize>> = vec![None; hits.len()];
        let mut logged = false;
        let mut exact = false;
        for i in 0..hits.len() {
            if !fought.contains(&hits[i].target) {
                continue;
            }
            if !hits[i].is_anomaly {
                logged = logged || hits[i].anomaly_buildup.is_some();
                exact = exact || hits[i].buildup_requested.is_some();
            }
            let a = gauge_attr(&hits[i], info[i]);
            if a == Attr::Unset {
                continue;
            }
            let k = slot(&mut keys, format!("{}|{}", hits[i].target, a.name()));
            if k == gauges.len() {
                gauges.push(Gauge {
                    boss: a.gauge(),
                    open: Vec::new(),
                    last_proc: String::new(),
                    marked: false,
                    since_mark: Vec::new(),
                    last_marked: Vec::new(),
                    fill: 0.0,
                    pre: 0.0,
                });
            }
            key[i] = Some(k);
        }
        exact = exact && logged;
        if exact {
            let boss = gauges.iter().map(|g| g.boss).collect::<Vec<_>>();
            for i in 0..hits.len() {
                let Some(k) = key[i] else {
                    continue;
                };
                let took = hits[i].anomaly_buildup.unwrap_or(0.0);
                if hits[i].is_anomaly || !(took > 0.0) {
                    continue;
                }
                gauges[k].pre += took;
                if let Some(want) = hits[i].buildup_requested
                    && took < want - ROUNDING
                {
                    if gauges[k].pre >= boss[k] / 2.0 {
                        gauges[k].boss = gauges[k].boss.min(gauges[k].pre);
                    }
                    gauges[k].pre = 0.0;
                }
            }
        }
        let mut out = Windows { list: Vec::new(), of: vec![None; hits.len()] };
        for i in 0..hits.len() {
            if !fought.contains(&hits[i].target) {
                continue;
            }
            if !hits[i].is_anomaly {
                if let Some(k) = key[i] {
                    gauges[k].take(&mut out, hits, info, i, logged, exact);
                }
                continue;
            }
            if hits[i].is_proc()
                && let Some(k) = key[i]
            {
                gauges[k].proc(&mut out, hits, i, logged, exact);
            }
            out.of[i] = latest(&out.list, &hits[i]);
        }
        out
    }
}

impl Gauge {
    pub fn take(&mut self, out: &mut Windows, hits: &[Hit], info: &[HitInfo], i: usize, logged: bool, exact: bool) {
        let h = &hits[i];
        if !logged {
            let mv = h.damage_mv_pct.unwrap_or(0.0);
            if !(mv > 0.0) || !weighs(info[i]) {
                return;
            }
            let bm = h.buildup_mult.unwrap_or(0.0);
            self.open.push(Part { hit: i, w: mv * (if bm > 0.0 { bm } else { 1.0 }) });
            return;
        }
        let took = h.anomaly_buildup.unwrap_or(0.0);
        if !(took > 0.0) {
            return;
        }
        if !exact {
            if weighs(info[i]) {
                self.open.push(Part { hit: i, w: took });
            }
            return;
        }
        let want = h.buildup_requested.unwrap_or(f64::NAN);
        let w = if abs(took - want) < ROUNDING { want } else { took };
        if weighs(info[i]) {
            self.open.push(Part { hit: i, w });
            self.since_mark.push(Part { hit: i, w });
        }
        self.fill += took;
        if took < want - ROUNDING {
            if let Some(win) = closed(hits, &self.open, None) {
                out.list.push(win);
            }
            self.open.clear();
            self.marked = true;
            self.fill = 0.0;
            self.last_marked = std::mem::take(&mut self.since_mark);
        }
    }

    pub fn proc(&mut self, out: &mut Windows, hits: &[Hit], i: usize, logged: bool, exact: bool) {
        let h = &hits[i];
        let snap = format!("{}{}", part(h.atk), part(dmg_of(h.dmg_bonus_mult)));
        if self.last_proc == snap {
            return;
        }
        self.last_proc = snap;
        let marked = self.marked;
        self.marked = false;
        let mut unmarked = exact && !marked && !self.open.is_empty() && self.fill >= GAUGE_SHARE * self.boss && latest(&out.list, h).is_none();
        if unmarked {
            let span = span_of(hits, &self.open, h);
            unmarked = false;
            if span.0 == 0
                && let Some(m) = means(hits, &self.open[0..span.1])
            {
                let tried = BuildupWindow { parts: Vec::new(), atk: m.0, dmg: m.1 };
                unmarked = tried.fits(h);
            }
        }
        if !exact || unmarked {
            let mut rest: Vec<Part> = Vec::new();
            if !self.open.is_empty() {
                let mut parts = self.open.clone();
                if logged {
                    let span = span_of(hits, &parts, h);
                    rest = parts[span.1..parts.len()].to_vec();
                    parts = parts[span.0..span.1].to_vec();
                } else {
                    let w = estimate(hits, &parts, h);
                    for j in 0..parts.len() {
                        parts[j].w = w[j];
                    }
                }
                if let Some(win) = closed(hits, &parts, Some(i)) {
                    out.list.push(win);
                }
            }
            if unmarked {
                self.fill = 0.0;
                for p in &rest {
                    self.fill += hits[p.hit].anomaly_buildup.unwrap_or(0.0);
                }
            }
            self.open = rest;
        }
        if !exact || latest(&out.list, h).is_some() {
            return;
        }
        for turn in 0..2 {
            if turn == 1 && !marked {
                break;
            }
            let cand = if turn == 0 { self.since_mark.clone() } else { self.last_marked.clone() };
            if cand.is_empty() {
                continue;
            }
            let at = span_of(hits, &cand, h);
            let span = cand[at.0..at.1].to_vec();
            let Some(m) = means(hits, &span) else {
                continue;
            };
            let tried = BuildupWindow { parts: Vec::new(), atk: m.0, dmg: m.1 };
            if !tried.fits(h) {
                continue;
            }
            if let Some(win) = closed(hits, &span, Some(i)) {
                out.list.push(win);
            }
            break;
        }
    }
}
