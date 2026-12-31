use crate::vector::*;
use crate::*;
use std::sync::{Arc, OnceLock};

#[derive(Clone, Default)]
pub struct CritLanes {
    pub rate: Vec<f64>,
    pub gain: Vec<f64>,
    pub mult: Vec<f64>,
    pub floor: Vec<f64>,
    pub inv: Vec<f64>,
}

#[derive(Clone, Copy)]
pub struct Near {
    pub i: usize,
    pub unnamed: f64,
    pub at: usize,
    pub ap: f64,
}

#[derive(Clone, Default)]
pub struct WindowShare {
    window: usize,
    parts: Vec<(usize, f64)>,
    kept: [f64; 3],
}

#[derive(Clone, Default)]
pub struct Strike {
    pub damage: Vec<f64>,
    pub to_stat: [Vec<f64>; 3],
    pub to_sheer: Vec<f64>,
    pub combat: [Vec<f64>; 3],
    pub dmg: Vec<f64>,
    pub crit: CritLanes,
    pub anom_crit: Vec<f64>,
    pub lac: Vec<f64>,
    pub lac_rate: Vec<f64>,
    pub lac_gain: Vec<f64>,
    pub lac_inv: Vec<f64>,
    pub res: Vec<f64>,
    pub res_gain: Vec<f64>,
    pub res_inv: Vec<f64>,
    pub def: [Vec<f64>; 4],
    pub def_old: Vec<f64>,
    pub ap: Vec<f64>,
    pub anom: Vec<f64>,
    pub disorder: Vec<f64>,
    pub sheer: Vec<f64>,
    pub sheer_floor: Vec<f64>,
    pub sharp: Vec<f64>,
    pub armorer: bool,
    pub windows: Vec<(usize, usize, Option<usize>)>,
    pub links: Vec<(usize, Option<(usize, usize)>)>,
    pub scars: Vec<usize>,
    pub shares: Vec<WindowShare>,
    pub takes_init: Vec<bool>,
    near: Vec<OnceLock<Vec<Near>>>,
}

#[derive(Clone)]
pub struct Seat {
    pub n: usize,
    pub d: Columns,
    pub ratios: Vec<f64>,
    pub flats: Vec<f64>,
    pub screen: [f64; 3],
    pub eq_screen: [f64; 3],
    pub crit_overflow: f64,
    pub level: Arc<Level>,
    pub windows: Vec<WindowRead>,
    pub worth: Vec<f64>,
}

pub struct Work {
    d: Columns,
    live: [Vec<f64>; 3],
    atk: Vec<f64>,
    kit: Vec<f64>,
    reads: Vec<WindowRead>,
    pub out: Vec<f64>,
    pub kept: Vec<Vec<f64>>,
}

#[derive(Clone, Copy)]
struct DefBase {
    left: f64,
    base: f64,
    pen: f64,
    flat: f64,
}

fn over(v: f64) -> f64 {
    if v > 0.0 { 1.0 / v } else { 0.0 }
}

impl Hit {
    fn def_base(&self, pen: &Hit, base_def: f64, logs_def: bool) -> Option<DefBase> {
        let flat = pen.flat_pen.unwrap_or(0.0);
        let red = clamp01(self.enemy_def_reduction_pct.unwrap_or(0.0) / 100.0);
        let Some(dm) = self.def_mult else {
            if logs_def || self.pen_ratio_pct.is_none() {
                return None;
            }
            let logged = self.enemy_def.unwrap_or(0.0);
            let base = if logged > 0.0 && red < 1.0 { logged / (1.0 - red) } else { base_def };
            return Some(DefBase { left: if logged > 0.0 { logged } else { base * (1.0 - red) }, base, pen: pen.pen_ratio_pct.unwrap_or(0.0) / 100.0, flat });
        };
        if dm <= 0.0 {
            return None;
        }
        let own = if let Some(l) = self.effective_def { abs(LEVEL_COEFF / (LEVEL_COEFF + l.max(0.0)) / dm - 1.0) < 0.0001 } else { false };
        let eff = if own { self.effective_def.unwrap_or(0.0) } else { LEVEL_COEFF / dm - LEVEL_COEFF };
        let mut ratio = pen.pen_ratio_pct.unwrap_or(0.0) / 100.0;
        let mut base = base_def;
        if own {
            if let Some(m) = self.pen_ratio_mult {
                ratio = 1.0 - m;
            }
            if let Some(e) = self.enemy_def
                && e > 0.0
                && red < 1.0
            {
                base = e / (1.0 - red);
            }
        }
        let keep = 1.0 - clamp01(ratio);
        let left = if keep > 0.0 && eff > 0.0 {
            (eff + flat) / keep
        } else {
            let ignored: f64 = -terms_of(&self.hit_modifier_sources).iter().filter(|t| t.stat == "DefenceRatio").map(|t| t.value).sum::<f64>();
            base * (1.0 - if own { red } else { 0.0 }) - base * ignored.max(0.0)
        };
        Some(DefBase { left, base, pen: ratio, flat })
    }
}

