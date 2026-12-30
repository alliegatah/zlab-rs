use crate::*;

pub const ULT_CUT_IN: [(usize, f64, f64); 54] = [
    (1021012, 60.0, 90.0),
    (1031304, 30.0, 180.0),
    (1031305, 150.0, 290.0),
    (1041017, 50.0, 80.0),
    (1051016, 200.0, 230.0),
    (1081019, 220.0, 240.0),
    (1091018, 270.0, 350.0),
    (1101401, 60.0, 120.0),
    (1131019, 110.0, 110.0),
    (1141021, 90.0, 190.0),
    (1151017, 640.0, 690.0),
    (1161019, 20.0, 80.0),
    (1171017, 150.0, 220.0),
    (1181010, 170.0, 240.0),
    (1201014, 290.0, 350.0),
    (1201024, 1110.0, 1150.0),
    (1211017, 50.0, 160.0),
    (1211018, 50.0, 150.0),
    (1221016, 120.0, 160.0),
    (1261018, 70.0, 130.0),
    (1281014, 140.0, 160.0),
    (1301015, 150.0, 200.0),
    (1301016, 2360.0, 2450.0),
    (1311013, 320.0, 520.0),
    (1321016, 60.0, 90.0),
    (1331014, 200.0, 240.0),
    (1361014, 100.0, 140.0),
    (1391014, 330.0, 390.0),
    (1401016, 60.0, 150.0),
    (1411012, 90.0, 150.0),
    (1421013, 90.0, 130.0),
    (1431025, 100.0, 120.0),
    (1431027, 190.0, 240.0),
    (1451017, 730.0, 820.0),
    (1451024, 60.0, 180.0),
    (1461015, 480.0, 930.0),
    (1471021, 290.0, 350.0),
    (1481017, 500.0, 560.0),
    (1491012, 10.0, 470.0),
    (1501016, 150.0, 200.0),
    (1511012, 170.0, 250.0),
    (1521013, 40.0, 110.0),
    (1541018, 150.0, 210.0),
    (1551014, 160.0, 180.0),
    (1551015, 720.0, 750.0),
    (1551016, 130.0, 160.0),
    (1561014, 90.0, 210.0),
    (1571019, 290.0, 410.0),
    (1581016, 70.0, 180.0),
    (1591016, 10.0, 70.0),
    (1611021, 40.0, 80.0),
    (1621012, 200.0, 350.0),
    (1631013, 10.0, 120.0),
    (1641013, 30.0, 180.0),
];

pub const PROMPT_CLOSE: f64 = 1500.0;

pub const ASTRA_CLOSE: f64 = 1000.0;

pub const WINDOW_EARLY: f64 = 50.0;

#[derive(Clone, Copy)]
pub struct Entry {
    pub t: f64,
    pub who: usize,
    pub from: Option<usize>,
    pub inferred: bool,
}

#[derive(Clone, Default)]
pub struct AidEntries {
    pub real: Vec<Entry>,
    pub inferred: Vec<Entry>,
    pub source: String,
    pub exact: bool,
    pub prompts: Option<Vec<Rebuilt>>,
}

#[derive(Clone, Copy)]
pub struct PromptWindow {
    pub s: f64,
    pub e: f64,
    pub holder: usize,
    pub close: f64,
}

#[derive(Clone)]
pub struct Prompts {
    pub windows: Option<Vec<PromptWindow>>,
    pub staying: Map<usize, Vec<Span>>,
    pub defending: Map<usize, Vec<f64>>,
    pub ult_switches: Map<usize, Vec<f64>>,
    pub spends: Option<Vec<f64>>,
}

#[derive(Clone)]
pub struct Rebuilt {
    pub s: f64,
    pub e: f64,
    pub close: f64,
    pub holder: usize,
    pub rule: usize,
    pub presence: Vec<f64>,
}

#[derive(Clone)]
pub struct Rule {
    pub caster: String,
    pub window: f64,
    pub close: f64,
    pub unique: bool,
    pub any_field: bool,
    pub aid_cooldown: f64,
    pub after_switch: f64,
}

