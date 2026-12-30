use crate::*;

#[derive(Clone, Copy)]
pub struct EmberShares {
    pub skill: f64,
    pub maim: f64,
    pub other: f64,
    pub m4: f64,
    pub ashfall: f64,
}

pub const ASHFALL: f64 = 1601011.0;

pub const BLADE: f64 = 1601015.0;

pub const FOLLOW_SEC: f64 = 3.0;

pub fn version_of(text: &str) -> Option<(usize, usize, usize)> {
    let mut i = 0;
    while i < text.len() {
        if !digit(text, i) {
            i += 1;
            continue;
        }
        let (major, a) = digits(text, i);
        if a < text.len() && text.as_bytes()[a] == b'.' && digit(text, a + 1) {
            let (minor, b) = digits(text, a + 1);
            if b < text.len() && text.as_bytes()[b] == b'.' && digit(text, b + 1) {
                return Some((major, minor, digits(text, b + 1).0));
            }
            return Some((major, minor, 0));
        }
        i = a;
    }
    None
}
fn digit(s: &str, i: usize) -> bool {
    i < s.len() && s.as_bytes()[i] >= b'0' && s.as_bytes()[i] <= b'9'
}
pub fn digits(s: &str, from: usize) -> (usize, usize) {
    let mut n = 0;
    let mut i = from;
    while digit(s, i) && i - from < 12 {
        n = n * 10 + (s.as_bytes()[i] - b'0') as usize;
        i += 1;
    }
    (n, i)
}
impl EmberShares {
    pub fn at(version: &str, mindscape: usize) -> EmberShares {
        let patch: usize = if let Some(v) = version_of(version) {
            if v.0 != 3 {
                if v.0 > 3 { 5 } else { 0 }
            } else if v.1 != 4 {
                if v.1 > 4 { 5 } else { 0 }
            } else {
                v.2.min(5)
            }
        } else {
            5
        };
        let skill = if patch >= 3 { 0.6 } else { 0.65 };
        let maim = if patch >= 4 {
            0.4
        } else if patch == 3 {
            0.35
        } else {
            0.0
        };
        if mindscape < 2 {
            return EmberShares { skill, maim, other: 0.0, m4: 0.0, ashfall: 0.0 };
        }
        let k = if patch >= 5 {
            1.35
        } else if patch == 4 {
            1.3
        } else {
            1.25
        };
        let other = if patch >= 5 {
            0.3
        } else if patch == 4 {
            0.22
        } else {
            0.18
        };
        EmberShares {
            skill: skill * k,
            maim: maim * k,
            other: other * k,
            m4: if mindscape >= 4 && patch >= 5 { skill * k * 0.65 } else { 0.0 },
            ashfall: if mindscape < 6 {
                0.0
            } else if patch >= 4 {
                0.8
            } else {
                1.0
            },
        }
    }
}

impl Hit {
    pub fn is_ember_scar(&self) -> bool {
        self.category == "Ember Scar"
    }
}

impl EmberShares {
    pub fn of(self, h: &Hit) -> f64 {
        if h.is_ember_scar() {
            return 0.0;
        }
        let id = h.skill_id_num;
        if id == BLADE || id == 1601007.0 || id == 1601107.0 || id == ASHFALL || id == 1601111.0 {
            return self.skill;
        }
        if self.maim > 0.0 && h.category == "MaimWound" {
            return self.maim;
        }
        if self.other > 0.0 && !h.is_anomaly && h.damage > 0.0 && h.attacker.to_lowercase().contains("sunbringer") {
            return self.other;
        }
        0.0
    }
}

fn m4_hits(hits: &[&Hit]) -> Vec<bool> {
    let mut out = vec![false; hits.len()];
    let mut blade: Option<f64> = None;
    let mut cast: f64 = 0.0;
    let mut last = f64::NEG_INFINITY;
    for i in 0..hits.len() {
        if hits[i].is_ember_scar() {
            continue;
        }
        let id = hits[i].skill_id_num;
        let t = hits[i].time_sec;
        let Some(from) = blade else {
            if id == BLADE {
                blade = Some(t);
            }
            continue;
        };
        if cast != 0.0 {
            if id == cast && t - last <= FOLLOW_SEC {
                out[i] = true;
                last = t;
            } else if t - last > FOLLOW_SEC {
                break;
            }
        } else if (id == 1601007.0 || id == ASHFALL) && t > from {
            cast = id;
            last = t;
            out[i] = true;
        }
    }
    out
}
#[derive(Clone)]
struct ScarWindow {
    hit: usize,
    time: f64,
    sources: Vec<usize>,
    ults: Vec<usize>,
    ash_of: Option<usize>,
    paired: bool,
}

