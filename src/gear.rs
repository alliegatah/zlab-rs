use crate::*;

#[derive(Clone)]
pub struct Wear {
    pub wearer: Wearer,
    pub class: Class,
    pub squad: bool,
    pub stats: Option<[Option<f64>; 10]>,
    pub shift: Option<Shift>,
    pub stacks: Option<Vec<Option<Vec<f64>>>>,
}

#[derive(Clone)]
pub struct Target<'a> {
    pub hits: &'a [usize],
    pub attr: Attr,
}

impl Analysis {
    pub fn times(&self, hits: &[usize]) -> Vec<f64> {
        hits.iter().copied().map(|i| self.report.rows[i].ms()).collect::<Vec<_>>()
    }

    pub fn latest_direct(&self, hits: &[usize], sec: f64) -> Option<usize> {
        let mut at: Option<usize> = None;
        for i in 0..hits.len() {
            let h = &self.report.rows[hits[i]];
            if h.is_anomaly {
                continue;
            }
            if h.time_sec <= sec + 0.000001 {
                at = Some(i);
            } else if at.is_none() {
                return Some(i);
            } else {
                break;
            }
        }
        at
    }

    pub fn live_impacts(&self, hits: &[usize]) -> Vec<Option<f64>> {
        let mut out: Vec<Option<f64>> = Vec::new();
        let mut last: Option<f64> = None;
        for &i in hits {
            let h = &self.report.rows[i];
            if !h.is_anomaly && !self.keys[i].free && !self.keys[i].own_unit && h.daze_requested.is_some() && h.daze_impact.is_some() {
                last = h.daze_impact;
            }
            out.push(if last.is_some() { last } else { h.impact });
        }
        out
    }

    pub fn receives(&self, l: &Line, i: usize, attr: Attr, wearer: Attr) -> bool {
        let h = &self.report.rows[i];
        let k = &self.keys[i];
        if l.stat == "abloomDmg" && h.category != "Abloom" {
            return false;
        }
        if l.stat == "disorderDmg" && h.category != "Disorder" {
            return false;
        }
        if l.stat == "anomDmg" && h.category == "Disorder" {
            let named = if let Some(r) = &l.reach { r.anomaly.iter().any(|it| it == "Disorder") } else { false };
            if !named {
                return false;
            }
        }
        if (k.free || k.own_unit) && !l.unit_receives() {
            return false;
        }
        let Some(f) = &l.reach else {
            return true;
        };
        if f.direct && h.is_anomaly {
            return false;
        }
        if !f.skill_ids.is_empty() {
            if h.is_anomaly || !f.skill_ids.contains(&k.any_skill) {
                return false;
            }
            if !f.client_name.is_empty() && !h.client_name.contains(&f.client_name) {
                return false;
            }
        } else if let Some(s) = f.skills
            && (h.is_anomaly || k.kinds & s == 0)
        {
            return false;
        }
        if !f.tags.is_empty() && !has_tag_set(&h.tags, &f.tags) {
            return false;
        }
        if !f.not_tags.is_empty() && has_tag_set(&h.tags, &f.not_tags) {
            return false;
        }
        if !f.client_names.is_empty() && !f.client_names.iter().any(|c| h.client_name.starts_with(c)) {
            return false;
        }
        if let Some(s) = f.during_stun
            && s != h.during_stun
        {
            return false;
        }
        if f.backstab && !(modifier_value(&h.other_modifiers, "backstab").unwrap_or(0.0) > 0.0) {
            return false;
        }
        if !f.anomaly.is_empty() && !(h.is_anomaly && f.anomaly.iter().any(|it| it == &h.category)) {
            return false;
        }
        if let Some(n) = f.disorder_by
            && modifier_value(&h.other_modifiers, "disorderbyattackproperty") != Some(n)
        {
            return false;
        }
        if f.elements.is_empty() && !f.wearer_element {
            return true;
        }
        let el = self.info[i].attr.on_hit(attr);
        if f.wearer_element && wearer.base().reaches(el) {
            return true;
        }
        let dmg = l.bucket == Some(DMG_BONUS);
        for &e in &f.elements {
            if (if dmg { e.for_damage() } else { e }).reaches(el) {
                return true;
            }
        }
        false
    }
}

impl Place {
    pub fn text(self) -> &'static str {
        match self {
            Place::Active => "active-Agent condition",
            Place::NotActive => "not-active condition",
            Place::OnStage => "on-field condition",
            Place::OffStage => "off-field condition",
            Place::Invincible => "invincibility condition",
            Place::None => "",
        }
    }
}

