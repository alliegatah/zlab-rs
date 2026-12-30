use crate::vector::*;
use crate::*;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Slot {
    Engine { id: usize, refine: usize, replay: bool },
    Four { id: usize, replay: bool },
    Two(usize),
}

struct Gear {
    plain: Sparse,
    reads: Sparse,
    gates: Vec<Gate>,
    asks: bool,
    shown: [f64; 4],
    squad: Option<Effect>,
    squad_stats: Vec<Live>,
}

struct Part {
    id: u64,
    cols: Sparse,
    gates: Vec<Gate>,
}

struct TeamPair {
    pair: KitPair,
    old: Option<KitEffect>,
    linear: bool,
}

struct Rank {
    id: u64,
    level: Arc<Level>,
    patch: Sparse,
    pairs: Vec<TeamPair>,
}

struct Outfit {
    stamp: u64,
    choice: Option<Choice>,
    pieces: Vec<(Slot, Rc<Gear>)>,
    fixed: Vec<Fixed>,
    inputs: SelfInputs,
    io: Inputs,
    stats: [Option<f64>; 10],
    screen: [f64; 3],
    rank: Rc<Rank>,
}

struct Shown {
    stat: Live,
    hits: Vec<(usize, f64)>,
}

enum Team {
    Scaled(Rc<Part>, f64),
    Turned(Rc<(u64, Inverted)>, f64),
}

type Units = Map<(u64, usize, usize, Vec<u64>), Rc<Part>>;

pub struct SessionCache {
    pub totals: Vec<f64>,
    outfits: Vec<Outfit>,
    seats: Vec<Seat>,
    works: Vec<Work>,
    recipes: Vec<Vec<u64>>,
    reads: Vec<Vec<bool>>,
    worn: Vec<Sparse>,
    squad: Vec<Sparse>,
    sourced: Vec<bool>,
    resources: Vec<Option<Resources>>,
    pieces: Map<(usize, Slot), Rc<Gear>>,
    parts: Map<(usize, usize, Slot), Rc<Part>>,
    ranks: Map<(usize, Option<usize>, Option<usize>), Rc<Rank>>,
    teams: Map<(usize, Vec<usize>), Rc<Part>>,
    units: Units,
    turns: Map<(u64, usize, usize), Option<Rc<(u64, Inverted)>>>,
    bare: Map<(usize, Slot), Rc<Sparse>>,
    items: Vec<Sparse>,
    shown: Vec<Vec<Shown>>,
    masks: Map<(usize, Attr), Rc<Vec<f64>>>,
    ids: u64,
    extra: Vec<Sparse>,
    scratch_a: Vec<Columns>,
    scratch_b: Vec<Columns>,
    scratch_vals: Vec<f64>,
    scratch_recipe: Vec<u64>,
}

pub struct Session<'a> {
    pub lab: &'a Lab,
    pub inner: SessionCache,
}

fn same_item(a: Slot, b: Slot) -> bool {
    match (a, b) {
        (Slot::Engine { id: x, .. }, Slot::Engine { id: y, .. }) | (Slot::Four { id: x, .. }, Slot::Four { id: y, .. }) => x == y,
        (Slot::Two(x), Slot::Two(y)) => x == y,
        _ => false,
    }
}

fn slots_of(b: &Build, c: &Choice) -> Vec<Slot> {
    let mut out = vec![Slot::Engine { id: b.engine, refine: b.refine, replay: c.replay_engine }, Slot::Four { id: b.four, replay: c.replay_four }];
    out.extend(b.sets().into_iter().map(Slot::Two));
    out
}

fn bits(v: Option<f64>) -> u64 {
    v.map_or(u64::MAX, f64::to_bits)
}

