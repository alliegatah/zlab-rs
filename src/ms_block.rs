use crate::*;

#[derive(Clone, Serialize)]
pub struct MsPart {
    pub m: usize,
    pub label: String,
    pub ids: Vec<String>,
}

#[derive(Clone, Serialize)]
pub struct MsMove {
    pub m: usize,
    pub label: String,
    pub short: String,
    pub kind: String,
}

#[derive(Clone, Serialize)]
pub struct MsHitNote {
    pub m: usize,
    pub label: String,
    pub short: Option<String>,
    pub logged: Option<f64>,
    pub priced: bool,
    pub expected_crit: Option<f64>,
}

#[derive(Clone, Copy, Serialize)]
pub struct MsLevels {
    pub from: usize,
    pub to: usize,
    pub read: usize,
    pub assumed: usize,
}

#[derive(Clone, Default, Serialize)]
pub struct MsBlock {
    pub run: usize,
    pub priced: usize,
    pub damage: Vec<MsPart>,
    pub timeline: Vec<MsMove>,
    pub new_hits: Vec<MsHitNote>,
    pub estimate: bool,
    pub unpriced: Vec<MsWhy>,
    pub zero: Vec<MsWhy>,
    pub levels: Option<MsLevels>,
    pub data: bool,
}

#[derive(Clone, Default)]
pub struct MsOwn {
    pub at: Option<Vec<[f64; 23]>>,
    pub ratios: Option<Vec<f64>>,
    pub changes: Vec<HitChange>,
    pub unforced: Vec<bool>,
    pub block: MsBlock,
    pub unread: Vec<Note>,
}

#[derive(Clone)]
pub struct Verdicts {
    pub unread: String,
    pub zero: String,
}

#[derive(Clone)]
pub struct Said {
    pub m: usize,
    pub id: String,
}

impl Mode {
    fn any_scope(self) -> bool {
        self == Mode::SkillSwap || self == Mode::UbmDelta || self == Mode::WindDelta || self == Mode::BurnDuration || self == Mode::StunDmg
    }

    fn is_plain(self) -> bool {
        self == Mode::Line || self == Mode::AnomalyCrit || self == Mode::ForcedCrit || self == Mode::Named
    }
}

impl MsBlock {
    pub fn cannot(&mut self, s: &Said, why: &str) {
        self.unpriced.push(MsWhy { m: s.m, id: s.id.clone(), why: why.to_string() });
    }

    fn nothing(&mut self, s: &Said, why: &str) {
        self.zero.push(MsWhy { m: s.m, id: s.id.clone(), why: why.to_string() });
    }
}

fn first_sentence(s: &str) -> String {
    for i in 0..s.len() {
        if s.as_bytes()[i] == b'.' && i + 1 < s.len() && s.as_bytes()[i + 1].is_ascii_whitespace() {
            return s[0..i + 1].to_string();
        }
    }
    s.to_string()
}
fn is_nameless_anomaly(s: &str) -> bool {
    let t = s.to_lowercase();
    t.starts_with("anomaly") && t.ends_with("proc") && t.len() >= 11 && t[7..t.len() - 4].trim().is_empty()
}
impl Lab {
    fn line_moves(&self, n: usize, l: &MsLine, only: OnlyLine, from: usize, to: usize) -> (usize, Vec<String>) {
        let mut moved = 0;
        let mut unread: Vec<String> = Vec::new();
        for t in 0..self.a.actors.len() {
            if t != n && !l.mode.any_scope() && !on_scope(&l.line, true) {
                continue;
            }
            let Some(r) = self.mindscape_lines(n, t, from, to, t != n, Some(only)) else {
                continue;
            };
            for u in &r.unread {
                if !unread.iter().any(|it| it == &u.why) {
                    unread.push(u.why.clone());
                }
            }
            if !r.any {
                continue;
            }
            for x in &r.at {
                let mut hit = false;
                for &v in x {
                    hit = hit || abs(v) > 0.000000000001;
                }
                if hit {
                    moved += 1;
                }
            }
        }
        (moved, unread)
    }
}

