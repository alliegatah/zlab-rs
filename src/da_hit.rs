use crate::*;

#[derive(Clone, Default)]
pub struct DaAsk {
    pub season: String,
    pub boss: String,
    pub card: String,
    pub stacks: Option<f64>,
    pub stall: f64,
    pub estimates: Vec<Given>,
}

#[derive(Clone, Serialize)]
pub struct FullStrength {
    pub source: String,
    pub stat: String,
    pub value: f64,
    pub bound: String,
    pub why: String,
}

#[derive(Clone, Copy)]
pub struct DaAdds {
    pub dmg: f64,
    pub anomaly_dmg: f64,
    pub crit_rate: f64,
    pub crit_dmg: f64,
    pub anomaly_crit_rate: f64,
    pub anomaly_crit_dmg: f64,
    pub atk_pct: f64,
    pub flat_atk: f64,
    pub hp_pct: f64,
    pub flat_hp: f64,
    pub def_pct: f64,
    pub flat_def: f64,
    pub flat_sheer: f64,
    pub def_shred: f64,
    pub pen_ratio: f64,
    pub flat_pen: f64,
    pub res_shred: f64,
    pub stun: f64,
    pub not_stun: f64,
    pub unique: f64,
    pub final_dmg: f64,
    pub wind: f64,
    pub taken: f64,
    pub refringe: f64,
    pub ap: f64,
    pub laceration: f64,
    pub sharp: f64,
    pub sheer: f64,
    pub enemy_def: f64,
    pub boss_res: f64,
}

