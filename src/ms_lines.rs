use crate::*;

#[derive(Clone)]
pub struct NamedSpec {
    pub names: Vec<String>,
    pub fits: Vec<bool>,
    pub column: usize,
    pub cap: f64,
    pub any_owner: bool,
    pub except: String,
    pub only: Option<(Vec<String>, bool)>,
    pub kept: Option<Vec<bool>>,
}

#[derive(Clone, Copy)]
pub struct OnlyLine {
    pub level: usize,
    pub at: usize,
}

#[derive(Clone)]
pub struct MsBuckets {
    pub any: bool,
    pub at: Vec<[f64; 23]>,
    pub unread: Vec<Note>,
    pub unforced: Vec<bool>,
}

#[derive(Clone)]
pub struct LevelRatios {
    pub ratios: Vec<f64>,
    pub from: usize,
    pub to: usize,
    pub matched: usize,
    pub assumed: usize,
}

#[derive(Clone)]
pub struct TermCount {
    pub key: String,
    pub taken: Vec<f64>,
}

pub fn on_scope(l: &Line, squad: bool) -> bool {
    if squad {
        l.scope == Scope::Squad || l.scope == Scope::Teammates || l.scope == Scope::Enemy || l.scope == Scope::OnField
    } else {
        l.scope != Scope::Teammates
    }
}
pub fn log_bucket(s: &str) -> Option<usize> {
    if s == "BuffCriticalDamageRatioDelta" { Some(ANOM_CRIT_DMG) } else { stat_bucket(s) }
}
fn names_of(a: &MsArgs) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    add_names(&mut out, &a.name);
    add_names(&mut out, &a.also);
    out
}
impl Lab {
    pub fn named_spec(&self, l: &MsLine, who: Option<usize>) -> NamedSpec {
        let names = names_of(&l.a);
        let most = l.line.max_stacks.unwrap_or(0.0);
        let stacks = if l.line.per_stack && most > 0.0 {
            most
        } else if l.a.max_stacks > 0.0 {
            l.a.max_stacks
        } else {
            1.0
        };
        let mut kept: Option<Vec<bool>> = None;
        if let Some(w) = who
            && let Some(win) = &l.a.keep
        {
            kept = self.stun_window(w, win);
        }
        NamedSpec {
            fits: self.a.matching(&names),
            names,
            column: l.a.column,
            cap: if l.a.whole { f64::INFINITY } else { abs(l.line.value) * stacks },
            any_owner: l.a.any_owner,
            except: l.a.except_tag.clone(),
            only: l.a.only.clone(),
            kept,
        }
    }
}

impl NamedSpec {
    fn skips(&self, h: &Hit, i: usize) -> bool {
        if !self.except.is_empty() && h.tags.split("|").collect::<Vec<_>>().iter().any(|&t| t == self.except) {
            return true;
        }
        if let Some(o) = &self.only
            && (h.during_stun != o.1 || !o.0.iter().any(|it| it == &h.client_name))
        {
            return true;
        }
        if let Some(k) = &self.kept { k[i] } else { false }
    }
}

impl MsLevel {
    pub fn names_for(&self, bucket: usize, on_enemy: bool, all: bool, only: Option<usize>) -> Vec<String> {
        let mut own: Vec<String> = Vec::new();
        if !all {
            for li in 0..self.lines.len() {
                let l = &self.lines[li];
                if let Some(o) = only
                    && o != li
                {
                    continue;
                }
                if l.recipe == "namedOnHits" && l.unsupported.is_empty() && l.has_value && l.line.bucket == Some(bucket) {
                    for x in names_of(&l.a) {
                        own.push(x.clone());
                    }
                }
            }
        }
        let mut out: Vec<String> = Vec::new();
        for n in &self.log_names {
            if on_enemy && !n.on_enemy {
                continue;
            }
            if !n.stats.iter().any(|s| log_bucket(s) == Some(bucket)) {
                continue;
            }
            for x in &n.names {
                if !out.iter().any(|it| it == x) && !own.iter().any(|it| it == x) {
                    out.push(x.clone());
                }
            }
        }
        out
    }
}

