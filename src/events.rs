use crate::*;

pub const USE_GAP: f64 = 1000.0;

pub const REFRINGE_GAIN: f64 = 100.0;

#[derive(Clone)]
pub struct CastRow {
    pub t: f64,
    pub who: usize,
    pub category: String,
    pub activated: Option<f64>,
    pub by: String,
}

#[derive(Clone, Copy)]
pub struct SwitchIn {
    pub t: f64,
    pub who: usize,
    pub from: Option<usize>,
    pub kind: Option<f64>,
    pub aid: Option<f64>,
    pub avatar: Option<f64>,
}

#[derive(Clone, Copy)]
pub struct SwitchOut {
    pub t: f64,
    pub who: usize,
    pub phase: Option<f64>,
}

#[derive(Clone, Copy)]
pub struct Spend {
    pub t: f64,
    pub who: usize,
    pub amount: f64,
    pub single: bool,
    pub derived: bool,
    pub from_costs: bool,
}

#[derive(Clone, Copy)]
pub struct Moment {
    pub t: f64,
    pub who: usize,
}

#[derive(Clone)]
pub struct Buff {
    pub modifier: String,
    pub prefix: String,
    pub caster: Option<usize>,
}

#[derive(Clone)]
pub struct BuffSpan {
    pub buff: String,
    pub n: usize,
    pub holder: usize,
    pub stat: String,
    pub start: f64,
    pub end: f64,
}

#[derive(Clone, Copy)]
pub struct HpLoss {
    pub who: usize,
    pub t: f64,
    pub share: f64,
}

#[derive(Clone)]
pub struct HitTaken {
    pub t: f64,
    pub target: usize,
    pub reaction: Option<String>,
}

#[derive(Clone)]
pub struct ShieldEvent {
    pub t: f64,
    pub who: usize,
    pub event: String,
    pub amount: f64,
    pub rise: bool,
    pub source: String,
}

#[derive(Clone)]
pub struct Started {
    pub t: f64,
    pub who: usize,
    pub skill: String,
}

#[derive(Clone, Copy)]
pub struct Voidflare {
    pub t: f64,
    pub who: usize,
    pub change: f64,
    pub balance: f64,
}

#[derive(Clone)]
pub struct Voidflares {
    pub rows: Vec<Voidflare>,
    pub cap: f64,
}

#[derive(Clone, Copy)]
pub struct VeilSpan {
    pub caster: Option<usize>,
    pub holder: usize,
    pub start: f64,
    pub end: f64,
}

#[derive(Clone)]
pub struct VeilMark {
    pub t: f64,
    pub kind: String,
    pub caster: usize,
    pub event: String,
}

#[derive(Clone)]
pub struct EnemyState {
    pub group: String,
    pub s: f64,
    pub e: f64,
}

#[derive(Clone)]
pub struct DecibelEvents {
    pub interrupts: Vec<f64>,
    pub perfect_dodges: Vec<f64>,
}

#[derive(Clone, Copy)]
pub struct AnomalyBuff {
    pub t: f64,
    pub end: Option<f64>,
    pub attr: Attr,
    pub refreshes: f64,
}

#[derive(Clone)]
pub struct StunEdges {
    pub starts: Vec<f64>,
    pub ends: Vec<f64>,
    pub from_hits: bool,
    pub late: f64,
}

