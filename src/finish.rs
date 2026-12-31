use crate::*;

pub const R_ATK: usize = 0;

pub const R_SHEER: usize = 1;

pub const R_DMG: usize = 2;

pub const R_CRIT: usize = 3;

pub const R_RES: usize = 4;

pub const R_DEF: usize = 5;

pub const R_AP: usize = 6;

pub const R_ANOM: usize = 7;

pub const R_SHARP: usize = 8;

pub const R_KIT: usize = 9;

#[cfg(feature = "standalone")]
pub const FLAT_UNREAD: &str = "its flat base term is not in this log's base damage";

#[cfg(feature = "standalone")]
#[derive(Clone, Copy)]
pub struct Priced {
    pub hit: usize,
    pub factor: f64,
    pub projected: f64,
    pub ratios: [f64; 10],
}

#[cfg(feature = "standalone")]
#[derive(Clone)]
pub struct Projection {
    pub baseline: f64,
    pub total: f64,
    pub changed: bool,
    pub rows: Vec<Priced>,
    pub unread: Vec<Note>,
    pub assumptions: Vec<Assumed>,
    pub block: MsBlock,
}

#[derive(Clone)]
pub struct WindowRead {
    pub delta: [f64; 23],
    pub shift: [f64; 3],
}

impl Hit {
    pub fn has_forced_crit(&self) -> bool {
        if !self.crit {
            return false;
        }
        for part in self.other_modifiers.split(';') {
            let Some((left, right)) = part.split_once('=') else {
                continue;
            };
            let key = left.trim();
            if key.eq_ignore_ascii_case("definitelycritical") || key.eq_ignore_ascii_case("actor_definitelycritical") {
                return parse_number(right.trim()).unwrap_or(0.0) >= 1.0;
            }
        }
        false
    }
}

#[cfg(feature = "standalone")]
impl Lab {
    pub fn finish(&self, preps: &[Prep], n: usize) -> Projection {
        let p = &preps[n];
        let level = &p.moved.level;
        let me = &self.a.actors[n];
        let seats = preps.iter().map(|p| &p.moved).collect::<Vec<_>>();
        let mut work = Work::new(me.hits.len());
        let total = self.strike(&seats, n, &mut work, true);
        let mut notes = p.notes.clone();
        if level.plan.flats.iter().zip(&p.moved.flats).any(|(f, &new)| !f.readable && (f.old > 0.0 || new > 0.0)) {
            let labels = level.kit.pairs.iter().filter(|p| p.e.output == "baseFlat").map(|p| p.e.label.clone()).collect::<Vec<_>>().join(", ");
            notes.push(note(&format!("{}: {labels}", self.a.cast.names[me.who]), FLAT_UNREAD));
        }
        notes.extend(level.ms.unread.iter().cloned());
        notes.extend(p.team_notes.iter().cloned());
        let rows = (0..me.hits.len())
            .map(|i| {
                let h = &self.a.report.rows[me.hits[i]];
                let ratios: [f64; 10] = std::array::from_fn(|k| work.kept[k][i]);
                let factor = if h.is_ember_scar() && h.damage != 0.0 { work.out[i] / h.damage } else { ratios.iter().product() };
                Priced { hit: me.hits[i], factor, projected: work.out[i], ratios }
            })
            .collect::<Vec<_>>();
        let c = &p.worn;
        let w = &self.base[n].worn;
        Projection {
            baseline: me.damage,
            total,
            rows,
            unread: notes,
            assumptions: p.assumptions.clone(),
            block: level.ms.block.clone(),
            changed: c.engine_id != w.engine_id || c.refine != w.refine || c.four_id != w.four_id || c.twos != w.twos || level.from != level.to,
        }
    }
}

#[cfg(feature = "mindscapes")]
impl HitChange {
    pub fn applied(&self, h: &Hit, logged: f64, factor: f64, r: [f64; 10], d: [f64; 23], anom_crit: f64) -> f64 {
        let mut out = if self.drop { 0.0 } else { logged * (1 + self.copies) as f64 };
        let dmg = h.dmg_bonus_mult.unwrap_or_else(|| 1.0 + h.dmg_bonus_pct.unwrap_or(0.0) / 100.0);
        for x in &self.riders {
            let mut scale = factor / (if x.own == 0.0 { 1.0 } else { x.own });
            match x.kind {
                Rides::Same => {
                    if x.of != RideOf::Host {
                        scale /= r[R_ATK];
                    }
                    let ap = h.anomaly_proficiency.unwrap_or(0.0);
                    if x.of == RideOf::Ap && ap > 0.0 {
                        scale *= (ap + d[AP]) / ap;
                    }
                    if x.dmg_add != 0.0 {
                        scale *= (dmg + x.dmg_add + d[DMG_BONUS]) / (dmg + d[DMG_BONUS]);
                    }
                    let sheer = h.sheer_dmg_mult.unwrap_or(0.0);
                    if x.sheer_add != 0.0 && sheer > 0.0 {
                        scale *= (sheer + x.sheer_add + d[SHEER_PCT]) / (sheer + d[SHEER_PCT]);
                    }
                    if x.crit_rate != 0.0 {
                        scale *= (1.0 + (x.rate + d[CRIT_RATE]).min(1.0) * (x.mult + d[CRIT_DMG] - 1.0)) / (1.0 + x.rate * (x.mult - 1.0)) / r[R_CRIT];
                    }
                    out += h.damage * scale * x.base;
                }
                Rides::Less => {
                    let res = h.res_mult.unwrap_or(0.0);
                    let dmg_new = (dmg - x.dmg_less + d[DMG_BONUS] - x.ms_dmg).max(0.0);
                    let res_new = (res - x.res_less + d[RES_IGNORE]).max(0.05);
                    out += h.damage * (scale / r[R_DMG] / r[R_RES]) * x.base * (dmg_new / dmg) * (res_new / res);
                }
                Rides::Anomaly => {
                    let crit = 1.0 + x.rate * (x.crit_dmg + (if x.acm_logged { d[ANOM_CRIT_DMG] } else { 0.0 })).max(0.0);
                    out += h.damage * (scale / anom_crit) * x.base * crit;
                }
            }
        }
        out
    }
}

impl Hit {
    pub fn shown(&self, stat: usize) -> f64 {
        (if stat == 0 {
            self.atk
        } else if stat == 1 {
            self.hp
        } else {
            self.def
        })
        .unwrap_or(0.0)
    }
}
