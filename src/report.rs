use crate::*;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentTotal {
    pub agent: String,
    pub damage: f64,
    pub daze: f64,
    pub hits: usize,
    pub crit: usize,
    pub energy: f64,
    pub decibels: f64,
    pub stun_damage: f64,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub agent: String,
    pub category: String,
    pub ability: String,
    pub skill_id: String,
    pub hits: usize,
    pub damage: f64,
    pub daze: f64,
}

#[derive(Clone, Serialize)]
pub struct AnomalyGroup {
    pub category: String,
    pub detail: String,
    pub hits: usize,
    pub damage: f64,
    pub daze: f64,
    pub agents: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Serialize)]
pub struct Window {
    pub start: f64,
    pub end: f64,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cut {
    pub time_sec: f64,
    pub dropped: usize,
    pub dropped_damage: f64,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub game_version: String,
    pub fought: String,
    pub fought_damage: f64,
    pub duration_sec: f64,
    pub total_damage: f64,
    pub total_daze: f64,
    pub cut: Option<Cut>,
    pub agents: Vec<AgentTotal>,
    pub categories: Vec<Group>,
    pub skills: Vec<Group>,
    pub anomalies: Vec<AnomalyGroup>,
    pub stun_windows: Vec<Window>,
    pub stun_seconds: f64,
    pub rows: Vec<Hit>,
}

pub fn down(a: f64, b: f64) -> Ordering {
    if a > b {
        Ordering::Less
    } else if a < b {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}
pub fn up(a: f64, b: f64) -> Ordering {
    down(b, a)
}
pub fn slot(at: &mut Map<String, usize>, key: String) -> usize {
    if let Some(i) = at.get(&key).copied() {
        return i;
    }
    let next = at.len();
    at.insert(key, next);
    next
}
pub fn team_of(loadout: Node<'_>, names: &Names) -> Result<Set<String>, Fault> {
    let Some(avatars) = loadout.get("avatars") else {
        return Err(NotALog { why: "the loadout file has no \"avatars\" list".to_string() }.into());
    };
    let mut team = Set::<String>::default();
    let it = avatars.elems();
    for a in it {
        if let Some(id) = a.get("avatar_id")
            && let Some(n) = id.as_usize()
        {
            let _ = team.insert(names.of(n));
        }
    }
    Ok(team)
}
impl Report {
    pub fn build(log: Node<'_>, crew: Option<&Crew>, names: &Names) -> Result<Report, Fault> {
        Report::build_mode(log, crew, names, false)
    }

    pub fn build_light(log: Node<'_>, crew: Option<&Crew>, names: &Names) -> Result<Report, Fault> {
        Report::build_mode(log, crew, names, true)
    }

    fn build_mode(log: Node<'_>, crew: Option<&Crew>, names: &Names, light: bool) -> Result<Report, Fault> {
        let Some(hits) = log.get("hits") else {
            return Err(NotALog { why: "the combat log has no \"hits\"".to_string() }.into());
        };
        let Some(table) = Table::from_json(hits) else {
            return Err(NotALog { why: "\"hits\" is not a combat-log/2 table".to_string() }.into());
        };
        let logged = number(log, "durationSeconds");
        let none = Set::<String>::default();
        let team = crew.map_or(&none, |c| &c.names);
        let limit = crew.map_or(f64::INFINITY, |c| c.limit);
        let mut rows = (0..table.rows.len()).map(|i| Hit::from_row(&table, i, names, team)).collect::<Vec<_>>();
        if rows.is_empty() {
            return Err(NotALog { why: "the combat log has no hits".to_string() }.into());
        }
        rows.sort_by(|a, b| up(a.time_sec, b.time_sec));
        let cut = cut_after(&mut rows, limit, crew.and_then(|c| c.keep));
        mark_modified_vibrato(&mut rows);
        if crew.is_some_and(|c| !c.pen_mults) {
            rows.iter_mut().for_each(|h| h.pen_ratio_mult = None);
        }
        for e in crew.iter().flat_map(|c| &c.edits) {
            if let Some(h) = rows.get_mut(e.row) {
                h.edit(e);
            }
        }
        let last = rows[rows.len() - 1].time_sec;
        let duration = if cut.is_none() && logged > 0.0 { logged } else { last };
        let mut agents: Vec<AgentTotal> = Vec::new();
        let mut categories: Vec<Group> = Vec::new();
        let mut skills: Vec<Group> = Vec::new();
        let mut anomalies: Vec<AnomalyGroup> = Vec::new();
        let mut targets: Vec<(String, f64)> = Vec::new();
        let mut agent_at = Map::<String, usize>::default();
        let mut category_at = Map::<String, usize>::default();
        let mut skill_at = Map::<String, usize>::default();
        let mut anomaly_at = Map::<String, usize>::default();
        let mut target_at = Map::<String, usize>::default();
        let mut total_damage: f64 = 0.0;
        let mut total_daze: f64 = 0.0;
        for h in &rows {
            if !h.ours {
                continue;
            }
            total_damage += h.damage;
            total_daze += h.daze;
            if !h.target.is_empty() {
                let t = slot(&mut target_at, h.target.clone());
                if t == targets.len() {
                    targets.push((h.target.clone(), 0.0));
                }
                targets[t].1 += h.damage;
            }
            if light {
                continue;
            }
            let a = slot(&mut agent_at, h.attacker.clone());
            if a == agents.len() {
                agents.push(AgentTotal { agent: h.attacker.clone(), damage: 0.0, daze: 0.0, hits: 0, crit: 0, energy: 0.0, decibels: 0.0, stun_damage: 0.0 });
            }
            agents[a].damage += h.damage;
            agents[a].daze += h.daze;
            agents[a].hits += 1;
            if h.crit {
                agents[a].crit += 1;
            }
            agents[a].energy += h.energy.unwrap_or(0.0);
            agents[a].decibels += h.decibels.unwrap_or(0.0);
            if h.during_stun {
                agents[a].stun_damage += h.damage;
            }
            let c = slot(&mut category_at, format!("{}|{}", h.attacker, h.category));
            if c == categories.len() {
                categories.push(Group {
                    agent: h.attacker.clone(),
                    category: h.category.clone(),
                    ability: String::new(),
                    skill_id: String::new(),
                    hits: 0,
                    damage: 0.0,
                    daze: 0.0,
                });
            }
            categories[c].hits += 1;
            categories[c].damage += h.damage;
            categories[c].daze += h.daze;
            let s = slot(&mut skill_at, format!("{}|{}|{}", h.attacker, h.skill_id, h.ability));
            if s == skills.len() {
                skills.push(Group {
                    agent: h.attacker.clone(),
                    category: h.category.clone(),
                    ability: h.ability.clone(),
                    skill_id: h.skill_id.clone(),
                    hits: 0,
                    damage: 0.0,
                    daze: 0.0,
                });
            }
            skills[s].hits += 1;
            skills[s].damage += h.damage;
            skills[s].daze += h.daze;
            if h.is_anomaly {
                let n = slot(&mut anomaly_at, format!("{}|{}", h.category, h.anomaly_detail));
                if n == anomalies.len() {
                    anomalies.push(AnomalyGroup {
                        category: h.category.clone(),
                        detail: h.anomaly_detail.clone(),
                        hits: 0,
                        damage: 0.0,
                        daze: 0.0,
                        agents: Vec::new(),
                    });
                }
                anomalies[n].hits += 1;
                anomalies[n].damage += h.damage;
                anomalies[n].daze += h.daze;
                if !anomalies[n].agents.iter().any(|it| it == &h.attacker) {
                    anomalies[n].agents.push(h.attacker.clone());
                }
            }
        }
        let mut by_agent: Vec<Group> = Vec::new();
        for a in &agents {
            for c in &categories {
                if c.agent == a.agent {
                    by_agent.push(c.clone());
                }
            }
        }
        by_agent.sort_by(|a, b| down(a.daze, b.daze));
        skills.sort_by(|a, b| down(a.daze, b.daze));
        anomalies.sort_by(|a, b| down(a.damage, b.damage));
        targets.sort_by(|a, b| down(a.1, b.1));
        let fought = if targets.is_empty() { String::new() } else { targets[0].0.clone() };
        let fought_damage = if targets.is_empty() { 0.0 } else { targets[0].1 };
        let capped = if let Some(c) = cut { c.time_sec } else { duration };
        let latest = if let Some(c) = cut { c.time_sec } else { f64::INFINITY };
        let mut windows: Vec<Window> = Vec::new();
        if let Some(node) = log.get("stunTimer")
            && let Some(timer) = Table::from_json(node)
        {
            windows = timer_windows(&timer, &fought, capped, latest);
        }
        if windows.is_empty() {
            windows = hit_windows(&rows, &fought);
        }
        let mut stunned: f64 = 0.0;
        for w in &windows {
            stunned += (w.end - w.start).max(0.0);
        }
        Ok(Report {
            game_version: crew.and_then(|c| c.version.clone()).unwrap_or_else(|| word(log, "gameVersion")),
            fought_damage,
            total_damage,
            total_daze,
            cut,
            fought,
            duration_sec: duration,
            agents,
            categories: by_agent,
            skills,
            anomalies,
            stun_windows: windows,
            stun_seconds: stunned,
            rows,
        })
    }
}

pub fn number(node: Node<'_>, key: &str) -> f64 {
    if let Some(v) = node.get(key) { v.as_f64().unwrap_or(0.0) } else { 0.0 }
}
pub fn word(node: Node<'_>, key: &str) -> String {
    if let Some(v) = node.get(key) { v.as_str().unwrap_or_default() } else { String::new() }
}
fn cut_after(rows: &mut Vec<Hit>, limit: f64, kept: Option<usize>) -> Option<Cut> {
    let mut keep = kept.unwrap_or(0).min(rows.len());
    while kept.is_none() && keep < rows.len() && rows[keep].time_sec <= limit {
        keep += 1;
    }
    if keep == 0 || keep == rows.len() {
        return None;
    }
    let mut damage: f64 = 0.0;
    for i in keep..rows.len() {
        if rows[i].ours {
            damage += rows[i].damage;
        }
    }
    let dropped = rows.len() - keep;
    rows.truncate(keep);
    Some(Cut { time_sec: rows[keep - 1].time_sec, dropped, dropped_damage: damage })
}
fn mark_modified_vibrato(rows: &mut Vec<Hit>) {
    let marks: Vec<(String, f64)> = rows
        .iter()
        .filter(|&h| h.ours && h.attacker == "Nangong Yu" && h.damage == 0.0 && h.client_name == "Attack UniqueSkill Talent04")
        .map(|h| (h.target.clone(), h.time_sec))
        .collect::<Vec<_>>();
    if marks.is_empty() {
        return;
    }
    for h in rows.iter_mut() {
        if !h.ours || h.attacker != "Nangong Yu" || h.category != "Abloom" {
            continue;
        }
        for m in &marks {
            let gap = m.1 - h.time_sec;
            if m.0 == h.target && (-0.03..=0.03).contains(&gap) {
                h.modified_vibrato = true;
                h.ability = if h.ability.is_empty() { "Abloom".to_string() } else { h.ability.replace("Prodigious Idol", "Vibrato: Modified") };
                break;
            }
        }
    }
}
pub fn timer_windows(timer: &Table, fought: &str, capped: f64, latest: f64) -> Vec<Window> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    let mut at = Map::<String, usize>::default();
    for i in 0..timer.rows.len() {
        if timer.text(i, "event") != "start" {
            continue;
        }
        let enemy = timer.text(i, "enemy");
        let n = slot(&mut at, enemy.clone());
        if n == counts.len() {
            counts.push((enemy, 0));
        }
        counts[n].1 += 1;
    }
    if counts.is_empty() {
        return Vec::new();
    }
    let mut most = 0;
    for i in 0..counts.len() {
        if counts[i].1 > counts[most].1 {
            most = i;
        }
    }
    let enemy = if !fought.is_empty() && at.contains_key(fought) { fought.to_string() } else { counts[most].0.clone() };
    let mut starts: Vec<f64> = Vec::new();
    let mut ends: Vec<f64> = Vec::new();
    for i in 0..timer.rows.len() {
        if timer.text(i, "enemy") != enemy {
            continue;
        }
        let time = timer.num(i, "time_s").unwrap_or(0.0);
        match timer.text(i, "event").as_str() {
            "start" => {
                if time <= latest {
                    starts.push(time);
                }
            }
            "end" => {
                ends.push(time);
            }
            _ => {}
        }
    }
    starts.sort_by(|&a, &b| up(a, b));
    ends.sort_by(|&a, &b| up(a, b));
    let mut out: Vec<Window> = Vec::new();
    for i in 0..starts.len() {
        let start = starts[i];
        let next = if i + 1 < starts.len() { starts[i + 1] } else { f64::INFINITY };
        let mut end = capped.min(next);
        for &e in &ends {
            if e > start {
                if e <= next {
                    end = e;
                }
                break;
            }
        }
        out.push(Window { start, end: start.max(end.min(capped)) });
    }
    out
}
pub fn hit_windows(rows: &[Hit], fought: &str) -> Vec<Window> {
    let mut runs: Vec<Window> = Vec::new();
    let mut open = false;
    for h in rows {
        if !h.ours || (!fought.is_empty() && h.target != fought) {
            continue;
        }
        if !h.during_stun {
            open = false;
        } else if open {
            if let Some(last) = runs.last_mut() {
                last.end = h.time_sec;
            }
        } else {
            runs.push(Window { start: h.time_sec, end: h.time_sec });
            open = true;
        }
    }
    let mut out: Vec<Window> = Vec::new();
    for w in &runs {
        let n = out.len();
        if n > 0 && w.start - out[n - 1].end <= 1.0 {
            out[n - 1].end = out[n - 1].end.max(w.end);
        } else {
            out.push(*w);
        }
    }
    out
}
