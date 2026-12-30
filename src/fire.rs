use crate::*;

#[derive(Clone)]
pub struct Event {
    pub t: f64,
    pub key: String,
    pub who: Option<usize>,
    pub gain: Option<f64>,
    pub amount: Option<f64>,
}

#[derive(Clone, Default)]
pub struct Fired {
    pub events: Vec<Event>,
    pub unread: String,
    pub note: String,
    pub from_energy: bool,
}

#[derive(Clone, Copy)]
pub struct Wearer {
    pub who: usize,
    pub attr: Attr,
}

#[derive(Clone)]
pub struct LastUse {
    pub key: String,
    pub t: f64,
    pub skill: String,
    pub client: String,
}

pub fn unread(what: &str, fallback: &str) -> Fired {
    Fired { unread: if what.is_empty() { fallback.to_string() } else { what.to_string() }, ..Default::default() }
}
impl By {
    fn takes(self, own: bool) -> bool {
        match self {
            By::Own => own,
            By::Teammate => !own,
            By::Squad => true,
        }
    }
}

fn spend_note(own: &[Spend]) -> &'static str {
    if own.iter().any(|e| e.from_costs) {
        return "Energy spends read from the EX Specials at their usual costs (no resource table)";
    }
    if own.iter().any(|e| e.derived) { "Energy spends read from the EX Specials (no resource table)" } else { "" }
}
pub fn entry_note(n: usize) -> String {
    if n == 0 { String::new() } else { format!("{n} Quick Assist entr{} inferred from a prompt the run shows", if n == 1 { "y" } else { "ies" }) }
}
fn join_notes(notes: &[String]) -> String {
    notes.join("; ")
}
impl Analysis {
    pub fn unit_of(&self, i: usize) -> String {
        let who = self.info[i].who;
        let k = &self.keys[i];
        match k.any_skill {
            1571014 | 1571015 => {
                return format!("{who}#1571014");
            }
            1571013 | 1151024 | 1151025 | 1151026 | 1151027 | 1411022 => {
                return format!("{who}#{}", k.any_skill);
            }
            _ => {}
        }
        if !k.own_unit {
            return format!("{who}");
        }
        let name = self.report.rows[i].client_name.as_str();
        if name.starts_with("Wood Attack 0") && name.len() > 13 {
            let d = name.as_bytes()[13];
            if (b'2'..=b'5').contains(&d) && (name.len() == 14 || !is_word(name.as_bytes()[14])) {
                return format!("{who}#{}", 1151022 + (d - b'0') as usize);
            }
        }
        format!("{who}#boar")
    }
}

fn is_not_a_use(k: Key, h: &Hit) -> bool {
    match k.any_skill {
        1561007 | 1561020 | 1561021 | 1621019 | 1621020 => true,
        0 => h.client_name == "UniqueSkill",
        _ => false,
    }
}
fn is_own_start(id: usize) -> bool {
    match id {
        1491008 | 1491018 | 1561006 | 1561009 | 1471012 | 1471013 | 1471014 | 1471015 | 1471016 | 1471017 => true,
        _ => false,
    }
}
impl Hit {
    pub fn is_aid_switch(&self) -> bool {
        self.skill_id != "1631019" && self.skill_id != "1581015" && self.skill_id != "1431028"
    }
}

pub fn has_tag_set(tags: &str, sets: &[String]) -> bool {
    for s in sets {
        let mut all = true;
        for t in s.split("+") {
            all = all && has_tag(tags, t);
        }
        if all {
            return true;
        }
    }
    false
}
fn starts_any(name: &str, starts: &[String]) -> bool {
    starts.iter().any(|s| name.starts_with(s))
}
impl Analysis {
    pub fn entry_events(&self, list: &[Entry], by: By, w: Wearer) -> Vec<Event> {
        list.iter()
            .filter(|&e| by.takes(self.cast.same(e.who, w.who)))
            .map(|e| Event { t: e.t, who: Some(e.who), key: String::new(), gain: None, amount: None })
            .collect::<Vec<_>>()
    }

