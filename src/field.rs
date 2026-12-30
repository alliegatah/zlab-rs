use crate::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Source {
    Unknown,
    Logged,
    Estimate,
    Mixed,
}

impl Source {
    pub fn name(self) -> &'static str {
        match self {
            Source::Unknown => "",
            Source::Logged => "logged",
            Source::Estimate => "estimate",
            Source::Mixed => "mixed",
        }
    }
}

#[derive(Clone)]
pub struct FieldAgent {
    pub active: Vec<Span>,
    pub entries: Vec<f64>,
    pub off_stage: Vec<Span>,
    pub staying: Vec<Span>,
    pub invincible: Vec<Span>,
    pub dodges: Vec<f64>,
    pub off_source: Source,
}

impl Default for FieldAgent {
    fn default() -> Self {
        FieldAgent {
            active: Vec::new(),
            entries: Vec::new(),
            off_stage: Vec::new(),
            staying: Vec::new(),
            invincible: Vec::new(),
            dodges: Vec::new(),
            off_source: Source::Unknown,
        }
    }
}

#[derive(Clone)]
pub struct Field {
    pub end: f64,
    pub agents: Vec<FieldAgent>,
    pub active_source: Source,
    pub off_source: Source,
    pub staying_source: Source,
    pub invincible_logged: bool,
    pub dodges_logged: bool,
}

pub fn is_off_field_skill(id: &str) -> bool {
    match id {
        "1311008" | "1311009" | "1491005" | "1491008" | "1491018" | "1521019" | "1561007" | "1561020" | "1561021" | "1571013" | "1571014" | "1571015"
        | "1181019" | "1181020" | "1621019" | "1621020" | "1621021" | "1621022" | "1411018" | "1411020" | "1411021" | "1411022" | "1331008" | "1611013"
        | "1451007" | "1451010" | "1451015" => true,
        _ => false,
    }
}
pub fn is_on_field_move(h: &Hit, puppet: bool) -> bool {
    if h.is_anomaly || puppet || h.skill_id.is_empty() || is_off_field_skill(&h.skill_id) {
        return false;
    }
    h.category != "Other" && h.category != "Bangboo" && !h.tags.contains("Bangboo")
}
fn is_auto_explosion(id: &str) -> bool {
    id == "1171023" || id == "1171024"
}
pub fn is_staying(modifier: &str) -> bool {
    starts_word(modifier, "SelfBackStageInvincibleModifier")
}
fn is_off_stage_marker(buff: &str) -> bool {
    if starts_word(buff, "Suit_Ability_50431800 AddedDamageRatioModifier_Exsp_01") {
        return true;
    }
    for id in ["13106", "14110", "14117", "14121", "14148", "14157"] {
        if starts_word(buff, &format!("Weapon_Ability_{id} SpRecoverDeltaModifier")) {
            return true;
        }
    }
    false
}
fn is_invincible(buff: &str) -> bool {
    for m in [
        "PerfectEvadeModifier_Invincible",
        "OnStageInvincibleModifier",
        "SwitchOutInvincibleModifier",
        "AstraSwitchOutInvincibleModifier",
        "SelfBackStageInvincibleModifier",
        "InvincibleBuffModifier",
        "Avatar_Invincible_Modifier",
    ] {
        if starts_word(buff, m) {
            return true;
        }
    }
    false
}
fn is_edge(b: u8) -> bool {
    b.is_ascii_whitespace() || b == b'|' || b == b','
}
fn is_invincible_group(groups: &str) -> bool {
    let mut from = 0;
    while from + 10 <= groups.len() {
        let at = find_from(groups, "Invincible", from).unwrap_or(groups.len());
        if at == groups.len() {
            return false;
        }
        let end = at + 10;
        if (at == 0 || is_edge(groups.as_bytes()[at - 1])) && (end == groups.len() || is_edge(groups.as_bytes()[end]) || groups.as_bytes()[end] == b'=') {
            return true;
        }
        from = at + 1;
    }
    false
}
fn mix(logged: bool, estimated: bool) -> Source {
    if logged && estimated {
        Source::Mixed
    } else if logged {
        Source::Logged
    } else if estimated {
        Source::Estimate
    } else {
        Source::Unknown
    }
}
#[derive(Clone, Copy)]
pub struct Change {
    pub t: f64,
    pub actor: usize,
    pub left: bool,
}

