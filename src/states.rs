use crate::*;

pub const STATE_REACH: f64 = 1500.0;

pub const STATUS_TIME: f64 = 10000.0;

pub const STATUS_LEAD: f64 = 100.0;

#[derive(Clone)]
pub struct Status {
    pub cat: String,
    pub s: f64,
    pub e: f64,
}

#[derive(Clone, Copy)]
pub struct VeilUse {
    pub t: f64,
    pub who: usize,
    pub opens: bool,
}

#[derive(Clone, Copy)]
pub struct Stretch {
    pub who: usize,
    pub start: f64,
    pub end: f64,
    pub cut: bool,
    pub kind: usize,
}

#[derive(Clone, Default)]
pub struct SeenVeils {
    pub marks: Vec<VeilUse>,
    pub stretches: Vec<Stretch>,
    pub unread: Vec<String>,
}

#[derive(Clone)]
pub struct VeilRule {
    pub name: &'static str,
    pub kind: usize,
    pub lead: f64,
    pub time: f64,
    pub add: f64,
}

pub const RULES: [VeilRule; 6] = [
    VeilRule { name: "Lucia", kind: 1, lead: 0.0, time: 40000.0, add: 16000.0 },
    VeilRule { name: "Sunna", kind: 2, lead: 940.0, time: 40000.0, add: 0.0 },
    VeilRule { name: "Nangong Yu", kind: 2, lead: 1880.0, time: 30000.0, add: 0.0 },
    VeilRule { name: "Aria", kind: 2, lead: -20.0, time: 30000.0, add: 0.0 },
    VeilRule { name: "Cissia", kind: 5, lead: -60.0, time: 30000.0, add: 0.0 },
    VeilRule { name: "Ye Shunguang", kind: 3, lead: 0.0, time: 30000.0, add: 0.0 },
];

pub fn opener(id: usize) -> &'static str {
    match id {
        1451007 | 1451015 | 1451010 => "Lucia",
        1491008 => "Sunna",
        1511012 => "Nangong Yu",
        1501016 => "Aria",
        1521013 => "Cissia",
        1431028 | 1431025 => "Ye Shunguang",
        _ => "",
    }
}
pub fn is_status(cat: &str) -> bool {
    match cat {
        "Burn" | "Shock" | "Assault" | "Corruption" | "Windswept" | "Shatter" => true,
        _ => false,
    }
}
pub fn statuses_of(team: &Team) -> Vec<Status> {
    let mut out: Vec<Status> = Vec::new();
    let apps = team.applications.iter().filter(|&a| is_status(&a.cat)).cloned().collect::<Vec<_>>();
    for i in 0..apps.len() {
        let a = &apps[i];
        let mut cut = f64::INFINITY;
        let mut same = f64::INFINITY;
        for j in i + 1..apps.len() {
            if apps[j].cat != a.cat {
                if cut == f64::INFINITY {
                    cut = apps[j].t;
                }
            } else if same == f64::INFINITY {
                same = apps[j].t;
            }
            if cut != f64::INFINITY && same != f64::INFINITY {
                break;
            }
        }
        let until = cut.min(same);
        let mut e = a.t + (if a.cat == "Burn" { 500.0 } else { STATUS_TIME });
        for r in &team.anomalies {
            if r.cat == a.cat && r.t > a.t && r.t < until && !is_extra_anomaly(&r.tags) {
                e = e.max(r.t + 500.0);
            }
        }
        out.push(Status { cat: a.cat.clone(), s: a.t - STATUS_LEAD, e: e.min(cut) });
    }
    for r in &team.anomalies {
        if r.cat == "Disorder" || is_status(&r.cat) {
            continue;
        }
        out.push(Status { cat: r.cat.clone(), s: r.t - STATE_REACH, e: r.t + STATE_REACH });
    }
    out
}
fn state_groups(state: &str) -> Vec<String> {
    if state.starts_with("shock") {
        return vec!["Electric".to_string(), "Overload".to_string()];
    }
    if state.starts_with("burn") {
        return vec!["Burn".to_string(), "Ignite".to_string()];
    }
    if state.starts_with("assault") {
        return vec!["Strike".to_string()];
    }
    if state.starts_with("corrupt") {
        return vec!["Erosion".to_string()];
    }
    for p in ["freez", "froz", "frost", "shatter"] {
        if state.starts_with(p) {
            return vec!["Frost".to_string(), "Frostbite".to_string()];
        }
    }
    Vec::new()
}
impl Analysis {
    pub fn enemy_has(&self, state: &str, t: f64) -> bool {
        let s = state.to_lowercase();
        let any = s.contains("any") || s.contains("attribute anomaly");
        if !any && let Some(rows) = &self.team.events.enemy_states {
            let groups = state_groups(&s);
            if !groups.is_empty() {
                return rows.iter().any(|x| t >= x.s && t < x.e && groups.iter().any(|it| it == &x.group));
            }
        }
        self.statuses.iter().any(|e| t >= e.s && t < e.e && (any || s.starts_with(&e.cat[0..e.cat.len().min(4)].to_lowercase())))
    }
}