impl Analysis {
    pub fn actor_of(&self, who: usize) -> Option<usize> {
        for n in 0..self.actors.len() {
            if self.actors[n].who == who {
                return Some(n);
            }
        }
        None
    }

    fn place_source(&self, p: Place, who: usize) -> Source {
        let Some(f) = &self.team.field else {
            return Source::Unknown;
        };
        match p {
            Place::Active | Place::NotActive => f.active_source,
            Place::OnStage | Place::OffStage => {
                if let Some(n) = self.actor_of(who) {
                    f.agents[n].off_source
                } else {
                    f.off_source
                }
            }
            Place::Invincible => {
                if f.invincible_logged {
                    Source::Logged
                } else {
                    Source::Unknown
                }
            }
            Place::None => Source::Unknown,
        }
    }

    pub fn is_at(&self, p: Place, who: usize, t: f64) -> bool {
        let Some(f) = self.active_field() else {
            return false;
        };
        let Some(n) = self.actor_of(who) else {
            return false;
        };
        let g = &f.agents[n];
        match p {
            Place::Active => in_spans(&g.active, t),
            Place::NotActive => !in_spans(&g.active, t),
            Place::OffStage => in_spans(&g.off_stage, t),
            Place::OnStage => !in_spans(&g.off_stage, t),
            Place::Invincible => in_spans(&g.invincible, t),
            Place::None => false,
        }
    }
}

impl Buckets {
    pub fn report(&mut self, e: &Effect, l: &Line, why: &str) {
        self.unread.push(Note { text: e.name.clone(), line: l.stat.clone(), why: why.to_string(), source: String::new() });
    }
}

impl Analysis {
    pub fn line_events(&self, l: &Line, t: &Trigger, w: Wearer, notes: &mut Vec<String>) -> Fired {
        let mut f = self.fired(t, w);
        if !f.unread.is_empty() {
            notes.push(format!("trigger not readable from the log ({})", f.unread));
        }
        if !f.note.is_empty() {
            notes.push(f.note.clone());
        }
        if l.when.place != Place::None && l.when.at_trigger {
            f.events.retain(|e| self.is_at(l.when.place, w.who, e.t));
        }
        if let Some(g) = l.gain_by_field {
            let known = self.team.field.is_some();
            if !known {
                notes.push("stacks per trigger taken at their on-field count (this log has no field state)".to_string());
            }
            for e in f.events.iter_mut() {
                e.gain = Some(if known && self.is_at(Place::OffStage, w.who, e.t) { g.1 } else { g.0 });
            }
        }
        f
    }

    pub fn line_stacks(&self, l: &Line, group: &[usize], count_from: &Option<Line>, w: Wearer, notes: &mut Vec<String>) -> Vec<f64> {
        let Some(t) = &l.trigger else {
            return Vec::new();
        };
        let times = self.times(group);
        if let Some(c) = count_from {
            let ct = c.trigger.clone().unwrap_or_else(|| t.clone());
            let f = self.line_events(c, &ct, w, notes);
            let mut last = f64::NEG_INFINITY;
            let mut adds: Vec<Event> = Vec::new();
            for e in &f.events {
                if e.t - last < c.cadence * 1000.0 {
                    continue;
                }
                last = e.t;
                adds.push(e.clone());
            }
            let mut counted = c.clone();
            counted.trigger_hit_benefits = true;
            let counts = counted.stacks(&adds.iter().map(|e| e.t / 1000.0 * 1000.0).collect::<Vec<_>>(), &adds, &Vec::new());
            let full = (0..adds.len()).filter(|&k| counts[k] >= l.at_stacks.unwrap_or(0.0)).map(|k| adds[k].clone()).collect::<Vec<_>>();
            let mut once = l.clone();
            once.max_stacks = Some(1.0);
            return once.stacks(&times, &full, &Vec::new());
        }
        let f = self.line_events(l, t, w, notes);
        if l.charges.is_some() {
            return self.charge_uses(l, group, &f.events, w);
        }
        if let Some(from) = &l.from
            && from.every > 0.0
        {
            return l.spent(&times, &self.ticks(from.every), &f.events.iter().map(|e| e.t).collect::<Vec<_>>());
        }
        if let Some(s) = &l.spent_by {
            let spends = self.fired(s, w);
            return l.spent(&times, &f.events.iter().map(|e| e.t).collect::<Vec<_>>(), &spends.events.iter().map(|e| e.t).collect::<Vec<_>>());
        }
        if l.refresh == Refresh::Extend {
            if t.seconds_per_20 > 0.0 && !f.from_energy {
                notes.push("assumed 20 Energy per trigger".to_string());
            }
            return self.extended(l, &times, &f.events, w);
        }
        if let Some(r) = l.ramp {
            return l.ramped(&times, &f.events, r.0, r.1);
        }
        if l.chance.is_some() {
            return l.chance_stacks(&times, &f.events);
        }
        let clears = match l.clear_on.as_str() {
            "stunEnd" => self.team.stun_ends.clone(),
            "stunStart" => self.team.stun_starts.clone(),
            _ => Vec::new(),
        };
        l.stacks(&times, &f.events, &clears)
    }

