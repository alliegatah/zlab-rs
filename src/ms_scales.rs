use crate::*;

#[derive(Clone)]
pub struct Scales {
    pub ln: Vec<f64>,
    pub at: Vec<[f64; 23]>,
    pub d: Vec<f64>,
    pub priced: usize,
    pub already: usize,
    pub assumed: usize,
    pub estimated: usize,
    pub no_base: usize,
    pub unplaced: usize,
    pub guessed: String,
    pub no_crit: usize,
    pub odd: usize,
    pub cap_unknown: usize,
    pub no_spans: bool,
    pub no_amount: usize,
    pub read: bool,
    pub no_factor: usize,
    pub no_stacks: usize,
    pub no_window: usize,
    pub shared: usize,
    pub empty_window: bool,
    pub ambiguous: usize,
    pub no_mv: usize,
    pub run_out: usize,
    pub disorders: usize,
    pub refused: String,
    pub up_burns: usize,
    pub verdict: usize,
    pub no_open: usize,
    pub no_take: usize,
}

impl Scales {
    pub fn new(n: usize) -> Scales {
        Scales {
            ln: vec![0.0; n],
            at: Vec::new(),
            d: Vec::new(),
            priced: 0,
            already: 0,
            assumed: 0,
            estimated: 0,
            no_base: 0,
            unplaced: 0,
            guessed: String::new(),
            no_crit: 0,
            odd: 0,
            cap_unknown: 0,
            no_spans: false,
            no_amount: 0,
            read: false,
            no_factor: 0,
            no_stacks: 0,
            no_window: 0,
            shared: 0,
            empty_window: false,
            ambiguous: 0,
            no_mv: 0,
            run_out: 0,
            disorders: 0,
            refused: String::new(),
            up_burns: 0,
            verdict: 0,
            no_open: 0,
            no_take: 0,
        }
    }

    pub fn join(list: &[Scales]) -> Scales {
        let mut out = Scales::new(0);
        for x in list {
            out.priced += x.priced;
            out.already += x.already;
            out.estimated += x.estimated;
            out.no_base += x.no_base;
            out.unplaced += x.unplaced;
            out.odd += x.odd;
            out.cap_unknown += x.cap_unknown;
            out.no_amount += x.no_amount;
            out.no_factor += x.no_factor;
            out.no_stacks += x.no_stacks;
            out.no_window += x.no_window;
            out.shared += x.shared;
            out.no_mv += x.no_mv;
            out.disorders += x.disorders;
            out.up_burns += x.up_burns;
            out.no_spans = out.no_spans || x.no_spans;
            out.read = out.read || x.read;
            out.empty_window = out.empty_window || x.empty_window;
            if out.guessed.is_empty() {
                out.guessed = x.guessed.clone();
            }
            if out.refused.is_empty() {
                out.refused = x.refused.clone();
            }
        }
        out
    }
}

pub fn note_of(source: &str, why: &str) -> Note {
    Note { source: source.to_string(), why: why.to_string(), text: String::new(), line: String::new() }
}
#[derive(Clone)]
pub struct BurnRun {
    pub target: String,
    pub idx: Vec<usize>,
    pub first: f64,
    pub last: f64,
    pub atk: Option<f64>,
    pub dmg: Option<f64>,
    pub ap: Option<f64>,
}

impl Lab {
    pub fn burn_runs(&self, n: usize) -> Vec<BurnRun> {
        let mut runs: Vec<BurnRun> = Vec::new();
        let mut open = Map::<String, usize>::default();
        let hits = self.a.actors[n].hits.as_slice();
        for i in 0..hits.len() {
            let h = &self.a.report.rows[hits[i]];
            if !h.is_anomaly || h.category != "Burn" {
                continue;
            }
            if let Some(k) = open.get(&h.target).copied() {
                let r = &runs[k];
                let gap = h.time_sec - r.last;
                if r.atk == h.atk && r.dmg == h.dmg_bonus_mult && r.ap == h.anomaly_proficiency_mult && (0.45..=0.6).contains(&gap) {
                    runs[k].idx.push(i);
                    runs[k].last = h.time_sec;
                    continue;
                }
            }
            open.insert(h.target.clone(), runs.len());
            runs.push(BurnRun {
                target: h.target.clone(),
                idx: vec![i],
                first: h.time_sec,
                last: h.time_sec,
                atk: h.atk,
                dmg: h.dmg_bonus_mult,
                ap: h.anomaly_proficiency_mult,
            });
        }
        runs
    }

    fn burn_consumed(&self, runs: &[BurnRun], i: usize) -> bool {
        let el = self.a.info[i].attr;
        if el != Attr::Unset && el.base() != Attr::Fire {
            return false;
        }
        let h = &self.a.report.rows[i];
        let t = h.time_sec;
        runs.iter().any(|r| r.target == h.target && r.first < t - 0.05 && r.last <= t + 0.05 && r.last >= t - 0.6)
    }
}

pub fn fixed1(x: f64) -> String {
    let s = format!("{}", js_round(x * 10.0) / 10.0);
    if s.contains(".") { s.clone() } else { format!("{s}.0") }
}
impl Lab {
    pub fn burn_refusal(&self, n: usize, below: usize, at: usize) -> String {
        let s = (at as f64 - below as f64) / 2.0;
        let runs = self.burn_runs(n);
        if runs.is_empty() {
            return String::new();
        }
        let rows = self.a.report.rows.as_slice();
        let hits = self.a.actors[n].hits.as_slice();
        for &i in &self.dealt {
            let h = &rows[i];
            if h.is_disorder() && h.damage_mv_pct.unwrap_or(0.0) - 100.0 * s < 450.0 && self.burn_consumed(&runs, i) {
                return format!(
                    "a Disorder at {} s consumed a Burn with under {} s left: below this Mindscape that Burn had run out, so its Disorder and Daze would not exist",
                    fixed1(h.time_sec),
                    plain(s)
                );
            }
        }
        for &i in &self.dealt {
            let h = &rows[i];
            if h.is_anomaly
                && h.category == "Abloom"
                && has_exact_tag(&h.tags, "Burn")
                && runs
                    .iter()
                    .any(|r| r.target == h.target && r.idx.len() > below && h.time_sec > rows[hits[r.idx[below - 1]]].time_sec && h.time_sec <= r.last + 0.5)
            {
                return format!("a Burn Abloom at {} s landed after that Burn's last tick below this Mindscape, so it would not exist", fixed1(h.time_sec));
            }
        }
        String::new()
    }

    fn burn_owner(&self, i: usize) -> Option<(usize, bool)> {
        let a = &self.a;
        if let Some(w) = a.windows.of[i] {
            let mut by: Vec<(usize, f64)> = Vec::new();
            for p in &a.windows.list[w].parts {
                let who = a.info[p.hit].who;
                let k = by.iter().position(|&x| x.0 == who).unwrap_or(by.len());
                if k == by.len() {
                    by.push((who, p.w));
                } else {
                    by[k].1 += p.w;
                }
            }
            let mut top: Option<(usize, f64)> = None;
            for &x in &by {
                if let Some(t) = top
                    && x.1 <= t.1
                {
                    continue;
                }
                top = Some(x);
            }
            if let Some(t) = top {
                return Some((t.0, t.1 < 1.0 - 0.000001));
            }
        }
        if let Some(o) = a.owners.owner[i]
            && !a.cast.names[o.who].is_empty()
        {
            return Some((o.who, o.ambiguous));
        }
        None
    }