#[derive(Clone, Default)]
pub struct Events {
    pub cast_rows: Vec<CastRow>,
    pub switch_ins: Vec<SwitchIn>,
    pub switch_outs: Vec<SwitchOut>,
    pub energy: Vec<Spend>,
    pub unpriced: Vec<usize>,
    pub decibels: Vec<Moment>,
    pub decibel_events: Option<DecibelEvents>,
    pub spans: Option<Vec<BuffSpan>>,
    pub buffs: Vec<Buff>,
    pub hp_losses: Option<Vec<HpLoss>>,
    pub hp_gains: Option<Vec<Moment>>,
    pub hits_taken: Option<Vec<HitTaken>>,
    pub shields: Option<Vec<ShieldEvent>>,
    pub started: Option<Vec<Started>>,
    pub stun_resets: Option<Vec<f64>>,
    pub stun_edges: Option<StunEdges>,
    pub voidflares: Option<Voidflares>,
    pub veils: Option<Vec<VeilSpan>>,
    pub veil_marks: Option<Vec<VeilMark>>,
    pub enemy_states: Option<Vec<EnemyState>>,
    pub anomaly_buffs: Option<Vec<AnomalyBuff>>,
}

impl Hit {
    pub fn ms(&self) -> f64 {
        self.time_sec * 1000.0
    }

    pub fn is_quick_assist(&self) -> bool {
        if self.is_anomaly {
            return false;
        }
        if self.ability.to_lowercase().starts_with("quick assist:") {
            return true;
        }
        if !self.tags.trim().is_empty() {
            return has_tag(&self.tags, "BeHitAid");
        }
        self.category == "Quick Assist"
    }
}

impl Table {
    pub fn ms(&self, i: usize, column: &str) -> f64 {
        self.num(i, column).unwrap_or(0.0) * 1000.0
    }

    pub fn blank(&self, i: usize, column: &str) -> bool {
        self.text(i, column).is_empty()
    }
}

impl Events {
    pub fn read(log: Node<'_>, r: &Registry, cast: &mut Cast, hits: &[Hit], info: &[HitInfo]) -> Events {
        let mut e = Events::default();
        let repair = Repair::of(log);
        if let Some(t) = table_at(log, "casts") {
            for i in 0..t.rows.len() {
                let mut row = CastRow {
                    t: t.ms(i, "time_s"),
                    who: cast.add(&r.names, &t.text(i, "member")),
                    category: t.text(i, "category"),
                    activated: None,
                    by: t.text(i, "activated_by"),
                };
                if let Some(a) = t.num(i, "activated_s") {
                    row.activated = Some(a * 1000.0);
                }
                if let Some(fixed) = repair.casts.get(&i) {
                    row.by = fixed.by.clone();
                    row.activated = fixed.time.map(|a| a * 1000.0);
                }
                e.cast_rows.push(row);
            }
            e.cast_rows.sort_by(|a, b| up(a.t, b.t));
        }
        if let Some(t) = table_at(log, "switchIns") {
            for i in 0..t.rows.len() {
                e.switch_ins.push(SwitchIn {
                    t: t.ms(i, "time_s"),
                    who: cast.add(&r.names, &t.text(i, "member")),
                    from: if t.blank(i, "other") { None } else { Some(cast.add(&r.names, &t.text(i, "other"))) },
                    kind: t.num(i, "switch_type"),
                    aid: t.num(i, "aid_type"),
                    avatar: t.num(i, "avatar_switch_type"),
                });
            }
            e.switch_ins.sort_by(|a, b| up(a.t, b.t));
        }
        if let Some(t) = table_at(log, "switchOuts") {
            for i in 0..t.rows.len() {
                e.switch_outs.push(SwitchOut { t: t.ms(i, "time_s"), who: cast.add(&r.names, &t.text(i, "member")), phase: t.num(i, "phase") });
            }
            e.switch_outs.sort_by(|a, b| up(a.t, b.t));
        }
        let resources = table_at(log, "resourceEvents");
        e.read_energy(&resources, r, cast, hits, info);
        if let Some(t) = &resources {
            for i in 0..t.rows.len() {
                if t.text(i, "resource") == "Decibels" && t.num(i, "change").unwrap_or(0.0) < 0.0 {
                    e.decibels.push(Moment { t: t.ms(i, "time_s"), who: cast.add(&r.names, &t.text(i, "member")) });
                }
            }
            e.decibels.sort_by(|a, b| up(a.t, b.t));
            e.voidflares = voidflares_of(t, r, cast);
            e.decibel_events = decibel_events_of(t, log, hits, info);
        }
        e.read_spans(log, r, cast);
        e.read_health(log, r, cast);
        if !repair.starts.is_empty() {
            let mut list =
                repair.starts.iter().map(|s| Started { t: s.time * 1000.0, who: cast.add(&r.names, &s.member), skill: s.skill.clone() }).collect::<Vec<_>>();
            list.sort_by(|a, b| up(a.t, b.t));
            e.started = Some(list);
        }
        if let Some(t) = table_at(log, "stunTimer") {
            let mut list = (0..t.rows.len()).filter(|&i| t.text(i, "event") == "reset").map(|i| t.ms(i, "time_s")).collect::<Vec<_>>();
            list.sort_by(|&a, &b| up(a, b));
            e.stun_resets = Some(list);
            e.stun_edges = Some(timer_edges(&t));
        }
        e.veil_marks = veil_marks_of(log, r, cast);
        e.enemy_states = enemy_states_of(log);
        e
    }