    pub fn line_buckets(&self, g: &Target<'_>, effect: &Effect, wear: &Wear) -> Buckets {
        self.line_parts(g, effect, wear, None)
    }

    pub fn line_parts(&self, g: &Target<'_>, effect: &Effect, wear: &Wear, mut gates: Option<&mut Vec<Gate>>) -> Buckets {
        let mut out = Buckets::zero(g.hits.len());
        let w = &wear.wearer;
        let mut impacts: Vec<Option<f64>> = Vec::new();
        let logs_modifiers = self.report.rows.iter().any(|h| h.ours && !h.other_modifiers.is_empty());
        let buddy = g.hits.first().and_then(|&i| self.info[i].actor).is_some_and(|n| self.actors[n].class == Class::Bangboo);
        for l in &effect.lines {
            if buddy && l.scope != Scope::Enemy && l.recipient != "allies" {
                continue;
            }
            if l.assume == Assume::Off {
                continue;
            }
            let Some(bucket) = l.bucket else {
                continue;
            };
            if wear.squad {
                if l.scope == Scope::Own || l.scope == Scope::None {
                    continue;
                }
            } else if l.scope == Scope::Teammates {
                continue;
            }
            let c = &l.when;
            if c.class != Class::Unset && c.class != wear.class {
                continue;
            }
            if !c.attrs.is_empty() && !c.attrs.iter().any(|&x| x.reaches(w.attr)) {
                continue;
            }
            if c.agent != 0 && self.cast.ids[w.who] != c.agent {
                continue;
            }
            let mut spanned: Option<Vec<f64>> = None;
            if let Some(s) = &wear.stacks {
                spanned = s[l.n].clone();
            }
            let known = spanned.is_some();
            let place = if known { Place::None } else { c.place };
            if place != Place::None {
                let src = self.place_source(place, w.who);
                if src == Source::Unknown {
                    out.report(effect, l, &format!("{} not readable from the log", place.text()));
                    continue;
                }
                if src != Source::Logged {
                    out.report(
                        effect,
                        l,
                        &format!(
                            "{} {} (this log does not show every switch)",
                            place.text(),
                            if src == Source::Mixed { "partly estimated" } else { "estimated" }
                        ),
                    );
                }
            }
            if c.off_field && !known {
                out.report(effect, l, "off-field condition not readable from the log");
                continue;
            }
            let behind = if let Some(r) = &l.reach { r.backstab } else { false };
            if behind && !logs_modifiers {
                out.report(effect, l, "hits from behind not readable: this log has no per-hit modifiers (other_modifiers)");
                continue;
            }
            if let Some(t) = &c.threshold
                && t.stat.is_none()
            {
                out.report(effect, l, &format!("{} is not logged per hit", t.name));
                continue;
            }
            if let Some(f) = &l.from {
                if !f.name.is_empty() && f.stat.is_none() {
                    out.report(effect, l, &format!("{} is not logged per hit", f.name));
                    continue;
                }
                if f.name.is_empty() && f.every == 0.0 {
                    out.report(effect, l, "stacksFrom not modelled");
                    continue;
                }
            }
            let trigger: Option<Trigger> = if l.assume == Assume::On { None } else { l.trigger.clone() };
            let mut stacks = spanned;
            let mut count_from: Option<Line> = None;
            let mut triggered: Option<Vec<bool>> = None;
            if trigger.is_some() && !known {
                if let Some(n) = l.at_stacks
                    && l.max_stacks.unwrap_or(1.0) < n
                {
                    for x in &effect.lines {
                        if count_from.is_none() && x.n != l.n && x.per_stack && x.max_stacks.unwrap_or(0.0) >= n && x.trigger == trigger {
                            count_from = Some(x.clone());
                        }
                    }
                }
                let mut notes: Vec<String> = Vec::new();
                stacks = Some(self.line_stacks(l, g.hits, &count_from, *w, &mut notes));
                for n in &notes {
                    out.report(effect, l, n);
                }
                if l.recipient == "triggerer" {
                    triggered = Some(self.triggered_by(l, g.hits, *w));
                }
            }
            let by_chance = l.chance.is_some() && !known;
            let value = l.value * (if by_chance && trigger.is_none() { l.chance.unwrap_or(1.0) } else { 1.0 });
            let holds = !known && l.pauses_off_field && l.refresh != Refresh::Extend && self.active_field().is_some();
            let stacked = (l.per_stack && l.at_stacks.is_none()) || (by_chance && trigger.is_some());
            let mut gate = Gate {
                slots: Vec::new(),
                from: l.from.as_ref().and_then(|f| f.stat.map(|s| (s, f.above, f.per, l.max_stacks.unwrap_or(f64::INFINITY)))),
                test: c.threshold.as_ref().and_then(|t| t.stat.map(|s| (s, t.min, t.max, t.at_most))),
                least: if count_from.is_none() { l.at_stacks } else { None },
                value,
                stacked,
            };
            for i in 0..g.hits.len() {
                let row = g.hits[i];
                let h = &self.report.rows[row];
                let mut n = if let Some(s) = &stacks { s[i] } else { 1.0 };
                if n == 0.0 && holds && self.is_at(Place::NotActive, w.who, h.ms()) {
                    n = 1.0;
                }
                if n == 0.0 || (gate.from.is_none() && gate.least.is_some_and(|s| n < s)) {
                    continue;
                }
                if let Some(t) = &triggered
                    && !t[i]
                {
                    continue;
                }
                if c.on_field && !self.cast.same(self.info[row].who, w.who) {
                    continue;
                }
                if place != Place::None && !c.at_trigger && !self.is_at(place, w.who, h.ms()) {
                    continue;
                }
                if !c.enemy_state.is_empty() && !self.enemy_has(&c.enemy_state, h.ms()) {
                    continue;
                }
                let j = if gate.test.is_some() && h.is_anomaly { self.latest_direct(g.hits, h.time_sec).unwrap_or(i) } else { i };
                let reaches = self.receives(l, row, g.attr, w.attr);
                if gate.is_open() {
                    if reaches {
                        out.at[i][bucket_on(bucket, h)] += if stacked { value * n } else { value };
                    }
                    continue;
                }
                gate.slots.push(GateSlot {
                    i,
                    j,
                    bucket: bucket_on(bucket, h),
                    n,
                    reaches,
                    from: gate.from.and_then(|f| self.raw_stat(f.0, g, i, &mut impacts)),
                    test: gate.test.and_then(|t| self.raw_stat(t.0, g, j, &mut impacts)),
                });
            }
            if gate.is_open() {
                continue;
            }
            let shift = |i: usize, s: Live| wear.shift.as_ref().map_or(0.0, |x| x.at[i][s.at()]);
            let seen = gate.pour(&wear.stats, shift, |i, k, v| out.at[i][k] += v);
            if let Some(t) = &c.threshold
                && !seen
                && g.hits.iter().any(|&i| !self.report.rows[i].is_anomaly)
            {
                out.report(effect, l, &format!("{} is not logged per hit on this log", t.name));
            }
            if let Some(list) = gates.as_deref_mut() {
                list.push(gate);
            }
        }
        out
    }

