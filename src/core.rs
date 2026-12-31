use crate::*;

pub const POTENTIAL_MAX: usize = 6;

#[derive(Clone)]
pub struct KitPair {
    pub e: KitEffect,
    pub old: Option<KitEffect>,
    pub new: Option<KitEffect>,
    pub changed: bool,
}

impl KitPair {
    pub fn effective_old(&self) -> Option<&KitEffect> {
        if self.changed
            && self.old.is_some()
            && let Some(x) = &self.new
            && x.by_mindscape
        {
            return Some(x);
        }
        self.old.as_ref()
    }
}

#[derive(Clone)]
pub struct KitLog {
    pub names: Vec<bool>,
    pub stats: Vec<bool>,
    pub shred: bool,
}

#[derive(Clone, Copy)]
pub struct Resources {
    pub er: f64,
    pub am: f64,
    pub impact: f64,
}

#[derive(Clone)]
pub struct Inputs {
    pub old: [Option<f64>; 20],
    pub new: [Option<f64>; 20],
    pub screen: [f64; 3],
}

impl KitInput {
    pub fn at(self) -> usize {
        match self {
            KitInput::None => 0,
            KitInput::CritRate => 1,
            KitInput::CritDmg => 2,
            KitInput::PenRatio => 3,
            KitInput::Ap => 4,
            KitInput::Am => 5,
            KitInput::Impact => 6,
            KitInput::Atk => 7,
            KitInput::Def => 8,
            KitInput::Hp => 9,
            KitInput::Sheer => 10,
            KitInput::Mate => 11,
            KitInput::InitCritRate => 12,
            KitInput::InitCritDmg => 13,
            KitInput::InitPen => 14,
            KitInput::InitEr => 15,
            KitInput::InitAm => 16,
            KitInput::InitAtk => 17,
            KitInput::InitHp => 18,
            KitInput::InitDef => 19,
        }
    }
}

impl KitEffect {
    pub fn value(&self, input: Option<f64>) -> Option<f64> {
        let x = input?;
        if !x.is_finite() {
            return None;
        }
        if let Some(m) = self.at_least
            && x < m - 0.000000001
        {
            return Some(self.below);
        }
        let steps = (x - self.above).max(0.0) / self.per;
        let mut v = self.flat + self.rate * (if self.whole_steps { (steps + 0.000000001).floor() } else { steps });
        if let Some(c) = self.cap {
            v = v.min(c);
        }
        Some(v * self.multiplier)
    }

    pub fn uncapped(&self, input: Option<f64>) -> f64 {
        let mut x = self.clone();
        x.cap = None;
        x.value(input).unwrap_or(0.0)
    }

    pub fn input_at(&self, value: f64, scale: f64, fallback: Option<f64>) -> Option<f64> {
        let m = self.multiplier * scale;
        if !value.is_finite() || m <= 0.0 || self.rate <= 0.0 {
            return fallback;
        }
        let u = value / m;
        if let Some(c) = self.cap
            && u >= c - 0.000000001
        {
            let at = self.above + self.per * (c - self.flat) / self.rate;
            return Some(if let Some(f) = fallback { at.max(f) } else { at });
        }
        if u <= self.flat + 0.000000001 {
            return Some(if let Some(f) = fallback { self.above.min(f) } else { self.above });
        }
        let x = self.above + self.per * (u - self.flat) / self.rate;
        if let Some(m) = self.at_least
            && x < m - 0.000000001
        {
            fallback
        } else {
            Some(x)
        }
    }

    pub fn is_hit_output(&self) -> bool {
        match self.output.as_str() {
            "damageMult" | "anomalyCritRate" | "stunDmg" => true,
            _ => false,
        }
    }
}

