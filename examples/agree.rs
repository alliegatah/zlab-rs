use loadout_lab::*;
use std::time::Instant;

struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % n.max(1)
    }

    fn of<T: Clone>(&mut self, list: &[T]) -> T {
        list[self.below(list.len())].clone()
    }

    fn some<T>(&mut self, one_in: usize, v: T) -> Option<T> {
        if self.below(one_in) == 0 { Some(v) } else { None }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let read = |p: &str| Doc::parse(&std::fs::read(p).unwrap()).ok().unwrap();
    let count: usize = args.get(2).and_then(|x| x.parse().ok()).unwrap_or(400);
    let (log, loadout) = (read(&args[0]), read(&args[1]));
    let Ok(registry) = Registry::load("data") else { panic!("data") };
    let engines: Vec<(usize, Class)> = registry.engines.values().map(|e| (e.id, e.class)).collect();
    let discs: Vec<usize> = registry.discs.keys().copied().chain([0]).collect();
    let mains: Vec<MainStat> = read("data/da_stat_bases.json").root().get("mainstats").unwrap().fields().map(|f| MainStat::parse(&f.key())).collect();
    let Ok(a) = Analysis::build(&registry, log.root(), loadout.root()) else { panic!("log") };
    let mut lab = Lab::open(a, registry);
    if let Some(p) = args.get(3) {
        lab.price_at(p);
    }
    let mut session = Session::new(&lab);
    let mut dice = Dice(0x9E3779B97F4A7C15);
    let seats = lab.a.actors.len();
    let (mut worst, mut slow, mut fast) = (0.0f64, 0.0, 0.0);
    let mut last: Vec<Option<Choice>> = vec![None; seats];
    for turn in 0..count {
        let n = dice.below(seats);
        let mine: Vec<usize> = engines.iter().filter(|e| e.1 == lab.a.actors[n].class).map(|e| e.0).collect();
        if turn % 3 == 0 {
            last = vec![None; seats];
        }
        let subs = Substats {
            crit_rate: dice.below(14) as f64,
            crit_dmg: dice.below(14) as f64,
            atk_pct: dice.below(14) as f64,
            ap: dice.below(14) as f64,
            hp_pct: dice.below(6) as f64,
            def_pct: dice.below(6) as f64,
            flat_atk: dice.below(6) as f64,
            flat_hp: dice.below(3) as f64,
            flat_def: dice.below(3) as f64,
            flat_pen: dice.below(5) as f64,
        };
        let (engine, refine, level) = (dice.of(&mine), 1 + dice.below(5), dice.below(7));
        let (four, twos, main) = (dice.of(&discs), [0; 3].map(|_| dice.of(&discs)), [0; 3].map(|_| dice.of(&mains)));
        let mut c = Choice {
            engine: dice.some(2, engine),
            refine: dice.some(2, refine),
            four: dice.some(2, four),
            twos: twos.map(|t| dice.some(2, t)),
            mains: main.map(|m| dice.some(3, m)),
            subs: dice.some(2, subs),
            mindscape: dice.some(3, level),
            crit_overflow: if dice.below(6) == 0 { 0.4 } else { 0.0 },
            replay_engine: dice.below(12) == 0,
            replay_four: dice.below(12) == 0,
            ..Default::default()
        };
        if dice.below(10) == 0 {
            c.potential = Some(dice.below(7));
        }
        last[n] = Some(c);
        let t = Instant::now();
        let p = lab.price(&last);
        slow += t.elapsed().as_secs_f64();
        let t = Instant::now();
        let v = session.total(&last);
        fast += t.elapsed().as_secs_f64();
        for k in 0..seats {
            let off = (session.totals[k] - p.agents[k].total).abs() / p.agents[k].total.abs().max(1.0);
            if off > 1e-9 && worst < 1.0 {
                println!("turn {turn} seat {k} ({}): full {} session {} off {off:e}", lab.agent_name(k), p.agents[k].total, session.totals[k]);
                println!("  changed {n}: {}", shown(last[n].as_ref().unwrap()));
                worst = 1.0;
            }
            worst = worst.max(off);
        }
        std::hint::black_box(v);
    }
    println!("{count} choices, worst difference {worst:.1e}, full {:.3} ms, session {:.3} ms each", slow * 1e3 / count as f64, fast * 1e3 / count as f64);
}

fn shown(c: &Choice) -> String {
    format!(
        "{:?} {:?} four {:?} twos {:?} mains {:?} ms {:?} pot {:?} over {} replay {} {} subs {}",
        c.engine,
        c.refine,
        c.four,
        c.twos,
        c.mains,
        c.mindscape,
        c.potential,
        c.crit_overflow,
        c.replay_engine,
        c.replay_four,
        c.subs.is_some()
    )
}
