use crate::*;

#[derive(Clone, Copy, PartialEq)]
pub enum DaStat {
    Dmg,
    AnomalyDmg,
    DisorderDmg,
    CritRate,
    CritDmg,
    AnomalyCritRate,
    AnomalyCritDmg,
    AtkPct,
    FlatAtk,
    HpPct,
    FlatHp,
    DefPct,
    FlatDef,
    FlatSheer,
    DefShred,
    PenRatio,
    FlatPen,
    ResShred,
    Stun,
    NotStun,
    Unique,
    Laceration,
    Ap,
    Sheer,
    EnemyDef,
    Final,
    WindDirect,
    Taken,
    Refringe,
    Unread,
}

impl DaStat {
    pub fn of(name: &str) -> DaStat {
        match name {
            "dmgPct" | "basicPct" | "chainPct" | "ultPct" => DaStat::Dmg,
            "anomDmgPct" => DaStat::AnomalyDmg,
            "disorderPct" => DaStat::DisorderDmg,
            "critRate" => DaStat::CritRate,
            "critDmg" => DaStat::CritDmg,
            "anomCritRate" => DaStat::AnomalyCritRate,
            "anomCritDmg" => DaStat::AnomalyCritDmg,
            "combatAtkPct" | "atkPct" => DaStat::AtkPct,
            "flatAtk" => DaStat::FlatAtk,
            "combatHpPct" | "hpPct" => DaStat::HpPct,
            "flatHp" => DaStat::FlatHp,
            "combatDefPct" | "defPct" => DaStat::DefPct,
            "flatDef" => DaStat::FlatDef,
            "flatSheer" => DaStat::FlatSheer,
            "defShred" => DaStat::DefShred,
            "penRatio" => DaStat::PenRatio,
            "penFlat" => DaStat::FlatPen,
            "resShred" => DaStat::ResShred,
            "stunBonus" => DaStat::Stun,
            "notStunBonus" => DaStat::NotStun,
            "uniqueDmgPct" => DaStat::Unique,
            "laceration" => DaStat::Laceration,
            "ap" => DaStat::Ap,
            "sheerPct" => DaStat::Sheer,
            "enemyDefPct" => DaStat::EnemyDef,
            "finalDmgPct" => DaStat::Final,
            "windDirectDmg" => DaStat::WindDirect,
            "dmgTakenPct" => DaStat::Taken,
            "unnamedBonusPct" => DaStat::Refringe,
            _ => DaStat::Unread,
        }
    }

    pub fn is_snapshot(self) -> bool {
        match self {
            DaStat::Dmg
            | DaStat::AtkPct
            | DaStat::FlatAtk
            | DaStat::HpPct
            | DaStat::FlatHp
            | DaStat::DefPct
            | DaStat::FlatDef
            | DaStat::PenRatio
            | DaStat::FlatPen
            | DaStat::Ap
            | DaStat::CritRate
            | DaStat::CritDmg => true,
            _ => false,
        }
    }
}

#[derive(Clone)]
pub struct DaEffect {
    pub stat: String,
    pub value: f64,
    pub skills: Vec<String>,
    pub element: String,
    pub specialty: String,
    pub min_anomaly: Option<f64>,
    pub min_specialty: Option<(String, f64)>,
    pub per_stack: bool,
    pub gated: bool,
    pub series: String,
    pub unseen: String,
    pub no_anomaly: bool,
    pub aftershock: bool,
    pub abloom: bool,
    pub in_stun: bool,
    pub out_of_stun: bool,
    pub raw: Vec<(String, String)>,
}

#[derive(Clone)]
pub struct DaGrant {
    pub on: String,
    pub count: f64,
    pub estimate: String,
    pub stuns: usize,
    pub every: f64,
    pub skip: Vec<String>,
}

#[derive(Clone)]
pub struct DaSeries {
    pub name: String,
    pub max: f64,
    pub per_attribute: f64,
    pub duration: f64,
    pub refresh_all: bool,
    pub clear_at: String,
    pub clear_estimate: String,
    pub stun_series: String,
    pub grants: Vec<DaGrant>,
}

#[derive(Clone)]
pub struct DaEstimate {
    pub key: String,
    pub label: String,
    pub default: Vec<f64>,
    pub listed: bool,
    pub anomaly_team: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub note: String,
}

#[derive(Clone)]
pub struct NotCounted {
    pub label: String,
    pub bound: String,
    pub note: String,
}

