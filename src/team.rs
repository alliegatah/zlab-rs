use crate::*;

#[derive(Clone)]
pub struct AnomalyEvent {
    pub t: f64,
    pub cat: String,
    pub who: usize,
    pub crit: bool,
    pub tags: String,
    pub target: String,
}

#[derive(Clone, Copy)]
pub struct Refringe {
    pub t: f64,
    pub who: Option<usize>,
}

#[derive(Clone)]
pub struct Refringes {
    pub events: Vec<Refringe>,
    pub by: Option<usize>,
    pub from_factors: bool,
}

#[derive(Clone)]
pub struct Team {
    pub events: Events,
    pub anomalies: Vec<AnomalyEvent>,
    pub applications: Vec<AnomalyEvent>,
    pub stun_starts: Vec<f64>,
    pub stun_ends: Vec<f64>,
    pub uses: Uses,
    pub casts: Option<Vec<Option<f64>>>,
    pub refringes: Option<Refringes>,
    pub prompts: Option<Prompts>,
    pub entries: AidEntries,
    pub field: Option<Field>,
}

pub fn is_extra_anomaly(tags: &str) -> bool {
    has_exact_tag(tags, "Alice_TriggerBuffAttack")
}
pub fn applications_of(anomalies: &[AnomalyEvent]) -> Vec<AnomalyEvent> {
    let mut last = Map::<String, f64>::default();
    let mut out: Vec<AnomalyEvent> = Vec::new();
    for e in anomalies {
        if is_extra_anomaly(&e.tags) {
            continue;
        }
        let gap: f64 = match e.cat.as_str() {
            "Burn" => 1500.0,
            "Shock" | "Corruption" => 3000.0,
            _ => 0.0,
        };
        if gap > 0.0 {
            let key = format!("{}|{}", e.cat, e.target);
            let before = last.get(&key).copied();
            last.insert(key, e.t);
            if let Some(p) = before
                && e.t - p <= gap
            {
                continue;
            }
        }
        out.push(e.clone());
    }
    out
}
fn takes_refringe(category: &str, who: usize, by: Option<usize>, cast: &Cast) -> bool {
    if category == "Abloom" || category == "Luminize" {
        return false;
    }
    if let Some(b) = by { !cast.same(who, b) } else { true }
}
fn refringes_of(hits: &[Hit], info: &[HitInfo], cast: &Cast, e: &Events, applications: &[AnomalyEvent]) -> Option<Refringes> {
    let mut by: Option<usize> = None;
    let mut logged = false;
    for i in 0..hits.len() {
        if !hits[i].ours {
            continue;
        }
        if by.is_none() && hits[i].is_anomaly && hits[i].category == "Luminize" {
            by = Some(info[i].who);
        }
        logged = logged || hits[i].unnamed_bonus_mult.is_some();
    }
    let mut gains: Vec<Voidflare> = Vec::new();
    if let Some(v) = &e.voidflares {
        gains = v.rows.iter().filter(|&r| r.change > 0.0).copied().collect::<Vec<_>>();
    }
    if logged {
        let events = (0..hits.len())
            .filter(|&i| {
                hits[i].ours
                    && hits[i].is_anomaly
                    && takes_refringe(&hits[i].category, info[i].who, by, cast)
                    && hits[i].unnamed_bonus_mult.unwrap_or(0.0) > 1.000001
            })
            .map(|i| Refringe { t: hits[i].ms(), who: by })
            .collect::<Vec<_>>();
        if !events.is_empty() || gains.is_empty() {
            return Some(Refringes { events, by, from_factors: true });
        }
    }
    if gains.is_empty() {
        return None;
    }
    let who = by.unwrap_or(gains[0].who);
    let times = (0..hits.len())
        .filter(|&i| hits[i].ours && hits[i].is_anomaly && takes_refringe(&hits[i].category, info[i].who, Some(who), cast))
        .map(|i| hits[i].ms())
        .collect::<Vec<_>>();
    let mut events: Vec<Refringe> = Vec::new();
    let mut counted: Vec<f64> = Vec::new();
    for g in &gains {
        if !times.iter().any(|&x| abs(x - g.t) <= 100.0) {
            continue;
        }
        counted.push(g.t);
        let mut i: f64 = 0.0;
        while i < g.change {
            events.push(Refringe { t: g.t, who: Some(who) });
            i += 1.0;
        }
    }
    let mut holder: Vec<Span> = Vec::new();
    if let Some(spans) = &e.spans {
        for s in spans {
            if !s.buff.contains("RemielleOrigin_LumenPointHolderModifier") {
                continue;
            }
            let n = SpanName::of(&s.buff);
            if n.modifier != "RemielleOrigin_LumenPointHolderModifier" {
                continue;
            }
            if n.caster.is_empty() || cast.names[who] == n.caster || cast.raw_same(&n.caster, who) {
                holder.push(Span { s: s.start, e: s.end });
            }
        }
    }
    if !holder.is_empty()
        && let Some(v) = &e.voidflares
    {
        for a in applications {
            if !takes_refringe(&a.cat, a.who, Some(who), cast) || counted.iter().any(|&x| abs(x - a.t) <= 100.0) {
                continue;
            }
            let mut n: f64 = 0.0;
            for r in &v.rows {
                if r.t < a.t - 100.0 {
                    n = r.balance;
                }
            }
            if n < v.cap || !holder.iter().any(|s| s.s <= a.t && a.t <= s.e) {
                continue;
            }
            events.push(Refringe { t: a.t, who: Some(who) });
        }
        events.sort_by(|a, b| up(a.t, b.t));
    }
    Some(Refringes { events, by: Some(who), from_factors: false })
}
impl Team {
    pub fn build(log: Node<'_>, r: &Registry, cast: &mut Cast, hits: &[Hit], info: &[HitInfo], who: &[usize], duration_ms: f64) -> Team {
        let events = Events::read(log, r, cast, hits, info);
        let prompts = Prompts::of(log, r, cast, &events);
        let field = Field::of(log, r, cast, &events, hits, info, who, duration_ms);
        let mut friendly = Map::<String, bool>::default();
        let mut targets: Vec<(String, f64)> = Vec::new();
        for h in hits {
            if !h.ours || h.target.is_empty() {
                continue;
            }
            if !friendly.contains_key(&h.target) {
                let id = cast.add(&r.names, &h.target);
                friendly.insert(h.target.clone(), who.contains(&id));
            }
            if friendly.get(&h.target).copied().unwrap_or(false) {
                continue;
            }
            let at = targets.iter().position(|t| t.0 == h.target).unwrap_or(targets.len());
            if at == targets.len() {
                targets.push((h.target.clone(), 0.0));
            }
            targets[at].1 += h.damage;
        }
        let mut main = String::new();
        let mut most = f64::NEG_INFINITY;
        for t in &targets {
            if t.1 > most {
                most = t.1;
                main = t.0.clone();
            }
        }
        let mut anomalies: Vec<AnomalyEvent> = Vec::new();
        let mut stun_starts: Vec<f64> = Vec::new();
        let mut stun_ends: Vec<f64> = Vec::new();
        let mut stunned = false;
        for i in 0..hits.len() {
            let h = &hits[i];
            if !h.ours {
                continue;
            }
            let t = h.ms();
            if h.is_anomaly {
                anomalies.push(AnomalyEvent { t, cat: h.category.clone(), who: info[i].who, crit: h.crit, tags: h.tags.clone(), target: h.target.clone() });
            }
            if !h.target.is_empty() && (friendly.get(&h.target).copied().unwrap_or(false) || (!main.is_empty() && h.target != main)) {
                continue;
            }
            if h.during_stun && !stunned {
                stun_starts.push(t);
            }
            if !h.during_stun && stunned {
                stun_ends.push(t);
            }
            stunned = h.during_stun;
        }
        let applications = applications_of(&anomalies);
        let uses = Uses::find(hits, info, &events.cast_rows, &events.decibels);
        let casts = cast_times(hits, info, cast, &uses, &events.energy, &events.decibels);
        let refringes = refringes_of(hits, info, cast, &events, &applications);
        let entries = if events.switch_ins.is_empty() {
            AidEntries::find(hits, info, cast, &casts, &uses, &prompts)
        } else {
            entries_from_switch_ins(&events.switch_ins)
        };
        Team { events, anomalies, applications, stun_starts, stun_ends, uses, casts, refringes, prompts, entries, field }
    }
}
