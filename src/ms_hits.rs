use crate::*;

#[derive(Clone)]
pub struct TeamNote {
    pub agents: Vec<usize>,
    pub refuse: bool,
    pub why: String,
}

#[derive(Clone)]
pub struct Pick {
    pub skill_ids: Vec<usize>,
    pub clients: Vec<String>,
    pub tags: Vec<String>,
    pub sec: Option<(f64, f64)>,
    pub trigger: Option<(Vec<usize>, f64)>,
    pub beside: Vec<Pick>,
    pub follows: Vec<Pick>,
    pub within: f64,
    pub together: bool,
    pub never: bool,
    pub second_half: bool,
    pub by: String,
    pub not: Vec<Pick>,
    pub after: Vec<Pick>,
    pub after_sec: f64,
    pub burst: f64,
    pub crit: bool,
    pub in_stun: bool,
    pub heavy: bool,
    pub causes_stun: bool,
    pub zone: String,
    pub anomaly: Option<bool>,
    pub new_anomaly: bool,
    pub start: bool,
    pub stun_start: bool,
    pub starts: Vec<String>,
    pub cast_sec: f64,
    pub cast_hits: usize,
}

#[derive(Clone)]
pub struct Bank {
    pub start: f64,
    pub max: f64,
    pub cost: f64,
    pub all: bool,
    pub gains: Vec<(Pick, f64)>,
}

#[derive(Clone)]
pub struct FireWindow {
    pub on: Pick,
    pub sec: f64,
    pub max: f64,
    pub after: f64,
    pub regrant: f64,
    pub opener: bool,
}

#[derive(Clone)]
pub struct NewRule {
    pub on: Pick,
    pub window: Option<FireWindow>,
    pub bank: Option<Bank>,
    pub like: Option<Pick>,
    pub cast: Option<Pick>,
    pub instead: Option<Pick>,
    pub below: Option<f64>,
    pub every: usize,
    pub cooldown: f64,
    pub after: Vec<f64>,
    pub ratio: Option<f64>,
    pub share: f64,
    pub disorder: f64,
    pub per_impact: Option<[f64; 3]>,
    pub of: String,
    pub from_mark: bool,
    pub crit_rate: f64,
    pub dmg_add: f64,
    pub sheer_add: f64,
    pub anomaly: bool,
    pub any_target: bool,
    pub next: bool,
    pub keep_stun: bool,
    pub nth: usize,
}

#[derive(Clone)]
pub struct ZeroRule {
    pub from: Option<(usize, usize, usize)>,
    pub from_text: String,
    pub before_ids: Vec<String>,
    pub before: String,
    pub refuse: Vec<String>,
}

#[derive(Clone)]
pub struct DropRule {
    pub on: Pick,
    pub base_ratio: f64,
    pub knock_on: String,
    pub team: Vec<TeamNote>,
    pub refuse_before: Option<Pick>,
}

#[derive(Clone)]
pub struct FiredRule {
    pub rules: Vec<NewRule>,
    pub casts: bool,
    pub knock_on: String,
    pub team: Vec<TeamNote>,
}

#[derive(Clone)]
pub struct DirectRule {
    pub on: Pick,
    pub ratio: f64,
    pub every: usize,
    pub every_below: Option<(f64, usize)>,
    pub cooldown: f64,
    pub after: Vec<f64>,
    pub less_dmg: Option<Vec<String>>,
    pub less_res: (String, String),
}

#[derive(Clone)]
pub struct RideRule {
    pub on: Pick,
    pub ratio: f64,
    pub less: f64,
}

