use crate::*;

#[derive(Clone, Copy)]
pub struct Owner {
    pub who: usize,
    pub proc: Option<usize>,
    pub ambiguous: bool,
}

#[derive(Clone)]
pub struct Owners {
    pub owner: Vec<Option<Owner>>,
    pub root: Vec<Option<usize>>,
    pub seen: Vec<Option<usize>>,
}

#[derive(Clone)]
pub struct Atks {
    pub who: usize,
    pub list: Vec<f64>,
}

#[derive(Clone)]
pub struct Suspects<'a> {
    pub who: &'a [usize],
    pub ids: &'a [usize],
    pub known: &'a [usize],
    pub screens: &'a [Option<Screen>],
    pub atks: Vec<Atks>,
}

fn snapshot_key(h: &Hit) -> String {
    format!("{}{}{}{}", part(h.atk), part(h.anomaly_proficiency), part(h.anomaly_proficiency_mult), part(h.dmg_bonus_mult))
}
pub fn part(v: Option<f64>) -> String {
    if let Some(x) = v { format!("{x}|") } else { "|".to_string() }
}
fn source_owner(text: &str, names: &Names, cast: &[String], s: &Suspects<'_>) -> Option<usize> {
    let mut rest = text.to_string();
    loop {
        let at = rest.find("AbnormalBuff_").unwrap_or(rest.len());
        if at == rest.len() {
            return None;
        }
        let mut i = at + 13;
        let digits_from = i;
        while i < rest.len() && rest.as_bytes()[i].is_ascii_digit() {
            i += 1;
        }
        let had = i > digits_from;
        while i < rest.len() && rest.as_bytes()[i].is_ascii_whitespace() {
            i += 1;
        }
        if had && i < rest.len() && rest.as_bytes()[i] == b'(' {
            let mut end = i + 1;
            while end < rest.len() && rest.as_bytes()[end] != b')' && rest.as_bytes()[end] != b'(' {
                end += 1;
            }
            if end < rest.len() && rest.as_bytes()[end] == b')' && end > i + 1 {
                let name = rest[i + 1..end].trim();
                for &k in s.known {
                    if cast[k] == name {
                        return Some(k);
                    }
                }
                let id = names.id(name);
                if id != 0 {
                    for &k in s.known {
                        if s.ids[k] == id {
                            return Some(k);
                        }
                    }
                }
            }
        }
        rest = rest[i..rest.len()].to_string();
    }
}
impl<'a> Suspects<'a> {
    fn by_stat(&self, h: &Hit) -> Option<usize> {
        let mut exact: Vec<usize> = Vec::new();
        let mut bracketed: Vec<usize> = Vec::new();
        if let Some(atk) = h.atk {
            for a in &self.atks {
                let mut best = f64::INFINITY;
                for &v in &a.list {
                    best = best.min(abs(v - atk));
                }
                if best <= 1.0 {
                    exact.push(a.who);
                }
                if atk >= a.list[0] - 1.0 && atk <= a.list[a.list.len() - 1] + 1.0 {
                    bracketed.push(a.who);
                }
            }
        }
        if exact.len() == 1 {
            return Some(exact[0]);
        }
        if bracketed.len() == 1 {
            return Some(bracketed[0]);
        }
        let atk = h.atk?;
        if h.attacker_stats.is_empty() {
            return None;
        }
        let base =
            (atk - kv(&h.attacker_stats, "Actor_BaseAttackDelta").unwrap_or(0.0)) / (1.0 + kv(&h.attacker_stats, "Actor_BaseAttackRatio").unwrap_or(0.0));
        if !(base > 0.0) {
            return None;
        }
        let mut ranked: Vec<(usize, f64)> = Vec::new();
        for i in 0..self.known.len() {
            let Some(screen) = &self.screens[i] else {
                continue;
            };
            let who = self.known[i];
            if !(screen.atk > 0.0) {
                continue;
            }
            if exact.len() > 1 {
                if !exact.contains(&who) {
                    continue;
                }
            } else if bracketed.len() > 1 && !bracketed.contains(&who) {
                continue;
            }
            ranked.push((who, abs(screen.atk - base)));
        }
        if ranked.is_empty() {
            return None;
        }
        ranked.sort_by(|&a, &b| up(a.1, b.1));
        if ranked.len() == 1 || ranked[0].1 < ranked[1].1 * 0.5 || ranked[1].1 - ranked[0].1 > base * 0.05 {
            return Some(ranked[0].0);
        }
        None
    }
}

