use crate::*;

impl Line {
    pub fn reached(&self, e: f64, t: f64) -> bool {
        if self.trigger_hit_benefits { e <= t } else { e < t }
    }
}

#[derive(Clone)]
pub struct Held {
    pub list: Vec<f64>,
    pub keyed: Vec<(String, f64)>,
    pub last: f64,
}

impl Held {
    pub fn expire(&mut self, l: &Line, t: f64) {
        let Some(d) = l.duration else {
            return;
        };
        let dur = d * 1000.0;
        if !l.one_by_one {
            self.list.retain(|&at| t - at < dur);
            return;
        }
        while !self.list.is_empty() {
            let last = self.list[self.list.len() - 1];
            if t - last < dur {
                return;
            }
            let at = last + dur;
            self.list.truncate(self.list.len() - 1);
            for x in self.list.iter_mut() {
                *x = at;
            }
        }
    }

    pub fn fire(&mut self, l: &Line, e: &Event, max: f64) {
        if e.t - self.last < l.cadence * 1000.0 {
            return;
        }
        self.last = e.t;
        let dur = l.duration.unwrap_or(f64::INFINITY) * 1000.0;
        if !e.key.is_empty() {
            let mut found = false;
            for k in self.keyed.iter_mut() {
                if k.0 == e.key {
                    k.1 = e.t;
                    found = true;
                } else if l.refresh == Refresh::All && e.t - k.1 < dur {
                    k.1 = e.t;
                }
            }
            if !found {
                self.keyed.push((e.key.clone(), e.t));
            }
            return;
        }
        self.expire(l, e.t);
        let n = e.gain.unwrap_or(l.gain);
        let mut g: f64 = 0.0;
        while g < n {
            if l.refresh == Refresh::Each {
                if self.list.len() as f64 >= max && !self.list.is_empty() {
                    self.list.drain(..1);
                }
                self.list.push(e.t);
            } else if (self.list.len() as f64) < max {
                self.list.push(e.t);
            }
            g += 1.0;
        }
        if l.refresh != Refresh::Each {
            for x in self.list.iter_mut() {
                *x = e.t;
            }
        }
    }
}

impl Line {
    pub fn stacks(&self, times: &[f64], events: &[Event], clears: &[f64]) -> Vec<f64> {
        let max = self.max_stacks.unwrap_or(1.0);
        let dur = self.duration.unwrap_or(f64::INFINITY) * 1000.0;
        let mut h = Held { list: vec![0.0; self.start_stacks as usize], keyed: Vec::new(), last: f64::NEG_INFINITY };
        let mut ei = 0;
        let mut ci = 0;
        let mut out: Vec<f64> = Vec::with_capacity(times.len());
        for &t in times {
            loop {
                let ev = ei < events.len() && self.reached(events[ei].t, t);
                let c = ci < clears.len() && clears[ci] <= t;
                if !ev && !c {
                    break;
                }
                if c && (!ev || clears[ci] <= events[ei].t) {
                    h.list.clear();
                    h.keyed.clear();
                    ci += 1;
                } else {
                    h.fire(self, &events[ei], max);
                    ei += 1;
                }
            }
            h.expire(self, t);
            let mut n = h.list.len() as f64;
            for k in &h.keyed {
                if t - k.1 < dur {
                    n += 1.0;
                }
            }
            out.push(max.min(n));
        }
        out
    }

    pub fn chance_stacks(&self, times: &[f64], events: &[Event]) -> Vec<f64> {
        let p = clamp01(self.chance.unwrap_or(0.0));
        let dur = self.duration.unwrap_or(f64::INFINITY) * 1000.0;
        let mut last = f64::NEG_INFINITY;
        let mut rolls: Vec<f64> = Vec::new();
        for e in events {
            if e.t - last < self.cadence * 1000.0 {
                continue;
            }
            last = e.t;
            rolls.push(e.t);
        }
        let mut out: Vec<f64> = Vec::new();
        for &t in times {
            let mut k: f64 = 0.0;
            for &r in &rolls {
                if self.reached(r, t) && t - r < dur {
                    k += 1.0;
                }
            }
            out.push(if k > 0.0 { 1.0 - (1.0 - p).powf(k) } else { 0.0 });
        }
        out
    }
}

