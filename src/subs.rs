use crate::*;

pub type Rolls = [f64; 10];

pub const SUB_NAMES: [&str; 10] = ["CRIT Rate", "CRIT DMG", "ATK%", "AP", "HP%", "DEF%", "ATK", "HP", "DEF", "PEN"];
pub const SUB_KEYS: [&str; 10] = ["crit_rate", "crit_dmg", "atk_pct", "ap", "hp_pct", "def_pct", "flat_atk", "flat_hp", "flat_def", "flat_pen"];
const SHARED: usize = 6;
const BASE: f64 = 2.0;
const MOST: f64 = 12.0;
const BUDGET: f64 = 28.0;
const FLAT_EXEMPT: f64 = 6.0;
const PAIR_EXEMPT: f64 = 24.0;
const PARTNERS: usize = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MainStat {
    #[default]
    None = 0,
    CritRate,
    CritDmg,
    AtkPct,
    HpPct,
    DefPct,
    PenRatio,
    DmgPct,
    PhysicalDmg,
    FireDmg,
    IceDmg,
    FrostDmg,
    ElectricDmg,
    EtherDmg,
    WindDmg,
    Ap,
    AnomalyProficiency,
    Am,
    AnomalyMastery,
    Impact,
    Er,
    EnergyRegen,
}

impl MainStat {
    pub const COUNT: usize = 22;

    pub fn parse(s: &str) -> MainStat {
        match s.trim() {
            "CRIT Rate" => MainStat::CritRate,
            "CRIT DMG" => MainStat::CritDmg,
            "ATK%" => MainStat::AtkPct,
            "HP%" => MainStat::HpPct,
            "DEF%" => MainStat::DefPct,
            "PEN Ratio" => MainStat::PenRatio,
            "DMG%" => MainStat::DmgPct,
            "Physical DMG%" => MainStat::PhysicalDmg,
            "Fire DMG%" => MainStat::FireDmg,
            "Ice DMG%" => MainStat::IceDmg,
            "Frost DMG%" => MainStat::FrostDmg,
            "Electric DMG%" => MainStat::ElectricDmg,
            "Ether DMG%" => MainStat::EtherDmg,
            "Wind DMG%" => MainStat::WindDmg,
            "AP" => MainStat::Ap,
            "Anomaly Proficiency" => MainStat::AnomalyProficiency,
            "AM" => MainStat::Am,
            "Anomaly Mastery" => MainStat::AnomalyMastery,
            "Impact" => MainStat::Impact,
            "ER" => MainStat::Er,
            "Energy Regen" => MainStat::EnergyRegen,
            _ => MainStat::None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            MainStat::None => "",
            MainStat::CritRate => "CRIT Rate",
            MainStat::CritDmg => "CRIT DMG",
            MainStat::AtkPct => "ATK%",
            MainStat::HpPct => "HP%",
            MainStat::DefPct => "DEF%",
            MainStat::PenRatio => "PEN Ratio",
            MainStat::DmgPct => "DMG%",
            MainStat::PhysicalDmg => "Physical DMG%",
            MainStat::FireDmg => "Fire DMG%",
            MainStat::IceDmg => "Ice DMG%",
            MainStat::FrostDmg => "Frost DMG%",
            MainStat::ElectricDmg => "Electric DMG%",
            MainStat::EtherDmg => "Ether DMG%",
            MainStat::WindDmg => "Wind DMG%",
            MainStat::Ap => "AP",
            MainStat::AnomalyProficiency => "Anomaly Proficiency",
            MainStat::Am => "AM",
            MainStat::AnomalyMastery => "Anomaly Mastery",
            MainStat::Impact => "Impact",
            MainStat::Er => "ER",
            MainStat::EnergyRegen => "Energy Regen",
        }
    }