impl CritLanes {
    pub fn of(rows: &[Hit], hits: &[usize], armorer: bool, unforced: &[bool]) -> CritLanes {
        let n = hits.len();
        let mut c = CritLanes { rate: lane(n, 0.0), gain: lane(n, 0.0), mult: lane(n, 1.0), floor: lane(n, 1.0), inv: lane(n, 1.0) };
        for i in 0..n {
            let h = &rows[hits[i]];
            if h.is_ember_scar() || h.is_anomaly || h.is_sharp(armorer) {
                continue;
            }
            let mut mult = h.crit_mult.unwrap_or_else(|| 1.0 + h.crit_dmg_pct.unwrap_or(0.0) / 100.0);
            if h.has_forced_crit() && !unforced.get(i).copied().unwrap_or(false) {
                if mult > 0.0 {
                    (c.rate[i], c.mult[i], c.floor[i], c.inv[i]) = (1.0, mult, 0.0, 1.0 / mult);
                }
                continue;
            }
            if !h.crit
                && mult <= 1.0
                && let Some(d) = h.crit_dmg_pct
            {
                mult = 1.0 + d / 100.0;
            }
            if let Some(pct) = h.crit_rate_pct {
                let old = 1.0 + clamp01(pct / 100.0) * (mult - 1.0);
                if old > 0.0 {
                    (c.rate[i], c.gain[i], c.mult[i], c.inv[i]) = (pct / 100.0, 1.0, mult, 1.0 / old);
                }
            } else if h.crit && mult != 0.0 {
                (c.rate[i], c.mult[i], c.inv[i]) = (1.0, mult, 1.0 / mult);
            }
        }
        c
    }
}

