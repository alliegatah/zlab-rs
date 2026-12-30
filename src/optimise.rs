use crate::*;

const TIMELINE_STATS: [&str; 8] = ["energy", "er", "daze", "impactPct", "impact", "buildup", "am", "amPct"];
const TIMELINE_MAINS: [&str; 5] = ["ER", "AM", "Impact", "Energy Regen", "Anomaly Mastery"];
const MAIN_OPTIONS: [&[&str]; 3] =
    [&["CRIT Rate", "CRIT DMG", "ATK%", "HP%", "DEF%", "AP"], &["ATK%", "HP%", "DEF%", "PEN Ratio", "DMG%"], &["ATK%", "HP%", "DEF%"]];
const CRIT_TWOS: [usize; 2] = [31000, 32700];
const CRIT_MAINS: [&str; 2] = ["CRIT Rate", "CRIT DMG"];
const GAIN: f64 = 1.0 + 1e-6;
const BASE_ROLLS: f64 = 2.0;
const MOST_ROLLS: f64 = 12.0;
const PASSES: usize = 3;
const DEEP_MAINS: usize = 6;
const REFINED: usize = 3;
const TRIED: usize = 3;
const CLOSE: f64 = 0.95;
const WORTH: [usize; 10] = [0, 1, 2, 3, 4, 5, 6, 9, 7, 8];
const STEPS: [f64; 2] = [4.0, 1.0];
const LAST_STEPS: [f64; 3] = [1.0, 2.0, 3.0];

#[derive(Clone)]
pub struct Search {
    pub engines: Vec<(usize, usize)>,
    pub fours: Vec<usize>,
    pub twos: bool,
    pub mains: bool,
    pub subs: Subs,
    pub hold: bool,
}

#[derive(Clone)]
pub struct Found {
    pub choice: Choice,
    pub total: f64,
    pub start: f64,
    pub tried: usize,
}

impl Registry {
    pub fn moves_timeline(&self, set: usize) -> bool {
        self.discs.get(&set).is_some_and(|d| d.two.iter().any(|l| TIMELINE_STATS.contains(&l.stat.as_str())))
    }

    pub fn moves_timeline_four(&self, set: usize) -> bool {
        self.discs.get(&set).is_some_and(|d| d.two.iter().chain(&d.four).any(|l| TIMELINE_STATS.contains(&l.stat.as_str())))
    }

    fn two_options(&self, four: usize, worn: usize) -> Vec<usize> {
        let mut ids = self.discs.values().filter(|d| d.id != four && !d.beta && !d.two.is_empty() && !self.moves_timeline(d.id)).collect::<Vec<_>>();
        ids.sort_by_key(|d| d.id);
        let mut kinds: Vec<(Vec<(&str, u64, Option<&Trigger>)>, usize)> = Vec::new();
        for d in ids {
            let kind = d.two.iter().map(|l| (l.stat.as_str(), l.value.to_bits(), l.trigger.as_ref())).collect::<Vec<_>>();
            match kinds.iter_mut().find(|k| k.0 == kind) {
                Some(k) if d.id == worn => k.1 = d.id,
                Some(_) => {}
                None => kinds.push((kind, d.id)),
            }
        }
        kinds.into_iter().map(|k| k.1).collect()
    }
}

type Combo = ((usize, usize), usize);

struct Climb<'s, 'a> {
    lab: &'a Lab,
    cache: &'s mut SessionCache,
    choices: Vec<Option<Choice>>,
    n: usize,
    tried: usize,
    played: f64,
    hold: Option<Hold>,
}

impl Climb<'_, '_> {
    fn value(&mut self, c: &Choice) -> f64 {
        if let Some(hold) = &mut self.hold
            && !hold.keeps(self.lab, self.n, c)
        {
            return f64::NEG_INFINITY;
        }
        self.tried += 1;
        self.choices[self.n] = Some(c.clone());
        self.cache.total(self.lab, &self.choices)
    }