impl Analysis {
    pub fn extended(&self, l: &Line, times: &[f64], events: &[Event], w: Wearer) -> Vec<f64> {
        let per = l.duration.unwrap_or(0.0) * 1000.0;
        let per20 = if let Some(t) = &l.trigger { t.seconds_per_20 } else { 0.0 };
        let cap = l.max_duration.unwrap_or(f64::INFINITY) * 1000.0;
        let mut left = l.start_duration * 1000.0;
        let mut last: f64 = 0.0;
        let mut on_field = true;
        let mut di = 0;
        let mut ei = 0;
        let mut active: Vec<Span> = Vec::new();
        let mut known = false;
        if l.pauses_off_field
            && let Some(f) = self.active_field()
        {
            for n in 0..self.actors.len() {
                if self.actors[n].who == w.who {
                    active = f.agents[n].active.clone();
                    known = true;
                }
            }
        }
        let mut direct: Vec<(f64, bool)> = Vec::new();
        if l.pauses_off_field && !known {
            direct = (0..self.info.len())
                .filter(|&i| self.report.rows[i].ours && !self.report.rows[i].is_anomaly)
                .map(|i| (self.report.rows[i].ms(), self.cast.same(self.info[i].who, w.who)))
                .collect::<Vec<_>>();
        }
        let mut out: Vec<f64> = Vec::new();
        for &t in times {
            loop {
                let fires = ei < events.len() && l.reached(events[ei].t, t);
                let to = if fires { events[ei].t } else { t };
                if known {
                    left -= span_time(&active, last, to);
                } else {
                    while di < direct.len() && direct[di].0 <= to {
                        if on_field {
                            left -= direct[di].0 - last;
                        }
                        last = direct[di].0;
                        on_field = direct[di].1;
                        di += 1;
                    }
                    if on_field || !l.pauses_off_field {
                        left -= to - last;
                    }
                }
                last = to;
                if !fires {
                    break;
                }
                let mut add = per;
                if per20 > 0.0
                    && let Some(x) = events[ei].amount
                {
                    add = (x / 20.0).floor() * per20 * 1000.0;
                }
                left = cap.min(left.max(0.0) + add);
                ei += 1;
            }
            out.push(if left > 0.0 { 1.0 } else { 0.0 });
        }
        out
    }
}

impl Line {
    pub fn ramped(&self, times: &[f64], events: &[Event], every_sec: f64, most: Option<f64>) -> Vec<f64> {
        let dur = self.duration.unwrap_or(0.0) * 1000.0;
        let max = most.unwrap_or_else(|| self.max_stacks.unwrap_or(1.0));
        let mut start: Option<f64> = None;
        let mut end = f64::NEG_INFINITY;
        let mut ei = 0;
        let mut out: Vec<f64> = Vec::new();
        for &t in times {
            while ei < events.len() && self.reached(events[ei].t, t) {
                if events[ei].t >= end {
                    start = Some(events[ei].t);
                }
                end = events[ei].t + dur;
                ei += 1;
            }
            let mut n: f64 = 0.0;
            if let Some(s) = start
                && t < end
            {
                n = max.min(((t - s) / (every_sec * 1000.0)).floor());
            }
            out.push(n);
        }
        out
    }

    pub fn spent(&self, times: &[f64], gains: &[f64], spends: &[f64]) -> Vec<f64> {
        let max = self.max_stacks.unwrap_or(1.0);
        let mut held = max.min(self.start_stacks);
        let mut took: f64 = 0.0;
        let mut gi = 0;
        let mut si = 0;
        let mut out: Vec<f64> = Vec::new();
        for &t in times {
            while si < spends.len() && spends[si] <= t {
                while gi < gains.len() && gains[gi] <= spends[si] {
                    held = max.min(held + 1.0);
                    gi += 1;
                }
                took = held;
                held = 0.0;
                si += 1;
            }
            out.push(took);
        }
        out
    }
}

impl Analysis {
    pub fn ticks(&self, every: f64) -> Vec<f64> {
        let step = every * 1000.0;
        let mut end: f64 = 0.0;
        for h in &self.report.rows {
            if h.ours {
                end = end.max(h.ms());
            }
        }
        let mut out: Vec<f64> = Vec::new();
        let mut t = step;
        while step > 0.0 && t <= end {
            out.push(t);
            t += step;
        }
        out
    }