impl Lab {
    pub fn strike_of(&self, n: usize, eq_sheer: &[f64]) -> Strike {
        let me = &self.a.actors[n];
        let rows = self.a.report.rows.as_slice();
        let count = me.hits.len();
        let z = || lane(count, 0.0);
        let rupture = me.class == Class::Rupture;
        let armorer = me.class == Class::Armorer;
        let mut s = Strike {
            damage: z(),
            to_stat: [z(), z(), z()],
            to_sheer: z(),
            combat: [z(), z(), z()],
            dmg: z(),
            crit: CritLanes::of(rows, &me.hits, armorer, &[]),
            anom_crit: z(),
            lac: z(),
            lac_rate: z(),
            lac_gain: z(),
            lac_inv: lane(count, 1.0),
            res: lane(count, 1.0),
            res_gain: z(),
            res_inv: lane(count, 1.0),
            def: [z(), z(), z(), lane(count, 1e300)],
            def_old: lane(count, LEVEL_COEFF),
            ap: z(),
            anom: z(),
            disorder: z(),
            sheer: z(),
            sheer_floor: lane(count, f64::NEG_INFINITY),
            sharp: z(),
            armorer,
            windows: Vec::new(),
            links: Vec::new(),
            scars: Vec::new(),
            shares: self.shares_of(n),
            takes_init: vec![false; count],
            near: vec![OnceLock::new(); self.a.actors.len()],
        };
        for i in 0..count {
            let row = me.hits[i];
            let h = &rows[row];
            for k in 0..3 {
                s.combat[k][i] = 1.0 + self.a.combat[row][k];
            }
            if h.is_ember_scar() {
                s.scars.push(i);
                continue;
            }
            s.damage[i] = h.damage;
            let (link, window) = if me.class == Class::Bangboo { (None, None) } else { (self.base[n].links[i], self.a.windows.of[row]) };
            let scaled: Option<usize> = match h.scaling_stat.as_str() {
                "ATK" => Some(0),
                "HP" => Some(1),
                "DEF" => Some(2),
                "" => Some(if armorer && link.is_none() && window.is_none() { 2 } else { 0 }),
                _ => None,
            };
            if let Some(w) = window {
                s.windows.push((i, w, scaled));
            } else if let Some(l) = link {
                s.links.push((i, l.at.map(|at| (l.owner, at))));
            }
            if !(window.is_some() && scaled.is_some()) && rupture && link.is_none() {
                let k = over(h.sheer_force.unwrap_or(0.0));
                s.to_stat[0][i] = 0.3 * k;
                s.to_stat[1][i] = 0.1 * k;
                s.to_sheer[i] = k;
            } else {
                let k = scaled.unwrap_or(0);
                s.to_stat[k][i] = over(h.shown(k));
                s.takes_init[i] = k == 0 && !(window.is_some() && scaled.is_some());
            }
            let dmg = h.dmg_bonus_mult.unwrap_or_else(|| 1.0 + h.dmg_bonus_pct.unwrap_or(0.0) / 100.0);
            if dmg != 0.0 {
                s.dmg[i] = 1.0 / dmg;
            }
            if h.is_sharp(armorer) {
                let mult = h.sharp_crit_mult().unwrap_or(0.0);
                if let Some(pct) = h.crit_rate_pct
                    && mult > 1.0
                {
                    let old = sharp_expected(pct / 100.0, mult - 1.0);
                    if old > 0.0 {
                        (s.lac[i], s.lac_rate[i], s.lac_gain[i], s.lac_inv[i]) = (mult - 1.0, pct / 100.0, 1.0, 1.0 / old);
                    }
                }
            }
            if h.is_anomaly && h.crit {
                s.anom_crit[i] = over(h.anomaly_crit_mult.unwrap_or(0.0));
            }
            if let Some(m) = h.res_mult {
                if m > 0.0 {
                    (s.res[i], s.res_gain[i], s.res_inv[i]) = (m, 1.0, 1.0 / m);
                }
            } else if !self.cols.res
                && let Some(res) = h.enemy_res_pct
            {
                let ignored = h.res_ignore_pct.unwrap_or(0.0) / 100.0;
                (s.res[i], s.res_gain[i], s.res_inv[i]) = (1.0 - (res / 100.0 - ignored), 1.0, 1.0 / res_mult(res / 100.0, ignored));
            }
            if !rupture || h.is_anomaly {
                let mut pen = row;
                if let Some(o) = self.a.owners.owner[row]
                    && let Some(x) = o.proc
                {
                    pen = x;
                }
                if let Some(b) = h.def_base(&rows[pen], self.a.enemy_def, self.cols.def) {
                    (s.def[0][i], s.def[1][i], s.def[2][i], s.def[3][i]) = (b.left, b.base, b.pen, b.flat);
                    s.def_old[i] = LEVEL_COEFF + (b.left * (1.0 - clamp01(b.pen)) - b.flat).max(0.0);
                }
            }
            if h.is_anomaly {
                let m = h.anomaly_proficiency_mult.unwrap_or(0.0);
                s.ap[i] = if m > 0.0 {
                    1.0 / 100.0 / m
                } else if !self.cols.ap {
                    over(h.anomaly_proficiency.unwrap_or(0.0))
                } else {
                    0.0
                };
            }
            let anom = over(h.anomaly_dmg_mult.unwrap_or(1.0));
            if h.is_disorder() {
                s.disorder[i] = anom;
            } else if h.is_anomaly {
                s.anom[i] = anom;
            }
            if rupture {
                let m = h.sheer_dmg_mult.unwrap_or(0.0);
                if m > 0.0 {
                    s.sheer[i] = 1.0 / m;
                } else if !self.cols.sheer && !h.is_anomaly {
                    s.sheer[i] = 1.0 / (1.0 + eq_sheer[i]);
                    s.sheer_floor[i] = 0.0;
                }
            }
            s.sharp[i] = over(h.sharp_dmg_mult.unwrap_or(0.0));
        }
        s
    }