#[derive(Clone)]
pub struct NewPrice {
    pub zero: Option<ZeroRule>,
    pub in_line: bool,
    pub burn_ticks: Option<(usize, usize)>,
    pub drop: Option<DropRule>,
    pub copy: Option<Pick>,
    pub fired: Option<FiredRule>,
    pub direct: Option<DirectRule>,
    pub rider: Option<RideRule>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Rides {
    Same,
    Less,
    Anomaly,
}

#[derive(Clone, Copy, PartialEq)]
pub enum RideOf {
    Host,
    Ap,
    MarkAtk,
}

#[derive(Clone, Copy)]
pub struct Rider {
    pub kind: Rides,
    pub base: f64,
    pub own: f64,
    pub of: RideOf,
    pub crit_rate: f64,
    pub dmg_add: f64,
    pub sheer_add: f64,
    pub mult: f64,
    pub rate: f64,
    pub dmg_less: f64,
    pub res_less: f64,
    pub ms_dmg: f64,
    pub crit_dmg: f64,
    pub acm_logged: bool,
}

#[derive(Clone, Default)]
pub struct HitChange {
    pub drop: bool,
    pub copies: usize,
    pub riders: Vec<Rider>,
}

#[derive(Clone, Serialize)]
pub struct MsWhy {
    pub m: usize,
    pub id: String,
    pub why: String,
}

#[derive(Clone)]
pub struct NewPriced {
    pub m: usize,
    pub label: String,
    pub crit_rate: Option<f64>,
}

#[derive(Clone)]
pub struct NewHits {
    pub at: Vec<HitChange>,
    pub priced: Vec<NewPriced>,
    pub unread: Vec<MsWhy>,
}

fn one_pick(n: Node<'_>, key: &str) -> Vec<Pick> {
    if let Some(x) = object(n, key) { vec![Pick::read(x)] } else { Vec::new() }
}
fn some_pick(n: Node<'_>, key: &str) -> Option<Pick> {
    object(n, key).map(Pick::read)
}
impl Pick {
    pub fn read(n: Node<'_>) -> Pick {
        let mut sec: Option<(f64, f64)> = None;
        if let Some(v) = n.get("sec")
            && v.is_array()
        {
            let x = numbers(n, "sec");
            if x.len() == 2 {
                sec = Some((x[0], x[1]));
            }
        }
        let mut trigger: Option<(Vec<usize>, f64)> = None;
        if let Some(t) = object(n, "trigger") {
            let within = number(t, "within");
            trigger = Some((ids(t, "skillIds"), if within == 0.0 { 0.25 } else { within }));
        }
        let mut out = Pick {
            skill_ids: ids(n, "skillIds"),
            clients: texts(n, "clientNames"),
            tags: texts(n, "tags"),
            sec,
            trigger,
            beside: one_pick(n, "beside"),
            follows: one_pick(n, "follows"),
            within: number(n, "within"),
            together: yes(n, "together"),
            never: yes(n, "never"),
            second_half: word(n, "group") == "secondHalf",
            by: word(n, "by"),
            not: one_pick(n, "not"),
            after: Vec::new(),
            after_sec: 0.0,
            burst: number(n, "burstSec"),
            crit: yes(n, "crit"),
            in_stun: yes(n, "inStun"),
            heavy: yes(n, "heavy"),
            causes_stun: yes(n, "causesStun"),
            zone: word(n, "zone"),
            anomaly: if let Some(v) = n.get("anomaly") { v.as_bool() } else { None },
            new_anomaly: yes(n, "newAnomaly"),
            start: yes(n, "start"),
            stun_start: yes(n, "stunStart"),
            starts: texts(n, "starts"),
            cast_sec: number(n, "sec"),
            cast_hits: number(n, "hits") as usize,
        };
        if let Some(x) = object(n, "after") {
            out.after = one_pick(x, "on");
            out.after_sec = number(x, "sec");
        }
        out
    }
}

fn or_infinite(x: f64) -> f64 {
    if x == 0.0 { f64::INFINITY } else { x }
}
pub fn team_notes(n: Node<'_>) -> Vec<TeamNote> {
    let mut out: Vec<TeamNote> = Vec::new();
    if let Some(list) = n.get("team") {
        let it = list.elems();
        for t in it {
            out.push(TeamNote { agents: ids(t, "agents"), refuse: yes(t, "refuse"), why: word(t, "why") });
        }
    }
    out
}
impl NewRule {
    pub fn read(n: Node<'_>) -> NewRule {
        let mut window: Option<FireWindow> = None;
        if let Some(w) = object(n, "window")
            && let Some(on) = object(w, "on")
        {
            window = Some(FireWindow {
                on: Pick::read(on),
                sec: number(w, "sec"),
                max: or_infinite(number(w, "max")),
                after: number(w, "afterSec"),
                regrant: number(w, "regrantSec"),
                opener: yes(w, "opener"),
            });
        }
        let mut bank: Option<Bank> = None;
        if let Some(b) = object(n, "bank") {
            let mut gains: Vec<(Pick, f64)> = Vec::new();
            if let Some(list) = b.get("gains") {
                let it = list.elems();
                for g in it {
                    if let Some(on) = object(g, "on") {
                        gains.push((Pick::read(on), number(g, "each")));
                    }
                }
            }
            let cost = number(b, "cost");
            bank = Some(Bank {
                start: number(b, "start"),
                max: or_infinite(number(b, "max")),
                cost: if cost == 0.0 { 1.0 } else { cost },
                all: yes(b, "all"),
                gains,
            });
        }
        let after: Vec<f64> = if present(n, "afterSec") { numbers(n, "afterSec") } else { vec![0.0] };
        let mut per: Option<[f64; 3]> = None;
        if let Some(p) = object(n, "perImpact") {
            per = Some([number(p, "over"), number(p, "each"), number(p, "max")]);
        }
        NewRule {
            on: Pick::read(object(n, "on").unwrap_or(n)),
            window,
            bank,
            like: some_pick(n, "like"),
            cast: some_pick(n, "cast"),
            instead: some_pick(n, "instead"),
            below: opt(n, "below"),
            every: number(n, "every") as usize,
            cooldown: number(n, "cooldownSec"),
            after,
            ratio: opt(n, "ratio"),
            share: number(n, "share"),
            disorder: number(n, "disorder"),
            per_impact: per,
            of: word(n, "of"),
            from_mark: word(n, "dmgOf") == "mark",
            crit_rate: number(n, "critRate"),
            dmg_add: number(n, "dmgAdd"),
            sheer_add: number(n, "sheerAdd"),
            anomaly: yes(n, "anomaly"),
            any_target: yes(n, "anyTarget"),
            next: yes(n, "next"),
            keep_stun: yes(n, "keepStun"),
            nth: number(n, "nth") as usize,
        }
    }
}

impl NewPrice {
    pub fn read(price: Option<Node<'_>>) -> NewPrice {
        let mut out = NewPrice { zero: None, in_line: false, burn_ticks: None, drop: None, copy: None, fired: None, direct: None, rider: None };
        let Some(p) = price else {
            return out;
        };
        if let Some(z) = object(p, "zero") {
            out.zero = Some(ZeroRule {
                from: version_of(&word(z, "fromVersion")),
                from_text: word(z, "fromVersion"),
                before_ids: texts(z, "beforeSkillIds"),
                before: word(z, "before"),
                refuse: texts(z, "refuseSkillIds"),
            });
        } else if yes(p, "zero") {
            out.zero = Some(ZeroRule { from: None, from_text: String::new(), before_ids: Vec::new(), before: String::new(), refuse: Vec::new() });
        }
        out.in_line = present(p, "inLine");
        if let Some(b) = object(p, "burnTicks") {
            out.burn_ticks = Some((number(b, "below") as usize, number(b, "at") as usize));
        }
        if let Some(d) = object(p, "drop") {
            out.drop = Some(DropRule {
                on: Pick::read(d),
                base_ratio: number(d, "baseRatio"),
                knock_on: word(d, "knockOn"),
                team: team_notes(d),
                refuse_before: some_pick(d, "refuseBeforeInStun"),
            });
        }
        if let Some(c) = object(p, "copy") {
            out.copy = some_pick(c, "on");
        }
        if let Some(f) = object(p, "fired") {
            let mut rules: Vec<NewRule> = Vec::new();
            if let Some(list) = f.get("hits")
                && list.is_array()
            {
                let it = list.elems();
                for x in it {
                    rules.push(NewRule::read(x));
                }
            } else {
                rules.push(NewRule::read(f));
            }
            let casts = rules.iter().any(|r| r.cast.is_some());
            out.fired = Some(FiredRule { rules, casts, knock_on: word(f, "knockOn"), team: team_notes(f) });
        }
        if let Some(d) = object(p, "directRider")
            && let Some(on) = object(d, "on")
        {
            let mut below: Option<(f64, usize)> = None;
            if let Some(e) = object(d, "everyBelow") {
                below = Some((number(e, "m"), number(e, "every") as usize));
            }
            let mut res = (String::new(), String::new());
            if let Some(r) = object(d, "lessRes") {
                res = (word(r, "stat"), word(r, "name"));
            }
            out.direct = Some(DirectRule {
                on: Pick::read(on),
                ratio: number(d, "ratio"),
                every: number(d, "every") as usize,
                every_below: below,
                cooldown: number(d, "cooldownSec"),
                after: numbers(d, "afterSec"),
                less_dmg: if present(d, "lessDmg") { Some(texts(d, "lessDmg")) } else { None },
                less_res: res,
            });
        }
        if let Some(r) = object(p, "rider")
            && let Some(on) = object(r, "on")
        {
            out.rider = Some(RideRule { on: Pick::read(on), ratio: number(r, "ratio"), less: number(r, "anomalyCritDmgLess") });
        }
        out
    }
}

impl Lab {
    pub fn picks(&self, i: usize, p: &Pick) -> bool {
        let h = &self.a.report.rows[i];
        p.skill_ids.contains(&self.a.keys[i].any_skill)
            || p.clients.iter().any(|c| h.client_name.starts_with(c))
            || (!p.tags.is_empty() && has_tag_set(&h.tags, &p.tags))
    }

