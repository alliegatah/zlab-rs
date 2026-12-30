use loadout_lab::*;
use std::time::Instant;

const MAINS: [&[&str]; 3] = [&["CRIT Rate", "CRIT DMG", "ATK%", "HP%", "DEF%", "AP"], &["ATK%", "HP%", "DEF%", "PEN Ratio", "DMG%"], &["ATK%", "HP%", "DEF%"]];

fn split<I: Sync, R: Send>(items: &[I], f: impl Fn(&[I]) -> R + Sync) -> Vec<R> {
    let f = &f;
    std::thread::scope(|s| {
        let threads = items.chunks(items.len().div_ceil(12).max(1)).map(|p| s.spawn(move || f(p))).collect::<Vec<_>>();
        threads.into_iter().map(|t| t.join().unwrap()).collect()
    })
}

fn spreads(live: &[usize], left: f64, x: Rolls, base: &Rolls, mains: &[Option<String>; 3], out: &mut Vec<Rolls>) {
    let Some(&k) = live.first() else {
        if left == 0.0 && legal_rolls(&x, mains) {
            out.push(x);
        }
        return;
    };
    let mut n = 0.0;
    while n <= left.min(14.0 - base[k]) {
        let mut y = x;
        y[k] = base[k] + n;
        spreads(&live[1..], left - n, y, base, mains, out);
        n += 1.0;
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let read = |p: &str| Doc::parse(&std::fs::read(p).unwrap()).ok().unwrap();
    let (log, loadout) = (read(&args[0]), read(&args[1]));
    let Ok(r) = Registry::load("data") else { panic!() };
    let Ok(a) = Analysis::build(&r, log.root(), loadout.root()) else { panic!() };
    let lab = Lab::open(a, r);
    let none: Vec<Option<Choice>> = vec![None; lab.a.actors.len()];
    for n in (0..none.len()).filter(|&n| !lab.a.actors[n].hits.is_empty()) {
        let start = lab.whole_choice(n, &Choice::default());
        let all = lab.full_search(n, &start);
        let t = Instant::now();
        let best = lab.optimise(n, &none, &start, &all);
        let time = t.elapsed();
        let crit = lab.optimise(n, &none, &start, &Search { subs: Subs::Crit, ..all.clone() });
        println!(
            "{}: all substats {time:.2?}, {} builds, {:+.2}%; CRIT only {:+.2}%",
            lab.agent_name(n),
            best.tried,
            (best.total / best.start - 1.0) * 100.0,
            (crit.total / crit.start - 1.0) * 100.0
        );
        for (name, c) in [("worn", &start), ("best", &best.choice)] {
            let subs =
                Search { engines: vec![(c.engine.unwrap(), c.refine.unwrap())], fours: vec![c.four.unwrap()], twos: false, mains: false, subs: Subs::All, hold: false };
            let climbed = lab.optimise(n, &none, c, &subs);
            let worn = c.subs.as_ref().unwrap().rolls();
            let base = worn.map(|v| v.min(2.0));
            let team = |x: &Rolls| -> Vec<Option<Choice>> {
                let c = Choice { subs: Some(Substats::from_rolls(x)), ..c.clone() };
                (0..none.len()).map(|k| if k == n { Some(c.clone()) } else { None }).collect()
            };
            let mut s = Session::new(&lab);
            let now = s.total(&team(&worn));
            let mut live = (0..10)
                .filter(|&k| {
                    let at = |by: f64| std::array::from_fn(|x| if x == k { worn[x] + by } else { worn[x] });
                    [1.0, -2.0].iter().any(|&by| abs(s.total(&team(&at(by))) - now) > now * 1e-9)
                })
                .collect::<Vec<_>>();
            if let Some(k) = (6..10).find(|k| !live.contains(k)) {
                live.push(k);
            }
            let mut list = Vec::new();
            spreads(&live, worn.iter().sum::<f64>() - base.iter().sum::<f64>(), base, &base, &c.mains, &mut list);
            let step = list.len().div_ceil(std::env::var("MOST").ok().and_then(|x| x.parse().ok()).unwrap_or(4_000_000)).max(1);
            let list = list.into_iter().step_by(step).collect::<Vec<_>>();
            let top = split(&list, |p| {
                let mut s = Session::new(&lab);
                p.iter().map(|x| (s.total(&team(x)), *x)).fold((0.0, [0.0; 10]), |a, b| if b.0 > a.0 { b } else { a })
            });
            let top = top.into_iter().fold((0.0, [0.0; 10]), |a, b| if b.0 > a.0 { b } else { a });
            println!(
                "  {name} gear: {} legal spreads (1 in {step}), climb of {} builds is {:.4}% below the best",
                list.len(),
                climbed.tried,
                (top.0 / climbed.total - 1.0) * 100.0
            );
            if top.0 > climbed.total * (1.0 + 1e-6) {
                println!("    {:?} missed {:?}\n    found {:?}", c.mains, top.1, climbed.choice.subs.unwrap().rolls());
            }
        }
        if args.get(2).is_none() {
            continue;
        }
        let engine = (best.choice.engine.unwrap(), best.choice.refine.unwrap());
        let here = Search { engines: vec![engine], ..all.clone() };
        let found = lab.optimise(n, &none, &start, &here);
        let t = Instant::now();
        let held = |k: usize| ["ER", "AM", "Impact"].contains(&start.mains[k].as_deref().unwrap_or(""));
        let options = |k: usize| if held(k) { vec![start.mains[k].clone().unwrap()] } else { MAINS[k].iter().map(|x| x.to_string()).collect() };
        let worn_two = start.twos[0].unwrap_or(0);
        let mut twos = vec![worn_two];
        if !lab.r.moves_timeline(worn_two) {
            let mut seen = Vec::new();
            twos.clear();
            for d in lab.r.discs.values().filter(|d| !d.beta && !d.two.is_empty() && !lab.r.moves_timeline(d.id)) {
                let kind = d.two.iter().map(|l| (l.stat.clone(), l.value.to_bits(), l.trigger.is_some())).collect::<Vec<_>>();
                if seen.iter().filter(|x| **x == kind).count() < 2 {
                    seen.push(kind);
                    twos.push(d.id);
                }
            }
        }
        let mut jobs = Vec::new();
        for x in options(0) {
            for y in options(1) {
                for z in options(2) {
                    for &two in &twos {
                        jobs.push(([Some(x.clone()), Some(y.clone()), Some(z.clone())], two));
                    }
                }
            }
        }
        let mut top: (f64, String) = (0.0, String::new());
        for (mains, two) in &jobs {
            let fours = all.fours.iter().copied().filter(|f| f != two).collect::<Vec<_>>();
            let c = Choice { mains: mains.clone(), twos: [Some(*two), start.twos[1], start.twos[2]], ..start.clone() };
            let f = lab.optimise(n, &none, &c, &Search { fours, twos: false, mains: false, subs: Subs::All, engines: vec![engine], hold: false });
            if f.total > top.0 && f.choice.engine == Some(engine.0) {
                top = (f.total, format!("{:?} {:?} {:?} {:?}", f.choice.four, f.choice.twos[0], f.choice.mains, f.choice.subs.unwrap().rolls()));
            }
        }
        println!(
            "  every 4-piece, 2-piece and main stat on the best W-Engine ({} x {}, {:.1?}): search is {:.4}% below the best",
            jobs.len(),
            all.fours.len(),
            t.elapsed(),
            (top.0 / found.total - 1.0) * 100.0
        );
        if top.0 > found.total * (1.0 + 1e-6) {
            println!(
                "    missed {}\n    found {:?} {:?} {:?} {:?}",
                top.1,
                found.choice.four,
                found.choice.twos[0],
                found.choice.mains,
                found.choice.subs.unwrap().rolls()
            );
        }
    }
}