    fn read_health(&mut self, log: Node<'_>, r: &Registry, cast: &mut Cast) {
        if let Some(n) = log.get("hpEvents")
            && let Some(t) = Table::from_json(n)
        {
            let mut losses: Vec<HpLoss> = Vec::new();
            let mut gains: Vec<Moment> = Vec::new();
            for i in 0..t.rows.len() {
                let change = t.num(i, "change").unwrap_or(0.0);
                let most = t.num(i, "max_hp").unwrap_or(0.0);
                let who = cast.add(&r.names, &t.text(i, "member"));
                if change < 0.0 && most > 0.0 {
                    losses.push(HpLoss { who, t: t.ms(i, "time_s"), share: -change / most });
                }
                if change > 0.0 {
                    gains.push(Moment { t: t.ms(i, "time_s"), who });
                }
            }
            gains.sort_by(|a, b| up(a.t, b.t));
            if !t.rows.is_empty() {
                self.hp_losses = Some(losses);
            }
            self.hp_gains = Some(gains);
        }
        if let Some(n) = log.get("hitsTaken")
            && let Some(t) = Table::from_json(n)
        {
            let mut list: Vec<HitTaken> = Vec::new();
            for i in 0..t.rows.len() {
                let reaction = t.text(i, "reaction_applied");
                list.push(HitTaken {
                    t: t.ms(i, "time_s"),
                    target: cast.add(&r.names, &t.text(i, "target")),
                    reaction: if reaction.is_empty() { None } else { Some(reaction.clone()) },
                });
            }
            list.sort_by(|a, b| up(a.t, b.t));
            self.hits_taken = Some(list);
        }
        if let Some(n) = log.get("shieldEvents")
            && let Some(t) = Table::from_json(n)
        {
            let mut list: Vec<ShieldEvent> = Vec::new();
            for i in 0..t.rows.len() {
                let event = t.text(i, "event");
                let amount = t.num(i, "amount").unwrap_or(0.0);
                list.push(ShieldEvent {
                    t: t.ms(i, "time_s"),
                    who: cast.add(&r.names, &t.text(i, "member")),
                    amount,
                    rise: (event == "seen" || event == "refilled") && amount > 0.0,
                    event,
                    source: t.text(i, "source"),
                });
            }
            list.sort_by(|a, b| up(a.t, b.t));
            self.shields = Some(list);
        }
    }
}