    fn near(&self, n: usize, m: usize) -> &[Near] {
        self.base[n].strike.near[m].get_or_init(|| {
            let rows = self.a.report.rows.as_slice();
            let from = self.a.actors[m].hits.as_slice();
            let mut out = Vec::new();
            for (i, &row) in self.a.actors[n].hits.iter().enumerate() {
                let unnamed = rows[row].unnamed_bonus_mult.unwrap_or(0.0);
                if rows[row].is_anomaly
                    && unnamed > 1.000001
                    && let Some(at) = self.a.latest_direct(from, rows[row].time_sec)
                    && let Some(ap) = rows[from[at]].anomaly_proficiency
                {
                    out.push(Near { i, unnamed, at, ap });
                }
            }
            out
        })
    }

    fn mate_ratio(&self, m: usize, p: &Seat, sheer: bool, at: Option<usize>) -> f64 {
        let Some(at) = at else {
            return 1.0;
        };
        let row = self.a.actors[m].hits[at];
        let h = &self.a.report.rows[row];
        let c = &self.a.combat[row];
        let was = if sheer { h.sheer_force.unwrap_or(0.0) } else { h.atk.unwrap_or(0.0) };
        if was <= 0.0 {
            return 1.0;
        }
        let atk = p.stat(at, c, 0);
        if sheer { (was + 0.3 * atk + 0.1 * p.stat(at, c, 1) + p.d.get(at, FLAT_SHEER)) / was } else { (was + atk) / was }
    }

    fn shares_of(&self, n: usize) -> Vec<WindowShare> {
        let mut out = Vec::new();
        for (window, w) in self.a.windows.list.iter().enumerate() {
            let mut share = WindowShare { window, ..Default::default() };
            for part in &w.parts {
                if let Some((m, i)) = self.place[part.hit]
                    && m == n
                {
                    share.parts.push((i, part.w));
                    for k in 0..3 {
                        share.kept[k] += part.w * (1.0 + self.a.combat[part.hit][k]);
                    }
                }
            }
            if !share.parts.is_empty() {
                out.push(share);
            }
        }
        out
    }

    pub fn window_shares_into(&self, seat: &mut Seat) {
        let shares = &self.base[seat.n].strike.shares;
        seat.windows.clear();
        seat.windows.reserve(shares.len());
        for x in shares {
            let mut out = WindowRead { delta: [0.0; 23], shift: [0.0; 3] };
            for k in 0..BUCKETS {
                if is_snapshot(k) && seat.d.uses(k) {
                    let from = seat.d.of(k);
                    out.delta[k] = x.parts.iter().map(|&(i, w)| w * from[i]).sum();
                }
            }
            for k in 0..3 {
                out.shift[k] = seat.screen[k] * x.kept[k] + (seat.screen[k] + seat.eq_screen[k]) * out.delta[k * 2] + out.delta[k * 2 + 1];
            }
            seat.windows.push(out);
        }
    }

    fn window_reads_into(&self, seats: &[&Seat], out: &mut Vec<WindowRead>) {
        let n = self.a.windows.list.len();
        out.clear();
        out.resize(n, WindowRead { delta: [0.0; 23], shift: [0.0; 3] });
        for seat in seats {
            for (share, x) in self.base[seat.n].strike.shares.iter().zip(&seat.windows) {
                let to = &mut out[share.window];
                for k in 0..BUCKETS {
                    to.delta[k] += x.delta[k];
                }
                for k in 0..3 {
                    to.shift[k] += x.shift[k];
                }
            }
        }
    }