    pub fn matched(&self, hits: &[usize], p: &Pick, clock: bool) -> Vec<usize> {
        let rows = self.a.report.rows.as_slice();
        let zero = if clock && !self.dealt.is_empty() && p.sec.is_some() { rows[self.dealt[0]].time_sec } else { 0.0 };
        let mut base: Vec<bool> = Vec::new();
        for &i in hits {
            let mut ok = self.picks(i, p);
            if let Some(s) = p.sec {
                let t = rows[i].time_sec - zero;
                ok = ok && t >= s.0 && t <= s.1;
            }
            base.push(ok);
        }
        let mut out = (0..hits.len()).filter(|&k| base[k]).collect::<Vec<_>>();
        if let Some(t) = &p.trigger {
            let mut kept: Vec<usize> = Vec::new();
            for &k in &out {
                let mut j = k;
                while j > 0 {
                    j -= 1;
                    if base[j] {
                        continue;
                    }
                    let gap = rows[hits[k]].time_sec - rows[hits[j]].time_sec;
                    if gap >= 0.0 && gap <= t.1 + 0.000000001 && t.0.contains(&self.a.keys[hits[j]].any_skill) {
                        kept.push(k);
                    }
                    break;
                }
            }
            out = kept;
        }
        for b in &p.beside {
            let marks = hits.iter().copied().filter(|&i| self.picks(i, b)).map(|i| rows[i].time_sec).collect::<Vec<_>>();
            out.retain(|&k| marks.iter().any(|&m| abs(m - rows[hits[k]].time_sec) <= b.within + 0.000000001));
        }
        for f in &p.follows {
            let marks = hits.iter().copied().filter(|&i| self.picks(i, f)).map(|i| rows[i].time_sec).collect::<Vec<_>>();
            out.retain(|&k| marks.iter().any(|&m| rows[hits[k]].time_sec >= m && rows[hits[k]].time_sec - m <= f.within + 0.000000001) != f.never);
        }
        if p.second_half {
            let mut kept: Vec<usize> = Vec::new();
            let mut from = 0;
            for e in 1..out.len() + 1 {
                if e < out.len() && rows[hits[out[e]]].time_sec - rows[hits[out[e - 1]]].time_sec <= 0.05 + 0.000000001 {
                    continue;
                }
                let n = e - from;
                for x in from + n.div_ceil(2)..e {
                    kept.push(out[x]);
                }
                from = e;
            }
            out = kept;
        }
        out
    }

    fn later_in_stun(&self, i: usize, p: &Pick) -> bool {
        let rows = self.a.report.rows.as_slice();
        let h = &rows[i];
        let mut later = self.dealt.iter().copied().filter(|&d| d != i && rows[d].target == h.target && rows[d].time_sec >= h.time_sec).collect::<Vec<_>>();
        later.sort_by(|&x, &y| up(rows[x].time_sec, rows[y].time_sec));
        for &d in &later {
            if !rows[d].during_stun {
                return false;
            }
            if self.picks(d, p) {
                return true;
            }
        }
        false
    }

    pub fn stun_starts(&self) -> Vec<usize> {
        let mut last = Map::<String, bool>::default();
        let mut out: Vec<usize> = Vec::new();
        for &i in &self.dealt {
            let h = &self.a.report.rows[i];
            if last.get(&h.target).copied() == Some(false) && h.during_stun {
                out.push(i);
            }
            last.insert(h.target.clone(), h.during_stun);
        }
        out
    }

    pub fn fired_marks(&self, p: &Pick, n: usize, starts: &[usize]) -> Vec<usize> {
        if p.start {
            return if self.dealt.is_empty() { Vec::new() } else { vec![self.dealt[0]] };
        }
        if p.stun_start {
            return starts.to_vec();
        }
        let a = &self.a;
        let rows = a.report.rows.as_slice();
        let who = a.actors[n].who;
        let named = !p.skill_ids.is_empty() || !p.clients.is_empty() || !p.tags.is_empty();
        let mut earlier: Vec<f64> = Vec::new();
        for x in &p.after {
            for i in self.fired_marks(x, n, starts) {
                earlier.push(rows[i].time_sec);
            }
        }
        let mut last_of = Map::<String, f64>::default();
        let mut snap_of = Map::<String, String>::default();
        let mut out: Vec<usize> = Vec::new();
        for &i in &self.dealt {
            let h = &rows[i];
            let mine = a.info[i].who == who;
            if p.by == "mates" && mine {
                continue;
            }
            if p.by != "mates" && p.by != "squad" && !mine {
                continue;
            }
            if p.not.iter().any(|x| self.picks(i, x)) || (named && !self.picks(i, p)) {
                continue;
            }
            if p.crit && !h.crit {
                continue;
            }
            if p.in_stun
                && !h.during_stun
                && !starts.iter().any(|&s| rows[s].target == h.target && rows[s].time_sec >= h.time_sec && rows[s].time_sec - h.time_sec <= 0.05)
            {
                continue;
            }
            if (p.heavy && h.heavy != Some(true)) || (p.causes_stun && h.causes_stun != Some(true)) {
                continue;
            }
            if let Some(w) = p.anomaly
                && h.is_anomaly != w
            {
                continue;
            }
            if !p.zone.is_empty()
                && let Some(z) = &h.zone_tags
            {
                let mut ok = false;
                for part in z.split("|") {
                    ok = ok || part[0..part.find("=").unwrap_or(part.len())] == p.zone;
                }
                if !ok {
                    continue;
                }
            }
            if p.new_anomaly {
                let cat = seen_as(&h.category);
                if !h.is_anomaly || !is_status(&cat) {
                    continue;
                }
                let snap = format!("{}|{cat}|{}|{}", a.info[i].who, js_round(h.atk.unwrap_or(0.0)), js_round(h.anomaly_proficiency.unwrap_or(0.0)));
                let same = if let Some(x) = snap_of.get(&h.target).cloned() { x == snap } else { false };
                snap_of.insert(h.target.clone(), snap.clone());
                if same && (cat == "Burn" || cat == "Shock" || cat == "Corruption") {
                    continue;
                }
            }
            let t = h.time_sec;
            if !p.after.is_empty() && !earlier.iter().any(|&b| b <= t && t - b <= p.after_sec) {
                continue;
            }
            if p.burst > 0.0 {
                let key = format!("{}|{}|{}|{}", a.info[i].who, h.target, a.keys[i].any_skill, h.client_name);
                let last = last_of.get(&key).copied();
                last_of.insert(key, t);
                if let Some(l) = last
                    && t - l <= p.burst
                {
                    continue;
                }
            }
            out.push(i);
        }
        out
    }