impl Analysis {
    fn bucket_terms(&self, i: usize, fits: &[bool], bucket: usize, who: usize, column: usize, any_owner: bool) -> Vec<(usize, f64)> {
        let mut out: Vec<(usize, f64)> = Vec::new();
        for x in self.terms(i, column) {
            let (t, col) = x;
            if !fits[t.name] {
                continue;
            }
            let s = &self.sources.stats[t.stat];
            let own = col == 1 && s.shred;
            let b: Option<usize> = if own {
                Some(DEF_PCT)
            } else if s.text == "BuffCriticalDamageRatioDelta" {
                Some(ANOM_CRIT_DMG)
            } else {
                s.bucket
            };
            if b != Some(bucket) || (!any_owner && !self.is_from(t.name, who)) {
                continue;
            }
            if s.lock != Attr::Unset && self.info[i].attr != Attr::Unset && !s.lock.reaches(self.info[i].attr) {
                continue;
            }
            out.push((t.name, if s.flips && !own { -t.value } else { t.value }));
        }
        out
    }
}

impl Lab {
    pub fn is_measured(&self, level: &MsLevel, bucket: usize, who: usize, named: &Option<NamedSpec>, only: Option<usize>) -> bool {
        let names = if let Some(s) = named { s.names.clone() } else { level.names_for(bucket, false, false, only) };
        if names.is_empty() || !self.reads_names() {
            return false;
        }
        let fits = self.a.matching(&names);
        let mut column = 0;
        let mut any_owner = false;
        if let Some(s) = named {
            column = s.column;
            any_owner = s.any_owner;
        }
        let mut seen = Set::<String>::default();
        for &i in &self.dealt {
            for t in self.a.bucket_terms(i, &fits, bucket, who, column, any_owner) {
                let _ = seen.insert(self.a.sources.names[t.0].root.clone());
            }
        }
        if seen.is_empty() {
            return false;
        }
        self.cols.target_names || !level.names_for(bucket, true, named.is_some(), only).iter().any(|n| names.iter().any(|it| it == n) && !seen.contains(n))
    }

    pub fn cannot_name(&self, level: &MsLevel, bucket: usize, only: Option<usize>) -> bool {
        if self.cols.target_names {
            return false;
        }
        if !self.cols.names {
            return true;
        }
        let names = level.names_for(bucket, false, false, only);
        level.names_for(bucket, true, false, only).iter().any(|n| names.iter().any(|it| it == n))
    }

    fn measured_terms(
        &self,
        level: &MsLevel,
        l: &MsLine,
        line: &Line,
        bucket: usize,
        hits: &[usize],
        who: usize,
        taken: &mut Vec<f64>,
        named: &Option<NamedSpec>,
        only: Option<usize>,
    ) -> Vec<f64> {
        let most = line.max_stacks.unwrap_or(0.0);
        let mut cap = if l.a.whole { f64::INFINITY } else { abs(line.value) * (if line.per_stack && most > 0.0 { most } else { 1.0 }) };
        let fits: Vec<bool>;
        let mut column = 0;
        let mut any_owner = false;
        if let Some(s) = named {
            cap = s.cap;
            fits = s.fits.clone();
            column = s.column;
            any_owner = s.any_owner;
        } else {
            fits = self.a.matching(&level.names_for(bucket, false, false, only));
        }
        let mut out: Vec<f64> = Vec::new();
        for i in 0..hits.len() {
            if let Some(s) = named
                && s.skips(&self.a.report.rows[hits[i]], hits[i])
            {
                out.push(0.0);
                continue;
            }
            let mut sum: f64 = 0.0;
            for t in self.a.bucket_terms(hits[i], &fits, bucket, who, column, any_owner) {
                sum += t.1;
            }
            let v = cap.min((sum - taken[i]).max(0.0));
            taken[i] += v;
            out.push(v);
        }
        out
    }

