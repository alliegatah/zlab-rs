use crate::*;

pub fn probe_legal(asked: Node<'_>) -> String {
    asked
        .elems()
        .map(|x| {
            let rolls = x.at(0).map_or([0.0; 10], |r| std::array::from_fn(|k| r.at(k).and_then(|v| v.as_f64()).unwrap_or(0.0)));
            let mains = std::array::from_fn(|k| x.at(1).and_then(|m| m.at(k)).and_then(|v| v.as_str()).map(|s| MainStat::parse(&s)));
            if legal_rolls(&rolls, &mains) { '1' } else { '0' }
        })
        .collect()
}