#[derive(Clone)]
pub struct Scars {
    pub damage: Vec<f64>,
    logged: Vec<f64>,
    share: Vec<f64>,
    windows: Vec<ScarWindow>,
    all: Vec<usize>,
    ults: Vec<usize>,
    ashfall: (f64, f64),
}

impl Scars {
    pub fn of(hits: &[&Hit], version: &str, from: usize, to: usize) -> Option<Scars> {
        let scars = (0..hits.len()).filter(|&i| hits[i].is_ember_scar()).collect::<Vec<_>>();
        if scars.is_empty() {
            return None;
        }
        let old = EmberShares::at(version, from);
        let new = EmberShares::at(version, to);
        let m4 = m4_hits(hits);
        let mut logged: Vec<f64> = Vec::new();
        let mut share: Vec<f64> = Vec::new();
        let mut source: Vec<bool> = Vec::new();
        for i in 0..hits.len() {
            let a = old.of(hits[i]) + (if m4[i] { old.m4 } else { 0.0 });
            let b = new.of(hits[i]) + (if m4[i] { new.m4 } else { 0.0 });
            logged.push(a * hits[i].damage);
            share.push(b);
            source.push(a > 0.0 || b > 0.0);
        }
        let mut windows: Vec<ScarWindow> = Vec::new();
        let mut since = f64::NEG_INFINITY;
        for &s in &scars {
            let t = hits[s].time_sec;
            let sources = (0..hits.len()).filter(|&i| source[i] && hits[i].time_sec > since && hits[i].time_sec <= t).collect::<Vec<_>>();
            let ults = sources.iter().copied().filter(|&i| hits[i].skill_id_num == ASHFALL).collect::<Vec<_>>();
            windows.push(ScarWindow { hit: s, time: t, sources, ults, ash_of: None, paired: false });
            since = t;
        }
        if old.ashfall > 0.0 {
            for i in 1..windows.len() {
                let w = i - 1;
                if !windows[i].sources.is_empty() || windows[w].ults.is_empty() || windows[w].paired || windows[i].time - windows[w].time > FOLLOW_SEC {
                    continue;
                }
                windows[i].ash_of = Some(w);
                windows[w].paired = true;
            }
        }
        let all = (0..hits.len()).filter(|&i| source[i]).collect::<Vec<_>>();
        let ults = all.iter().copied().filter(|&i| hits[i].skill_id_num == ASHFALL).collect::<Vec<_>>();
        Some(Scars { damage: hits.iter().map(|h| h.damage).collect(), logged, share, windows, all, ults, ashfall: (old.ashfall, new.ashfall) })
    }

    pub fn ratios(&self, projected: &[f64]) -> Vec<(usize, f64)> {
        let after = |i: usize| self.share[i] * projected.get(i).copied().unwrap_or(self.damage[i]);
        let ratio = |list: &[usize], ults: &[usize], ash_old: f64, ash_new: f64| -> Option<f64> {
            let a = list.iter().map(|&i| self.logged[i]).sum::<f64>() + ults.iter().map(|&i| ash_old * self.logged[i]).sum::<f64>();
            let b = list.iter().map(|&i| after(i)).sum::<f64>() + ults.iter().map(|&i| ash_new * after(i)).sum::<f64>();
            if a > 0.0 { Some(b / a) } else { None }
        };
        let (ash_old, ash_new) = self.ashfall;
        let overall = ratio(&self.all, &self.ults, ash_old, ash_new);
        self.windows
            .iter()
            .map(|w| {
                let r = if let Some(p) = w.ash_of {
                    ratio(&[], &self.windows[p].ults, ash_old, ash_new)
                } else {
                    ratio(&w.sources, &w.ults, 0.0, if ash_old > 0.0 { 0.0 } else { ash_new })
                };
                (w.hit, r.unwrap_or_else(|| overall.unwrap_or(1.0)))
            })
            .collect()
    }
}

pub fn ember_scar_ratios(hits: &[Hit], projected: &[f64], version: &str, from: usize, to: usize) -> Vec<(usize, f64)> {
    Scars::of(&hits.iter().collect::<Vec<_>>(), version, from, to).map_or_else(Vec::new, |s| s.ratios(projected))
}