    fn steps_by_value(&self, spec: &(Vec<usize>, f64, f64), hits: &[usize]) -> (Vec<f64>, usize) {
        let mut base: Option<f64> = None;
        let mut kept = 0;
        let mut out: Vec<f64> = Vec::new();
        for &i in hits {
            let h = &self.a.report.rows[i];
            let cr: Option<f64> = if h.is_anomaly { None } else { h.crit_rate_pct };
            let mut v: f64 = 0.0;
            if !spec.0.contains(&self.a.keys[i].any_skill) {
                if cr.is_some() {
                    base = cr;
                }
            } else if let Some(c) = cr
                && let Some(b) = base
            {
                let n = (c - b) / 100.0 / spec.1;
                let whole = js_round(n);
                if abs(n - whole) > 0.01 || whole < 0.0 || whole > spec.2 {
                    kept += 1;
                } else {
                    v = whole * spec.1;
                }
            } else {
                kept += 1;
            }
            out.push(v);
        }
        (out, kept)
    }

    pub fn level_ratios(&self, rec: &Mindscapes, hits: &[usize], from: usize, to: usize) -> Option<LevelRatios> {
        let Some(sl) = &rec.skill else {
            return None;
        };
        let l0 = sl.at[from];
        let l1 = sl.at[to];
        if l0 == 0 || l1 == 0 || l0 == l1 {
            return None;
        }
        let mut out = LevelRatios { ratios: Vec::new(), from: l0, to: l1, matched: 0, assumed: 0 };
        for &i in hits {
            let h = &self.a.report.rows[i];
            let mut old: f64 = 0.0;
            let mut new: f64 = 0.0;
            if !h.is_anomaly {
                if let Some(list) = sl.skills.get(&self.a.keys[i].any_skill)
                    && !list.is_empty()
                {
                    let mut level = l0;
                    let split = h.hit_split.unwrap_or(0.0);
                    if let Some(mv) = h.damage_mv_pct
                        && split > 0.0
                    {
                        if let Some(k) = list.iter().position(|&x| abs(x.1 * split - mv) <= (abs(mv) * 0.001).max(0.02)) {
                            level = list[k].0;
                            out.matched += 1;
                        } else {
                            out.assumed += 1;
                        }
                    }
                    old = at_level(list, level);
                    new = at_level(list, l1);
                }
            } else if let Some(k) = sl.abloom.iter().position(|x| has_exact_tag(&h.tags, &x.0)) {
                old = at_level(&sl.abloom[k].1, l0);
                new = at_level(&sl.abloom[k].1, l1);
            }
            out.ratios.push(if old > 0.0 && new > 0.0 { new / old } else { 1.0 });
        }
        Some(out)
    }
}

impl MsBuckets {
    pub fn take(&mut self, r: &Scales) {
        for i in 0..r.ln.len() {
            self.at[i][LN_SCALE] += r.ln[i];
        }
        for i in 0..r.at.len() {
            for k in 0..BUCKETS {
                self.at[i][k] += r.at[i][k];
            }
        }
        if r.priced > 0 {
            self.any = true;
        }
    }

    pub fn say(&mut self, source: &str, why: &str) {
        self.unread.push(note_of(source, why));
    }
}

impl StartStats {
    pub fn named(self, name: &str) -> f64 {
        let v: Option<f64> = match name {
            "atk" => self.atk,
            "hp" => self.hp,
            "def" => self.def,
            "crit_rate_pct" => self.crit_rate,
            "crit_dmg_pct" => self.crit_dmg,
            "pen_ratio_pct" => self.pen_ratio,
            _ => None,
        };
        v.unwrap_or(0.0)
    }
}