    pub fn live(&self, i: usize, s: Live) -> Option<f64> {
        let v = self.report.rows[i].live(s);
        if s != Live::Def || v.is_some() {
            return v;
        }
        let n = self.info[i].actor?;
        let screen = self.actors[n].screen.clone()?;
        Some(screen.def)
    }

    fn raw_stat(&self, s: Live, g: &Target<'_>, i: usize, impacts: &mut Vec<Option<f64>>) -> Option<f64> {
        if s != Live::Impact {
            return self.live(g.hits[i], s);
        }
        if impacts.is_empty() {
            *impacts = self.live_impacts(g.hits);
        }
        impacts[i]
    }
}

type Test = (Live, Option<f64>, Option<f64>, Option<f64>);

#[derive(Clone)]
pub struct GateSlot {
    pub i: usize,
    j: usize,
    pub bucket: usize,
    n: f64,
    reaches: bool,
    from: Option<f64>,
    test: Option<f64>,
}

#[derive(Clone)]
pub struct Gate {
    pub slots: Vec<GateSlot>,
    from: Option<(Live, f64, f64, f64)>,
    test: Option<Test>,
    least: Option<f64>,
    value: f64,
    stacked: bool,
}

impl Gate {
    pub fn stats(&self) -> impl Iterator<Item = Live> {
        self.from.map(|f| f.0).into_iter().chain(self.test.map(|t| t.0))
    }

