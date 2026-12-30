use crate::*;

pub const ATK_PCT: usize = 0;

pub const FLAT_ATK: usize = 1;

pub const HP_PCT: usize = 2;

pub const FLAT_HP: usize = 3;

pub const DEF_PCT: usize = 4;

pub const FLAT_DEF: usize = 5;

pub const CRIT_RATE: usize = 6;

pub const ANOM_DMG: usize = 7;

pub const CRIT_DMG: usize = 8;

pub const PEN_RATIO: usize = 9;

pub const FLAT_PEN: usize = 10;

pub const RES_IGNORE: usize = 11;

pub const DEF_SHRED: usize = 12;

pub const AP: usize = 13;

pub const DMG_BONUS: usize = 14;

pub const SHEER_PCT: usize = 15;

pub const FLAT_SHEER: usize = 16;

pub const LACERATION: usize = 17;

pub const SHARP: usize = 18;

pub const DISORDER_DMG: usize = 19;

pub const WIND_TAKEN: usize = 20;

pub const LN_SCALE: usize = 21;

pub const ANOM_CRIT_DMG: usize = 22;

pub const BUCKETS: usize = 23;

pub const BUCKET_NAMES: [&str; 23] = [
    "atkPct",
    "flatAtk",
    "hpPct",
    "flatHp",
    "defPct",
    "flatDef",
    "critRate",
    "anomDmg",
    "critDmg",
    "penRatio",
    "flatPen",
    "resIgnore",
    "defShred",
    "ap",
    "dmgBonus",
    "sheerPct",
    "flatSheer",
    "laceration",
    "sharp",
    "disorderDmg",
    "windTaken",
    "lnScale",
    "anomCritDmg",
];

pub fn bucket_named(name: &str) -> Option<usize> {
    for i in 0..BUCKETS {
        if BUCKET_NAMES[i] == name {
            return Some(i);
        }
    }
    None
}
pub fn bucket_of_stat(stat: &str) -> Option<usize> {
    match stat {
        "defIgnore" | "defShred" => Some(DEF_SHRED),
        "dmgBonus" | "dmgTaken" => Some(DMG_BONUS),
        "anomDmg" | "abloomDmg" => Some(ANOM_DMG),
        "windTaken" | "lnScale" | "anomCritDmg" => None,
        _ => bucket_named(stat),
    }
}
pub fn bucket_on(bucket: usize, h: &Hit) -> usize {
    if bucket == ANOM_DMG && h.is_disorder() { DISORDER_DMG } else { bucket }
}
#[derive(Clone)]
pub struct Note {
    pub source: String,
    pub text: String,
    pub line: String,
    pub why: String,
}

#[derive(Clone)]
pub struct Buckets {
    pub at: Vec<[f64; 23]>,
    pub unread: Vec<Note>,
}

impl Buckets {
    pub fn zero(n: usize) -> Buckets {
        Buckets { at: vec![[0.0; 23]; n], unread: Vec::new() }
    }

    pub fn add(&mut self, more: &Buckets) {
        for i in 0..self.at.len() {
            for k in 0..BUCKETS {
                self.at[i][k] += more.at[i][k];
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Live {
    CritRate,
    CritDmg,
    PenRatio,
    Ap,
    Am,
    Atk,
    Impact,
    Def,
    HpLeft,
    Sheer,
}

pub const LIVES: [Live; 9] = [Live::Am, Live::Ap, Live::Impact, Live::CritRate, Live::CritDmg, Live::PenRatio, Live::Sheer, Live::Atk, Live::Def];

impl Live {
    pub fn at(self) -> usize {
        match self {
            Live::CritRate => 0,
            Live::CritDmg => 1,
            Live::PenRatio => 2,
            Live::Ap => 3,
            Live::Am => 4,
            Live::Atk => 5,
            Live::Impact => 6,
            Live::Def => 7,
            Live::HpLeft => 8,
            Live::Sheer => 9,
        }
    }

    pub fn of(stat: &str) -> Option<Live> {
        match stat {
            "crit_rate" => Some(Live::CritRate),
            "crit_dmg" => Some(Live::CritDmg),
            "pen_ratio" => Some(Live::PenRatio),
            "ap" => Some(Live::Ap),
            "am" => Some(Live::Am),
            "atk" => Some(Live::Atk),
            "impact" => Some(Live::Impact),
            "def" => Some(Live::Def),
            "hp_pct" => Some(Live::HpLeft),
            _ => None,
        }
    }

    pub fn scale(self) -> f64 {
        match self {
            Live::CritRate | Live::CritDmg | Live::PenRatio => 0.01,
            _ => 1.0,
        }
    }
}

impl Hit {
    pub fn live(&self, l: Live) -> Option<f64> {
        match l {
            Live::CritRate => self.crit_rate_pct,
            Live::CritDmg => self.crit_dmg_pct,
            Live::PenRatio => self.pen_ratio_pct,
            Live::Ap => self.anomaly_proficiency,
            Live::Am => self.anomaly_mastery,
            Live::Atk => self.atk,
            Live::Impact => self.impact,
            Live::Def => self.def,
            Live::HpLeft => self.attacker_hp_pct,
            Live::Sheer => self.sheer_force,
        }
    }
}

#[derive(Clone)]
pub struct Shift {
    pub at: Vec<[f64; 10]>,
}