    pub fn burn_scales(&self, n: usize, target: usize, l: &MsLine, going_up: bool) -> Scales {
        let hits = self.a.actors[target].hits.as_slice();
        let rows = self.a.report.rows.as_slice();
        let who = self.a.actors[n].who;
        let mut out = Scales::new(hits.len());
        let s = l.a.seconds;
        if s <= 0.0 {
            return out;
        }
        let mut refused = String::new();
        if !going_up && let Some(t) = l.a.ticks {
            refused = self.burn_refusal(n, t.0, t.1);
        }
        if target == n {
            out.refused = refused.clone();
        }
        if going_up && l.a.ticks.is_some() && target == n {
            out.up_burns = self.burn_runs(n).len();
        }
        let runs: Vec<BurnRun> = if !going_up && l.a.ticks.is_some() && refused.is_empty() { self.burn_runs(n) } else { Vec::new() };
        for i in 0..hits.len() {
            let row = hits[i];
            let h = &rows[row];
            let vortex = h.category == "Vortex";
            if !h.is_anomaly || (!vortex && !h.is_disorder()) {
                continue;
            }
            if vortex && self.a.info[row].attr.base() != Attr::Fire {
                continue;
            }
            if !vortex && !refused.is_empty() {
                continue;
            }
            if !vortex && !runs.is_empty() {
                if !self.burn_consumed(&runs, row) {
                    continue;
                }
                let mv = h.damage_mv_pct.unwrap_or(0.0);
                if mv <= 100.0 * s {
                    out.disorders += 1;
                    continue;
                }
                out.ln[i] = ((mv - 100.0 * s) / mv).ln();
                out.priced += 1;
                continue;
            }
            let Some(own) = self.burn_owner(row) else {
                continue;
            };
            if !self.a.cast.same(own.0, who) {
                continue;
            }
            if !vortex {
                out.disorders += 1;
                continue;
            }
            if own.1 {
                out.ambiguous += 1;
            }
            let atk = h.atk.unwrap_or(0.0);
            let base = h.base_damage.unwrap_or(0.0);
            let pct = h.damage_mv_pct.unwrap_or(0.0);
            let mv = if atk > 0.0 && base > 0.0 { base / atk } else { pct / 100.0 };
            if mv <= 0.0 {
                out.no_mv += 1;
                continue;
            }
            let mut step = s;
            if !going_up && pct > 0.0 && pct / 100.0 - 9.0 < s - 0.000001 {
                out.run_out += 1;
                step = (pct / 100.0 - 9.0).max(0.0);
            }
            let r = (mv + (if going_up { step } else { -step })) / mv;
            if r <= 0.0 {
                continue;
            }
            out.ln[i] = r.ln();
            out.priced += 1;
        }
        out
    }
}

impl Scales {
    pub fn burn_notes(&self, source: &str, s: f64) -> Vec<Note> {
        let mut out: Vec<Note> = Vec::new();
        if self.no_mv > 0 {
            out.push(note_of(source, &format!("{} Vortex hits of this Burn log no MV (base_damage / atk): not priced", self.no_mv)));
        }
        if self.run_out > 0 {
            out.push(note_of(
                source,
                &format!(
                    "{} Vortex hits consumed a Burn with under {} s left: below this Mindscape it would have run out first (priced at no time left)",
                    self.run_out,
                    plain(s)
                ),
            ));
        }
        if self.ambiguous > 0 {
            out.push(note_of(
                source,
                &format!("{} Vortex hits: another Agent's hits also built the Burn (priced as the holder's, its main builder)", self.ambiguous),
            ));
        }
        if self.disorders > 0 {
            out.push(note_of(source, &format!("{} Disorders of this Burn read its remaining time too: not priced", self.disorders)));
        }
        if !self.refused.is_empty() {
            out.push(note_of(source, &format!("going down, not priced: {}", self.refused)));
        }
        out
    }
}

fn near_ratio(x: f64, v: f64) -> bool {
    abs(x - v) <= (abs(v) * 0.001).max(0.0001)
}
impl Lab {
    pub fn abloom_scales(&self, n: usize, target: usize, l: &MsLine, going_up: bool, k: usize, from: usize) -> Scales {
        let hits = self.a.actors[target].hits.as_slice();
        let rows = self.a.report.rows.as_slice();
        let mut out = Scales::new(hits.len());
        let below = l.a.below.unwrap_or(0.0);
        let at = l.a.at.unwrap_or(0.0);
        if below <= 0.0 || at <= 0.0 {
            return out;
        }
        let live: Vec<Option<usize>> = if l.a.read == "mvPerLiveAp" { live_direct(rows, hits) } else { Vec::new() };
        for i in 0..hits.len() {
            let h = &rows[hits[i]];
            if !self.a.by(hits[i], self.a.actors[n].who) {
                continue;
            }
            if let Some(ids) = &l.a.skill_ids {
                if h.is_anomaly || !ids.contains(&self.a.keys[hits[i]].any_skill) {
                    continue;
                }
            } else if !h.is_anomaly || h.category != "Abloom" {
                continue;
            }
            let mut logged: Option<f64> = None;
            if l.a.read == "mv" {
                let mut mv: f64 = 0.0;
                if let Some(m) = h.damage_mv_pct
                    && m > 0.0
                {
                    mv = m / 100.0;
                } else if h.atk.unwrap_or(0.0) > 0.0 && h.base_damage.unwrap_or(0.0) > 0.0 {
                    mv = h.base_damage.unwrap_or(0.0) / h.atk.unwrap_or(1.0);
                }
                if mv == 0.0 {
                    out.assumed += 1;
                    logged = Some(if from >= k { at } else { below });
                } else if near_ratio(mv, below) {
                    logged = Some(below);
                } else if near_ratio(mv, at) {
                    logged = Some(at);
                } else {
                    continue;
                }
            } else {
                let mut ap: f64 = 0.0;
                if let Some(j) = live[i] {
                    ap = rows[hits[j]].anomaly_proficiency.unwrap_or(0.0);
                }
                let mv = h.damage_mv_pct.unwrap_or(0.0);
                if ap > 0.0 && mv > 0.0 {
                    let x = mv / ap;
                    if l.a.per_ap.iter().any(|&p| near_ratio(x, p * below)) {
                        logged = Some(below);
                    } else if l.a.per_ap.iter().any(|&p| near_ratio(x, p * at)) {
                        logged = Some(at);
                    }
                }
                if logged.is_none() {
                    out.assumed += 1;
                    logged = Some(if from >= k { at } else { below });
                }
            }
            let want = if going_up { at } else { below };
            let was = logged.unwrap_or(want);
            if was == want {
                out.already += 1;
                continue;
            }
            out.ln[i] = (want / was).ln();
            out.priced += 1;
        }
        out
    }
}

impl Scales {
    pub fn abloom_notes(&self, source: &str, what: &str) -> Vec<Note> {
        let mut out: Vec<Note> = Vec::new();
        if self.assumed > 0 {
            out.push(note_of(source, &format!("{} {what}: their logged ratio is not read from the log (no live AP or MV, or another Anomaly): taken as the run's Mindscape's (an estimate)", self.assumed)));
        }
        if self.already > 0 {
            out.push(note_of(source, &format!("{} {what} already log the ratio being priced: left as logged", self.already)));
        }
        out
    }
}

