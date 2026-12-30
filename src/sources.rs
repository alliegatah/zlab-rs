use crate::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Piece {
    None,
    Engine,
    Four,
    Two,
    Set,
}

#[derive(Clone)]
pub struct TermName {
    pub text: String,
    pub bare: String,
    pub root: String,
    pub caster: Option<usize>,
    pub piece: Piece,
    pub item: usize,
    pub own_stat: bool,
    pub abnormal: bool,
}

#[derive(Clone)]
pub struct StatName {
    pub text: String,
    pub bucket: Option<usize>,
    pub flips: bool,
    pub shred: bool,
    pub lock: Attr,
    pub own_total: bool,
}

#[derive(Clone, Copy)]
pub struct Logged {
    pub stat: usize,
    pub name: usize,
    pub value: f64,
}

#[derive(Clone)]
pub struct Sources {
    pub names: Vec<TermName>,
    pub stats: Vec<StatName>,
    pub lists: Vec<Vec<Logged>>,
    pub own: Vec<usize>,
    pub target: Vec<usize>,
    pub hit: Vec<Vec<Logged>>,
    pub any: bool,
    pub name_at: Map<String, usize>,
    pub stat_at: Map<String, usize>,
    pub list_at: Map<String, usize>,
}

fn lock_of(name: &str) -> Attr {
    match name {
        "Elec" => Attr::Electric,
        "Physics" | "Physical" => Attr::Physical,
        "Fire" => Attr::Fire,
        "Ice" | "Frost" => Attr::Ice,
        "Ether" => Attr::Ether,
        "Wind" => Attr::Wind,
        _ => Attr::Unset,
    }
}
fn source_stat(name: &str) -> Option<usize> {
    match name {
        "AddedDamageRatio" | "AddedBuffDamageRatio" | "AddedWoundRatio" => Some(DMG_BONUS),
        "BuffDamageRatio" => Some(ANOM_DMG),
        "CriticalDelta" => Some(CRIT_RATE),
        "CriticalDamageRatioDelta" => Some(CRIT_DMG),
        "BaseAttackRatio" => Some(ATK_PCT),
        "BaseAttackDelta" => Some(FLAT_ATK),
        "PenetrationRatio" | "PenRatio" => Some(PEN_RATIO),
        "PenetrationDelta" => Some(FLAT_PEN),
        "ResIgnoreRatio" => Some(RES_IGNORE),
        "ElementMysteryDelta" | "ElementMystery" => Some(AP),
        "DefenceRatio" => Some(DEF_SHRED),
        "AddedSkipDefDamageRatio" => Some(SHEER_PCT),
        "MaxHPRatio" => Some(HP_PCT),
        "AddedSharpDamageRatio" => Some(SHARP),
        "SharpCriticalDamage" => Some(LACERATION),
        "SkipDefAttackDelta" => Some(FLAT_SHEER),
        "DefenceDelta" => Some(FLAT_DEF),
        _ => None,
    }
}
fn letters_after_underscore(s: &str) -> usize {
    let mut i = s.len();
    while i > 0 && s.as_bytes()[i - 1].is_ascii_alphabetic() {
        i -= 1;
    }
    if i > 0 && i < s.len() && s.as_bytes()[i - 1] == b'_' { i - 1 } else { s.len() }
}
fn is_resist(s: &str) -> bool {
    if !s.ends_with("DamageResist") || s.len() == 12 {
        return false;
    }
    for i in 0..s.len() {
        if !s.as_bytes()[i].is_ascii_alphabetic() {
            return false;
        }
    }
    true
}
pub fn stat_bucket(stat: &str) -> Option<usize> {
    if let Some(b) = source_stat(stat) {
        return Some(b);
    }
    if let Some(b) = source_stat(&stat[0..letters_after_underscore(stat)]) {
        return Some(b);
    }
    if is_resist(stat) { Some(RES_IGNORE) } else { None }
}
pub fn stat_lock(stat: &str) -> Attr {
    let cut = letters_after_underscore(stat);
    if cut < stat.len() { lock_of(&stat[cut + 1..stat.len()]) } else { Attr::Unset }
}
impl StatName {
    pub fn of(text: &str) -> StatName {
        let mut lock = stat_lock(text);
        if lock == Attr::Unset && is_resist(text) {
            lock = lock_of(&text[0..text.len() - 12]);
        }
        StatName {
            bucket: stat_bucket(text),
            flips: text == "DefenceRatio" || text.ends_with("DamageResist"),
            shred: text == "DefenceRatio",
            lock,
            own_total: is_own_total(text),
            text: text.to_string(),
        }
    }
}