    fn identifier_gap(&self, specs: &[Pick]) -> &'static str {
        if specs.iter().any(|s| !s.clients.is_empty()) && !self.dealt.iter().any(|&i| !self.a.report.rows[i].client_name.is_empty()) {
            return "this log does not name its hits";
        }
        if specs.iter().any(|s| !s.skill_ids.is_empty()) && !self.dealt.iter().any(|&i| self.a.keys[i].any_skill != 0) {
            return "this log has no skill ids";
        }
        ""
    }

    fn drop_gap(&self, p: &Pick) -> String {
        let mut specs: Vec<Pick> = vec![p.clone()];
        for x in &p.follows {
            specs.push(x.clone());
        }
        for x in &p.beside {
            specs.push(x.clone());
        }
        let gap = self.identifier_gap(&specs);
        if gap.is_empty()
            && let Some(t) = &p.trigger
            && !t.0.is_empty()
            && !self.dealt.iter().any(|&i| self.a.keys[i].any_skill != 0)
        {
            return "this log has no skill ids".to_string();
        }
        gap.to_string()
    }

    fn fired_gap(&self, f: &NewRule) -> String {
        let mut specs: Vec<Pick> = vec![f.on.clone()];
        if let Some(w) = &f.window {
            specs.push(w.on.clone());
        }
        if let Some(b) = &f.bank {
            for g in &b.gains {
                specs.push(g.0.clone());
            }
        }
        for k in 0..specs.len() {
            for x in specs[k].after.clone() {
                specs.push(x.clone());
            }
        }
        let gap = self.identifier_gap(&specs);
        if !gap.is_empty() {
            return gap.to_string();
        }
        let rows = self.a.report.rows.as_slice();
        if specs.iter().any(|s| s.heavy) && !self.dealt.iter().any(|&i| rows[i].heavy.is_some()) {
            return "this log does not say which hits are heavy".to_string();
        }
        if specs.iter().any(|s| s.causes_stun) && !self.dealt.iter().any(|&i| rows[i].causes_stun.is_some()) {
            return "this log does not say which hits can Stun".to_string();
        }
        String::new()
    }

    fn fired_times(&self, f: &NewRule, n: usize) -> Vec<(f64, usize)> {
        let rows = self.a.report.rows.as_slice();
        let starts = self.stun_starts();
        let marks = self.fired_marks(&f.on, n, &starts);
        let mut openers: Vec<usize> = Vec::new();
        if let Some(w) = &f.window {
            openers = self.fired_marks(&w.on, n, &starts);
        }
        let end = if self.dealt.is_empty() { 0.0 } else { rows[self.dealt[self.dealt.len() - 1]].time_sec };
        let mut gains: Vec<(f64, f64)> = Vec::new();
        let mut held: f64 = 0.0;
        let mut part: f64 = 0.0;
        if let Some(b) = &f.bank {
            for g in &b.gains {
                for i in self.fired_marks(&g.0, n, &starts) {
                    gains.push((rows[i].time_sec, g.1));
                }
            }
            gains.sort_by(|&x, &y| up(x.0, y.0));
            held = b.start.floor();
            part = b.start - held;
        }
        let mut used = 0;
        let mut out: Vec<(f64, usize)> = Vec::new();
        let mut last = f64::NEG_INFINITY;
        let mut seen = 0;
        let mut opened = 0;
        let mut left: f64 = 0.0;
        for &m in &marks {
            let t = rows[m].time_sec;
            if let Some(w) = &f.window {
                while opened < openers.len() && rows[openers[opened]].time_sec <= t - w.after + 0.000000001 {
                    if opened == 0 || rows[openers[opened]].time_sec - rows[openers[opened - 1]].time_sec > w.regrant {
                        left = w.max;
                    }
                    opened += 1;
                }
                if opened == 0 {
                    continue;
                }
                let o = openers[opened - 1];
                if t - rows[o].time_sec > w.sec || left <= 0.0 || (w.opener && self.a.info[m].who != self.a.info[o].who) {
                    continue;
                }
            }
            seen += 1;
            if (f.every > 0 && seen % f.every != 0) || t - last < f.cooldown - 0.000000001 {
                continue;
            }
            let mut times: f64 = 1.0;
            if let Some(b) = &f.bank {
                while used < gains.len() && gains[used].0 <= t + 0.000000001 {
                    part += gains[used].1;
                    used += 1;
                    let whole = (part + 0.000000001).floor();
                    part -= whole;
                    held = b.max.min(held + whole);
                }
                if held < b.cost {
                    continue;
                }
                if b.all {
                    times = held;
                }
                held -= times * b.cost;
            }
            last = t;
            left -= 1.0;
            for _ in 0..times as usize {
                for &after in &f.after {
                    if t + after <= end + 0.000000001 {
                        out.push((t + after, m));
                    }
                }
            }
        }
        out
    }

    fn fired_host(&self, f: &NewRule, hits: &[usize], like: &Option<Vec<usize>>, t: f64, target: &str) -> Option<usize> {
        let mut near: Vec<(usize, f64)> = Vec::new();
        for k in 0..hits.len() {
            let h = &self.a.report.rows[hits[k]];
            if h.is_anomaly != f.anomaly || (h.target != target && !f.any_target) || h.damage <= 0.0 || h.damage_mv_pct.unwrap_or(0.0) <= 0.0 {
                continue;
            }
            if !f.anomaly {
                let bad = if h.crit_rate_pct.is_some() {
                    f.ratio.is_some() && abs(h.added_damage.unwrap_or(0.0)) > 0.0
                } else {
                    h.crit || f.like.is_none() || f.ratio.is_some() || f.crit_rate != 0.0
                };
                if bad {
                    continue;
                }
            }
            if let Some(l) = like
                && !l.contains(&k)
            {
                continue;
            }
            let ahead = h.time_sec - t;
            near.push((k, if f.next && ahead <= 0.05 { 1000000.0 - ahead } else { abs(ahead) }));
        }
        if near.is_empty() {
            return None;
        }
        near.sort_by(|&x, &y| up(x.1, y.1));
        Some(near[if f.nth < near.len() { f.nth } else { 0 }].0)
    }

