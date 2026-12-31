use crate::*;

#[derive(Clone, Serialize)]
pub struct BestRow {
    pub engine: String,
    pub four: String,
    pub two: String,
    pub mains: String,
    pub subs: String,
    pub dps: String,
    pub change: String,
    pub value: f64,
}

#[derive(Serialize)]
pub struct Best {
    pub agent: String,
    pub engines: usize,
    pub tried: usize,
    pub rows: Vec<BestRow>,
}

impl Lab {
    pub fn best(&self, n: usize, p: Picks, subs: Subs, only: Option<usize>) -> Best {
        let start = p.choice(self.worn_picks(n));
        let mut what = Search { subs, ..self.full_search(n, &start) };
        let engines = what.engines.len();
        if let Some(k) = only {
            what.engines = what.engines.into_iter().skip(k).take(1).collect();
        }
        let others = vec![None; self.a.actors.len()];
        let found = if what.engines.is_empty() { Vec::new() } else { self.best_by_engine(n, &others, &start, &what) };
        let played = self.price(&others).total;
        let mut rows = found.iter().filter(|f| f.total.is_finite()).map(|f| self.best_row(f, played)).collect::<Vec<_>>();
        rows.sort_by(|a, b| b.value.total_cmp(&a.value));
        Best { agent: self.agent_name(n), engines, tried: found.iter().map(|f| f.tried).sum(), rows }
    }

    fn best_row(&self, f: &Found, played: f64) -> BestRow {
        let c = &f.choice;
        let set = |id: Option<usize>| match id.filter(|&x| x != 0) {
            Some(id) => self.r.discs.get(&id).map_or(format!("{id}"), |d| d.name.clone()),
            None => "None".to_string(),
        };
        let slots = if c.four == Some(0) { 3 } else { 1 };
        let subs = c.subs.clone().unwrap_or_default();
        BestRow {
            engine: match self.r.engines.get(&c.engine.unwrap_or(0)) {
                Some(e) => format!("{} R{}", e.name, c.refine.unwrap_or(1)),
                None => "None".to_string(),
            },
            four: set(c.four),
            two: c.twos[..slots].iter().map(|&t| set(t)).collect::<Vec<_>>().join(", "),
            mains: c.mains.iter().map(|m| m.map_or("None", MainStat::as_str)).collect::<Vec<_>>().join(", "),
            subs: subs.rolls().iter().zip(SUB_NAMES).filter(|x| *x.0 > 2.0).map(|(n, name)| format!("{} {name}", rolls(*n))).collect::<Vec<_>>().join(", "),
            dps: count(js_round(f.total / self.a.duration_sec)),
            change: change_text(if played != 0.0 { (f.total / played - 1.0) * 100.0 } else { 0.0 }),
            value: f.total,
        }
    }
}

fn rolls(x: f64) -> String {
    format!("{}", js_round(x * 10.0) / 10.0)
}

impl Best {
    pub fn table(&self) -> String {
        let mut rows = vec![["W-Engine", "4-piece", "2-piece", "Slots 4, 5, 6", "Substat rolls", "Team DPS", "Change"].map(str::to_string)];
        rows.extend(self.rows.iter().map(|r| [&r.engine, &r.four, &r.two, &r.mains, &r.subs, &r.dps, &r.change].map(|x| x.clone())));
        let wide: [usize; 7] = std::array::from_fn(|k| rows.iter().map(|r| r[k].chars().count()).max().unwrap_or(0));
        let mut out = format!("{}: best builds by W-Engine, {} builds priced\n\n", self.agent, self.tried);
        for r in &rows {
            let line = r
                .iter()
                .enumerate()
                .map(|(k, x)| if k < 5 { format!("{x:<w$}", w = wide[k] + 2) } else { format!("{x:>w$}", w = wide[k] + 2) })
                .collect::<String>();
            out.push_str(line.trim_end());
            out.push('\n');
        }
        out
    }
}