impl SeenVeils {
    pub fn of(hits: &[Hit], info: &[HitInfo], keys: &[Key], cast: &Cast) -> SeenVeils {
        let mut out = SeenVeils::default();
        let mut uses: Vec<VeilUse> = Vec::new();
        let mut last = Map::<usize, f64>::default();
        let mut ends: Vec<f64> = Vec::new();
        let named = cast.names.iter().map(|n| n.to_lowercase()).collect::<Vec<_>>();
        for i in 0..hits.len() {
            let h = &hits[i];
            if !h.ours || h.is_anomaly {
                continue;
            }
            let name = named[info[i].who].as_str();
            let id = keys[i].any_skill;
            if name == "zhao" && out.unread.is_empty() {
                out.unread.push("Zhao".to_string());
            }
            let t = h.ms();
            if name == "ye shunguang" && (id == 1431019 || id == 1431027) {
                ends.push(t);
            }
            let who = opener(id);
            if who.is_empty() || who.to_lowercase() != name {
                continue;
            }
            let before = last.get(&id).copied();
            last.insert(id, t);
            if let Some(p) = before
                && t - p < USE_GAP
            {
                continue;
            }
            uses.push(VeilUse { t: t + VeilRule::named(who).lead, who: info[i].who, opens: true });
        }
        uses.sort_by(|x, y| up(x.t, y.t));
        let mut open = Map::<usize, usize>::default();
        for u in &uses {
            let rule = VeilRule::named(&cast.names[u.who]);
            let ending = rule.kind == 3;
            if let Some(c) = open.get(&rule.kind).copied() {
                if ending {
                    out.stretches[c].cut_at(&ends);
                }
                let cur = &out.stretches[c];
                if u.t < cur.end && cur.who == u.who {
                    out.stretches[c].end = if rule.add > 0.0 { cur.end + rule.add } else { u.t + rule.time };
                    out.marks.push(VeilUse { t: u.t, who: u.who, opens: false });
                    continue;
                }
                if u.t < cur.end {
                    out.stretches[c].end = u.t;
                }
            }
            open.insert(rule.kind, out.stretches.len());
            out.stretches.push(Stretch { who: u.who, start: u.t, end: u.t + rule.time, cut: false, kind: rule.kind });
            out.marks.push(VeilUse { t: u.t, who: u.who, opens: true });
        }
        for s in out.stretches.iter_mut() {
            if s.kind == 3 {
                s.cut_at(&ends);
            }
        }
        out
    }
}

impl VeilRule {
    pub fn named(name: &str) -> VeilRule {
        let low = name.to_lowercase();
        for i in 1..RULES.len() {
            if RULES[i].name.to_lowercase() == low {
                return RULES[i].clone();
            }
        }
        RULES[0].clone()
    }
}

impl Stretch {
    fn cut_at(&mut self, ends: &[f64]) {
        if self.cut {
            return;
        }
        let mut first: Option<f64> = None;
        let mut last: f64 = 0.0;
        for &t in ends {
            if t <= self.start {
                continue;
            }
            let from = first.unwrap_or(t);
            if first.is_none() {
                first = Some(t);
            }
            if t - from < USE_GAP {
                last = t;
            }
        }
        if first.is_none() {
            return;
        }
        self.end = self.end.min(last);
        self.cut = true;
    }
}
