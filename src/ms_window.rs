use crate::*;

#[derive(Clone)]
pub struct NamedTerm {
    pub names: Vec<String>,
    pub column: usize,
    pub stat: String,
    pub value: Option<f64>,
    pub base: f64,
    pub cap: f64,
}

#[derive(Clone)]
pub struct SpanEdge {
    pub buff: String,
    pub at_end: bool,
    pub group: Option<f64>,
}

#[derive(Clone)]
pub struct StartSource {
    pub skills: Vec<String>,
    pub spans: Vec<SpanEdge>,
}

#[derive(Clone)]
pub struct HitSpans {
    pub skill_ids: Vec<usize>,
    pub gap: f64,
    pub tail: f64,
}

#[derive(Clone)]
pub struct Win {
    pub hp_gain: Option<f64>,
    pub starts: Vec<StartSource>,
    pub seconds: f64,
    pub any_of: Vec<Win>,
    pub spans: String,
    pub any_squad: bool,
    pub on_enemy: bool,
    pub tail: f64,
    pub after: Option<(String, f64)>,
    pub hit_spans: Option<HitSpans>,
    pub debuff: String,
    pub skill_ids: Vec<usize>,
    pub tags: Vec<String>,
    pub client_names: Vec<String>,
    pub by_use: bool,
    pub until_stun_end: bool,
    pub what: String,
}

#[derive(Clone)]
pub struct Where {
    pub any_of: Vec<Where>,
    pub named: Option<NamedTerm>,
    pub not_named: Option<NamedTerm>,
    pub skill_ids: Option<Vec<usize>>,
    pub not_skill_ids: Option<Vec<usize>>,
    pub client_names: Vec<String>,
    pub tags: Vec<String>,
    pub window: Option<Win>,
    pub not_window: Option<Win>,
}

#[derive(Clone)]
pub enum Counting {
    Hits(f64, f64, f64, Option<(Vec<String>, Vec<String>)>),
    PerSkill(Vec<usize>, f64, f64),
    HpLost(f64),
    SincePrevious(String, f64, f64, f64),
    Named(NamedTerm),
    Energy(Vec<usize>, Vec<usize>, f64, f64),
    Unread,
}

#[derive(Clone)]
pub struct UpWindow {
    pub line: Line,
    pub backstab: bool,
    pub reach: Option<Where>,
    pub stacks: Option<Counting>,
    pub value_named: Option<(String, String)>,
    pub needs_name: String,
    pub estimate: Option<String>,
    pub fallback: Vec<UpWindow>,
}

impl NamedTerm {
    pub fn read(n: Node<'_>) -> NamedTerm {
        let mut names = texts(n, "names");
        if names.is_empty() {
            names = texts(n, "name");
        }
        NamedTerm {
            names: names.iter().map(|x| bare_name(x)).collect::<Vec<_>>(),
            stat: word(n, "stat"),
            value: opt(n, "value"),
            base: number(n, "base"),
            cap: opt(n, "cap").unwrap_or(f64::INFINITY),
            column: match word(n, "column").as_str() {
                "attacker_stat_sources" => 1,
                "hit_modifier_sources" => 2,
                "target_stat_sources" => 3,
                _ => 0,
            },
        }
    }
}

impl Win {
    pub fn read(n: Node<'_>) -> Win {
        let mut starts: Vec<StartSource> = Vec::new();
        if let Some(list) = n.get("starts") {
            let it = list.elems();
            for x in it {
                let mut edges: Vec<SpanEdge> = Vec::new();
                if let Some(spans) = x.get("spans") {
                    let each = spans.elems();
                    for s in each {
                        edges.push(SpanEdge { buff: word(s, "buff"), at_end: word(s, "edge") == "end", group: opt(s, "groupSec") });
                    }
                }
                starts.push(StartSource { skills: texts(x, "skillStarts"), spans: edges });
            }
        }
        let mut any_of: Vec<Win> = Vec::new();
        if let Some(list) = n.get("anyOf") {
            let it = list.elems();
            for x in it {
                any_of.push(Win::read(x));
            }
        }
        let mut after: Option<(String, f64)> = None;
        if let Some(a) = object(n, "after") {
            after = Some((word(a, "buff"), number(a, "seconds")));
        }
        let mut hit_spans: Option<HitSpans> = None;
        if let Some(h) = object(n, "hitSpans") {
            hit_spans = Some(HitSpans { skill_ids: ids(h, "skillIds"), gap: number(h, "gapSec"), tail: number(h, "tailSec") });
        }
        Win {
            hp_gain: object(n, "hpGain").map(|g| number(g, "seconds")),
            starts,
            seconds: number(n, "seconds"),
            any_of,
            spans: word(n, "spans"),
            any_squad: yes(n, "anySquad"),
            on_enemy: yes(n, "onEnemy"),
            tail: number(n, "tailSec"),
            after,
            hit_spans,
            debuff: word(n, "debuff"),
            skill_ids: ids(n, "skillIds"),
            tags: texts(n, "tags"),
            client_names: texts(n, "clientNames"),
            by_use: present(n, "skillIds") || present(n, "tags") || present(n, "clientNames"),
            until_stun_end: yes(n, "untilStunEnd"),
            what: word(n, "what"),
        }
    }
}

