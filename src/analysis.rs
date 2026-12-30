use crate::*;

pub const OLD_LUMINIZE: &str = "Core Passive: Temporal Patterns = Stilled Colors";

#[derive(Clone)]
pub struct Actor {
    pub who: usize,
    pub id: usize,
    pub element: Attr,
    pub class: Class,
    pub build: Build,
    pub screen: Option<Screen>,
    pub hits: Vec<usize>,
    pub damage: f64,
    pub start: Option<StartStats>,
}

#[derive(Clone, Copy)]
pub struct StartStats {
    pub atk: Option<f64>,
    pub hp: Option<f64>,
    pub def: Option<f64>,
    pub crit_rate: Option<f64>,
    pub crit_dmg: Option<f64>,
    pub pen_ratio: Option<f64>,
}

#[derive(Clone)]
pub struct Analysis {
    pub report: Report,
    pub cast: Cast,
    pub team: Team,
    pub info: Vec<HitInfo>,
    pub keys: Vec<Key>,
    pub statuses: Vec<Status>,
    pub seen_veils: SeenVeils,
    pub sources: Sources,
    pub combat: Vec<[f64; 3]>,
    pub actors: Vec<Actor>,
    pub owners: Owners,
    pub windows: Windows,
    pub enemy_def: f64,
    pub recovered_def: Option<f64>,
    pub duration_sec: f64,
    pub extra: Vec<Option<Buckets>>,
}

pub fn modifier(text: &str, name: &str) -> Option<usize> {
    for part in text.split(";") {
        let at = part.find("=").unwrap_or(part.len());
        if at == part.len() {
            continue;
        }
        let key = part[0..at].trim().to_lowercase();
        if key != name && key != format!("actor_{name}") {
            continue;
        }
        let v = part[at + 1..part.len()].trim();
        let mut n = 0;
        let mut i = 0;
        while i < v.len() && i < 9 && v.as_bytes()[i].is_ascii_digit() {
            n = n * 10 + (v.as_bytes()[i] - b'0') as usize;
            i += 1;
        }
        if i > 0 {
            return Some(n);
        }
    }
    None
}
pub fn override_of(modifiers: &str) -> Option<Attr> {
    let base: Attr = match modifier(modifiers, "overridedamageelement")? {
        200 => Attr::Physical,
        201 => Attr::Fire,
        202 => Attr::Ice,
        203 => Attr::Electric,
        205 => Attr::Ether,
        _ => {
            return None;
        }
    };
    Some(if base == Attr::Ice && modifier(modifiers, "variantelement").unwrap_or(0) == 1 { Attr::Frost } else { base })
}
pub fn median(xs: &[f64]) -> Option<f64> {
    if xs.is_empty() {
        return None;
    }
    let mut v = xs.to_vec();
    v.sort_by(|&a, &b| up(a, b));
    Some(v[v.len() / 2])
}
fn read_starts(log: Node<'_>, r: &Registry, cast: &Cast, actors: &mut Vec<Actor>) {
    let Some(list) = log.get("startingStats") else {
        return;
    };
    if !list.is_array() {
        return;
    }
    let mut all: Vec<(String, StartStats)> = Vec::new();
    let it = list.elems();
    for s in it {
        all.push((
            word(s, "member"),
            StartStats {
                atk: opt(s, "atk"),
                hp: opt(s, "hp"),
                def: opt(s, "def"),
                crit_rate: opt(s, "crit_rate_pct"),
                crit_dmg: opt(s, "crit_dmg_pct"),
                pen_ratio: opt(s, "pen_ratio_pct"),
            },
        ));
    }
    for a in actors.iter_mut() {
        for s in &all {
            if a.start.is_none() && r.names.id(&s.0) == a.id && a.id != 0 {
                a.start = Some(s.1);
            }
        }
        if a.start.is_some() {
            continue;
        }
        let name = cast.names[a.who].to_lowercase();
        for s in &all {
            let m = s.0.to_lowercase();
            if a.start.is_some() || m.is_empty() {
                continue;
            }
            let mut near_name = m == name;
            for w in letter_words(&name) {
                near_name = near_name || (w.len() > 2 && (m.contains(&w) || w.contains(&m)));
            }
            if near_name {
                a.start = Some(s.1);
            }
        }
    }
}
fn letter_words(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut from = 0;
    for i in 0..s.len() + 1 {
        if i < s.len() && s.as_bytes()[i].is_ascii_alphabetic() {
            continue;
        }
        if i > from {
            out.push(s[from..i].to_string());
        }
        from = i + 1;
    }
    out
}
fn combat_of(h: &Hit) -> [f64; 3] {
    if !h.ours || h.attacker_stats.is_empty() {
        return [0.0, 0.0, 0.0];
    }
    let mut def = kv(&h.attacker_stats, "Actor_DefenceRatio").unwrap_or(0.0);
    if def == 0.0 {
        def = kv(&h.attacker_stats, "Actor_BaseDefenceRatio").unwrap_or(0.0);
    }
    [kv(&h.attacker_stats, "Actor_BaseAttackRatio").unwrap_or(0.0), kv(&h.attacker_stats, "Actor_MaxHPRatio").unwrap_or(0.0), def]
}
impl Analysis {
    pub fn build(r: &Registry, log: Node<'_>, loadout: Node<'_>) -> Result<Analysis, Fault> {
        Analysis::build_mode(r, log, loadout, false)
    }