impl Lab {
    pub fn disorder_scales(&self, n: usize, target: usize, l: &MsLine, going_up: bool) -> Scales {
        let a = &self.a;
        let hits = a.actors[target].hits.as_slice();
        let rows = a.report.rows.as_slice();
        let who = a.actors[n].who;
        let mut out = Scales::new(hits.len());
        let below = l.a.below.unwrap_or(0.0);
        let at = l.a.at.unwrap_or(0.0);
        if below <= 0.0 || at <= 0.0 || target != n {
            return out;
        }
        let ids = l.a.anchor_ids.as_deref().unwrap_or(&[]);
        let mut direct = hits.iter().copied().filter(|&i| !rows[i].is_anomaly && a.by(i, who)).collect::<Vec<_>>();
        direct.sort_by(|&x, &y| up(rows[x].time_sec, rows[y].time_sec));
        for i in 0..hits.len() {
            let h = &rows[hits[i]];
            if !h.is_disorder() || !a.by(hits[i], who) || modifier_value(&h.other_modifiers, "disorderbyattackproperty") != Some(1.0) {
                continue;
            }
            let t = h.ms();
            let mut anchor: Option<usize> = None;
            for &d in &direct {
                if rows[d].ms() <= t + 1.0 && t - rows[d].ms() <= l.a.anchor_within * 1000.0 {
                    anchor = Some(d);
                }
            }
            let Some(d) = anchor else {
                continue;
            };
            if !ids.contains(&a.keys[d].any_skill) {
                continue;
            }
            let r = h.disorder_ratio.unwrap_or(0.0);
            let base = h.base_damage.unwrap_or(0.0);
            let delta = modifier_value(&h.other_modifiers, "disorderdamagedelta").unwrap_or(0.0);
            if r <= 0.0 || base <= 0.0 || base - delta <= 0.0 {
                out.no_base += 1;
                continue;
            }
            let same = if going_up { abs(r - below) > 0.001 } else { r <= below + 0.001 };
            if same {
                out.already += 1;
                continue;
            }
            let after = delta + (if going_up { at } else { below }) * (base - delta) / r;
            if after <= 0.0 {
                out.no_base += 1;
                continue;
            }
            out.ln[i] = (after / base).ln();
            out.priced += 1;
        }
        out
    }

    pub fn swap_scales(&self, n: usize, target: usize, l: &MsLine, going_up: bool) -> Scales {
        let hits = self.a.actors[target].hits.as_slice();
        let mut out = Scales::new(hits.len());
        let f = if going_up { l.a.up_factor } else { l.a.down_factor };
        if f <= 0.0 {
            return out;
        }
        for i in 0..hits.len() {
            let row = hits[i];
            let id = self.a.keys[row].any_skill;
            if self.a.report.rows[row].is_anomaly
                || !self.a.by(row, self.a.actors[n].who)
                || !(if going_up { l.a.below_m6.contains(&id) } else { l.a.at_m6.contains(&id) })
            {
                continue;
            }
            out.ln[i] = f.ln();
            out.priced += 1;
            if going_up && l.a.up_estimate {
                out.estimated += 1;
            }
        }
        out
    }
}

#[derive(Clone)]
pub struct AddedReach {
    pub on: Vec<bool>,
    pub unplaced: usize,
    pub guessed: String,
}

pub const ARM_CAST_GAP: f64 = 700.0;

impl Lab {
    fn armed_reach(&self, n: usize, hits: &[usize], l: &MsLine, arm: &Armed) -> AddedReach {
        let a = &self.a;
        let rows = a.report.rows.as_slice();
        let mut guessed: Vec<String> = Vec::new();
        let mut own = a.actors[n].hits.iter().copied().filter(|&i| !rows[i].is_anomaly && arm.skill_ids.contains(&a.keys[i].any_skill)).collect::<Vec<_>>();
        own.sort_by(|&x, &y| up(rows[x].time_sec, rows[y].time_sec));
        let mut all: Vec<f64> = Vec::new();
        if !arm.names.is_empty() && own.iter().any(|&i| !rows[i].client_name.is_empty()) {
            for &i in &own {
                if arm.names.iter().any(|it| it == &rows[i].client_name) {
                    all.push(rows[i].ms());
                }
            }
        } else {
            for k in 0..own.len() {
                if k + 1 == own.len() || rows[own[k + 1]].ms() - rows[own[k]].ms() > ARM_CAST_GAP {
                    all.push(rows[own[k]].ms());
                }
            }
            if !arm.names.is_empty() && !all.is_empty() {
                guessed.push("its counting hit is not named in this log (taken as each cast's last hit)".to_string());
            }
        }
        let arms = (0..all.len()).filter(|&k| k == 0 || all[k] - all[k - 1] > ARM_CAST_GAP).map(|k| all[k]).collect::<Vec<_>>();
        let field = a.active_field().is_some();
        if !field {
            guessed.push("this log has no switch-ins, so the on-field Agent is read from on-field moves".to_string());
        }
        let rina = a.cast.find("Rina");
        let mut takers: Vec<usize> = Vec::new();
        for m in 0..a.actors.len() {
            if m == n || (l.a.taker != Class::Unset && a.actors[m].class != l.a.taker) {
                continue;
            }
            for &i in &a.actors[m].hits {
                if !is_on_field_move(&rows[i], rina == Some(a.info[i].who)) {
                    continue;
                }
                if field && !a.is_at(Place::Active, a.actors[m].who, rows[i].ms()) {
                    continue;
                }
                takers.push(i);
            }
        }
        takers.sort_by(|&x, &y| up(rows[x].time_sec, rows[y].time_sec));
        let mut taken: Vec<bool> = vec![false; rows.len()];
        let mut count = 0;
        let mut armed: Option<f64> = None;
        let mut j = 0;
        for k in 0..arms.len() + 1 {
            let t = if k < arms.len() { arms[k] } else { f64::INFINITY };
            while j < takers.len() && rows[takers[j]].ms() <= t {
                if let Some(s) = armed
                    && rows[takers[j]].ms() > s
                {
                    taken[takers[j]] = true;
                    armed = None;
                }
                j += 1;
            }
            if armed.is_some() || k == arms.len() {
                continue;
            }
            count += 1;
            if count >= arm.every {
                count = 0;
                armed = Some(t);
            }
        }
        AddedReach { on: hits.iter().copied().map(|i| taken[i]).collect::<Vec<_>>(), unplaced: 0, guessed: guessed.join("; ") }
    }
}

fn hash_number(name: &str) -> Option<usize> {
    let at = name.find("#").unwrap_or(name.len());
    let mut i = at + 1;
    let mut n = 0;
    while i < name.len() && name.as_bytes()[i].is_ascii_digit() {
        n = n * 10 + (name.as_bytes()[i] - b'0') as usize;
        i += 1;
    }
    if i > at + 1 { Some(n) } else { None }
}
impl Lab {
    fn added_reach(&self, n: usize, hits: &[usize], l: &MsLine, stat: &str) -> AddedReach {
        if let Some(arm) = &l.a.armed {
            return self.armed_reach(n, hits, l, arm);
        }
        let a = &self.a;
        let who = a.actors[n].who;
        let mut out = AddedReach { on: Vec::new(), unplaced: 0, guessed: String::new() };
        if l.a.by_name {
            let fits = a.matching(&bare_names(&l.a.name));
            out.on =
                hits.iter().copied().map(|i| !a.report.rows[i].is_anomaly && a.by(i, who) && a.named_amount(i, &fits, stat, who).is_some()).collect::<Vec<_>>();
            return out;
        }
        let mut ids: Vec<usize> = Vec::new();
        if let Some(x) = &l.a.hits.skill_ids {
            ids = x.to_vec();
        } else if let Some(x) = &l.a.skill_ids {
            ids = x.to_vec();
        } else if l.a.per_listed {
            ids = l.a.per.iter().map(|p| p.skill).collect::<Vec<_>>();
        } else if let Some(r) = &l.line.reach {
            ids = r.skill_ids.clone();
        }
        let mut names = if l.a.hits.clients.is_empty() { l.a.client_names.clone() } else { Vec::new() };
        for x in &l.a.hits.names {
            names.push(x.clone());
        }
        for &i in hits {
            let h = &a.report.rows[i];
            if h.is_anomaly
                || !a.by(i, who)
                || !ids.contains(&a.keys[i].any_skill)
                || (if let Some(s) = l.a.hits.during_stun { s != h.during_stun } else { false })
            {
                out.on.push(false);
                continue;
            }
            if names.is_empty() && l.a.hits.index.is_empty() {
                out.on.push(true);
                continue;
            }
            if h.client_name.is_empty() {
                out.unplaced += 1;
                out.on.push(false);
                continue;
            }
            let mut ok = names.is_empty() || names.iter().any(|it| it == &h.client_name);
            if !l.a.hits.index.is_empty() {
                ok = ok && (if let Some(k) = hash_number(&h.client_name) { l.a.hits.index.contains(&k) } else { false });
            }
            out.on.push(ok);
        }
        out
    }