fn list_or_none(n: Node<'_>, key: &str) -> Option<Vec<usize>> {
    if present(n, key) { Some(ids(n, key)) } else { None }
}
impl Where {
    pub fn read(n: Node<'_>) -> Where {
        let mut any_of: Vec<Where> = Vec::new();
        if let Some(list) = n.get("anyOf") {
            let it = list.elems();
            for x in it {
                any_of.push(Where::read(x));
            }
        }
        Where {
            any_of,
            named: object(n, "named").map(NamedTerm::read),
            not_named: object(n, "notNamed").map(NamedTerm::read),
            skill_ids: list_or_none(n, "skillIds"),
            not_skill_ids: list_or_none(n, "notSkillIds"),
            client_names: texts(n, "clientNames"),
            tags: texts(n, "tags"),
            window: object(n, "window").map(Win::read),
            not_window: object(n, "notWindow").map(Win::read),
        }
    }
}

impl Counting {
    pub fn read(n: Node<'_>) -> Counting {
        if let Some(c) = object(n, "hitCount") {
            let mut reset: Option<(Vec<String>, Vec<String>)> = None;
            if let Some(r) = object(c, "reset") {
                reset = Some((texts(r, "on"), texts(r, "keep")));
            }
            return Counting::Hits(number(c, "per"), number(c, "dodge"), number(c, "max"), reset);
        }
        if let Some(c) = object(n, "perSkill") {
            return Counting::PerSkill(ids(c, "skillIds"), number(c, "n"), number(c, "otherwise"));
        }
        if let Some(c) = object(n, "hpLost") {
            return Counting::HpLost(number(c, "max"));
        }
        if let Some(c) = object(n, "sincePrevious") {
            return Counting::SincePrevious(word(c, "category"), number(c, "seconds"), number(c, "per"), number(c, "max"));
        }
        if let Some(c) = object(n, "countNamed") {
            return Counting::Named(NamedTerm::read(c));
        }
        if let Some(c) = object(n, "energySpent") {
            return Counting::Energy(ids(c, "skillIds"), ids(c, "nextSkillIds"), number(c, "initial"), number(c, "per"));
        }
        Counting::Unread
    }
}

impl Line {
    pub fn overlaid(&self, n: Node<'_>) -> Line {
        let next = Line::read(n, 0);
        let mut out = self.clone();
        let it = n.fields();
        for f in it {
            match f.key().as_str() {
                "value" => {
                    out.value = next.value;
                }
                "perStack" => {
                    out.per_stack = next.per_stack;
                }
                "maxStacks" => {
                    out.max_stacks = next.max_stacks;
                }
                "scope" => {
                    out.scope = next.scope;
                }
                "recipient" => {
                    out.recipient = next.recipient.clone();
                }
                "hits" => {
                    out.reach = next.reach.clone();
                }
                "trigger" => {
                    out.trigger = next.trigger.clone();
                }
                "spentBy" => {
                    out.spent_by = next.spent_by.clone();
                }
                "duration" => {
                    out.duration = next.duration;
                }
                "refresh" => {
                    out.refresh = next.refresh;
                }
                "triggerHitBenefits" => {
                    out.trigger_hit_benefits = next.trigger_hit_benefits;
                }
                _ => {}
            }
        }
        out
    }
}

fn estimate_of(n: Node<'_>) -> Option<String> {
    let v = n.get("estimate")?;
    if let Some(s) = v.as_str() {
        return if s.is_empty() { None } else { Some(s.clone()) };
    }
    if v.as_bool().unwrap_or(false) { Some(String::new()) } else { None }
}
impl UpWindow {
    pub fn read(raw: &Line, w: Node<'_>, fallback: Option<Node<'_>>) -> UpWindow {
        let own = fallback.unwrap_or(w);
        let first = fallback.is_none();
        let line_from = if present(own, "line") { own } else { w };
        let value_from = if present(own, "valueNamed") { own } else { w };
        let stacks_from = if present(own, "stacks") { own } else { w };
        let mut needs_name = word(own, "requiresNamed");
        if needs_name.is_empty() {
            needs_name = word(w, "requiresNamed");
        }
        let mut line = raw.clone();
        let behind = word(w, "stat") == "Backstab";
        if behind {
            let mut r = line.reach.clone().unwrap_or_else(Reach::none);
            r.backstab = true;
            line.reach = Some(r);
        } else if let Some(x) = object(line_from, "line") {
            line = raw.overlaid(x);
        }
        let mut value_named: Option<(String, String)> = None;
        if let Some(v) = object(value_from, "valueNamed") {
            value_named = Some((word(v, "name"), word(v, "stat")));
        }
        let mut estimate = estimate_of(own);
        if !first && estimate.is_none() {
            estimate = Some(String::new());
        }
        let mut next: Vec<UpWindow> = Vec::new();
        if first && let Some(x) = object(w, "fallback") {
            next.push(UpWindow::read(raw, w, Some(x)));
        }
        UpWindow {
            line,
            backstab: behind,
            reach: object(own, "where").map(Where::read),
            stacks: object(stacks_from, "stacks").map(Counting::read),
            value_named,
            needs_name,
            estimate,
            fallback: next,
        }
    }