    fn is_open(&self) -> bool {
        self.from.is_none() && self.test.is_none()
    }

    pub fn pour(&self, stats: &Option<[Option<f64>; 10]>, shift: impl Fn(usize, Live) -> f64, mut add: impl FnMut(usize, usize, f64)) -> bool {
        let stat = |s: Live, raw: Option<f64>, i: usize| -> Option<f64> {
            if let Some(v) = stats.as_ref().and_then(|x| x[s.at()]) {
                return Some(v * s.scale());
            }
            raw.map(|v| (v + shift(i, s)) * s.scale())
        };
        let mut seen = false;
        for x in &self.slots {
            let mut n = x.n;
            if let Some((s, above, per, most)) = self.from {
                n = stat(s, x.from, x.i).map_or(0.0, |v| most.min(((v - above) / per).max(0.0)));
                if n == 0.0 || self.least.is_some_and(|s| n < s) {
                    continue;
                }
            }
            if let Some((s, min, max, at_most)) = self.test {
                let Some(v) = stat(s, x.test, x.j) else {
                    continue;
                };
                seen = true;
                if min.is_some_and(|m| v < m) || max.is_some_and(|m| v >= m) || at_most.is_some_and(|m| v > m) {
                    continue;
                }
            }
            if x.reaches {
                add(x.i, x.bucket, if self.stacked { self.value * n } else { self.value });
            }
        }
        seen
    }
}

impl Registry {
    pub fn engine_effect(&self, id: usize, refine: usize, class: Class) -> Option<Effect> {
        let e = self.engines.get(&id)?;
        if e.class != Class::Unset && class != Class::Unset && e.class != class {
            return None;
        }
        let level = refine.max(1).min(5);
        if e.refines.len() < level || e.refines[level - 1].is_empty() {
            return None;
        }
        Some(Effect { name: e.name.clone(), key: format!("w{id}r{level}"), lines: e.refines[level - 1].clone() })
    }

    pub fn disc_effect(&self, id: usize, pieces: usize) -> Option<Effect> {
        let d = self.discs.get(&id)?;
        let lines = if pieces == 4 { d.four.clone() } else { d.two.clone() };
        if lines.is_empty() {
            return None;
        }
        Some(Effect { name: d.name.clone(), key: format!("d{id}-{pieces}"), lines })
    }
}

impl Analysis {
    pub fn is_own_stat_hit(&self, i: usize, who: usize) -> bool {
        let h = &self.report.rows[i];
        !h.is_anomaly && self.cast.same(self.info[i].who, who) && h.damage > 0.0 && !self.keys[i].free && !self.keys[i].own_unit
    }

    pub fn stat_hits(&self, n: usize, s: Live) -> Vec<(usize, f64)> {
        let hits = self.actors[n].hits.as_slice();
        let own = hits.iter().map(|&i| self.is_own_stat_hit(i, self.actors[n].who)).collect::<Vec<_>>();
        let own_only = own.contains(&true);
        let impacts = if s == Live::Impact { self.live_impacts(hits) } else { Vec::new() };
        (0..hits.len())
            .filter(|&i| !own_only || own[i])
            .filter_map(|i| if s == Live::Impact { impacts[i] } else { self.live(hits[i], s) }.map(|v| (i, v)))
            .collect()
    }

    pub fn wearer_stats(&self, n: usize, shift: &Option<Shift>) -> [Option<f64>; 10] {
        let mut out: [Option<f64>; 10] = [None; 10];
        for s in LIVES {
            let mut vals = self.stat_hits(n, s).into_iter().map(|(i, v)| v + shift.as_ref().map_or(0.0, |x| x.at[i][s.at()])).collect::<Vec<f64>>();
            if vals.is_empty() {
                continue;
            }
            vals.sort_by(|&x, &y| up(x, y));
            out[s.at()] = Some(vals[vals.len() / 2]);
        }
        out
    }
}