    fn term_on(&self, i: usize, l: &MsLine, fits: &[bool], stat: &str, who: usize) -> Option<f64> {
        if l.a.name.is_empty() {
            return None;
        }
        let v = self.a.named_amount(i, fits, stat, who);
        if v.is_some() || l.a.armed.is_none() {
            return v;
        }
        self.a.named_amount(i, fits, stat, self.a.info[i].who)
    }
}

impl Hit {
    fn stat_of(&self, s: &str) -> f64 {
        (if s == "def" {
            self.def
        } else if s == "hp" {
            self.hp
        } else {
            self.atk
        })
        .unwrap_or(0.0)
    }
}

impl Lab {
    pub fn added_scales(&self, n: usize, target: usize, l: &MsLine, going_up: bool, levels: &Option<Vec<f64>>) -> Scales {
        let a = &self.a;
        let hits = a.actors[target].hits.as_slice();
        let rows = a.report.rows.as_slice();
        let who = a.actors[n].who;
        let mut out = Scales::new(hits.len());
        let stat = if l.a.stat.is_empty() { "AddedAttackDelta" } else { l.a.stat.as_str() };
        let fits = a.matching(&bare_names(&l.a.name));
        let by_log = l.a.armed.is_some()
            && !going_up
            && !l.a.name.is_empty()
            && self.dealt.iter().any(|&i| a.info[i].actor.is_some() && self.term_on(i, l, &fits, stat, who).is_some());
        let reach = if by_log {
            AddedReach {
                on: hits.iter().copied().map(|i| !rows[i].is_anomaly && self.term_on(i, l, &fits, stat, who).is_some()).collect::<Vec<_>>(),
                unplaced: 0,
                guessed: String::new(),
            }
        } else {
            self.added_reach(n, hits, l, stat)
        };
        out.unplaced = reach.unplaced;
        out.guessed = reach.guessed.clone();
        let mut opener: Option<f64> = None;
        if going_up && let Some(p) = &l.a.after {
            let marks = self.fired_marks(p, n, &Vec::new());
            if !marks.is_empty() {
                opener = Some(rows[marks[0]].time_sec);
            }
        }
        for i in 0..hits.len() {
            let row = hits[i];
            let h = &rows[row];
            if !reach.on[i] {
                continue;
            }
            if going_up && l.a.after.is_some() && (if let Some(t) = opener { t > h.time_sec } else { true }) {
                continue;
            }
            let mut factor: f64 = 0.0;
            let mut of = String::new();
            let mut found = l.a.per.is_empty();
            for p in &l.a.per {
                if !found && (p.skill == 0 || p.skill == a.keys[row].any_skill) {
                    found = true;
                    factor = p.factor;
                    of = p.of.clone();
                }
            }
            if !found {
                continue;
            }
            let want = if l.a.per.is_empty() { f64::NAN } else { factor * h.stat_of(&of) };
            let base = h.base_damage.unwrap_or(0.0);
            if base <= 0.0 {
                out.no_base += 1;
                continue;
            }
            let mut term = self.term_on(row, l, &fits, stat, who);
            if term.is_none()
                && let Some(mv) = h.damage_mv_pct
            {
                let s = h.stat_of(match h.scaling_stat.to_lowercase().as_str() {
                    "hp" => "hp",
                    "def" => "def",
                    _ => "atk",
                });
                if s > 0.0 {
                    let t = base - s * mv / 100.0;
                    term = Some(if t < base * 0.0001 { 0.0 } else { t });
                }
            }
            let mut level: f64 = 1.0;
            if let Some(x) = levels
                && x[i] > 0.0
            {
                level = x[i];
            }
            if going_up {
                if let Some(t) = term
                    && t > 0.0
                    && want > 0.0
                    && abs(t - want) <= (abs(want) * 0.02).max(1.0)
                {
                    out.already += 1;
                    continue;
                }
                if !(want > 0.0) {
                    continue;
                }
                if term.unwrap_or(1.0) > 0.0 {
                    out.estimated += 1;
                }
                out.ln[i] = ((base * level + want) / (base * level)).ln();
                out.priced += 1;
            } else {
                let mut d = term.unwrap_or(want);
                if term.is_none() || (want > 0.0 && d > want && !(abs(d - want) <= (abs(want) * 0.02).max(1.0))) {
                    d = want;
                    out.estimated += 1;
                }
                if !(d > 0.0) {
                    out.already += 1;
                    continue;
                }
                if base - d <= 0.0 {
                    continue;
                }
                out.ln[i] = ((base - d) / base).ln();
                out.priced += 1;
            }
        }
        out
    }
}

impl Scales {
    pub fn added_notes(&self, source: &str, notes: bool) -> Vec<Note> {
        let mut out: Vec<Note> = Vec::new();
        if self.no_base > 0 {
            out.push(note_of(source, &format!("{} hits it reaches log no base_damage: not priced", self.no_base)));
        }
        if self.unplaced > 0 {
            out.push(note_of(source, &format!("{} hits of its skills log no client_name, so which of them it reaches is not read: not priced", self.unplaced)));
        }
        if !notes {
            return out;
        }
        if !self.guessed.is_empty() && self.priced > 0 {
            out.push(note_of(source, &format!("which hits take it: {} (an estimate)", self.guessed)));
        }
        if self.estimated > 0 {
            out.push(note_of(source, &format!("{} hits: its term is not read from the hit (no damage_mv_pct, or another flat term in the base), priced at factor x the hit's stat (an estimate)", self.estimated)));
        }
        if self.already > 0 {
            out.push(note_of(source, &format!("{} hits already log it as priced: left as logged", self.already)));
        }
        out
    }
}

impl Lab {
    pub fn uncrit_scales(&self, n: usize, target: usize, l: &MsLine) -> Scales {
        let a = &self.a;
        let hits = a.actors[target].hits.as_slice();
        let rows = a.report.rows.as_slice();
        let me = &a.actors[n];
        let mut out = Scales::new(hits.len());
        let mut named: Vec<bool> = Vec::new();
        if !l.a.name.is_empty() {
            let fits = a.matching(&bare_names(&l.a.name));
            named = hits.iter().copied().map(|i| a.named_amount(i, &fits, &l.a.stat, me.who).is_some()).collect::<Vec<_>>();
        }
        let by_name = named.contains(&true);
        if !by_name {
            let b = a.line_buckets(
                &Target { hits, attr: a.actors[target].element },
                &Effect { name: String::new(), key: String::new(), lines: vec![l.shaped.clone()] },
                &Wear {
                    wearer: Wearer { who: me.who, attr: a.actors[target].element },
                    class: a.actors[target].class,
                    squad: false,
                    stats: None,
                    shift: None,
                    stacks: None,
                },
            );
            named = b.at.iter().map(|x| x[CRIT_RATE] > 0.0).collect::<Vec<_>>();
        }
        for i in 0..hits.len() {
            let h = &rows[hits[i]];
            if h.is_anomaly || !a.by(hits[i], me.who) || !h.crit || !named[i] {
                continue;
            }
            let cr = h.crit_rate_pct.unwrap_or(100.0);
            let Some(cd) = h.crit_dmg_pct else {
                out.no_crit += 1;
                continue;
            };
            if cr >= 100.0 {
                out.no_crit += 1;
                continue;
            }
            out.ln[i] = ((1.0 + (cr / 100.0) * (cd / 100.0)) / (1.0 + cd / 100.0)).ln();
            out.priced += 1;
            if !by_name {
                out.estimated += 1;
            }
        }
        out
    }
}

