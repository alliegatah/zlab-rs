use crate::*;

#[derive(Clone)]
pub struct Fixed {
    pub bucket: usize,
    pub value: f64,
    pub attr: Attr,
}

#[derive(Clone)]
pub struct Worn {
    pub engine_id: usize,
    pub refine: usize,
    pub four_id: usize,
    pub twos: [usize; 3],
    pub screen: [f64; 3],
    pub known: bool,
    pub fixed: Vec<Fixed>,
    pub engine: Option<Effect>,
    pub four: Option<Effect>,
    pub two_effects: Vec<Effect>,
}

#[derive(Clone, Default, PartialEq)]
pub struct Choice {
    pub engine: Option<usize>,
    pub refine: Option<usize>,
    pub four: Option<usize>,
    pub twos: [Option<usize>; 3],
    pub mains: [Option<String>; 3],
    pub empty: Option<Vec<usize>>,
    pub subs: Option<Substats>,
    pub mindscape: Option<usize>,
    pub potential: Option<usize>,
    pub crit_overflow: f64,
    pub replay_engine: bool,
    pub replay_four: bool,
}

impl Choice {
    pub fn is_empty(&self) -> bool {
        self.engine.is_none()
            && self.refine.is_none()
            && self.four.is_none()
            && !self.twos.iter().any(|&t| t.is_some())
            && !self.mains.iter().any(|m| m.is_some())
            && self.empty.is_none()
            && self.subs.is_none()
            && self.mindscape.is_none()
            && self.potential.is_none()
            && self.crit_overflow == 0.0
            && !self.replay_engine
            && !self.replay_four
    }
}

impl Build {
    pub fn with(&self, c: &Choice) -> Build {
        let mut out = self.clone();
        if let Some(e) = c.engine
            && e != 0
        {
            out.engine = e;
        }
        if let Some(r) = c.refine {
            out.refine = r.max(1).min(5);
        }
        if let Some(f) = c.four {
            out.four = f;
        }
        while out.twos.len() < 3 {
            out.twos.push(0);
        }
        if let Some(t) = c.twos[0] {
            out.twos[0] = t;
        }
        for i in [1, 2] {
            if out.four != 0 {
                out.twos[i] = 0;
            } else if let Some(t) = c.twos[i] {
                out.twos[i] = t;
            }
        }
        for i in 0..3 {
            if let Some(m) = &c.mains[i] {
                out.mains[i] = m.clone();
            }
        }
        if let Some(e) = &c.empty {
            out.empty = e.to_vec();
        }
        if let Some(s) = &c.subs {
            out.subs = s.clone();
        }
        if let Some(m) = c.mindscape {
            out.mindscape = m.min(6);
        }
        out
    }

    pub fn sets(&self) -> Vec<usize> {
        let mut out: Vec<usize> = Vec::new();
        if self.four != 0 {
            out.push(self.four);
        }
        for &t in &self.twos {
            if t != 0 && !out.contains(&t) {
                out.push(t);
            }
        }
        out
    }
}

impl Worn {
    fn add_main(&mut self, m: &str, r: &Registry) {
        let Some(main) = r.mainstats.get(m) else {
            return;
        };
        let bucket: usize = match main.stat.as_str() {
            "critRate" => CRIT_RATE,
            "critDmg" => CRIT_DMG,
            "penRatio" => PEN_RATIO,
            "ap" => AP,
            "elemDmgPct" | "dmgPct" => DMG_BONUS,
            _ => {
                return;
            }
        };
        self.fixed.push(Fixed { bucket, value: main.value, attr: main.attr.for_damage() });
    }

    pub fn of(b: &Build, r: &Registry, class: Class) -> Worn {
        let mut w = Worn::plain(b, r);
        w.engine = r.engine_effect(b.engine, b.refine, class);
        w.four = r.disc_effect(b.four, 4);
        w.two_effects = b.sets().into_iter().filter_map(|id| r.two_effect(id)).collect();
        w
    }

    pub fn plain(b: &Build, r: &Registry) -> Worn {
        let screen = Screen::of(b, r);
        let mut w = Worn {
            engine_id: b.engine,
            refine: b.refine,
            four_id: b.four,
            twos: [0, 0, 0],
            screen: if let Some(s) = &screen { [s.atk, s.hp, s.def] } else { [0.0, 0.0, 0.0] },
            known: screen.is_some(),
            fixed: Vec::new(),
            engine: None,
            four: None,
            two_effects: Vec::new(),
        };
        for i in 0..b.twos.len().min(3) {
            w.twos[i] = b.twos[i];
        }
        if let Some(e) = r.engines.get(&b.engine)
            && let Some(a) = &e.advanced
            && let Some(k) = bucket_of_stat(&a.stat)
            && k > FLAT_DEF
        {
            w.fixed.push(Fixed { bucket: k, value: a.value, attr: Attr::Unset });
        }
        for m in &b.mains {
            w.add_main(m, r);
        }
        for (bucket, value) in [
            (CRIT_RATE, b.subs.crit_rate * r.roll("crit_rate")),
            (CRIT_DMG, b.subs.crit_dmg * r.roll("crit_dmg")),
            (FLAT_PEN, b.subs.flat_pen * r.roll("flat_pen")),
            (AP, b.subs.ap * r.roll("ap")),
        ] {
            if value != 0.0 {
                w.fixed.push(Fixed { bucket, value, attr: Attr::Unset });
            }
        }
        w
    }

    pub fn shown_all(&self) -> [f64; 4] {
        [CRIT_RATE, CRIT_DMG, PEN_RATIO, AP].map(|k| self.shown(k, true))
    }

    pub fn shown(&self, bucket: usize, twos: bool) -> f64 {
        let mut sum: f64 = 0.0;
        for f in &self.fixed {
            if f.bucket == bucket {
                sum += f.value;
            }
        }
        if twos {
            for e in &self.two_effects {
                for l in &e.lines {
                    if l.on_screen && l.trigger.is_none() && l.bucket == Some(bucket) {
                        sum += l.value;
                    }
                }
            }
        }
        sum
    }
}

impl Registry {
    pub fn two_effect(&self, id: usize) -> Option<Effect> {
        let e = self.disc_effect(id, 2)?;
        let lines = e.lines.iter().filter(|&l| !l.screen_only).cloned().collect::<Vec<_>>();
        if lines.is_empty() { None } else { Some(Effect { name: e.name, key: format!("d{id}-2s"), lines }) }
    }
}

impl Analysis {
    pub fn add_fixed(&self, out: &mut Buckets, w: &Worn, hits: &[usize], attr: Attr) {
        for i in 0..hits.len() {
            if self.keys[hits[i]].free {
                continue;
            }
            for f in &w.fixed {
                if f.attr != Attr::Unset && !f.attr.reaches(self.info[hits[i]].attr.on_hit(attr)) {
                    continue;
                }
                out.at[i][f.bucket] += f.value;
            }
        }
    }
}