    pub fn canon(self) -> MainStat {
        match self {
            MainStat::EnergyRegen => MainStat::Er,
            MainStat::AnomalyMastery => MainStat::Am,
            MainStat::AnomalyProficiency => MainStat::Ap,
            MainStat::PhysicalDmg
            | MainStat::FireDmg
            | MainStat::IceDmg
            | MainStat::FrostDmg
            | MainStat::ElectricDmg
            | MainStat::EtherDmg
            | MainStat::WindDmg => MainStat::DmgPct,
            other => other,
        }
    }

    pub fn is_timeline(self) -> bool {
        matches!(self.canon(), MainStat::Er | MainStat::Am | MainStat::Impact)
    }

    pub fn sub_index(self) -> Option<usize> {
        match self.canon() {
            MainStat::CritRate => Some(0),
            MainStat::CritDmg => Some(1),
            MainStat::AtkPct => Some(2),
            MainStat::Ap => Some(3),
            MainStat::HpPct => Some(4),
            MainStat::DefPct => Some(5),
            _ => None,
        }
    }

    pub fn of_key(key: usize) -> MainStat {
        match key {
            20103 => MainStat::CritRate,
            21103 => MainStat::CritDmg,
            12102 => MainStat::AtkPct,
            31203 => MainStat::Ap,
            11102 => MainStat::HpPct,
            13102 => MainStat::DefPct,
            23103 => MainStat::PenRatio,
            12202 => MainStat::Impact,
            30502 => MainStat::Er,
            31402 => MainStat::Am,
            31503 | 31603 | 31703 | 31803 | 31903 | 32303 => MainStat::DmgPct,
            _ => MainStat::None,
        }
    }
}