    pub fn fired(&self, t: &Trigger, w: Wearer) -> Fired {
        if !t.any_of.is_empty() {
            let mut out = Fired::default();
            let mut notes: Vec<String> = Vec::new();
            let mut missed: Vec<String> = Vec::new();
            for x in &t.any_of {
                let f = self.fired(x, w);
                for e in &f.events {
                    out.events.push(e.clone());
                }
                if !f.note.is_empty() {
                    notes.push(f.note.clone());
                }
                if !f.unread.is_empty() {
                    missed.push(f.unread.clone());
                }
            }
            out.events.sort_by(|x, y| up(x.t, y.t));
            if missed.len() == t.any_of.len() {
                out.unread = missed[0].clone();
            } else {
                for m in &missed {
                    notes.push(format!("not read: {m}"));
                }
            }
            out.note = join_notes(&notes);
            return out;
        }
        if t.element == "targetWeakness" {
            return Fired { unread: "the target's weakness".to_string(), ..Default::default() };
        }
        let spends = t.energy_min > 0.0 || t.on == "energySpent";
        if spends && self.team.events.unpriced.iter().any(|&m| self.cast.same(m, w.who)) {
            return Fired {
                unread: format!(
                    "{} (no resource table, and this Agent's EX Special costs are not known)",
                    if t.what.is_empty() { "Energy spent".to_string() } else { t.what.clone() }
                ),
                ..Default::default()
            };
        }
        if spends {
            let own = self.team.events.energy.iter().filter(|&e| self.cast.same(e.who, w.who)).copied().collect::<Vec<_>>();
            let mut out = Fired { note: spend_note(&own).to_string(), from_energy: t.energy_min > 0.0, ..Default::default() };
            if t.energy_min > 0.0 {
                for e in &own {
                    if e.single && e.amount >= t.energy_min {
                        out.events.push(Event { t: e.t, who: Some(e.who), amount: Some(e.amount), key: String::new(), gain: None });
                    }
                }
                out.events.retain(|e| self.gate(t, e.t));
                return out;
            }
            let per: f64 = if t.per != 0.0 { t.per } else { 10.0 };
            let mut spent: f64 = 0.0;
            for e in &own {
                let mut k = (spent / per).floor();
                spent += e.amount;
                while k < (spent / per).floor() {
                    out.events.push(Event { t: e.t, who: Some(e.who), key: String::new(), gain: None, amount: None });
                    k += 1.0;
                }
            }
            out.events.retain(|e| self.gate(t, e.t));
            out.events.sort_by(|x, y| up(x.t, y.t));
            return out;
        }
        let mut out = match t.on.as_str() {
            "veil" => self.fired_veil(t, w),
            "inVeil" => self.fired_in_veil(t, w),
            "skill" | "hit" => self.fired_hits(t, w),
            "anomaly" => self.fired_anomaly(t, w),
            "stun" => {
                let mut f = Fired {
                    events: self
                        .team
                        .stun_starts
                        .iter()
                        .copied()
                        .map(|x| Event { t: x, key: String::new(), who: None, gain: None, amount: None })
                        .collect::<Vec<_>>(),
                    ..Default::default()
                };
                if t.resets {
                    if let Some(r) = &self.team.events.stun_resets {
                        for &x in r {
                            f.events.push(Event { t: x, key: String::new(), who: None, gain: None, amount: None });
                        }
                    } else {
                        f.note = "Stun Resets not read (this log has no Stun timer): Stun starts only".to_string();
                    }
                }
                f
            }
            "refringe" => {
                let mut f = Fired::default();
                if let Some(r) = &self.team.refringes {
                    let own = if let Some(b) = r.by { self.cast.same(b, w.who) } else { false };
                    if t.by == By::Own && !r.events.is_empty() && r.by.is_none() {
                        f.unread = "Refringe (no Luminize in this log names who Refringes)".to_string();
                    } else if t.by != By::Own || own {
                        f.events = r.events.iter().map(|e| Event { t: e.t, who: e.who, key: String::new(), gain: None, amount: None }).collect::<Vec<_>>();
                    }
                } else {
                    f = unread(&t.what, "Refringe (this log has neither per-hit factors nor her Voidflares)");
                }
                f
            }
            "swapIn" => self.fired_swap(t, w),
            "switch" => {
                let mut f = Fired::default();
                if let Some(fs) = self.active_field() {
                    for n in 0..fs.agents.len() {
                        if t.wearer_not_active && self.actors[n].who == w.who {
                            continue;
                        }
                        for &x in &fs.agents[n].entries {
                            if x > 0.0 {
                                f.events.push(Event { t: x, who: Some(self.actors[n].who), key: String::new(), gain: None, amount: None });
                            }
                        }
                    }
                    if fs.active_source != Source::Logged {
                        f.note = "switches estimated from the on-field moves (this log has no switch-ins)".to_string();
                    }
                } else {
                    f = unread(&t.what, "switches (this log has no field state)");
                }
                f
            }
            "dodge" => self.fired_dodge(t, w),
            "interrupt" => {
                if let Some(d) = &self.team.events.decibel_events {
                    if t.by != By::Squad {
                        unread(&t.what, "Interrupt (the log does not say whose)")
                    } else {
                        Fired {
                            events: d
                                .interrupts
                                .iter()
                                .copied()
                                .map(|x| Event { t: x, key: String::new(), who: None, gain: None, amount: None })
                                .collect::<Vec<_>>(),
                            ..Default::default()
                        }
                    }
                } else {
                    unread(&t.what, "Interrupt (this log names no Decibel sources)")
                }
            }
            "shield" => {
                if let Some(list) = &self.team.events.shields {
                    Fired {
                        events: list
                            .iter()
                            .filter(|&e| e.rise && t.by.takes(self.cast.same(e.who, w.who)))
                            .map(|e| Event { t: e.t, who: Some(e.who), key: String::new(), gain: None, amount: None })
                            .collect::<Vec<_>>(),
                        ..Default::default()
                    }
                } else {
                    unread(&t.what, "a shield (this log has no shield events)")
                }
            }
            "hpDrop" => self.fired_hp(t, w),
            _ => unread(&t.what, if t.on.is_empty() { "trigger" } else { t.on.as_str() }),
        };
        if !out.unread.is_empty() {
            return out;
        }
        if !t.enemy_states.is_empty() {
            out.events.retain(|e| self.gate(t, e.t));
        }
        out.events.sort_by(|x, y| up(x.t, y.t));
        out
    }

