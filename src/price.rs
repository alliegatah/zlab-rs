use crate::*;

#[derive(Clone)]
pub struct TeamPrice {
    pub total: f64,
    pub baseline: f64,
    pub agents: Vec<Projection>,
}

impl Lab {
    pub fn planned_shift(&self, n: usize, choice: &Choice) -> Option<Shift> {
        if choice.is_empty() {
            return None;
        }
        let me = &self.a.actors[n];
        let b = &self.base[n];
        let built = me.build.with(choice);
        if !self.candidate_sources(&built, me.class).iter().any(|s| s.effect.is_stat_gated()) {
            return None;
        }
        let c = self.candidate(&built, me.class);
        let same_engine = c.engine_id == b.worn.engine_id && c.refine == b.worn.refine && !choice.replay_engine;
        let same_four = c.four_id == b.worn.four_id && !choice.replay_four;
        let items = self.a.worn_buckets(
            n,
            &c,
            &(if same_engine { b.measured.engine.clone() } else { None }),
            &(if same_four { b.measured.four.clone() } else { None }),
            false,
            &None,
            &None,
            &None,
        );
        let mut d = Columns::zero(me.hits.len());
        d.add_rows(&items.at, 1.0);
        d.add_rows(&b.items.at, -1.0);
        for k in [CRIT_RATE, CRIT_DMG, PEN_RATIO, AP] {
            let more = c.shown(k, false) - b.worn.shown(k, false);
            for v in d.of_mut(k).iter_mut() {
                *v += more;
            }
        }
        let mut screen: [f64; 3] = [0.0; 3];
        for k in 0..3 {
            screen[k] = c.screen[k] - b.worn.screen[k];
        }
        Some(self.a.shift_of(n, &d, screen, b.worn.screen))
    }

    pub fn squad_ext(&self, choices: &[Option<Choice>]) -> Vec<Buckets> {
        let count = self.a.actors.len();
        let mut sources: Vec<Worked> = Vec::new();
        let mut own: Vec<Vec<String>> = Vec::new();
        for n in 0..count {
            let mut stats = self.base[n].stats;
            let list: Vec<SquadSource>;
            if let Some(c) = &choices[n]
                && !c.is_empty()
            {
                let me = &self.a.actors[n];
                list = self.candidate_sources(&me.build.with(c), me.class);
                if let Some(s) = self.planned_shift(n, c) {
                    stats = self.a.wearer_stats(n, &Some(s));
                }
            } else {
                list = self.candidate_sources(&self.a.actors[n].build, self.a.actors[n].class);
            }
            own.push(list.iter().map(|s| s.key.clone()).collect::<Vec<_>>());
            for s in &list {
                sources.push(Worked { wearer: n, key: s.key.clone(), effect: s.effect.clone(), stats });
            }
        }
        let mut out: Vec<Buckets> = Vec::new();
        for n in 0..count {
            let m = &self.a.actors[n];
            let mut b = self.a.squad_buckets(&m.hits, m.element, Some(n), &sources, &own[n]);
            for i in 0..b.at.len() {
                for k in 0..BUCKETS {
                    b.at[i][k] -= self.base[n].eq_squad.at[i][k];
                }
            }
            out.push(b);
        }
        out
    }

    pub fn selected_notes(&self, n: usize, choice: &Choice) -> Vec<Assumed> {
        let mut out: Vec<Assumed> = Vec::new();
        let a = &self.a;
        for owner in 0..a.actors.len() {
            if owner == n {
                continue;
            }
            for e in &self.base[owner].pairs {
                let Some(s) = e.selects else {
                    continue;
                };
                let pool = (0..a.actors.len()).filter(|&m| m != owner && a.actors[m].class == s.0).collect::<Vec<_>>();
                if pool.len() < 2 || !pool.contains(&n) {
                    continue;
                }
                let io = self.kit_ctx(n, choice).io;
                let played = pool.iter().copied().map(|m| if m == n { io.old[s.1.at()] } else { self.base[m].played.at[s.1.at()] }).collect::<Vec<_>>();
                let priced = pool.iter().copied().map(|m| if m == n { io.new[s.1.at()] } else { self.base[m].played.at[s.1.at()] }).collect::<Vec<_>>();
                if played.iter().any(|&v| v.is_none()) || priced.iter().any(|&v| v.is_none()) {
                    continue;
                }
                let before_at = highest(&played);
                let after_at = highest(&priced);
                if before_at == after_at {
                    continue;
                }
                let x = e.assumption.clone().unwrap_or_else(|| Assumption {
                    kind: "selection".to_string(),
                    value: String::new(),
                    label: String::new(),
                    why: String::new(),
                    text: String::new(),
                });
                out.push(Assumed {
                    line: format!("{}: {}", a.cast.names[a.actors[owner].who], e.label),
                    kind: x.kind.clone(),
                    assumed: format!("{} keeps it, as played", a.cast.names[a.actors[pool[before_at]].who]),
                    why: x.why.clone(),
                    text: format!(
                        "{} With this build {}'s {} would be the highest.",
                        x.text,
                        a.cast.names[a.actors[pool[after_at]].who],
                        s.1.text().replace("_", " ")
                    )
                    .trim()
                    .to_string(),
                    source: "candidate".to_string(),
                });
            }
        }
        out
    }
}

fn highest(list: &[Option<f64>]) -> usize {
    let mut k = 0;
    for i in 1..list.len() {
        if list[i].unwrap_or(0.0) > list[k].unwrap_or(0.0) {
            k = i;
        }
    }
    k
}
impl Lab {
    pub fn prepare_team(&self, choices: &[Option<Choice>], extra: &[Option<Buckets>]) -> Vec<Prep> {
        let count = self.a.actors.len();
        let mut ext = self.squad_ext(choices);
        let mut ctx: Vec<KitCtx> = Vec::new();
        for n in 0..count {
            if let Some(c) = &choices[n] {
                ctx.push(self.kit_ctx(n, c));
            }
        }
        let mut out: Vec<Prep> = Vec::new();
        let priced = (0..count).map(|n| self.r.priced_mindscape(&self.a.actors[n], &choices[n].clone())).collect::<Vec<_>>();
        for n in 0..count {
            let kit = self.kit_ext(&ctx, n);
            ext[n].add(&kit);
            let ms = self.mindscape_ext(n, &priced);
            for i in 0..ms.at.len() {
                for k in 0..BUCKETS {
                    ext[n].at[i][k] += ms.at[i][k];
                }
            }
            if n < extra.len()
                && let Some(x) = &extra[n]
            {
                ext[n].add(x);
            }
            let choice = choices[n].clone().unwrap_or_default();
            let mut p = self.prepare(n, &choice, &ext[n]);
            for u in &kit.unread {
                p.team_notes.push(u.clone());
            }
            for u in &ms.unread {
                p.team_notes.push(u.clone());
            }
            if let Some(c) = &choices[n] {
                for x in self.selected_notes(n, c) {
                    p.assumptions.push(x.clone());
                }
            }
            out.push(p);
        }
        out
    }

    pub fn price(&self, choices: &[Option<Choice>]) -> TeamPrice {
        self.price_with(choices, &self.a.extra)
    }

    pub fn price_with(&self, choices: &[Option<Choice>], extra: &[Option<Buckets>]) -> TeamPrice {
        let preps = self.prepare_team(choices, extra);
        let mut out = TeamPrice { total: 0.0, baseline: 0.0, agents: Vec::new() };
        for n in 0..preps.len() {
            let p = self.finish(&preps, n);
            out.total += p.total;
            out.baseline += p.baseline;
            out.agents.push(p);
        }
        out
    }
}