#[derive(Clone)]
pub struct StackModel {
    pub kind: String,
    pub cadence: f64,
    pub gain_on_stun: bool,
    pub window: Option<f64>,
    pub opens_on_stun: bool,
    pub marks: f64,
    pub every: f64,
    pub stacks: f64,
    pub points: f64,
    pub point_every: f64,
    pub transmutation: f64,
    pub set_stacks: f64,
    pub lost_max: f64,
    pub lost_duration: f64,
    pub duration: f64,
    pub grants: Vec<DaGrant>,
    pub series: Vec<DaSeries>,
    pub estimates: Vec<DaEstimate>,
    pub not_counted: Option<NotCounted>,
}

#[derive(Clone)]
pub struct DaStage {
    pub name: String,
    pub at: Option<usize>,
    pub max: Option<f64>,
    pub default: Option<f64>,
    pub model: Option<StackModel>,
    pub estimate: Option<(String, String)>,
    pub effects: Vec<DaEffect>,
}

#[derive(Clone)]
pub struct DaBoss {
    pub id: String,
    pub name: String,
    pub mult: Vec<(String, f64)>,
    pub def: Option<f64>,
    pub stun_mult: f64,
    pub stages: Vec<DaStage>,
    pub fallback: Option<DaStage>,
}

#[derive(Clone)]
pub struct DaCard {
    pub id: String,
    pub name: String,
    pub effects: Vec<DaEffect>,
}

#[derive(Clone)]
pub struct DaEnemy {
    pub id: String,
    pub stage: usize,
    pub mult: Vec<(String, f64)>,
}

#[derive(Clone)]
pub struct DaSeason {
    pub id: String,
    pub name: String,
    pub start: String,
    pub end: String,
    pub cards: Vec<String>,
    pub enemies: Vec<DaEnemy>,
}

#[derive(Clone)]
pub struct DaData {
    pub base_def: f64,
    pub default_season: String,
    pub bosses: Vec<DaBoss>,
    pub cards: Vec<DaCard>,
    pub seasons: Vec<DaSeason>,
}

#[derive(Clone)]
pub struct DaLine {
    pub source: String,
    pub card: bool,
    pub stat_name: String,
    pub stat: DaStat,
    pub value: f64,
    pub per_stack: Option<f64>,
    pub modelled: bool,
    pub series: String,
    pub gated: bool,
    pub unseen: String,
    pub skills: Vec<String>,
    pub element: Attr,
    pub specialty: Class,
    pub no_anomaly: bool,
    pub aftershock: bool,
    pub abloom: bool,
    pub in_stun: bool,
    pub out_of_stun: bool,
}

pub fn id_text(n: Node<'_>, key: &str) -> String {
    let Some(v) = n.get(key) else {
        return String::new();
    };
    if let Some(s) = v.as_str() {
        return s.clone();
    }
    if let Some(x) = v.as_f64() { plain(x) } else { String::new() }
}
fn each_of<T>(n: Node<'_>, key: &str, read: impl Fn(Node<'_>) -> T) -> Vec<T> {
    let mut out: Vec<T> = Vec::new();
    if let Some(list) = n.get(key)
        && list.is_array()
    {
        let it = list.elems();
        for x in it {
            out.push(read(x));
        }
    }
    out
}
fn words(n: Node<'_>, key: &str) -> Vec<String> {
    each_of(n, key, |x| x.as_str().unwrap_or_else(|| if let Some(v) = x.as_f64() { plain(v) } else { String::new() }))
}
pub fn or(v: Option<f64>, fallback: f64) -> f64 {
    let x = v.unwrap_or(0.0);
    if x == 0.0 { fallback } else { x }
}
impl DaEffect {
    pub fn read(n: Node<'_>) -> DaEffect {
        let least = object(n, "minSpecialtyCount");
        DaEffect {
            stat: word(n, "stat"),
            value: number(n, "value"),
            skills: words(n, "skillTypes"),
            element: word(n, "element"),
            specialty: word(n, "specialty"),
            min_anomaly: opt(n, "minAnomalyCount"),
            min_specialty: least.map(|x| (word(x, "specialty"), number(x, "count"))),
            per_stack: yes(n, "perStack"),
            gated: yes(n, "gated"),
            series: word(n, "series"),
            unseen: word(n, "unseen"),
            no_anomaly: yes(n, "excludeAnomaly"),
            aftershock: yes(n, "aftershockOnly"),
            abloom: yes(n, "abloom"),
            in_stun: yes(n, "stunOnly"),
            out_of_stun: yes(n, "notStunOnly"),
            raw: raw_fields(Some(n)),
        }
    }
}

