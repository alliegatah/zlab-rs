use crate::*;

#[derive(Clone, Serialize)]
pub struct WornRow {
    pub key: String,
    pub screen: Vec<f64>,
    pub fixed: Vec<Vec<f64>>,
    pub engine: Vec<Vec<f64>>,
    pub four: Vec<Vec<f64>>,
    pub engine_covered: Vec<String>,
    pub four_covered: Vec<String>,
    pub unread: Vec<String>,
    pub squad: Vec<String>,
}

pub fn sums_of(at: &[[f64; 23]]) -> Vec<Vec<f64>> {
    let mut out: Vec<Vec<f64>> = Vec::new();
    for k in 0..BUCKETS {
        let mut sum: f64 = 0.0;
        let mut placed: f64 = 0.0;
        for i in 0..at.len() {
            sum += at[i][k];
            placed += at[i][k] * (i + 1) as f64;
        }
        if sum != 0.0 || placed != 0.0 {
            out.push(vec![k as f64, sum, placed]);
        }
    }
    out
}
fn covered_names(m: &Option<Measured>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Some(x) = m {
        if let Some(c) = x.covered {
            for k in 0..BUCKETS {
                if c & (1 << k) != 0 {
                    out.push(BUCKET_NAMES[k].to_string());
                }
            }
        }
        for i in 0..x.replayed.len() {
            if x.replayed[i] != 0 {
                out.push(format!("{i}:{}", x.replayed[i]));
            }
        }
        if let Some(s) = &x.stacks {
            for n in 0..s.len() {
                if let Some(v) = &s[n] {
                    let mut sum: f64 = 0.0;
                    for i in 0..v.len() {
                        sum += v[i] * (i + 1) as f64;
                    }
                    out.push(format!("{n}={}", plain(sum)));
                }
            }
        }
    } else {
        out.push("none".to_string());
    }
    out
}
impl Analysis {
    pub fn probe_worn(&self, r: &Registry) -> String {
        let mut out: Vec<WornRow> = Vec::new();
        let stale = self.stale_names();
        for n in 0..self.actors.len() {
            let me = &self.actors[n];
            let w = Worn::of(&me.build, r, me.class);
            let m = self.measure_worn(r, n, &w, stale);
            let mut fixed = Buckets::zero(me.hits.len());
            self.add_fixed(&mut fixed, &w, &me.hits, me.element);
            out.push(WornRow {
                key: self.cast.names[me.who].clone(),
                screen: w.screen.to_vec(),
                fixed: sums_of(&fixed.at),
                engine: if let Some(x) = &m.engine { sums_of(&x.at) } else { Vec::new() },
                four: if let Some(x) = &m.four { sums_of(&x.at) } else { Vec::new() },
                engine_covered: covered_names(&m.engine),
                four_covered: covered_names(&m.four),
                unread: m.unread.iter().map(|u| format!("{}|{}", u.source, u.why)).collect::<Vec<_>>(),
                squad: r.squad_sources(&me.build, me.class).into_iter().map(|s| format!("{}:{}", s.key, s.effect.lines.len())).collect::<Vec<_>>(),
            });
        }
        encode(&out)
    }
}