    fn best_of(&mut self, options: impl Iterator<Item = Choice>, now: f64) -> Option<(Choice, f64)> {
        let mut best: Option<(Choice, f64)> = None;
        for c in options {
            let v = self.value(&c);
            if v > now * GAIN && best.as_ref().is_none_or(|b| v > b.1) {
                best = Some((c, v));
            }
        }
        best
    }

    fn split_crit(&mut self, c: &Choice, held_two: bool) -> Option<(Choice, f64)> {
        let subs = c.subs.clone()?;
        let base = [subs.crit_rate.clamp(0.0, BASE_ROLLS), subs.crit_dmg.clamp(0.0, BASE_ROLLS)];
        let rolls = subs.crit_rate.max(0.0) - base[0];
        let total = rolls + subs.crit_dmg.max(0.0) - base[1];
        if total < 4.0 {
            return None;
        }
        let four = c.four.unwrap_or(0);
        let worn = c.twos[0].unwrap_or(0);
        let mut twos = Vec::new();
        if worn == 0 || worn != four {
            twos.push(worn);
        }
        if !held_two {
            twos.extend(CRIT_TWOS.into_iter().filter(|&t| t != worn && t != four));
        }
        let slot = c.mains[0].clone().unwrap_or_default();
        let mut mains = vec![slot.clone()];
        if let Some(k) = CRIT_MAINS.iter().position(|m| *m == slot) {
            mains.push(CRIT_MAINS[1 - k].to_string());
        }
        let first = *twos.first()?;
        let mut best: Option<(Choice, f64)> = None;
        let start = self.value(&crit_at(c, &base, total, rolls, first, &slot));
        for main in &mains {
            for &two in &twos {
                let room = |k: usize| {
                    let same = [Some(main), c.mains[1].as_ref(), c.mains[2].as_ref()].into_iter().flatten().filter(|m| m.trim() == CRIT_MAINS[k]).count();
                    BASE_ROLLS + (MOST_ROLLS - 2.0 * same as f64).max(0.0) - base[k]
                };
                let (mut lo, mut hi) = ((total - room(1)).max(0.0), room(0).min(total));
                if lo > hi {
                    continue;
                }
                while hi - lo > 2.0 {
                    let third = ((hi - lo) / 3.0).floor();
                    let (x, y) = (lo + third, hi - third);
                    if self.value(&crit_at(c, &base, total, x, two, main)) < self.value(&crit_at(c, &base, total, y, two, main)) {
                        lo = x + 1.0;
                    } else {
                        hi = y - 1.0;
                    }
                }
                let mut k = lo;
                while k <= hi {
                    let next = crit_at(c, &base, total, k, two, main);
                    let v = self.value(&next);
                    if best.as_ref().is_none_or(|b| v > b.1) && legal_choice(&next) {
                        best = Some((next, v));
                    }
                    k += 1.0;
                }
            }
        }
        best.filter(|b| b.1 > start * GAIN)
    }

    fn found(&mut self, start: &Choice, search: impl FnOnce(&mut Self) -> Option<(Choice, f64)>) -> Found {
        self.tried = 0;
        let played = self.played;
        let (choice, total) = search(self).unwrap_or_else(|| (start.clone(), f64::NEG_INFINITY));
        Found { choice, total, start: played, tried: self.tried }
    }

    fn two_steps(&self, now: &Choice, k: usize) -> Vec<Choice> {
        let slots = slots_of(now);
        let r = &self.lab.r;
        r.two_options(now.four.unwrap_or(0), now.twos[k].unwrap_or(0))
            .into_iter()
            .filter(|&id| slots.clone().all(|x| now.twos[x] != Some(id)))
            .map(|id| {
                let mut c = now.clone();
                c.twos[k] = Some(id);
                c
            })
            .collect()
    }

    fn main_steps(&self, now: &Choice, k: usize, dead: &[bool; 10]) -> Vec<Choice> {
        let worn = canon_main(now.mains[k].as_deref().unwrap_or(""));
        if TIMELINE_MAINS.contains(&worn) {
            return Vec::new();
        }
        MAIN_OPTIONS[k]
            .iter()
            .filter(|&&m| m != worn && !main_dead(m, dead))
            .map(|m| {
                let mut c = now.clone();
                c.mains[k] = Some(m.to_string());
                c
            })
            .collect()
    }