pub fn rules() -> Vec<Rule> {
    vec![
        Rule { caster: "Astra Yao".to_string(), window: 1500.0, close: ASTRA_CLOSE, unique: true, any_field: true, aid_cooldown: 0.0, after_switch: 0.0 },
        Rule { caster: "Velina".to_string(), window: 500.0, close: PROMPT_CLOSE, unique: false, any_field: true, aid_cooldown: 0.0, after_switch: 0.0 },
        Rule { caster: "Cissia".to_string(), window: 500.0, close: PROMPT_CLOSE, unique: false, any_field: false, aid_cooldown: 0.0, after_switch: 0.0 },
        Rule { caster: "Norma".to_string(), window: 500.0, close: PROMPT_CLOSE, unique: false, any_field: false, aid_cooldown: 5000.0, after_switch: 0.0 },
        Rule { caster: "Sunna".to_string(), window: 500.0, close: PROMPT_CLOSE, unique: true, any_field: false, aid_cooldown: 0.0, after_switch: 700.0 },
        Rule { caster: "Rina".to_string(), window: 500.0, close: PROMPT_CLOSE, unique: true, any_field: true, aid_cooldown: 0.0, after_switch: 0.0 },
        Rule { caster: "Nicole".to_string(), window: 500.0, close: PROMPT_CLOSE, unique: true, any_field: false, aid_cooldown: 0.0, after_switch: 0.0 },
        Rule { caster: "Yuzuha".to_string(), window: 500.0, close: PROMPT_CLOSE, unique: true, any_field: false, aid_cooldown: 0.0, after_switch: 0.0 },
    ]
}
#[derive(Clone, Copy)]
pub struct Opening {
    pub id: usize,
    pub lead: f64,
    pub first: bool,
}