    fn gate(&self, t: &Trigger, at: f64) -> bool {
        for s in &t.enemy_states {
            if !self.enemy_has(s, at) {
                return false;
            }
        }
        true
    }

    pub fn active_field(&self) -> Option<&Field> {
        if let Some(f) = &self.team.field
            && f.active_source != Source::Unknown
        {
            return Some(f);
        }
        None
    }

    fn fired_veil(&self, t: &Trigger, w: Wearer) -> Fired {
        let marks = self.seen_veils.marks.iter().filter(|&m| t.by.takes(self.cast.same(m.who, w.who)) && (t.extends || m.opens)).copied().collect::<Vec<_>>();
        let e = &self.team.events;
        if e.veils.is_none() && e.veil_marks.is_none() {
            if marks.is_empty() {
                return unread(&t.what, "Ether Veil (this log has no buff spans)");
            }
            return Fired {
                events: marks.iter().map(|m| Event { t: m.t, who: Some(m.who), key: String::new(), gain: None, amount: None }).collect::<Vec<_>>(),
                note: "Ether Veil opens and extensions read from the Veil skills (this log has no buff spans)".to_string(),
                ..Default::default()
            };
        }
        let mut out = Fired::default();
        if let Some(list) = &e.veils {
            for v in list {
                let own = if let Some(c) = v.caster { self.cast.same(c, w.who) } else { false };
                if t.by.takes(own) {
                    out.add_apart(v.start, v.caster);
                }
            }
        }
        if let Some(list) = &e.veil_marks {
            for r in list {
                if t.by.takes(self.cast.same(r.caster, w.who)) && (t.extends || r.event == "open") {
                    out.add_apart(r.t, Some(r.caster));
                }
            }
        }
        if t.extends {
            for m in &marks {
                out.add_apart(m.t, Some(m.who));
            }
            if e.veil_marks.is_none() && marks.is_empty() {
                out.note = "Ether Veil extensions are not in the log (opens only)".to_string();
            }
        }
        out
    }
}

impl Fired {
    fn add_apart(&mut self, t: f64, who: Option<usize>) {
        if self.events.iter().any(|e| abs(e.t - t) < 100.0) {
            return;
        }
        self.events.push(Event { t, who, key: String::new(), gain: None, amount: None });
    }
}