pub const MAIN_OPTIONS: [&[MainStat]; 3] = [
    &[MainStat::CritRate, MainStat::CritDmg, MainStat::AtkPct, MainStat::HpPct, MainStat::DefPct, MainStat::Ap],
    &[MainStat::AtkPct, MainStat::HpPct, MainStat::DefPct, MainStat::PenRatio, MainStat::DmgPct],
    &[MainStat::AtkPct, MainStat::HpPct, MainStat::DefPct],
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Subs {
    Worn,
    Crit,
    All,
}

impl Substats {
    pub fn rolls(&self) -> Rolls {
        [self.crit_rate, self.crit_dmg, self.atk_pct, self.ap, self.hp_pct, self.def_pct, self.flat_atk, self.flat_hp, self.flat_def, self.flat_pen]
    }

    pub fn from_rolls(x: &Rolls) -> Substats {
        let [crit_rate, crit_dmg, atk_pct, ap, hp_pct, def_pct, flat_atk, flat_hp, flat_def, flat_pen] = *x;
        Substats { crit_rate, crit_dmg, atk_pct, ap, hp_pct, def_pct, flat_atk, flat_hp, flat_def, flat_pen }
    }
}

fn same_mains(mains: &[Option<MainStat>; 3]) -> [f64; 10] {
    let mut out = [0.0; 10];
    for m in mains.iter().flatten() {
        if let Some(k) = m.sub_index() {
            out[k] += 1.0;
        }
    }
    out
}

fn cap(mains: f64) -> f64 {
    (MOST - 2.0 * mains).max(0.0)
}

pub fn legal_rolls(x: &Rolls, mains: &[Option<MainStat>; 3]) -> bool {
    let added = x.map(|v| (v - BASE).max(0.0));
    let same = same_mains(mains);
    let mut caps = same.map(cap);
    let shared = &added[..SHARED];
    let pair = shared.iter().filter(|v| **v > 0.0).count() == 2 && shared.iter().sum::<f64>() <= PAIR_EXEMPT;
    if (pair || added[SHARED..].iter().any(|v| *v >= FLAT_EXEMPT))
        && let Some(k) = (0..SHARED).find(|&k| added[k] > caps[k] && same[k] > 0.0)
    {
        caps[k] = cap(same[k] - 1.0);
    }
    added.iter().sum::<f64>() <= BUDGET && added.iter().zip(&caps).all(|(v, c)| v <= c)
}

#[derive(Clone)]
pub struct Room {
    pub least: Rolls,
    pub most: Rolls,
}

#[derive(Clone)]
pub struct SubRule {
    base: Rolls,
    pool: f64,
}

impl SubRule {
    pub fn of(worn: &Substats) -> SubRule {
        let x = worn.rolls();
        let base = x.map(|v| v.clamp(0.0, BASE));
        let added = x.iter().zip(&base).map(|(v, b)| (v - b).max(0.0)).sum::<f64>();
        SubRule { base, pool: added.min(BUDGET) }
    }

    pub fn plain(&self, mains: &[Option<MainStat>; 3]) -> Room {
        Room { least: self.base, most: same_mains(mains).map(|m| BASE + cap(m)) }
    }

    pub fn holds(&self, x: &Rolls, mains: &[Option<MainStat>; 3]) -> bool {
        x.iter().zip(&self.base).all(|(v, b)| v >= b) && legal_rolls(x, mains)
    }

    pub fn base(&self) -> &Rolls {
        &self.base
    }

    fn raised(&self, mains: &[Option<MainStat>; 3], k: usize) -> Room {
        let mut room = self.plain(mains);
        room.most[k] = BASE + cap(same_mains(mains)[k] - 1.0);
        room
    }

    fn paired(&self, mains: &[Option<MainStat>; 3], k: usize, other: usize) -> Room {
        let mut room = self.raised(mains, k);
        for x in (0..SHARED).filter(|&x| x != k && x != other) {
            room.most[x] = BASE;
        }
        room.least[other] = BASE + 1.0;
        room
    }

    fn flat_heavy(&self, mains: &[Option<MainStat>; 3], k: usize, flat: usize) -> Room {
        let mut room = self.raised(mains, k);
        room.least[flat] = BASE + FLAT_EXEMPT;
        room
    }

    pub fn exempt(&self, mains: &[Option<MainStat>; 3], full: &Rolls, worth: &[usize; 10]) -> Vec<Room> {
        let plain = self.plain(mains);
        let same = same_mains(mains);
        let mut out = Vec::new();
        for k in (0..SHARED).filter(|&k| same[k] > 0.0 && full[k] >= plain.most[k]) {
            let others = worth.iter().copied().filter(|&o| o < SHARED && o != k && plain.most[o] > BASE).take(PARTNERS);
            out.extend(others.map(|o| self.paired(mains, k, o)));
            out.extend(worth.iter().find(|&&f| f >= SHARED).map(|&f| self.flat_heavy(mains, k, f)));
        }
        out
    }

    pub fn room_of(&self, x: &Rolls, mains: &[Option<MainStat>; 3]) -> Room {
        let plain = self.plain(mains);
        let Some(k) = (0..10).find(|&k| x[k] > plain.most[k]) else {
            return plain;
        };
        match (SHARED..10).find(|&f| x[f] >= BASE + FLAT_EXEMPT) {
            Some(flat) => self.flat_heavy(mains, k, flat),
            None => (0..SHARED).find(|&o| o != k && x[o] > BASE).map_or(plain, |o| self.paired(mains, k, o)),
        }
    }

    pub fn fit(&self, x: &Rolls, room: &Room, worth: &[usize; 10]) -> Option<Rolls> {
        let total = self.base.iter().sum::<f64>() + self.pool;
        let mut y: Rolls = std::array::from_fn(|k| x[k].clamp(room.least[k], room.most[k]));
        let mut over = y.iter().sum::<f64>() - total;
        for &k in worth.iter().rev() {
            let d = over.max(0.0).min(y[k] - room.least[k]);
            y[k] -= d;
            over -= d;
        }
        for &k in worth {
            let d = (-over).max(0.0).min(room.most[k] - y[k]);
            y[k] += d;
            over += d;
        }
        (abs(over) < 1e-9).then_some(y)
    }
}
