use crate::*;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hit {
    pub time_sec: f64,
    pub attacker: String,
    pub target: String,
    pub skill_id: String,
    pub skill_id_num: f64,
    pub ability: String,
    pub client_name: String,
    pub tags: String,
    pub category: String,
    pub anomaly_detail: String,
    pub is_anomaly: bool,
    pub damage: f64,
    pub daze: f64,
    pub crit: bool,
    pub crit_lac: bool,
    pub during_stun: bool,
    pub heavy: Option<bool>,
    pub causes_stun: Option<bool>,
    pub zone_tags: Option<String>,
    pub scaling_stat: String,
    pub other_modifiers: String,
    pub element: String,
    pub other_factors: String,
    pub attacker_stats: String,
    pub enemy_stats: String,
    pub attacker_stat_sources: String,
    pub hit_modifier_sources: String,
    pub target_stat_sources: String,
    pub enemy_debuffs: String,
    pub ours: bool,
    pub base_derived: bool,
    pub modified_vibrato: bool,
    pub hit_split: Option<f64>,
    pub anomaly_buildup: Option<f64>,
    pub buildup_requested: Option<f64>,
    pub buildup_mult: Option<f64>,
    pub damage_mv_pct: Option<f64>,
    pub daze_mv_pct: Option<f64>,
    pub scaling_value: Option<f64>,
    pub added_damage: Option<f64>,
    pub energy: Option<f64>,
    pub decibels: Option<f64>,
    pub atk: Option<f64>,
    pub def: Option<f64>,
    pub hp: Option<f64>,
    pub attacker_hp_pct: Option<f64>,
    pub impact: Option<f64>,
    pub daze_impact: Option<f64>,
    pub daze_requested: Option<f64>,
    pub anomaly_mastery: Option<f64>,
    pub anomaly_proficiency: Option<f64>,
    pub dmg_bonus_pct: Option<f64>,
    pub crit_rate_pct: Option<f64>,
    pub crit_dmg_pct: Option<f64>,
    pub pen_ratio_pct: Option<f64>,
    pub flat_pen: Option<f64>,
    pub res_ignore_pct: Option<f64>,
    pub enemy_def: Option<f64>,
    pub enemy_def_reduction_pct: Option<f64>,
    pub enemy_res_pct: Option<f64>,
    pub enemy_damage_taken_pct: Option<f64>,
    pub sheer_force: Option<f64>,
    pub sheer_dmg_mult: Option<f64>,
    pub attacker_level: Option<f64>,
    pub distance_attenuation: Option<f64>,
    pub effective_def: Option<f64>,
    pub base_damage: Option<f64>,
    pub def_mult: Option<f64>,
    pub dmg_bonus_mult: Option<f64>,
    pub space_damage_mult: Option<f64>,
    pub dmg_taken_mult: Option<f64>,
    pub dmg_taken_list_mult: Option<f64>,
    pub res_mult: Option<f64>,
    pub crit_mult: Option<f64>,
    pub laceration_mult: Option<f64>,
    pub pen_ratio_mult: Option<f64>,
    pub sharp_dmg_mult: Option<f64>,
    pub not_stunned_taken_mult: Option<f64>,
    pub stun_mult: Option<f64>,
    pub final_mult: Option<f64>,
    pub windswept_taken_mult: Option<f64>,
    pub boss_owner_taken_mult: Option<f64>,
    pub anomaly_proficiency_mult: Option<f64>,
    pub anomaly_dmg_mult: Option<f64>,
    pub anomaly_crit_mult: Option<f64>,
    pub disorder_ratio: Option<f64>,
    pub vortex_ratio: Option<f64>,
    pub level_mult: Option<f64>,
    pub unnamed_bonus_mult: Option<f64>,
    pub unnamed_mult: Option<f64>,
}

pub const ANOMALIES: [(&str, &str); 11] = [
    ("burn", "Burn"),
    ("electric", "Shock"),
    ("erosion", "Corruption"),
    ("frozen", "Shatter"),
    ("frost", "Shatter"),
    ("shatter", "Shatter"),
    ("strike", "Assault"),
    ("wind", "Windswept"),
    ("catalysis", "Vortex"),
    ("disorder", "Disorder"),
    ("abloom", "Abloom"),
];

pub const ANOMALY_ELEMENTS: [(&str, &str); 7] =
    [("burn", "Fire"), ("electric", "Electric"), ("erosion", "Ether"), ("frozen", "Ice"), ("frost", "Ice"), ("strike", "Physical"), ("wind", "Wind")];