    fn main_sets(&self, now: &Choice, dead: &[bool; 10]) -> Vec<Choice> {
        let mut out = vec![now.clone()];
        for k in 0..3 {
            let more = out.iter().flat_map(|c| self.main_steps(c, k, dead)).collect::<Vec<_>>();
            out.extend(more);
        }
        out.remove(0);
        out
    }

    fn probe_dead(&mut self, c: &Choice, rolls: &Rolls, now: f64) -> [bool; 10] {
        let mut dead = [false; 10];
        if !now.is_finite() {
            return dead;
        }
        for &(k, by) in &[(3, 15.0), (4, 35.0), (5, 35.0), (7, 35.0), (8, 35.0)] {
            if self.value(&moved(c, rolls, k, by)) == now {
                dead[k] = true;
            }
        }
        dead
    }

    fn satisfy_hold(&mut self, c: &Choice, room: &Room, mut rolls: Rolls, worth: &[usize; 10]) -> Rolls {
        let Some(hold) = &mut self.hold else {
            return rolls;
        };
        if hold.keeps(self.lab, self.n, &with_rolls(c, &rolls)) {
            return rolls;
        }
        while rolls[0] < room.most[0] {
            let Some(&donor) = worth.iter().rev().find(|&&k| k != 0 && rolls[k] > room.least[k]) else {
                break;
            };
            let take = 1.0_f64.min(room.most[0] - rolls[0]).min(rolls[donor] - room.least[donor]);
            if take <= 0.0 {
                break;
            }
            rolls[0] += take;
            rolls[donor] -= take;
            if hold.keeps(self.lab, self.n, &with_rolls(c, &rolls)) {
                return rolls;
            }
        }
        rolls
    }

    fn climb(&mut self, mut now: Choice, what: &Search) -> (Choice, f64) {
        let mut value = if legal_choice(&now) { self.value(&now) } else { f64::NEG_INFINITY };
        let slots = slots_of(&now);
        let held = self.held_twos(&now);
        let none_dead = [false; 10];
        for _ in 0..PASSES {
            let mut moved = false;
            for k in slots.clone().filter(|&k| what.twos && !held[k]) {
                if let Some(b) = self.best_of(self.two_steps(&now, k).into_iter().filter(legal_choice), value) {
                    (now, value, moved) = (b.0, b.1, true);
                }
            }
            for k in (0..3).filter(|_| what.mains) {
                if let Some(b) = self.best_of(self.main_steps(&now, k, &none_dead).into_iter().filter(legal_choice), value) {
                    (now, value, moved) = (b.0, b.1, true);
                }
            }
            let hold = self.hold.take();
            let split = if what.subs == Subs::Crit { self.split_crit(&now, held[0]) } else { None };
            self.hold = hold;
            if let Some((c, _)) = split
                && legal_choice(&c)
                && !(slots.len() > 1 && (1..3).any(|k| c.twos[k] == c.twos[0] && c.twos[0] != Some(0)))
                && let v = self.value(&c)
                && v > value * GAIN
            {
                (now, value, moved) = (c, v, true);
            }
            if !moved {
                break;
            }
        }
        (now, value)
    }

    fn held_twos(&self, now: &Choice) -> [bool; 3] {
        now.twos.map(|t| self.lab.r.moves_timeline(t.unwrap_or(0)))
    }