    fn casts_of(&self, hits: &[usize], p: &Pick) -> Vec<Vec<usize>> {
        let rows = self.a.report.rows.as_slice();
        let mut casts: Vec<Vec<usize>> = Vec::new();
        for k in 0..hits.len() {
            if !self.picks(hits[k], p) {
                continue;
            }
            let h = &rows[hits[k]];
            let mut since = f64::INFINITY;
            if !casts.is_empty() {
                let open = casts[casts.len() - 1].as_slice();
                since = h.time_sec - rows[hits[open[if p.starts.is_empty() { open.len() - 1 } else { 0 }]]].time_sec;
            }
            if if p.starts.is_empty() { since > 1.5 } else { p.starts.iter().any(|it| it == &h.client_name) } {
                casts.push(vec![k]);
            } else if p.starts.is_empty() || since <= p.cast_sec {
                let at = casts.len() - 1;
                casts[at].push(k);
            }
        }
        casts
    }

    fn fired_cast(&self, p: &Pick, hits: &[usize], casts: &[Vec<usize>], t: f64, target: &str) -> Vec<(usize, f64)> {
        let rows = self.a.report.rows.as_slice();
        let mut best: Option<(usize, f64)> = None;
        for c in 0..casts.len() {
            let on = casts[c]
                .iter()
                .copied()
                .filter(|&k| rows[hits[k]].target == target && rows[hits[k]].damage > 0.0 && rows[hits[k]].damage_mv_pct.unwrap_or(0.0) > 0.0)
                .collect::<Vec<_>>();
            if on.len() < p.cast_hits {
                continue;
            }
            let far = abs(rows[hits[casts[c][0]]].time_sec - t);
            if let Some(b) = best
                && far >= b.1
            {
                continue;
            }
            best = Some((c, far));
        }
        let Some(b) = best else {
            return Vec::new();
        };
        let from = rows[hits[casts[b.0][0]]].time_sec;
        casts[b.0]
            .iter()
            .copied()
            .filter(|&k| rows[hits[k]].target == target && rows[hits[k]].damage > 0.0 && rows[hits[k]].damage_mv_pct.unwrap_or(0.0) > 0.0)
            .map(|k| (k, t + rows[hits[k]].time_sec - from))
            .collect::<Vec<_>>()
    }
}

impl Hit {
    fn crit_if_crit(&self) -> f64 {
        let old = self.crit_mult.unwrap_or_else(|| 1.0 + self.crit_dmg_pct.unwrap_or(0.0) / 100.0);
        if !self.crit
            && old <= 1.0
            && let Some(d) = self.crit_dmg_pct
        {
            1.0 + d / 100.0
        } else {
            old
        }
    }
}

fn not_zero(x: Option<f64>) -> f64 {
    if x.unwrap_or(0.0) == 0.0 { 1.0 } else { x.unwrap_or(1.0) }
}
impl Hit {
    fn stun_part(&self) -> f64 {
        not_zero(if self.during_stun { self.stun_mult } else { self.not_stunned_taken_mult })
    }
}

impl Lab {
    fn fired_rider(&self, f: &NewRule, i: usize, m: usize, t: f64, own: f64, armorer: bool) -> Option<Rider> {
        let rows = self.a.report.rows.as_slice();
        let h = &rows[i];
        let mark = &rows[m];
        let mult = h.crit_if_crit();
        let rolls = !h.is_anomaly && h.crit_rate_pct.is_some();
        let rate = clamp01(clamp01(h.crit_rate_pct.unwrap_or(0.0) / 100.0) + f.crit_rate);
        let mut near = m;
        for &x in &self.dealt {
            if rows[x].is_anomaly || rows[x].target != h.target {
                continue;
            }
            if abs(rows[x].time_sec - t) < abs(rows[near].time_sec - t) {
                near = x;
            }
        }
        let stun = if !f.keep_stun && rows[near].during_stun != h.during_stun { rows[near].stun_part() / h.stun_part() } else { 1.0 };
        let logged = h.damage_mv_pct.unwrap_or(0.0) / 100.0;
        let share = h.disorder_ratio.unwrap_or(0.0);
        let mv = if f.anomaly && !h.base_derived && h.base_damage.unwrap_or(0.0) > 0.0 && h.atk.unwrap_or(0.0) > 0.0 {
            h.base_damage.unwrap_or(0.0) / h.atk.unwrap_or(1.0)
        } else {
            logged * (if f.anomaly && share > 0.0 { share } else { 1.0 })
        };
        let live = if let Some(v) = mark.daze_impact { Some(v) } else { mark.impact };
        let mut ratio = f.ratio;
        if let Some(p) = f.per_impact {
            let Some(v) = live else {
                return None;
            };
            ratio = Some(f.ratio.unwrap_or(0.0) + p[2].min(p[1] * (v - p[0]).max(0.0)));
        }
        if f.disorder != 0.0 {
            ratio = Some(f.disorder * logged);
        }
        let of: RideOf = match f.of.as_str() {
            "ap" => RideOf::Ap,
            "markAtk" => RideOf::MarkAtk,
            _ => RideOf::Host,
        };
        let atk = h.atk.unwrap_or(0.0);
        let mut stat: f64 = 1.0;
        if of == RideOf::Ap {
            stat = h.anomaly_proficiency.unwrap_or(0.0) / atk;
        } else if of == RideOf::MarkAtk {
            stat = mark.atk.unwrap_or(0.0) / atk;
        }
        let mut crit: f64 = 1.0;
        if h.is_sharp(armorer) {
            crit = h.sharp_expected_over_rolled();
        } else if rolls {
            crit = (1.0 + rate * (mult - 1.0)) / (if h.crit { mult } else { 1.0 });
        }
        let mut scale: f64 = 1.0;
        if f.share != 0.0 {
            scale = f.share;
        } else if let Some(r) = ratio {
            scale = r / mv;
        }
        let base = scale * stat * crit * stun;
        if !(base > 0.0) || !base.is_finite() {
            return None;
        }
        let swap = if f.from_mark { not_zero(mark.dmg_bonus_mult) - not_zero(h.dmg_bonus_mult) } else { 0.0 };
        Some(Rider {
            kind: Rides::Same,
            base,
            own: if f.ratio.is_none() && f.disorder == 0.0 { 1.0 } else { own },
            of,
            crit_rate: f.crit_rate,
            dmg_add: swap + f.dmg_add,
            sheer_add: f.sheer_add,
            mult,
            rate: if rolls { rate } else { 1.0 },
            dmg_less: 0.0,
            res_less: 0.0,
            ms_dmg: 0.0,
            crit_dmg: 0.0,
            acm_logged: false,
        })
    }