impl Analysis {
    fn fired_in_veil(&self, t: &Trigger, w: Wearer) -> Fired {
        let mut out = Fired::default();
        let veils: Vec<VeilSpan>;
        let mut everyone = false;
        if let Some(list) = &self.team.events.veils {
            veils = list.to_vec();
        } else {
            let seen = &self.seen_veils;
            if seen.stretches.is_empty() {
                return unread(&t.what, "Ether Veil (this log has no buff spans)");
            }
            everyone = true;
            veils = seen.stretches.iter().map(|s| VeilSpan { caster: Some(s.who), holder: s.who, start: s.start, end: s.end }).collect::<Vec<_>>();
            out.note = "Ether Veils read from the casters' Veil skills (this log has no buff spans)".to_string();
            if !seen.unread.is_empty() {
                out.note.push_str(&format!("; not read: {}'s Veils", seen.unread.join(", ")));
            }
        }
        for v in &veils {
            if !everyone && !self.cast.same(v.holder, w.who) {
                continue;
            }
            if t.own_veil {
                let own = if let Some(c) = v.caster { self.cast.same(c, w.who) } else { false };
                if !own {
                    continue;
                }
            }
            out.events.push(Event { t: v.start, key: String::new(), who: None, gain: None, amount: None });
            for h in &self.report.rows {
                if h.ours && h.ms() > v.start && h.ms() < v.end {
                    out.events.push(Event { t: h.ms(), key: String::new(), who: None, gain: None, amount: None });
                }
            }
            if v.end.is_finite() {
                out.events.push(Event { t: v.end, key: String::new(), who: None, gain: None, amount: None });
            }
        }
        out
    }

    fn type_of(&self, t: &Trigger, i: usize) -> String {
        if t.skills.unwrap_or(0) & S_AFTERSHOCK != 0 && self.keys[i].kinds & S_AFTERSHOCK != 0 {
            "Aftershock".to_string()
        } else {
            self.report.rows[i].category.clone()
        }
    }

    fn fired_hits(&self, t: &Trigger, w: Wearer) -> Fired {
        let mut out = Fired::default();
        let starts = t.on == "skill";
        if starts && t.skills.is_none() {
            return out;
        }
        let per_use = starts || t.once;
        let quick = t.switch_in && t.skills.unwrap_or(0) & S_QUICK != 0;
        let exact = quick && self.team.entries.exact;
        let chords = starts && t.skills.unwrap_or(0) & S_EX != 0 && t.skill_ids.is_empty();
        let want = if t.element_of_wearer && t.element.is_empty() { w.attr.base() } else { Attr::of(&t.element) };
        let mut last: Vec<LastUse> = Vec::new();
        let mut fired = Set::<usize>::default();
        let mut last_skill: Vec<String> = vec![String::new(); self.cast.names.len()];
        let mut last_chord = f64::NEG_INFINITY;
        let mut unknown = false;
        for i in 0..self.report.rows.len() {
            let h = &self.report.rows[i];
            if !h.ours || h.is_anomaly {
                continue;
            }
            let who = self.info[i].who;
            let own = self.cast.same(who, w.who);
            if !t.by.takes(own) {
                continue;
            }
            let k = &self.keys[i];
            let before = last_skill[who].clone();
            if before != h.skill_id {
                last_skill[who] = h.skill_id.clone();
            }
            let at = h.ms();
            let lead: f64 = match k.any_skill {
                1311008 => 1000.0,
                1311009 => 1700.0,
                _ => 0.0,
            };
            if chords && lead > 0.0 && self.cast.names[who].to_lowercase() == "astra yao" {
                let fresh = at - last_chord >= 1500.0;
                last_chord = at;
                if fresh {
                    out.events.push(Event { t: at - lead, key: self.stack_key(t, i), who: Some(who), gain: None, amount: None });
                }
                continue;
            }
            if starts && is_not_a_use(*k, h) {
                continue;
            }
            if let Some(s) = t.skills
                && k.kinds & s == 0
            {
                continue;
            }
            if !t.skill_ids.is_empty() && !t.skill_ids.contains(&k.any_skill) {
                continue;
            }
            if !t.tags.is_empty() && !has_tag_set(&h.tags, &t.tags) {
                continue;
            }
            if !t.client_names.is_empty() && !starts_any(&h.client_name, &t.client_names) {
                continue;
            }
            if t.switch_in && !h.is_aid_switch() {
                continue;
            }
            if exact && k.kinds & S_QUICK != 0 {
                continue;
            }
            if t.crit && !h.crit {
                continue;
            }
            if want != Attr::Unset {
                let mut el = self.info[i].attr;
                if el == Attr::Unset && own {
                    el = w.attr;
                }
                if !want.reaches(el) {
                    continue;
                }
            }
            if t.cause_stun && self.info[i].cause_stun != Some(true) {
                unknown = unknown || self.info[i].cause_stun.is_none();
                continue;
            }
            if per_use {
                let key = format!("{who}|{}", if t.stack_per_type { self.type_of(t, i) } else { h.category.clone() });
                let n = last.iter().position(|x| x.key == key).unwrap_or(last.len());
                let prev: Option<LastUse> = last.get(n).cloned();
                let now = LastUse { key, t: at, skill: h.skill_id.clone(), client: h.client_name.clone() };
                if n == last.len() {
                    last.push(now);
                } else {
                    last[n] = now;
                }
                if let Some(u) = self.team.uses.of[i] {
                    if fired.contains(&u) {
                        continue;
                    }
                    let _ = fired.insert(u);
                } else if let Some(p) = &prev {
                    let recast = (k.skill == 1651008 || k.skill == 1651009)
                        && is_first_hit(&h.client_name)
                        && (p.skill != h.skill_id || p.client != h.client_name || at - p.t >= 250.0);
                    let own_start =
                        recast || (p.skill != h.skill_id && is_own_start(k.skill)) || (t.once_per_use && is_first_hit(&h.client_name) && before != h.skill_id);
                    if !own_start && at - p.t < USE_GAP {
                        continue;
                    }
                }
            }
            let mut when = at;
            if per_use
                && (t.at_cast || k.kinds & t.at_cast_skills != 0)
                && let Some(c) = &self.team.casts
            {
                when = c[i].unwrap_or(at);
            }
            out.events.push(Event { t: when, key: self.stack_key(t, i), who: Some(who), gain: None, amount: None });
        }
        if unknown {
            out.note = "heavy-attack (CauseStun) hits not known for some of these skills: left off".to_string();
        }
        if exact {
            for e in self.entry_events(&self.team.entries.real, t.by, w) {
                out.events.push(e.clone());
            }
        } else if quick && !t.crit && want == Attr::Unset {
            let extra = self.entry_events(&self.team.entries.inferred, t.by, w);
            out.note = entry_note(extra.len());
            for e in &extra {
                out.events.push(e.clone());
            }
        }
        out
    }