#[derive(Clone)]
pub struct TermBook {
    pub key: String,
    pub c: Vec<f64>,
    pub fixed: Vec<bool>,
}

impl Analysis {
    pub fn named_terms(&self, i: usize, fits: &[bool], stats: &[String], who: usize) -> Vec<(Logged, bool)> {
        let mut out: Vec<(Logged, bool)> = Vec::new();
        for x in self.terms(i, 0) {
            let (t, column) = x;
            if !fits[t.name] || !self.is_from(t.name, who) || (!stats.is_empty() && !stats.iter().any(|s| *s == self.sources.stats[t.stat].text)) {
                continue;
            }
            out.push((t, column == 1));
        }
        out
    }
}

impl MsArgs {
    fn all_stats(&self) -> Vec<String> {
        if !self.stats.is_empty() {
            self.stats.clone()
        } else if self.stat.is_empty() {
            Vec::new()
        } else {
            vec![self.stat.clone()]
        }
    }
}

impl Lab {
    pub fn term_scales(&self, n: usize, target: usize, l: &MsLine, going_up: bool, books: &mut Vec<TermBook>, levels: &Option<Vec<f64>>) -> Scales {
        let a = &self.a;
        let hits = a.actors[target].hits.as_slice();
        let mut out = Scales::new(hits.len());
        out.at = vec![[0.0; 23]; hits.len()];
        let mut names: Vec<String> = Vec::new();
        for x in [l.a.name.clone(), l.a.also.clone()] {
            if !x.is_empty() {
                names.push(bare_name(&x));
            }
        }
        let stats = l.a.all_stats();
        let factor = l.a.factor;
        let delta = l.a.delta;
        let based = l.a.field == "added_damage" || l.a.field == "base_damage";
        let key = format!("{}|{}", names.join("/"), stats.join("/"));
        let b = books.iter().position(|x| x.key == key).unwrap_or(books.len());
        if b == books.len() {
            books.push(TermBook { key, c: vec![1.0; hits.len()], fixed: vec![false; hits.len()] });
        }
        let fits = a.matching(&names);
        for i in 0..hits.len() {
            let terms = a.named_terms(hits[i], &fits, &stats, a.actors[n].who);
            if terms.is_empty() {
                continue;
            }
            let mut moved = false;
            let mut ln: f64 = 0.0;
            for x in &terms {
                let (t, own) = *x;
                let dv: f64;
                let mut c0: f64 = 1.0;
                if let Some(g) = l.a.logged
                    && factor > 0.0
                {
                    let low = abs(t.value - g.0) <= (abs(g.0) * 0.001).max(0.000001);
                    let high = abs(t.value - g.1) <= (abs(g.1) * 0.001).max(0.000001);
                    if !low && !high {
                        out.odd += 1;
                        continue;
                    }
                    if low != going_up {
                        out.already += 1;
                        continue;
                    }
                    dv = t.value * ((if low { factor } else { 1.0 / factor }) - 1.0);
                } else if factor > 0.0 {
                    c0 = books[b].c[i];
                    dv = t.value * ((if going_up { c0 * factor } else { c0 / factor }) - c0);
                } else if delta != 0.0 {
                    dv = if going_up { delta } else { -delta };
                } else {
                    continue;
                }
                if based {
                    let base = a.report.rows[hits[i]].base_damage.unwrap_or(0.0);
                    if base <= 0.0 {
                        out.no_base += 1;
                        continue;
                    }
                    let mut level: f64 = 1.0;
                    if let Some(v) = levels
                        && v[i] > 0.0
                    {
                        level = v[i];
                    }
                    let part = (base - t.value) * level;
                    let before = if books[b].fixed[i] { part + t.value * c0 } else { level * (base - t.value + t.value * c0) };
                    let after = part + t.value * c0 + dv;
                    if before <= 0.0 || after <= 0.0 {
                        continue;
                    }
                    ln += (after / before).ln();
                    books[b].fixed[i] = true;
                } else {
                    let Some(at) = a.term_bucket(Logged { stat: t.stat, name: t.name, value: dv }, own, hits[i]) else {
                        continue;
                    };
                    out.at[i][at.0] += at.1;
                }
                moved = true;
            }
            if factor > 0.0 && l.a.logged.is_none() {
                books[b].c[i] = if going_up { books[b].c[i] * factor } else { books[b].c[i] / factor };
            }
            out.ln[i] += ln;
            if moved {
                out.priced += 1;
            }
        }
        out
    }

    pub fn factor_scales(&self, n: usize, target: usize, l: &MsLine, going_up: bool) -> Scales {
        let a = &self.a;
        let hits = a.actors[target].hits.as_slice();
        let mut out = Scales::new(hits.len());
        let f = &l.a.hits;
        let factor = l.a.factor;
        if factor <= 0.0 || (f.skill_ids.is_none() && f.anomaly.is_empty() && f.tags.is_empty() && f.clients.is_empty()) {
            return out;
        }
        for i in 0..hits.len() {
            let row = hits[i];
            let h = &a.report.rows[row];
            let mine = if f.mates || f.attacker.is_empty() { a.by(row, a.actors[n].who) } else { a.cast.is(a.info[row].who, &f.attacker) };
            if mine == f.mates {
                continue;
            }
            if !f.clients.is_empty() && !f.clients.iter().any(|c| h.client_name.starts_with(c)) {
                continue;
            }
            if let Some(ids) = &f.skill_ids
                && (h.is_anomaly || !ids.contains(&a.keys[row].any_skill))
            {
                continue;
            }
            if !f.anomaly.is_empty() && !(h.is_anomaly && f.anomaly.iter().any(|it| it == &h.category)) {
                continue;
            }
            if !f.tags.is_empty() && (h.is_anomaly || !has_tag_set(&h.tags, &f.tags)) {
                continue;
            }
            out.ln[i] = (if going_up { 1.0 } else { -1.0 }) * factor.ln();
            out.priced += 1;
        }
        out
    }

    pub fn ubm_scales(&self, target: usize, l: &MsLine, going_up: bool) -> Scales {
        let hits = self.a.actors[target].hits.as_slice();
        let mut out = Scales::new(hits.len());
        for i in 0..hits.len() {
            let h = &self.a.report.rows[hits[i]];
            let u = h.unnamed_bonus_mult.unwrap_or(0.0);
            if !h.is_anomaly || u <= 1.000001 {
                continue;
            }
            if !going_up && u - l.a.delta < 1.0 - 0.000001 {
                out.odd += 1;
                continue;
            }
            out.ln[i] = ((if going_up { u + l.a.delta } else { u - l.a.delta }) / u).ln();
            out.priced += 1;
        }
        out
    }

    pub fn wind_scales(&self, n: usize, target: usize, l: &MsLine, going_up: bool) -> Scales {
        let a = &self.a;
        let hits = a.actors[target].hits.as_slice();
        let mut out = Scales::new(hits.len());
        out.d = vec![0.0; hits.len()];
        let mut d = l.a.delta;
        if !going_up && let Some(v) = version_of(&a.report.game_version) {
            let patch = format!("{}.{}.{}", v.0, v.1, v.2);
            for x in &l.a.delta_by_patch {
                if x.0 == patch {
                    d = x.1;
                }
            }
        }
        let sourced = !going_up && !l.a.name.is_empty() && self.cols.target_names;
        for i in 0..hits.len() {
            let h = &a.report.rows[hits[i]];
            if !h.takes_windswept() {
                continue;
            }
            let off = if sourced { a.target_amount(hits[i], &l.a.name, "WindDirectDamageTakeRatio", a.actors[n].who).unwrap_or(0.0) } else { d };
            if !going_up {
                if off == 0.0 {
                    continue;
                }
                if h.windswept_taken_mult.unwrap_or(0.0) - off < 1.0 - 0.000001 {
                    out.odd += 1;
                    continue;
                }
            }
            out.d[i] = if going_up { d } else { -off };
            out.priced += 1;
        }
        out
    }