impl SessionCache {
    pub fn new(lab: &Lab) -> SessionCache {
        let a = &lab.a;
        let count = a.actors.len();
        let mut s = SessionCache {
            totals: vec![0.0; count],
            outfits: Vec::new(),
            seats: Vec::new(),
            works: a.actors.iter().map(|m| Work::new(m.hits.len())).collect(),
            recipes: vec![Vec::new(); count],
            reads: vec![vec![false; count]; count],
            worn: lab.base.iter().map(|b| Sparse::of_rows(&b.eq.at)).collect(),
            squad: lab.base.iter().map(|b| Sparse::of_rows(&b.eq_squad.at)).collect(),
            sourced: a.actors.iter().map(|m| m.hits.iter().any(|&i| !a.report.rows[i].attacker_stat_sources.is_empty())).collect(),
            resources: a.actors.iter().map(|m| lab.r.resources(&m.build)).collect(),
            pieces: Map::default(),
            parts: Map::default(),
            ranks: Map::default(),
            teams: Map::default(),
            units: Map::default(),
            turns: Map::default(),
            bare: Map::default(),
            items: lab.base.iter().map(|b| Sparse::of_rows(&b.items.at)).collect(),
            shown: (0..count).map(|_| Vec::new()).collect(),
            masks: Map::default(),
            ids: 0,
            extra: a.extra.iter().map(|x| x.as_ref().map_or_else(Sparse::default, |b| Sparse::of_rows(&b.at))).collect(),
            scratch_a: a.actors.iter().map(|m| Columns::zero(m.hits.len())).collect(),
            scratch_b: a.actors.iter().map(|m| Columns::zero(m.hits.len())).collect(),
            scratch_vals: Vec::new(),
            scratch_recipe: Vec::new(),
        };
        for n in 0..count {
            let strike = &lab.base[n].strike;
            for (_, from) in &strike.links {
                if let Some((m, _)) = from {
                    s.reads[n][*m] = true;
                }
            }
            for &(_, w, _) in &strike.windows {
                for part in &a.windows.list[w].parts {
                    if let Some((m, _)) = lab.place[part.hit] {
                        s.reads[n][m] = true;
                    }
                }
            }
            if a.actors[n].hits.iter().any(|&i| a.report.rows[i].is_anomaly && a.report.rows[i].unnamed_bonus_mult.unwrap_or(0.0) > 1.000001) {
                s.reads[n].fill(true);
            }
            let outfit = s.outfit(lab, n, None);
            let mut eq_screen = lab.base[n].worn.screen;
            if a.actors[n].class == Class::Bangboo {
                let mut bases = Vec::new();
                let mut lowest = f64::INFINITY;
                for &i in &a.actors[n].hits {
                    let h = &a.report.rows[i];
                    if let Some(atk) = h.atk.filter(|v| *v > 0.0) {
                        lowest = lowest.min(atk);
                        if !h.attacker_stat_sources.is_empty() {
                            let pct = terms_of(&h.attacker_stat_sources).iter().filter(|t| t.stat == "BaseAttackRatio").map(|t| t.value).sum::<f64>();
                            bases.push(atk / (1.0 + pct));
                        }
                    }
                }
                eq_screen[0] = median(&bases).unwrap_or(if lowest.is_finite() { lowest } else { 0.0 });
            }
            s.seats.push(Seat {
                n,
                d: Columns::zero(a.actors[n].hits.len()),
                ratios: lane(a.actors[n].hits.len(), 1.0),
                flats: Vec::new(),
                screen: [0.0; 3],
                eq_screen,
                crit_overflow: 0.0,
                level: outfit.rank.level.clone(),
                windows: Vec::new(),
                worth: Vec::new(),
            });
            s.outfits.push(outfit);
        }
        s
    }

    fn next_id(&mut self) -> u64 {
        self.ids += 1;
        self.ids
    }

    fn piece(&mut self, lab: &Lab, n: usize, slot: Slot) -> Rc<Gear> {
        if let Some(p) = self.pieces.get(&(n, slot)) {
            return p.clone();
        }
        let p = Rc::new(self.make_piece(lab, n, slot));
        self.pieces.insert((n, slot), p.clone());
        p
    }

