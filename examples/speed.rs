use loadout_lab::*;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let read = |p: &str| Doc::parse(&std::fs::read(p).unwrap()).ok().unwrap();
    let (log, loadout) = (read(&args[0]), read(&args[1]));
    let Ok(registry) = Registry::load("data") else { panic!("data") };
    let t = Instant::now();
    let Ok(a) = Analysis::build(&registry, log.root(), loadout.root()) else { panic!("log") };
    let analysis = t.elapsed();
    let t = Instant::now();
    let lab = Lab::open(a, registry);
    println!("analysis {analysis:.1?}, open {:.1?}, hits {:?}", t.elapsed(), lab.a.actors.iter().map(|m| m.hits.len()).collect::<Vec<_>>());
    let none: Vec<Option<Choice>> = vec![None; lab.a.actors.len()];
    for n in 0..none.len() {
        if lab.a.actors[n].hits.is_empty() {
            continue;
        }
        let start = lab.whole_choice(n, &Choice::default());
        let what = Search { subs: Subs::Crit, ..lab.full_search(n, &Choice::default()) };
        let team = |c: Choice| -> Vec<Option<Choice>> { (0..none.len()).map(|k| if k == n { Some(c.clone()) } else { None }).collect() };
        let engines: Vec<_> = what.engines.iter().map(|&(e, r)| team(Choice { engine: Some(e), refine: Some(r), ..Default::default() })).collect();
        let t = Instant::now();
        let full: f64 = engines.iter().map(|c| lab.price(c).total).sum();
        let full_time = t.elapsed();
        let mut s = Session::new(&lab);
        let t = Instant::now();
        let first: f64 = engines.iter().map(|c| s.total(c)).sum();
        let first_time = t.elapsed();
        let t = Instant::now();
        for _ in 0..50 {
            std::hint::black_box(engines.iter().map(|c| s.total(c)).sum::<f64>());
        }
        let again = t.elapsed() / 50;
        assert!((full / first - 1.0).abs() < 1e-12);
        let t = Instant::now();
        let one = lab.optimise(n, &none, &start, &Search { engines: vec![what.engines[0]], fours: vec![what.fours[0]], ..what.clone() });
        let one_time = t.elapsed();
        let t = Instant::now();
        let best = lab.optimise(n, &none, &start, &what);
        let all_time = t.elapsed();
        println!(
            "{}: {} W-Engines: full price {full_time:.2?}, session first {first_time:.2?}, again {again:.2?} | worn W-Engine and 4pc {one_time:.2?} ({} builds, {:+.1}%) | all {}x{} {all_time:.2?} ({} builds, {:+.1}%, {:.1} us each)",
            lab.agent_name(n),
            engines.len(),
            one.tried,
            (one.total / one.start - 1.0) * 100.0,
            what.engines.len(),
            what.fours.len(),
            best.tried,
            (best.total / best.start - 1.0) * 100.0,
            all_time.as_secs_f64() * 1e6 / best.tried as f64
        );
    }
}