    pub fn sheer_scales(&self, n: usize, target: usize, l: &MsLine, going_up: bool, run_level: usize) -> Scales {
        let a = &self.a;
        let hits = a.actors[target].hits.as_slice();
        let mut out = Scales::new(hits.len());
        out.d = vec![0.0; hits.len()];
        let Some(s) = l.a.sheer else {
            return out;
        };
        if run_level == 0 {
            return out;
        }
        let l0 = run_level as f64;
        let fits = a.matching(&[bare_name(&l.a.name)]);
        let stats = l.a.all_stats();
        for i in 0..hits.len() {
            let terms = a.named_terms(hits[i], &fits, &stats, a.actors[n].who);
            if terms.is_empty() {
                continue;
            }
            let mut sum: f64 = 0.0;
            for t in &terms {
                sum += t.0.value;
            }
            let capped = abs(sum - (s[4] + s[5] * l0)) <= 0.5;
            let hp = (sum - s[0]) * s[1] / (s[2] + s[3] * l0);
            let mut at: [f64; 2] = [0.0; 2];
            let mut known = true;
            for k in 0..2 {
                let level = if k == 0 { l.a.from } else { l.a.to };
                let cap = s[4] + s[5] * level;
                if capped {
                    known = known && (cap - s[0]) / (s[2] + s[3] * level) * s[1] <= (s[4] + s[5] * l0 - s[0]) / (s[2] + s[3] * l0) * s[1] + 0.000001;
                    at[k] = cap;
                } else {
                    at[k] = (s[0] + hp / s[1] * (s[2] + s[3] * level)).min(cap);
                }
            }
            if !known {
                out.cap_unknown += 1;
                continue;
            }
            out.d[i] = if going_up { at[1] - at[0] } else { at[0] - at[1] };
            out.priced += 1;
        }
        out
    }
}

#[derive(Clone)]
pub struct Applied {
    pub t: f64,
    pub short_end: f64,
    pub long_end: f64,
}

impl Lab {
    pub fn window_scales(&self, n: usize, target: usize, l: &MsLine, going_up: bool) -> Scales {
        let a = &self.a;
        let hits = a.actors[target].hits.as_slice();
        let rows = a.report.rows.as_slice();
        let who = a.actors[n].who;
        let mut out = Scales::new(hits.len());
        out.at = vec![[0.0; 23]; hits.len()];
        let given: Vec<String> = if l.a.names.is_empty() { vec![l.a.name.clone()] } else { l.a.names.clone() };
        let names: Vec<String> = given.iter().map(|x| bare_name(x)).collect::<Vec<_>>();
        let stats = l.a.all_stats();
        let d0 = l.a.duration_at.0 * 1000.0;
        let d1 = l.a.duration_at.1 * 1000.0;
        if d0 <= 0.0 || d1 <= 0.0 {
            return out;
        }
        let mut times: Vec<f64> = Vec::new();
        if let Some(x) = &l.a.anchor {
            let Some(spans) = &a.team.events.spans else {
                out.no_spans = true;
                return out;
            };
            for s in spans {
                if !s.stat.is_empty() || bare_name(&s.buff) != x.0 || !a.cast.same(s.holder, who) {
                    continue;
                }
                let t = if x.1 { s.start } else { s.end };
                if t.is_finite() {
                    times.push(t);
                }
            }
        } else if let Some(ids) = &l.a.anchor_ids {
            let mut own = self.dealt.iter().copied().filter(|&i| !rows[i].is_anomaly && a.by(i, who) && ids.contains(&a.keys[i].any_skill)).collect::<Vec<_>>();
            own.sort_by(|&p, &q| up(rows[p].time_sec, rows[q].time_sec));
            let mut last = Map::<usize, f64>::default();
            for &i in &own {
                let id = a.keys[i].any_skill;
                let t = rows[i].ms();
                if if let Some(p) = last.get(&id).copied() { t - p >= USE_GAP } else { true } {
                    times.push(t);
                }
                last.insert(id, t);
            }
        }
        if times.is_empty() {
            return out;
        }
        times.sort_by(|&p, &q| up(p, q));
        out.read = true;
        let mut apps: Vec<Applied> = Vec::new();
        let mut e0 = f64::NEG_INFINITY;
        let mut e1 = f64::NEG_INFINITY;
        for &t in &times {
            e0 = (if l.a.prolong { e0.max(t) } else { t }) + d0;
            e1 = (if l.a.prolong { e1.max(t) } else { t }) + d1;
            apps.push(Applied { t, short_end: e0, long_end: e1 });
        }
        let mut order = (0..hits.len()).collect::<Vec<_>>();
        order.sort_by(|&p, &q| up(rows[hits[p]].time_sec, rows[hits[q]].time_sec));
        let fits = a.matching(&names);
        let named: Vec<Vec<(Logged, bool)>> =
            hits.iter().copied().map(|i| if rows[i].is_anomaly { Vec::new() } else { a.named_terms(i, &fits, &stats, who) }).collect::<Vec<_>>();
        let mut app: Vec<Option<usize>> = vec![None; hits.len()];
        let mut last_at = Map::<String, f64>::default();
        for &i in &order {
            let t = rows[hits[i]].ms();
            for k in 0..apps.len() {
                if apps[k].t <= t + 0.000001 {
                    app[i] = Some(k);
                }
            }
            if !named[i].is_empty() {
                last_at.insert(format!("{}|{}", a.info[hits[i]].who, if let Some(k) = app[i] { format!("{k}") } else { String::new() }), t);
            }
        }
        let mut last_terms = Map::<usize, usize>::default();
        for &i in &order {
            let h = &rows[hits[i]];
            if h.is_anomaly {
                continue;
            }
            let by = a.info[hits[i]].who;
            let t = h.ms();
            if !named[i].is_empty() {
                last_terms.insert(by, i);
            }
            let Some(k) = app[i] else {
                continue;
            };
            let short_end = apps[k].short_end;
            let mut from = i;
            if !going_up {
                if named[i].is_empty() || t <= short_end + 0.000001 {
                    continue;
                }
            } else {
                if !named[i].is_empty() || t <= short_end + 0.000001 || t > apps[k].long_end + 0.000001 {
                    continue;
                }
                if !l.a.prolong && last_at.get(&format!("{by}|{k}")).copied().unwrap_or(f64::NEG_INFINITY) < apps[k].t + d0 - 1000.0 {
                    continue;
                }
                let Some(j) = last_terms.get(&by).copied() else {
                    out.no_amount += 1;
                    continue;
                };
                from = j;
            }
            for x in &named[from] {
                if let Some(at) = a.term_bucket(Logged { stat: x.0.stat, name: x.0.name, value: if going_up { x.0.value } else { -x.0.value } }, x.1, hits[i]) {
                    out.at[i][at.0] += at.1;
                }
            }
            out.priced += 1;
        }
        out
    }
}

#[derive(Clone)]
pub struct VeilReads {
    pub opens: Vec<f64>,
    pub dealt: Vec<usize>,
}

#[derive(Clone)]
pub struct VeilRead {
    pub first: Option<usize>,
    pub v: Option<f64>,
}