    fn make_piece(&self, lab: &Lab, n: usize, slot: Slot) -> Gear {
        let r = lab.cand.as_ref().unwrap_or(&lab.r);
        let me = &lab.a.actors[n];
        let b = &lab.base[n];
        let count = me.hits.len();
        let mut wear = Wear { wearer: Wearer { who: me.who, attr: me.element }, class: me.class, squad: false, stats: None, shift: None, stacks: None };
        let mut gates: Vec<Gate> = Vec::new();
        let mut worn = Buckets::zero(count);
        let mut reads = Sparse::default();
        let mut shown = [0.0; 4];
        let mut asks = false;
        let effect: Option<Effect>;
        if let Slot::Two(id) = slot {
            effect = r.disc_effect(id, 2);
            if let Some(e) = r.two_effect(id) {
                worn = lab.a.worn_item(n, &e, None, &wear, "2pc", Some(&mut gates));
                asks = e.is_stat_gated();
                for (k, bucket) in [CRIT_RATE, CRIT_DMG, PEN_RATIO, AP].into_iter().enumerate() {
                    shown[k] = e.lines.iter().filter(|l| l.on_screen && l.trigger.is_none() && l.bucket == Some(bucket)).map(|l| l.value).sum();
                }
            }
        } else {
            let mut c = Worn { engine: None, four: None, two_effects: Vec::new(), engine_id: usize::MAX, four_id: usize::MAX, ..b.worn.clone() };
            let mut choice = Choice::default();
            let is_engine = match slot {
                Slot::Engine { id, refine, replay } => {
                    (c.engine_id, c.refine, c.engine, choice.replay_engine) = (id, refine, r.engine_effect(id, refine, me.class), replay);
                    true
                }
                Slot::Four { id, replay } => {
                    (c.four_id, c.four, choice.replay_four) = (id, r.disc_effect(id, 4), replay);
                    false
                }
                Slot::Two(_) => false,
            };
            let (same, held, own, from) = if is_engine {
                (c.engine_id == b.worn.engine_id && c.refine == b.worn.refine && !choice.replay_engine, &b.measured.engine, &b.own_engine, &b.worn.engine)
            } else {
                (c.four_id == b.worn.four_id && !choice.replay_four, &b.measured.four, &b.own_four, &b.worn.four)
            };
            let mut measured = if same { held.clone() } else { None };
            if let Some(plan) = &lab.plan {
                let p = if is_engine { lab.patched_run(n, plan, &c, measured, None, 0) } else { lab.patched_run(n, plan, &c, None, measured, 0) };
                measured = if is_engine { p.engine } else { p.four };
            }
            effect = if is_engine { c.engine.clone() } else { c.four.clone() };
            let same_id = if is_engine { c.engine_id == b.worn.engine_id } else { c.four_id == b.worn.four_id };
            wear.stacks = remap(own, from, &effect, same_id);
            if let Some(e) = &effect {
                worn = lab.a.worn_item(n, e, measured.as_ref(), &wear, "", Some(&mut gates));
                asks = measured.is_none() && e.is_stat_gated();
            }
            let mut eq = Buckets::zero(count);
            let mut cb = Buckets::zero(count);
            lab.apply_columns(n, &c, &choice, &mut eq, &mut cb, [measured.is_some(); 2], Some(is_engine));
            let mut d = Columns::zero(count);
            d.add_rows(&cb.at, 1.0);
            d.add_rows(&eq.at, -1.0);
            reads = d.sparse();
        }
        let squad = effect.and_then(|e| e.squad_part(me.class));
        let mut squad_stats: Vec<Live> = Vec::new();
        for l in squad.iter().flat_map(|e| &e.lines) {
            let test = l.when.threshold.as_ref().and_then(|t| t.stat);
            for s in l.from.as_ref().and_then(|f| f.stat).into_iter().chain(test) {
                if !squad_stats.contains(&s) {
                    squad_stats.push(s);
                }
            }
        }
        Gear { plain: Sparse::of_rows(&worn.at), reads, gates, asks, shown, squad_stats, squad }
    }