pub const CATEGORIES: [(&str, &str); 16] = [
    ("voidblood", "Ember Scar"),
    ("exqte", "Ultimate"),
    ("normalqte", "Chain Attack"),
    ("exsp", "EX Special"),
    ("parryaid", "Defensive Assist"),
    ("behitaid", "Quick Assist"),
    ("assaultaid", "Assist Follow-Up"),
    ("attackaid", "Assist"),
    ("counter", "Dodge Counter"),
    ("bangbooattack", "Bangboo"),
    ("maimwound", "MaimWound"),
    ("attackspecial", "Special Attack"),
    ("attackqte", "Chain Attack"),
    ("rush", "Dash Attack"),
    ("attacknormal", "Basic Attack"),
    ("normal", "Basic Attack"),
];

fn find_pair(pairs: &[(&str, &str)], key: &str) -> Option<String> {
    for &p in pairs {
        if p.0 == key {
            return Some(p.1.to_string());
        }
    }
    None
}
fn tag_list(tags: &str) -> Vec<String> {
    tags.split("|").filter(|&p| !p.trim().is_empty()).map(|p| p.trim().to_lowercase()).collect::<Vec<_>>()
}
pub fn category_of(tags: &str) -> String {
    let parts = tag_list(tags);
    if parts.is_empty() || parts.iter().any(|it| it == "none") {
        return "Other".to_string();
    }
    if parts.iter().any(|it| it == "buff") || parts.iter().any(|it| it == "abloom") {
        for p in &parts {
            if let Some(name) = find_pair(&ANOMALIES, p) {
                return name.clone();
            }
        }
        return "Anomaly".to_string();
    }
    for c in CATEGORIES {
        if parts.iter().any(|it| it == c.0) {
            return c.1.to_string();
        }
    }
    "Other".to_string()
}
pub fn anomaly_ability(ability: &str, tags: &str) -> String {
    let name = ability.trim();
    let squashed = name.to_lowercase().replace(" ", "");
    if squashed != "anomalyproc" {
        return name.to_string();
    }
    let parts = tag_list(tags);
    for p in &parts {
        if *p == "abloom" || p.contains("extraelementabnormal") {
            return "Abloom".to_string();
        }
    }
    for p in &parts {
        if let Some(mapped) = find_pair(&ANOMALIES, p) {
            return mapped.clone();
        }
    }
    name.to_string()
}
fn skill_category(id: &str, tags: &str) -> String {
    match id {
        "1561007" | "1561020" | "1561021" => "EX Special".to_string(),
        _ => category_of(tags),
    }
}
pub fn before(s: &str, mark: &str) -> String {
    let at = s.find(mark).unwrap_or(s.len());
    s[0..at].trim().to_string()
}
fn flag(t: &Table, row: usize, column: &str) -> Option<bool> {
    if t.is_null(row, column) {
        return None;
    }
    Some(t.num(row, column).unwrap_or(0.0) == 1.0)
}
impl Hit {
    pub fn from_row(t: &Table, row: usize, names: &Names, team: &Set<String>) -> Hit {
        let id = t.text(row, "skill_id");
        let tags = t.text(row, "attack_tags");
        let client = t.text(row, "client_name");
        let is_anomaly = id == "anomaly";
        let mut ability = t.text(row, "ability").trim().to_string();
        if is_anomaly {
            ability = anomaly_ability(&ability, &tags);
        }
        let category = if is_anomaly && !ability.is_empty() { before(&ability, "(") } else { skill_category(&id, &tags) };
        if category == "Ember Scar" {
            ability = "Ember Scar".to_string();
        } else if !is_anomaly && !ability.is_empty() && ability == client.trim() {
            let move_name = before(&ability, "#");
            if !move_name.is_empty() {
                ability = format!("{category}: {move_name}");
            }
        }
        let mv = t.num(row, "damage_mv_pct").unwrap_or(0.0);
        let attacker = if t.is_null(row, "attacker") { "Unknown".to_string() } else { names.logged(&t.text(row, "attacker")) };
        let crit = t.text(row, "crit");
        let mut h = Hit {
            time_sec: t.num(row, "time_s").unwrap_or(0.0),
            target: t.text(row, "target"),
            skill_id_num: t.num(row, "skill_id").unwrap_or(0.0),
            anomaly_detail: if is_anomaly && mv > 0.0 { format!("{}%", plain(mv)) } else { String::new() },
            damage: t.num(row, "damage").unwrap_or(0.0),
            daze: t.num(row, "daze").unwrap_or(0.0),
            crit: crit == "Yes",
            crit_lac: crit == "Laceration",
            during_stun: t.text(row, "during_stun") == "Yes",
            heavy: flag(t, row, "heavy"),
            causes_stun: flag(t, row, "cause_stun"),
            zone_tags: if t.is_null(row, "attacker_zone_tags") { None } else { Some(t.text(row, "attacker_zone_tags")) },
            scaling_stat: t.text(row, "scaling_stat"),
            other_modifiers: t.text(row, "other_modifiers"),
            element: t.text(row, "element"),
            other_factors: t.text(row, "other_factors"),
            attacker_stats: t.text(row, "attacker_stats"),
            enemy_stats: t.text(row, "enemy_stats"),
            attacker_stat_sources: t.text(row, "attacker_stat_sources"),
            hit_modifier_sources: t.text(row, "hit_modifier_sources"),
            target_stat_sources: t.text(row, "target_stat_sources"),
            enemy_debuffs: t.text(row, "enemy_debuffs"),
            ours: team.is_empty() || team.contains(&attacker),
            hit_split: t.num(row, "hit_split"),
            anomaly_buildup: t.num(row, "anomaly_buildup"),
            buildup_requested: t.num(row, "buildup_requested"),
            buildup_mult: t.num(row, "buildup_multiplier"),
            damage_mv_pct: t.num(row, "damage_mv_pct"),
            daze_mv_pct: t.num(row, "daze_mv_pct"),
            scaling_value: t.num(row, "scaling_value"),
            added_damage: t.num(row, "added_damage"),
            energy: t.num(row, "energy"),
            decibels: t.num(row, "decibels"),
            atk: t.num(row, "atk"),
            def: t.num(row, "def"),
            hp: t.num(row, "hp"),
            attacker_hp_pct: t.num(row, "attacker_hp_pct"),
            impact: t.num(row, "impact"),
            daze_impact: t.num(row, "daze_impact"),
            daze_requested: t.num(row, "daze_requested"),
            anomaly_mastery: t.num(row, "anomaly_mastery"),
            anomaly_proficiency: t.num(row, "anomaly_proficiency"),
            dmg_bonus_pct: t.num(row, "dmg_bonus_pct"),
            crit_rate_pct: t.num(row, "crit_rate_pct"),
            crit_dmg_pct: t.num(row, "crit_dmg_pct"),
            pen_ratio_pct: t.num(row, "pen_ratio_pct"),
            flat_pen: t.num(row, "flat_pen"),
            res_ignore_pct: t.num(row, "res_ignore_pct"),
            enemy_def: t.num(row, "enemy_def"),
            enemy_def_reduction_pct: t.num(row, "enemy_def_reduction_pct"),
            enemy_res_pct: t.num(row, "enemy_res_pct"),
            enemy_damage_taken_pct: t.num(row, "enemy_damage_taken_pct"),
            sheer_force: t.num(row, "sheer_force"),
            sheer_dmg_mult: t.num(row, "sheer_dmg_multiplier"),
            attacker_level: t.num(row, "attacker_level"),
            distance_attenuation: t.num(row, "distance_attenuation"),
            effective_def: t.num(row, "effective_def"),
            base_damage: t.num(row, "base_damage"),
            def_mult: t.num(row, "def_multiplier"),
            dmg_bonus_mult: t.num(row, "dmg_bonus_multiplier"),
            space_damage_mult: t.num(row, "space_damage_multiplier"),
            dmg_taken_mult: t.num(row, "dmg_taken_multiplier"),
            dmg_taken_list_mult: t.num(row, "dmg_taken_list_multiplier"),
            res_mult: t.num(row, "res_multiplier"),
            crit_mult: t.num(row, "crit_multiplier"),
            laceration_mult: t.num(row, "laceration_multiplier"),
            pen_ratio_mult: t.num(row, "pen_ratio_multiplier"),
            sharp_dmg_mult: t.num(row, "sharp_dmg_multiplier"),
            not_stunned_taken_mult: t.num(row, "not_stunned_taken_multiplier"),
            stun_mult: t.num(row, "stun_multiplier"),
            final_mult: t.num(row, "final_multiplier"),
            windswept_taken_mult: t.num(row, "windswept_taken_multiplier"),
            boss_owner_taken_mult: t.num(row, "boss_owner_taken_multiplier"),
            anomaly_proficiency_mult: t.num(row, "anomaly_proficiency_multiplier"),
            anomaly_dmg_mult: t.num(row, "anomaly_dmg_multiplier"),
            anomaly_crit_mult: t.num(row, "anomaly_crit_multiplier"),
            disorder_ratio: t.num(row, "disorder_ratio"),
            vortex_ratio: t.num(row, "vortex_ratio"),
            level_mult: t.num(row, "level_multiplier"),
            unnamed_bonus_mult: t.num(row, "unnamed_bonus_multiplier"),
            unnamed_mult: t.num(row, "unnamed_multiplier"),
            skill_id: id,
            client_name: client,
            tags,
            attacker,
            ability,
            category,
            is_anomaly,
            base_derived: false,
            modified_vibrato: false,
        };
        h.backfill();
        h
    }