impl Hit {
    fn stun_take(&self) -> Option<f64> {
        kv(&self.enemy_stats, "Actor_StunDamageTakeRatio")
    }
}

impl Lab {
    fn veil_reads(&self, n: usize, veil: &str) -> VeilReads {
        let rows = self.a.report.rows.as_slice();
        let mut opens: Vec<f64> = Vec::new();
        if let Some(list) = &self.a.team.events.veil_marks {
            for v in list {
                if v.event == "open" && v.kind == veil && self.a.cast.same(v.caster, self.a.actors[n].who) {
                    opens.push(v.t / 1000.0);
                }
            }
        }
        let mut dealt = self.dealt.clone();
        dealt.sort_by(|&x, &y| up(rows[x].time_sec, rows[y].time_sec));
        VeilReads { opens, dealt }
    }
}

impl VeilReads {
    fn open_before(&self, h: &Hit) -> Option<f64> {
        let mut out: Option<f64> = None;
        for &t in &self.opens {
            if t <= h.time_sec + 0.000000001 {
                out = Some(t);
            }
        }
        out
    }

    pub fn read(&self, rows: &[Hit], target: &str, open: f64) -> VeilRead {
        let mut first: Option<usize> = None;
        let mut stunned: Option<usize> = None;
        for &i in &self.dealt {
            let h = &rows[i];
            if h.target != target || h.stun_take().is_none() {
                continue;
            }
            if first.is_none() && h.time_sec >= open {
                first = Some(i);
            }
            if stunned.is_none() && h.during_stun && h.space_damage_mult.unwrap_or(0.0) <= 1.0 && h.stun_mult.unwrap_or(0.0) > 0.0 {
                stunned = Some(i);
            }
        }
        let mut at: Option<f64> = None;
        if let Some(f) = first
            && let Some(s) = stunned
        {
            at = Some(rows[s].stun_mult.unwrap_or(0.0) - rows[s].stun_take().unwrap_or(0.0) + rows[f].stun_take().unwrap_or(0.0));
        }
        VeilRead { first, v: at }
    }
}

impl Lab {
    pub fn space_scales(&self, n: usize, target: usize, l: &MsLine, going_up: bool) -> Scales {
        let hits = self.a.actors[target].hits.as_slice();
        let rows = self.a.report.rows.as_slice();
        let mut out = Scales::new(hits.len());
        let from = 1.0 + l.a.cap_from;
        let to = 1.0 + l.a.cap_to;
        let reads = self.veil_reads(n, &l.a.veil);
        for i in 0..hits.len() {
            let h = &rows[hits[i]];
            let s = h.space_damage_mult.unwrap_or(0.0);
            if s <= 1.0 || !self.a.by(hits[i], self.a.actors[n].who) {
                continue;
            }
            out.verdict += 1;
            if !going_up {
                if s > from + 0.0001 {
                    out.ln[i] = (from / s).ln();
                    out.priced += 1;
                }
                continue;
            }
            if abs(s - from) > 0.0001 {
                continue;
            }
            let Some(open) = reads.open_before(h) else {
                out.no_open += 1;
                continue;
            };
            let Some(v) = reads.read(rows, &h.target, open).v else {
                out.no_take += 1;
                continue;
            };
            let next = to.min(v);
            if next > from + 0.0001 {
                out.ln[i] = (next / s).ln();
                out.priced += 1;
            }
        }
        out
    }
}

impl Scales {
    pub fn space_notes(&self, source: &str) -> Vec<Note> {
        let mut out: Vec<Note> = Vec::new();
        if self.no_open > 0 {
            out.push(note_of(
                source,
                &format!("{} Verdict hits at the cap: this log has no Veil table, so what each Veil read when it opened is not read: not priced", self.no_open),
            ));
        }
        if self.no_take > 0 {
            out.push(note_of(
                source,
                &format!("{} Verdict hits at the cap: this log's enemy stats do not show the Stun DMG ratio at the Veil's open: not priced", self.no_take),
            ));
        }
        out
    }
}

impl Lab {
    pub fn stun_scales(&self, n: usize, hits: &[usize], l: &MsLine, going_up: bool, read: bool) -> Scales {
        let a = &self.a;
        let rows = a.report.rows.as_slice();
        let me = &a.actors[n];
        let mut out = Scales::new(hits.len());
        out.d = vec![0.0; hits.len()];
        let debuffs = self.dealt.iter().any(|&i| !rows[i].enemy_debuffs.is_empty());
        let stunned_part = if going_up { self.stun_at_patch(n, &l.a.stun) } else { l.a.stun.clone() };
        let shared = l.a.shared_with.iter().any(|x| a.actors.iter().any(|m| m.who != me.who && a.cast.is(m.who, x)));
        let mut win: Option<Vec<bool>> = None;
        if let Some(w) = &l.a.window {
            win = self.stun_window(me.who, w);
            if let Some(on) = &win
                && !w.debuff.is_empty()
                && !on.contains(&true)
            {
                out.empty_window = true;
            }
        }
        for i in 0..hits.len() {
            let row = hits[i];
            let h = &rows[row];
            if !read && h.space_damage_mult.unwrap_or(0.0) > 1.0 {
                continue;
            }
            let mut part = stunned_part.clone();
            if !read && !h.during_stun {
                let Some(p) = &l.a.not_stunned else {
                    continue;
                };
                part = if going_up { self.stun_at_patch(n, p) } else { p.clone() };
            }
            let below = part.below;
            let at = part.at;
            let step = at - below;
            if step == 0.0 {
                continue;
            }
            let inside = if let Some(on) = &win { on[row] } else { false };
            let mut d: f64;
            let mut estimate = false;
            if self.cols.target_names {
                if going_up && !part.name_below.is_empty() && a.target_amount(row, &part.name, &part.stat, me.who).unwrap_or(0.0) > 0.0 {
                    out.already += 1;
                    continue;
                }
                let logged = a
                    .target_amount(row, if going_up && !part.name_below.is_empty() { part.name_below.as_str() } else { part.name.as_str() }, &part.stat, me.who)
                    .unwrap_or(0.0);
                if going_up && below == 0.0 {
                    if logged > 0.0 {
                        out.already += 1;
                        continue;
                    }
                    if win.is_none() {
                        out.no_window += 1;
                        continue;
                    }
                    if !inside {
                        continue;
                    }
                    d = step;
                    estimate = true;
                } else {
                    if logged <= 0.0 {
                        continue;
                    }
                    if part.max_stacks > 0.0 {
                        let each = if going_up { below } else { at };
                        let k = js_round(logged / each);
                        if k < 1.0 || k > part.max_stacks || abs(logged / each - k) > 0.02 {
                            out.odd += 1;
                            continue;
                        }
                        d = k * step;
                    } else {
                        let other = if going_up { at } else { below };
                        if other > 0.0 && abs(logged - other) < 0.001 {
                            out.already += 1;
                            continue;
                        }
                        d = step;
                    }
                    if !going_up {
                        d = -d;
                    }
                }
            } else {
                let own: Option<bool> = if !part.debuff.is_empty() && debuffs && !shared { Some(h.has_debuff(&part.debuff)) } else { None };
                if going_up && below == 0.0 {
                    if own == Some(true) {
                        out.already += 1;
                        continue;
                    }
                    if win.is_none() {
                        out.no_window += 1;
                        continue;
                    }
                    if !inside {
                        continue;
                    }
                } else if let Some(o) = own {
                    if !o {
                        continue;
                    }
                } else if win.is_some() {
                    if !inside {
                        continue;
                    }
                } else {
                    if part.max_stacks > 0.0 {
                        out.no_stacks += 1;
                    } else if shared && !part.debuff.is_empty() {
                        out.shared += 1;
                    } else {
                        out.no_window += 1;
                    }
                    continue;
                }
                if part.max_stacks > 0.0 {
                    out.no_stacks += 1;
                    continue;
                }
                d = if going_up { step } else { -step };
                estimate = true;
            }
            if read {
                out.d[i] = d;
                if estimate {
                    out.estimated += 1;
                }
                continue;
            }
            let m = (if h.during_stun { h.stun_mult } else { h.not_stunned_taken_mult }).unwrap_or(0.0);
            if m <= 0.0 {
                out.no_factor += 1;
                continue;
            }
            if (m + d) / m <= 0.0 {
                continue;
            }
            out.ln[i] = ((m + d) / m).ln();
            out.priced += 1;
            if estimate {
                out.estimated += 1;
            }
        }
        out
    }
}