impl Owners {
    pub fn find(hits: &[Hit], names: &Names, cast: &[String], suspects: Suspects<'_>) -> Owners {
        let mut s = suspects;
        for i in 0..hits.len() {
            let h = &hits[i];
            if !h.ours || h.is_derived() || h.is_disorder() {
                continue;
            }
            let Some(atk) = h.atk else {
                continue;
            };
            let at = s.atks.iter().position(|a| a.who == s.who[i]).unwrap_or(s.atks.len());
            if at == s.atks.len() {
                s.atks.push(Atks { who: s.who[i], list: Vec::new() });
            }
            s.atks[at].list.push(atk);
        }
        for a in s.atks.iter_mut() {
            a.list.sort_by(|&x, &y| up(x, y));
            a.list.dedup();
        }
        let mut index = Map::<String, usize>::default();
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut group: Vec<Option<usize>> = vec![None; hits.len()];
        for i in 0..hits.len() {
            if !hits[i].ours || (!hits[i].is_anomaly && !hits[i].is_disorder()) {
                continue;
            }
            let g = slot(&mut index, snapshot_key(&hits[i]));
            if g == groups.len() {
                groups.push(Vec::new());
            }
            if hits[i].is_anomaly {
                groups[g].push(i);
            }
            group[i] = Some(g);
        }
        let mut out = Owners { owner: vec![None; hits.len()], root: vec![None; hits.len()], seen: vec![None; hits.len()] };
        let mut resolved = s.who.to_vec();
        for i in 0..hits.len() {
            if !hits[i].ours || !hits[i].is_derived() {
                continue;
            }
            let list = groups[group[i].unwrap_or(0)].as_slice();
            let t = hits[i].time_sec;
            let mut proc: Option<usize> = None;
            for &p in list {
                if p == i {
                    continue;
                }
                if hits[p].time_sec <= t + 0.000001 {
                    proc = Some(p);
                } else {
                    break;
                }
            }
            let by_stat = s.by_stat(&hits[i]);
            let mut who = by_stat;
            if who.is_none() {
                who = source_owner(&hits[i].hit_modifier_sources, names, cast, &s);
            }
            if who.is_none()
                && let Some(p) = proc
            {
                who = Some(resolved[p]);
            }
            let Some(name) = who else {
                continue;
            };
            let mut ambiguous = false;
            if by_stat.is_none()
                && let Some(p) = proc
            {
                for &q in list {
                    if abs(hits[q].time_sec - hits[p].time_sec) < 0.001 && resolved[q] != resolved[p] {
                        ambiguous = true;
                    }
                }
            }
            out.owner[i] = Some(Owner { who: name, proc, ambiguous });
            resolved[i] = name;
        }
        for i in 0..hits.len() {
            if !hits[i].ours || !hits[i].is_disorder() {
                continue;
            }
            let root = root_of(hits, &groups[group[i].unwrap_or(0)], i, s.who, names, cast, None);
            let who: Option<usize> = if let Some(p) = root { Some(s.who[p]) } else { s.by_stat(&hits[i]) };
            if let Some(w) = who {
                out.owner[i] = Some(Owner { who: w, proc: root, ambiguous: false });
            }
        }
        for i in 0..hits.len() {
            let Some(own) = out.owner[i] else {
                continue;
            };
            out.root[i] = root_of(hits, &groups[group[i].unwrap_or(0)], i, s.who, names, cast, Some(own.who));
            if out.root[i].is_some() {
                continue;
            }
            let list = groups[group[i].unwrap_or(0)].as_slice();
            if !list.is_empty() && hits[list[0]].time_sec < hits[i].time_sec {
                out.seen[i] = Some(list[0]);
            }
        }
        out
    }
}

fn root_of(hits: &[Hit], list: &[usize], i: usize, who: &[usize], names: &Names, cast: &[String], owner: Option<usize>) -> Option<usize> {
    let mut root: Option<usize> = None;
    for &p in list {
        if p == i || hits[p].is_derived() || hits[p].is_disorder() || hits[p].time_sec > hits[i].time_sec + 0.000001 {
            continue;
        }
        if let Some(o) = owner
            && o != who[p]
            && !names.same(&cast[who[p]], &cast[o])
        {
            continue;
        }
        root = Some(p);
    }
    root
}
