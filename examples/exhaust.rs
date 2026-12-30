use loadout_lab::*;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let read = |p: &str| Doc::parse(&std::fs::read(p).unwrap()).ok().unwrap();
    let (log, loadout) = (read(&args[0]), read(&args[1]));
    let Ok(r) = Registry::load("data") else { panic!() };
    let Ok(a) = Analysis::build(&r, log.root(), loadout.root()) else { panic!() };
    let lab = Lab::open(a, r);
    let none: Vec<Option<Choice>> = vec![None; lab.a.actors.len()];
    let mut s = Session::new(&lab);
    for n in 0..none.len() {
        if lab.a.actors[n].hits.is_empty() {
            continue;
        }
        let start = lab.whole_choice(n, &Choice::default());
        let what = Search { subs: Subs::Worn, ..lab.full_search(n, &start) };
        let engines: Vec<_> = what.engines.iter().copied().take(3).collect();
        let what = Search { engines: engines.clone(), ..what };
        let climbed = lab.optimise(n, &none, &start, &what);
        let hold = |k: usize| ["ER", "AM", "Impact"].contains(&start.mains[k].as_deref().unwrap_or(""));
        let opts: [&[&str]; 3] =
            [&["CRIT Rate", "CRIT DMG", "ATK%", "HP%", "DEF%", "AP"], &["ATK%", "HP%", "DEF%", "PEN Ratio", "DMG%"], &["ATK%", "HP%", "DEF%"]];
        let worn_two = start.twos[0].unwrap_or(0);
        let twos: Vec<usize> = if lab.r.moves_timeline(worn_two) {
            vec![worn_two]
        } else {
            lab.r.discs.values().filter(|d| !d.two.is_empty() && !lab.r.moves_timeline(d.id)).map(|d| d.id).collect()
        };
        let (mut best, mut tried) = (0.0f64, 0);
        for &(e, rf) in &engines {
            for &f in &what.fours {
                for &t in &twos {
                    if t == f {
                        continue;
                    }
                    let pick = |k: usize| -> Vec<String> {
                        if hold(k) { vec![start.mains[k].clone().unwrap()] } else { opts[k].iter().map(|x| x.to_string()).collect() }
                    };
                    for x in pick(0) {
                        for y in pick(1) {
                            for z in pick(2) {
                                let c = Choice {
                                    engine: Some(e),
                                    refine: Some(rf),
                                    four: Some(f),
                                    twos: [Some(t), start.twos[1], start.twos[2]],
                                    mains: [Some(x.clone()), Some(y.clone()), Some(z)],
                                    ..start.clone()
                                };
                                let mut team = none.clone();
                                team[n] = Some(c);
                                best = best.max(s.total(&team));
                                tried += 1;
                            }
                        }
                    }
                }
            }
        }
        println!("{}: climb {} builds, all {tried}; climb is {:.4}% below the best", lab.agent_name(n), climbed.tried, (best / climbed.total - 1.0) * 100.0);
    }
}