    fn climb_all(&mut self, start: Choice, what: &Search, rule: &SubRule, deep: bool) -> Option<(Choice, f64)> {
        let mut now = start;
        let mut spread = self.best_subs(&now, rule)?;
        now = with_rolls(&now, &spread.rolls);
        let held = self.held_twos(&now);
        let mut dead = self.probe_dead(&now, &spread.rolls, spread.value);
        for _ in 0..PASSES {
            let before = spread.value;
            for k in slots_of(&now).filter(|&k| what.twos && !held[k]) {
                for c in self.two_steps(&now, k) {
                    let next = if deep || !spread.value.is_finite() {
                        let rolls = self.satisfy_hold(&c, &spread.room, spread.rolls, &WORTH);
                        let (rolls, value) = self.climb_rolls(&c, &spread.room, rolls, &mut WORTH.clone());
                        (rolls, value)
                    } else {
                        (spread.rolls, self.value(&c))
                    };
                    if next.1 > spread.value * GAIN {
                        now = with_rolls(&c, &next.0);
                        spread = Spread { rolls: next.0, value: next.1, ..spread };
                    }
                }
            }
            if !before.is_finite() && spread.value.is_finite() {
                dead = self.probe_dead(&now, &spread.rolls, spread.value);
            }
            if what.mains {
                let mut options = self.main_sets(&now, &dead).into_iter().filter_map(|c| self.fitted(&c, rule).map(|f| (c, f))).collect::<Vec<_>>();
                options.sort_by(|a, b| b.1.value.total_cmp(&a.1.value));
                for (c, next) in options.into_iter().take(if deep { DEEP_MAINS } else { 1 }) {
                    let next = if deep { self.best_subs(&c, rule) } else { Some(next) };
                    if let Some(next) = next
                        && next.value > spread.value * GAIN
                    {
                        now = with_rolls(&c, &next.rolls);
                        spread = next;
                    }
                }
            }
            if !before.is_finite() && spread.value.is_finite() {
                dead = self.probe_dead(&now, &spread.rolls, spread.value);
            }
            if let Some(next) = self.best_subs(&now, rule)
                && next.value > spread.value * GAIN
            {
                now = with_rolls(&now, &next.rolls);
                spread = next;
            }
            if !spread.value.is_finite() || (before.is_finite() && spread.value <= before * GAIN) {
                break;
            }
        }
        if deep && spread.value.is_finite() {
            let (rolls, value) = self.last_rolls(&now, rule, &spread, &dead);
            return Some((with_rolls(&now, &rolls), value));
        }
        Some((now, spread.value))
    }

    fn last_rolls(&mut self, c: &Choice, rule: &SubRule, spread: &Spread, dead: &[bool; 10]) -> (Rolls, f64) {
        let mut best = (spread.rolls, spread.value);
        let base = rule.base();
        loop {
            let from = best;
            for up in (0..10).filter(|&u| !dead[u]) {
                for down in (0..10).filter(|&d| d != up && from.0[d] > base[d]) {
                    for n in LAST_STEPS {
                        if from.0[down] - n < base[down] {
                            continue;
                        }
                        let mut x = from.0;
                        x[up] += n;
                        x[down] -= n;
                        if rule.holds(&x, &c.mains) {
                            let v = self.value(&with_rolls(c, &x));
                            if v > best.1 * GAIN {
                                best = (x, v);
                            }
                        }
                    }
                }
            }
            if best.1 <= from.1 {
                return best;
            }
        }
    }

    fn fitted(&mut self, c: &Choice, rule: &SubRule) -> Option<Spread> {
        let worn = c.subs.as_ref()?.rolls();
        let (rolls, room) = if legal_rolls(&worn, &c.mains) {
            (worn, rule.room_of(&worn, &c.mains))
        } else {
            let room = rule.plain(&c.mains);
            (rule.fit(&worn, &room, &WORTH)?, room)
        };
        let rolls = self.satisfy_hold(c, &room, rolls, &WORTH);
        Some(Spread { rolls, value: self.value(&with_rolls(c, &rolls)), room })
    }