impl DaGrant {
    pub fn read(n: Node<'_>) -> DaGrant {
        DaGrant {
            on: word(n, "on"),
            count: number(n, "count"),
            estimate: word(n, "estimate"),
            stuns: number(n, "stuns") as usize,
            every: number(n, "everySec"),
            skip: words(n, "skip"),
        }
    }
}

impl DaSeries {
    pub fn read(name: &str, n: Node<'_>) -> DaSeries {
        DaSeries {
            name: name.to_string(),
            max: number(n, "max"),
            per_attribute: number(n, "maxPerAttribute"),
            duration: opt(n, "durationSec").unwrap_or(f64::INFINITY),
            refresh_all: yes(n, "refreshAll"),
            clear_at: word(n, "clearAt"),
            clear_estimate: word(n, "clearEstimate"),
            stun_series: word(n, "stunSeries"),
            grants: each_of(n, "grants", DaGrant::read),
        }
    }
}

impl DaEstimate {
    pub fn read(key: &str, n: Node<'_>) -> DaEstimate {
        let mut list = each_of(n, "default", |x| x.as_f64().unwrap_or(0.0));
        let listed = !list.is_empty();
        if !listed {
            list.push(number(n, "default"));
        }
        let label = word(n, "label");
        DaEstimate {
            key: key.to_string(),
            label: if label.is_empty() { key.to_string() } else { label.clone() },
            default: list,
            listed,
            anomaly_team: opt(n, "defaultAnomalyTeam"),
            min: opt(n, "min"),
            max: opt(n, "max"),
            note: word(n, "note"),
        }
    }
}

impl StackModel {
    pub fn read(n: Node<'_>) -> StackModel {
        let kind = word(n, "kind");
        let mut series: Vec<DaSeries> = Vec::new();
        if let Some(list) = object(n, "series") {
            let it = list.fields();
            for f in it {
                series.push(DaSeries::read(&f.key(), f.value));
            }
        } else {
            series.push(DaSeries::read("stacks", n));
        }
        let mut estimates: Vec<DaEstimate> = Vec::new();
        if let Some(list) = object(n, "estimates") {
            let it = list.fields();
            for f in it {
                estimates.push(DaEstimate::read(&f.key(), f.value));
            }
        }
        let left_out = object(n, "notCounted");
        StackModel {
            kind: if kind.is_empty() { "cadence".to_string() } else { kind.clone() },
            cadence: or(opt(n, "cadenceSec"), 6.0),
            gain_on_stun: yes(n, "gainOnStunEnter"),
            window: opt(n, "windowSec"),
            opens_on_stun: yes(n, "opensOnStun"),
            marks: or(opt(n, "marks"), 3.0),
            every: or(opt(n, "everySec"), 10.0),
            stacks: or(opt(n, "stacks"), 3.0),
            points: or(opt(n, "points"), 10.0),
            point_every: or(opt(n, "pointEverySec"), 1.0),
            transmutation: or(opt(n, "transmutationSec"), 10.0),
            set_stacks: or(opt(n, "setStacks"), 5.0),
            lost_max: or(opt(n, "lostMax"), 3.0),
            lost_duration: or(opt(n, "lostDurationSec"), 15.0),
            duration: number(n, "durationSec"),
            grants: each_of(n, "grants", DaGrant::read),
            series,
            estimates,
            not_counted: left_out.map(|x| NotCounted { label: word(x, "label"), bound: word(x, "bound"), note: word(x, "note") }),
        }
    }
}

impl DaStage {
    pub fn read(n: Node<'_>) -> DaStage {
        let model = object(n, "stackModel");
        let estimate = object(n, "stackEstimate");
        DaStage {
            name: word(n, "name"),
            at: None,
            max: opt(n, "maxStacks"),
            default: opt(n, "defaultStacks"),
            model: model.map(StackModel::read),
            estimate: estimate.map(|e| (word(e, "label"), word(e, "note"))),
            effects: each_of(n, "effects", DaEffect::read),
        }
    }
}

fn mults(n: Node<'_>) -> Vec<(String, f64)> {
    let mut out: Vec<(String, f64)> = Vec::new();
    if let Some(list) = object(n, "elementMult") {
        let it = list.fields();
        for f in it {
            out.push((f.key(), f.value.as_f64().unwrap_or(1.0)));
        }
    }
    out
}
impl DaBoss {
    pub fn read(n: Node<'_>) -> DaBoss {
        let mut stages = each_of(n, "stages", DaStage::read);
        for i in 0..stages.len() {
            stages[i].at = Some(i);
        }
        let one = object(n, "stage");
        DaBoss {
            id: id_text(n, "id"),
            name: word(n, "name"),
            mult: mults(n),
            def: opt(n, "baseDef"),
            stun_mult: or(opt(n, "stunMult"), 150.0) / 100.0,
            stages,
            fallback: one.map(DaStage::read),
        }
    }
}