impl Scales {
    pub fn stun_notes(&self, source: &str, l: &MsLine, notes: bool) -> Vec<Note> {
        let mut out: Vec<Note> = Vec::new();
        let what = l.a.stun.name.as_str();
        if self.no_factor > 0 {
            out.push(note_of(
                source,
                &format!(
                    "{} hits it covers log no Stun multiplier (stun_multiplier{}): not priced",
                    self.no_factor,
                    if l.a.not_stunned.is_some() { " / not_stunned_taken_multiplier" } else { "" }
                ),
            ));
        }
        if self.no_stacks > 0 {
            out.push(note_of(source, &format!("{} hits: this log names no target sources, so the {what} stack count is not read: not priced", self.no_stacks)));
        }
        if self.no_window > 0 {
            out.push(note_of(source, &format!("{} hits: this log cannot read when the target carries {what}: not priced", self.no_window)));
        }
        if self.shared > 0 {
            out.push(note_of(
                source,
                &format!("{} hits: this log names no target sources and a teammate's kit uses the same name ({}): not priced", self.shared, l.a.stun.debuff),
            ));
        }
        if self.odd > 0 {
            out.push(note_of(source, &format!("{} hits log {what} at an amount that is not a whole number of stacks: not priced", self.odd)));
        }
        if self.empty_window
            && let Some(w) = &l.a.window
        {
            out.push(note_of(source, &format!("no hit names {} in enemy_debuffs: its window is not read", w.debuff)));
        }
        if !notes {
            return out;
        }
        if self.already > 0 {
            out.push(note_of(source, &format!("{} hits already log {what} at the value being priced: left as logged", self.already)));
        }
        if self.estimated > 0 {
            out.push(note_of(source, &format!("{} hits priced on the line's window, not on {what} named on the hit (an estimate)", self.estimated)));
        }
        out
    }
}

#[derive(Clone)]
pub struct StunLine {
    pub owner: usize,
    pub k: usize,
    pub at: usize,
    pub up: bool,
}

#[derive(Clone)]
pub struct Verdict {
    pub i: usize,
    pub first: usize,
    pub v: Option<f64>,
}

#[derive(Clone)]
pub struct TeamVerdict {
    pub ln: Vec<f64>,
    pub unread: Vec<Note>,
}

impl Lab {
    pub fn verdict_team(&self, target: usize, priced: &[usize]) -> Option<TeamVerdict> {
        let a = &self.a;
        let rec = self.r.mindscapes.get(&a.actors[target].id)?;
        let mut cap: Option<(usize, usize)> = None;
        for k in 1..7 {
            if let Some(level) = &rec.levels[k] {
                for li in 0..level.lines.len() {
                    if level.lines[li].mode == Mode::SpaceCap {
                        cap = Some((k, li));
                    }
                }
            }
        }
        let (cap_k, cap_li) = cap?;
        let Some(cap_level) = &rec.levels[cap_k] else {
            return None;
        };
        let line = &cap_level.lines[cap_li];
        let mut list: Vec<StunLine> = Vec::new();
        for owner in 0..a.actors.len() {
            let from = a.actors[owner].build.mindscape;
            let to = priced[owner];
            if owner == target || from == to {
                continue;
            }
            let Some(o) = self.r.mindscapes.get(&a.actors[owner].id) else {
                continue;
            };
            for k in o.between(from, to) {
                if let Some(level) = &o.levels[k] {
                    for li in 0..level.lines.len() {
                        if level.lines[li].mode == Mode::StunDmg {
                            list.push(StunLine { owner, k, at: li, up: to > from });
                        }
                    }
                }
            }
        }
        if list.is_empty() {
            return None;
        }
        let rows = a.report.rows.as_slice();
        let hits = a.actors[target].hits.as_slice();
        let from = a.actors[target].build.mindscape;
        let to = priced[target];
        let cap_from = 1.0 + (if from >= cap_k { line.a.cap_to } else { line.a.cap_from });
        let cap_to = 1.0 + (if to >= cap_k { line.a.cap_to } else { line.a.cap_from });
        let own: Vec<f64> = if (from >= cap_k) != (to >= cap_k) { self.space_scales(target, target, line, to > from).ln } else { vec![0.0; hits.len()] };
        let reads = self.veil_reads(target, &line.a.veil);
        let mut out = TeamVerdict { ln: vec![0.0; hits.len()], unread: Vec::new() };
        let mut verdicts: Vec<Verdict> = Vec::new();
        let mut no_open = 0;
        let mut no_take = 0;
        for i in 0..hits.len() {
            let h = &rows[hits[i]];
            if h.space_damage_mult.unwrap_or(0.0) <= 1.0 || !a.by(hits[i], a.actors[target].who) {
                continue;
            }
            let Some(open) = reads.open_before(h) else {
                no_open += 1;
                continue;
            };
            let r = reads.read(rows, &h.target, open);
            let Some(first) = r.first else {
                no_take += 1;
                continue;
            };
            verdicts.push(Verdict { i, first, v: r.v });
        }
        let mut d: Vec<f64> = vec![0.0; verdicts.len()];
        for x in &list {
            if let Some(o) = self.r.mindscapes.get(&a.actors[x.owner].id)
                && let Some(level) = &o.levels[x.k]
            {
                let l = &level.lines[x.at];
                let r = self.stun_scales(x.owner, &verdicts.iter().map(|v| v.first).collect::<Vec<_>>(), l, x.up, true);
                for j in 0..d.len() {
                    d[j] += r.d[j];
                }
                for u in r.stun_notes(
                    &format!("{}: M{}{}", a.cast.names[a.actors[x.owner].who], x.k, if l.id.is_empty() { String::new() } else { format!(" {}", l.id) }),
                    l,
                    true,
                ) {
                    out.unread.push(note_of(&u.source, &format!("her Verdict hits: {}", u.why)));
                }
            }
        }
        for j in 0..verdicts.len() {
            if d[j] == 0.0 {
                continue;
            }
            let x = &verdicts[j];
            let s = rows[hits[x.i]].space_damage_mult.unwrap_or(0.0);
            let v = if s < cap_from - 0.0001 { Some(s) } else { x.v };
            let Some(now) = v else {
                no_take += 1;
                continue;
            };
            let next = cap_to.min(now + d[j]);
            let alone = s * own[x.i].exp();
            if next > 0.0 && alone > 0.0 {
                out.ln[x.i] = (next / alone).ln();
            }
        }
        let source = format!("{}: Verdict", a.cast.names[a.actors[target].who]);
        if no_open > 0 {
            out.unread.push(note_of(
                &source,
                &format!("{no_open} Verdict hits: this log has no Veil table, so a teammate's Stun DMG line at each Veil's open is not read: not priced"),
            ));
        }
        if no_take > 0 {
            out.unread.push(note_of(&source, &format!("{no_take} Verdict hits: this log's enemy stats do not show the Stun DMG ratio at the Veil's open: a teammate's Stun DMG line is not priced on them")));
        }
        Some(out)
    }
}