    fn rank(&mut self, lab: &Lab, n: usize, choice: &Choice) -> Rc<Rank> {
        let key = (n, choice.mindscape, choice.potential);
        if let Some(x) = self.ranks.get(&key) {
            return x.clone();
        }
        let level = lab.level(n, choice);
        let mut patch = Sparse::default();
        if let Some(plan) = &lab.plan
            && let Some(x) = lab.patched_run(n, plan, &lab.base[n].worn, None, None, level.to).kit
        {
            patch = Sparse::of_rows(&x);
        }
        let mut pairs = lab.a.kit_pairs(&lab.r, n, &Some(choice.clone()));
        pairs.retain(|p| p.e.scope != KitScope::Own && p.e.output != "refringeCoeff" && p.e.output != "none");
        let pairs = pairs
            .into_iter()
            .map(|p| {
                let mut old = p.old.clone();
                if p.changed
                    && old.is_some()
                    && let Some(x) = &p.new
                    && x.by_mindscape
                {
                    old = Some(x.clone());
                }
                let linear = p.e.bucket.is_some() && !p.e.is_hit_output() && p.e.output != "baseFlat" && p.e.input != KitInput::Impact;
                TeamPair { pair: p, old, linear }
            })
            .collect();
        let x = Rc::new(Rank { id: self.next_id(), level, patch, pairs });
        self.ranks.insert(key, x.clone());
        x
    }

    fn outfit(&mut self, lab: &Lab, n: usize, choice: Option<&Choice>) -> Outfit {
        let me = &lab.a.actors[n];
        let b = &lab.base[n];
        let plain = Choice::default();
        let c = choice.unwrap_or(&plain);
        let build = me.build.with(c);
        let worn = Worn::plain(&build, lab.cand.as_ref().unwrap_or(&lab.r));
        let pieces = slots_of(&build, c).into_iter().map(|s| (s, self.piece(lab, n, s))).collect::<Vec<_>>();
        let mut shown = worn.shown_all();
        for (_, p) in &pieces {
            for k in 0..4 {
                shown[k] += p.shown[k];
            }
        }
        let next = lab.r.inputs_of(&me.build, &b.worn, &b.played, Some((&build, worn.screen, shown)));
        let io = if lab.cand.is_some() {
            let w = Worn::of(&build, &lab.r, me.class);
            lab.r.inputs_of(&me.build, &b.worn, &b.played, Some((&build, w.screen, w.shown_all())))
        } else {
            next.clone()
        };
        let mut stats = b.stats;
        if !c.is_empty() {
            for (_, p) in &pieces {
                for &stat in &p.squad_stats {
                    stats[stat.at()] = self.wearer_stat(lab, n, &pieces, &worn, next.screen, stat);
                }
            }
        }
        Outfit {
            stamp: self.next_id(),
            choice: choice.cloned(),
            inputs: lab.self_inputs(n, &next, self.resources[n].zip(lab.r.resources(&build))),
            pieces,
            screen: next.screen,
            fixed: worn.fixed,
            io,
            stats,
            rank: self.rank(lab, n, c),
        }
    }

    fn bare_item(&mut self, lab: &Lab, n: usize, slot: Slot) -> Rc<Sparse> {
        if let Some(x) = self.bare.get(&(n, slot)) {
            return x.clone();
        }
        let (me, b, r) = (&lab.a.actors[n], &lab.base[n], lab.cand.as_ref().unwrap_or(&lab.r));
        let (effect, measured) = match slot {
            Slot::Engine { id, refine, replay } => (
                r.engine_effect(id, refine, me.class),
                if id == b.worn.engine_id && refine == b.worn.refine && !replay { b.measured.engine.as_ref() } else { None },
            ),
            Slot::Four { id, replay } => (r.disc_effect(id, 4), if id == b.worn.four_id && !replay { b.measured.four.as_ref() } else { None }),
            Slot::Two(id) => (r.two_effect(id), None),
        };
        let wear = Wear { wearer: Wearer { who: me.who, attr: me.element }, class: me.class, squad: false, stats: None, shift: None, stacks: None };
        let x = Rc::new(effect.map_or_else(Sparse::default, |e| Sparse::of_rows(&lab.a.worn_item(n, &e, measured, &wear, "", None).at)));
        self.bare.insert((n, slot), x.clone());
        x
    }