    pub fn strike(&self, seats: &[&Seat], n: usize, work: &mut Work, keep: bool) -> f64 {
        let s = &self.base[n].strike;
        let p = seats[n];
        let level = &p.level;
        let count = p.d.n;
        let own = s.windows.is_empty() && s.links.is_empty();
        let len = work.atk.len();
        assert!(len.is_multiple_of(WIDE));
        let mut live_on = [false; 3];
        for k in 0..3 {
            let active = p.screen[k] != 0.0 || p.d.uses(k * 2) || p.d.uses(k * 2 + 1);
            live_on[k] = active || !own || (k == 0 && !level.plan.init.is_empty());
            if active {
                let (screen, eq) = (Many::all(p.screen[k]), Many::all(p.eq_screen[k]));
                let (pct, flat, combat, to) = (p.d.of(k * 2), p.d.of(k * 2 + 1), &s.combat[k], &mut work.live[k]);
                assert!(pct.len() >= len && flat.len() >= len && combat.len() >= len && to.len() >= len);
                let (pp, fp, cp, tp) = (pct.as_ptr(), flat.as_ptr(), combat.as_ptr(), to.as_mut_ptr());
                for i in (0..len).step_by(WIDE) {
                    unsafe {
                        let pct = Many::read_ptr(pp, i);
                        screen.fmadd(Many::read_ptr(cp, i) + pct, eq.fmadd(pct, Many::read_ptr(fp, i))).write_ptr(tp, i);
                    }
                }
            } else if live_on[k] {
                work.live[k].fill(0.0);
            }
        }
        if !own {
            work.d.copy(&p.d);
            if !s.windows.is_empty() {
                self.window_reads_into(seats, &mut work.reads);
            }
            for &(i, w, scaled) in &s.windows {
                let x = &work.reads[w];
                for k in 0..BUCKETS {
                    if is_snapshot(k) {
                        work.d.set(i, k, x.delta[k]);
                    }
                }
                for k in 0..3 {
                    work.live[k][i] = if scaled.is_some() {
                        x.shift[k]
                    } else {
                        live_delta(p.screen[k], p.eq_screen[k], x.delta[k * 2], x.delta[k * 2 + 1], s.combat[k][i] - 1.0)
                    };
                }
            }
            for &(i, from) in &s.links {
                let mut d: [f64; 23] = [0.0; 23];
                for k in 0..3 {
                    work.live[k][i] = 0.0;
                }
                if let Some((m, at)) = from {
                    d = seats[m].d.row(at);
                    for k in 0..3 {
                        work.live[k][i] = live_delta(seats[m].screen[k], seats[m].eq_screen[k], d[k * 2], d[k * 2 + 1], s.combat[k][i] - 1.0);
                    }
                }
                for k in 0..BUCKETS {
                    if is_snapshot(k) {
                        work.d.set(i, k, d[k]);
                    }
                }
            }
        }
        for &(i, k) in &level.plan.init {
            let linked = s.links.iter().find(|l| l.0 == i);
            let screen = match linked {
                Some((_, Some((m, _)))) => seats[*m].screen[0],
                Some((_, None)) => 0.0,
                None => p.screen[0],
            };
            work.live[0][i] = screen * k;
        }
        let d = if own { &p.d } else { &work.d };
        let one = Many::all(1.0);
        let has_sheer_flat = d.uses(FLAT_SHEER);
        let (ts_sheer, flat_sheer, out_atk) = (s.to_sheer.as_ptr(), d.of(FLAT_SHEER).as_ptr(), work.atk.as_mut_ptr());
        let ts = [s.to_stat[0].as_ptr(), s.to_stat[1].as_ptr(), s.to_stat[2].as_ptr()];
        let lv = [work.live[0].as_ptr(), work.live[1].as_ptr(), work.live[2].as_ptr()];
        assert!(s.to_sheer.len() >= len && d.of(FLAT_SHEER).len() >= len);
        for k in 0..3 {
            assert!(s.to_stat[k].len() >= len && work.live[k].len() >= len);
        }
        for i in (0..len).step_by(WIDE) {
            unsafe {
                let mut r = if has_sheer_flat { Many::read_ptr(ts_sheer, i).fmadd(Many::read_ptr(flat_sheer, i), one) } else { one };
                for k in 0..3 {
                    if live_on[k] {
                        r = Many::read_ptr(ts[k], i).fmadd(Many::read_ptr(lv[k], i), r);
                    }
                }
                r.write_ptr(out_atk, i);
            }
        }
        for (f, &new) in level.plan.flats.iter().zip(&p.flats) {
            let mut new = new;
            if let Some(m) = &f.mate {
                new += m.flat * (self.mate_ratio(m.mate, seats[m.mate], m.sheer, f.mate_at) - 1.0);
            }
            if (f.old > 0.0 || new > 0.0) && f.readable {
                work.atk[f.i] = ((f.base - f.known) * work.atk[f.i] + f.known * (if f.old > 0.0 { new / f.old } else { 1.0 })) / f.base;
            }
        }
        work.kit.copy_from_slice(&p.ratios);
        let owner = if level.kit.refringe.is_some() { Some(n) } else { (0..seats.len()).find(|&m| seats[m].level.kit.refringe.is_some()) };
        if let Some(m) = owner
            && let Some(pair) = &seats[m].level.kit.refringe
        {
            for x in self.near(n, m) {
                let old = pair.old.as_ref().map_or(0.0, |e| e.value(Some(x.ap)).unwrap_or(0.0));
                let new = pair.new.as_ref().map_or(0.0, |e| e.value(Some(x.ap + seats[m].d.get(x.at, AP))).unwrap_or(0.0));
                if abs(new - old) >= 0.000000000001 {
                    work.kit[x.i] *= (x.unnamed + new - old).max(0.0) / x.unnamed;
                }
            }
        }
        let crit = level.crit.as_ref().unwrap_or(&s.crit);
        #[cfg(feature = "mindscapes")]
        let keep = keep || !level.changes.is_empty();
        if keep {
            strike_hits::<true>(s, crit, d, &work.atk, &work.kit, p.crit_overflow, &mut work.out, &mut work.kept);
            for &i in &s.scars {
                for k in 0..10 {
                    work.kept[k][i] = 1.0;
                }
            }
        } else {
            strike_hits::<false>(s, crit, d, &work.atk, &work.kit, p.crit_overflow, &mut work.out, &mut work.kept);
        }
        #[cfg(feature = "mindscapes")]
        for (i, c) in &level.changes {
            let i = *i;
            let h = &self.a.report.rows[self.a.actors[n].hits[i]];
            if h.is_ember_scar() {
                continue;
            }
            let r: [f64; 10] = std::array::from_fn(|k| work.kept[k][i]);
            let anom_crit = (1.0 + s.anom_crit[i] * d.get(i, ANOM_CRIT_DMG)).max(0.0);
            work.out[i] = c.applied(h, work.out[i], r.iter().product(), r, d.row(i), anom_crit);
        }
        if let Some(scars) = &level.scars {
            for (i, r) in scars.ratios(&work.out[..count]) {
                work.out[i] = scars.damage[i] * r;
            }
        }
        sum(&work.out)
    }
}