impl DaEnemy {
    pub fn read(n: Node<'_>) -> DaEnemy {
        DaEnemy { id: id_text(n, "id"), stage: opt(n, "desc").unwrap_or_else(|| number(n, "type")) as usize, mult: mults(n) }
    }
}

impl DaSeason {
    pub fn read(n: Node<'_>) -> DaSeason {
        DaSeason {
            id: id_text(n, "id"),
            name: word(n, "name"),
            start: word(n, "start"),
            end: word(n, "end"),
            cards: words(n, "buffIds"),
            enemies: each_of(n, "enemies", DaEnemy::read),
        }
    }
}

impl DaCard {
    pub fn read(n: Node<'_>) -> DaCard {
        DaCard { id: id_text(n, "id"), name: word(n, "name"), effects: each_of(n, "effects", DaEffect::read) }
    }
}

impl DaData {
    pub fn read(root: Node<'_>) -> DaData {
        DaData {
            base_def: or(opt(root, "dummyBaseDef"), DEFAULT_ENEMY_DEF),
            default_season: id_text(root, "defaultSeasonId"),
            bosses: each_of(root, "bosses", DaBoss::read),
            cards: each_of(root, "buffs", DaCard::read),
            seasons: each_of(root, "seasons", DaSeason::read),
        }
    }

    pub fn load(dir: &str) -> Result<DaData, Fault> {
        let doc = Doc::parse(&read_file(&format!("{dir}/da_effects.json"))?)?;
        Ok(DaData::read(doc.root()))
    }

    pub fn season_on(&self, day: &str) -> Option<usize> {
        let mut last: Option<usize> = None;
        for i in 0..self.seasons.len() {
            let s = &self.seasons[i];
            if s.start.is_empty() || s.start.as_str() > day {
                continue;
            }
            if day < s.end.as_str() {
                return Some(i);
            }
            last = Some(i);
        }
        if last.is_some() {
            return last;
        }
        for i in 0..self.seasons.len() {
            if self.seasons[i].id == self.default_season {
                return Some(i);
            }
        }
        if self.seasons.is_empty() { None } else { Some(self.seasons.len() - 1) }
    }

    pub fn season(&self, id: &str, day: &str) -> Option<usize> {
        for i in 0..self.seasons.len() {
            if self.seasons[i].id == id {
                return Some(i);
            }
        }
        self.season_on(day)
    }

    pub fn bosses_in(&self, season: Option<usize>) -> Vec<usize> {
        let mut out: Vec<usize> = Vec::new();
        if let Some(s) = season {
            for e in &self.seasons[s].enemies {
                let at = self.bosses.iter().position(|b| b.id == e.id).unwrap_or(self.bosses.len());
                if at < self.bosses.len() {
                    out.push(at);
                }
            }
        }
        if out.is_empty() { (0..self.bosses.len()).collect::<Vec<_>>() } else { out }
    }

    pub fn cards_in(&self, season: Option<usize>) -> Vec<usize> {
        let mut out: Vec<usize> = Vec::new();
        if let Some(s) = season {
            for id in &self.seasons[s].cards {
                let at = self.cards.iter().position(|c| c.id == *id).unwrap_or(self.cards.len());
                if at < self.cards.len() {
                    out.push(at);
                }
            }
        }
        if out.is_empty() { (0..self.cards.len().min(3)).collect::<Vec<_>>() } else { out }
    }

    pub fn stage_of(&self, boss: usize, season: Option<usize>) -> Option<DaStage> {
        let b = &self.bosses[boss];
        let mut at = 0;
        if let Some(s) = season {
            for e in &self.seasons[s].enemies {
                if e.id == b.id {
                    at = e.stage;
                    break;
                }
            }
        }
        if at < b.stages.len() {
            return Some(b.stages[at].clone());
        }
        for s in &b.stages {
            if !s.effects.is_empty() {
                return Some(s.clone());
            }
        }
        b.fallback.clone()
    }