    fn wearer_stat(&mut self, lab: &Lab, n: usize, pieces: &[(Slot, Rc<Gear>)], worn: &Worn, screen: [f64; 3], stat: Live) -> Option<f64> {
        if !self.shown[n].iter().any(|x| x.stat == stat) {
            let hits = lab.a.stat_hits(n, stat);
            self.shown[n].push(Shown { stat, hits });
        }
        let bares = pieces.iter().map(|(slot, _)| self.bare_item(lab, n, *slot)).collect::<Vec<_>>();
        let d = &mut self.scratch_a[n];
        d.clear();
        for b in &bares {
            d.add_sparse(b);
        }
        d.take_sparse(&self.items[n]);
        let more: [f64; 4] = [CRIT_RATE, CRIT_DMG, PEN_RATIO, AP].map(|k| worn.shown(k, false) - lab.base[n].worn.shown(k, false));
        let eq = lab.base[n].worn.screen;
        let shown = self.shown[n].iter().find(|x| x.stat == stat)?;
        self.scratch_vals.clear();
        self.scratch_vals.reserve(shown.hits.len());
        for &(i, v) in &shown.hits {
            let at = |k: usize| {
                d.get(i, k)
                    + match k {
                        CRIT_RATE => more[0],
                        CRIT_DMG => more[1],
                        PEN_RATIO => more[2],
                        AP => more[3],
                        _ => 0.0,
                    }
            };
            self.scratch_vals.push(v + lab.a.shift_at(n, at, i, screen, eq, stat));
        }
        if self.scratch_vals.is_empty() {
            return None;
        }
        let middle = self.scratch_vals.len() / 2;
        Some(*self.scratch_vals.select_nth_unstable_by(middle, |x, y| x.total_cmp(y)).1)
    }

    fn squad_part(&mut self, lab: &Lab, target: usize, wearer: usize, slot: Slot, e: &Effect) -> Rc<Part> {
        let key = (target, wearer, slot);
        if let Some(p) = self.parts.get(&key) {
            return p.clone();
        }
        let a = &lab.a;
        let (t, w) = (&a.actors[target], &a.actors[wearer]);
        let (piece, item) = match slot {
            Slot::Engine { id, .. } => (Piece::Engine, id),
            Slot::Four { id, .. } => (Piece::Four, id),
            Slot::Two(id) => (Piece::Two, id),
        };
        let mut gates: Vec<Gate> = Vec::new();
        let stats = Some(lab.base[wearer].stats);
        let b = a.line_parts(
            &Target { hits: &t.hits, attr: t.element },
            e,
            &Wear {
                wearer: Wearer { who: w.who, attr: w.element },
                class: w.class,
                squad: true,
                stats,
                stacks: a.squad_stacks(&t.hits, w.who, piece, item, e),
                shift: None,
            },
            Some(&mut gates),
        );
        let mut d = Columns::zero(t.hits.len());
        d.add_rows(&b.at, 1.0);
        for g in &gates {
            g.pour(&stats, |_, _| 0.0, |i, k, v| d.set(i, k, d.get(i, k) - v));
        }
        if gates.is_empty() {
            floor_at_none(&mut d);
        }
        let part = Rc::new(Part { id: self.next_id(), cols: d.sparse(), gates });
        self.parts.insert(key, part.clone());
        part
    }