fn verdict_cannot(dir: &str, why: &str) -> Verdicts {
    Verdicts { unread: format!("{dir}: {why}"), zero: String::new() }
}
fn verdict_none(why: &str) -> Verdicts {
    Verdicts { unread: String::new(), zero: why.to_string() }
}
impl Lab {
    fn zero_why(&self, n: usize, l: &MsLine, down: bool, unread: &[String]) -> Verdicts {
        let dir = if down { "going down" } else { "going up" };
        let rows = self.a.report.rows.as_slice();
        let dealt = self.dealt.as_slice();
        for w in unread {
            if !w.contains("not priced") && !w.contains("not taken off") && !w.contains("not read") {
                continue;
            }
            if w.ends_with("an estimate") || w.ends_with("an estimate)") {
                continue;
            }
            return if w.starts_with("going") || w.starts_with("not priced going") {
                Verdicts { unread: w.clone(), zero: String::new() }
            } else {
                verdict_cannot(dir, w)
            };
        }
        if l.mode == Mode::WindDelta {
            if !self.cols.windswept {
                return verdict_cannot(dir, "this log has no windswept_taken_multiplier, so which hits Windswept raises is not read: not priced");
            }
            if !dealt.iter().any(|&i| rows[i].takes_windswept()) {
                return verdict_none("no hit of this log is one that Windswept raises (its windswept_taken_multiplier is 1 on every hit)");
            }
            return verdict_none("no affected hit includes the M1 Windswept bonus");
        }
        if !dealt.is_empty() && !dealt.iter().any(|&i| !rows[i].tags.is_empty()) {
            return verdict_cannot(dir, "this log has no attack tags, so which skill or Anomaly a hit is is not read: not priced");
        }
        if l.anomaly
            || !l.a.hits.anomaly.is_empty()
            || l.mode == Mode::BurnDuration
            || l.mode == Mode::AbloomRatio
            || l.mode == Mode::DisorderRatio
            || l.mode == Mode::UbmDelta
        {
            let unnamed = dealt.iter().copied().filter(|&i| rows[i].is_anomaly && is_nameless_anomaly(&rows[i].category)).collect::<Vec<_>>().len();
            if unnamed > 0 {
                return verdict_cannot(dir, &format!("{unnamed} Anomaly rows of this log do not say which Anomaly they are: not priced"));
            }
        }
        if l.mode == Mode::UbmDelta {
            if !dealt.iter().any(|&i| rows[i].is_anomaly && rows[i].unnamed_bonus_mult.unwrap_or(0.0) > 0.0) {
                return verdict_cannot(dir, "this log has no unnamed_bonus_multiplier on its Anomaly rows, so which are Refringed is not read: not priced");
            }
            if let Some(r) = &self.a.team.refringes
                && !r.from_factors
            {
                return verdict_cannot(
                    dir,
                    "this log's unnamed_bonus_multiplier is 1 on every Anomaly row though her Voidflares show Refringes, so which are Refringed is not read: not priced",
                );
            }
        }
        if l.mode == Mode::WindowChange {
            return verdict_none("its changed window holds the same hits on this log (no hit enters or leaves it)");
        }
        if l.mode.is_plain() && (down || l.up.is_empty()) {
            if down && l.mode == Mode::Named {
                return verdict_cannot(dir, "no hit of this log names it: not taken off");
            }
            if let Some(t) = &l.shaped.trigger {
                let me = &self.a.actors[n];
                let f = self.a.fired(t, Wearer { who: me.who, attr: me.element });
                if !f.unread.is_empty() {
                    return verdict_cannot(
                        dir,
                        &(if down {
                            format!("this log does not name it and its trigger is not readable from the log ({}): not taken off", f.unread)
                        } else {
                            format!("its trigger is not readable from the log ({}): not priced", f.unread)
                        }),
                    );
                }
                if f.events.is_empty() && t.on == "swapIn" && self.a.team.events.switch_ins.is_empty() {
                    return verdict_cannot(
                        dir,
                        &format!(
                            "this log has no switch-ins, and none of hers is found in the on-field moves: not {}",
                            if down { "taken off" } else { "priced" }
                        ),
                    );
                }
                if f.events.is_empty() {
                    return verdict_none(&format!(
                        "its trigger never fires on this log ({})",
                        if !t.what.is_empty() {
                            t.what.as_str()
                        } else if !t.on.is_empty() {
                            t.on.as_str()
                        } else {
                            "trigger"
                        }
                    ));
                }
            }
        }
        let which = if l.reach.is_empty() { String::new() } else { format!(" ({})", l.reach) };
        if !down && !l.up.is_empty() {
            return verdict_none(&format!("the window it reads from the log holds none of the hits it reaches{which}"));
        }
        verdict_none(&format!("none of this log's hits is one it reaches{which}"))
    }
}

