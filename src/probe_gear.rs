use crate::*;

#[derive(Clone, Serialize)]
pub struct GearRow {
    pub key: String,
    pub sums: Vec<Vec<f64>>,
    pub unread: Vec<String>,
}

impl GearRow {
    pub fn of(key: &str, b: &Buckets) -> GearRow {
        let mut sums: Vec<Vec<f64>> = Vec::new();
        for k in 0..BUCKETS {
            let mut sum: f64 = 0.0;
            let mut placed: f64 = 0.0;
            for i in 0..b.at.len() {
                sum += b.at[i][k];
                placed += b.at[i][k] * (i + 1) as f64;
            }
            if sum != 0.0 || placed != 0.0 {
                sums.push(vec![k as f64, sum, placed]);
            }
        }
        GearRow { key: key.to_string(), sums, unread: b.unread.iter().map(|n| format!("{}|{}|{}", n.text, n.line, n.why)).collect::<Vec<_>>() }
    }
}

fn as_class(e: &Effect, class: Class) -> Class {
    for l in &e.lines {
        if l.when.class != Class::Unset {
            return l.when.class;
        }
    }
    class
}
impl Analysis {
    pub fn probe_gear(&self, r: &Registry) -> String {
        let mut out: Vec<GearRow> = Vec::new();
        for n in 0..self.actors.len() {
            let me = &self.actors[n];
            let w = Wearer { who: me.who, attr: me.element };
            let name = self.cast.names[me.who].as_str();
            let stats = self.wearer_stats(n, &None);
            let shift = Shift { at: (0..me.hits.len()).map(|i| [(i % 3) as f64 * 20.0; 10]).collect::<Vec<_>>() };
            let mut effects: Vec<Effect> = Vec::new();
            for &e in r.engines.keys() {
                for refine in [1, 5] {
                    if let Some(x) = r.engine_effect(e, refine, Class::Unset) {
                        effects.push(x);
                    }
                }
            }
            for &d in r.discs.keys() {
                for p in [2, 4] {
                    if let Some(x) = r.disc_effect(d, p) {
                        effects.push(x);
                    }
                }
            }
            for e in &effects {
                let hits = Target { hits: &me.hits, attr: me.element };
                out.push(GearRow::of(
                    &format!("{name}|{}", e.key),
                    &self.line_buckets(&hits, e, &Wear { wearer: w, class: as_class(e, me.class), squad: false, stats: None, shift: None, stacks: None }),
                ));
                if e.lines.iter().any(|l| l.is_stat_gated()) {
                    out.push(GearRow::of(
                        &format!("{name}|{}|shifted", e.key),
                        &self.line_buckets(
                            &hits,
                            e,
                            &Wear { wearer: w, class: as_class(e, me.class), shift: Some(shift.clone()), squad: false, stats: None, stacks: None },
                        ),
                    ));
                }
                for m in 0..self.actors.len() {
                    if m == n {
                        continue;
                    }
                    let mate = &self.actors[m];
                    let on = Target { hits: &mate.hits, attr: mate.element };
                    out.push(GearRow::of(
                        &format!("{name}|{}|{}", e.key, self.cast.names[mate.who]),
                        &self.line_buckets(
                            &on,
                            e,
                            &Wear { wearer: w, class: as_class(e, me.class), squad: true, stats: Some(stats), shift: None, stacks: None },
                        ),
                    ));
                }
            }
        }
        encode(&out)
    }
}