    fn team_mindscapes(&mut self, lab: &Lab, target: usize, priced: &[usize]) -> Rc<Part> {
        let key = (target, priced.to_vec());
        if let Some(p) = self.teams.get(&key) {
            return p.clone();
        }
        let part = Rc::new(Part { id: self.next_id(), cols: Sparse::of_rows(&lab.mindscape_ext(target, priced).at), gates: Vec::new() });
        self.teams.insert(key, part.clone());
        part
    }

    fn unit(&mut self, lab: &Lab, owner: usize, at: usize, target: usize, fo: f64) -> Rc<Part> {
        let o = &self.outfits[owner];
        let rank = o.rank.clone();
        let x = &rank.pairs[at];
        let mut state: Vec<u64> = Vec::new();
        if !x.linear {
            let c = o.choice.as_ref();
            state = vec![
                bits(o.io.new[x.pair.e.input.at()]),
                o.io.screen[0].to_bits(),
                c.and_then(|c| c.engine).unwrap_or(0) as u64,
                c.and_then(|c| c.refine).unwrap_or(0) as u64,
            ];
        }
        let key = (rank.id, at, target, state);
        if let Some(u) = self.units.get(&key) {
            return u.clone();
        }
        let mut pair = x.pair.clone();
        if x.linear {
            let mut one = pair.e.clone();
            (one.rate, one.flat, one.cap, one.multiplier, one.per, one.at_least) = (0.0, fo + 1.0, None, 1.0, 1.0, None);
            pair = KitPair { e: pair.e, old: x.old.clone(), new: Some(one), changed: false };
        }
        let mut io = o.io.clone();
        if x.linear && io.new[pair.e.input.at()].is_none() {
            io.new[pair.e.input.at()] = Some(0.0);
        }
        let ctx = KitCtx { owner, choice: o.choice.clone().unwrap_or_default(), pairs: Vec::new(), io, times: lab.base[owner].times.clone() };
        let mut out = Buckets::zero(lab.a.actors[target].hits.len());
        lab.kit_pair_ext(&ctx, &pair, target, self.sourced[target], &mut out);
        let part = Rc::new(Part { id: self.next_id(), cols: Sparse::of_rows(&out.at), gates: Vec::new() });
        if self.units.len() >= 512 {
            self.units.clear();
        }
        self.units.insert(key, part.clone());
        part
    }

    fn turn(&mut self, lab: &Lab, owner: usize, at: usize, target: usize) -> Option<Rc<(u64, Inverted)>> {
        let rank = self.outfits[owner].rank.clone();
        let key = (rank.id, at, target);
        if let Some(x) = self.turns.get(&key) {
            return x.clone();
        }
        let x = &rank.pairs[at];
        let e = &x.pair.e;
        let made = if (!e.target.is_empty() && !e.target.contains(&lab.a.actors[target].class)) || e.not_target.contains(&lab.a.actors[target].class) {
            None
        } else {
            lab.inverted(owner, &x.pair, x.old.as_ref()?, self.outfits[owner].io.old[e.input.at()], target)
        };
        let made = made.filter(|m| !m.pours.is_empty()).map(|m| Rc::new((self.next_id(), m)));
        self.turns.insert(key, made.clone());
        made
    }

    fn team_kits(&mut self, lab: &Lab, target: usize) -> Vec<Team> {
        let mut out = Vec::new();
        for owner in 0..self.outfits.len() {
            if self.outfits[owner].choice.is_none() {
                continue;
            }
            let rank = self.outfits[owner].rank.clone();
            for (at, x) in rank.pairs.iter().enumerate() {
                if x.pair.e.scope == KitScope::Teammates && owner == target {
                    continue;
                }
                let o = &self.outfits[owner];
                let k = x.pair.e.input.at();
                let was = x.old.as_ref().map_or(Some(0.0), |e| e.value(o.io.old[k]));
                let now = x.pair.new.as_ref().map_or(Some(0.0), |e| e.value(o.io.new[k]));
                let (Some(was), Some(now)) = (was, now) else {
                    continue;
                };
                if x.linear && x.pair.e.invert && self.sourced[target] && !x.pair.e.logs.is_empty() && x.pair.old.is_some() {
                    if let Some(turn) = self.turn(lab, owner, at, target) {
                        out.push(Team::Turned(turn, self.outfits[owner].io.moved(x.pair.e.input)));
                    }
                    continue;
                }
                if x.linear && abs(now - was) < 0.000000001 {
                    continue;
                }
                let part = self.unit(lab, owner, at, target, was);
                if !part.cols.is_empty() {
                    out.push(Team::Scaled(part, if x.linear { now - was } else { 1.0 }));
                }
            }
        }
        out
    }

