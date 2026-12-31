use crate::*;

pub const LEVEL_COEFF: f64 = 794.0;

pub const DEFAULT_ENEMY_DEF: f64 = 952.8;

pub const DEFAULT_STUN_MULT: f64 = 1.5;

#[derive(Clone, PartialEq, Serialize)]
pub struct Term {
    pub stat: String,
    pub name: String,
    pub value: f64,
}

pub fn clamp01(v: f64) -> f64 {
    v.min(1.0).max(0.0)
}
pub fn abs(v: f64) -> f64 {
    if v < 0.0 { -v } else { v }
}
pub fn kv(text: &str, key: &str) -> Option<f64> {
    let mut found: Option<f64> = None;
    for part in text.split(";") {
        let at = part.find("=").unwrap_or(part.len());
        if at == part.len() || part[0..at].trim() != key {
            continue;
        }
        let raw = part[at + 1..part.len()].trim();
        let v = if raw.is_empty() { 0.0 } else { parse_number(raw).unwrap_or(f64::NAN) };
        if v.is_finite() {
            found = Some(v);
        }
    }
    found
}
pub fn terms_of(text: &str) -> Vec<Term> {
    let mut out: Vec<Term> = Vec::new();
    for group in text.split(';') {
        let Some((head, listed)) = group.split_once('=') else {
            continue;
        };
        let head = head.trim();
        let stat = &head[..first_space(head)];
        if stat.is_empty() {
            continue;
        }
        for part in listed.split('+') {
            let p = part.trim();
            let at = last_space(p);
            if at == p.len() || !is_number(&p[at + 1..]) {
                continue;
            }
            let value = parse_number(&p[at + 1..]).unwrap_or(f64::NAN);
            if !value.is_nan() {
                out.push(Term { stat: stat.to_string(), name: p[..at].trim().to_string(), value });
            }
        }
    }
    out
}
fn first_space(s: &str) -> usize {
    for i in 0..s.len() {
        if s.as_bytes()[i].is_ascii_whitespace() {
            return i;
        }
    }
    s.len()
}
fn last_space(s: &str) -> usize {
    let mut at = s.len();
    for i in 0..s.len() {
        if s.as_bytes()[i].is_ascii_whitespace() {
            at = i;
        }
    }
    at
}
fn is_number(s: &str) -> bool {
    for i in 0..s.len() {
        let b = s.as_bytes()[i];
        if !b.is_ascii_digit() && b != b'.' && !(b == b'-' && i == 0) {
            return false;
        }
    }
    !s.is_empty() && s != "-"
}
impl Hit {
    pub fn is_disorder(&self) -> bool {
        self.category == "Disorder"
    }

    pub fn is_derived(&self) -> bool {
        if !self.is_anomaly {
            return false;
        }
        if self.category.eq_ignore_ascii_case("disorder") {
            return false;
        }
        if self.category.eq_ignore_ascii_case("abloom") || self.category.eq_ignore_ascii_case("luminize") || self.category.eq_ignore_ascii_case("vortex") {
            return true;
        }
        let has = |hay: &str, needle: &[u8]| hay.as_bytes().windows(needle.len()).any(|w| w.eq_ignore_ascii_case(needle));
        for hay in [self.tags.as_str(), self.ability.as_str()] {
            if has(hay, b"extraelementabnormal") || has(hay, b"triggerbuffattack") || has(hay, b"abloom") || has(hay, b"luminize") {
                return true;
            }
        }
        false
    }

    pub fn has_skill_type(&self, kind: &str) -> bool {
        match kind {
            "Anomaly" => self.is_anomaly && !self.is_disorder(),
            "Dash Attack" => self.category == "Dash Attack" || self.category == "Dodge Counter",
            "Assist" => self.category.contains("Assist"),
            _ => self.category == kind,
        }
    }

    pub fn has_any_skill_type(&self, kinds: &[String]) -> bool {
        if kinds.is_empty() {
            return true;
        }
        for k in kinds {
            if self.has_skill_type(k) {
                return true;
            }
        }
        false
    }

    pub fn skill_key(&self) -> String {
        if !self.skill_id.is_empty() {
            self.skill_id.clone()
        } else if self.skill_id_num != 0.0 {
            plain(self.skill_id_num)
        } else {
            String::new()
        }
    }