impl Lab {
    pub fn start_value(&self, n: usize, l: &MsLine) -> Option<f64> {
        let Some(s) = self.a.actors[n].start else {
            return None;
        };
        let base = s.named(&l.a.value_stat);
        if base > 0.0 { Some(base * l.a.value_rate) } else { None }
    }
}

impl Hit {
    fn flat_atk_scale(&self, v: f64) -> Option<f64> {
        let atk = self.atk.unwrap_or(0.0);
        let base = self.base_damage.unwrap_or(0.0);
        let mv = self.damage_mv_pct?;
        if self.is_anomaly || atk <= 0.0 || base <= 0.0 || !(self.scaling_stat.is_empty() || self.scaling_stat.to_lowercase() == "atk") {
            return None;
        }
        let m = base.min(atk * mv / 100.0);
        let r = (m * (atk + v) / atk + (base - m)) / base;
        if r > 0.0 { Some(r) } else { None }
    }
}

impl Lab {
    fn ms_wear(&self, n: usize, t: usize, squad: bool, stacks: &Option<Vec<f64>>) -> Wear {
        let me = &self.a.actors[n];
        let mut list: Option<Vec<Option<Vec<f64>>>> = None;
        if let Some(s) = stacks {
            list = Some(vec![Some(s.to_vec())]);
        }
        if squad {
            return Wear {
                wearer: Wearer { who: me.who, attr: me.element },
                class: me.class,
                squad: true,
                stats: Some(self.base[n].stats),
                stacks: list,
                shift: None,
            };
        }
        let m = &self.a.actors[t];
        Wear { wearer: Wearer { who: me.who, attr: m.element }, class: m.class, stacks: list, squad: false, stats: None, shift: None }
    }
}

#[derive(Clone)]
pub struct MsWork {
    pub n: usize,
    pub t: usize,
    pub from: usize,
    pub to: usize,
    pub squad: bool,
    pub up: bool,
    pub levels: Option<Vec<f64>>,
    pub books: Vec<TermBook>,
    pub terms: Vec<TermCount>,
}

impl Lab {
    pub fn mindscape_lines(&self, n: usize, t: usize, from: usize, to: usize, squad: bool, only: Option<OnlyLine>) -> Option<MsBuckets> {
        if from == to {
            return None;
        }
        let Some(rec) = self.r.mindscapes.get(&self.a.actors[n].id) else {
            return None;
        };
        let hits = self.a.actors[t].hits.as_slice();
        let mut out = MsBuckets { any: false, at: vec![[0.0; 23]; hits.len()], unread: Vec::new(), unforced: vec![false; hits.len()] };
        let mut w = MsWork { n, t, from, to, squad, up: to > from, levels: None, books: Vec::new(), terms: Vec::new() };
        if n == t
            && let Some(lv) = self.level_ratios(rec, hits, from, to)
        {
            w.levels = Some(lv.ratios.clone());
        }
        for k in rec.between(from, to) {
            let Some(level) = &rec.levels[k] else {
                continue;
            };
            if let Some(o) = only
                && o.level != k
            {
                continue;
            }
            let mut taken: Vec<TermCount> = Vec::new();
            let mut added: Vec<(String, Buckets)> = Vec::new();
            for li in 0..level.lines.len() {
                let mut one: Option<usize> = None;
                if let Some(o) = only {
                    if o.at != li {
                        continue;
                    }
                    one = Some(li);
                }
                let l = &level.lines[li];
                let source = format!("{}: M{k}{}", self.a.cast.names[self.a.actors[n].who], if l.id.is_empty() { String::new() } else { format!(" {}", l.id) });
                match l.mode {
                    Mode::Line | Mode::AnomalyCrit | Mode::Named => {
                        self.plain_line(&mut w, level, l, &source, one, &mut taken, &mut added, &mut out);
                    }
                    Mode::ForcedCrit => {
                        if w.up {
                            self.plain_line(&mut w, level, l, &source, one, &mut taken, &mut added, &mut out);
                        } else {
                            self.uncrit_line(&w, l, &source, &mut out);
                        }
                    }
                    Mode::ValueLine => {
                        self.value_line(&w, l, &source, &mut out);
                    }
                    _ => {
                        self.scaled_line(&mut w, rec, l, k, &source, &mut out);
                    }
                }
            }
        }
        if out.any || !out.unread.is_empty() { Some(out) } else { None }
    }