    fn mask(&mut self, lab: &Lab, n: usize, attr: Attr) -> Rc<Vec<f64>> {
        let a = &lab.a;
        self.masks
            .entry((n, attr))
            .or_insert_with(|| {
                let me = &a.actors[n];
                let mut out = lane(me.hits.len(), 0.0);
                for (i, &row) in me.hits.iter().enumerate() {
                    if !a.keys[row].free && (attr == Attr::Unset || attr.reaches(a.info[row].attr.on_hit(me.element))) {
                        out[i] = 1.0;
                    }
                }
                Rc::new(out)
            })
            .clone()
    }

    fn dress(&mut self, lab: &Lab, n: usize, priced: &[usize]) -> bool {
        let mut squads: Vec<(Slot, Rc<Part>, usize)> = Vec::new();
        for w in 0..self.outfits.len() {
            if w == n {
                continue;
            }
            for k in 0..self.outfits[w].pieces.len() {
                let (slot, piece) = self.outfits[w].pieces[k].clone();
                let Some(e) = &piece.squad else {
                    continue;
                };
                if self.outfits[n].pieces.iter().any(|p| p.1.squad.is_some() && same_item(p.0, slot)) {
                    continue;
                }
                let part = self.squad_part(lab, n, w, slot, e);
                if !part.cols.is_empty() || !part.gates.is_empty() {
                    squads.push((slot, part, w));
                }
            }
        }
        let kits = self.team_kits(lab, n);
        let team = self.team_mindscapes(lab, n, priced);
        self.scratch_recipe.clear();
        self.scratch_recipe.push(self.outfits[n].stamp);
        self.scratch_recipe.push(team.id);
        for (_, p, w) in &squads {
            self.scratch_recipe.push(p.id);
            if !p.gates.is_empty() {
                self.scratch_recipe.extend(self.outfits[*w].stats.map(bits));
            }
        }
        for x in &kits {
            self.scratch_recipe.extend(match x {
                Team::Scaled(p, k) => [p.id, k.to_bits()],
                Team::Turned(p, k) => [p.0, k.to_bits()],
            });
        }
        if self.scratch_recipe == self.recipes[n] {
            return false;
        }
        self.recipes[n].clear();
        self.recipes[n].extend_from_slice(&self.scratch_recipe);
        for k in 0..self.outfits[n].fixed.len() {
            let attr = self.outfits[n].fixed[k].attr;
            if !self.masks.contains_key(&(n, attr)) {
                self.mask(lab, n, attr);
            }
        }
        let o = &self.outfits[n];
        let seat = &mut self.seats[n];
        let empty = o.choice.as_ref().is_none_or(|c| c.is_empty());
        seat.level = o.rank.level.clone();
        seat.screen = o.screen;
        seat.crit_overflow = o.choice.as_ref().map_or(0.0, |c| c.crit_overflow.max(0.0));
        let d = &mut seat.d;
        d.clear();
        for (_, p) in &o.pieces {
            d.add_sparse(&p.plain);
        }
        for f in &o.fixed {
            if let Some(mask) = self.masks.get(&(n, f.attr)) {
                add_times(d.of_mut(f.bucket), mask, f.value);
            }
        }
        d.take_sparse(&self.worn[n]);
        d.take_sparse(&self.squad[n]);
        let mut done: Vec<Slot> = Vec::new();
        for (slot, part, _) in &squads {
            if done.iter().any(|x| same_item(*x, *slot)) {
                continue;
            }
            done.push(*slot);
            let alike = squads.iter().filter(|x| same_item(x.0, *slot)).collect::<Vec<_>>();
            if alike.len() == 1 && part.gates.is_empty() {
                d.add_sparse(&part.cols);
                continue;
            }
            let most = &mut self.scratch_a[n];
            let one = &mut self.scratch_b[n];
            most.clear();
            for (_, part, w) in alike {
                one.clear();
                one.add_sparse(&part.cols);
                for g in &part.gates {
                    g.pour(&Some(self.outfits[*w].stats), |_, _| 0.0, |i, k, v| one.set(i, k, one.get(i, k) + v));
                }
                for k in 0..BUCKETS {
                    if one.uses(k) {
                        for (to, x) in most.of_mut(k).iter_mut().zip(one.of(k)) {
                            *to = to.max(*x);
                        }
                    }
                }
            }
            for k in 0..BUCKETS {
                if most.uses(k) {
                    add_to(d.of_mut(k), most.of(k));
                }
            }
        }
        for x in &kits {
            match x {
                Team::Scaled(p, k) => {
                    for (bucket, v) in &p.cols.list {
                        add_times(d.of_mut(*bucket), v, *k);
                    }
                }
                Team::Turned(p, k) => p.1.add(d, *k),
            }
        }
        d.add_sparse(&team.cols);
        d.add_sparse(&self.extra[n]);
        if !empty && o.pieces.iter().any(|p| p.1.asks) {
            let mut moved: Vec<(usize, usize, f64)> = Vec::new();
            for g in o.pieces.iter().flat_map(|p| &p.1.gates) {
                g.pour(&None, |_, _| 0.0, |i, k, v| moved.push((i, k, -v)));
                g.pour(&None, |i, s| lab.a.shift_at(n, |k| d.get(i, k), i, seat.screen, seat.eq_screen, s), |i, k, v| moved.push((i, k, v)));
            }
            for (i, k, v) in moved {
                d.of_mut(k)[i] += v;
            }
        }
        for (_, p) in &o.pieces {
            d.add_sparse(&p.reads);
        }
        d.add_sparse(&seat.level.at);
        d.add_sparse(&o.rank.patch);
        lab.settle(n, seat, &o.inputs, None);
        true
    }