    fn direct_rider(&self, i: usize, r: &DirectRule, land: f64, ms_dmg: f64, own: f64) -> Option<Rider> {
        let rows = self.a.report.rows.as_slice();
        let h = &rows[i];
        let mv = h.damage_mv_pct.unwrap_or(0.0);
        let mult = h.crit_if_crit();
        let Some(cr) = h.crit_rate_pct else {
            return None;
        };
        let terms = terms_of(&h.hit_modifier_sources);
        let same = r.less_dmg.is_none() && r.less_res.0.is_empty();
        let mut res: f64 = 0.0;
        let mut named = false;
        let mut dmg: f64 = 0.0;
        for t in &terms {
            if !r.less_res.0.is_empty() && t.stat == r.less_res.0 && t.name.starts_with(&r.less_res.1) {
                named = true;
                res += t.value;
            }
            if t.stat == "AddedDamageRatio"
                && let Some(list) = &r.less_dmg
                && list.iter().any(|n| t.name.starts_with(n))
            {
                dmg += t.value;
            }
        }
        if !(mv > 0.0) || !(mult > 0.0) {
            return None;
        }
        if !same && (h.dmg_bonus_mult.unwrap_or(0.0) <= 0.0 || h.res_mult.unwrap_or(0.0) <= 0.0 || !named) {
            return None;
        }
        let mut near = i;
        let mut found = false;
        if land > h.time_sec {
            for &x in &self.dealt {
                if x == i || rows[x].is_anomaly || rows[x].target != h.target {
                    continue;
                }
                if !found || abs(rows[x].time_sec - land) < abs(rows[near].time_sec - land) {
                    near = x;
                }
                found = true;
            }
        }
        let expected = 1.0 + clamp01(cr / 100.0) * (mult - 1.0);
        let base = (r.ratio * 100.0 / mv) * (expected / (if h.crit { mult } else { 1.0 })) * (rows[near].stun_part() / h.stun_part());
        Some(Rider {
            kind: if same { Rides::Same } else { Rides::Less },
            base,
            own,
            dmg_less: dmg,
            res_less: -res,
            ms_dmg,
            of: RideOf::Host,
            crit_rate: 0.0,
            dmg_add: 0.0,
            sheer_add: 0.0,
            mult: 1.0,
            rate: 1.0,
            crit_dmg: 0.0,
            acm_logged: false,
        })
    }
}

fn lower_rate(a: Option<f64>, b: f64) -> Option<f64> {
    Some(if let Some(x) = a { x.min(b) } else { b })
}
fn below_one(a: Option<f64>) -> Option<f64> {
    if let Some(x) = a
        && x < 1.0
    {
        a
    } else {
        None
    }
}
impl Lab {
    pub fn new_hits(&self, n: usize, from: usize, to: usize, own: &[f64], dmg: &[f64]) -> NewHits {
        let me = &self.a.actors[n];
        let mut out = NewHits { at: me.hits.iter().copied().map(|_| HitChange::default()).collect::<Vec<_>>(), priced: Vec::new(), unread: Vec::new() };
        let Some(rec) = self.r.mindscapes.get(&me.id) else {
            return out;
        };
        let squad = self.a.actors.iter().filter(|&m| m.who != me.who).map(|m| m.id).collect::<Vec<_>>();
        for k in rec.between(from, to) {
            let Some(level) = &rec.levels[k] else {
                continue;
            };
            for x in 0..level.new_hits.len() {
                let h = &level.new_hits[x];
                let say = MsWhy { m: k, id: format!("M{k} new hit {}", x + 1), why: String::new() };
                self.new_hit(n, from, to < from, h, &say, &squad, own, dmg, &mut out);
            }
        }
        out
    }
}

impl NewHits {
    fn refuse(&mut self, say: &MsWhy, why: &str) {
        self.unread.push(MsWhy { m: say.m, id: say.id.clone(), why: why.to_string() });
    }
}