    fn backfill(&mut self) {
        if self.base_damage.is_none() && self.damage > 0.0 && self.dmg_bonus_mult.is_some() && self.res_mult.is_some() {
            let p = self.product();
            if p > 0.0 && p.is_finite() {
                self.base_damage = Some(self.damage / p);
                self.base_derived = true;
            }
        }
        let mv = self.damage_mv_pct.unwrap_or(0.0);
        if self.scaling_stat.is_empty()
            && mv > 0.0
            && !self.is_anomaly
            && let Some(base) = self.base_damage
        {
            self.guess_scaling((base - self.added_damage.unwrap_or(0.0)) / (mv / 100.0));
        }
        if self.element.is_empty() && self.is_anomaly {
            for p in tag_list(&self.tags) {
                if let Some(element) = find_pair(&ANOMALY_ELEMENTS, &p) {
                    self.element = element.clone();
                    break;
                }
            }
        }
    }

    fn product(&self) -> f64 {
        let mut p = self.sheer_dmg_mult.unwrap_or(1.0)
            * self.sharp_dmg_mult.unwrap_or(1.0)
            * self.dmg_bonus_mult.unwrap_or(1.0)
            * self.space_damage_mult.unwrap_or(1.0)
            * self.dmg_taken_mult.unwrap_or(1.0)
            * self.dmg_taken_list_mult.unwrap_or(1.0)
            * self.res_mult.unwrap_or(1.0)
            * self.not_stunned_taken_mult.unwrap_or(1.0)
            * self.stun_mult.unwrap_or(1.0)
            * self.final_mult.unwrap_or(1.0)
            * self.windswept_taken_mult.unwrap_or(1.0)
            * self.distance_attenuation.unwrap_or(1.0)
            * self.unnamed_bonus_mult.unwrap_or(1.0)
            * self.unnamed_mult.unwrap_or(1.0);
        if self.sheer_dmg_mult.is_none() {
            p *= self.def_mult.unwrap_or(1.0);
        }
        if self.is_anomaly {
            p *= self.anomaly_proficiency_mult.unwrap_or(1.0) * self.anomaly_dmg_mult.unwrap_or(1.0) * self.level_mult.unwrap_or(1.0);
            if self.crit {
                p *= self.anomaly_crit_mult.unwrap_or(1.0);
            }
        } else if let Some(lac) = self.laceration_mult {
            if self.crit {
                p *= lac;
            } else if self.crit_lac {
                p *= lac * lac;
            }
        } else if self.crit {
            p *= self.crit_mult.unwrap_or(1.0);
        }
        p
    }

    fn guess_scaling(&mut self, per: f64) {
        let stats: Vec<(String, f64)> = vec![
            ("ATK".to_string(), self.atk.unwrap_or(0.0)),
            ("DEF".to_string(), self.def.unwrap_or(0.0)),
            ("HP".to_string(), self.hp.unwrap_or(0.0)),
            ("Sheer Force".to_string(), self.sheer_force.unwrap_or(0.0)),
        ];
        let mut best: f64 = 0.02;
        for s in &stats {
            if s.1 <= 0.0 {
                continue;
            }
            let off = per / s.1 - 1.0;
            let err = if off < 0.0 { -off } else { off };
            if err < best {
                best = err;
                self.scaling_stat = s.0.clone();
                self.scaling_value = Some(s.1);
            }
        }
    }
}