impl Seat {
    pub fn stat(&self, i: usize, combat: &[f64; 3], k: usize) -> f64 {
        live_delta(self.screen[k], self.eq_screen[k], self.d.get(i, k * 2), self.d.get(i, k * 2 + 1), combat[k])
    }
}

impl Work {
    pub fn new(n: usize) -> Work {
        let z = || lane(n, 0.0);
        #[cfg(feature = "mindscapes")]
        let kept = (0..10).map(|_| z()).collect();
        #[cfg(not(feature = "mindscapes"))]
        let kept = Vec::new();
        Work { d: Columns::zero(n), live: [z(), z(), z()], atk: z(), kit: z(), reads: Vec::new(), out: z(), kept }
    }
}

fn strike_hits<const KEEP: bool>(s: &Strike, crit: &CritLanes, d: &Columns, atk: &[f64], kit: &[f64], overflow: f64, out: &mut [f64], kept: &mut [Vec<f64>]) {
    let n = out.len();
    assert!(
        n.is_multiple_of(WIDE)
            && atk.len() >= n
            && kit.len() >= n
            && s.damage.len() >= n
            && crit.rate.len() >= n
            && crit.gain.len() >= n
            && crit.mult.len() >= n
            && crit.floor.len() >= n
            && crit.inv.len() >= n
            && s.lac.len() >= n
            && s.lac_rate.len() >= n
            && s.lac_gain.len() >= n
            && s.lac_inv.len() >= n
            && s.anom_crit.len() >= n
            && s.dmg.len() >= n
            && s.res.len() >= n
            && s.res_gain.len() >= n
            && s.res_inv.len() >= n
            && s.def[0].len() >= n
            && s.def[1].len() >= n
            && s.def[2].len() >= n
            && s.def[3].len() >= n
            && s.def_old.len() >= n
            && s.ap.len() >= n
            && s.anom.len() >= n
            && s.disorder.len() >= n
            && s.sheer.len() >= n
            && s.sheer_floor.len() >= n
            && s.sharp.len() >= n
            && d.of(0).len() >= n
    );
    if KEEP {
        for k in 0..10 {
            assert!(kept[k].len() >= n);
        }
    }
    let one = Many::all(1.0);
    let zero = Many::all(0.0);
    let level = Many::all(LEVEL_COEFF);
    let least = Many::all(0.05);
    let has_overflow = overflow != 0.0;
    let overflow = Many::all(overflow);
    let has_crit = d.uses(CRIT_RATE) || d.uses(CRIT_DMG) || has_overflow;
    let has_lac = s.armorer && (d.uses(CRIT_RATE) || d.uses(LACERATION));
    let has_anom_crit = d.uses(ANOM_CRIT_DMG);
    let has_dmg = d.uses(DMG_BONUS);
    let has_res = d.uses(RES_IGNORE);
    let has_def = d.uses(DEF_SHRED) || d.uses(PEN_RATIO) || d.uses(FLAT_PEN);
    let has_ap = d.uses(AP);
    let has_anom = d.uses(ANOM_DMG) || d.uses(DISORDER_DMG);
    let has_sheer = d.uses(SHEER_PCT);
    let has_sharp = d.uses(SHARP);

    let p_cr = d.of(CRIT_RATE).as_ptr();
    let p_cd = d.of(CRIT_DMG).as_ptr();
    let p_lac = d.of(LACERATION).as_ptr();
    let p_ac = d.of(ANOM_CRIT_DMG).as_ptr();
    let p_dmg = d.of(DMG_BONUS).as_ptr();
    let p_res = d.of(RES_IGNORE).as_ptr();
    let p_shred = d.of(DEF_SHRED).as_ptr();
    let p_pen = d.of(PEN_RATIO).as_ptr();
    let p_fpen = d.of(FLAT_PEN).as_ptr();
    let p_ap = d.of(AP).as_ptr();
    let p_anom = d.of(ANOM_DMG).as_ptr();
    let p_dis = d.of(DISORDER_DMG).as_ptr();
    let p_sheer = d.of(SHEER_PCT).as_ptr();
    let p_sharp = d.of(SHARP).as_ptr();

    let (c_rate, c_gain, c_mult, c_floor, c_inv) = (crit.rate.as_ptr(), crit.gain.as_ptr(), crit.mult.as_ptr(), crit.floor.as_ptr(), crit.inv.as_ptr());
    let (sl_lac, sl_rate, sl_gain, sl_inv) = (s.lac.as_ptr(), s.lac_rate.as_ptr(), s.lac_gain.as_ptr(), s.lac_inv.as_ptr());
    let (s_ac, s_dmg, s_res, s_rg, s_ri) = (s.anom_crit.as_ptr(), s.dmg.as_ptr(), s.res.as_ptr(), s.res_gain.as_ptr(), s.res_inv.as_ptr());
    let (sd0, sd1, sd2, sd3, sd_old) = (s.def[0].as_ptr(), s.def[1].as_ptr(), s.def[2].as_ptr(), s.def[3].as_ptr(), s.def_old.as_ptr());
    let (s_ap, s_anom, s_dis, s_sh, s_shf, s_sp) =
        (s.ap.as_ptr(), s.anom.as_ptr(), s.disorder.as_ptr(), s.sheer.as_ptr(), s.sheer_floor.as_ptr(), s.sharp.as_ptr());
    let (p_atk, p_kit, p_base, p_out) = (atk.as_ptr(), kit.as_ptr(), s.damage.as_ptr(), out.as_mut_ptr());

    for i in (0..n).step_by(WIDE) {
        unsafe {
            let mut r_crit = if has_crit {
                let rate = Many::read_ptr(c_rate, i);
                let more = Many::read_ptr(c_gain, i) * Many::read_ptr(p_cr, i);
                let mut mult = Many::read_ptr(c_mult, i) + Many::read_ptr(p_cd, i);
                if has_overflow {
                    let spill = ((rate + more - one).max(zero) - (rate - one).max(zero)).max(zero);
                    mult = overflow.fmadd(spill, mult);
                }
                mult = mult.max(Many::read_ptr(c_floor, i));
                (rate + more).part().fmadd(mult - one, one) * Many::read_ptr(c_inv, i)
            } else {
                one
            };
            if has_lac {
                let gain = Many::read_ptr(sl_gain, i);
                let lac = gain.fmadd(Many::read_ptr(p_lac, i), Many::read_ptr(sl_lac, i));
                let rate = gain.fmadd(Many::read_ptr(p_cr, i), Many::read_ptr(sl_rate, i));
                r_crit = r_crit * rate.part().fmadd(lac, one) * (rate - one).part().fmadd(lac, one) * Many::read_ptr(sl_inv, i);
            }
            if has_anom_crit {
                r_crit = r_crit * Many::read_ptr(s_ac, i).fmadd(Many::read_ptr(p_ac, i), one).max(zero);
            }
            let r_dmg = if has_dmg { Many::read_ptr(p_dmg, i).fmadd(Many::read_ptr(s_dmg, i), one) } else { one };
            let r_res = if has_res {
                Many::read_ptr(s_rg, i).fmadd(Many::read_ptr(p_res, i), Many::read_ptr(s_res, i)).max(least) * Many::read_ptr(s_ri, i)
            } else {
                one
            };
            let r_def = if has_def {
                let left = (Many::read_ptr(sd0, i) - Many::read_ptr(sd1, i) * Many::read_ptr(p_shred, i)).max(zero);
                let def =
                    (left * (one - (Many::read_ptr(sd2, i) + Many::read_ptr(p_pen, i)).part()) - Many::read_ptr(sd3, i) - Many::read_ptr(p_fpen, i)).max(zero);
                Many::read_ptr(sd_old, i) / (level + def)
            } else {
                one
            };
            let r_ap = if has_ap { Many::read_ptr(p_ap, i).fmadd(Many::read_ptr(s_ap, i), one) } else { one };
            let r_anom = if has_anom {
                Many::read_ptr(p_dis, i).fmadd(Many::read_ptr(s_dis, i), Many::read_ptr(p_anom, i).fmadd(Many::read_ptr(s_anom, i), one))
            } else {
                one
            };
            let r_sheer = if has_sheer { Many::read_ptr(p_sheer, i).fmadd(Many::read_ptr(s_sh, i), one).max(Many::read_ptr(s_shf, i)) } else { one };
            let r_sharp = if has_sharp { Many::read_ptr(p_sharp, i).fmadd(Many::read_ptr(s_sp, i), one) } else { one };

            let r_atk = Many::read_ptr(p_atk, i);
            let r_kit = Many::read_ptr(p_kit, i);
            let mut hit = Many::read_ptr(p_base, i) * r_atk * r_kit;
            if has_sheer {
                hit = hit * r_sheer;
            }
            if has_dmg {
                hit = hit * r_dmg;
            }
            if has_crit || has_lac || has_anom_crit {
                hit = hit * r_crit;
            }
            if has_res {
                hit = hit * r_res;
            }
            if has_def {
                hit = hit * r_def;
            }
            if has_ap {
                hit = hit * r_ap;
            }
            if has_anom {
                hit = hit * r_anom;
            }
            if has_sharp {
                hit = hit * r_sharp;
            }
            hit.write_ptr(p_out, i);
            if KEEP {
                let all = [r_atk, r_sheer, r_dmg, r_crit, r_res, r_def, r_ap, r_anom, r_sharp, r_kit];
                for k in 0..10 {
                    all[k].write_ptr(kept[k].as_mut_ptr(), i);
                }
            }
        }
    }
}