    pub fn is_own_unit(&self) -> bool {
        if self.is_anomaly {
            return false;
        }
        match self.skill_id.as_str() {
            "1151024" | "1151025" | "1151026" | "1151027" => true,
            _ => self.skill_key().is_empty() && is_wood_attack(&self.client_name),
        }
    }
}

fn is_wood_attack(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("Wood Attack") else {
        return false;
    };
    if rest == " Branch 02 #02" {
        return true;
    }
    if rest.len() < 3 || !rest.starts_with(" 0") || rest.as_bytes()[2] < b'2' || rest.as_bytes()[2] > b'5' {
        return false;
    }
    rest.len() == 3 || !(rest.as_bytes()[3].is_ascii_alphanumeric() || rest.as_bytes()[3] == b'_')
}
impl Hit {
    pub fn uses_summon_stats(&self) -> bool {
        !self.is_anomaly && (self.skill_id == "1491005" || self.skill_id == "1411022" || self.is_own_unit())
    }
}

pub fn def_mult(base_def: f64, pen_ratio: f64, flat_pen: f64, shred: f64) -> f64 {
    let left = (base_def * (1.0 - clamp01(shred)) * (1.0 - clamp01(pen_ratio)) - flat_pen).max(0.0);
    LEVEL_COEFF / (LEVEL_COEFF + left)
}
pub fn res_mult(res: f64, ignored: f64) -> f64 {
    let m = 1.0 - (res - ignored);
    if m > 0.05 { m } else { 0.05 }
}
pub fn enemy_def_from(h: &Hit, terms: &[Term], pen_pct: Option<f64>, flat_pen: Option<f64>) -> Option<f64> {
    let Some(eff) = h.effective_def else {
        return None;
    };
    let mut ignore: f64 = 0.0;
    for t in terms {
        if t.stat == "DefenceRatio" {
            ignore += t.value;
        }
    }
    let left = (1.0 - clamp01(pen_pct.unwrap_or(0.0) / 100.0)) * (1.0 - clamp01(h.enemy_def_reduction_pct.unwrap_or(0.0) / 100.0)) * (1.0 - clamp01(-ignore));
    Some((eff + flat_pen.unwrap_or(0.0)) / left.max(0.0001))
}
impl Hit {
    pub fn def_reduction(&self, base_def: f64, pen_ratio: f64, flat_pen: f64) -> f64 {
        if base_def <= 0.0 {
            return 0.0;
        }
        let mut eff = self.effective_def;
        if eff.is_none() && self.def_mult.unwrap_or(0.0) > 0.0 {
            eff = Some(LEVEL_COEFF / self.def_mult.unwrap_or(1.0) - LEVEL_COEFF);
        }
        let Some(e) = eff else {
            return 0.0;
        };
        clamp01(1.0 - (e + flat_pen) / (base_def * (1.0 - clamp01(pen_ratio)).max(0.0001)))
    }
}

pub fn sharp_expected(rate: f64, lac: f64) -> f64 {
    (1.0 + clamp01(rate) * lac) * (1.0 + clamp01(rate - 1.0) * lac)
}
impl Hit {
    pub fn sharp_crit_mult(&self) -> Option<f64> {
        if let Some(v) = self.laceration_mult { Some(v) } else { kv(&self.other_factors, "DamageCal_SharpCriticalDamage") }
    }

    pub fn armorer_crit_ratio(&self, lac_add: f64, rate_add: f64) -> f64 {
        if lac_add == 0.0 && rate_add == 0.0 {
            return 1.0;
        }
        let s = self.sharp_crit_mult().unwrap_or(0.0);
        let Some(pct) = self.crit_rate_pct else {
            return 1.0;
        };
        if s <= 1.0 {
            return 1.0;
        }
        let lac = s - 1.0;
        let rate = pct / 100.0;
        let old = sharp_expected(rate, lac);
        if old > 0.0 { sharp_expected(rate + rate_add, lac + lac_add) / old } else { 1.0 }
    }