    fn climb_rolls(&mut self, c: &Choice, room: &Room, from: Rolls, worth: &mut [usize; 10]) -> (Rolls, f64) {
        let mut x = from;
        let mut now = self.value(&with_rolls(c, &x));
        if !now.is_finite() {
            return (x, now);
        }
        let mut dead = [false; 10];
        for step in STEPS {
            loop {
                let mut up = Vec::new();
                let mut down = Vec::new();
                for k in 0..10 {
                    let more = step.min(room.most[k] - x[k]);
                    if more > 0.0 && !dead[k] {
                        let v = self.value(&moved(c, &x, k, more));
                        if v.is_finite() {
                            let gain = (v - now) / more;
                            dead[k] = gain == 0.0 && x[k] <= room.least[k];
                            up.push((gain, k));
                        }
                    }
                    let less = step.min(x[k] - room.least[k]);
                    if less > 0.0 {
                        let v = self.value(&moved(c, &x, k, -less));
                        if v.is_finite() {
                            down.push(((now - v) / less, k));
                        }
                    }
                }
                up.sort_by(|a, b| b.0.total_cmp(&a.0));
                down.sort_by(|a, b| a.0.total_cmp(&b.0));
                let open = up.iter().filter(|u| !dead[u.1]).map(|u| u.1);
                let full = (0..10).filter(|&k| x[k] >= room.most[k]);
                let mut order = full.chain(open).collect::<Vec<_>>();
                order.extend(WORTH.into_iter().filter(|k| !order.contains(k)).collect::<Vec<_>>());
                *worth = std::array::from_fn(|k| order[k]);
                let mut next = None;
                'pairs: for u in up.iter().take(TRIED) {
                    for d in down.iter().take(TRIED).filter(|d| d.1 != u.1 && u.0 > d.0 * CLOSE) {
                        let n = step.min(room.most[u.1] - x[u.1]).min(x[d.1] - room.least[d.1]);
                        let mut y = x;
                        y[u.1] += n;
                        y[d.1] -= n;
                        let v = self.value(&with_rolls(c, &y));
                        if v > now * GAIN {
                            next = Some((y, v));
                            break 'pairs;
                        }
                    }
                }
                let Some(b) = next else { break };
                (x, now) = b;
            }
        }
        (x, now)
    }

    fn best_subs(&mut self, c: &Choice, rule: &SubRule) -> Option<Spread> {
        let worn = c.subs.as_ref()?.rolls();
        let mut worth = WORTH;
        let plain = rule.plain(&c.mains);
        let from = self.satisfy_hold(c, &plain, rule.fit(&worn, &plain, &worth)?, &worth);
        let (full, v) = self.climb_rolls(c, &plain, from, &mut worth);
        let order = worth;
        let mut best = Spread { rolls: full, value: v, room: plain };
        for room in rule.exempt(&c.mains, &full, &order) {
            if let Some(from) = rule.fit(&full, &room, &order) {
                let from = self.satisfy_hold(c, &room, from, &order);
                let (x, v) = self.climb_rolls(c, &room, from, &mut worth);
                if v > best.value * GAIN && legal_rolls(&x, &c.mains) {
                    best = Spread { rolls: x, value: v, room };
                }
            }
        }
        if best.rolls != worn && legal_rolls(&worn, &c.mains) {
            let v = self.value(c);
            if v > best.value {
                best = Spread { rolls: worn, value: v, room: rule.room_of(&worn, &c.mains) };
            }
        }
        Some(best)
    }
}

struct Spread {
    rolls: Rolls,
    value: f64,
    room: Room,
}

fn main_dead(m: &str, dead: &[bool; 10]) -> bool {
    match m {
        "AP" => dead[3],
        "HP%" => dead[4],
        "DEF%" => dead[5],
        _ => false,
    }
}

fn legal_choice(c: &Choice) -> bool {
    c.subs.as_ref().is_none_or(|s| legal_rolls(&s.rolls(), &c.mains))
}

fn slots_of(c: &Choice) -> std::ops::Range<usize> {
    if c.four == Some(0) { 0..3 } else { 0..1 }
}

fn with_rolls(c: &Choice, x: &Rolls) -> Choice {
    Choice { subs: Some(Substats::from_rolls(x)), ..c.clone() }
}

fn moved(c: &Choice, x: &Rolls, k: usize, by: f64) -> Choice {
    let mut y = *x;
    y[k] += by;
    with_rolls(c, &y)
}

fn crit_at(c: &Choice, base: &[f64; 2], total: f64, rolls: f64, two: usize, main: &str) -> Choice {
    let mut out = c.clone();
    out.twos[0] = Some(two);
    out.mains[0] = Some(main.to_string());
    if let Some(s) = &mut out.subs {
        s.crit_rate = base[0] + rolls;
        s.crit_dmg = base[1] + total - rolls;
    }
    out
}