impl MsLine {
    pub fn named_id(&self, k: usize, li: usize) -> String {
        if self.id.is_empty() { format!("M{k}.{}", li + 1) } else { self.id.clone() }
    }
}

impl Lab {
    fn line_guard(&self, n: usize, level: &MsLevel, k: usize, from: usize, to: usize, ids: &mut Vec<String>, block: &mut MsBlock) {
        let down = to < from;
        for li in 0..level.lines.len() {
            let l = &level.lines[li];
            let s = Said { m: k, id: l.named_id(k, li) };
            if block.unpriced.iter().any(|u| u.m == k && u.id == s.id)
                || l.mode == Mode::None
                || l.mode == Mode::Level
                || l.mode == Mode::Kit
                || l.mode == Mode::EmberScar
            {
                continue;
            }
            if l.mode == Mode::Held {
                let said = l.kind == "other" && (l.unsupported.is_empty() || starts_word(&l.unsupported, "Timeline"));
                if !level.timeline.iter().any(|t| said || t.kind == l.kind) {
                    block.cannot(
                        &s,
                        &(if l.unsupported.is_empty() {
                            "held as played, and the Mindscape lists no timeline effect of its kind".to_string()
                        } else {
                            first_sentence(&l.unsupported)
                        }),
                    );
                }
                continue;
            }
            let (moved, unread) = self.line_moves(n, l, OnlyLine { level: k, at: li }, from, to);
            if moved > 0 {
                if !ids.iter().any(|it| it == &s.id) {
                    ids.push(s.id.clone());
                }
                continue;
            }
            if let Some(at) = ids.iter().position(|x| *x == s.id) {
                let _ = ids.remove(at);
            }
            let why = self.zero_why(n, l, down, &unread);
            if !why.unread.is_empty() {
                block.cannot(&s, &why.unread);
            } else {
                block.nothing(&s, &why.zero);
            }
        }
    }

    fn anomaly_crit_block(&self, l: &MsLine, s: &Said, block: &mut MsBlock) -> bool {
        let want: Vec<String> = if let Some(r) = &l.line.reach { r.anomaly.clone() } else { Vec::new() };
        let mut hits = 0;
        let mut no_factor = 0;
        let mut no_crit = 0;
        for &i in &self.dealt {
            let h = &self.a.report.rows[i];
            if !h.is_anomaly || !want.iter().any(|it| it == &h.category) {
                continue;
            }
            hits += 1;
            if h.anomaly_crit_mult.unwrap_or(0.0) <= 0.0 {
                no_factor += 1;
            } else if !h.crit {
                no_crit += 1;
            }
        }
        if hits > 0 && no_factor == hits {
            block.cannot(s, &format!("this log has no Anomaly CRIT factor (anomaly_crit_multiplier) on its {no_factor} Anomaly hits"));
            return false;
        }
        if no_factor > 0 {
            block.cannot(s, &format!("no Anomaly CRIT factor on {no_factor} of {hits} Anomaly hits"));
        }
        if no_crit > 0 {
            block.cannot(s, &format!("{no_crit} of {hits} Anomaly hits did not crit (no CRIT DMG in them)"));
        }
        true
    }