    pub fn kit(w: Node<'_>) -> UpWindow {
        let blank = Line::read(w, 0);
        let mut line = Line::blank(&blank);
        line.reach = blank.reach.clone();
        UpWindow::read(&line, w, None)
    }
}

impl Line {
    pub fn blank(&self) -> Line {
        let mut out = self.clone();
        out.value = 1.0;
        out.scope = Scope::Own;
        out.trigger = None;
        out.duration = None;
        out
    }
}

#[derive(Clone)]
pub struct UpRead {
    pub line: Line,
    pub on: Option<Vec<bool>>,
    pub count: Option<Counting>,
    pub unread: String,
    pub estimate: Option<String>,
}

#[derive(Clone)]
pub struct Whereabouts {
    pub on: Vec<bool>,
    pub unread: String,
    pub estimate: bool,
}

#[derive(Clone)]
pub struct Set2 {
    pub on: Vec<bool>,
    pub estimate: bool,
}

#[derive(Clone)]
pub struct Tail {
    pub holder: usize,
    pub from: f64,
    pub to: f64,
}

impl Analysis {
    pub fn by(&self, i: usize, who: usize) -> bool {
        self.cast.same(self.info[i].who, who)
    }

    pub fn matching(&self, names: &[String]) -> Vec<bool> {
        self.sources.names.iter().map(|n| names.contains(&n.root)).collect::<Vec<_>>()
    }

    pub fn terms(&self, i: usize, column: usize) -> Vec<(Logged, usize)> {
        let mut out: Vec<(Logged, usize)> = Vec::new();
        if column == 0 || column == 1 {
            for t in &self.sources.lists[self.sources.own[i]] {
                out.push((*t, 1));
            }
        }
        if column == 0 || column == 2 {
            for t in &self.sources.hit[i] {
                out.push((*t, 2));
            }
        }
        if column == 0 || column == 3 {
            for t in &self.sources.lists[self.sources.target[i]] {
                out.push((*t, 3));
            }
        }
        out
    }

    pub fn is_from(&self, name: usize, who: usize) -> bool {
        if let Some(c) = self.sources.names[name].caster { self.cast.same(c, who) } else { true }
    }

    pub fn count_named(&self, i: usize, t: &NamedTerm, fits: &[bool], who: usize) -> f64 {
        let mut n: f64 = 0.0;
        for x in self.terms(i, t.column) {
            let (term, _) = x;
            if !fits[term.name] {
                continue;
            }
            if let Some(c) = self.sources.names[term.name].caster
                && self.cast.names[c] != "default modifier"
                && !self.cast.same(c, who)
            {
                continue;
            }
            if !t.stat.is_empty() && self.sources.stats[term.stat].text != t.stat {
                continue;
            }
            if let Some(v) = t.value
                && abs(term.value - v) > 0.001
            {
                continue;
            }
            n += 1.0;
        }
        n
    }
}

impl Lab {
    pub fn reads_names(&self) -> bool {
        self.cols.names || self.cols.target_names
    }

    fn near_starts(&self, at: &[f64], len: f64) -> Vec<bool> {
        self.a.report.rows.iter().map(|h| h.ours && at.iter().any(|&s| h.ms() >= s - 0.000001 && h.ms() <= s + len + 0.000001)).collect::<Vec<_>>()
    }

    fn starts_of(&self, who: usize, sources: &[StartSource]) -> Option<Vec<f64>> {
        let e = &self.a.team.events;
        for src in sources {
            if !src.skills.is_empty() {
                let mut at: Vec<f64> = Vec::new();
                if let Some(list) = &e.started {
                    for r in list {
                        if self.a.cast.same(r.who, who) && src.skills.iter().any(|it| it == &r.skill) {
                            at.push(r.t);
                        }
                    }
                }
                if !at.is_empty() {
                    return Some(at);
                }
            } else if let Some(spans) = &e.spans {
                let mut out: Vec<f64> = Vec::new();
                let mut seen = false;
                for sp in &src.spans {
                    let mut rows = (0..spans.len())
                        .filter(|&s| {
                            spans[s].stat.is_empty()
                                && bare_name(&spans[s].buff) == sp.buff
                                && self.a.cast.same(spans[s].holder, who)
                                && self.a.cast_by(&spans[s], who, false)
                        })
                        .collect::<Vec<_>>();
                    rows.sort_by(|&x, &y| up(spans[x].start, spans[y].start));
                    seen = seen || !rows.is_empty();
                    let mut group = f64::NEG_INFINITY;
                    for &s in &rows {
                        if let Some(g) = sp.group {
                            if spans[s].start - group <= g * 1000.0 {
                                continue;
                            }
                            group = spans[s].start;
                        }
                        let t = if sp.at_end { spans[s].end } else { spans[s].start };
                        if t.is_finite() {
                            out.push(t);
                        }
                    }
                }
                if seen {
                    out.sort_by(|&x, &y| up(x, y));
                    return Some(out);
                }
            }
        }
        None
    }
}