fn anomaly_buff_attr(id: usize) -> Attr {
    match if id > 1000 && id < 10000 { id % 1000 } else { id } {
        1 | 16 => Attr::Ice,
        2 | 12 => Attr::Fire,
        3 | 13 => Attr::Electric,
        4 => Attr::Physical,
        5 | 15 => Attr::Ether,
        8 => Attr::Wind,
        _ => Attr::Unset,
    }
}
fn timer_edges(t: &Table) -> StunEdges {
    let mut count: Vec<(String, usize)> = Vec::new();
    for i in 0..t.rows.len() {
        if t.text(i, "event") != "start" {
            continue;
        }
        let enemy = t.text(i, "enemy");
        let at = count.iter().position(|c| c.0 == enemy).unwrap_or(count.len());
        if at == count.len() {
            count.push((enemy.clone(), 0));
        }
        count[at].1 += 1;
    }
    let mut most = 0;
    for i in 0..count.len() {
        if count[i].1 > count[most].1 {
            most = i;
        }
    }
    let mut out = StunEdges { starts: Vec::new(), ends: Vec::new(), from_hits: false, late: 0.0 };
    for i in 0..t.rows.len() {
        if !count.is_empty() && t.text(i, "enemy") != count[most].0 {
            continue;
        }
        let at = t.num(i, "time_s").unwrap_or(0.0);
        match t.text(i, "event").as_str() {
            "start" => {
                out.starts.push(at);
            }
            "end" => {
                out.ends.push(at);
            }
            _ => {}
        }
    }
    out.starts.sort_by(|&a, &b| up(a, b));
    out.ends.sort_by(|&a, &b| up(a, b));
    out
}
#[derive(Clone)]
pub struct RawBuff {
    pub t: f64,
    pub end: Option<f64>,
    pub buff: String,
    pub holder: String,
    pub plain: bool,
    pub attr: Attr,
    pub refreshes: f64,
}

impl Events {
    fn read_spans(&mut self, log: Node<'_>, r: &Registry, cast: &mut Cast) {
        let Some(t) = table_at(log, "buffSpans") else {
            return;
        };
        let mut list: Vec<BuffSpan> = Vec::with_capacity(t.rows.len());
        let mut veils: Vec<VeilSpan> = Vec::new();
        let mut raw: Vec<RawBuff> = Vec::new();
        let mut known = Map::<String, usize>::default();
        for i in 0..t.rows.len() {
            let end = t.num(i, "end_s");
            let buff = t.text(i, "buff");
            let n = known.get(&buff).copied().unwrap_or(self.buffs.len());
            if n == self.buffs.len() {
                let name = SpanName::of(&buff);
                let caster: Option<usize> = if name.caster.is_empty() { None } else { Some(cast.add(&r.names, &name.caster)) };
                self.buffs.push(Buff { modifier: name.modifier.clone(), prefix: name.prefix.clone(), caster });
                known.insert(buff.clone(), n);
            }
            let s = BuffSpan {
                buff,
                n,
                holder: cast.add(&r.names, &t.text(i, "holder")),
                stat: t.text(i, "stat"),
                start: t.ms(i, "start_s"),
                end: if let Some(x) = end { x * 1000.0 } else { f64::INFINITY },
            };
            if s.buff.starts_with("ThemeSpaceBuff") && s.stat.is_empty() {
                let caster: Option<usize> = if let Some(b) = last_brackets(&s.buff) { Some(cast.add(&r.names, &b.1)) } else { None };
                veils.push(VeilSpan { caster, holder: s.holder, start: s.start, end: s.end });
            }
            if s.buff.contains("RemielleOrigin_LumenPointHolderModifier")
                && let Some(b) = last_brackets(&s.buff)
            {
                let _ = cast.add(&r.names, &b.1);
            }
            if is_abnormal_buff(&s.buff) {
                let mut id = 0;
                let mut k = 13;
                while k < s.buff.len() && k < 22 && s.buff.as_bytes()[k].is_ascii_digit() {
                    id = id * 10 + (s.buff.as_bytes()[k] - b'0') as usize;
                    k += 1;
                }
                let attr = anomaly_buff_attr(id);
                let start = t.num(i, "start_s").unwrap_or(0.0);
                if attr != Attr::Unset && start >= 0.0 {
                    raw.push(RawBuff {
                        t: start,
                        end,
                        buff: s.buff.clone(),
                        holder: t.text(i, "holder"),
                        plain: t.is_null(i, "stat"),
                        attr,
                        refreshes: t.num(i, "refreshes").unwrap_or(0.0),
                    });
                }
            }
            list.push(s);
        }
        veils.sort_by(|a, b| up(a.start, b.start));
        self.veils = Some(veils);
        self.spans = Some(list);
        self.anomaly_buffs = Some(anomaly_buffs_of(&raw));
    }
}