fn estimated_switch_ins(hits: &[Hit], info: &[HitInfo], moves: &[usize]) -> Vec<(f64, usize)> {
    let mut out: Vec<(f64, usize)> = Vec::new();
    let mut current: Option<usize> = None;
    let mut last_own = Map::<usize, f64>::default();
    let mut last_kind = Map::<usize, f64>::default();
    for &i in moves {
        let h = &hits[i];
        let who = info[i].actor.unwrap_or(0);
        let t = h.ms();
        let kind: usize = if h.is_quick_assist() {
            1
        } else {
            match h.category.as_str() {
                "Defensive Assist" | "Evasive Assist" => 2,
                "Chain Attack" => 3,
                "Ultimate" => 4,
                _ => 0,
            }
        };
        let absent = if let Some(p) = last_own.get(&who).copied() { t - p >= 2000.0 } else { true };
        last_own.insert(who, t);
        let mut fresh = false;
        if kind > 0 {
            fresh = if let Some(p) = last_kind.get(&(who * 8 + kind)).copied() { t - p >= USE_GAP } else { true };
            last_kind.insert(who * 8 + kind, t);
        }
        let first = current.is_none();
        if first || (fresh && kind != 4) || (current != Some(who) && (fresh || absent)) {
            out.push((if first { 0.0 } else { t }, who));
            current = Some(who);
        }
    }
    out
}
#[derive(Clone, Copy)]
pub struct Position {
    pub t: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Clone, Default)]
pub struct Track {
    pub markers: Vec<Span>,
    pub on_stage: Vec<Span>,
    pub positions: Vec<Position>,
    pub out_tags: Vec<Span>,
    pub outs: Vec<SwitchOut>,
}

fn parked_at(rows: &[Position], leave: f64, back: f64) -> Option<f64> {
    let own = rows.iter().filter(|&r| r.t > leave && r.t < back).copied().collect::<Vec<_>>();
    if own.is_empty() {
        return None;
    }
    let mut k = own.len() - 1;
    let last = &own[k];
    while k > 0 && abs(own[k - 1].x - last.x) < 0.02 && abs(own[k - 1].y - last.y) < 0.02 && abs(own[k - 1].z - last.z) < 0.02 {
        k -= 1;
    }
    Some(own[k].t)
}
impl Track {
    pub fn finish(&self, leave: f64, back: f64) -> Option<f64> {
        let mut any = false;
        for x in &self.outs {
            if x.t < leave - 150.0 || x.t > back {
                continue;
            }
            any = true;
            if x.phase == Some(3.0) {
                return Some(x.t);
            }
        }
        if any {
            return Some(back);
        }
        let mut marker: Option<f64> = None;
        for x in &self.markers {
            if x.s >= leave - 50.0 && x.s <= leave + 5000.0 && x.s <= back {
                marker = Some(x.s);
                break;
            }
        }
        if marker.is_some() {
            return marker;
        }
        for x in &self.on_stage {
            if abs(x.s - leave) <= 150.0 {
                return Some(x.e);
            }
        }
        for x in &self.out_tags {
            if x.s >= leave - 150.0 && x.s < back {
                return Some(x.e);
            }
        }
        parked_at(&self.positions, leave, back)
    }
}