impl Analysis {
    fn cast_by(&self, s: &BuffSpan, who: usize, strict: bool) -> bool {
        let b = &self.team.events.buffs[s.n];
        if let Some(c) = b.caster { self.cast.same(c, who) } else { !strict }
    }
}

impl Lab {
    pub fn window_set(&self, who: usize, win: &Win) -> Option<Set2> {
        let a = &self.a;
        let rows = a.report.rows.as_slice();
        let e = &a.team.events;
        if let Some(sec) = win.hp_gain {
            let Some(gains) = &e.hp_gains else {
                return None;
            };
            return Some(Set2 {
                on: self.near_starts(&gains.iter().filter(|&g| a.cast.same(g.who, who)).map(|g| g.t).collect::<Vec<_>>(), sec * 1000.0),
                estimate: false,
            });
        }
        if !win.starts.is_empty() {
            let at = self.starts_of(who, &win.starts)?;
            return Some(Set2 { on: self.near_starts(&at, win.seconds * 1000.0), estimate: false });
        }
        if !win.any_of.is_empty() {
            for k in 0..win.any_of.len() {
                if let Some(s) = self.window_set(who, &win.any_of[k]) {
                    return Some(Set2 { on: s.on.clone(), estimate: s.estimate || k > 0 });
                }
            }
            return None;
        }
        let squad = a.actors.iter().map(|m| m.who).collect::<Vec<_>>();
        if !win.spans.is_empty() {
            let Some(spans) = &e.spans else {
                return None;
            };
            let mut held: Vec<Span> = Vec::new();
            for s in spans {
                if !s.stat.is_empty() || bare_name(&s.buff) != win.spans {
                    continue;
                }
                let ours = squad.iter().any(|&m| a.cast.same(m, s.holder));
                let ok = if win.on_enemy {
                    !ours && a.cast_by(s, who, true)
                } else if win.any_squad {
                    ours && a.cast_by(s, who, true)
                } else {
                    a.cast.same(s.holder, who)
                };
                if ok {
                    held.push(Span { s: s.start - 0.000001, e: s.end + win.tail * 1000.0 + 0.000001 });
                }
            }
            return Some(Set2 { on: rows.iter().map(|h| h.ours && held.iter().any(|s| h.ms() >= s.s && h.ms() <= s.e)).collect::<Vec<_>>(), estimate: false });
        }
        if let Some(x) = &win.after {
            let Some(spans) = &e.spans else {
                return None;
            };
            let held = spans
                .iter()
                .filter(|&s| s.stat.is_empty() && bare_name(&s.buff) == x.0 && a.cast_by(s, who, true) && squad.iter().any(|&m| a.cast.same(m, s.holder)))
                .cloned()
                .collect::<Vec<_>>();
            let mut tails: Vec<Tail> = Vec::new();
            for s in &held {
                if s.end == f64::INFINITY {
                    continue;
                }
                let mut to = s.end + x.1 * 1000.0;
                for o in &held {
                    if a.cast.same(o.holder, s.holder) && o.start > s.end {
                        to = to.min(o.start);
                    }
                }
                tails.push(Tail { holder: s.holder, from: s.end, to });
            }
            return Some(Set2 {
                on: (0..rows.len())
                    .map(|i| {
                        rows[i].ours
                            && !rows[i].is_anomaly
                            && tails.iter().any(|t| a.by(i, t.holder) && rows[i].ms() > t.from + 0.000001 && rows[i].ms() <= t.to + 0.000001)
                    })
                    .collect::<Vec<_>>(),
                estimate: false,
            });
        }
        if let Some(x) = &win.hit_spans {
            let mut at = self
                .dealt
                .iter()
                .copied()
                .filter(|&i| !rows[i].is_anomaly && a.by(i, who) && x.skill_ids.contains(&a.keys[i].any_skill))
                .map(|i| rows[i].ms())
                .collect::<Vec<_>>();
            at.sort_by(|&p, &q| up(p, q));
            let mut held: Vec<Span> = Vec::new();
            for &t in &at {
                let k = held.len();
                if k > 0 && t - held[k - 1].e < x.gap * 1000.0 {
                    held[k - 1].e = t;
                } else {
                    held.push(Span { s: t, e: t });
                }
            }
            return Some(Set2 {
                on: rows
                    .iter()
                    .map(|h| h.ours && held.iter().any(|s| h.ms() >= s.s - 0.000001 && h.ms() <= s.e + x.tail * 1000.0 + 0.000001))
                    .collect::<Vec<_>>(),
                estimate: false,
            });
        }
        Some(Set2 { on: self.stun_window(who, win)?, estimate: false })
    }
}