fn anomaly_buffs_of(raw: &[RawBuff]) -> Vec<AnomalyBuff> {
    let mut count: Vec<(String, usize)> = Vec::new();
    for b in raw {
        if !b.plain {
            continue;
        }
        let at = count.iter().position(|c| c.0 == b.holder).unwrap_or(count.len());
        if at == count.len() {
            count.push((b.holder.clone(), 0));
        }
        count[at].1 += 1;
    }
    let mut out: Vec<AnomalyBuff> = Vec::new();
    if count.is_empty() {
        return out;
    }
    let mut best = 0;
    for i in 1..count.len() {
        if count[i].1 > count[best].1 {
            best = i;
        }
    }
    for b in raw {
        if !b.plain || b.holder != count[best].0 {
            continue;
        }
        let end = b.end.unwrap_or(f64::INFINITY);
        let again = raw.iter().filter(|&x| !x.plain && x.buff == b.buff && x.holder == b.holder && x.t > b.t && x.t <= end).map(|x| x.t).collect::<Vec<_>>();
        let timed = b.refreshes > 0.0 && again.len() as f64 == b.refreshes;
        out.push(AnomalyBuff { t: b.t, end: b.end, attr: b.attr, refreshes: if timed { 0.0 } else { b.refreshes } });
        if timed {
            for &a in &again {
                out.push(AnomalyBuff { t: a, end: b.end, attr: b.attr, refreshes: 0.0 });
            }
        }
    }
    out.sort_by(|a, b| up(a.t, b.t));
    out
}
fn veil_marks_of(log: Node<'_>, r: &Registry, cast: &mut Cast) -> Option<Vec<VeilMark>> {
    let t = table_at(log, "veils")?;
    let mut order = (0..t.rows.len()).map(|i| (t.num(i, "time_s").unwrap_or(0.0), i)).collect::<Vec<_>>();
    order.sort_by(|&a, &b| up(a.0, b.0));
    let mut caster = Map::<String, usize>::default();
    let mut out: Vec<VeilMark> = Vec::new();
    for &o in &order {
        let i = o.1;
        let event = t.text(i, "event");
        if event != "open" && event != "extend" {
            continue;
        }
        let by = t.text(i, "by");
        let kind = t.text(i, "veil");
        let mut who: Option<usize> = None;
        if !by.is_empty() && !by.to_lowercase().starts_with("unknown") {
            let at = by.find("(").unwrap_or(by.len());
            let mut name = by[0..at].trim_end().to_string();
            for tail in ["EX Special", "Ultimate", "Veil re-trigger"] {
                if name.ends_with(&format!(" {tail}")) {
                    name = name[0..name.len() - tail.len()].trim_end().to_string();
                    break;
                }
            }
            who = Some(cast.add(&r.names, &name));
        }
        if let Some(w) = who {
            if event == "open" {
                caster.insert(kind.clone(), w);
            }
        } else {
            who = caster.get(&kind).copied();
        }
        if let Some(w) = who {
            out.push(VeilMark { t: o.0 * 1000.0, kind, caster: w, event });
        }
    }
    Some(out)
}
fn groups_of(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let parts = text.split_whitespace().collect::<Vec<_>>();
    let mut i = 0;
    while i < parts.len() {
        if parts[i] == "group" && i + 1 < parts.len() && parts[i + 1].as_bytes()[0].is_ascii_digit() {
            i += 2;
            continue;
        }
        if !out.iter().any(|it| it == parts[i]) {
            out.push(parts[i].to_string());
        }
        i += 1;
    }
    out
}
#[derive(Clone)]
pub struct OpenState {
    pub entity: String,
    pub group: String,
    pub s: f64,
}