    pub fn charge_uses(&self, l: &Line, hits: &[usize], events: &[Event], w: Wearer) -> Vec<f64> {
        let mut boosted = Set::<String>::default();
        let mut charges: f64 = 0.0;
        let mut on = false;
        let mut ei = 0;
        let mut prev: Option<(f64, String, Option<usize>)> = None;
        for i in 0..self.info.len() {
            let h = &self.report.rows[i];
            if !h.ours || h.is_anomaly || !self.cast.same(self.info[i].who, w.who) {
                continue;
            }
            let t = h.ms();
            let skill = if h.skill_id.is_empty() { h.category.clone() } else { h.skill_id.clone() };
            let r#use = self.team.uses.of[i];
            let mut start = true;
            if let Some(p) = &prev {
                start = if let Some(u) = r#use
                    && let Some(v) = p.2
                {
                    u != v
                } else {
                    p.1 != skill || t - p.0 >= USE_GAP
                };
            }
            while ei < events.len() && events[ei].t <= t {
                charges = l.charges.unwrap_or(0.0);
                on = false;
                ei += 1;
            }
            if start {
                on = false;
            }
            let kind = if let Some(s) = l.consume.skills { self.keys[i].kinds & s != 0 } else { true };
            if !on && charges > 0.0 && kind && (l.consume.element == Attr::Unset || l.consume.element.reaches(self.info[i].attr)) {
                charges -= 1.0;
                on = true;
            }
            if on {
                let _ = boosted.insert(format!("{t}|{skill}"));
            }
            prev = Some((t, skill, r#use));
        }
        let mut out: Vec<f64> = Vec::new();
        for &i in hits {
            let h = &self.report.rows[i];
            let up = self.cast.same(self.info[i].who, w.who)
                && boosted.contains(&format!("{}|{}", h.ms(), if h.skill_id.is_empty() { h.category.clone() } else { h.skill_id.clone() }));
            out.push(if up { 1.0 } else { 0.0 });
        }
        out
    }

    pub fn triggered_by(&self, l: &Line, hits: &[usize], w: Wearer) -> Vec<bool> {
        let mut entries: Vec<Vec<f64>> = vec![Vec::new(); self.cast.names.len()];
        let dur = l.duration.unwrap_or(f64::INFINITY) * 1000.0;
        if let Some(t) = &l.trigger {
            let skills = t.skills.unwrap_or(0);
            let quick = t.switch_in && skills & S_QUICK != 0;
            let exact = quick && self.team.entries.exact;
            let mut seen = Set::<usize>::default();
            let mut prev: Vec<(String, f64)> = vec![(String::new(), f64::NEG_INFINITY); self.cast.names.len()];
            for i in 0..self.info.len() {
                let h = &self.report.rows[i];
                if !h.ours || h.is_anomaly {
                    continue;
                }
                let who = self.info[i].who;
                let at = h.ms();
                let mut first = prev[who].0 != h.category || at - prev[who].1 > USE_GAP;
                if let Some(u) = self.team.uses.of[i] {
                    first = !seen.contains(&u);
                    let _ = seen.insert(u);
                }
                prev[who] = (h.category.clone(), at);
                if !first || !h.category.contains("Assist") || h.category.contains("Follow-Up") {
                    continue;
                }
                if (t.switch_in && !h.is_aid_switch()) || (exact && self.keys[i].kinds & S_QUICK != 0) || self.keys[i].kinds & skills == 0 {
                    continue;
                }
                entries[who].push(at);
            }
            if quick {
                let more = self.entry_events(if exact { self.team.entries.real.as_slice() } else { self.team.entries.inferred.as_slice() }, By::Squad, w);
                for e in &more {
                    if let Some(who) = e.who {
                        entries[who].push(e.t);
                        entries[who].sort_by(|&x, &y| up(x, y));
                    }
                }
            }
        }
        let mut out: Vec<bool> = Vec::new();
        for &i in hits {
            let t = self.report.rows[i].ms();
            let mut last: Option<f64> = None;
            for &e in &entries[self.info[i].who] {
                if e > t {
                    break;
                }
                last = Some(e);
            }
            out.push(if let Some(e) = last { t - e < dur } else { false });
        }
        out
    }
}