fn stat_keys(output: &str) -> Option<Vec<String>> {
    let text = match output {
        "flatAtk" => "BaseAttackDelta",
        "atkPct" => "BaseAttackRatio",
        "flatDef" => "DefenceDelta",
        "flatSheer" => "SkipDefAttackDelta",
        "penRatio" => "PenRatio PenetrationRatio",
        "flatPen" => "PenetrationDelta",
        "critRate" => "CriticalDelta",
        "critDmg" => "CriticalDamageRatioDelta",
        "dmgBonus" => {
            "AddedDamageRatio AddedBuffDamageRatio AddedDamageRatio_Physical AddedDamageRatio_Fire AddedDamageRatio_Ice AddedDamageRatio_Frost AddedDamageRatio_Electric AddedDamageRatio_Ether AddedDamageRatio_Wind"
        }
        "anomDmg" | "disorderDmg" => "BuffDamageRatio",
        "ap" => "ElementMysteryDelta ElementMystery",
        "defShred" => "DefenceRatio",
        "laceration" => "SharpCriticalDamage",
        "windTaken" => "WindDirectDamageTakeRatio",
        "anomalyCritRate" => "BuffCriticalDelta",
        "baseFlat" => "DisorderDamageDelta AddedAttackDelta",
        _ => {
            return None;
        }
    };
    Some(text.split(" ").map(|s| s.to_string()).collect::<Vec<_>>())
}
impl Analysis {
    pub fn kit_log(&self, e: &KitEffect, who: usize) -> Option<KitLog> {
        if e.logs.is_empty() {
            return None;
        }
        let keys = stat_keys(&e.output);
        Some(KitLog {
            names: self
                .sources
                .names
                .iter()
                .map(|n| {
                    e.logs.iter().any(|l| n.text.starts_with(l))
                        && (if let Some(c) = n.caster { self.cast.names[c] == "default modifier" || self.cast.same(c, who) } else { true })
                })
                .collect::<Vec<_>>(),
            stats: self.sources.stats.iter().map(|s| if let Some(k) = &keys { k.iter().any(|it| it == &s.text) } else { true }).collect::<Vec<_>>(),
            shred: e.output == "defShred",
        })
    }

    pub fn logged_kit(&self, log: &Option<KitLog>, i: usize) -> Option<f64> {
        let Some(k) = log else {
            return None;
        };
        let mut sum: f64 = 0.0;
        let mut seen = false;
        if !k.shred {
            for t in &self.sources.lists[self.sources.own[i]] {
                if k.names[t.name] && k.stats[t.stat] {
                    sum += t.value;
                    seen = true;
                }
            }
        }
        for t in &self.sources.hit[i] {
            if k.names[t.name] && k.stats[t.stat] {
                sum += if k.shred { -t.value } else { t.value };
                seen = true;
            }
        }
        if seen { Some(sum) } else { None }
    }

    pub fn kit_spans(&self, e: &KitEffect, who: usize, hits: &[usize]) -> Option<Vec<f64>> {
        let Some(spans) = &self.team.events.spans else {
            return None;
        };
        if e.logs.is_empty() {
            return None;
        }
        let ok = self
            .team
            .events
            .buffs
            .iter()
            .map(|b| e.logs.iter().any(|l| b.modifier.starts_with(l)) && (b.caster.is_none() || self.is_caster(b.caster, who)))
            .collect::<Vec<_>>();
        let mut rows = spans.iter().filter(|&s| ok[s.n]).cloned().collect::<Vec<_>>();
        if rows.is_empty() {
            return None;
        }
        if rows.iter().any(|s| s.stat.is_empty()) {
            rows.retain(|s| s.stat.is_empty());
        }
        let mut out: Vec<f64> = Vec::new();
        for &i in hits {
            let t = self.report.rows[i].ms();
            let unit = self.info[i].who;
            let foe = self.cast.known(&self.report.rows[i].target);
            let mut k: f64 = 0.0;
            for s in &rows {
                if s.start <= t + 0.000001
                    && t < s.end - 0.000001
                    && (self.cast.same(s.holder, unit) || (if let Some(f) = foe { self.cast.same(s.holder, f) } else { false }))
                {
                    k += 1.0;
                }
            }
            out.push(k);
        }
        Some(out)
    }
}