impl Default for DaAdds {
    fn default() -> Self {
        DaAdds {
            dmg: 0.0,
            anomaly_dmg: 0.0,
            crit_rate: 0.0,
            crit_dmg: 0.0,
            anomaly_crit_rate: 0.0,
            anomaly_crit_dmg: 0.0,
            atk_pct: 0.0,
            flat_atk: 0.0,
            hp_pct: 0.0,
            flat_hp: 0.0,
            def_pct: 0.0,
            flat_def: 0.0,
            flat_sheer: 0.0,
            def_shred: 0.0,
            pen_ratio: 0.0,
            flat_pen: 0.0,
            res_shred: 0.0,
            stun: 0.0,
            not_stun: 0.0,
            unique: 1.0,
            final_dmg: 0.0,
            wind: 0.0,
            taken: 0.0,
            refringe: 0.0,
            ap: 0.0,
            laceration: 0.0,
            sharp: 0.0,
            sheer: 0.0,
            enemy_def: 0.0,
            boss_res: 0.0,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Landed {
    pub total: f64,
    pub atk: f64,
    pub def: f64,
    pub def_base: Option<f64>,
    pub adds: DaAdds,
}

#[derive(Clone)]
pub struct DaFight {
    pub season: String,
    pub boss: String,
    pub boss_name: String,
    pub stage: String,
    pub card: String,
    pub card_name: String,
    pub stacks: f64,
    pub lines: Vec<DaLine>,
    pub enemy_def: f64,
    pub assumed: Vec<BossAssumed>,
    pub full: Vec<FullStrength>,
    pub upper_bound: bool,
    pub total: f64,
    pub hits: Vec<(usize, Landed)>,
}

#[derive(Clone)]
pub struct Unit {
    pub name: String,
    pub class: Class,
    pub element: Attr,
    pub ye: bool,
    pub mindscape: usize,
}

#[derive(Clone)]
pub struct Arena {
    pub data: DaData,
    pub season: Option<usize>,
    pub boss: Option<usize>,
    pub units: Vec<Unit>,
    pub boss_def: f64,
    pub boss_stun: f64,
    pub logged_def: f64,
    pub logged_stun: f64,
    pub disorder_floor: f64,
    pub stall: f64,
    pub timeline: Option<StageTimeline>,
}

impl Hit {
    pub fn has_tag(&self, tag: &str) -> bool {
        if !self.tags.contains(tag) {
            return false;
        }
        for t in self.tags.split("|") {
            if t.trim() == tag {
                return true;
            }
        }
        false
    }

    pub fn fits_da(&self, kinds: &[String]) -> bool {
        if kinds.is_empty() {
            return true;
        }
        let dash = !self.is_anomaly && self.has_tag("Rush");
        for k in kinds {
            if *k == "Aftershock" {
                if !self.is_anomaly && self.has_tag("ChainAttack") {
                    return true;
                }
            } else if dash && (*k == "Basic Attack" || *k == "Dash Attack") {
                if *k == "Dash Attack" {
                    return true;
                }
            } else if self.has_skill_type(k) {
                return true;
            }
        }
        false
    }
}

impl DaLine {
    pub fn lock(&self) -> Class {
        match self.stat {
            DaStat::Sheer | DaStat::FlatSheer | DaStat::HpPct | DaStat::FlatHp => Class::Rupture,
            DaStat::DefPct | DaStat::FlatDef => Class::Armorer,
            _ => {
                if self.skills.iter().any(|it| it == "Sharp") || self.skills.iter().any(|it| it == "Laceration") {
                    Class::Armorer
                } else {
                    Class::Unset
                }
            }
        }
    }

    pub fn reaches(&self, u: &Unit, element: Attr) -> bool {
        if self.specialty != Class::Unset && self.specialty != u.class {
            return false;
        }
        let lock = self.lock();
        if lock != Class::Unset && lock != u.class {
            return false;
        }
        if self.element == Attr::Unset {
            return true;
        }
        self.element.reaches(if element == Attr::Unset { u.element } else { element })
    }
}

fn above_zero(v: Option<f64>, fallback: f64) -> f64 {
    let x = v.unwrap_or(0.0);
    if x > 0.0 { x } else { fallback }
}
fn raised(old: f64, add: f64) -> f64 {
    if add == 0.0 { 1.0 } else { (old + add).max(0.0) / old }
}
impl Hit {
    fn is_ye_veil(&self, u: &Unit) -> bool {
        if !u.ye {
            return false;
        }
        let a = self.ability.to_lowercase();
        a.contains("enlightened mind") || a.contains("ultimate")
    }
}

impl Arena {
    fn stun_ratio(&self, h: &Hit, u: &Unit, add: f64, out_add: f64) -> f64 {
        let ye = h.is_ye_veil(u);
        if !h.during_stun && !ye {
            if out_add == 0.0 {
                return 1.0;
            }
            let rec = above_zero(h.not_stunned_taken_mult, 1.0);
            return (rec + out_add).max(0.0) / rec;
        }
        let rec = h.stun_mult.unwrap_or(DEFAULT_STUN_MULT);
        let mut ratio: f64 = 1.0;
        if u.ye {
            if ye {
                let cap = if u.mindscape >= 4 { 3.0 } else { 2.1 };
                let team = (self.logged_stun - DEFAULT_STUN_MULT).max(0.0);
                let before = self.logged_stun.min(cap);
                let after = (self.boss_stun + team + add).min(cap).max(0.0);
                if before > 0.0 {
                    ratio = after / before;
                }
            }
        } else if rec > 0.0 {
            let target = rec - DEFAULT_STUN_MULT + self.boss_stun + add;
            if target > 0.0 {
                ratio = target / rec;
            }
        }
        if !(self.disorder_floor > 0.0) || !h.during_stun || h.category != "Disorder" {
            return ratio;
        }
        if rec > 0.0 { (rec * ratio).max(self.disorder_floor) / rec } else { ratio }
    }
}

impl Hit {
    fn anomaly_crit_ratio(&self, rate_add: f64, dmg_add: f64) -> f64 {
        if rate_add == 0.0 && dmg_add == 0.0 {
            return 1.0;
        }
        if self.crit {
            let old = above_zero(self.anomaly_crit_mult, 1.5);
            let new = (old + dmg_add).max(1.0);
            if rate_add < 0.0 {
                return (1.0 + clamp01(1.0 + rate_add) * (new - 1.0)) / old;
            }
            return new / old;
        }
        if rate_add <= 0.0 {
            return 1.0;
        }
        let logged = self.anomaly_crit_mult.unwrap_or(0.0);
        1.0 + clamp01(rate_add) * ((if logged > 1.0 { logged - 1.0 } else { 0.5 }) + dmg_add).max(0.0)
    }
}

impl Arena {
    pub fn adds(&self, a: &Analysis, i: usize, lines: &[DaLine], at: &[Option<usize>]) -> DaAdds {
        let h = &a.report.rows[i];
        let me = a.info[i].actor.unwrap_or(0);
        let u = &self.units[me];
        let element = a.info[i].attr.on_hit(u.element);
        let mut out = DaAdds::default();
        out.boss_res = self.data.boss_res(self.boss, self.season, element);
        let mut owner = me;
        let mut snap = i;
        if let Some(o) = a.owners.owner[i]
            && let Some(n) = a.actor_of(o.who)
            && n != me
        {
            owner = n;
            snap = o.proc.unwrap_or(i);
        }
        for k in 0..lines.len() {
            let l = &lines[k];
            let taken = owner != me && l.stat.is_snapshot();
            if !l.reaches(&self.units[if taken { owner } else { me }], element) {
                continue;
            }
            let t = if taken { snap } else { i };
            let in_stun = a.report.rows[t].during_stun;
            if l.no_anomaly && h.is_anomaly {
                continue;
            }
            if l.abloom && h.category != "Abloom" && !h.ability.to_lowercase().contains("abloom") {
                continue;
            }
            if l.aftershock && !h.fits_da(&["Aftershock".to_string()]) {
                continue;
            }
            if (l.in_stun && !in_stun) || (l.out_of_stun && in_stun) {
                continue;
            }
            let mut v = l.value;
            if let Some(s) = at[k]
                && let Some(line) = &self.timeline
            {
                let n = line.series[s].1[t];
                if l.gated {
                    v = if n > 0.0 { l.value } else { 0.0 };
                } else if let Some(each) = l.per_stack {
                    v = each * n;
                }
            }
            match l.stat {
                DaStat::Dmg => {
                    if h.fits_da(&l.skills) {
                        out.dmg += v;
                    }
                }
                DaStat::AnomalyDmg => {
                    if h.is_anomaly && h.category != "Disorder" && h.fits_da(&l.skills) {
                        out.anomaly_dmg += v;
                    }
                }
                DaStat::DisorderDmg => {
                    if h.category == "Disorder" && h.fits_da(&l.skills) {
                        out.anomaly_dmg += v;
                    }
                }
                DaStat::CritRate => {
                    if !h.is_anomaly && h.fits_da(&l.skills) {
                        out.crit_rate += v;
                    }
                }
                DaStat::CritDmg => {
                    if !h.is_anomaly && h.fits_da(&l.skills) {
                        out.crit_dmg += v;
                    }
                }
                DaStat::AnomalyCritRate => {
                    if h.is_anomaly && h.fits_da(&l.skills) {
                        out.anomaly_crit_rate += v;
                    }
                }
                DaStat::AnomalyCritDmg => {
                    if h.is_anomaly && h.fits_da(&l.skills) {
                        out.anomaly_crit_dmg += v;
                    }
                }
                DaStat::AtkPct => {
                    if h.fits_da(&l.skills) {
                        out.atk_pct += v;
                    }
                }
                DaStat::FlatAtk => {
                    if h.fits_da(&l.skills) {
                        out.flat_atk += v;
                    }
                }
                DaStat::HpPct => {
                    if h.fits_da(&l.skills) {
                        out.hp_pct += v;
                    }
                }
                DaStat::FlatHp => {
                    if h.fits_da(&l.skills) {
                        out.flat_hp += v;
                    }
                }
                DaStat::DefPct => {
                    if h.fits_da(&l.skills) {
                        out.def_pct += v;
                    }
                }
                DaStat::FlatDef => {
                    if h.fits_da(&l.skills) {
                        out.flat_def += v;
                    }
                }
                DaStat::FlatSheer => {
                    if u.class == Class::Rupture && !h.is_anomaly && h.fits_da(&l.skills) {
                        out.flat_sheer += v;
                    }
                }
                DaStat::DefShred => {
                    if h.fits_da(&l.skills) {
                        out.def_shred += v;
                    }
                }
                DaStat::PenRatio => {
                    if h.fits_da(&l.skills) {
                        out.pen_ratio += v;
                    }
                }
                DaStat::FlatPen => {
                    if h.fits_da(&l.skills) {
                        out.flat_pen += v;
                    }
                }
                DaStat::ResShred => {
                    if h.fits_da(&l.skills) {
                        out.res_shred += v;
                    }
                }
                DaStat::Stun => {
                    if h.during_stun || h.is_ye_veil(u) {
                        out.stun += v;
                    }
                }
                DaStat::NotStun => {
                    if !h.during_stun && !h.is_ye_veil(u) && h.fits_da(&l.skills) {
                        out.not_stun += v;
                    }
                }
                DaStat::Unique => {
                    if l.skills.iter().any(|it| it == "Laceration") {
                        if h.is_sharp_unit(u) {
                            out.laceration += v;
                        }
                    } else if l.skills.iter().any(|it| it == "Sharp") {
                        if h.is_sharp_unit(u) {
                            out.sharp += v;
                        }
                    } else if h.fits_da(&l.skills) {
                        out.unique *= 1.0 + v;
                    }
                }
                DaStat::Laceration => {
                    out.laceration += v;
                }
                DaStat::Ap => {
                    if h.is_anomaly && h.fits_da(&l.skills) {
                        out.ap += v;
                    }
                }
                DaStat::Sheer => {
                    if u.class == Class::Rupture && h.fits_da(&l.skills) {
                        out.sheer += v;
                    }
                }
                DaStat::EnemyDef => {
                    out.enemy_def += v;
                }
                DaStat::Final => {
                    if h.fits_da(&l.skills) {
                        out.final_dmg += v;
                    }
                }
                DaStat::WindDirect => {
                    if !h.is_anomaly && h.fits_da(&l.skills) {
                        out.wind += v;
                    }
                }
                DaStat::Taken => {
                    if h.fits_da(&l.skills) {
                        out.taken += v;
                    }
                }
                DaStat::Refringe => {
                    if h.is_anomaly && h.fits_da(&l.skills) {
                        out.refringe += v;
                    }
                }
                DaStat::Unread => {}
            }
        }
        out
    }
}

impl Hit {
    fn is_sharp_unit(&self, u: &Unit) -> bool {
        if u.class == Class::Armorer || self.other_factors.to_lowercase().contains("sharp") {
            return true;
        }
        let s = self.attacker_stats.to_lowercase();
        s.contains("sharpcriticaldamage") || s.contains("addedwoundratio")
    }
}

impl Arena {
    pub fn land(&self, a: &Analysis, i: usize, lines: &[DaLine], at: &[Option<usize>]) -> Landed {
        let h = &a.report.rows[i];
        let me = a.info[i].actor.unwrap_or(0);
        let u = &self.units[me];
        let d = self.adds(a, i, lines, at);
        let armorer = u.class == Class::Armorer;
        let rupture = u.class == Class::Rupture;
        let mut owner = me;
        let mut pen = i;
        if let Some(o) = a.owners.owner[i] {
            pen = o.proc.unwrap_or(i);
            if let Some(n) = a.actor_of(o.who) {
                owner = n;
            }
        }
        let mut screen = a.actors[owner].screen.clone();
        if screen.is_none() {
            screen = a.actors[me].screen.clone();
        }
        let pen_old = a.report.rows[pen].pen_ratio_pct.unwrap_or(0.0) / 100.0;
        let flat_old = a.report.rows[pen].flat_pen.unwrap_or(0.0);
        let mut common = raised(above_zero(h.final_mult, 1.0), d.final_dmg) * raised(above_zero(h.dmg_taken_mult, 1.0), d.taken) * d.unique;
        if d.sharp != 0.0 {
            common *= raised(above_zero(h.sharp_dmg_mult, 1.0), d.sharp);
        }
        if h.is_anomaly {
            common *= raised(above_zero(h.unnamed_bonus_mult, 1.0), d.refringe);
        } else {
            common *= raised(above_zero(h.windswept_taken_mult, 1.0), d.wind);
        }
        if rupture && d.sheer != 0.0 {
            let old = above_zero(h.sheer_dmg_mult, 1.0);
            common *= (old + d.sheer) / old;
        }
        if !h.during_stun {
            common *= self.stall;
        }
        common *= self.stun_ratio(h, u, d.stun, d.not_stun);
        let mut atk: f64 = 1.0;
        let mut def: f64 = 1.0;
        let kind = if h.scaling_stat.is_empty() { if armorer { "DEF".to_string() } else { "ATK".to_string() } } else { h.scaling_stat.clone() };
        let any_stat = d.atk_pct != 0.0
            || d.flat_atk != 0.0
            || d.hp_pct != 0.0
            || d.flat_hp != 0.0
            || d.def_pct != 0.0
            || d.flat_def != 0.0
            || d.flat_sheer != 0.0
            || d.sheer != 0.0;
        if h.base_damage.is_none() || (h.dmg_bonus_mult.is_none() && h.res_mult.is_none()) {
            let bonus = h.dmg_bonus_pct.unwrap_or(0.0) / 100.0;
            common *= (1.0 + bonus + d.dmg + d.anomaly_dmg) / (1.0 + bonus);
            let rate = clamp01(h.crit_rate_pct.unwrap_or(5.0) / 100.0);
            let crit = h.crit_dmg_pct.unwrap_or(50.0) / 100.0;
            common *= if h.is_anomaly {
                h.anomaly_crit_ratio(d.anomaly_crit_rate, d.anomaly_crit_dmg)
            } else {
                (1.0 + clamp01(rate + d.crit_rate) * (crit + d.crit_dmg).max(0.0)) / (1.0 + rate * crit)
            };
            let live = h.atk.unwrap_or(0.0);
            let first = if let Some(s) = &screen { s.atk } else { 0.0 };
            atk = if live > 0.0 { (live + (if first > 0.0 { first } else { live }) * d.atk_pct + d.flat_atk) / live } else { 1.0 + d.atk_pct };
            let sheer = h.sheer_force.unwrap_or(0.0);
            if rupture && !h.is_anomaly && sheer > 0.0 && (d.atk_pct != 0.0 || d.flat_atk != 0.0 || d.hp_pct != 0.0 || d.flat_hp != 0.0 || d.flat_sheer != 0.0)
            {
                let hp = if let Some(s) = &screen { s.hp } else { 0.0 };
                let base = if first > 0.0 { first } else { live.max(0.0) };
                atk = (sheer + 0.3 * (base * d.atk_pct + d.flat_atk) + 0.1 * (hp * d.hp_pct + d.flat_hp) + d.flat_sheer).max(0.0) / sheer;
            } else if kind == "DEF" || kind == "HP" {
                let is_def = kind == "DEF";
                let now = (if is_def { h.def } else { h.hp }).unwrap_or(0.0);
                let shown = if let Some(s) = &screen { if is_def { s.def } else { s.hp } } else { 0.0 };
                let pct = if is_def { d.def_pct } else { d.hp_pct };
                let flat = if is_def { d.flat_def } else { d.flat_hp };
                atk = if now > 0.0 { (now + (if shown > 0.0 { shown } else { now }) * pct + flat) / now } else { 1.0 + pct };
            }
            if !rupture {
                let before = def_mult(h.enemy_def.unwrap_or(self.data.base_def), pen_old, flat_old, 0.0);
                if before > 0.0 {
                    def = def_mult(self.boss_def, pen_old + d.pen_ratio, flat_old + d.flat_pen, d.def_shred) / before;
                }
            }
            let ignored = h.res_ignore_pct.unwrap_or(0.0) / 100.0;
            let res = res_mult(h.enemy_res_pct.unwrap_or(0.0) / 100.0, ignored);
            if res > 0.0 {
                common *= res_mult(d.boss_res, ignored + d.res_shred) / res;
            }
            let ap = h.anomaly_proficiency.unwrap_or(0.0);
            if h.is_anomaly && ap > 0.0 {
                common *= (ap + d.ap) / ap;
            }
            return Landed { total: common * atk * def, atk, def, def_base: Some(self.boss_def), adds: d };
        }
        let bonus = h.dmg_bonus_mult.unwrap_or_else(|| 1.0 + h.dmg_bonus_pct.unwrap_or(0.0) / 100.0);
        if bonus != 0.0 {
            common *= (bonus + d.dmg) / bonus;
        }
        if h.is_anomaly {
            let old = h.anomaly_dmg_mult.unwrap_or(1.0);
            if old != 0.0 {
                common *= (old + d.anomaly_dmg) / old;
            }
        }
        common *= if h.is_sharp(armorer) {
            h.armorer_crit_ratio(d.laceration, d.crit_rate)
        } else if h.is_anomaly {
            h.anomaly_crit_ratio(d.anomaly_crit_rate, d.anomaly_crit_dmg)
        } else {
            h.crit_ratio(h.crit_mult.unwrap_or_else(|| 1.0 + h.crit_dmg_pct.unwrap_or(0.0) / 100.0), d.crit_rate, d.crit_dmg)
        };
        if any_stat {
            if rupture && !h.is_anomaly {
                let sheer = h.sheer_force.unwrap_or(0.0);
                if sheer > 0.0 {
                    let mut more = 0.3 * d.flat_atk + 0.1 * d.flat_hp + d.flat_sheer;
                    if let Some(s) = &screen {
                        more += 0.3 * s.atk * d.atk_pct + 0.1 * s.hp * d.hp_pct;
                    }
                    atk = (sheer + more).max(0.0) / sheer;
                }
            } else {
                let (pct, flat) = match kind.as_str() {
                    "DEF" => (d.def_pct, d.flat_def),
                    "HP" => (d.hp_pct, d.flat_hp),
                    _ => (d.atk_pct, d.flat_atk),
                };
                let mv = h.damage_mv_pct.unwrap_or(0.0) / 100.0;
                let mut old = h.atk.unwrap_or(0.0);
                if kind == "DEF" || kind == "HP" {
                    old = if h.scaling_value.unwrap_or(0.0) > 0.0 {
                        h.scaling_value.unwrap_or(0.0)
                    } else if mv > 0.0 {
                        h.base_damage.unwrap_or(0.0) / mv
                    } else {
                        0.0
                    };
                }
                atk = 1.0 + pct;
                if old > 0.0
                    && let Some(s) = &screen
                {
                    let shown = match kind.as_str() {
                        "DEF" => s.def,
                        "HP" => s.hp,
                        _ => s.atk,
                    };
                    atk = (old + shown * pct + flat) / old;
                }
            }
        }
        let mut def_base: Option<f64> = None;
        if !rupture && let Some(logged) = h.def_mult {
            let base = if self.data.base_def > 0.0 { self.data.base_def } else { DEFAULT_ENEMY_DEF };
            let swap = self.logged_def > 0.0 && abs(self.boss_def - self.logged_def) > 2.0;
            if d.def_shred != 0.0 || d.pen_ratio != 0.0 || d.flat_pen != 0.0 || swap || d.enemy_def != 0.0 {
                let used = (if swap { self.boss_def } else { base }) * (1.0 + d.enemy_def);
                def_base = Some(used);
                let new = def_mult(used, pen_old + d.pen_ratio, flat_old + d.flat_pen, h.def_reduction(base, pen_old, flat_old) + d.def_shred);
                if logged > 0.0 {
                    def = new / logged;
                }
            }
        }
        if let Some(logged) = h.res_mult
            && logged > 0.0
        {
            common *= (logged - d.boss_res + d.res_shred).max(0.05) / logged;
        }
        if h.is_anomaly && d.ap != 0.0 {
            let old = h.anomaly_proficiency_mult.unwrap_or(0.0);
            if old > 0.0 {
                common *= (old + d.ap / 100.0) / old;
            }
        }
        Landed { total: common * atk * def, atk, def, def_base, adds: d }
    }
}

impl Analysis {
    fn logged_def(&self, fallback: f64) -> f64 {
        let mut all: Vec<f64> = Vec::new();
        for i in 0..self.report.rows.len() {
            let h = &self.report.rows[i];
            if !h.ours || h.def_mult.is_none() {
                continue;
            }
            let mut src = i;
            if let Some(o) = self.owners.owner[i] {
                src = o.proc.unwrap_or(i);
            }
            let d = enemy_def_from(h, &terms_of(&h.hit_modifier_sources), self.report.rows[src].pen_ratio_pct, self.report.rows[src].flat_pen).unwrap_or(0.0);
            if d > 0.0 {
                all.push(d);
            }
        }
        all.sort_by(|&x, &y| up(x, y));
        if all.is_empty() { fallback } else { all[all.len() / 2] }
    }

    pub fn fight(&self, r: &Registry, d: &DaData, ask: &DaAsk, day: &str, plan: &Option<PatchPlan>) -> DaFight {
        let season = d.season(&ask.season, day);
        let bosses = d.bosses_in(season);
        let mut boss: Option<usize> = None;
        for &b in &bosses {
            if boss.is_none() && d.bosses[b].id == ask.boss {
                boss = Some(b);
            }
        }
        if boss.is_none() && !bosses.is_empty() {
            boss = Some(bosses[0]);
        }
        let mut changes: Vec<PatchChange> = Vec::new();
        if let Some(p) = plan {
            changes = p.changes.iter().filter(|&c| c.da).cloned().collect::<Vec<_>>();
        }
        let mut stage: Option<DaStage> = None;
        if let Some(b) = boss {
            stage = d.stage_of(b, season);
            if let Some(s) = &stage
                && let Some(k) = s.at
            {
                let mine = changes.iter().filter(|&c| c.boss == d.bosses[b].id && c.stage == Some(k as f64)).cloned().collect::<Vec<_>>();
                let mut moved = s.clone();
                moved.effects = patched_effects(&moved.effects, &mine);
                stage = Some(moved);
            }
        }
        let mut stacks: f64 = 1.0;
        if let Some(s) = &stage {
            stacks = s.default.unwrap_or_else(|| above_zero(s.max, 1.0));
        }
        stacks = ask.stacks.unwrap_or(stacks);
        let mut units: Vec<Unit> = Vec::new();
        for m in &self.actors {
            let name = self.cast.names[m.who].as_str();
            let key = name.to_lowercase();
            units.push(Unit {
                name: name.to_string(),
                class: if m.class == Class::Unset { Class::Attack } else { m.class },
                element: if m.element == Attr::Unset { Attr::Physical } else { m.element },
                ye: key.contains("ye shunguang") || key.contains("yeshunguang"),
                mindscape: m.build.mindscape,
            });
        }
        let mut logged_stun: f64 = 0.0;
        let mut floor: Option<f64> = None;
        let kafka = self.actors.iter().any(|m| m.id == 1651);
        for h in &self.report.rows {
            if !h.ours {
                continue;
            }
            logged_stun = logged_stun.max(h.stun_mult.unwrap_or(0.0));
            if !kafka || h.during_stun || h.category != "Disorder" {
                continue;
            }
            let v = h.not_stunned_taken_mult.unwrap_or(0.0);
            if v > 1.0 {
                floor = Some(v.min(floor.unwrap_or(v)));
            }
        }
        let out_of_stun = (self.report.duration_sec - self.report.stun_seconds).max(0.0);
        let stall = ask.stall.max(0.0).min(out_of_stun);
        let mut timeline: Option<StageTimeline> = None;
        if let Some(s) = &stage {
            timeline = self.stage_timeline(r, s, &ask.estimates);
        }
        let mut boss_def = d.base_def;
        let mut boss_stun = DEFAULT_STUN_MULT;
        let mut out = DaFight {
            season: if let Some(s) = season { d.seasons[s].id.clone() } else { String::new() },
            boss: String::new(),
            boss_name: String::new(),
            stage: if let Some(s) = &stage { s.name.clone() } else { String::new() },
            card: String::new(),
            card_name: String::new(),
            stacks,
            lines: Vec::new(),
            enemy_def: 0.0,
            assumed: Vec::new(),
            full: Vec::new(),
            upper_bound: false,
            total: 0.0,
            hits: Vec::new(),
        };
        if let Some(b) = boss {
            boss_def = d.bosses[b].def.unwrap_or(boss_def);
            boss_stun = d.bosses[b].stun_mult;
            out.boss = d.bosses[b].id.clone();
            out.boss_name = d.bosses[b].name.clone();
        }
        let arena = Arena {
            data: d.clone(),
            season,
            boss,
            units,
            boss_def,
            boss_stun,
            logged_def: self.logged_def(d.base_def),
            logged_stun: if logged_stun > 0.0 { logged_stun } else { DEFAULT_STUN_MULT },
            disorder_floor: if kafka { floor.unwrap_or(1.5) } else { 0.0 },
            stall: if out_of_stun > 0.0 && stall > 0.0 { (out_of_stun - stall) / out_of_stun } else { 1.0 },
            timeline,
        };
        let classes = arena.units.iter().map(|u| u.class).collect::<Vec<_>>();
        let mut cards = d.cards_in(season);
        for &c in &cards {
            if d.cards[c].id == ask.card {
                cards = vec![c];
                break;
            }
        }
        let mut best: Option<f64> = None;
        let mut tries: Vec<Option<DaCard>> = Vec::new();
        for &c in &cards {
            let mut card = d.cards[c].clone();
            card.effects = patched_effects(&card.effects, &changes.iter().filter(|&x| x.card == card.id).cloned().collect::<Vec<_>>());
            tries.push(Some(card));
        }
        if tries.is_empty() {
            tries.push(None);
        }
        for card in &tries {
            let lines = da_lines(card, &stage, stacks, &classes);
            let mut at: Vec<Option<usize>> = Vec::new();
            for l in &lines {
                let mut found: Option<usize> = None;
                if l.modelled
                    && let Some(t) = &arena.timeline
                {
                    found = t.find(&l.series);
                }
                at.push(found);
            }
            let mut hits: Vec<(usize, Landed)> = Vec::new();
            let mut total: f64 = 0.0;
            for i in 0..self.report.rows.len() {
                if !self.report.rows[i].ours {
                    continue;
                }
                let p = arena.land(self, i, &lines, &at);
                total += self.report.rows[i].damage * p.total;
                hits.push((i, p));
            }
            if let Some(b) = best
                && total <= b
            {
                continue;
            }
            best = Some(total);
            out.total = total;
            out.hits = hits;
            out.lines = lines;
            if let Some(c) = card {
                out.card = c.id.clone();
                out.card_name = c.name.clone();
            }
        }
        out.enemy_def = arena.logged_def;
        for h in &out.hits {
            if let Some(v) = h.1.def_base {
                out.enemy_def = v;
                break;
            }
        }
        if let Some(s) = &stage {
            out.assume(s, &arena.timeline);
        }
        out
    }
}

impl DaFight {
    pub fn assume(&mut self, stage: &DaStage, timeline: &Option<StageTimeline>) {
        if let Some(t) = timeline {
            self.assumed = t.assumed.clone();
        }
        if let Some(e) = &stage.estimate
            && stage.model.is_none()
        {
            let max = above_zero(stage.max, 1.0);
            self.assumed.push(BossAssumed {
                stage: stage.name.clone(),
                param: "stacks".to_string(),
                label: if e.0.is_empty() { "Stage stacks".to_string() } else { e.0.clone() },
                value: vec![self.stacks],
                default: vec![stage.default.unwrap_or(max)],
                estimate: true,
                upper_bound: self.stacks >= max,
                note: e.1.clone(),
                given: false,
                bound: String::new(),
                warning: String::new(),
                per_stun: Vec::new(),
                late: 0.0,
            });
        }
        for l in &self.lines {
            if l.card {
                continue;
            }
            let mut why = l.unseen.clone();
            if why.is_empty() {
                let Some(t) = timeline else {
                    continue;
                };
                if !l.modelled || t.find(&l.series).is_some() {
                    continue;
                }
                why = if t.unseen.is_empty() { "not in this log".to_string() } else { t.unseen.join("; ") };
            }
            self.full.push(FullStrength {
                source: l.source.clone(),
                stat: l.stat_name.clone(),
                value: l.value,
                bound: if l.value > 0.0 { "upper".to_string() } else { "lower".to_string() },
                why,
            });
        }
        self.upper_bound = self.full.iter().any(|x| x.bound == "upper") || self.assumed.iter().any(|x| x.upper_bound);
    }
}

impl Hit {
    fn cast_as(&mut self, p: Landed, class: Class, screen: &Option<Screen>) {
        let d = &p.adds;
        self.damage *= p.total;
        if d.dmg != 0.0 {
            if let Some(v) = self.dmg_bonus_mult {
                self.dmg_bonus_mult = Some(v + d.dmg);
            } else {
                self.dmg_bonus_pct = Some(self.dmg_bonus_pct.unwrap_or(0.0) + d.dmg * 100.0);
            }
        }
        if self.is_anomaly {
            if d.anomaly_dmg != 0.0 {
                self.anomaly_dmg_mult = Some(self.anomaly_dmg_mult.unwrap_or(1.0) + d.anomaly_dmg);
            }
            if d.anomaly_crit_dmg != 0.0
                && self.crit
                && let Some(v) = self.anomaly_crit_mult
            {
                self.anomaly_crit_mult = Some((v + d.anomaly_crit_dmg).max(1.0));
            }
            if d.refringe != 0.0 {
                self.unnamed_bonus_mult = Some((above_zero(self.unnamed_bonus_mult, 1.0) + d.refringe).max(0.0));
            }
            if d.ap != 0.0 {
                if let Some(v) = self.anomaly_proficiency_mult {
                    self.anomaly_proficiency_mult = Some(v + d.ap / 100.0);
                }
                if let Some(v) = self.anomaly_proficiency {
                    self.anomaly_proficiency = Some(v + d.ap);
                }
            }
        } else {
            if d.crit_rate != 0.0
                && let Some(v) = self.crit_rate_pct
            {
                self.crit_rate_pct = Some(v + d.crit_rate * 100.0);
            }
            if d.crit_dmg != 0.0 {
                if let Some(v) = self.crit_dmg_pct {
                    self.crit_dmg_pct = Some((v + d.crit_dmg * 100.0).max(0.0));
                }
                if self.crit
                    && let Some(v) = self.crit_mult
                {
                    self.crit_mult = Some((v + d.crit_dmg).max(1.0));
                }
            }
            if d.wind != 0.0 {
                self.windswept_taken_mult = Some((above_zero(self.windswept_taken_mult, 1.0) + d.wind).max(0.0));
            }
        }
        if (d.atk_pct != 0.0 || d.flat_atk != 0.0)
            && let Some(v) = self.atk
        {
            self.atk = Some(v + (if let Some(s) = screen { s.atk } else { v }) * d.atk_pct + d.flat_atk);
        }
        if (d.hp_pct != 0.0 || d.flat_hp != 0.0)
            && let Some(v) = self.hp
        {
            self.hp = Some(v + (if let Some(s) = screen { s.hp } else { v }) * d.hp_pct + d.flat_hp);
        }
        if (d.def_pct != 0.0 || d.flat_def != 0.0)
            && let Some(v) = self.def
        {
            self.def = Some(v + (if let Some(s) = screen { s.def } else { v }) * d.def_pct + d.flat_def);
        }
        if p.atk != 1.0 {
            if let Some(v) = self.scaling_value {
                self.scaling_value = Some(v * p.atk);
            }
            if class == Class::Rupture
                && let Some(v) = self.sheer_force
            {
                self.sheer_force = Some(v * p.atk);
            }
        }
        if d.sheer != 0.0
            && let Some(v) = self.sheer_dmg_mult
        {
            self.sheer_dmg_mult = Some(v + d.sheer);
        }
        if d.sharp != 0.0
            && let Some(v) = self.sharp_dmg_mult
        {
            self.sharp_dmg_mult = Some(v + d.sharp);
        }
        if d.final_dmg != 0.0 {
            self.final_mult = Some((above_zero(self.final_mult, 1.0) + d.final_dmg).max(0.0));
        }
        if d.taken != 0.0 {
            self.dmg_taken_mult = Some((above_zero(self.dmg_taken_mult, 1.0) + d.taken).max(0.0));
        }
        if let Some(v) = self.res_mult {
            self.res_mult = Some((v - d.boss_res + d.res_shred).max(0.05));
        }
        if p.def != 1.0
            && let Some(v) = self.def_mult
        {
            self.def_mult = Some(v * p.def);
        }
        if d.pen_ratio != 0.0 {
            self.pen_ratio_pct = Some(self.pen_ratio_pct.unwrap_or(0.0) + d.pen_ratio * 100.0);
        }
        if d.flat_pen != 0.0 {
            self.flat_pen = Some(self.flat_pen.unwrap_or(0.0) + d.flat_pen);
        }
    }
}

impl Analysis {
    pub fn enter(&mut self, f: &DaFight) {
        for (i, p) in &f.hits {
            let n = self.info[*i].actor.unwrap_or(0);
            self.report.rows[*i].cast_as(*p, self.actors[n].class, &self.actors[n].screen);
        }
        for n in 0..self.actors.len() {
            let mut sum: f64 = 0.0;
            for &i in &self.actors[n].hits {
                sum += self.report.rows[i].damage;
            }
            self.actors[n].damage = sum;
        }
        let mut total: f64 = 0.0;
        for (i, _) in &f.hits {
            total += self.report.rows[*i].damage;
        }
        self.report.total_damage = total;
        if f.enemy_def > 0.0 {
            self.enemy_def = f.enemy_def;
        }
    }
}