fn enemy_states_of(log: Node<'_>) -> Option<Vec<EnemyState>> {
    let t = table_at(log, "hitStates")?;
    let mut team = Set::<String>::default();
    if let Some(m) = table_at(log, "startingStats") {
        for i in 0..m.rows.len() {
            let _ = team.insert(m.text(i, "member"));
        }
    }
    let end = loose(log, "durationSeconds") * 1000.0;
    let mut order = (0..t.rows.len())
        .filter(|&i| !t.is_null(i, "entity") && !team.contains(&t.text(i, "entity")))
        .map(|i| (t.num(i, "time_s").unwrap_or(0.0), i))
        .collect::<Vec<_>>();
    order.sort_by(|&a, &b| up(a.0, b.0));
    let mut out: Vec<EnemyState> = Vec::new();
    let mut open: Vec<OpenState> = Vec::new();
    for &o in &order {
        let entity = t.text(o.1, "entity");
        let now = groups_of(&t.text(o.1, "groups"));
        let at = o.0 * 1000.0;
        let mut kept: Vec<OpenState> = Vec::new();
        for s in &open {
            if s.entity == entity && !now.iter().any(|it| it == &s.group) {
                out.push(EnemyState { group: s.group.clone(), s: s.s, e: at });
            } else {
                kept.push(s.clone());
            }
        }
        open = kept;
        for g in &now {
            if open.iter().any(|s| s.entity == entity && s.group == *g) {
                continue;
            }
            open.push(OpenState { entity: entity.clone(), group: g.clone(), s: at });
        }
    }
    for s in &open {
        out.push(EnemyState { group: s.group.clone(), s: s.s, e: s.s.max(end) });
    }
    Some(out)
}
fn voidflares_of(t: &Table, r: &Registry, cast: &mut Cast) -> Option<Voidflares> {
    let mut out = Voidflares { rows: Vec::new(), cap: 3.0 };
    let mut capped = false;
    for i in 0..t.rows.len() {
        let what = t.text(i, "resource");
        let balance = t.num(i, "balance_after").unwrap_or(0.0);
        if what == "MaxLumenBullet" && balance > 0.0 && !capped {
            out.cap = balance;
            capped = true;
        }
        if what != "CurrentLumenBullet" {
            continue;
        }
        out.rows.push(Voidflare { t: t.ms(i, "time_s"), who: cast.add(&r.names, &t.text(i, "member")), change: t.num(i, "change").unwrap_or(0.0), balance });
    }
    if out.rows.is_empty() {
        return None;
    }
    out.rows.sort_by(|a, b| up(a.t, b.t));
    Some(out)
}
fn distinct(xs: &[f64]) -> Vec<f64> {
    let mut v = xs.to_vec();
    v.sort_by(|&a, &b| up(a, b));
    v.dedup();
    v
}
fn decibel_events_of(t: &Table, log: Node<'_>, hits: &[Hit], info: &[HitInfo]) -> Option<DecibelEvents> {
    let mut tens: Vec<f64> = Vec::new();
    let mut dodges: Vec<f64> = Vec::new();
    let mut any = false;
    for i in 0..t.rows.len() {
        if t.text(i, "resource") != "Decibels" || t.blank(i, "source") {
            continue;
        }
        any = true;
        let source = t.text(i, "source");
        let at = js_round(t.ms(i, "time_s"));
        if source.contains("+10: Interrupt") {
            tens.push(at);
        }
        let from = source.find("+20: ").unwrap_or(source.len());
        if from < source.len()
            && source[from + 5..source.len()].contains("Perfect Dodge")
            && has_word(&t.text(i, "attached_this_tick"), "PerfectEvadeModifier_Invincible")
        {
            dodges.push(at);
        }
    }
    if !any {
        return None;
    }
    tens = distinct(&tens);
    let mut cuts: Vec<f64> = Vec::new();
    if let Some(s) = table_at(log, "switchIns") {
        cuts = (0..s.rows.len()).filter(|&i| s.text(i, "label") == "Chain Attack").map(|i| s.ms(i, "time_s")).collect::<Vec<_>>();
    }
    let mut chain = tens.iter().copied().map(|x| cuts.iter().any(|&c| abs(c - x) <= 300.0)).collect::<Vec<_>>();
    let mut last: Option<(usize, f64)> = None;
    for i in 0..hits.len() {
        let h = &hits[i];
        if !h.ours || h.is_anomaly || !starts_word(if h.category.is_empty() { h.ability.as_str() } else { h.category.as_str() }, "Chain Attack") {
            continue;
        }
        let at = h.ms();
        let mut first = true;
        if let Some(l) = last {
            first = l.0 != info[i].who || at - l.1 > USE_GAP;
        }
        last = Some((info[i].who, at));
        if !first {
            continue;
        }
        let mut lead: Option<usize> = None;
        for k in 0..tens.len() {
            if !chain[k] && tens[k] < at && at - tens[k] <= 1100.0 {
                lead = Some(k);
            }
        }
        if let Some(k) = lead {
            chain[k] = true;
        }
    }
    Some(DecibelEvents { interrupts: (0..tens.len()).filter(|&k| !chain[k]).map(|k| tens[k]).collect::<Vec<_>>(), perfect_dodges: distinct(&dodges) })
}
impl Events {
    fn read_energy(&mut self, resources: &Option<Table>, r: &Registry, cast: &mut Cast, hits: &[Hit], info: &[HitInfo]) {
        let mut listed: Vec<Spend> = Vec::new();
        let mut seen: Vec<usize> = Vec::new();
        let mut any = false;
        if let Some(t) = resources {
            for i in 0..t.rows.len() {
                let who = cast.add(&r.names, &t.text(i, "member"));
                if !seen.contains(&who) {
                    seen.push(who);
                }
                if t.text(i, "resource") != "Energy" {
                    continue;
                }
                any = true;
                let change = t.num(i, "change").unwrap_or(0.0);
                if change < 0.0 {
                    listed.push(Spend {
                        t: t.ms(i, "time_s"),
                        who,
                        amount: -change,
                        single: t.num(i, "writes").unwrap_or(1.0) <= 1.0,
                        derived: false,
                        from_costs: false,
                    });
                }
            }
        }
        if !any {
            seen.clear();
        }
        let rows = (0..hits.len()).filter(|&i| hits[i].ours && !seen.contains(&info[i].who)).collect::<Vec<_>>();
        if !rows.is_empty() || !any {
            self.spends_from_casts(r, cast, hits, info, &rows);
        }
        if any {
            for s in &listed {
                self.energy.push(*s);
            }
            self.energy.sort_by(|a, b| up(a.t, b.t));
        }
    }
}