    fn uncrit_line(&self, w: &MsWork, l: &MsLine, source: &str, out: &mut MsBuckets) {
        if !on_scope(&l.line, w.squad) {
            return;
        }
        let r = self.uncrit_scales(w.n, w.t, l);
        out.take(&r);
        for i in 0..r.ln.len() {
            if r.ln[i] != 0.0 {
                out.unforced[i] = true;
            }
        }
        if r.no_crit > 0 {
            out.say(source, &format!("{} crit hits it reached log no CRIT Rate below 100% (or no CRIT DMG): not priced", r.no_crit));
        }
        if r.estimated > 0 {
            out.say(source, &format!("{} crit hits of its skills taken as forced (the log does not name it on the hit): an estimate", r.estimated));
        }
    }

    fn value_line(&self, w: &MsWork, l: &MsLine, source: &str, out: &mut MsBuckets) {
        if !on_scope(&l.line, w.squad) {
            return;
        }
        let Some(bucket) = l.line.bucket else {
            return;
        };
        let rows = self.a.report.rows.as_slice();
        let hits = self.a.actors[w.t].hits.as_slice();
        let mut put: Vec<f64> = vec![0.0; hits.len()];
        let mut by_name = false;
        if !w.up {
            let fits = self.a.matching(&bare_names(&l.a.name));
            let named = hits.iter().copied().map(|i| self.a.named_amount(i, &fits, &l.a.stat, self.a.actors[w.n].who)).collect::<Vec<_>>();
            if self.cols.names || named.iter().any(|&v| v.is_some()) {
                by_name = true;
                for i in 0..hits.len() {
                    put[i] = -named[i].unwrap_or(0.0);
                }
            }
        }
        if !by_name {
            let Some(value) = self.start_value(w.n, l) else {
                out.say(source, "this log has no starting stats for the holder: its value is not read, not priced");
                return;
            };
            let mut line = l.line.clone();
            line.value = value;
            line.n = 0;
            let b = self.a.line_buckets(
                &Target { hits, attr: self.a.actors[w.t].element },
                &Effect { name: String::new(), key: String::new(), lines: vec![line] },
                &self.ms_wear(w.n, w.t, w.squad, &None),
            );
            for u in &b.unread {
                out.say(source, &u.why);
            }
            for i in 0..hits.len() {
                put[i] = if w.up { b.at[i][bucket] } else { -b.at[i][bucket] };
            }
            out.say(
                source,
                &format!("priced at {} (its share of the starting {}) on its window, not on its name (an estimate)", plain(js_round(value)), l.a.value_stat),
            );
        }
        for i in 0..hits.len() {
            if put[i] == 0.0 {
                continue;
            }
            let h = &rows[hits[i]];
            if bucket == FLAT_ATK
                && let Some(r) = h.flat_atk_scale(put[i])
            {
                out.at[i][LN_SCALE] += r.ln();
            } else {
                out.at[i][bucket_on(bucket, h)] += put[i];
            }
        }
        out.any = true;
    }