pub fn digits_from(s: &str, from: usize, most: usize) -> usize {
    let mut i = from;
    while i < s.len() && i - from < most && s.as_bytes()[i].is_ascii_digit() {
        i += 1;
    }
    i
}
fn after_word(s: &str, from: usize, word: &str) -> usize {
    if from + word.len() > s.len() || &s[from..from + word.len()] != word {
        return from;
    }
    let i = from + word.len();
    if i < s.len() && s.as_bytes()[i] == b'_' { i + 1 } else { i }
}
fn disc_code(code: &str) -> (Piece, usize) {
    let piece: Piece = match code.as_bytes()[2] {
        b'4' => Piece::Four,
        b'2' => Piece::Two,
        _ => Piece::Set,
    };
    (piece, parse_count(&code[3..code.len()]).unwrap_or(0))
}
pub fn item_of(name: &str) -> (Piece, usize) {
    let low = name.to_lowercase();
    let mut from = 0;
    while from < low.len() {
        let at = find_from(&low, "weapon", from).unwrap_or(low.len());
        if at == low.len() {
            break;
        }
        let mut i = after_word(&low, at, "weapon");
        i = after_word(&low, i, "ability");
        let end = digits_from(&low, i, 5);
        if end >= i + 3 {
            return (Piece::Engine, parse_count(&low[i..end]).unwrap_or(0));
        }
        from = at + 6;
    }
    if name.len() > 6 && name.as_bytes()[0] == b'W' && name.as_bytes()[6] == b'_' && digits_from(name, 1, 5) == 6 {
        return (Piece::Engine, parse_count(&name[1..6]).unwrap_or(0));
    }
    from = 0;
    while from < name.len() {
        let at = find_from(name, "Suit", from).unwrap_or(name.len());
        if at == name.len() {
            break;
        }
        let mut i = after_word(name, at, "Suit");
        i = after_word(name, i, "Ability");
        let end = digits_from(name, i, 8);
        if end >= i + 7 {
            return disc_code(&name[i..end]);
        }
        from = at + 4;
    }
    for i in 0..name.len() {
        if name.as_bytes()[i] != b'_' || i + 9 > name.len() || name.as_bytes()[i + 1] != b'5' || name.as_bytes()[i + 2] != b'0' {
            continue;
        }
        if name.as_bytes()[i + 3] != b'2' && name.as_bytes()[i + 3] != b'4' {
            continue;
        }
        if digits_from(name, i + 1, 9) == i + 9 {
            return disc_code(&name[i + 1..i + 9]);
        }
    }
    (Piece::None, 0)
}
impl TermName {
    pub fn of(text: &str, r: &Registry, cast: &mut Cast) -> TermName {
        let mut bare = text.to_string();
        let mut root = text.to_string();
        let mut caster: Option<usize> = None;
        if let Some(b) = last_brackets(text) {
            caster = Some(cast.add(&r.names, &b.1));
            bare = text[0..b.0].trim_end().to_string();
            root = bare.clone();
            while let Some(c) = last_brackets(&root) {
                root = root[0..c.0].trim_end().to_string();
            }
        }
        let (piece, item) = item_of(text);
        TermName { own_stat: names_own_stat(text), abnormal: is_abnormal_buff(text), text: text.to_string(), bare, root, caster, piece, item }
    }
}

impl Sources {
    pub fn name(&mut self, text: &str, r: &Registry, cast: &mut Cast) -> usize {
        if let Some(i) = self.name_at.get(text).copied() {
            return i;
        }
        let i = self.names.len();
        self.names.push(TermName::of(text, r, cast));
        self.name_at.insert(text.to_string(), i);
        i
    }