fn anomaly_attr(category: &str) -> Attr {
    match category.to_lowercase().as_str() {
        "burn" => Attr::Fire,
        "shock" => Attr::Electric,
        "assault" => Attr::Physical,
        "shatter" => Attr::Ice,
        "corruption" => Attr::Ether,
        "windswept" => Attr::Wind,
        _ => Attr::Unset,
    }
}
impl Analysis {
    pub fn reaches_element(&self, want: &[Attr], i: usize) -> bool {
        let mut el = self.info[i].attr.on_hit(self.info[i].agent);
        if self.info[i].attr == Attr::Unset && self.report.rows[i].is_anomaly {
            let named = anomaly_attr(&self.report.rows[i].category);
            if named != Attr::Unset {
                el = named;
            }
        }
        want.iter().any(|&w| w.reaches(el))
    }

    pub fn direct_times(&self, hits: &[usize]) -> Vec<f64> {
        let mut out = hits.iter().copied().filter(|&i| !self.report.rows[i].is_anomaly).map(|i| self.report.rows[i].time_sec).collect::<Vec<_>>();
        out.sort_by(|&x, &y| up(x, y));
        out
    }

    pub fn kit_hit(&self, reach: &Option<KitHits>, i: usize, times: &Option<Vec<f64>>) -> bool {
        let Some(f) = reach else {
            return true;
        };
        let h = &self.report.rows[i];
        if let Some(sec) = f.after_owner_hit {
            let mut near_one = false;
            if let Some(list) = times {
                near_one = list.iter().any(|&s| s <= h.time_sec + 0.000001 && h.time_sec - s <= sec + 0.000001);
            }
            if !near_one {
                return false;
            }
        }
        if !f.category.is_empty() && !h.has_any_skill_type(&f.category) {
            return false;
        }
        if !f.element.is_empty() && !self.reaches_element(&f.element, i) {
            return false;
        }
        if let Some(s) = f.during_stun
            && s != h.during_stun
        {
            return false;
        }
        if !f.ability.is_empty() && !h.ability.to_lowercase().contains(&f.ability.to_lowercase()) {
            return false;
        }
        if !f.tag.is_empty() && !has_tag(&h.tags, &f.tag) {
            return false;
        }
        if !f.skill_ids.is_empty() && !f.skill_ids.iter().any(|it| it == &h.skill_key()) {
            return false;
        }
        if let Some(r) = f.refringed
            && (h.is_anomaly && h.unnamed_bonus_mult.unwrap_or(0.0) > 1.000001) != r
        {
            return false;
        }
        if let Some(p) = f.polarity
            && (if let Some(r) = h.disorder_ratio { r < 1.0 - 0.000001 } else { false }) != p
        {
            return false;
        }
        true
    }
}

impl Actor {
    pub fn played_potential(&self, r: &Registry) -> usize {
        if let Some(p) = self.build.potential {
            return POTENTIAL_MAX.min(p.max(0.0) as usize);
        }
        if let Some(unlocked) = r.late_potential.get(&self.id).copied()
            && !unlocked
        {
            return 0;
        }
        POTENTIAL_MAX
    }
}

impl Choice {
    pub fn priced_potential(&self) -> Option<usize> {
        self.potential.map(|p| POTENTIAL_MAX.min(p))
    }
}

impl Registry {
    #[cfg(feature = "mindscapes")]
    pub fn priced_mindscape(&self, m: &Actor, c: &Option<Choice>) -> usize {
        if let Some(x) = c
            && let Some(k) = x.mindscape
            && self.mindscapes.contains_key(&m.id)
        {
            return k.min(6);
        }
        m.build.mindscape
    }

    #[cfg(not(feature = "mindscapes"))]
    pub fn priced_mindscape(&self, m: &Actor, _c: &Option<Choice>) -> usize {
        m.build.mindscape
    }
}

pub fn older(a: (usize, usize, usize), b: (usize, usize, usize)) -> bool {
    if a.0 != b.0 {
        return a.0 < b.0;
    }
    if a.1 != b.1 {
        return a.1 < b.1;
    }
    a.2 < b.2
}
impl Analysis {
    fn patch_fits(&self, e: &KitEffect) -> bool {
        if e.min_patch.is_empty() && e.max_patch.is_empty() {
            return true;
        }
        let Some(played) = version_of(&self.report.game_version) else {
            return e.min_patch.is_empty();
        };
        if let Some(v) = version_of(&e.min_patch)
            && older(played, v)
        {
            return false;
        }
        if let Some(v) = version_of(&e.max_patch)
            && older(v, played)
        {
            return false;
        }
        true
    }
}

