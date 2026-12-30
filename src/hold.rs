use crate::*;

const HOLD_INPUTS: [&str; 2] = ["crit_rate", "initial_crit_rate"];
const HOLD_NEAR: f64 = 0.01;

#[derive(Clone, Copy)]
enum Amount {
    Holds,
    Unknown,
    At(f64),
}

pub struct Hold {
    want: Vec<Amount>,
    seen: Map<u64, bool>,
}

fn alike(a: Amount, b: Amount) -> bool {
    match (a, b) {
        (Amount::Unknown, _) | (_, Amount::Unknown) | (Amount::Holds, Amount::Holds) => true,
        (Amount::At(x), Amount::At(y)) => abs(x - y) <= HOLD_NEAR * abs(x).max(abs(y)) + 1e-9,
        _ => false,
    }
}

impl Lab {
    fn hold_amounts(&self, n: usize, c: &Choice) -> Vec<Amount> {
        self.timeline_conversions(n, c)
            .iter()
            .filter(|x| HOLD_INPUTS.contains(&x.input.as_str()))
            .map(|x| if x.holds { Amount::Holds } else { x.new.map_or(Amount::Unknown, Amount::At) })
            .collect()
    }

    pub fn hold(&self, n: usize, start: &Choice) -> Option<Hold> {
        let want = self.hold_amounts(n, start);
        (!want.is_empty()).then(|| Hold { want, seen: Map::default() })
    }
}

impl Hold {
    pub fn keeps(&mut self, lab: &Lab, n: usize, c: &Choice) -> bool {
        let me = &lab.a.actors[n];
        let shown = Worn::of(&me.build.with(c), &lab.r, me.class).shown(CRIT_RATE, true);
        if let Some(known) = self.seen.get(&shown.to_bits()) {
            return *known;
        }
        let have = lab.hold_amounts(n, c);
        let same = have.len() == self.want.len() && have.iter().zip(&self.want).all(|(a, b)| alike(*a, *b));
        self.seen.insert(shown.to_bits(), same);
        same
    }
}