fn opening(id: usize, lead: f64, first: bool) -> Option<Opening> {
    Some(Opening { id, lead, first })
}
fn astra_opens(name: &str) -> bool {
    match name {
        "Attack Branch Single #01"
        | "Attack Branch Combo #01"
        | "Attack Branch SingAttack Single #01"
        | "Attack Branch SingAttack Combo #01"
        | "Attack Branch SingAttack Perfect #01"
        | "Attack Branch Combo #03"
        | "SwitchIn Attack #01"
        | "SwitchIn Attack Ex #01" => true,
        _ => false,
    }
}
fn ends_or_blank(name: &str, tail: &str) -> bool {
    name.is_empty() || name.ends_with(tail)
}
fn opening_of(rule: usize, skill: &str, name: &str) -> Option<Opening> {
    match rule {
        0 => {
            if astra_opens(name) {
                opening(0, 0.0, false)
            } else {
                None
            }
        }
        1 => match skill {
            "1561006" => {
                if name.is_empty() || name == "Attack Normal Enhance #02" {
                    opening(0, 0.0, false)
                } else {
                    None
                }
            }
            "1561014" => {
                if name.is_empty() || name == "Attack SwitchIn Attack Ex #04 02" {
                    opening(1, 140.0, false)
                } else {
                    None
                }
            }
            _ => None,
        },
        2 => match skill {
            "1521008" | "1521009" | "1521012" | "1521013" => opening(0, 0.0, false),
            "1521006" => opening(1, -690.0, true),
            _ => None,
        },
        3 => {
            if skill == "1571005" {
                opening(0, 0.0, false)
            } else {
                None
            }
        }
        4 => match skill {
            "1491018" => {
                if ends_or_blank(name, "#Cat 07") {
                    opening(0, 0.0, false)
                } else {
                    None
                }
            }
            "1491008" => {
                if ends_or_blank(name, "#Cat 06") {
                    opening(1, 0.0, false)
                } else {
                    None
                }
            }
            "1491012" => {
                if ends_or_blank(name, "Ex #04") {
                    opening(2, 0.0, false)
                } else {
                    None
                }
            }
            _ => None,
        },
        5 => match skill {
            "1211009" => opening(0, -110.0, true),
            "1211017" => opening(1, 0.0, true),
            "1211016" => {
                if ends_or_blank(name, "SwitchIn Attack #01 02") || name.ends_with("SwitchIn Attack #02") {
                    opening(2, 0.0, false)
                } else {
                    None
                }
            }
            _ => None,
        },
        6 => match skill {
            "1031105" => {
                if ends_or_blank(name, "Bullet #03") {
                    opening(0, 0.0, false)
                } else {
                    None
                }
            }
            "1031304" | "1031301" | "1031302" => opening(1, 0.0, false),
            _ => None,
        },
        _ => match skill {
            "1411007" | "1411008" => {
                if ends_or_blank(name, "#Explode") {
                    opening(0, 0.0, false)
                } else {
                    None
                }
            }
            "1411012" => {
                if ends_or_blank(name, "Ex #02 03") {
                    opening(1, 0.0, false)
                } else {
                    None
                }
            }
            "1411011" => {
                if ends_or_blank(name, "SwitchIn Attack #02") {
                    opening(2, 0.0, false)
                } else {
                    None
                }
            }
            _ => None,
        },
    }
}
pub fn rebuilt_prompts(hits: &[Hit], info: &[HitInfo], cast: &Cast) -> Vec<Rebuilt> {
    let mut out: Vec<Rebuilt> = Vec::new();
    let list = rules();
    for n in 0..list.len() {
        let rule = &list[n];
        let Some(caster) = cast.find(&rule.caster) else {
            continue;
        };
        let mut times: Vec<f64> = Vec::new();
        let mut presence: Vec<f64> = Vec::new();
        let mut last = Map::<String, f64>::default();
        for i in 0..hits.len() {
            let h = &hits[i];
            if !h.ours || h.is_anomaly || info[i].who != caster {
                continue;
            }
            let t = h.ms();
            if n == 4 && h.skill_id == "1491008" && ends_or_blank(&h.client_name, "ExSpecial 02 #01") {
                presence.push(t);
            }
            let Some(o) = opening_of(n, &h.skill_id, &h.client_name) else {
                continue;
            };
            if o.first {
                let key = format!("{}|{}", o.id, h.skill_id);
                let before = last.get(&key).copied();
                last.insert(key, t);
                if let Some(p) = before
                    && t - p < USE_GAP
                {
                    continue;
                }
            }
            times.push(t + o.lead);
        }
        times.sort_by(|&a, &b| up(a, b));
        let mut open = false;
        for &t in &times {
            if open && t <= out[out.len() - 1].e {
                if !rule.unique
                    && let Some(last) = out.last_mut()
                {
                    last.e = t + rule.window;
                }
                continue;
            }
            open = true;
            out.push(Rebuilt { s: t, e: t + rule.window, close: rule.close, holder: caster, rule: n, presence: presence.clone() });
        }
    }
    out.sort_by(|a, b| up(a.s, b.s));
    out
}
fn prompt_caster(modifier: &str, caster: &str) -> bool {
    match modifier {
        "Modifier_AidAttackTag" => match caster {
            "Astra Yao" | "Norma" | "Sunna" | "Rina" | "Nicole" | "Yuzuha" => true,
            _ => false,
        },
        "AidAttack_Common_Modifier" => caster == "Velina",
        "AidAttackTagModifier" => caster == "Cissia",
        _ => false,
    }
}
fn add_to<T>(m: &mut Map<usize, Vec<T>>, key: usize, x: T) {
    m.entry(key).or_default().push(x);
}
impl Prompts {
    pub fn of(log: Node<'_>, r: &Registry, cast: &mut Cast, e: &Events) -> Option<Prompts> {
        let mut out = Prompts { staying: Map::default(), defending: Map::default(), ult_switches: Map::default(), windows: None, spends: None };
        if let Some(spans) = &e.spans {
            let mut windows: Vec<PromptWindow> = Vec::new();
            let mut astra = Map::<usize, Vec<Span>>::default();
            for x in spans {
                if !x.stat.is_empty() {
                    continue;
                }
                let n = SpanName::of(&x.buff);
                let caster: Option<usize> = if n.caster.is_empty() { None } else { Some(cast.add(&r.names, &n.caster)) };
                if starts_word(&n.modifier, "OverrideAidAttackWindowTimeModifier") {
                    add_to(&mut astra, x.holder, Span { s: x.start, e: x.end });
                }
                if is_staying(&n.modifier) {
                    add_to(&mut out.staying, x.holder, Span { s: x.start, e: x.end });
                }
                if caster == Some(x.holder) {
                    match n.modifier.as_str() {
                        "HeavyParryAidContralModifier" | "LightParryAidContralModifier" | "WitchModifier_ParryAid" | "WitchModifier_EvadeAid" => {
                            add_to(&mut out.defending, x.holder, x.start);
                        }
                        "ExQTEModifier" => {
                            add_to(&mut out.ult_switches, x.holder, x.start);
                        }
                        _ => {}
                    }
                }
                if let Some(c) = caster
                    && prompt_caster(&n.modifier, &cast.names[c])
                {
                    windows.push(PromptWindow { s: x.start, e: x.end, holder: x.holder, close: PROMPT_CLOSE });
                }
            }
            for w in windows.iter_mut() {
                if !w.e.is_finite() {
                    continue;
                }
                if let Some(a) = astra.get(&w.holder).cloned()
                    && in_spans(&merge_spans(&a), w.e)
                {
                    w.close = ASTRA_CLOSE;
                }
            }
            windows.sort_by(|a, b| up(a.s, b.s));
            let mut merged = Map::<usize, Vec<Span>>::default();
            for &k in out.staying.keys() {
                merged.insert(k, merge_spans(&out.staying.get(&k).cloned().unwrap_or_default()));
            }
            out.staying = merged;
            out.windows = Some(windows);
            return Some(out);
        }
        let t = table_at(log, "resourceEvents")?;
        let mut seen = false;
        let mut spends: Vec<f64> = Vec::new();
        for i in 0..t.rows.len() {
            let who = cast.add(&r.names, &t.text(i, "member"));
            if !cast.is(who, "Astra Yao") {
                continue;
            }
            seen = true;
            if t.text(i, "resource") == "Energy" && t.num(i, "change").unwrap_or(0.0) < 0.0 && starts_word(&t.text(i, "source"), "ListenSwitchAidModifier") {
                spends.push(t.num(i, "time_s").unwrap_or(0.0) * 1000.0);
            }
        }
        if !seen {
            return None;
        }
        spends.sort_by(|&a, &b| up(a, b));
        out.spends = Some(spends);
        Some(out)
    }
}