impl Hit {
    pub fn takes_windswept(&self) -> bool {
        !self.is_anomaly && self.windswept_taken_mult.unwrap_or(0.0) > 1.000001
    }
}

impl Analysis {
    pub fn target_amount(&self, i: usize, name: &str, stat: &str, who: usize) -> Option<f64> {
        let mut sum: Option<f64> = None;
        for t in &self.sources.lists[self.sources.target[i]] {
            if self.sources.stats[t.stat].text != stat || self.sources.names[t.name].root != name {
                continue;
            }
            if let Some(c) = self.sources.names[t.name].caster
                && !self.cast.same(c, who)
            {
                continue;
            }
            sum = Some(sum.unwrap_or(0.0) + t.value);
        }
        sum
    }

    pub fn kit_effects(&self, r: &Registry, n: usize, mindscape: usize, timeline: bool, potential: usize) -> Vec<KitEffect> {
        let me = &self.actors[n];
        let Some(kit) = r.kits.get(&me.id) else {
            return Vec::new();
        };
        let own = me.element.base();
        let mut anomalies = 0;
        for m in &self.actors {
            if m.class == Class::Anomaly {
                anomalies += 1;
            }
        }
        let mut out: Vec<KitEffect> = Vec::new();
        for e in &kit.effects {
            if e.timeline.is_empty() == timeline || mindscape < e.min_mindscape || mindscape > e.max_mindscape || !self.patch_fits(e) {
                continue;
            }
            if let Some(p) = e.min_potential
                && potential < p
            {
                continue;
            }
            if let Some(p) = e.max_potential
                && potential > p
            {
                continue;
            }
            if e.alone_in_attribute || e.shared_attribute {
                let mut shared = false;
                for m in 0..self.actors.len() {
                    shared = shared || (m != n && self.actors[m].element.base() == own);
                }
                if (e.alone_in_attribute && shared) || (e.shared_attribute && !shared) {
                    continue;
                }
            }
            if !e.mate_class.is_empty() {
                let mut has = false;
                for m in 0..self.actors.len() {
                    if m == n {
                        continue;
                    }
                    has =
                        has || e.mate_class.contains(&self.actors[m].class) || (e.mate_attribute && own != Attr::Unset && self.actors[m].element.base() == own);
                }
                if !has && e.output == "windTaken" && !e.logs.is_empty() {
                    for i in 0..self.report.rows.len() {
                        let h = &self.report.rows[i];
                        has = has
                            || (h.ours && h.takes_windswept() && self.target_amount(i, &e.logs[0], "WindDirectDamageTakeRatio", me.who).unwrap_or(0.0) > 0.0);
                    }
                }
                if !has {
                    continue;
                }
            }
            let mut x = e.clone();
            if !e.by_anomaly_count.is_empty() {
                x.rate = e.by_anomaly_count[anomalies.min(e.by_anomaly_count.len() - 1)];
            }
            out.push(x);
        }
        out
    }
}

impl KitEffect {
    fn same_shape(&self, x: &KitEffect) -> bool {
        self.scope == x.scope && self.logs == x.logs && self.output == x.output && self.input == x.input && self.hits == x.hits
    }
}

