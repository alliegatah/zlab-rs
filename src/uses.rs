use crate::*;

#[derive(Clone, Copy)]
pub struct Span {
    pub s: f64,
    pub e: f64,
}

pub fn merge_spans(list: &[Span]) -> Vec<Span> {
    let mut v = list.iter().filter(|&x| x.e > x.s).copied().collect::<Vec<_>>();
    v.sort_by(|a, b| up(a.s, b.s));
    let mut out: Vec<Span> = Vec::new();
    for x in &v {
        let n = out.len();
        if n > 0 && x.s <= out[n - 1].e {
            out[n - 1].e = out[n - 1].e.max(x.e);
        } else {
            out.push(*x);
        }
    }
    out
}
pub fn subtract_spans(a: &[Span], b: &[Span]) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    for x in a {
        let mut s = x.s;
        for y in b {
            if y.e <= s || y.s >= x.e {
                continue;
            }
            if y.s > s {
                out.push(Span { s, e: y.s });
            }
            s = s.max(y.e);
        }
        if x.e > s {
            out.push(Span { s, e: x.e });
        }
    }
    out
}
pub fn in_spans(spans: &[Span], t: f64) -> bool {
    let mut lo = 0;
    let mut hi = spans.len();
    while lo < hi {
        let mid = (lo + hi) / 2;
        if spans[mid].e <= t {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo < spans.len() && spans[lo].s <= t
}
pub fn span_time(spans: &[Span], a: f64, b: f64) -> f64 {
    let mut out: f64 = 0.0;
    for x in spans {
        out += (b.min(x.e) - a.max(x.s)).max(0.0);
    }
    out
}
#[derive(Clone, Copy, PartialEq)]
pub struct Use {
    pub who: usize,
    pub ultimate: bool,
    pub n: usize,
}

#[derive(Clone)]
pub struct Edge {
    pub ultimate: bool,
    pub who: usize,
    pub t: f64,
    pub soft: bool,
}

#[derive(Clone)]
pub struct OpenUse {
    pub id: usize,
    pub t: f64,
    pub split: Vec<(String, f64)>,
    pub skills: Vec<String>,
}

#[derive(Clone)]
pub struct Uses {
    pub of: Vec<Option<usize>>,
    pub list: Vec<Use>,
}

impl OpenUse {
    fn split_of(&self, skill: &str) -> f64 {
        for s in &self.split {
            if s.0 == skill {
                return s.1;
            }
        }
        0.0
    }
}

fn is_quick_row(category: &str) -> bool {
    category == "Quick Assist" || category == "Entry Skill" || category == "Assist"
}
impl Uses {
    pub fn find(hits: &[Hit], info: &[HitInfo], rows: &[CastRow], decibels: &[Moment]) -> Uses {
        let mut edges: Vec<Edge> = Vec::new();
        let mut rowed: Vec<(usize, bool)> = Vec::new();
        let mut previous = Map::<usize, usize>::default();
        for i in 0..rows.len() {
            let r = &rows[i];
            let before = previous.get(&r.who).copied();
            previous.insert(r.who, i);
            let ultimate = r.category == "Ultimate";
            if !ultimate && !is_quick_row(&r.category) {
                continue;
            }
            if !rowed.contains(&(r.who, ultimate)) {
                rowed.push((r.who, ultimate));
            }
            if ultimate {
                let by = r.by.to_lowercase();
                let cast = r.activated.is_some() && !(by.contains("energy") || by.contains("adrenaline") || by.contains("sharpness"));
                let fresh = if let Some(p) = before { rows[p].category != "Ultimate" } else { true };
                if cast || fresh {
                    edges.push(Edge { ultimate, who: r.who, t: r.t, soft: !cast });
                }
            } else {
                let fresh = if let Some(p) = before { !is_quick_row(&rows[p].category) || r.t - rows[p].t >= USE_GAP } else { true };
                if fresh {
                    edges.push(Edge { ultimate, who: r.who, t: r.t, soft: false });
                }
            }
        }
        for d in decibels {
            edges.push(Edge { ultimate: true, who: d.who, t: d.t, soft: false });
        }
        let mut out = Uses { of: vec![None; hits.len()], list: Vec::new() };
        let mut open: Vec<OpenUse> = Vec::new();
        let mut at = Map::<usize, usize>::default();
        for i in 0..hits.len() {
            let h = &hits[i];
            if !h.ours || h.is_anomaly {
                continue;
            }
            let ultimate = h.category == "Ultimate";
            if !ultimate && !h.is_quick_assist() {
                continue;
            }
            let who = info[i].who;
            let key = who * 2 + (if ultimate { 1 } else { 0 });
            let t = h.ms();
            let split = h.hit_split.unwrap_or(0.0);
            let o = at.get(&key).copied().unwrap_or(open.len());
            let mut fresh = o == open.len();
            let mut n = 0;
            if !fresh {
                let p = &open[o];
                n = out.list[p.id].n + 1;
                let over = split > 0.0 && p.split_of(&h.skill_id) + split > 1.025;
                if h.skill_id == "1641019" && p.skills.iter().any(|it| it == "1641013") {
                    fresh = over || edges.iter().any(|b| b.ultimate == ultimate && b.who == who && !b.soft && b.t > p.t && b.t <= t + 50.0);
                } else {
                    fresh = edges.iter().any(|b| b.ultimate == ultimate && b.who == who && b.t > p.t + (if b.soft { USE_GAP } else { 0.0 }) && b.t <= t + 50.0)
                        || (!ultimate && t - p.t >= 2000.0)
                        || (!rowed.contains(&(who, ultimate)) && t - p.t >= (if ultimate { 2000.0 } else { USE_GAP }))
                        || (over && t - p.t >= USE_GAP);
                }
            }
            if fresh {
                let u = OpenUse { id: out.list.len(), t, split: Vec::new(), skills: Vec::new() };
                out.list.push(Use { who, ultimate, n });
                if o == open.len() {
                    at.insert(key, o);
                    open.push(u);
                } else {
                    open[o] = u;
                }
            }
            open[o].t = t;
            if !open[o].skills.iter().any(|it| it == &h.skill_id) {
                open[o].skills.push(h.skill_id.clone());
            }
            if split > 0.0 {
                let s = open[o].split.iter().position(|x| x.0 == h.skill_id).unwrap_or_else(|| open[o].split.len());
                if s == open[o].split.len() {
                    open[o].split.push((h.skill_id.clone(), 0.0));
                }
                open[o].split[s].1 += split;
            }
            out.of[i] = Some(open[o].id);
        }
        out
    }
}

#[derive(Clone)]
pub struct CastUse {
    pub who: usize,
    pub t: f64,
    pub last: f64,
    pub skill: String,
    pub key: Option<usize>,
    pub paid: bool,
    pub hits: Vec<usize>,
}

fn is_separate(skill: &str) -> bool {
    match skill {
        "1491008" | "1491018" | "1561006" | "1561009" | "1471012" | "1471013" | "1471014" | "1471015" | "1471016" | "1471017" => true,
        _ => false,
    }
}
fn pair_casts(out: &mut Vec<Option<f64>>, hits: &[Hit], info: &[HitInfo], cast: &Cast, uses: &Uses, spends: &[Moment], ultimate: bool) {
    if spends.is_empty() {
        return;
    }
    let mut open = Map::<usize, usize>::default();
    let mut list: Vec<CastUse> = Vec::new();
    for i in 0..hits.len() {
        let h = &hits[i];
        if !h.ours || h.is_anomaly || h.category != (if ultimate { "Ultimate" } else { "EX Special" }) {
            continue;
        }
        let t = h.ms();
        let who = info[i].who;
        let key = uses.of[i];
        let at = open.get(&who).copied().unwrap_or(list.len());
        let mut fresh = at == list.len();
        if !fresh {
            let u = &list[at];
            fresh = if key.is_some() { u.key != key } else { t - u.last >= USE_GAP || (u.skill != h.skill_id && is_separate(&h.skill_id)) };
        }
        if fresh {
            open.insert(who, list.len());
            let paid = !h.skill_id.is_empty() && (ultimate || !is_unpaid_ex(&h.skill_id));
            list.push(CastUse { who, t, last: t, skill: h.skill_id.clone(), key, paid, hits: vec![i] });
            continue;
        }
        list[at].last = t;
        list[at].skill = h.skill_id.clone();
        list[at].hits.push(i);
    }
    let mut taken = vec![false; spends.len()];
    let mut started = Map::<usize, f64>::default();
    for u in &list {
        let after = started.get(&u.who).copied().unwrap_or(f64::NEG_INFINITY);
        started.insert(u.who, u.t);
        if !u.paid {
            continue;
        }
        for k in 0..spends.len() {
            let s = &spends[k];
            if taken[k] || !cast.same(s.who, u.who) || s.t > u.t || s.t < u.t - 1500.0 || s.t <= after {
                continue;
            }
            taken[k] = true;
            for &i in &u.hits {
                out[i] = Some(s.t);
            }
            break;
        }
    }
}
pub fn cast_times(hits: &[Hit], info: &[HitInfo], cast: &Cast, uses: &Uses, energy: &[Spend], decibels: &[Moment]) -> Option<Vec<Option<f64>>> {
    let mut out: Vec<Option<f64>> = vec![None; hits.len()];
    if !energy.iter().any(|e| e.derived) {
        pair_casts(&mut out, hits, info, cast, uses, &energy.iter().map(|e| Moment { t: e.t, who: e.who }).collect::<Vec<_>>(), false);
    }
    pair_casts(&mut out, hits, info, cast, uses, decibels, true);
    if out.iter().any(|&x| x.is_some()) { Some(out) } else { None }
}