#[derive(Clone)]
pub struct Opened {
    pub open: bool,
    pub until: f64,
    pub stunned: bool,
}

impl Hit {
    pub fn has_debuff(&self, name: &str) -> bool {
        for p in self.enemy_debuffs.split(";") {
            if p.trim() == name {
                return true;
            }
        }
        false
    }
}

impl Lab {
    pub fn stun_window(&self, who: usize, win: &Win) -> Option<Vec<bool>> {
        let a = &self.a;
        let rows = a.report.rows.as_slice();
        if !win.debuff.is_empty() {
            if !rows.iter().any(|h| h.ours && !h.enemy_debuffs.is_empty()) {
                return None;
            }
            return Some(rows.iter().map(|h| h.ours && h.has_debuff(&win.debuff)).collect::<Vec<_>>());
        }
        if !win.by_use {
            return None;
        }
        let mut order = self.dealt.clone();
        order.sort_by(|&x, &y| up(rows[x].time_sec, rows[y].time_sec));
        let mut out: Vec<bool> = vec![false; rows.len()];
        let mut at = Map::<String, usize>::default();
        let mut targets: Vec<Opened> = Vec::new();
        for &i in &order {
            let h = &rows[i];
            let k = slot(&mut at, h.target.clone());
            if k == targets.len() {
                targets.push(Opened { open: false, until: 0.0, stunned: false });
            }
            let mut s = targets[k].clone();
            if win.until_stun_end && s.stunned && !h.during_stun {
                s.open = false;
            }
            s.stunned = h.during_stun;
            let opens = a.by(i, who)
                && (if !win.client_names.is_empty() {
                    win.client_names.iter().any(|c| h.client_name.starts_with(c))
                } else if !win.skill_ids.is_empty() {
                    win.skill_ids.contains(&a.keys[i].any_skill)
                } else {
                    !win.tags.iter().any(|t| !has_tag(&h.tags, t))
                });
            if opens {
                s.open = true;
                s.until = if win.seconds > 0.0 { h.time_sec + win.seconds } else { f64::INFINITY };
            }
            out[i] = s.open && h.time_sec <= s.until + 0.000000001;
            targets[k] = s;
        }
        Some(out)
    }
}

impl Whereabouts {
    pub fn no(why: &str) -> Whereabouts {
        Whereabouts { on: Vec::new(), unread: why.to_string(), estimate: false }
    }

    pub fn keep(&mut self, on: &[bool]) {
        for i in 0..self.on.len() {
            self.on[i] = self.on[i] && on[i];
        }
    }
}

impl Lab {
    fn whereabouts(&self, who: usize, w: &Where) -> Whereabouts {
        let a = &self.a;
        let rows = a.report.rows.as_slice();
        if !w.any_of.is_empty() {
            let mut out = Whereabouts { on: vec![false; rows.len()], unread: String::new(), estimate: false };
            for x in &w.any_of {
                let p = self.whereabouts(who, x);
                if !p.unread.is_empty() {
                    return p;
                }
                out.estimate = out.estimate || p.estimate;
                for i in 0..rows.len() {
                    out.on[i] = out.on[i] || p.on[i];
                }
            }
            return out;
        }
        let mut out = Whereabouts { on: rows.iter().map(|h| h.ours).collect::<Vec<_>>(), unread: String::new(), estimate: false };
        if let Some(t) = &w.named {
            if !self.reads_names() {
                return Whereabouts::no("this log names no buff sources, so its window is not read: not priced");
            }
            let fits = a.matching(&t.names);
            out.keep(&(0..rows.len()).map(|i| a.count_named(i, t, &fits, who) > 0.0).collect::<Vec<_>>());
        }
        if let Some(t) = &w.not_named {
            if !self.reads_names() {
                return Whereabouts::no("this log names no buff sources, so where it is already on is not read: not priced");
            }
            let fits = a.matching(&t.names);
            out.keep(&(0..rows.len()).map(|i| a.count_named(i, t, &fits, who) == 0.0).collect::<Vec<_>>());
        }
        if let Some(list) = &w.skill_ids {
            out.keep(&(0..rows.len()).map(|i| !rows[i].is_anomaly && list.contains(&a.keys[i].any_skill)).collect::<Vec<_>>());
        }
        if let Some(list) = &w.not_skill_ids {
            out.keep(&(0..rows.len()).map(|i| !rows[i].is_anomaly && !list.contains(&a.keys[i].any_skill)).collect::<Vec<_>>());
        }
        if !w.client_names.is_empty() {
            out.keep(&rows.iter().map(|h| w.client_names.iter().any(|c| h.client_name.starts_with(c))).collect::<Vec<_>>());
        }
        if !w.tags.is_empty() {
            out.keep(&rows.iter().map(|h| w.tags.iter().any(|t| has_tag(&h.tags, t))).collect::<Vec<_>>());
        }
        for turn in [true, false] {
            let win = if turn { w.window.clone() } else { w.not_window.clone() };
            let Some(x) = &win else {
                continue;
            };
            let Some(s) = self.window_set(who, x) else {
                return Whereabouts::no(&format!(
                    "its window is not readable from this log ({}): not priced",
                    if x.what.is_empty() { "no buff spans" } else { x.what.as_str() }
                ));
            };
            if turn {
                out.estimate = s.estimate;
            }
            out.keep(&s.on.iter().copied().map(|v| v == turn).collect::<Vec<_>>());
        }
        out
    }
}

