use crate::*;

pub const SKILLS: [&str; 13] = [
    "Basic Attack",
    "Dash Attack",
    "Aftershock",
    "Dodge Counter",
    "EX Special",
    "Special Attack",
    "Chain Attack",
    "Ultimate",
    "Assist",
    "Quick Assist",
    "Defensive Assist",
    "Evasive Assist",
    "Assist Follow-Up",
];

pub const S_AFTERSHOCK: usize = 4;

pub const S_EX: usize = 16;

pub const S_QUICK: usize = 512;

pub fn skill_bit(name: &str) -> usize {
    for i in 0..SKILLS.len() {
        if SKILLS[i] == name {
            return 1 << i;
        }
    }
    0
}
#[derive(Clone, Copy)]
pub struct Key {
    pub skill: usize,
    pub any_skill: usize,
    pub kinds: usize,
    pub own_unit: bool,
    pub free: bool,
}

fn id_number(s: &str) -> usize {
    parse_count(s).unwrap_or(0)
}
impl Hit {
    pub fn is_dash(&self) -> bool {
        !self.is_anomaly && (self.category == "Dash Attack" || has_tag(&self.tags, "Rush"))
    }
}

impl Key {
    pub fn of(h: &Hit) -> Key {
        let skill = id_number(&h.skill_id);
        let mut kinds = 0;
        let assist = h.category.contains("Assist");
        match h.category.as_str() {
            "Basic Attack" => {
                if !h.is_dash() {
                    kinds |= skill_bit("Basic Attack");
                }
            }
            "Dodge Counter" | "EX Special" | "Special Attack" | "Chain Attack" | "Ultimate" => {
                kinds |= skill_bit(&h.category);
            }
            "Defensive Assist" | "Evasive Assist" | "Assist Follow-Up" => {
                kinds |= skill_bit(&h.category);
            }
            "Assist" => {
                kinds |= skill_bit("Defensive Assist") | skill_bit("Evasive Assist") | skill_bit("Assist Follow-Up");
            }
            _ => {}
        }
        if assist {
            kinds |= skill_bit("Assist");
        }
        if h.is_dash() {
            kinds |= skill_bit("Dash Attack");
        }
        if !h.is_anomaly && has_tag(&h.tags, "ChainAttack") {
            kinds |= S_AFTERSHOCK;
        }
        if h.is_quick_assist() {
            kinds |= S_QUICK;
        }
        Key {
            skill,
            any_skill: if h.skill_id.is_empty() { h.skill_id_num as usize } else { skill },
            kinds,
            own_unit: h.is_own_unit(),
            free: skill == 1491005 || skill == 1411022,
        }
    }
}

pub fn is_first_hit(name: &str) -> bool {
    let at = name.rfind("#").unwrap_or(name.len());
    if at == name.len() {
        return false;
    }
    let mut i = at + 1;
    while i < name.len() && name.as_bytes()[i] == b'0' {
        i += 1;
    }
    if i >= name.len() || name.as_bytes()[i] != b'1' {
        return false;
    }
    i += 1;
    if i == name.len() {
        return true;
    }
    if name.as_bytes()[i] != b' ' {
        return false;
    }
    i += 1;
    while i < name.len() && name.as_bytes()[i] == b'0' {
        i += 1;
    }
    i + 1 == name.len() && name.as_bytes()[i] == b'1'
}
pub fn modifier_value(text: &str, name: &str) -> Option<f64> {
    for part in text.split(";") {
        let at = part.find("=").unwrap_or(part.len());
        if at == part.len() {
            continue;
        }
        let key = part[0..at].trim().to_lowercase();
        if key != name && key != format!("actor_{name}") {
            continue;
        }
        let v = parse_number(part[at + 1..part.len()].trim()).unwrap_or(f64::NAN);
        if !v.is_nan() {
            return Some(v);
        }
    }
    None
}