    fn stack_key(&self, t: &Trigger, i: usize) -> String {
        if t.stack_per_type {
            self.type_of(t, i)
        } else if t.stack_per_unit {
            self.unit_of(i)
        } else {
            String::new()
        }
    }

    fn fired_anomaly(&self, t: &Trigger, w: Wearer) -> Fired {
        let mut out = Fired::default();
        let list = if t.crit || t.per_damage { self.team.anomalies.clone() } else { self.team.applications.clone() };
        for e in &list {
            if !t.crit
                && !t.per_damage
                && e.cat == "Vortex"
                && list.iter().any(|x| x.cat != "Vortex" && t.anomaly.iter().any(|it| it == &x.cat) && x.target == e.target && abs(x.t - e.t) <= 100.0)
            {
                continue;
            }
            let tagged = t.per_damage && e.cat == "Abloom" && t.anomaly.iter().any(|it| it == "Corruption") && has_exact_tag(&e.tags, "Erosion");
            if !(t.anomaly.iter().any(|it| it == &e.cat) || tagged || (e.cat == "Vortex" && t.anomaly.iter().any(|it| it == "Windswept"))) {
                continue;
            }
            if t.by == By::Own && !self.cast.same(e.who, w.who) {
                continue;
            }
            if t.crit && !e.crit {
                continue;
            }
            out.events.push(Event { t: e.t, key: if t.stack_per_unit { format!("{}", e.who) } else { String::new() }, who: None, gain: None, amount: None });
        }
        out
    }