    fn plain_block(&self, n: usize, level: &MsLevel, l: &MsLine, s: &Said, down: bool, block: &mut MsBlock) -> bool {
        let me = &self.a.actors[n];
        if !down && !l.up.is_empty() {
            let u = self.read_up(n, &l.up[0]);
            if !u.unread.is_empty() {
                block.cannot(s, &format!("going up: {}", u.unread));
                return false;
            }
            if l.mode == Mode::Named
                && (if let Some(r) = &u.line.reach { r.backstab } else { false })
                && !self.dealt.iter().any(|&i| !self.a.report.rows[i].other_modifiers.is_empty())
            {
                block.cannot(s, "going up: this log has no other_modifiers, so hits from behind are not read");
                return false;
            }
            if u.estimate.is_some() {
                block.estimate = true;
            }
            return true;
        }
        if l.mode == Mode::Named {
            if !down {
                block.cannot(
                    s,
                    &format!("going up: {}", if l.a.up_unpriced.is_empty() { "its window is not readable from the log" } else { l.a.up_unpriced.as_str() }),
                );
                return false;
            }
            if !l.a.down_unpriced.is_empty() {
                block.cannot(s, &format!("going down: {}", l.a.down_unpriced));
                return false;
            }
            if l.a.by_value.is_none() && !self.is_measured(level, l.line.bucket.unwrap_or(BUCKETS), me.who, &Some(self.named_spec(l, None)), None) {
                block.cannot(s, "this log does not name it, and only its logged amount can come off: not taken off");
                return false;
            }
            return true;
        }
        if !down && !l.a.up_unpriced.is_empty() {
            block.cannot(s, &format!("going up: {}", l.a.up_unpriced));
            return false;
        }
        if !down && l.a.up_estimate {
            block.estimate = true;
        }
        if l.mode == Mode::AnomalyCrit && !self.anomaly_crit_block(l, s, block) {
            return false;
        }
        let bucket = if l.mode == Mode::AnomalyCrit { ANOM_CRIT_DMG } else { l.line.bucket.unwrap_or(BUCKETS) };
        if !down || self.is_measured(level, bucket, me.who, &None, None) {
            return true;
        }
        if l.a.measure_only {
            block.cannot(s, "this log does not name it, and only its logged amount can come off: not taken off");
            return false;
        }
        let windowed = !l.up.is_empty() && self.cannot_name(level, bucket, None) && self.read_up(n, &l.up[0]).unread.is_empty();
        if !windowed && let Some(t) = &l.shaped.trigger {
            let f = self.a.fired(t, Wearer { who: me.who, attr: me.element });
            if !f.unread.is_empty() {
                block.cannot(s, &format!("this log does not name it and its trigger is not readable from the log ({}): not taken off", f.unread));
                return false;
            }
        }
        block.estimate = true;
        true
    }

    fn kit_block(&self, n: usize, l: &MsLine, s: &Said, to: usize, block: &mut MsBlock) -> bool {
        let me = &self.a.actors[n];
        let have: Vec<String> = if let Some(k) = self.r.kits.get(&me.id) { k.effects.iter().map(|e| e.id.clone()).collect::<Vec<_>>() } else { Vec::new() };
        if l.a.kits.is_empty() || l.a.kits.iter().any(|id| !have.iter().any(|it| it == id)) {
            block.cannot(s, &format!("its kit effects ({}) are not in the registry", l.a.kits.join(", ")));
            return false;
        }
        let mut zero = false;
        let mut estimate = false;
        for p in self.a.kit_pairs(&self.r, n, &Some(Choice { mindscape: Some(to), ..Default::default() })) {
            let e = &p.e;
            if !l.a.kits.iter().any(|it| it == &e.id) || e.always {
                continue;
            }
            let own = e.scope == KitScope::Own;
            if p.old.is_none() && (own || (self.cols.names && !e.logs.is_empty())) {
                let up: Option<KitUp> = if own { self.kit_up(n, e) } else { None };
                let Some(u) = &up else {
                    block.cannot(s, &format!("going up: its kit effect ({}) is not in the run, and the log does not show its window: not priced", e.label));
                    return false;
                };
                if !u.unread.is_empty() {
                    block.cannot(s, &format!("going up: {}", u.unread));
                    return false;
                }
                if !u.on.contains(&true) {
                    zero = true;
                }
                if u.estimate.is_some() {
                    estimate = true;
                }
                continue;
            }
            if p.new.is_none()
                && own
                && self.cols.names
                && let Some(old) = &p.old
            {
                let log = self.a.kit_log(old, me.who);
                if !self.dealt.iter().any(|&i| self.a.logged_kit(&log, i).is_some()) {
                    block.cannot(s, &format!("going down: its kit effect ({}) is not named in this log: not taken off", e.label));
                    return false;
                }
            }
        }
        if zero {
            block.nothing(s, "the window it reads from the log holds none of the hits it reaches");
            return false;
        }
        if estimate {
            block.estimate = true;
        }
        true
    }

    fn targets_of(&self, n: usize, own: bool, mates: bool) -> Vec<usize> {
        (0..self.a.actors.len()).filter(|&t| if t == n { own } else { mates }).collect::<Vec<_>>()
    }