fn team_on(notes: &[TeamNote], squad: &[usize]) -> Vec<usize> {
    (0..notes.len()).filter(|&k| notes[k].agents.iter().any(|&a| squad.contains(&a))).collect::<Vec<_>>()
}
impl Lab {
    fn new_hit(&self, n: usize, from: usize, down: bool, x: &MsNewHit, say: &MsWhy, squad: &[usize], own: &[f64], dmg: &[f64], out: &mut NewHits) {
        let rows = self.a.report.rows.as_slice();
        let hits = self.a.actors[n].hits.as_slice();
        let p = &x.price;
        let mut done = NewPriced { m: say.m, label: x.label.clone(), crit_rate: None };
        if let Some(z) = &p.zero {
            if let Some(first) = z.from {
                let played = version_of(&self.a.report.game_version);
                if if let Some(v) = played { older(v, first) } else { true } {
                    let mut seen = 0;
                    for &i in hits {
                        if z.before_ids.iter().any(|s| parse_count(s).unwrap_or(1) == self.a.keys[i].any_skill) {
                            seen += 1;
                        }
                    }
                    let when = if played.is_some() {
                        format!("a {} log", version_text(&self.a.report.game_version))
                    } else {
                        "a log that does not say which patch it was played on".to_string()
                    };
                    let what = if z.before.is_empty() { format!("before {} its extra hits dealt damage of their own", z.from_text) } else { z.before.clone() };
                    let count =
                        if seen > 0 { format!(" ({seen} hits of {} here, with their Daze and buildup)", z.before_ids.join(", ")) } else { String::new() };
                    out.refuse(say, &format!("{what}: on {when}{count} they are not priced"));
                    return;
                }
            }
            let mut seen = 0;
            for &i in hits {
                if z.refuse.iter().any(|s| parse_count(s).unwrap_or(1) == self.a.keys[i].any_skill) {
                    seen += 1;
                }
            }
            if seen > 0 {
                out.refuse(say, &format!("{seen} hits of a skill no logged run had ({}): its extra hits are not priced", z.refuse.join(", ")));
                return;
            }
            out.priced.push(done);
        } else if p.in_line {
            out.priced.push(done);
        } else if let Some(b) = p.burn_ticks {
            self.new_burn_ticks(n, down, b, say, done, out);
        } else if down && let Some(d) = &p.drop {
            self.drop_hits(hits, d, say, squad, done, out);
        } else if !down && let Some(c) = &p.copy {
            let idx = self.matched(hits, c, false);
            let busy = self.busy(hits, &idx);
            if busy > 0 {
                out.refuse(say, &format!("{busy} of its {} hits carry Daze or Anomaly buildup on this log: not copied", idx.len()));
                return;
            }
            for &i in &idx {
                out.at[i].copies += 1;
            }
            out.priced.push(done);
        } else if !down && let Some(f) = &p.fired {
            self.fire_new(n, from, f, say, squad, own, done, out);
        } else if !down && let Some(r) = &p.direct {
            let mut every = r.every;
            if let Some(b) = r.every_below
                && (from as f64) < b.0
            {
                every = b.1;
            }
            let mut last = f64::NEG_INFINITY;
            let mut unreadable = 0;
            let mut fired = 0;
            let mut seen = 0;
            let mut rolled: Option<f64> = None;
            for k in 0..hits.len() {
                if !self.picks(hits[k], &r.on) {
                    continue;
                }
                let h = &rows[hits[k]];
                seen += 1;
                if (every > 0 && seen % every != 0) || h.time_sec - last < r.cooldown {
                    continue;
                }
                last = h.time_sec;
                let riders = r
                    .after
                    .iter()
                    .copied()
                    .map(|after| self.direct_rider(hits[k], r, h.time_sec + after, dmg[k], if own[k] == 0.0 { 1.0 } else { own[k] }))
                    .collect::<Vec<_>>();
                if riders.iter().any(|q| q.is_none()) {
                    unreadable += 1;
                    continue;
                }
                fired += 1;
                for q in &riders {
                    if let Some(y) = *q {
                        out.at[k].riders.push(y);
                    }
                }
                rolled = lower_rate(rolled, clamp01(h.crit_rate_pct.unwrap_or(0.0) / 100.0));
            }
            if unreadable > 0 {
                out.refuse(
                    say,
                    &format!("{unreadable} of its {} trigger hits do not name what the extra hits leave out: no extra hits beside them", unreadable + fired),
                );
            }
            if fired > 0 {
                done.crit_rate = below_one(rolled);
                out.priced.push(done);
            }
        } else if !down && let Some(r) = &p.rider {
            self.ride_anomaly(hits, r, say, own, done, out);
        }
    }

    fn busy(&self, hits: &[usize], idx: &[usize]) -> usize {
        let mut out = 0;
        for &k in idx {
            let h = &self.a.report.rows[hits[k]];
            if h.daze > 0.0 || h.anomaly_buildup.unwrap_or(0.0) > 0.0 {
                out += 1;
            }
        }
        out
    }

    fn new_burn_ticks(&self, n: usize, down: bool, b: (usize, usize), say: &MsWhy, done: NewPriced, out: &mut NewHits) {
        let runs = self.burn_runs(n);
        if !down {
            let end = if self.dealt.is_empty() { f64::INFINITY } else { self.a.report.rows[self.dealt[self.dealt.len() - 1]].time_sec };
            let mut longer = 0;
            for r in &runs {
                if r.idx.len() > b.0 {
                    longer += 1;
                }
                if r.idx.len() != b.0 {
                    continue;
                }
                let more = ((b.1 - b.0) as f64).min(((end - r.last) / 0.5 + 0.000001).floor());
                out.at[r.idx[r.idx.len() - 1]].copies += more.max(0.0) as usize;
            }
            out.priced.push(done);
            if longer > 0 {
                out.refuse(say, &format!("{longer} Burns already run past {} ticks, a refresh the log does not mark: no ticks added to them", b.0));
            }
            return;
        }
        let refused = self.burn_refusal(n, b.0, b.1);
        if !refused.is_empty() {
            out.refuse(say, &refused);
            return;
        }
        let mut merged: Vec<String> = Vec::new();
        for r in &runs {
            if r.idx.len() > b.1 {
                merged.push(format!("{}", r.idx.len()));
                continue;
            }
            for x in 0..r.idx.len() {
                if x >= b.0 {
                    out.at[r.idx[x]].drop = true;
                }
            }
        }
        out.priced.push(done);
        if !merged.is_empty() {
            out.refuse(say, &format!("{} Burns run {} ticks, a refresh the log does not mark: their ticks are not taken off", merged.len(), merged.join(", ")));
        }
    }

    fn drop_hits(&self, hits: &[usize], d: &DropRule, say: &MsWhy, squad: &[usize], done: NewPriced, out: &mut NewHits) {
        let rows = self.a.report.rows.as_slice();
        let gap = self.drop_gap(&d.on);
        if !gap.is_empty() {
            out.refuse(say, &format!("{gap}: its extra hits are not taken off"));
            return;
        }
        let mut idx = self.matched(hits, &d.on, true);
        if d.base_ratio != 0.0 {
            if idx.iter().any(|&k| rows[hits[k]].base_derived || rows[hits[k]].base_damage.unwrap_or(0.0) <= 0.0 || rows[hits[k]].atk.unwrap_or(0.0) <= 0.0) {
                out.refuse(say, "only base damage tells its hits from her other Ablooms, and this log has none: not taken off");
                return;
            }
            idx.retain(|&k| abs(rows[hits[k]].base_damage.unwrap_or(0.0) / rows[hits[k]].atk.unwrap_or(1.0) - d.base_ratio) < 0.02);
        }
        let busy = self.busy(hits, &idx);
        if busy > 0 {
            out.refuse(say, &format!("{busy} of its {} hits carry Daze or Anomaly buildup on this log: not taken off", idx.len()));
            return;
        }
        let mates: Vec<usize> = if idx.is_empty() { Vec::new() } else { team_on(&d.team, squad) };
        for &m in &mates {
            if d.team[m].refuse {
                out.refuse(say, &d.team[m].why);
                return;
            }
        }
        for b in &d.on.beside {
            if b.together {
                continue;
            }
            for j in 1..idx.len() {
                if rows[hits[idx[j]]].time_sec - rows[hits[idx[j - 1]]].time_sec <= b.within + 0.000000001 {
                    out.refuse(say, "two hits at one of its markers on this log, which cannot be told apart: not taken off");
                    return;
                }
            }
        }
        if let Some(b) = &d.refuse_before {
            let stepping = idx.iter().copied().filter(|&k| self.later_in_stun(hits[k], b)).collect::<Vec<_>>().len();
            if stepping > 0 {
                out.refuse(say, &format!("{stepping} of its {} hits land before a later hit of that Stun they count towards: not taken off", idx.len()));
                return;
            }
        }
        for &k in &idx {
            out.at[k].drop = true;
        }
        out.priced.push(done);
        if !d.knock_on.is_empty() && !idx.is_empty() {
            out.refuse(say, &d.knock_on);
        }
        for &m in &mates {
            out.refuse(say, &d.team[m].why);
        }
    }