    pub fn sharp_expected_over_rolled(&self) -> f64 {
        let s = self.sharp_crit_mult().unwrap_or(0.0);
        let Some(pct) = self.crit_rate_pct else {
            return 1.0;
        };
        if s <= 1.0 {
            return 1.0;
        }
        sharp_expected(pct / 100.0, s - 1.0)
            / (if self.crit_lac {
                s * s
            } else if self.crit {
                s
            } else {
                1.0
            })
    }

    pub fn is_sharp(&self, armorer: bool) -> bool {
        armorer && !self.is_anomaly && (self.sharp_crit_mult().is_some() || self.crit_mult.is_none())
    }

    pub fn crit_ratio(&self, logged_mult: f64, rate_add: f64, dmg_add: f64) -> f64 {
        let mut mult = logged_mult;
        if !self.crit
            && mult <= 1.0
            && let Some(d) = self.crit_dmg_pct
        {
            mult = 1.0 + d / 100.0;
        }
        let new = (mult + dmg_add).max(1.0);
        let Some(pct) = self.crit_rate_pct else {
            return if self.crit && mult != 0.0 { new / mult } else { 1.0 };
        };
        let old = 1.0 + clamp01(pct / 100.0) * (mult - 1.0);
        if old > 0.0 { (1.0 + clamp01(pct / 100.0 + rate_add) * (new - 1.0)) / old } else { 1.0 }
    }
}

pub const OWN_STAT: &str = "attacker's own stat";

pub fn names_own_stat(name: &str) -> bool {
    let n = name.to_lowercase();
    n.contains("attacker's own stat")
        || n.contains("attackers own stat")
        || n.contains("attacker's stats, no buff")
        || n.contains("attackers stats, no buff")
        || n.contains("hit's snapshot")
        || n.contains("hits snapshot")
}
pub fn is_abnormal_buff(name: &str) -> bool {
    if !name.starts_with("AbnormalBuff_") {
        return false;
    }
    let mut i = 13;
    while i < name.len() && name.as_bytes()[i] >= b'0' && name.as_bytes()[i] <= b'9' {
        i += 1;
    }
    i > 13 && (i == name.len() || !(name.as_bytes()[i].is_ascii_alphanumeric() || name.as_bytes()[i] == b'_'))
}
pub fn is_own_total(stat: &str) -> bool {
    match stat {
        "CriticalDelta" | "CriticalDamageRatioDelta" | "SharpCriticalDamage" => true,
        _ => stat.starts_with("AddedDamageRatio_") && stat.len() > 17 && all_letters(&stat[17..stat.len()]),
    }
}
fn all_letters(s: &str) -> bool {
    for i in 0..s.len() {
        if !s.as_bytes()[i].is_ascii_alphabetic() {
            return false;
        }
    }
    true
}
pub fn near(a: f64, b: f64) -> bool {
    abs(a - b) <= 0.000001 * abs(b).max(1.0)
}
impl Hit {
    pub fn modifier_terms(&self, logged: &[Term]) -> Vec<Term> {
        let mut out = logged.to_vec();
        let mut copy: Option<String> = None;
        let mut sum: f64 = 0.0;
        for t in logged {
            if t.stat != "CriticalDelta" {
                continue;
            }
            if names_own_stat(&t.name) {
                return out;
            }
            if let Some(c) = &copy {
                if *c != t.name {
                    return out;
                }
            } else {
                copy = Some(t.name.clone());
            }
            sum += t.value;
        }
        let Some(owner) = &copy else {
            return out;
        };
        let Some(rate) = self.crit_rate_pct else {
            return out;
        };
        if abs(sum - rate / 100.0) > 0.0005 {
            return out;
        }
        let anomaly = is_abnormal_buff(owner);
        for t in out.iter_mut() {
            if t.name != *owner {
                continue;
            }
            let v = kv(&self.attacker_stats, &format!("Actor_{}", t.stat));
            let same = if let Some(x) = v { self.is_anomaly || near(t.value, x) } else { false };
            let sheer = if let Some(x) = self.sheer_force { t.stat == "SkipDefAttackDelta" && near(t.value, x) } else { false };
            if anomaly || is_own_total(&t.stat) || same || sheer {
                t.name = OWN_STAT.to_string();
            }
        }
        out
    }
}