impl Lab {
    pub fn whole_choice(&self, n: usize, c: &Choice) -> Choice {
        let b = self.a.actors[n].build.with(c);
        Choice {
            engine: Some(b.engine),
            refine: Some(b.refine),
            four: Some(b.four),
            twos: std::array::from_fn(|k| b.twos.get(k).copied()),
            mains: std::array::from_fn(|k| b.mains.get(k).cloned()),
            subs: Some(b.subs),
            ..c.clone()
        }
    }

    pub fn full_search(&self, n: usize, start: &Choice) -> Search {
        let c = self.whole_choice(n, start);
        let r = self.cand.as_ref().unwrap_or(&self.r);
        let worn = (c.engine.unwrap_or(0), c.refine.unwrap_or(1));
        let mut engines = vec![worn];
        engines.extend(r.engines.values().filter(|e| e.class == self.a.actors[n].class && e.id != worn.0 && !e.beta).map(|e| (e.id, e.standard)));
        let four = c.four.unwrap_or(0);
        let mut fours = vec![four];
        let extra_moves = four == 0 && (1..3).any(|k| c.twos[k].is_some_and(|t| r.moves_timeline(t)));
        if !r.moves_timeline_four(four) && !extra_moves {
            fours.extend(r.discs.values().filter(|d| d.id != four && !d.beta && !d.four.is_empty() && !r.moves_timeline_four(d.id)).map(|d| d.id));
        }
        Search { engines, fours, twos: true, mains: true, subs: Subs::All, hold: true }
    }

    pub fn best_by_engine(&self, n: usize, others: &[Option<Choice>], start: &Choice, what: &Search) -> Vec<Found> {
        self.best_by_engine_with(n, others, start, what, None)
    }

    pub fn best_by_engine_cached(&self, n: usize, others: &[Option<Choice>], start: &Choice, what: &Search, cache: &mut SessionCache) -> Vec<Found> {
        self.best_by_engine_with(n, others, start, what, Some(cache))
    }

    pub(crate) fn first_round(&self, n: usize, others: &[Option<Choice>], start: &Choice, what: &Search, cache: Option<&mut SessionCache>) -> Vec<Found> {
        let rule = SubRule::of(&start.subs.clone().unwrap_or_default());
        let pairs = what.engines.iter().flat_map(|&e| what.fours.iter().map(move |&f| (e, f))).collect::<Vec<Combo>>();
        let hold = what.hold && (what.subs == Subs::All || pairs.len() > 1);
        let each = |climb: &mut Climb, &((engine, refine), four): &Combo| {
            let mut ch = Choice { engine: Some(engine), refine: Some(refine), four: Some(four), ..start.clone() };
            if four != 0 && ch.twos[0] == Some(four) {
                ch.twos[0] = Some(start.four.unwrap_or(0));
            }
            if what.hold && !hold {
                climb.hold = self.hold(n, &ch);
            }
            climb.found(start, |x| if what.subs == Subs::All { x.climb_all(ch, what, &rule, false) } else { Some(x.climb(ch, what)) })
        };
        match cache {
            Some(c) => self.search_with_cache(c, n, others, start, &pairs, hold, &each),
            None => self.search_parts(n, others, start, &pairs, hold, &each),
        }
    }

    pub(crate) fn refine_round(
        &self,
        n: usize,
        others: &[Option<Choice>],
        start: &Choice,
        what: &Search,
        seeds: &[Choice],
        cache: Option<&mut SessionCache>,
    ) -> Vec<Found> {
        let rule = SubRule::of(&start.subs.clone().unwrap_or_default());
        let each = |climb: &mut Climb, c: &Choice| climb.found(start, |x| x.climb_all(c.clone(), what, &rule, true));
        match cache {
            Some(c) => self.search_with_cache(c, n, others, start, seeds, what.hold, &each),
            None => self.search_parts(n, others, start, seeds, what.hold, &each),
        }
    }