    fn scaled_block(&self, n: usize, rec: &Mindscapes, l: &MsLine, s: &Said, from: usize, to: usize, block: &mut MsBlock) -> bool {
        let going_up = to > from;
        let all = self.targets_of(n, true, true);
        let any = l.mode == Mode::UbmDelta || l.mode == Mode::WindDelta;
        let near = self.targets_of(n, any || on_scope(&l.line, false), any || on_scope(&l.line, true));
        match l.mode {
            Mode::BurnDuration => {
                let r = Scales::join(&all.iter().copied().map(|t| self.burn_scales(n, t, l, going_up)).collect::<Vec<_>>());
                if r.no_mv > 0 {
                    block.cannot(s, &format!("{} Vortex hits of this Burn log no MV (base_damage / atk)", r.no_mv));
                }
                if r.disorders > 0 {
                    block.cannot(s, &format!("{} Disorders of this Burn read its remaining time too: not priced", r.disorders));
                }
                if !r.refused.is_empty() {
                    block.cannot(s, &format!("going down: {}", r.refused));
                }
                if r.up_burns > 0 {
                    block.cannot(
                        s,
                        &format!("going up: the Disorders of this Agent's {} Burns are not priced for the extra {} s of Burn", r.up_burns, plain(l.a.seconds)),
                    );
                }
                r.priced > 0
            }
            Mode::SkillSwap => {
                let r = self.swap_scales(n, n, l, going_up);
                if r.estimated > 0 {
                    block.estimate = true;
                }
                r.priced > 0
            }
            Mode::AddedBase => {
                if going_up && !l.a.up_unpriced.is_empty() {
                    block.cannot(s, &format!("going up: {}", l.a.up_unpriced));
                    return false;
                }
                let mut r: Scales;
                if l.a.armed.is_some() {
                    r = Scales::join(&all.iter().copied().filter(|&t| t != n).map(|t| self.added_scales(n, t, l, going_up, &None)).collect::<Vec<_>>());
                    r.unplaced = 0;
                } else {
                    let lv = self.level_ratios(rec, &self.a.actors[n].hits, from, to);
                    r = self.added_scales(n, n, l, going_up, &lv.as_ref().map(|x| x.ratios.clone()));
                }
                if r.estimated > 0 || (!r.guessed.is_empty() && r.priced > 0) {
                    block.estimate = true;
                }
                for u in r.added_notes("", false) {
                    block.cannot(s, &u.why);
                }
                r.priced > 0
            }
            Mode::WindowChange => {
                let list = near.iter().copied().map(|t| self.window_scales(n, t, l, going_up)).collect::<Vec<_>>();
                if list.iter().any(|x| x.no_spans) {
                    block.cannot(s, "this log has no buff spans: when the buff was applied is not read");
                    return false;
                }
                let r = Scales::join(&list);
                if r.read {
                    block.estimate = true;
                }
                if r.no_amount > 0 {
                    block.cannot(s, &format!("{} hits inside the longer window whose attacker never logs it: amount not read", r.no_amount));
                }
                r.read
            }
            Mode::ValueLine => {
                let who = self.a.actors[n].who;
                let fits = self.a.matching(&bare_names(&l.a.name));
                if !going_up && (self.cols.names || self.a.actors[n].hits.iter().any(|&i| self.a.named_amount(i, &fits, &l.a.stat, who).is_some())) {
                    return true;
                }
                if self.start_value(n, l).is_none() {
                    block.cannot(s, "this log has no starting stats for the holder: its value is not read");
                    return false;
                }
                block.estimate = true;
                true
            }
            Mode::ScaleTerm | Mode::DamageFactor | Mode::UbmDelta | Mode::WindDelta | Mode::SheerLevel => {
                let level = if let Some(x) = &rec.skill { x.at[from] } else { 0 };
                let mut list: Vec<Scales> = Vec::new();
                for &t in &near {
                    let mut books: Vec<TermBook> = Vec::new();
                    list.push(match l.mode {
                        Mode::ScaleTerm => self.term_scales(n, t, l, going_up, &mut books, &None),
                        Mode::DamageFactor => self.factor_scales(n, t, l, going_up),
                        Mode::UbmDelta => self.ubm_scales(t, l, going_up),
                        Mode::WindDelta => self.wind_scales(n, t, l, going_up),
                        _ => self.sheer_scales(n, t, l, going_up, level),
                    });
                }
                let r = Scales::join(&list);
                if r.priced == 0 {
                    if l.mode == Mode::SheerLevel && level == 0 {
                        block.cannot(s, "no skill level for the run's Mindscape: not priced");
                    } else if l.mode == Mode::ScaleTerm || l.mode == Mode::SheerLevel {
                        block.cannot(
                            s,
                            &(if self.reads_names() {
                                format!("no hit names {} ({}): nothing to scale", l.a.name, self.a.cast.names[self.a.actors[n].who])
                            } else {
                                "this log names no buff sources: not priced".to_string()
                            }),
                        );
                    }
                }
                if r.no_base > 0 {
                    block.cannot(s, &format!("{} hits naming {} log no base_damage", r.no_base, l.a.name));
                }
                if r.odd > 0 {
                    block.cannot(
                        s,
                        &format!(
                            "{} hits log {}",
                            r.odd,
                            if l.mode == Mode::UbmDelta {
                                "an unnamed_bonus_multiplier too low to take it off".to_string()
                            } else if l.mode == Mode::WindDelta {
                                "a windswept_taken_multiplier too low to take it off".to_string()
                            } else {
                                format!("{} at neither logged value", l.a.name)
                            }
                        ),
                    );
                }
                if r.cap_unknown > 0 {
                    block.cannot(s, &format!("{} hits log {} at a cap whose HP rises with the level", r.cap_unknown, l.a.name));
                }
                r.priced > 0
            }
            Mode::ForcedCrit => {
                let r = self.uncrit_scales(n, n, l);
                if r.estimated > 0 {
                    block.estimate = true;
                }
                if r.no_crit > 0 {
                    block.cannot(s, &format!("{} crit hits it reached log no CRIT Rate below 100% (or no CRIT DMG): not priced", r.no_crit));
                }
                r.priced > 0
            }
            Mode::AbloomRatio => {
                let r = self.abloom_scales(n, n, l, going_up, s.m, from);
                if r.assumed > 0 && r.priced > 0 {
                    block.estimate = true;
                }
                r.priced > 0
            }
            Mode::DisorderRatio => {
                let r = self.disorder_scales(n, n, l, going_up);
                if r.no_base > 0 {
                    block.cannot(s, &format!("{} Polarity Disorders log no usable base_damage or disorder_ratio", r.no_base));
                }
                r.priced > 0
            }
            Mode::StunDmg => {
                let r = Scales::join(&all.iter().copied().map(|t| self.stun_scales(n, &self.a.actors[t].hits, l, going_up, false)).collect::<Vec<_>>());
                if r.estimated > 0 {
                    block.estimate = true;
                }
                for u in r.stun_notes("", l, false) {
                    block.cannot(s, &u.why);
                }
                r.priced > 0
            }
            Mode::SpaceCap => {
                let r = self.space_scales(n, n, l, going_up);
                if r.priced == 0 && r.verdict > 0 && r.no_open == 0 && r.no_take == 0 {
                    block.nothing(s, "her Verdict hits are not above the lower cap on this log");
                }
                for u in r.space_notes("") {
                    block.cannot(s, &u.why);
                }
                r.priced > 0
            }
            Mode::EmberScar => {
                if self.a.actors[n].hits.iter().any(|&i| self.a.report.rows[i].is_ember_scar()) {
                    return true;
                }
                block.nothing(s, "no Ember Scar release on this log");
                false
            }
            _ => false,
        }
    }