    pub fn boss_res(&self, boss: Option<usize>, season: Option<usize>, element: Attr) -> f64 {
        let Some(at) = boss else {
            return 0.0;
        };
        let name = match element.base() {
            Attr::Physical => "Physical",
            Attr::Fire => "Fire",
            Attr::Ice => "Ice",
            Attr::Electric => "Electric",
            Attr::Ether => "Ether",
            Attr::Wind => "Wind",
            _ => {
                return 0.0;
            }
        };
        let b = &self.bosses[at];
        if let Some(s) = season {
            for e in &self.seasons[s].enemies {
                if e.id != b.id {
                    continue;
                }
                for m in &e.mult {
                    if m.0 == name {
                        return m.1 - 1.0;
                    }
                }
                break;
            }
        }
        for m in &b.mult {
            if m.0 == name {
                return m.1 - 1.0;
            }
        }
        0.0
    }
}

impl DaEffect {
    pub fn picked(&self, c: &PatchChange) -> bool {
        if c.old.is_empty() || c.new.is_empty() || abs(self.value - c.old[0]) >= 0.000000001 {
            return false;
        }
        c.effect.iter().all(|want| self.raw.iter().any(|f| f.0 == want.0 && f.1 == want.1))
    }
}

pub fn patched_effects(effects: &[DaEffect], changes: &[PatchChange]) -> Vec<DaEffect> {
    let mut out = effects.to_vec();
    for e in out.iter_mut() {
        for c in changes {
            if !e.picked(c) {
                continue;
            }
            e.value = c.new[0];
            break;
        }
    }
    out
}
#[derive(Clone)]
pub struct Tier {
    pub key: String,
    pub n: f64,
    pub met: bool,
}

impl DaEffect {
    fn tier(&self, classes: &[Class]) -> Option<Tier> {
        if let Some(n) = self.min_anomaly {
            return Some(Tier { key: "anom".to_string(), n, met: count_of(classes, "Anomaly") >= n });
        }
        let Some(s) = &self.min_specialty else {
            return None;
        };
        Some(Tier { key: format!("spec:{}", s.0), n: s.1, met: count_of(classes, &s.0) >= s.1 })
    }
}

fn count_of(classes: &[Class], name: &str) -> f64 {
    let mut n: f64 = 0.0;
    for &c in classes {
        if c.name() == name {
            n += 1.0;
        }
    }
    n
}
pub fn da_lines(card: &Option<DaCard>, stage: &Option<DaStage>, stacks: f64, classes: &[Class]) -> Vec<DaLine> {
    let mut all: Vec<(DaEffect, bool)> = Vec::new();
    if let Some(c) = card {
        for e in &c.effects {
            all.push((e.clone(), true));
        }
    }
    let mut modelled = false;
    if let Some(s) = stage {
        modelled = s.model.is_some();
        for e in &s.effects {
            all.push((e.clone(), false));
        }
    }
    let mut best = Map::<String, f64>::default();
    for (e, _) in &all {
        if let Some(t) = e.tier(classes)
            && t.met
        {
            let key = format!("{}|{}", e.stat, t.key);
            best.insert(key.clone(), best.get(&key).copied().unwrap_or(0.0).max(t.n));
        }
    }
    let mut out: Vec<DaLine> = Vec::new();
    for (e, is_card) in &all {
        if let Some(t) = e.tier(classes)
            && (!t.met || best.get(&format!("{}|{}", e.stat, t.key)).copied().unwrap_or(0.0) != t.n)
        {
            continue;
        }
        let value = if e.per_stack && stacks > 0.0 { e.value * stacks } else { e.value };
        if value == 0.0 {
            continue;
        }
        let mut source = String::new();
        if *is_card {
            if let Some(c) = card {
                source = c.name.clone();
            }
        } else if let Some(s) = stage {
            source = s.name.clone();
        }
        let live = (e.per_stack || e.gated) && !*is_card && modelled;
        out.push(DaLine {
            source,
            card: *is_card,
            stat_name: e.stat.clone(),
            stat: DaStat::of(&e.stat),
            value,
            per_stack: if e.per_stack { Some(e.value) } else { None },
            modelled: live,
            series: if !live {
                String::new()
            } else if e.series.is_empty() {
                "stacks".to_string()
            } else {
                e.series.clone()
            },
            gated: live && e.gated && !e.per_stack,
            unseen: if *is_card { String::new() } else { e.unseen.clone() },
            skills: e.skills.clone(),
            element: if e.stat == "dmgPct" || e.stat == "resShred" { Attr::of(&e.element).for_damage() } else { Attr::of(&e.element) },
            specialty: Class::of(&e.specialty),
            no_anomaly: e.no_anomaly,
            aftershock: e.aftershock,
            abloom: e.abloom,
            in_stun: e.in_stun,
            out_of_stun: e.out_of_stun,
        });
    }
    out
}