    fn best_by_engine_with(&self, n: usize, others: &[Option<Choice>], start: &Choice, what: &Search, mut cache: Option<&mut SessionCache>) -> Vec<Found> {
        if what.engines.is_empty() || what.fours.is_empty() {
            return Vec::new();
        }
        let start = self.whole_choice(n, start);
        let first = self.first_round(n, others, &start, what, cache.as_deref_mut());
        let each = first.chunks(what.fours.len().max(1));
        if what.subs != Subs::All {
            return each.map(best_found).collect();
        }
        let few = each
            .clone()
            .flat_map(|list| {
                let mut list = list.iter().collect::<Vec<_>>();
                list.sort_by(|a, b| b.total.total_cmp(&a.total));
                list.into_iter().take(REFINED).map(|f| f.choice.clone()).collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let second = self.refine_round(n, others, &start, what, &few, cache);
        let refined = what.fours.len().clamp(1, REFINED);
        each.zip(second.chunks(refined))
            .map(|(a, b)| {
                let mut best = best_found(b);
                best.tried += a.iter().map(|x| x.tried).sum::<usize>();
                best
            })
            .collect()
    }

    pub fn optimise(&self, n: usize, others: &[Option<Choice>], start: &Choice, what: &Search) -> Found {
        let found = self.best_by_engine(n, others, start, what);
        let start = self.whole_choice(n, start);
        if found.is_empty() {
            let mut choices = others.to_vec();
            choices[n] = Some(start.clone());
            let total = SessionCache::new(self).total(self, &choices);
            return Found { choice: start, start: total, total, tried: 1 };
        }
        let mut best = best_found(&found);
        if best.total <= best.start && legal_choice(&start) {
            best.choice = start;
            best.total = best.start;
        }
        best
    }

    fn search_with_cache<I>(
        &self,
        cache: &mut SessionCache,
        n: usize,
        others: &[Option<Choice>],
        start: &Choice,
        items: &[I],
        hold_run: bool,
        each: &impl Fn(&mut Climb, &I) -> Found,
    ) -> Vec<Found> {
        let mut climb = Climb { lab: self, cache, choices: others.to_vec(), n, tried: 0, played: 0.0, hold: None };
        climb.played = climb.value(start);
        if hold_run {
            climb.hold = self.hold(n, &Choice::default());
        }
        items.iter().map(|x| each(&mut climb, x)).collect()
    }

    fn search_part<I>(
        &self,
        n: usize,
        others: &[Option<Choice>],
        start: &Choice,
        items: &[I],
        hold_run: bool,
        each: &impl Fn(&mut Climb, &I) -> Found,
    ) -> Vec<Found> {
        let mut cache = SessionCache::new(self);
        self.search_with_cache(&mut cache, n, others, start, items, hold_run, each)
    }

    #[cfg(target_arch = "wasm32")]
    fn search_parts<I>(
        &self,
        n: usize,
        others: &[Option<Choice>],
        start: &Choice,
        items: &[I],
        hold_run: bool,
        each: &impl Fn(&mut Climb, &I) -> Found,
    ) -> Vec<Found> {
        self.search_part(n, others, start, items, hold_run, each)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn search_parts<I: Sync>(
        &self,
        n: usize,
        others: &[Option<Choice>],
        start: &Choice,
        items: &[I],
        hold_run: bool,
        each: &(impl Fn(&mut Climb, &I) -> Found + Sync),
    ) -> Vec<Found> {
        let cores = std::thread::available_parallelism().map_or(1, |x| x.get());
        let count = cores.min(items.len().div_ceil(4)).max(1);
        std::thread::scope(|s| {
            let threads = items
                .chunks(items.len().div_ceil(count).max(1))
                .map(|part| s.spawn(move || self.search_part(n, others, start, part, hold_run, each)))
                .collect::<Vec<_>>();
            threads.into_iter().flat_map(|t| t.join().unwrap()).collect()
        })
    }
}

fn best_found(list: &[Found]) -> Found {
    let mut best = &list[0];
    for x in list {
        if x.total > best.total {
            best = x;
        }
    }
    Found { tried: list.iter().map(|x| x.tried).sum(), ..best.clone() }
}