    fn scaled_line(&self, w: &mut MsWork, rec: &Mindscapes, l: &MsLine, k: usize, source: &str, out: &mut MsBuckets) {
        let scoped = on_scope(&l.line, w.squad);
        let rate = l.a.factor;
        match l.mode {
            Mode::SkillSwap => {
                let r = self.swap_scales(w.n, w.t, l, w.up);
                out.take(&r);
                if r.estimated > 0 {
                    out.say(
                        source,
                        &format!("{} hits scaled by {} for what the log below this Mindscape does not have (an estimate)", r.estimated, plain(l.a.up_factor)),
                    );
                }
            }
            Mode::AddedBase => {
                if !scoped {
                    return;
                }
                if w.up && !l.a.up_unpriced.is_empty() {
                    out.say(source, &format!("not priced going up: {}", l.a.up_unpriced));
                    return;
                }
                let r = self.added_scales(w.n, w.t, l, w.up, &w.levels);
                out.take(&r);
                for u in r.added_notes(source, true) {
                    out.unread.push(u.clone());
                }
            }
            Mode::ScaleTerm => {
                if !scoped {
                    return;
                }
                let r = self.term_scales(w.n, w.t, l, w.up, &mut w.books, &w.levels);
                out.take(&r);
                if r.no_base > 0 {
                    out.say(source, &format!("{} hits naming {} log no base_damage: not priced", r.no_base, l.a.name));
                }
                if r.odd > 0
                    && let Some(g) = l.a.logged
                {
                    out.say(source, &format!("{} hits log {} at neither {} nor {}: not priced", r.odd, l.a.name, plain(g.0), plain(g.1)));
                }
                if r.already > 0 {
                    out.say(source, &format!("{} hits already log {} as priced: left as logged", r.already, l.a.name));
                }
            }
            Mode::DamageFactor => {
                if scoped && rate > 0.0 {
                    out.take(&self.factor_scales(w.n, w.t, l, w.up));
                }
            }
            Mode::UbmDelta => {
                let r = self.ubm_scales(w.t, l, w.up);
                out.take(&r);
                if r.odd > 0 {
                    out.say(source, &format!("{} Anomaly rows log an unnamed_bonus_multiplier below 1 + {}: not priced", r.odd, plain(l.a.delta)));
                }
            }
            Mode::WindDelta => {
                let r = self.wind_scales(w.n, w.t, l, w.up);
                for i in 0..r.d.len() {
                    out.at[i][WIND_TAKEN] += r.d[i];
                }
                out.take(&r);
                if r.odd > 0 {
                    out.say(source, &format!("{} hits log a windswept_taken_multiplier too low to remove the bonus: not priced", r.odd));
                }
            }
            Mode::SheerLevel => {
                if !scoped {
                    return;
                }
                let r = self.sheer_scales(w.n, w.t, l, w.up, if let Some(s) = &rec.skill { s.at[w.from] } else { 0 });
                for i in 0..r.d.len() {
                    out.at[i][FLAT_SHEER] += r.d[i];
                }
                out.take(&r);
                if r.cap_unknown > 0 {
                    out.say(source, &format!("{} hits log {} at its cap, and the cap's HP rises with the level: not priced", r.cap_unknown, l.a.name));
                }
            }
            Mode::WindowChange => {
                if !scoped {
                    return;
                }
                let r = self.window_scales(w.n, w.t, l, w.up);
                out.take(&r);
                if r.no_spans {
                    out.say(source, "this log has no buff spans: when the buff was applied is not read, not priced");
                }
                if r.no_amount > 0 {
                    out.say(
                        source,
                        &format!("{} hits inside the longer window: their attacker never logs it, so its amount is not read (not priced)", r.no_amount),
                    );
                }
                if r.priced > 0 {
                    out.say(source, &format!("{} hits priced on a window rebuilt from the log's applications (an estimate)", r.priced));
                }
            }
            Mode::BurnDuration => {
                let r = self.burn_scales(w.n, w.t, l, w.up);
                out.take(&r);
                for u in r.burn_notes(source, l.a.seconds) {
                    out.unread.push(u.clone());
                }
            }
            Mode::AbloomRatio => {
                if !scoped {
                    return;
                }
                let r = self.abloom_scales(w.n, w.t, l, w.up, k, w.from);
                out.take(&r);
                for u in r.abloom_notes(source, if l.a.skill_ids.is_some() { "hits" } else { "Ablooms" }) {
                    out.unread.push(u.clone());
                }
            }
            Mode::DisorderRatio => {
                if !scoped {
                    return;
                }
                let r = self.disorder_scales(w.n, w.t, l, w.up);
                out.take(&r);
                if r.no_base > 0 {
                    out.say(source, &format!("{} Polarity Disorders log no usable base_damage or disorder_ratio: not priced", r.no_base));
                }
            }
            Mode::SpaceCap => {
                let r = self.space_scales(w.n, w.t, l, w.up);
                out.take(&r);
                for u in r.space_notes(source) {
                    out.unread.push(u.clone());
                }
            }
            Mode::StunDmg => {
                let r = self.stun_scales(w.n, &self.a.actors[w.t].hits, l, w.up, false);
                out.take(&r);
                for u in r.stun_notes(source, l, true) {
                    out.unread.push(u.clone());
                }
            }
            _ => {}
        }
    }