    fn fire_new(&self, n: usize, from: usize, f: &FiredRule, say: &MsWhy, squad: &[usize], own: &[f64], mut done: NewPriced, out: &mut NewHits) {
        let rows = self.a.report.rows.as_slice();
        let me = &self.a.actors[n];
        let hits = me.hits.as_slice();
        let mates = team_on(&f.team, squad);
        for &m in &mates {
            out.refuse(say, &f.team[m].why);
        }
        if mates.iter().any(|&m| f.team[m].refuse) {
            return;
        }
        let rules = f.rules.iter().filter(|&r| if let Some(b) = r.below { (from as f64) < b } else { true }).cloned().collect::<Vec<_>>();
        for r in &rules {
            let gap = self.fired_gap(r);
            if !gap.is_empty() {
                out.refuse(say, &format!("{gap}: its extra hits are not added"));
                return;
            }
        }
        let mut lost = 0;
        let mut fired = 0;
        let mut marks = 0;
        let mut rolled: Option<f64> = None;
        for r in &rules {
            let like: Option<Vec<usize>> = r.like.as_ref().map(|p| self.matched(hits, p, false));
            let casts: Vec<Vec<usize>> = if let Some(p) = &r.cast { self.casts_of(hits, p) } else { Vec::new() };
            let instead: Vec<Vec<usize>> = if let Some(p) = &r.instead { self.casts_of(hits, p) } else { Vec::new() };
            for x in self.fired_times(r, n) {
                let (t, m) = x;
                marks += 1;
                let mut landed: Vec<(usize, f64)> = Vec::new();
                if let Some(p) = &r.cast {
                    landed = self.fired_cast(p, hits, &casts, t, &rows[m].target);
                } else if let Some(k) = self.fired_host(r, hits, &like, t, &rows[m].target) {
                    landed.push((k, t));
                }
                let riders = landed
                    .iter()
                    .copied()
                    .map(|y| self.fired_rider(r, hits[y.0], m, y.1, if own[y.0] == 0.0 { 1.0 } else { own[y.0] }, me.class == Class::Armorer))
                    .collect::<Vec<_>>();
                if riders.is_empty() || riders.iter().any(|q| q.is_none()) {
                    lost += 1;
                    continue;
                }
                fired += 1;
                for j in 0..riders.len() {
                    if let Some(y) = riders[j] {
                        out.at[landed[j].0].riders.push(y);
                        rolled = lower_rate(rolled, y.rate);
                    }
                }
                for c in &instead {
                    if c.iter().any(|&k| hits[k] == m) {
                        for &k in c {
                            out.at[k].drop = true;
                        }
                        break;
                    }
                }
            }
        }
        if lost > 0 {
            out.refuse(
                say,
                &format!(
                    "{lost} of its {marks} extra {} to read their factors from: not added",
                    if rules.iter().any(|r| r.cast.is_some()) { "casts have no whole logged cast" } else { "hits have no logged hit" }
                ),
            );
        }
        if fired > 0 || marks == 0 {
            done.crit_rate = below_one(rolled);
            out.priced.push(done);
        }
        if fired > 0 && !f.knock_on.is_empty() {
            out.refuse(say, &f.knock_on);
        }
    }

    fn ride_anomaly(&self, hits: &[usize], r: &RideRule, say: &MsWhy, own: &[f64], mut done: NewPriced, out: &mut NewHits) {
        let mut unreadable = 0;
        let mut on = 0;
        let mut rolled: Option<f64> = None;
        for k in 0..hits.len() {
            if !self.picks(hits[k], &r.on) {
                continue;
            }
            let h = &self.a.report.rows[hits[k]];
            let mv = h.damage_mv_pct.unwrap_or(0.0);
            let cd = modifier_value(&h.other_modifiers, "buffcriticaldamageratiodelta");
            let col = h.anomaly_crit_mult.unwrap_or(0.0);
            let mut acm: Option<f64> = None;
            if col > 0.0 && h.crit {
                acm = Some(col);
            } else if let Some(c) = cd {
                acm = Some(1.0 + c);
            }
            let raw = modifier_value(&h.other_modifiers, "buffcriticaldelta");
            let ok = mv > 0.0 && acm.is_some() && raw.is_some();
            if !ok || acm.unwrap_or(0.0) - 1.0 - r.less < 0.0 || (raw.unwrap_or(0.0) >= 1.0 && !h.crit) {
                unreadable += 1;
                continue;
            }
            let c = acm.unwrap_or(1.0);
            let rate = clamp01(raw.unwrap_or(0.0));
            if rate < 1.0 {
                rolled = lower_rate(rolled, rate);
            }
            on += 1;
            out.at[k].riders.push(Rider {
                kind: Rides::Anomaly,
                base: (r.ratio * 100.0 / mv) / (if h.crit { c } else { 1.0 }),
                rate,
                crit_dmg: c - 1.0 - r.less,
                acm_logged: col > 0.0,
                own: if own[k] == 0.0 { 1.0 } else { own[k] },
                of: RideOf::Host,
                crit_rate: 0.0,
                dmg_add: 0.0,
                sheer_add: 0.0,
                mult: 1.0,
                dmg_less: 0.0,
                res_less: 0.0,
                ms_dmg: 0.0,
            });
        }
        if unreadable > 0 {
            out.refuse(
                say,
                &format!("{unreadable} of its {} trigger hits log no ratio (damage_mv_pct) or no Anomaly CRIT: no extra hit beside them", unreadable + on),
            );
        }
        if on > 0 {
            done.crit_rate = rolled;
            out.priced.push(done);
        }
    }
}