pub fn threshold(h: &Hit) -> Option<f64> {
    if !h.attacker_stats.contains("Actor_SPThreashold=") {
        return None;
    }
    let v = kv(&h.attacker_stats, "Actor_SPThreashold")?;
    if v > 0.0 && v < 999.0 { Some(v) } else { None }
}
pub fn is_unpaid_ex(skill: &str) -> bool {
    match skill {
        "1491008" | "1491018" | "1561006" | "1641023" | "1571014" | "1571015" | "1621020" | "1621022" => true,
        _ => false,
    }
}
#[derive(Clone)]
pub struct ExUse {
    pub t: f64,
    pub who: usize,
    pub amount: Option<f64>,
    pub single: bool,
    pub last: f64,
    pub skills: Vec<String>,
    pub skill: String,
    pub held: Vec<(f64, f64, f64)>,
}

impl Events {
    fn spends_from_casts(&mut self, r: &Registry, cast: &Cast, hits: &[Hit], info: &[HitInfo], rows: &[usize]) {
        let from_stats = rows.iter().any(|&i| hits[i].attacker_stats.contains("Actor_SPThreashold="));
        let mut known: Vec<(usize, f64, f64)> = Vec::new();
        let mut uses: Vec<ExUse> = Vec::new();
        let mut open = Map::<usize, usize>::default();
        for &i in rows {
            if let Some(v) = threshold(&hits[i]) {
                known.push((info[i].who, hits[i].ms(), v));
            }
        }
        for &i in rows {
            let h = &hits[i];
            if h.is_anomaly || h.skill_id.is_empty() || !has_exact_tag(&h.tags, "ExSp") || is_unpaid_ex(&h.skill_id) {
                continue;
            }
            let t = h.ms();
            let who = info[i].who;
            let recast = match h.skill_id.as_str() {
                "1561010" | "1481011" | "1481012" | "1481013" => true,
                _ => false,
            };
            let mut at = open.get(&who).copied().unwrap_or(uses.len());
            if at < uses.len() && (t - uses[at].last >= USE_GAP || (recast && uses[at].skill != h.skill_id)) {
                at = uses.len();
            }
            if at == uses.len() {
                let drained = match h.skill_id.as_str() {
                    "1461009" | "1461022" | "1621007" | "1621008" => true,
                    _ => false,
                };
                uses.push(ExUse { t, who, amount: None, single: !drained, last: t, skills: Vec::new(), skill: String::new(), held: Vec::new() });
                open.insert(who, at);
            }
            uses[at].last = t;
            uses[at].skill = h.skill_id.clone();
            if !uses[at].skills.iter().any(|it| it == &h.skill_id) {
                uses[at].skills.push(h.skill_id.clone());
            }
            if !from_stats && let Some(c) = r.ex_held.get(&h.skill_id).copied() {
                uses[at].held.push((t, c.0, c.1));
            }
            if let Some(v) = threshold(h) {
                uses[at].amount = Some(v.min(uses[at].amount.unwrap_or(v)));
            }
        }
        for u in &uses {
            if !from_stats {
                if !u.held.is_empty() {
                    self.energy.push(Spend { t: u.t, who: u.who, amount: u.held[0].1, single: false, derived: true, from_costs: true });
                    for &h in &u.held {
                        self.energy.push(Spend { t: h.0, who: u.who, amount: h.2, single: false, derived: true, from_costs: true });
                    }
                    continue;
                }
                let mut price: Option<f64> = None;
                for s in &u.skills {
                    if let Some(c) = r.ex_costs.get(s).copied() {
                        price = Some(c);
                    } else if r.ex_free.contains(s) {
                        price = Some(0.0);
                    }
                    if price.is_some() {
                        break;
                    }
                }
                let Some(amount) = price else {
                    if !self.unpriced.contains(&u.who) {
                        self.unpriced.push(u.who);
                    }
                    continue;
                };
                let lead = if !cast.is(u.who, "Astra Yao") {
                    0.0
                } else if u.skills[0] == "1311008" {
                    1000.0
                } else if u.skills[0] == "1311009" {
                    1700.0
                } else {
                    0.0
                };
                if amount > 0.0 {
                    self.energy.push(Spend { t: u.t - lead, who: u.who, amount, single: u.single, derived: true, from_costs: true });
                }
                continue;
            }
            let mut amount = u.amount;
            if amount.is_none() {
                for &k in &known {
                    if k.0 != u.who {
                        continue;
                    }
                    if k.1 > u.t {
                        if amount.is_none() {
                            amount = Some(k.2);
                        }
                        break;
                    }
                    amount = Some(k.2);
                }
            }
            if amount.unwrap_or(0.0) > 0.0 {
                self.energy.push(Spend { t: u.t, who: u.who, amount: amount.unwrap_or(0.0), single: u.single, derived: true, from_costs: false });
            }
        }
    }
}