#[derive(Clone)]
pub struct Counted {
    pub stacks: Vec<f64>,
    pub unread: String,
    pub estimate: String,
}

#[derive(Clone)]
pub struct EnergyUse {
    pub id: usize,
    pub items: Vec<usize>,
    pub first: f64,
    pub last: f64,
    pub n: f64,
}

impl Lab {
    fn resets_of(&self, who: usize, on: &[String], keep: &[String]) -> (Vec<f64>, String) {
        let Some(taken) = &self.a.team.events.hits_taken else {
            return (Vec::new(), "this log has no hits-taken table, so a reset by a hit reaction is not read".to_string());
        };
        let mut at: Vec<f64> = Vec::new();
        let mut unsure: Vec<(String, usize)> = Vec::new();
        for x in taken {
            if !self.a.cast.same(x.target, who) {
                continue;
            }
            let said = x.reaction.as_deref().unwrap_or("");
            let cut = said.find(":").unwrap_or(said.len());
            let game = if cut < said.len() { said[cut + 1..said.len()].trim().to_string() } else { said.to_string() };
            if keep.iter().any(|k| game.starts_with(k)) {
                continue;
            }
            if !on.iter().any(|k| game.starts_with(k)) {
                let key = if said.is_empty() { "no reaction logged".to_string() } else { said.to_string() };
                let k = unsure.iter().position(|u| u.0 == key).unwrap_or(unsure.len());
                if k == unsure.len() {
                    unsure.push((key, 1));
                } else {
                    unsure[k].1 += 1;
                }
            }
            at.push(x.t);
        }
        if unsure.is_empty() {
            return (at, String::new());
        }
        let list = unsure.iter().map(|u| format!("{} x {}", u.1, u.0)).collect::<Vec<_>>().join(", ");
        (at, format!("hits taken whose reaction does not settle a reset ({list}) are counted as resets"))
    }