    pub fn mindscape_block(&self, n: usize, from: usize, to: usize) -> MsBlock {
        let mut block = MsBlock {
            run: from,
            priced: to,
            damage: Vec::new(),
            timeline: Vec::new(),
            new_hits: Vec::new(),
            estimate: false,
            unpriced: Vec::new(),
            zero: Vec::new(),
            levels: None,
            data: false,
        };
        let Some(rec) = self.r.mindscapes.get(&self.a.actors[n].id) else {
            return block;
        };
        block.data = true;
        if from == to {
            return block;
        }
        let down = to < from;
        let levels_move = self.level_ratios(rec, &Vec::new(), from, to).is_some();
        for k in rec.between(from, to) {
            let Some(level) = &rec.levels[k] else {
                continue;
            };
            let mut ids: Vec<String> = Vec::new();
            for li in 0..level.lines.len() {
                let l = &level.lines[li];
                let s = Said { m: k, id: l.named_id(k, li) };
                let priced = match l.mode {
                    Mode::Line | Mode::AnomalyCrit | Mode::Named => self.plain_block(n, level, l, &s, down, &mut block),
                    Mode::ForcedCrit => {
                        if down {
                            self.scaled_block(n, rec, l, &s, from, to, &mut block)
                        } else {
                            self.plain_block(n, level, l, &s, down, &mut block)
                        }
                    }
                    Mode::Kit => self.kit_block(n, l, &s, to, &mut block),
                    Mode::Level => levels_move,
                    Mode::Held => false,
                    Mode::None => {
                        block.cannot(
                            &s,
                            &first_sentence(&(if l.unsupported.is_empty() { "not expressible as a gear line".to_string() } else { l.unsupported.clone() })),
                        );
                        false
                    }
                    _ => self.scaled_block(n, rec, l, &s, from, to, &mut block),
                };
                if priced {
                    ids.push(s.id.clone());
                }
            }
            self.line_guard(n, level, k, from, to, &mut ids, &mut block);
            if !ids.is_empty() {
                block.damage.push(MsPart { m: k, label: if level.label.is_empty() { format!("M{k}") } else { level.label.clone() }, ids });
            }
            for t in &level.timeline {
                block.timeline.push(MsMove { m: k, label: t.label.clone(), short: t.short.clone(), kind: t.kind.clone() });
            }
            let tagged: Vec<String> = if down {
                level.log_names.iter().filter(|&x| x.stats.iter().any(|it| it == "attack_tags")).map(|x| x.raw.clone()).collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            for i in 0..level.new_hits.len() {
                let x = &level.new_hits[i];
                let mut logged: Option<f64> = None;
                if i == 0 && !tagged.is_empty() {
                    let mut sum: f64 = 0.0;
                    for &r in &self.dealt {
                        let h = &self.a.report.rows[r];
                        if tagged.iter().any(|t| has_exact_tag(&h.tags, t)) {
                            sum += h.damage;
                        }
                    }
                    logged = Some(sum);
                }
                block.new_hits.push(MsHitNote { m: k, label: x.label.clone(), short: x.short.clone(), logged, priced: false, expected_crit: None });
            }
            if !level.no_damage.is_empty() && level.lines.is_empty() && level.new_hits.is_empty() && level.timeline.is_empty() {
                block.nothing(&Said { m: k, id: format!("M{k}") }, &level.no_damage);
            }
        }
        block
    }

    pub fn mindscape_own(&self, n: usize, to: usize) -> MsOwn {
        let me = &self.a.actors[n];
        let from = me.build.mindscape;
        let name = self.a.cast.names[me.who].as_str();
        let mut out = MsOwn { at: None, ratios: None, changes: Vec::new(), unforced: Vec::new(), block: self.mindscape_block(n, from, to), unread: Vec::new() };
        if from == to {
            return out;
        }
        let Some(rec) = self.r.mindscapes.get(&me.id) else {
            return out;
        };
        let mut own: Vec<f64> = vec![1.0; me.hits.len()];
        let mut dmg: Vec<f64> = vec![0.0; me.hits.len()];
        if let Some(lv) = self.level_ratios(rec, &me.hits, from, to) {
            out.block.levels = Some(MsLevels { from: lv.from, to: lv.to, read: lv.matched, assumed: lv.assumed });
            own = lv.ratios.clone();
            out.ratios = Some(lv.ratios.clone());
        }
        if let Some(r) = self.mindscape_lines(n, n, from, to, false, None) {
            out.unread = r.unread.clone();
            if r.any {
                for i in 0..own.len() {
                    own[i] *= r.at[i][LN_SCALE].exp();
                    dmg[i] = r.at[i][DMG_BONUS];
                }
                out.at = Some(r.at.clone());
                out.unforced = r.unforced.clone();
            }
        }
        let new = self.new_hits(n, from, to, &own, &dmg);
        for i in 0..out.block.new_hits.len() {
            let m = out.block.new_hits[i].m;
            let label = out.block.new_hits[i].label.clone();
            if let Some(k) = new.priced.iter().position(|q| q.m == m && q.label == label) {
                out.block.new_hits[i].priced = true;
                out.block.new_hits[i].expected_crit = new.priced[k].crit_rate;
            }
        }
        for u in &new.unread {
            out.block.unpriced.push(u.clone());
        }
        out.changes = new.at.clone();
        if out.block.estimate {
            out.unread.push(note_of(
                &format!("{name}: M{from} -> M{to}"),
                if to < from {
                    "a Mindscape line this log does not name was replayed off (an estimate)"
                } else {
                    "a Mindscape line was added on a window read from the log, not on its own name (an estimate)"
                },
            ));
        }
        for u in &out.block.unpriced {
            out.unread.push(note_of(&format!("{name}: M{} {}", u.m, u.id), &u.why));
        }
        out
    }
}