    fn plain_line(
        &self,
        w: &mut MsWork,
        level: &MsLevel,
        l: &MsLine,
        source: &str,
        only: Option<usize>,
        taken: &mut Vec<TermCount>,
        added: &mut Vec<(String, Buckets)>,
        out: &mut MsBuckets,
    ) {
        if !on_scope(&l.line, w.squad) {
            return;
        }
        let named_mode = l.mode == Mode::Named;
        let who = self.a.actors[w.n].who;
        let rows = self.a.report.rows.as_slice();
        let hits = self.a.actors[w.t].hits.as_slice();
        let read: Option<UpRead> = if w.up && !l.up.is_empty() { Some(self.read_up(w.n, &l.up[0])) } else { None };
        if w.up && read.is_none() && (named_mode || !l.a.up_unpriced.is_empty()) {
            out.say(
                source,
                &format!(
                    "not priced going up: {}",
                    if l.a.up_unpriced.is_empty() { "its window is not readable from the log" } else { l.a.up_unpriced.as_str() }
                ),
            );
            return;
        }
        if let Some(u) = &read
            && !u.unread.is_empty()
        {
            out.say(source, &u.unread);
            return;
        }
        if !w.up && !l.a.down_unpriced.is_empty() {
            out.say(source, &format!("not priced going down: {}", l.a.down_unpriced));
            return;
        }
        let named: Option<NamedSpec> = if named_mode { Some(self.named_spec(l, Some(who))) } else { None };
        let mut line = if let Some(u) = &read { u.line.clone() } else { l.shaped.clone() };
        if w.up
            && let Some(v) = self.line_at_patch(w.n, level, &line)
        {
            line.value = v;
        }
        let bucket = if l.mode == Mode::AnomalyCrit { Some(ANOM_CRIT_DMG) } else { line.bucket };
        let Some(b) = bucket else {
            return;
        };
        if !w.up && self.is_measured(level, b, who, &named, only) {
            let own = named.is_some() && l.a.own_term;
            let mut key = format!("{b}");
            if own && let Some(s) = &named {
                key = format!("{b}|{}|{}", s.names.join("|"), s.column);
            }
            let got = if own {
                self.take_terms(level, l, &line, b, hits, who, &mut w.terms, &key, &named, only)
            } else {
                self.take_terms(level, l, &line, b, hits, who, taken, &key, &named, only)
            };
            for i in 0..hits.len() {
                out.at[i][bucket_on(b, &rows[hits[i]])] -= got[i];
            }
            out.any = true;
            return;
        }
        if !w.up
            && let Some(spec) = &l.a.by_value
        {
            let (steps, kept) = self.steps_by_value(spec, hits);
            for i in 0..hits.len() {
                if steps[i] == 0.0 {
                    continue;
                }
                out.at[i][bucket_on(b, &rows[hits[i]])] -= steps[i];
                out.any = true;
            }
            if kept > 0 {
                out.say(source, &format!("going down: {kept} hits show no whole step of it over the previous hit: not taken off"));
            }
            return;
        }
        if !w.up && (l.a.measure_only || named_mode) {
            out.say(source, "this log does not name it: not taken off");
            return;
        }
        let mut win = read;
        if !w.up && !l.up.is_empty() && self.cannot_name(level, b, only) {
            let u = self.read_up(w.n, &l.up[0]);
            if u.unread.is_empty() {
                line = u.line.clone();
                win = Some(u);
            }
        }
        if line.when.class != Class::Unset {
            if line.when.class != self.a.actors[w.t].class {
                return;
            }
            line.when.class = Class::Unset;
        }
        line.n = 0;
        let mut stacks: Option<Vec<f64>> = None;
        if let Some(u) = &win {
            stacks = self.up_stacks(w.n, u, hits);
        }
        let on = line.bucket.unwrap_or(b);
        let r = self.a.line_buckets(
            &Target { hits, attr: self.a.actors[w.t].element },
            &Effect { name: String::new(), key: String::new(), lines: vec![line] },
            &self.ms_wear(w.n, w.t, w.squad, &stacks),
        );
        for u in &r.unread {
            out.say(source, &u.why);
        }
        if w.up
            && let Some(u) = &win
            && let Some(e) = &u.estimate
            && r.at.iter().any(|x| x[on] != 0.0)
        {
            out.say(
                source,
                &(if e.is_empty() { "priced on a window read approximately from the log (an estimate)".to_string() } else { format!("{e} (an estimate)") }),
            );
        }
        let sign: f64 = if w.up { 1.0 } else { -1.0 };
        for i in 0..hits.len() {
            for k in 0..BUCKETS {
                if k == LN_SCALE || r.at[i][k] == 0.0 {
                    continue;
                }
                if added.iter().any(|x| l.a.not_with.iter().any(|it| it == &x.0) && x.1.at[i][k] != 0.0) {
                    continue;
                }
                out.at[i][if k == CRIT_DMG && rows[hits[i]].is_anomaly { ANOM_CRIT_DMG } else { k }] += sign * r.at[i][k];
            }
        }
        if !l.id.is_empty() {
            added.push((l.id.clone(), r));
        }
        out.any = true;
    }