    pub fn count_stacks(&self, who: usize, c: &Counting, hits: &[usize], on: &[bool]) -> Counted {
        let a = &self.a;
        let rows = a.report.rows.as_slice();
        let mut out = Counted { stacks: vec![0.0; hits.len()], unread: String::new(), estimate: String::new() };
        match c {
            Counting::Hits(per, dodge, most, reset) => {
                let mut dodges: Option<Vec<f64>> = None;
                if let Some(f) = &a.team.field
                    && f.dodges_logged
                {
                    dodges = Some(Vec::new());
                    if let Some(n) = a.actor_of(who) {
                        dodges = Some(f.agents[n].dodges.clone());
                    }
                }
                let mut own = (0..hits.len()).filter(|&k| !rows[hits[k]].is_anomaly && a.by(hits[k], who)).collect::<Vec<_>>();
                own.sort_by(|&x, &y| up(rows[hits[x]].time_sec, rows[hits[y]].time_sec));
                let mut at: Vec<f64> = Vec::new();
                let mut why: Vec<String> = Vec::new();
                if *dodge != 0.0 && dodges.is_none() {
                    why.push("his Perfect Dodges are not read (no buff spans)".to_string());
                }
                if let Some(x) = reset {
                    let (when, said) = self.resets_of(who, &x.0, &x.1);
                    at = when;
                    if !said.is_empty() {
                        why.push(said.clone());
                    }
                }
                out.estimate = why.join("; ");
                at.sort_by(|&x, &y| up(x, y));
                let list = dodges.as_deref().unwrap_or(&[]);
                let mut ri = 0;
                let mut r = f64::NEG_INFINITY;
                let mut base = 0;
                for k in 0..own.len() {
                    let t = rows[hits[own[k]]].ms();
                    while ri < at.len() && at[ri] < t {
                        r = at[ri];
                        ri += 1;
                        base = k;
                    }
                    let mut count = (k - base) as f64;
                    for &d in list {
                        if d < t && d > r {
                            count += *dodge;
                        }
                    }
                    if on[hits[own[k]]] {
                        out.stacks[own[k]] = (*most).min((count / *per).floor());
                    }
                }
            }
            Counting::PerSkill(list, n, otherwise) => {
                for k in 0..hits.len() {
                    let i = hits[k];
                    if on[i] {
                        out.stacks[k] = if !rows[i].is_anomaly && a.by(i, who) && list.contains(&a.keys[i].any_skill) { *n } else { *otherwise };
                    }
                }
            }
            Counting::HpLost(most) => {
                let Some(all) = &a.team.events.hp_losses else {
                    out.unread = "this log has no HP table (hpEvents), so the HP he lost is not read: not priced".to_string();
                    return out;
                };
                let losses = all.iter().filter(|&x| a.cast.same(x.who, who)).copied().collect::<Vec<_>>();
                for k in 0..hits.len() {
                    let i = hits[k];
                    if !on[i] || !a.by(i, who) {
                        continue;
                    }
                    let mut lost: f64 = 0.0;
                    for x in &losses {
                        if x.t < rows[i].ms() {
                            lost += x.share;
                        }
                    }
                    out.stacks[k] = (*most).min(lost);
                }
            }
            Counting::SincePrevious(category, seconds, per, most) => {
                let mut own =
                    (0..hits.len()).filter(|&k| rows[hits[k]].is_anomaly && a.by(hits[k], who) && rows[hits[k]].category == *category).collect::<Vec<_>>();
                own.sort_by(|&x, &y| up(rows[hits[x]].time_sec, rows[hits[y]].time_sec));
                let mut last: Option<f64> = None;
                for &k in &own {
                    let t = rows[hits[k]].ms();
                    if let Some(p) = last
                        && on[hits[k]]
                    {
                        out.stacks[k] = (*most).min(((*seconds * 1000.0 - (t - p)) / (*per * 1000.0)).max(0.0));
                    }
                    last = Some(t);
                }
            }
            Counting::Named(t) => {
                let fits = a.matching(&t.names);
                for k in 0..hits.len() {
                    if on[hits[k]] {
                        out.stacks[k] = t.base + t.cap.min(a.count_named(hits[k], t, &fits, who));
                    }
                }
            }
            Counting::Energy(flight, next, initial, per) => {
                let own = a.team.events.energy.iter().filter(|&x| a.cast.same(x.who, who)).copied().collect::<Vec<_>>();
                if own.is_empty() || own.iter().any(|x| x.derived || x.from_costs) {
                    out.unread = "the Energy its EX spent is not in this log (no resource table): not priced".to_string();
                    return out;
                }
                let mut mine = (0..hits.len()).filter(|&k| !rows[hits[k]].is_anomaly && a.by(hits[k], who)).collect::<Vec<_>>();
                mine.sort_by(|&x, &y| up(rows[hits[x]].time_sec, rows[hits[y]].time_sec));
                let mut uses: Vec<EnergyUse> = Vec::new();
                for &k in &mine {
                    let id = a.keys[hits[k]].any_skill;
                    let t = rows[hits[k]].ms();
                    let z = uses.len();
                    if z > 0 && uses[z - 1].id == id {
                        uses[z - 1].items.push(k);
                        uses[z - 1].last = t;
                    } else {
                        uses.push(EnergyUse { id, items: vec![k], first: t, last: t, n: 0.0 });
                    }
                }
                for k in 1..uses.len() {
                    if !next.contains(&uses[k].id) || !flight.contains(&uses[k - 1].id) {
                        continue;
                    }
                    let mut j = k - 1;
                    while j > 0 && flight.contains(&uses[j - 1].id) {
                        j -= 1;
                    }

                    let n: f64 = if j > 0 && next.contains(&uses[j - 1].id) && uses[k].first - uses[j - 1].last < USE_GAP {
                        uses[j - 1].n
                    } else {
                        let mut bound = f64::NEG_INFINITY;
                        for p in 0..j {
                            if next.contains(&uses[p].id) {
                                bound = uses[p].last;
                            }
                        }
                        let mut from = uses[j].first - USE_GAP;
                        for x in &own {
                            if x.single && abs(x.amount - *initial) < 0.000001 && x.t > bound && x.t <= uses[k].first {
                                from = x.t;
                            }
                        }
                        let mut spent: f64 = 0.0;
                        for x in &own {
                            if x.t >= from && x.t <= uses[k].first {
                                spent += x.amount;
                            }
                        }
                        (spent / *per + 0.000000001).floor()
                    };
                    uses[k].n = n;
                    for &x in &uses[k].items {
                        if on[hits[x]] {
                            out.stacks[x] = n;
                        }
                    }
                }
            }
            Counting::Unread => {
                out.unread = "its stacks are not readable from the log: not priced".to_string();
            }
        }
        out
    }