    pub fn total(&mut self, lab: &Lab, choices: &[Option<Choice>]) -> f64 {
        let count = self.outfits.len();
        for n in 0..count {
            if self.outfits[n].choice != choices[n] {
                self.outfits[n] = self.outfit(lab, n, choices[n].as_ref());
            }
        }
        let priced = self.outfits.iter().map(|o| o.rank.level.to).collect::<Vec<_>>();
        let moved = (0..count).map(|n| self.dress(lab, n, &priced)).collect::<Vec<_>>();
        let seats = self.seats.iter().collect::<Vec<_>>();
        for n in 0..count {
            let reads = |m: usize| self.reads[n][m] || seats[n].level.plan.flats.iter().any(|f| f.mate.as_ref().is_some_and(|x| x.mate == m));
            if moved[n] || (0..count).any(|m| m != n && moved[m] && reads(m)) {
                self.totals[n] = lab.strike(&seats, n, &mut self.works[n], false);
            }
        }
        self.totals.iter().sum()
    }
}

impl std::ops::Deref for Session<'_> {
    type Target = SessionCache;
    fn deref(&self) -> &SessionCache {
        &self.inner
    }
}

impl<'a> Session<'a> {
    pub fn new(lab: &'a Lab) -> Session<'a> {
        Session { lab, inner: SessionCache::new(lab) }
    }

    pub fn total(&mut self, choices: &[Option<Choice>]) -> f64 {
        self.inner.total(self.lab, choices)
    }
}

fn floor_at_none(d: &mut Columns) {
    for k in 0..BUCKETS {
        if d.uses(k) {
            for v in d.of_mut(k) {
                *v = v.max(0.0);
            }
        }
    }
}
