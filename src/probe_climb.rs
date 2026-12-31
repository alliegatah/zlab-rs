use crate::*;

#[derive(Serialize)]
struct ClimbRow {
    key: String,
    baseline: f64,
    total: f64,
    unread: Vec<String>,
    assumed: Vec<String>,
    engine: usize,
    four: usize,
    two: usize,
    mains: Vec<String>,
    subs: [f64; 10],
}

pub fn probe_climb(a: Analysis, r: Registry, asked: Node<'_>, target: &str) -> String {
    let mut lab = Lab::open(a, r);
    lab.price_at(target);
    let mut out: Vec<ClimbRow> = Vec::new();
    let others = vec![None; lab.a.actors.len()];
    for (n, m) in lab.a.actors.iter().enumerate() {
        let key = lab.agent_name(n);
        let Some(x) = object(asked, &key) else {
            continue;
        };
        if m.hits.is_empty() {
            continue;
        }
        let start = lab.whole_choice(n, &Choice::read(x, &m.build));
        let what = Search {
            engines: vec![(start.engine.unwrap_or(0), start.refine.unwrap_or(1))],
            fours: vec![start.four.unwrap_or(0)],
            twos: true,
            mains: true,
            subs: Subs::Crit,
            hold: false,
        };
        let best = lab.optimise(n, &others, &start, &what);
        let c = best.choice;
        let s = c.subs.unwrap_or_default();
        out.push(ClimbRow {
            key,
            baseline: best.start,
            total: best.total,
            unread: Vec::new(),
            assumed: Vec::new(),
            engine: c.engine.unwrap_or(0),
            four: c.four.unwrap_or(0),
            two: c.twos[0].unwrap_or(0),
            mains: c.mains.into_iter().flatten().map(|m| m.as_str().to_string()).collect(),
            subs: [s.crit_rate, s.crit_dmg, s.atk_pct, s.ap, s.hp_pct, s.def_pct, s.flat_atk, s.flat_hp, s.flat_def, s.flat_pen],
        });
    }
    encode(&out)
}