    fn fired_swap(&self, t: &Trigger, w: Wearer) -> Fired {
        let mut out = Fired::default();
        if t.via.is_none()
            && let Some(fs) = self.active_field()
        {
            for n in 0..fs.agents.len() {
                let who = self.actors[n].who;
                if !t.by.takes(who == w.who) {
                    continue;
                }
                for &x in &fs.agents[n].entries {
                    out.events.push(Event { t: x, who: Some(who), key: String::new(), gain: None, amount: None });
                }
            }
            if fs.active_source != Source::Logged {
                out.note = "switch-ins estimated from the on-field moves (this log has no switch-ins)".to_string();
            }
            return out;
        }
        let via = t.via.unwrap_or(0);
        let quick = via & S_QUICK != 0;
        let exact = quick && self.team.entries.exact;
        let mut last = Map::<String, f64>::default();
        let mut entered = Set::<usize>::default();
        for i in 0..self.report.rows.len() {
            let h = &self.report.rows[i];
            if !h.ours || h.is_anomaly {
                continue;
            }
            let who = self.info[i].who;
            if !t.by.takes(self.cast.same(who, w.who)) {
                continue;
            }
            let at = h.ms();
            let key = if t.via.is_some() { format!("{who}|{}", h.category) } else { format!("{who}") };
            let before = last.get(&key).copied();
            last.insert(key, at);
            let apart: f64 = if let Some(p) = before { at - p } else { f64::INFINITY };
            if t.via.is_none() {
                if apart > 1500.0 {
                    out.events.push(Event { t: at, who: Some(who), key: String::new(), gain: None, amount: None });
                }
                continue;
            }
            let counted = if exact { via - S_QUICK } else { via };
            if self.keys[i].kinds & counted == 0 || !h.is_aid_switch() {
                continue;
            }
            if let Some(u) = self.team.uses.of[i] {
                if entered.contains(&u) {
                    continue;
                }
                let _ = entered.insert(u);
            } else if apart < USE_GAP {
                continue;
            }
            out.events.push(Event { t: at, who: Some(who), key: String::new(), gain: None, amount: None });
        }
        if exact {
            for e in self.entry_events(&self.team.entries.real, t.by, w) {
                out.events.push(e.clone());
            }
        } else if quick {
            let extra = self.entry_events(&self.team.entries.inferred, t.by, w);
            out.note = entry_note(extra.len());
            for e in &extra {
                out.events.push(e.clone());
            }
        }
        out
    }

    fn fired_dodge(&self, t: &Trigger, w: Wearer) -> Fired {
        let gain: Option<f64> = if t.stacks != 0.0 { Some(t.stacks) } else { None };
        let mut out = Fired::default();
        let mut read = false;
        if let Some(fs) = &self.team.field
            && fs.dodges_logged
        {
            read = true;
            for n in 0..fs.agents.len() {
                let who = self.actors[n].who;
                if !t.by.takes(who == w.who) {
                    continue;
                }
                for &x in &fs.agents[n].dodges {
                    out.events.push(Event { t: x, who: Some(who), gain, key: String::new(), amount: None });
                }
            }
        }
        if t.by == By::Squad
            && let Some(d) = &self.team.events.decibel_events
        {
            read = true;
            for &x in &d.perfect_dodges {
                if !out.events.iter().any(|e| abs(e.t - x) <= 100.0) {
                    out.events.push(Event { t: x, gain, key: String::new(), who: None, amount: None });
                }
            }
        }
        if read { out } else { unread(&t.what, "Perfect Dodge (this log has no buff spans)") }
    }

    fn fired_hp(&self, t: &Trigger, w: Wearer) -> Fired {
        if let Some(list) = &self.team.events.hp_losses {
            return Fired {
                events: list
                    .iter()
                    .filter(|&e| t.by.takes(self.cast.same(e.who, w.who)))
                    .map(|e| Event { t: e.t, who: Some(e.who), key: String::new(), gain: None, amount: None })
                    .collect::<Vec<_>>(),
                ..Default::default()
            };
        }
        let mut out = Fired::default();
        let mut seen = false;
        let mut last: Vec<Option<f64>> = vec![None; self.cast.names.len()];
        for i in 0..self.report.rows.len() {
            let h = &self.report.rows[i];
            let who = self.info[i].who;
            if !h.ours || h.is_anomaly || !t.by.takes(self.cast.same(who, w.who)) {
                continue;
            }
            let Some(hp) = h.attacker_hp_pct else {
                continue;
            };
            seen = true;
            if let Some(p) = last[who]
                && hp < p - 0.000000001
            {
                out.events.push(Event { t: h.ms() - 1.0, who: Some(who), key: String::new(), gain: None, amount: None });
            }
            last[who] = Some(hp);
        }
        if !seen {
            return unread(&t.what, "the wearer's HP (this log has no attacker_hp_pct column)");
        }
        out.note = "HP drops read between the wearer's hits (this log has no hpEvents table: a drop shows on the next hit, at that hit's time; one that recovers in between is not seen)".to_string();
        out
    }
}