impl Field {
    pub fn of(log: Node<'_>, r: &Registry, cast: &mut Cast, e: &Events, hits: &[Hit], info: &[HitInfo], who: &[usize], duration_ms: f64) -> Option<Field> {
        if who.is_empty() {
            return None;
        }
        let mut end = duration_ms;
        let mut first_hit = f64::INFINITY;
        for h in hits {
            if !h.ours {
                continue;
            }
            end = end.max(h.ms());
            first_hit = first_hit.min(h.ms());
        }
        let mut actor_of = Map::<usize, usize>::default();
        for n in 0..who.len() {
            let _ = actor_of.entry(who[n]).or_insert(n);
        }
        let rina = cast.find("Rina");
        let moves = (0..hits.len())
            .filter(|&i| {
                hits[i].ours
                    && info[i].actor.is_some()
                    && actor_of.contains_key(&info[i].who)
                    && !is_auto_explosion(&hits[i].skill_id)
                    && is_on_field_move(&hits[i], rina == Some(info[i].who))
            })
            .collect::<Vec<_>>();
        let switches = e.switch_ins.iter().filter(|&s| s.kind != Some(70.0)).copied().collect::<Vec<_>>();
        let mut changes: Vec<Change> = Vec::new();
        let mut active_source: Source = Source::Unknown;
        if !switches.is_empty() {
            active_source = Source::Logged;
            let first = &switches[0];
            let mut starter: Option<usize> = None;
            if let Some(f) = first.from {
                starter = actor_of.get(&f).copied();
            }
            if starter.is_none() && !moves.is_empty() && hits[moves[0]].ms() < first.t {
                starter = info[moves[0]].actor;
            }
            if let Some(a) = starter {
                changes.push(Change { t: 0.0, actor: a, left: first.t < first_hit });
            }
            for s in &switches {
                if let Some(a) = actor_of.get(&s.who).copied() {
                    changes.push(Change { t: s.t.max(0.0), actor: a, left: false });
                }
            }
        } else if !moves.is_empty() {
            active_source = Source::Estimate;
            let mut current: Option<usize> = None;
            for &i in &moves {
                let a = info[i].actor;
                if a == current {
                    continue;
                }
                changes.push(Change { t: if current.is_none() { 0.0 } else { hits[i].ms() }, actor: a.unwrap_or(0), left: false });
                current = a;
            }
        }
        let mut agents: Vec<FieldAgent> = Vec::new();
        let mut tracks: Vec<Track> = Vec::new();
        for _ in who {
            agents.push(FieldAgent::default());
            tracks.push(Track::default());
        }
        for i in 0..changes.len() {
            let c = &changes[i];
            let next = if i + 1 < changes.len() { changes[i + 1].t } else { end };
            if !c.left {
                agents[c.actor].entries.push(c.t);
            }
            if next > c.t {
                agents[c.actor].active.push(Span { s: c.t, e: next });
            }
        }
        if active_source == Source::Estimate {
            for a in agents.iter_mut() {
                a.entries.clear();
            }
            for x in estimated_switch_ins(hits, info, &moves) {
                agents[x.1].entries.push(x.0);
            }
        }
        let mut stay_logged = false;
        let mut invincible_logged = false;
        if let Some(spans) = &e.spans {
            for x in spans {
                let Some(a) = actor_of.get(&x.holder).copied() else {
                    continue;
                };
                let stop = x.end.min(end);
                if is_staying(&x.buff) {
                    agents[a].staying.push(Span { s: x.start.max(0.0), e: stop });
                    stay_logged = true;
                }
                if is_off_stage_marker(&x.buff) {
                    tracks[a].markers.push(Span { s: x.start.max(0.0), e: stop });
                }
                if x.end - x.start > 1.0 && x.end - x.start < 4900.0 && starts_word(&x.buff, "OnStageInvincibleModifier") {
                    tracks[a].on_stage.push(Span { s: x.start, e: x.end });
                }
                if is_invincible(&x.buff) {
                    invincible_logged = true;
                    agents[a].invincible.push(Span { s: x.start, e: (x.start + 1.0).max(stop) });
                }
                if starts_word(&x.buff, "PerfectEvadeModifier_Invincible") {
                    agents[a].dodges.push(x.start);
                }
            }
        }
        if let Some(t) = table_at(log, "hits")
            && t.has("attacker_groups")
        {
            for i in 0..t.rows.len() {
                if !is_invincible_group(&t.text(i, "attacker_groups")) {
                    continue;
                }
                let Some(a) = actor_of.get(&cast.add(&r.names, &t.text(i, "attacker"))).copied() else {
                    continue;
                };
                let at = t.num(i, "time_s").unwrap_or(0.0) * 1000.0;
                invincible_logged = true;
                agents[a].invincible.push(Span { s: at, e: at + 1.0 });
            }
        }
        if let Some(t) = table_at(log, "positions") {
            for i in 0..t.rows.len() {
                let Some(a) = actor_of.get(&cast.add(&r.names, &t.text(i, "entity"))).copied() else {
                    continue;
                };
                tracks[a].positions.push(Position {
                    t: t.num(i, "time_s").unwrap_or(0.0) * 1000.0,
                    x: t.num(i, "x").unwrap_or(0.0),
                    y: t.num(i, "y").unwrap_or(0.0),
                    z: t.num(i, "z").unwrap_or(0.0),
                });
            }
        }
        if let Some(t) = table_at(log, "zoneTags") {
            for i in 0..t.rows.len() {
                if t.text(i, "tag") != "Avatar_SwitchOut" {
                    continue;
                }
                let Some(stop) = t.num(i, "end_s") else {
                    continue;
                };
                let Some(a) = actor_of.get(&cast.add(&r.names, &t.text(i, "entity"))).copied() else {
                    continue;
                };
                tracks[a].out_tags.push(Span { s: t.num(i, "start_s").unwrap_or(0.0) * 1000.0, e: stop * 1000.0 });
            }
        }
        for x in &e.switch_outs {
            if let Some(a) = actor_of.get(&x.who).copied() {
                tracks[a].outs.push(*x);
            }
        }
        let mut any_logged = false;
        let mut any_estimated = false;
        let mut stay_estimated = false;
        for n in 0..who.len() {
            tracks[n].positions.sort_by(|x, y| up(x.t, y.t));
            tracks[n].out_tags.sort_by(|x, y| up(x.s, y.s));
            let active = merge_spans(&agents[n].active);
            let staying = merge_spans(&agents[n].staying);
            let stays = cast.is(who[n], "Astra Yao");
            let mut logged = false;
            let mut estimated = false;
            let mut off: Vec<Span> = Vec::new();
            if active.is_empty() {
                if stays && !stay_logged {
                    stay_estimated = true;
                } else {
                    off.push(Span { s: 0.0, e: end });
                }
            } else if active[0].s > 0.0 {
                off.push(Span { s: 0.0, e: active[0].s });
            }
            for i in 0..active.len() {
                let leave = active[i].e;
                let back = if i + 1 < active.len() { active[i + 1].s } else { end };
                if leave >= end {
                    continue;
                }
                let mut done: Option<f64> = None;
                for x in &staying {
                    if x.s <= leave + 1000.0 && x.e > leave {
                        done = Some(x.e);
                        logged = true;
                        break;
                    }
                }
                if done.is_none() && stays && !stay_logged {
                    done = Some(back);
                    estimated = true;
                    stay_estimated = true;
                }
                if done.is_none() {
                    done = tracks[n].finish(leave, back);
                    if done.is_some() {
                        logged = true;
                    } else {
                        estimated = true;
                    }
                }
                let finish = done.unwrap_or(leave + 850.0);
                if back > finish {
                    off.push(Span { s: finish, e: back });
                }
            }
            if logged {
                any_logged = true;
            }
            if estimated {
                any_estimated = true;
            }
            let mut on_stage: Vec<Span> = Vec::new();
            for x in &staying {
                on_stage.push(*x);
                for st in &active {
                    if st.s < x.e - 1.0 {
                        continue;
                    }
                    if st.s - x.e <= 2000.0 {
                        on_stage.push(Span { s: x.e, e: st.s });
                    }
                    break;
                }
            }
            if active_source != Source::Unknown {
                let m = mix(logged || (stays && stay_logged), estimated);
                agents[n].off_source = if m == Source::Unknown { active_source } else { m };
            }
            agents[n].off_stage = subtract_spans(&merge_spans(&off), &merge_spans(&on_stage));
            agents[n].active = active;
            agents[n].staying = staying;
            agents[n].invincible = merge_spans(&agents[n].invincible);
            agents[n].dodges.sort_by(|&x, &y| up(x, y));
        }
        let m = mix(any_logged || stay_logged, any_estimated || stay_estimated);
        Some(Field {
            end,
            agents,
            active_source,
            off_source: if active_source == Source::Unknown || m != Source::Unknown {
                if active_source == Source::Unknown { Source::Unknown } else { m }
            } else {
                active_source
            },
            staying_source: if stay_logged {
                Source::Logged
            } else if stay_estimated {
                Source::Estimate
            } else {
                Source::Unknown
            },
            invincible_logged,
            dodges_logged: e.spans.is_some(),
        })
    }
}

#[derive(Clone, Copy)]
pub struct FieldShares {
    pub active: f64,
    pub off_stage: f64,
    pub staying: f64,
    pub invincible: Option<f64>,
}

impl Field {
    pub fn shares(&self, n: usize) -> Option<FieldShares> {
        if self.active_source == Source::Unknown {
            return None;
        }
        let a = &self.agents[n];
        let len = self.end.max(1.0);
        Some(FieldShares {
            active: span_time(&a.active, 0.0, self.end) / len,
            off_stage: span_time(&a.off_stage, 0.0, self.end) / len,
            staying: span_time(&a.staying, 0.0, self.end) / len,
            invincible: if self.invincible_logged { Some(span_time(&a.invincible, 0.0, self.end) / len) } else { None },
        })
    }
}