impl Analysis {
    pub fn kit_pairs(&self, r: &Registry, n: usize, choice: &Option<Choice>) -> Vec<KitPair> {
        let me = &self.actors[n];
        let ms0 = me.build.mindscape;
        let pl0 = me.played_potential(r);
        let ms1 = r.priced_mindscape(me, choice);
        let pl1 = if let Some(c) = choice { c.priced_potential().unwrap_or(pl0) } else { pl0 };
        let old = self.kit_effects(r, n, ms0, false, pl0);
        if ms0 == ms1 && pl0 == pl1 {
            return old.iter().map(|e| KitPair { e: e.clone(), old: Some(e.clone()), new: Some(e.clone()), changed: false }).collect::<Vec<_>>();
        }
        let new = self.kit_effects(r, n, ms1, false, pl1);
        let mut out: Vec<KitPair> = Vec::new();
        for e in &old {
            for x in &new {
                if x.id == e.id {
                    out.push(KitPair { e: x.clone(), old: Some(e.clone()), new: Some(x.clone()), changed: false });
                }
            }
        }
        let mut added = new.iter().filter(|&x| !old.iter().any(|e| e.id == x.id)).cloned().collect::<Vec<_>>();
        for e in &old {
            if new.iter().any(|x| x.id == e.id) {
                continue;
            }
            let k = added.iter().position(|x| x.same_shape(e)).unwrap_or(added.len());
            if k < added.len() {
                let x = added[k].clone();
                added.retain(|y| y.id != x.id);
                out.push(KitPair { e: x.clone(), old: Some(e.clone()), new: Some(x), changed: true });
            } else {
                out.push(KitPair { e: e.clone(), old: Some(e.clone()), new: None, changed: true });
            }
        }
        for x in &added {
            out.push(KitPair { e: x.clone(), old: None, new: Some(x.clone()), changed: true });
        }
        out.retain(|p| (p.old.is_some() && p.new.is_some()) || !p.e.from_mindscape_model || (p.old.is_none() && p.e.up_uncrit));
        out
    }
}

impl Registry {
    pub fn resources(&self, b: &Build) -> Option<Resources> {
        let base = self.agents.get(&b.agent)?;
        let mut er_pct: f64 = 0.0;
        let mut am_pct: f64 = 0.0;
        let mut impact_pct: f64 = 0.0;
        let mut am_flat: f64 = 0.0;
        let mut add = |stat: &str, value: f64| match stat {
            "er" => er_pct += value,
            "amPct" => am_pct += value,
            "am" => {
                if value > 1.5 {
                    am_flat += value;
                } else {
                    am_pct += value;
                }
            }
            "impactPct" => impact_pct += value,
            _ => {}
        };
        for m in b.mains {
            if let Some(x) = self.main_bonus(m) {
                add(&x.stat, x.value);
            }
        }
        for id in b.sets() {
            if let Some(d) = self.discs.get(&id) {
                for l in &d.two {
                    if l.trigger.is_none() && !l.conditional {
                        add(&l.stat, l.value);
                    }
                }
            }
        }
        if let Some(e) = self.engines.get(&b.engine)
            && let Some(x) = &e.advanced
        {
            add(&x.stat, x.value);
        }
        let mut regen = base.energy_regen;
        if let Some(old) = base.old_regen
            && let Some(p) = self.played
            && !older(base.old_until, p)
        {
            regen = old;
        }
        Some(Resources { er: regen * (1.0 + er_pct), am: base.mastery * (1.0 + am_pct) + am_flat, impact: base.impact * (1.0 + impact_pct) })
    }
}

pub fn middle(mut v: Vec<f64>) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(|&a, &b| up(a, b));
    Some(v[v.len() / 2])
}
pub fn found(list: &[Option<f64>]) -> Vec<f64> {
    list.iter().copied().flatten().collect::<Vec<_>>()
}
pub fn least(list: &[Option<f64>]) -> Option<f64> {
    let mut out: Option<f64> = None;
    for &x in list {
        if let Some(v) = x
            && (out.is_none() || v < out.unwrap_or(0.0))
        {
            out = Some(v);
        }
    }
    out
}
fn hundredth(v: Option<f64>) -> Option<f64> {
    v.map(|x| x / 100.0)
}
pub fn plus(v: Option<f64>, d: f64) -> Option<f64> {
    v.map(|x| x + d)
}
impl Analysis {
    pub fn own_hits(&self, n: usize) -> Vec<usize> {
        let me = &self.actors[n];
        let own = self.step_series(&me.hits, me.who);
        if own.is_empty() { me.hits.iter().copied().filter(|&i| !self.report.rows[i].is_anomaly).collect::<Vec<_>>() } else { own }
    }
}

#[derive(Clone)]
pub struct PlayedInputs {
    pub at: [Option<f64>; 20],
    pub combat_atk: f64,
}