    pub fn build_site(r: &Registry, log: Node<'_>, loadout: Node<'_>) -> Result<Analysis, Fault> {
        Analysis::build_mode(r, log, loadout, true)
    }

    fn build_mode(r: &Registry, log: Node<'_>, loadout: Node<'_>, light: bool) -> Result<Analysis, Fault> {
        let crew = Crew::read(log, loadout, r)?;
        let mut report = if light { Report::build_light(log, Some(&crew), &r.names)? } else { Report::build(log, Some(&crew), &r.names)? };
        let builds = &crew.builds;
        let mut cast = Cast::new();
        let mut info: Vec<HitInfo> = Vec::new();
        for h in report.rows.iter_mut() {
            let who = cast.add(&r.names, &h.attacker);
            if !cast.names[who].is_empty() && cast.names[who] != h.attacker {
                h.attacker = cast.names[who].clone();
            }
            if !h.is_anomaly && h.skill_id.is_empty() && h.ability.trim() == OLD_LUMINIZE {
                h.is_anomaly = true;
                h.category = "Luminize".to_string();
                h.ability = "Luminize".to_string();
            }
            let logged = Attr::of(&h.element);
            let swapped = override_of(&h.other_modifiers);
            let mut cause_stun: Option<bool> = None;
            if h.ours && !h.is_anomaly {
                let id = h.skill_key();
                if r.stun_agents.contains(&id[0..id.len().min(4)]) {
                    cause_stun = Some(if let Some(names) = r.stun_hits.get(&id) { names.iter().any(|it| it == &h.client_name) } else { false });
                }
            }
            info.push(HitInfo { who, actor: None, attr: swapped.unwrap_or(logged), logged, agent: Attr::Unset, overridden: swapped.is_some(), cause_stun });
        }
        let mut actors: Vec<Actor> = Vec::new();
        for b in builds {
            let mut name = r.names.of(b.agent);
            if name.is_empty() {
                name = plain(b.agent as f64);
            }
            let who = cast.add(&r.names, &name);
            let mut a = Actor {
                who,
                id: b.agent,
                element: Attr::Unset,
                class: Class::Unset,
                screen: Screen::of(b, r),
                build: b.clone(),
                hits: Vec::new(),
                damage: 0.0,
                start: None,
            };
            if let Some(base) = r.agents.get(&a.id) {
                a.element = base.element;
                a.class = base.class;
            }
            actors.push(a);
        }
        read_starts(log, r, &cast, &mut actors);
        let mut same: Vec<Vec<bool>> = Vec::new();
        for a in &actors {
            same.push((0..cast.names.len()).map(|c| cast.same(c, a.who)).collect::<Vec<_>>());
        }
        for i in 0..info.len() {
            for n in 0..actors.len() {
                if !same[n][info[i].who] {
                    continue;
                }
                if info[i].actor.is_none() {
                    info[i].actor = Some(n);
                    info[i].agent = actors[n].element;
                }
                if report.rows[i].ours {
                    actors[n].hits.push(i);
                    actors[n].damage += report.rows[i].damage;
                }
            }
        }
        let who = info.iter().map(|i| i.who).collect::<Vec<_>>();
        let known = actors.iter().map(|a| a.who).collect::<Vec<_>>();
        let screens = actors.iter().map(|a| a.screen.clone()).collect::<Vec<_>>();
        let owners =
            Owners::find(&report.rows, &r.names, &cast.names, Suspects { who: &who, ids: &cast.ids, known: &known, screens: &screens, atks: Vec::new() });
        let windows = Windows::find(&report.rows, &info);
        let mut shown: Vec<f64> = Vec::new();
        let mut recovered: Vec<f64> = Vec::new();
        let mut last = crew.seconds;
        for i in 0..report.rows.len() {
            let h = &report.rows[i];
            if h.ours {
                last = last.max(h.time_sec);
            }
            if !h.ours || h.def_mult.is_none() {
                continue;
            }
            if let Some(d) = h.enemy_def {
                let left = 1.0 - clamp01(h.enemy_def_reduction_pct.unwrap_or(0.0) / 100.0);
                if d > 0.0 && left > 0.0 {
                    shown.push(d / left);
                }
            }
            if !(h.effective_def.unwrap_or(0.0) > 0.0) {
                continue;
            }
            let mut src = i;
            if let Some(o) = owners.owner[i] {
                src = o.proc.unwrap_or(i);
            }
            let mut pen = report.rows[src].pen_ratio_pct;
            if let Some(m) = h.pen_ratio_mult {
                pen = Some((1.0 - m) * 100.0);
            }
            let d = enemy_def_from(h, &terms_of(&h.hit_modifier_sources), pen, report.rows[src].flat_pen).unwrap_or(0.0);
            if d > 0.0 {
                recovered.push(d);
            }
        }
        let mut extra: Vec<Option<Buckets>> = vec![None; actors.len()];
        for (n, at) in crew.extra.iter().filter(|x| x.0 < actors.len()) {
            let count = actors[*n].hits.len();
            let mut b = Buckets::zero(count);
            for &(i, k, v) in at.iter().filter(|x| x.0 < count && x.1 < BUCKETS) {
                b.at[i][k] += v;
            }
            extra[*n] = Some(b);
        }
        let team = Team::build(log, r, &mut cast, &report.rows, &info, &known, last * 1000.0);
        let buddy = word(loadout, "bangboo");
        if light && !buddy.is_empty() {
            let who = cast.add(&r.names, &buddy);
            let hits =
                info.iter().enumerate().filter(|(i, x)| report.rows[*i].ours && x.actor.is_none() && cast.same(x.who, who)).map(|(i, _)| i).collect::<Vec<_>>();
            if !hits.is_empty() {
                let damage = hits.iter().map(|&i| report.rows[i].damage).sum();
                for &i in &hits {
                    info[i].actor = Some(actors.len());
                }
                let build = Build { refine: 1, mains: vec![String::new(); 3], ..Default::default() };
                actors.push(Actor { who, id: 0, element: Attr::Unset, class: Class::Bangboo, screen: None, build, hits, damage, start: None });
                extra.push(None);
            }
        }
        let keys = report.rows.iter().map(Key::of).collect::<Vec<_>>();
        let sources = Sources::read(&report.rows, r, &mut cast);
        let combat = report.rows.iter().map(combat_of).collect::<Vec<_>>();
        Ok(Analysis {
            sources,
            combat,
            seen_veils: SeenVeils::of(&report.rows, &info, &keys, &cast),
            statuses: statuses_of(&team),
            keys,
            team,
            enemy_def: median(&shown).unwrap_or(DEFAULT_ENEMY_DEF),
            recovered_def: median(&recovered),
            duration_sec: last,
            extra,
            report,
            cast,
            info,
            actors,
            owners,
            windows,
        })
    }
}
