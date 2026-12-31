use crate::*;

pub fn picked(n: Node<'_>, key: &str) -> Option<usize> {
    let v = n.get(key)?;
    if let Some(s) = v.as_str() {
        return Some(parse_count(&s).unwrap_or(0));
    }
    let x = v.as_f64()?;
    if x > 0.0 { Some(x as usize) } else { None }
}
pub fn put(v: &mut f64, n: Node<'_>, key: &str) {
    if let Some(x) = opt(n, key) {
        *v = x;
    }
}
impl Choice {
    pub fn read(n: Node<'_>, worn: &Build) -> Choice {
        let mut c = Choice {
            engine: picked(n, "engineId"),
            refine: whole(n, "refine"),
            four: picked(n, "disc4"),
            twos: [picked(n, "disc2"), picked(n, "disc2b"), picked(n, "disc2c")],
            mindscape: whole(n, "mindscape"),
            potential: whole(n, "potential"),
            crit_overflow: number(n, "critOverflow"),
            ..Default::default()
        };
        for (i, key) in ["slot4", "slot5", "slot6"].into_iter().enumerate() {
            if let Some(v) = n.get(key)
                && let Some(s) = v.as_str()
            {
                c.mains[i] = Some(MainStat::parse(&s));
            }
        }
        if n.get("emptySlots").is_some() {
            c.empty = Some(ids(n, "emptySlots"));
        }
        if let Some(f) = object(n, "forceReplay") {
            c.replay_engine = yes(f, "engine");
            c.replay_four = yes(f, "disc4");
        }
        if let Some(s) = object(n, "substats") {
            let mut x = worn.subs.clone();
            put(&mut x.crit_rate, s, "crit_rate");
            put(&mut x.crit_dmg, s, "crit_dmg");
            put(&mut x.atk_pct, s, "atk_pct");
            put(&mut x.ap, s, "ap");
            put(&mut x.hp_pct, s, "hp_pct");
            put(&mut x.def_pct, s, "def_pct");
            put(&mut x.flat_atk, s, "flat_atk");
            put(&mut x.flat_hp, s, "flat_hp");
            put(&mut x.flat_def, s, "flat_def");
            put(&mut x.flat_pen, s, "flat_pen");
            c.subs = Some(x);
        }
        c
    }
}

pub fn whole(n: Node<'_>, key: &str) -> Option<usize> {
    let x = opt(n, key)?;
    Some(js_round(x).max(0.0) as usize)
}