    pub fn list(&mut self, text: &str, r: &Registry, cast: &mut Cast) -> usize {
        if let Some(i) = self.list_at.get(text).copied() {
            return i;
        }
        let mut out: Vec<Logged> = Vec::new();
        for t in terms_of(text) {
            let stat = self.stat_at.get(&t.stat).copied().unwrap_or(self.stats.len());
            if stat == self.stats.len() {
                self.stats.push(StatName::of(&t.stat));
                self.stat_at.insert(t.stat.clone(), stat);
            }
            out.push(Logged { stat, name: self.name(&t.name, r, cast), value: t.value });
        }
        let i = self.lists.len();
        self.lists.push(out);
        self.list_at.insert(text.to_string(), i);
        i
    }

    pub fn on_hit(&self, h: &Hit, list: usize, own_name: usize) -> Vec<Logged> {
        let mut out = self.lists[list].clone();
        let mut copy: Option<usize> = None;
        let mut sum: f64 = 0.0;
        for t in &out {
            if self.stats[t.stat].text != "CriticalDelta" {
                continue;
            }
            if self.names[t.name].own_stat {
                return out;
            }
            if let Some(c) = copy {
                if c != t.name {
                    return out;
                }
            } else {
                copy = Some(t.name);
            }
            sum += t.value;
        }
        let Some(owner) = copy else {
            return out;
        };
        let Some(rate) = h.crit_rate_pct else {
            return out;
        };
        if abs(sum - rate / 100.0) > 0.0005 {
            return out;
        }
        for t in out.iter_mut() {
            if t.name != owner {
                continue;
            }
            let stat = self.stats[t.stat].text.as_str();
            let mut own = self.names[owner].abnormal || self.stats[t.stat].own_total;
            if !own && let Some(x) = kv(&h.attacker_stats, &format!("Actor_{stat}")) {
                own = h.is_anomaly || near(t.value, x);
            }
            if !own && let Some(x) = h.sheer_force {
                own = stat == "SkipDefAttackDelta" && near(t.value, x);
            }
            if own {
                t.name = own_name;
            }
        }
        out
    }

    pub fn read(hits: &[Hit], r: &Registry, cast: &mut Cast) -> Sources {
        let mut s = Sources {
            name_at: Map::default(),
            stat_at: Map::default(),
            list_at: Map::default(),
            names: Vec::new(),
            stats: Vec::new(),
            lists: Vec::new(),
            own: Vec::new(),
            target: Vec::new(),
            hit: Vec::new(),
            any: false,
        };
        let own_name = s.name(OWN_STAT, r, cast);
        let none = s.list("", r, cast);
        for h in hits {
            if !h.ours {
                s.own.push(none);
                s.target.push(none);
                s.hit.push(Vec::new());
                continue;
            }
            s.any = s.any || !h.attacker_stat_sources.is_empty() || !h.hit_modifier_sources.is_empty();
            let own = s.list(&h.attacker_stat_sources, r, cast);
            s.own.push(own);
            let target = s.list(&h.target_stat_sources, r, cast);
            s.target.push(target);
            let list = s.list(&h.hit_modifier_sources, r, cast);
            s.hit.push(s.on_hit(h, list, own_name));
        }
        s
    }
}

impl Analysis {
    pub fn term_bucket(&self, t: Logged, own: bool, i: usize) -> Option<(usize, f64)> {
        let s = &self.sources.stats[t.stat];
        if s.lock != Attr::Unset && self.info[i].attr != Attr::Unset && !s.lock.reaches(self.info[i].attr) {
            return None;
        }
        let bucket = s.bucket?;
        if own && s.shred {
            return Some((DEF_PCT, t.value));
        }
        Some((bucket_on(bucket, &self.report.rows[i]), if s.flips { -t.value } else { t.value }))
    }

    pub fn each_term(&self, i: usize) -> Vec<(Logged, bool)> {
        let mut out: Vec<(Logged, bool)> = Vec::new();
        for t in &self.sources.lists[self.sources.own[i]] {
            out.push((*t, true));
        }
        for t in &self.sources.hit[i] {
            out.push((*t, false));
        }
        out
    }
}