    fn take_terms(
        &self,
        level: &MsLevel,
        l: &MsLine,
        line: &Line,
        b: usize,
        hits: &[usize],
        who: usize,
        books: &mut Vec<TermCount>,
        key: &str,
        named: &Option<NamedSpec>,
        only: Option<usize>,
    ) -> Vec<f64> {
        let at = books.iter().position(|x| x.key == key).unwrap_or(books.len());
        if at == books.len() {
            books.push(TermCount { key: key.to_string(), taken: vec![0.0; hits.len()] });
        }
        self.measured_terms(level, l, line, b, hits, who, &mut books[at].taken, named, only)
    }
}

#[derive(Clone)]
pub struct MsExt {
    pub at: Vec<[f64; 23]>,
    pub unread: Vec<Note>,
}

impl Lab {
    pub fn mindscape_ext(&self, t: usize, priced: &[usize]) -> MsExt {
        let a = &self.a;
        let mut out = MsExt { at: vec![[0.0; 23]; a.actors[t].hits.len()], unread: Vec::new() };
        for n in 0..a.actors.len() {
            if n == t {
                continue;
            }
            let Some(r) = self.mindscape_lines(n, t, a.actors[n].build.mindscape, priced[n], true, None) else {
                continue;
            };
            for u in &r.unread {
                out.unread.push(u.clone());
            }
            if !r.any {
                continue;
            }
            for i in 0..r.at.len() {
                for k in 0..BUCKETS {
                    out.at[i][k] += r.at[i][k];
                }
            }
        }
        if let Some(v) = self.verdict_team(t, priced) {
            for u in &v.unread {
                out.unread.push(u.clone());
            }
            for i in 0..v.ln.len() {
                out.at[i][LN_SCALE] += v.ln[i];
            }
        }
        out
    }
}
