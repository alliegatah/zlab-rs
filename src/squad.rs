use crate::*;

#[derive(Clone)]
pub struct SquadSource {
    pub key: String,
    pub effect: Effect,
}

fn squad_lines(e: &Effect, class: Class) -> Vec<Line> {
    e.lines
        .iter()
        .filter(|&l| l.scope != Scope::None && l.scope != Scope::Own && (l.when.class == Class::Unset || class == Class::Unset || l.when.class == class))
        .cloned()
        .collect::<Vec<_>>()
}
impl Effect {
    pub fn squad_part(&self, class: Class) -> Option<Effect> {
        let lines = squad_lines(self, class);
        if lines.is_empty() { None } else { Some(Effect { name: self.name.clone(), key: format!("{}#squad", self.key), lines }) }
    }
}

fn push_source(out: &mut Vec<SquadSource>, key: &str, effect: &Option<Effect>, class: Class) {
    if let Some(effect) = effect.as_ref().and_then(|e| e.squad_part(class)) {
        out.push(SquadSource { key: key.to_string(), effect });
    }
}
impl Registry {
    pub fn squad_sources(&self, b: &Build, class: Class) -> Vec<SquadSource> {
        let mut out: Vec<SquadSource> = Vec::new();
        push_source(&mut out, &format!("w{}", b.engine), &self.engine_effect(b.engine, b.refine, class), class);
        for id in b.sets() {
            push_source(&mut out, &format!("d{id}-2"), &self.disc_effect(id, 2), class);
            if id == b.four {
                push_source(&mut out, &format!("d{id}-4"), &self.disc_effect(id, 4), class);
            }
        }
        out
    }
}

#[derive(Clone)]
pub struct Worked {
    pub wearer: usize,
    pub key: String,
    pub effect: Effect,
    pub stats: [Option<f64>; 10],
}

pub fn key_piece(key: &str) -> (Piece, usize) {
    let dash = key.find("-").unwrap_or(key.len());
    let id = parse_count(&key[1..dash]).unwrap_or(0);
    if key.as_bytes()[0] == b'w' {
        (Piece::Engine, id)
    } else if key.ends_with("-4") {
        (Piece::Four, id)
    } else {
        (Piece::Two, id)
    }
}
impl Analysis {
    pub fn squad_buckets(&self, hits: &[usize], attr: Attr, target: Option<usize>, sources: &[Worked], own: &[String]) -> Buckets {
        let mut out = Buckets::zero(hits.len());
        let mut by_key: Vec<(String, Buckets)> = Vec::new();
        for s in sources {
            if target == Some(s.wearer) || own.contains(&s.key) {
                continue;
            }
            let w = &self.actors[s.wearer];
            let (piece, item) = key_piece(&s.key);
            let stacks = self.squad_stacks(hits, w.who, piece, item, &s.effect);
            let b = self.line_buckets(
                &Target { hits, attr },
                &s.effect,
                &Wear { wearer: Wearer { who: w.who, attr: w.element }, class: w.class, squad: true, stats: Some(s.stats), stacks, shift: None },
            );
            let k = by_key.iter().position(|x| x.0 == s.key).unwrap_or(by_key.len());
            if k == by_key.len() {
                by_key.push((s.key.clone(), Buckets::zero(hits.len())));
            }
            for i in 0..hits.len() {
                for j in 0..BUCKETS {
                    if b.at[i][j] > by_key[k].1.at[i][j] {
                        by_key[k].1.at[i][j] = b.at[i][j];
                    }
                }
            }
        }
        for x in &by_key {
            out.add(&x.1);
        }
        out
    }
}