pub fn entries_from_switch_ins(list: &[SwitchIn]) -> AidEntries {
    AidEntries {
        real: list
            .iter()
            .filter(|&s| s.avatar == Some(3.0) && (s.aid == Some(0.0) || s.aid == Some(5.0)))
            .map(|s| Entry { t: s.t, who: s.who, from: s.from, inferred: false })
            .collect::<Vec<_>>(),
        exact: true,
        ..Default::default()
    }
}
#[derive(Clone, Copy)]
pub struct Start {
    pub hit: usize,
    pub t: f64,
    pub who: usize,
    pub r#use: Option<usize>,
    pub absent: f64,
    pub rank: usize,
    pub at: f64,
    pub cast: bool,
    pub ultimate: bool,
}

pub fn is_aid_switch(skill: &str) -> bool {
    skill != "1631019" && skill != "1581015" && skill != "1431028"
}
fn is_override(h: &Hit) -> bool {
    !h.is_anomaly && h.skill_id == "1171026"
}
#[derive(Clone)]
pub struct Finder<'a> {
    pub hits: &'a [Hit],
    pub info: &'a [HitInfo],
    pub cast: Cast,
    pub moves: Vec<usize>,
    pub out: AidEntries,
}

impl<'a> Finder<'a> {
    fn outgoing(&self, t: f64, who: usize) -> Option<usize> {
        let mut lo = 0;
        let mut hi = self.moves.len();
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.hits[self.moves[mid]].ms() < t {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        if lo == 0 {
            return None;
        }
        let m = self.moves[lo - 1];
        if t - self.hits[m].ms() > 4000.0 || self.cast.same(self.info[m].who, who) { None } else { Some(self.info[m].who) }
    }

    fn last_other(&self, t: f64, who: usize) -> Option<usize> {
        let mut i = self.moves.len();
        while i > 0 {
            i -= 1;
            let m = self.moves[i];
            let mt = self.hits[m].ms();
            if mt >= t {
                continue;
            }
            if t - mt > 4000.0 {
                return None;
            }
            if !self.cast.same(self.info[m].who, who) {
                return Some(self.info[m].who);
            }
        }
        None
    }

    fn infer(&mut self, s: Start, at: f64, from: usize) {
        for e in &self.out.real {
            if self.cast.same(e.who, s.who) && abs(e.t - at) <= 1300.0 {
                return;
            }
        }
        for e in &self.out.inferred {
            if self.cast.same(e.who, s.who) && abs(e.t - at) <= 1300.0 {
                return;
            }
        }
        self.out.inferred.push(Entry { t: at, who: s.who, from: Some(from), inferred: true });
    }
}

pub fn inside(list: &Option<Vec<f64>>, s: Start) -> Option<f64> {
    let mut last: Option<f64> = None;
    if let Some(l) = list {
        for &d in l {
            if d > s.t - s.absent && d <= s.t + WINDOW_EARLY {
                last = Some(d);
            }
        }
    }
    last
}
impl AidEntries {
    pub fn find(hits: &[Hit], info: &[HitInfo], cast: &Cast, casts: &Option<Vec<Option<f64>>>, uses: &Uses, prompts: &Option<Prompts>) -> AidEntries {
        let rina = cast.find("Rina");
        let mut f = Finder {
            hits,
            info,
            cast: cast.clone(),
            out: AidEntries { source: "hits".to_string(), ..Default::default() },
            moves: (0..hits.len()).filter(|&i| hits[i].ours && is_on_field_move(&hits[i], rina == Some(info[i].who))).collect::<Vec<_>>(),
        };
        let mut last_override = Map::<usize, f64>::default();
        for i in 0..hits.len() {
            if !hits[i].ours || !is_override(&hits[i]) {
                continue;
            }
            let t = hits[i].ms();
            let who = info[i].who;
            let before = last_override.get(&who).copied();
            last_override.insert(who, t);
            if let Some(p) = before
                && t - p < 2000.0
            {
                continue;
            }
            f.out.real.push(Entry { t, who, from: f.outgoing(t, who), inferred: false });
        }
        let mut counted = Set::<usize>::default();
        for i in 0..hits.len() {
            let h = &hits[i];
            let Some(r#use) = uses.of[i] else {
                continue;
            };
            if counted.contains(&r#use) || !h.is_quick_assist() || !is_aid_switch(&h.skill_id) || is_off_field_skill(&h.skill_id) {
                continue;
            }
            let _ = counted.insert(r#use);
            f.out.real.push(Entry { t: h.ms(), who: info[i].who, from: f.outgoing(h.ms(), info[i].who), inferred: false });
        }
        f.out.real.sort_by(|a, b| up(a.t, b.t));
        let astra = cast.find("Astra Yao");
        let mut windows: Option<Vec<PromptWindow>> = None;
        let mut spends: Option<Vec<f64>> = None;
        if let Some(p) = prompts {
            windows = p.windows.clone();
            spends = p.spends.clone();
        }
        let mut starts: Vec<Start> = Vec::new();
        let mut last_skill = Map::<String, f64>::default();
        let mut last_own = Map::<usize, f64>::default();
        let mut known_uses = Set::<usize>::default();
        for &i in &f.moves {
            let who = info[i].who;
            if astra == Some(who) {
                continue;
            }
            let h = &hits[i];
            let t = h.ms();
            let key = format!("{who}|{}", h.skill_id);
            let skill_before = last_skill.get(&key).copied();
            let absent = t - last_own.get(&who).copied().unwrap_or(f64::NEG_INFINITY);
            last_skill.insert(key, t);
            last_own.insert(who, t);
            let r#use = uses.of[i];
            let fresh = if let Some(u) = r#use { !known_uses.contains(&u) } else { t - skill_before.unwrap_or(f64::NEG_INFINITY) >= USE_GAP };
            if !fresh {
                continue;
            }
            if let Some(u) = r#use {
                let _ = known_uses.insert(u);
            }
            let mut stays = windows.is_none() && h.skill_id == "1581015" && h.client_name.starts_with("Attack Finish Ex AirState");
            let mut defends = false;
            let mut s = Start { hit: i, t, who, r#use, absent, rank: 0, at: t, cast: false, ultimate: h.category == "Ultimate" };
            if windows.is_some()
                && let Some(p) = prompts
            {
                if let Some(list) = p.staying.get(&who) {
                    stays = list.iter().any(|x| x.s <= t && t <= x.e + 500.0);
                }
                defends = inside(&p.defending.get(&who).cloned(), s).is_some();
            }
            if stays {
                continue;
            }
            if let Some(c) = casts
                && let Some(at) = c[i]
            {
                s.cast = true;
                s.at = at;
            }
            let quick = h.is_quick_assist();
            s.rank = if h.category == "Chain Attack" || (h.category.contains("Assist") && !quick) || defends {
                5
            } else if (quick && is_aid_switch(&h.skill_id)) || is_override(h) {
                4
            } else if !is_aid_switch(&h.skill_id) {
                3
            } else if s.ultimate {
                2
            } else if absent >= 2000.0 {
                1
            } else {
                0
            };
            starts.push(s);
        }
        if let Some(list) = &windows {
            f.out.source = "windows".to_string();
            let mut claimed = vec![false; list.len()];
            for s in &starts {
                if s.rank < 1 {
                    continue;
                }
                let mut switched: Option<f64> = None;
                if !s.cast
                    && s.ultimate
                    && let Some(p) = prompts
                {
                    switched = inside(&p.ult_switches.get(&s.who).cloned(), *s);
                }
                let at = switched.unwrap_or(s.at);
                let lead = if switched.is_some() {
                    100.0
                } else if !s.cast && s.ultimate {
                    1400.0
                } else {
                    400.0
                };
                let mut last: Option<usize> = None;
                for k in 0..list.len() {
                    let x = &list[k];
                    if claimed[k] || x.holder == s.who || x.s > at + WINDOW_EARLY || at > x.e + x.close + lead {
                        continue;
                    }
                    claimed[k] = true;
                    last = Some(x.holder);
                }
                if let Some(holder) = last
                    && (s.rank == 2 || s.rank == 3)
                {
                    f.infer(*s, at, holder);
                }
            }
            f.out.inferred.sort_by(|a, b| up(a.t, b.t));
            return f.out.clone();
        }
        let marks: Vec<Span>;
        if let Some(list) = &spends {
            f.out.source = "spends".to_string();
            marks = list.iter().copied().map(|t| Span { s: t - 100.0, e: t + 1500.0 }).collect::<Vec<_>>();
        } else {
            let mut firsts: Vec<(f64, bool)> = Vec::new();
            let mut last = f64::NEG_INFINITY;
            for h in hits {
                if !h.ours || h.is_anomaly || h.skill_id != "1311008" {
                    continue;
                }
                let t = h.ms();
                if t - last >= 400.0 {
                    let pair = firsts.iter().position(|&w| !w.1 && t - w.0 >= 1450.0 && t - w.0 <= 1950.0);
                    if let Some(k) = pair {
                        firsts[k].1 = true;
                    } else {
                        firsts.push((t, false));
                    }
                }
                last = t;
            }
            marks = firsts.iter().copied().map(|w| Span { s: w.0 - 1300.0, e: w.0 + 100.0 }).collect::<Vec<_>>();
        }
        let mut taken = vec![false; starts.len()];
        for m in &marks {
            let mut best: Option<usize> = None;
            for k in 0..starts.len() {
                let s = &starts[k];
                if taken[k] || s.t < m.s || s.t > m.e || s.rank == 0 {
                    continue;
                }
                if let Some(b) = best
                    && (s.rank < starts[b].rank || (s.rank == starts[b].rank && s.t <= starts[b].t))
                {
                    continue;
                }
                best = Some(k);
            }
            let Some(b) = best else {
                continue;
            };
            taken[b] = true;
            if starts[b].rank >= 4 {
                continue;
            }
            if let Some(from) = f.last_other(starts[b].t, starts[b].who) {
                f.infer(starts[b], starts[b].at, from);
            }
        }
        let rebuilt = rebuilt_prompts(hits, info, cast);
        if !rebuilt.is_empty() {
            if f.out.source != "spends" {
                f.out.source = "rebuilt".to_string();
            }
            let table = rules();
            let mut live: Vec<Rebuilt> = Vec::new();
            for w in &rebuilt {
                if table[w.rule].any_field || on_field(w, table[w.rule].after_switch, &starts, hits, cast) {
                    live.push(w.clone());
                }
            }
            let mut used = vec![false; live.len()];
            let mut cooldowns: Vec<(usize, f64, f64)> = Vec::new();
            for s in &starts {
                if s.rank < 1 {
                    continue;
                }
                let ult = !s.cast && s.ultimate;
                let mut cut: Option<(usize, f64, f64)> = None;
                if ult {
                    for c in ULT_CUT_IN {
                        if c.0 as f64 == hits[s.hit].skill_id_num {
                            cut = Some(c);
                        }
                    }
                }
                let mut at = s.at;
                let mut first = at - (if ult { 1400.0 } else { 400.0 });
                let mut last = at;
                if let Some(c) = cut {
                    at = s.t - js_round((c.1 + c.2) / 2.0);
                    first = s.t - c.2 - 100.0;
                    last = s.t - c.1;
                }
                let mut holder: Option<usize> = None;
                let open = (0..live.len())
                    .filter(|&k| {
                        !used[k]
                            && live[k].holder != s.who
                            && live[k].s <= last + WINDOW_EARLY
                            && first <= live[k].e + live[k].close
                            && !cooldowns.iter().any(|&c| c.0 == live[k].holder && live[k].s > c.1 && live[k].s <= c.2)
                    })
                    .collect::<Vec<_>>();
                for &k in &open {
                    used[k] = true;
                    holder = Some(live[k].holder);
                    let wait = table[live[k].rule].aid_cooldown;
                    if s.rank == 4 && wait > 0.0 {
                        cooldowns.push((live[k].holder, at, at + wait));
                    }
                }
                if let Some(from) = holder
                    && (s.rank == 2 || s.rank == 3)
                {
                    f.infer(*s, at, from);
                }
            }
            f.out.prompts = Some(live);
        }
        f.out.inferred.sort_by(|a, b| up(a.t, b.t));
        f.out.clone()
    }
}

pub fn on_field(w: &Rebuilt, after_switch: f64, starts: &[Start], hits: &[Hit], cast: &Cast) -> bool {
    let mut own = f64::NEG_INFINITY;
    for &t in &w.presence {
        if t > w.s + WINDOW_EARLY {
            continue;
        }
        let swapped = starts.iter().any(|s| !cast.same(s.who, w.holder) && s.rank >= 1 && s.t <= t && t - s.t <= after_switch);
        if !swapped {
            own = t;
        }
    }
    let mut other = f64::NEG_INFINITY;
    for s in starts {
        if s.t > w.s + WINDOW_EARLY {
            break;
        }
        if cast.same(s.who, w.holder) {
            if !(w.rule == 4 && hits[s.hit].skill_id == "1491019") {
                own = own.max(s.t);
            }
        } else if s.rank >= 1 {
            other = s.t;
        }
    }
    other <= own
}