impl Analysis {
    pub fn played_inputs(&self, r: &Registry, n: usize, w: &Worn) -> PlayedInputs {
        let me = &self.actors[n];
        let rows = self.report.rows.as_slice();
        let own = self.own_hits(n);
        let mut out: [Option<f64>; 20] = [None; 20];
        if let Some(x) = r.resources(&me.build) {
            out[KitInput::InitEr.at()] = Some(x.er);
            out[KitInput::InitAm.at()] = Some(x.am);
        }
        let mut first: Option<usize> = None;
        for &i in &own {
            if rows[i].pen_ratio_pct.is_none() {
                continue;
            }
            if first.is_none() || rows[i].ms() < rows[first.unwrap_or(0)].ms() {
                first = Some(i);
            }
        }
        let start = &me.start;
        let mut pen: Option<f64> = None;
        if let Some(i) = first {
            pen = rows[i].pen_ratio_pct;
        } else if let Some(s) = *start {
            pen = s.pen_ratio;
        }
        if pen.is_none() {
            pen = least(&me.hits.iter().copied().map(|i| rows[i].pen_ratio_pct).collect::<Vec<_>>());
        }
        out[KitInput::InitPen.at()] = hundredth(pen);
        let shown: [Option<f64>; 3] = if w.known { [Some(w.screen[0]), Some(w.screen[1]), Some(w.screen[2])] } else { [None, None, None] };
        if let Some(s) = *start {
            out[KitInput::InitAtk.at()] = s.atk;
            out[KitInput::InitHp.at()] = s.hp;
            out[KitInput::InitDef.at()] = s.def;
            out[KitInput::InitCritRate.at()] = hundredth(s.crit_rate);
            out[KitInput::InitCritDmg.at()] = hundredth(s.crit_dmg);
        } else {
            out[KitInput::InitAtk.at()] = shown[0];
            out[KitInput::InitHp.at()] = shown[1];
            out[KitInput::InitDef.at()] = shown[2];
            out[KitInput::InitCritRate.at()] = hundredth(least(&me.hits.iter().copied().map(|i| rows[i].crit_rate_pct).collect::<Vec<_>>()));
            out[KitInput::InitCritDmg.at()] = hundredth(least(&me.hits.iter().copied().map(|i| rows[i].crit_dmg_pct).collect::<Vec<_>>()));
        }
        out[KitInput::Atk.at()] = middle(found(&own.iter().copied().map(|i| rows[i].atk).collect::<Vec<_>>()));
        out[KitInput::CritRate.at()] = hundredth(middle(found(&own.iter().copied().map(|i| rows[i].crit_rate_pct).collect::<Vec<_>>())));
        out[KitInput::CritDmg.at()] = hundredth(middle(found(&own.iter().copied().map(|i| rows[i].crit_dmg_pct).collect::<Vec<_>>())));
        out[KitInput::PenRatio.at()] = hundredth(middle(found(&own.iter().copied().map(|i| rows[i].pen_ratio_pct).collect::<Vec<_>>())));
        out[KitInput::Ap.at()] = middle(found(&own.iter().copied().map(|i| rows[i].anomaly_proficiency).collect::<Vec<_>>()));
        out[KitInput::Am.at()] = middle(found(&own.iter().copied().map(|i| rows[i].anomaly_mastery).collect::<Vec<_>>()));
        out[KitInput::Sheer.at()] = middle(found(&own.iter().copied().map(|i| rows[i].sheer_force).collect::<Vec<_>>()));
        let mut is_own = Set::<usize>::default();
        for &i in &own {
            let _ = is_own.insert(i);
        }
        let impacts = self.live_impacts(&me.hits);
        out[KitInput::Impact.at()] = middle(found(&(0..me.hits.len()).filter(|&k| is_own.contains(&me.hits[k])).map(|k| impacts[k]).collect::<Vec<_>>()));
        PlayedInputs { at: out, combat_atk: middle(own.iter().copied().map(|i| self.combat[i][0]).collect::<Vec<_>>()).unwrap_or(0.0) }
    }
}