    pub fn read_up(&self, n: usize, w: &UpWindow) -> UpRead {
        let who = self.a.actors[n].who;
        let mut out = UpRead { line: w.line.clone(), on: None, count: None, unread: String::new(), estimate: None };
        if w.backstab {
            return out;
        }
        if let Some(v) = &w.value_named {
            let mut counts: Vec<(f64, usize)> = Vec::new();
            let fits = self.a.matching(&bare_names(&v.0));
            for &i in &self.dealt {
                let Some(x) = self.a.named_amount(i, &fits, &v.1, who) else {
                    continue;
                };
                if x <= 0.0 {
                    continue;
                }
                let r = js_places(x, 10000.0);
                let k = counts.iter().position(|&c| c.0 == r).unwrap_or(counts.len());
                if k == counts.len() {
                    counts.push((r, 1));
                } else {
                    counts[k].1 += 1;
                }
            }
            if counts.is_empty() {
                out.unread = format!("no hit of this log names {}, so its amount is not read: not priced", v.0);
                return out;
            }
            counts.sort_by(|&x, &y| if x.1 != y.1 { down(x.1 as f64, y.1 as f64) } else { down(x.0, y.0) });
            out.line.value = counts[0].0;
        }
        if !w.needs_name.is_empty() {
            let t = NamedTerm { names: vec![bare_name(&w.needs_name)], column: 0, stat: String::new(), value: None, base: 0.0, cap: f64::INFINITY };
            let fits = self.a.matching(&t.names);
            if !self.dealt.iter().any(|&i| self.a.count_named(i, &t, &fits, who) > 0.0) {
                out.unread = format!("no hit of this log names {}, so the window it needs is not read: not priced", w.needs_name);
                return out;
            }
        }
        if w.reach.is_none() && w.stacks.is_none() {
            out.estimate = w.estimate.clone();
            return out;
        }
        let mut at = Whereabouts { on: self.a.report.rows.iter().map(|h| h.ours).collect::<Vec<_>>(), unread: String::new(), estimate: false };
        if let Some(x) = &w.reach {
            at = self.whereabouts(who, x);
        }
        if !at.unread.is_empty() {
            if !w.fallback.is_empty() {
                return self.read_up(n, &w.fallback[0]);
            }
            out.unread = at.unread.clone();
            return out;
        }
        out.line.trigger = None;
        out.line.spent_by = None;
        out.estimate = w.estimate.clone();
        if out.estimate.is_none() && at.estimate {
            out.estimate = Some(String::new());
        }
        if let Some(c) = &w.stacks {
            let probe = self.count_stacks(who, c, &Vec::new(), &at.on);
            if !probe.unread.is_empty() {
                out.unread = probe.unread.clone();
                out.estimate = None;
                return out;
            }
            if !probe.estimate.is_empty() {
                out.estimate = Some(probe.estimate.clone());
            }
            out.count = Some(c.clone());
        }
        out.on = Some(at.on.clone());
        out
    }

    pub fn up_stacks(&self, n: usize, u: &UpRead, hits: &[usize]) -> Option<Vec<f64>> {
        let Some(on) = &u.on else {
            return None;
        };
        if let Some(c) = &u.count {
            return Some(self.count_stacks(self.a.actors[n].who, c, hits, on).stacks);
        }
        Some(hits.iter().copied().map(|i| if on[i] { 1.0 } else { 0.0 }).collect::<Vec<_>>())
    }
}

impl Analysis {
    pub fn named_amount(&self, i: usize, fits: &[bool], stat: &str, who: usize) -> Option<f64> {
        let mut sum: Option<f64> = None;
        for x in self.terms(i, 0) {
            let (t, column) = x;
            if column == 3 || !fits[t.name] || !self.is_from(t.name, who) {
                continue;
            }
            if !stat.is_empty() && self.sources.stats[t.stat].text != stat {
                continue;
            }
            sum = Some(sum.unwrap_or(0.0) + t.value);
        }
        sum
    }
}

#[derive(Clone)]
pub struct KitUp {
    pub on: Vec<bool>,
    pub unread: String,
    pub estimate: Option<String>,
}

impl Lab {
    pub fn kit_up(&self, n: usize, e: &KitEffect) -> Option<KitUp> {
        if e.up.is_empty() || e.bucket.is_none() || bucket_of_stat(&e.output).is_none() {
            return None;
        }
        let me = &self.a.actors[n];
        let u = self.read_up(n, &e.up[0]);
        if !u.unread.is_empty() {
            return Some(KitUp { on: Vec::new(), unread: u.unread.clone(), estimate: None });
        }
        let mut line = u.line.clone();
        line.stat = e.output.clone();
        line.bucket = bucket_of_stat(&e.output);
        line.n = 0;
        let mut stacks: Option<Vec<Option<Vec<f64>>>> = None;
        if let Some(s) = self.up_stacks(n, &u, &me.hits) {
            stacks = Some(vec![Some(s)]);
        }
        let b = self.a.line_buckets(
            &Target { hits: &me.hits, attr: me.element },
            &Effect { name: String::new(), key: String::new(), lines: vec![line.clone()] },
            &Wear { wearer: Wearer { who: me.who, attr: me.element }, class: me.class, stacks, squad: false, stats: None, shift: None },
        );
        let k = line.bucket.unwrap_or(0);
        Some(KitUp { on: b.at.iter().map(|x| x[k] > 0.0).collect::<Vec<_>>(), unread: String::new(), estimate: u.estimate.clone() })
    }
}