impl Registry {
    pub fn inputs(&self, b: &Build, w: &Worn, played: &PlayedInputs, next: &Option<(Build, Worn)>) -> Inputs {
        let next = next.as_ref().map(|(b, c)| (b, c.screen, c.shown_all()));
        self.inputs_of(b, w, played, next)
    }

    pub fn inputs_of(&self, b: &Build, w: &Worn, played: &PlayedInputs, next: Option<(&Build, [f64; 3], [f64; 4])>) -> Inputs {
        let mut io = Inputs { old: played.at, new: played.at, screen: [0.0, 0.0, 0.0] };
        let Some((build, screen, shown)) = next else {
            return io;
        };
        for k in 0..3 {
            io.screen[k] = screen[k] - w.screen[k];
        }
        let was = w.shown_all();
        let d: [f64; 4] = std::array::from_fn(|k| shown[k] - was[k]);
        let r0 = self.resources(b);
        let r1 = self.resources(build);
        let moves = [
            (KitInput::InitAtk, io.screen[0]),
            (KitInput::InitHp, io.screen[1]),
            (KitInput::InitDef, io.screen[2]),
            (KitInput::InitCritRate, d[0]),
            (KitInput::InitCritDmg, d[1]),
            (KitInput::Atk, io.screen[0] * (1.0 + played.combat_atk)),
            (KitInput::CritRate, d[0]),
            (KitInput::CritDmg, d[1]),
            (KitInput::PenRatio, d[2]),
            (KitInput::Ap, d[3]),
            (KitInput::InitPen, d[2]),
            (KitInput::Sheer, 0.3 * io.screen[0] + 0.1 * io.screen[1]),
        ];
        for &m in &moves {
            io.new[m.0.at()] = plus(io.old[m.0.at()], m.1);
        }
        if let Some(q) = r1 {
            io.new[KitInput::InitEr.at()] = Some(q.er);
            io.new[KitInput::InitAm.at()] = Some(q.am);
            if let Some(p) = r0 {
                io.new[KitInput::Am.at()] = plus(io.old[KitInput::Am.at()], q.am - p.am);
                io.new[KitInput::Impact.at()] = plus(io.old[KitInput::Impact.at()], q.impact - p.impact);
            }
        }
        io
    }
}

impl Analysis {
    pub fn logged_anomaly_crit(&self, reach: &Option<KitHits>, hits: &[usize], times: &Option<Vec<f64>>) -> Option<f64> {
        let mut out: Option<f64> = None;
        for &i in hits {
            let m = self.report.rows[i].anomaly_crit_mult.unwrap_or(0.0);
            if m > 1.0 && (out.is_none() || m - 1.0 > out.unwrap_or(0.0)) && self.kit_hit(reach, i, times) {
                out = Some(m - 1.0);
            }
        }
        out
    }
}

impl KitEffect {
    pub fn hit_ratio(&self, old: f64, new: f64, crit_dmg: Option<f64>, shift: f64, h: &Hit) -> f64 {
        match self.output.as_str() {
            "damageMult" => {
                if old > 0.0 {
                    new / old
                } else {
                    1.0
                }
            }
            "stunDmg" => {
                let m = if h.during_stun { h.stun_mult.unwrap_or(0.0) } else { 0.0 };
                if m > 0.0 && m + new - old > 0.0 { (m + new - old) / m } else { 1.0 }
            }
            "anomalyCritRate" => {
                let cd = crit_dmg.unwrap_or(self.crit_dmg);
                let was = 1.0 + clamp01(old) * cd;
                if was > 0.0 { (1.0 + clamp01(new) * (cd + shift)) / was } else { 1.0 }
            }
            _ => 1.0,
        }
    }
}

#[derive(Clone)]
pub struct StackState {
    pub k: f64,
    pub last: f64,
    pub p: f64,
}

fn put_state(list: &mut Vec<StackState>, k: f64, last: f64, p: f64) {
    if p <= 0.0 {
        return;
    }
    for s in list.iter_mut() {
        if s.k == k && s.last == last {
            s.p += p;
            return;
        }
    }
    list.push(StackState { k, last, p });
}
impl KitEffect {
    fn gain_on(&self, h: &Hit) -> f64 {
        let id = h.skill_key();
        for g in &self.gains {
            if (!h.skill_id.is_empty() && g.skill_ids.iter().any(|it| it == &id)) || (!g.tag.is_empty() && has_tag(&h.tags, &g.tag)) {
                return g.stacks;
            }
        }
        0.0
    }
}

impl Analysis {
    pub fn crit_stack_shift(&self, e: &KitEffect, hits: &[usize], shift: &[Option<f64>]) -> Vec<f64> {
        let mut out: Vec<f64> = vec![0.0; hits.len()];
        if !shift.iter().any(|&d| d.unwrap_or(0.0) != 0.0) {
            return out;
        }
        let rows = self.report.rows.as_slice();
        let reach = hits.iter().copied().map(|i| !rows[i].skill_id.is_empty() && e.reach_ids.iter().any(|it| it == &rows[i].skill_id)).collect::<Vec<_>>();
        let gain = hits.iter().copied().map(|i| e.gain_on(&rows[i])).collect::<Vec<_>>();
        let mut order = (0..hits.len()).filter(|&k| !rows[hits[k]].is_anomaly && (reach[k] || gain[k] != 0.0)).collect::<Vec<_>>();
        order.sort_by(|&x, &y| up(rows[hits[x]].time_sec, rows[hits[y]].time_sec));
        let column: Option<(Column, f64)> = if let Some(b) = e.crit_stat { step_column(b, 0.0) } else { None };
        let mut seconds = if e.durations.is_empty() { f64::INFINITY } else { e.durations[0] };
        if e.durations.len() > 1
            && let Some(c) = column
        {
            let mut best: Option<usize> = None;
            for &d in &e.durations {
                let mut k: f64 = 0.0;
                let mut last = f64::NEG_INFINITY;
                let mut before_v: Option<f64> = None;
                let mut steps = 0;
                for &j in &order {
                    let h = &rows[hits[j]];
                    if h.time_sec - last > d {
                        k = 0.0;
                    }
                    if reach[j]
                        && let Some(v) = h.column(c.0)
                    {
                        let left = js_round((v - e.per_stack * 100.0 * k) * 10.0) / 10.0;
                        if let Some(p) = before_v
                            && p != left
                        {
                            steps += 1;
                        }
                        before_v = Some(left);
                    }
                    if gain[j] != 0.0 && h.crit {
                        k = e.max_stacks.min(k + gain[j]);
                        last = h.time_sec;
                    }
                }
                if best.is_none() || steps < best.unwrap_or(0) {
                    best = Some(steps);
                    seconds = d;
                }
            }
        }
        for now in [false, true] {
            let mut dist: Vec<StackState> = vec![StackState { k: 0.0, last: -1.0, p: 1.0 }];
            for &j in &order {
                let h = &rows[hits[j]];
                let mut live: Vec<StackState> = Vec::new();
                for s in &dist {
                    if s.k > 0.0 && h.time_sec - s.last > seconds {
                        put_state(&mut live, 0.0, -1.0, s.p);
                    } else {
                        put_state(&mut live, s.k, s.last, s.p);
                    }
                }
                dist = live;
                if reach[j] {
                    let mut mean: f64 = 0.0;
                    for s in &dist {
                        mean += s.p * s.k;
                    }
                    out[j] += if now { mean } else { -mean };
                }
                if gain[j] == 0.0 {
                    continue;
                }
                let mut pc: f64 = if h.crit { 1.0 } else { 0.0 };
                if let Some(p) = h.crit_rate_pct {
                    pc = clamp01(p / 100.0 + (if now { shift[j].unwrap_or(0.0) } else { 0.0 }));
                }
                let mut next: Vec<StackState> = Vec::new();
                for s in &dist {
                    put_state(&mut next, s.k, s.last, s.p * (1.0 - pc));
                    put_state(&mut next, e.max_stacks.min(s.k + gain[j]), h.time_sec, s.p * pc);
                }
                dist = next;
            }
        }
        (0..hits.len()).map(|k| if reach[k] && !rows[hits[k]].is_anomaly { e.per_stack * out[k] } else { 0.0 }).collect::<Vec<_>>()
    }
}
