use crate::*;

#[derive(Clone)]
pub struct Measured {
    pub at: Vec<[f64; 23]>,
    pub covered: Option<usize>,
    pub replayed: Vec<usize>,
    pub stacks: Option<Vec<Option<Vec<f64>>>>,
}

#[derive(Clone, Default)]
pub struct WornMeasure {
    pub engine: Option<Measured>,
    pub four: Option<Measured>,
    pub unread: Vec<Note>,
}

pub fn js_places(x: f64, scale: f64) -> f64 {
    js_round(x * scale) / scale
}
fn add_new(list: &mut Vec<f64>, x: f64) {
    if !list.contains(&x) {
        list.push(x);
    }
}
pub fn stacked_sums(amounts: &[(f64, f64)], most: usize) -> Vec<f64> {
    let mut sums: Vec<f64> = vec![0.0];
    for &a in amounts {
        let mut next: Vec<f64> = Vec::new();
        for &s in &sums {
            let mut k: f64 = 0.0;
            while k <= a.1 {
                add_new(&mut next, js_places(s + k * a.0, 1000000.0));
                k += 1.0;
            }
        }
        next.truncate(most);
        sums = next;
    }
    sums
}
fn anomaly_group(b: usize) -> usize {
    if b == DISORDER_DMG { ANOM_DMG } else { b }
}
#[derive(Clone)]
pub struct ItemLines {
    pub at: Vec<(usize, f64, f64)>,
    pub sums: Map<usize, Vec<f64>>,
}

impl ItemLines {
    pub fn of(lines: &[Line], advanced: &Option<Bonus>) -> ItemLines {
        let mut out: Vec<(usize, f64, f64)> = Vec::new();
        for l in lines {
            let Some(b) = l.bucket else {
                continue;
            };
            if l.value != 0.0 {
                out.push((anomaly_group(b), abs(l.value), if l.per_stack && l.at_stacks.is_none() { l.max_stacks.unwrap_or(1.0).max(1.0) } else { 1.0 }));
            }
        }
        if let Some(a) = advanced
            && let Some(b) = bucket_of_stat(&a.stat)
        {
            out.push((anomaly_group(b), abs(a.value), 1.0));
        }
        ItemLines { at: out, sums: Map::default() }
    }

    pub fn fits(&mut self, bucket: usize, v: f64) -> bool {
        let g = anomaly_group(bucket);
        if !self.sums.contains_key(&g) {
            self.sums.insert(g, stacked_sums(&self.at.iter().copied().filter(|&l| l.0 == g).map(|l| (l.1, l.2)).collect::<Vec<_>>(), 256));
        }
        let Some(sums) = self.sums.get(&g) else {
            return false;
        };
        let want = abs(v);
        sums.iter().any(|&s| s > 0.0 && abs(want - s) <= 0.001 * s.max(1.0))
    }
}

#[derive(Clone)]
pub struct ItemMeasure {
    pub at: Vec<[f64; 23]>,
    pub any: bool,
    pub taken: Vec<usize>,
    pub refused: Vec<usize>,
}

impl ItemMeasure {
    pub fn zero(n: usize) -> ItemMeasure {
        ItemMeasure { at: vec![[0.0; 23]; n], taken: vec![0; n], refused: vec![0; n], any: false }
    }

    pub fn finish(self) -> Option<Measured> {
        if !self.any {
            return None;
        }
        let mut covered = 0;
        let mut left: Vec<usize> = Vec::new();
        let mut some = false;
        for i in 0..self.at.len() {
            covered |= self.taken[i] | self.refused[i];
            let r = self.refused[i] & !self.taken[i];
            some = some || r != 0;
            left.push(r);
        }
        Some(Measured { at: self.at, covered: Some(covered), replayed: if some { left } else { Vec::new() }, stacks: None })
    }
}

impl Registry {
    fn kit_logs(&self, name: &str, only: Option<usize>) -> bool {
        for &id in &self.kit_ids {
            if let Some(k) = only
                && k != id
            {
                continue;
            }
            if let Some(k) = self.kits.get(&id)
                && k.effects.iter().any(|e| e.names_log(name))
            {
                return true;
            }
        }
        false
    }
}

#[derive(Clone)]
pub struct NameOwner {
    pub piece: Piece,
    pub item: usize,
    pub entry: LogName,
}

impl Registry {
    fn log_names_of(&self, b: &Build) -> Map<String, Vec<NameOwner>> {
        let mut out = Map::<String, Vec<NameOwner>>::default();
        let mut all: Vec<NameOwner> = Vec::new();
        if let Some(e) = self.engines.get(&b.engine) {
            for n in &e.marks.log_names {
                all.push(NameOwner { piece: Piece::Engine, item: b.engine, entry: n.clone() });
            }
        }
        if let Some(d) = self.discs.get(&b.four) {
            for n in &d.marks.log_names {
                if n.piece == 4 {
                    all.push(NameOwner { piece: Piece::Four, item: b.four, entry: n.clone() });
                }
            }
        }
        let mut sets: Vec<usize> = vec![b.four];
        if !b.twos.is_empty() && b.twos[0] != b.four {
            sets.push(b.twos[0]);
        }
        for &s in &sets {
            if let Some(d) = self.discs.get(&s) {
                for n in &d.marks.log_names {
                    if n.piece == 2 {
                        all.push(NameOwner { piece: Piece::Two, item: s, entry: n.clone() });
                    }
                }
            }
        }
        for x in &all {
            let mut list = out.get(&x.entry.name).cloned().unwrap_or_default();
            let key = x.entry.name.clone();
            list.push(x.clone());
            out.insert(key.clone(), list);
        }
        out
    }
}

impl Analysis {
    fn name_owner(&self, r: &Registry, names: &Map<String, Vec<NameOwner>>, t: Logged, who: usize) -> (Piece, usize) {
        let none = (Piece::None, 0);
        let n = &self.sources.names[t.name];
        let Some(list) = names.get(&n.bare) else {
            return none;
        };
        if list.len() != 1 {
            return none;
        }
        let x = &list[0];
        if !x.entry.stats.is_empty() && !x.entry.stats.iter().any(|it| it == &self.sources.stats[t.stat].text) {
            return none;
        }
        if let Some(c) = n.caster {
            if !self.cast.same(c, who) {
                return none;
            }
            if x.entry.kits.iter().any(|k| r.names.same(&r.names.canonical(k), &self.cast.names[who])) {
                return none;
            }
            if r.kit_logs(&n.bare, Some(self.cast.ids[who])) {
                return none;
            }
        } else if x.entry.to != "self" || !x.entry.kits.is_empty() || r.kit_logs(&n.bare, None) {
            return none;
        }
        (x.piece, x.item)
    }

    pub fn measure_named(&self, r: &Registry, n: usize) -> WornMeasure {
        let me = &self.actors[n];
        let b = &me.build;
        let mut engine = ItemMeasure::zero(me.hits.len());
        let mut four = ItemMeasure::zero(me.hits.len());
        let mut engine_lines = ItemLines::of(&Vec::new(), &None);
        let mut has_engine = false;
        if let Some(e) = r.engines.get(&b.engine) {
            has_engine = true;
            let level = if b.refine >= 1 && b.refine <= e.refines.len() && !e.refines[b.refine - 1].is_empty() { b.refine - 1 } else { 0 };
            if !e.refines.is_empty() {
                engine_lines = ItemLines::of(&e.refines[level], &e.advanced);
            }
        }
        let mut four_lines = ItemLines::of(&Vec::new(), &None);
        let mut has_four = false;
        if let Some(d) = r.discs.get(&b.four) {
            has_four = true;
            four_lines = ItemLines::of(&d.four, &None);
        }
        let names = r.log_names_of(b);
        let mut owners = Map::<(usize, usize), (Piece, usize)>::default();
        for i in 0..me.hits.len() {
            let row = me.hits[i];
            for (t, own) in self.each_term(row) {
                let Some((bucket, v)) = self.term_bucket(t, own, row) else {
                    continue;
                };
                if abs(v) <= 0.000000000001 {
                    continue;
                }
                let name = &self.sources.names[t.name];
                let named = name.piece != Piece::None;
                let (piece, item) = if named {
                    (name.piece, name.item)
                } else {
                    let key = (t.name, t.stat);
                    if let Some(x) = owners.get(&key).copied() {
                        x
                    } else {
                        let x = self.name_owner(r, &names, t, me.who);
                        owners.insert(key, x);
                        x
                    }
                };
                if let Some(c) = name.caster
                    && !self.cast.same(c, me.who)
                {
                    continue;
                }
                let bit: usize = 1 << bucket;
                if piece == Piece::Engine && item == b.engine {
                    if named && has_engine && !engine_lines.fits(bucket, v) {
                        engine.refused[i] |= bit;
                        continue;
                    }
                    engine.taken[i] |= bit;
                    engine.at[i][bucket] += v;
                    engine.any = true;
                } else if piece == Piece::Four && item == b.four {
                    if named && has_four && !four_lines.fits(bucket, v) {
                        four.refused[i] |= bit;
                        continue;
                    }
                    four.taken[i] |= bit;
                    four.at[i][bucket] += v;
                    four.any = true;
                }
            }
        }
        WornMeasure { engine: engine.finish(), four: four.finish(), ..Default::default() }
    }
}

pub fn code_in(text: &str, code: &str) -> bool {
    let mut from = 0;
    while from + code.len() <= text.len() {
        let at = find_from(text, code, from).unwrap_or(text.len());
        if at == text.len() {
            return false;
        }
        let end = at + code.len();
        if (at == 0 || !text.as_bytes()[at - 1].is_ascii_digit()) && (end == text.len() || !text.as_bytes()[end].is_ascii_digit()) {
            return true;
        }
        from = at + 1;
    }
    false
}
fn has_ability_code(text: &str) -> bool {
    for w in ["Suit_Ability_", "Weapon_Ability_"] {
        let mut from = 0;
        while from < text.len() {
            let at = find_from(text, w, from).unwrap_or(text.len());
            if at == text.len() {
                break;
            }
            let end = at + w.len();
            if end < text.len() && text.as_bytes()[end].is_ascii_digit() {
                return true;
            }
            from = end;
        }
    }
    false
}
fn modifier_bucket(stat: &str) -> Option<usize> {
    let s = if stat.ends_with("@hit") { stat[0..stat.len() - 4].to_string() } else { stat.to_string() };
    if s == "DamageTakeRatio" { Some(DMG_BONUS) } else { stat_bucket(&s) }
}
pub fn takes_bucket(line: usize, stat: &str) -> bool {
    let Some(b) = modifier_bucket(stat) else {
        return false;
    };
    line == b || (line == DISORDER_DMG && b == ANOM_DMG)
}
fn writer_lock(stat: &str) -> Attr {
    stat_lock(if stat.ends_with("@hit") { &stat[0..stat.len() - 4] } else { stat })
}
fn same_reach_element(a: &Line, b: &Line) -> bool {
    let x: Vec<Attr> = if let Some(r) = &a.reach { r.elements.clone() } else { Vec::new() };
    let y: Vec<Attr> = if let Some(r) = &b.reach { r.elements.clone() } else { Vec::new() };
    let wx = if let Some(r) = &a.reach { r.wearer_element } else { false };
    let wy = if let Some(r) = &b.reach { r.wearer_element } else { false };
    let lx = if let Some(r) = &a.reach { r.element_listed } else { false };
    let ly = if let Some(r) = &b.reach { r.element_listed } else { false };
    x == y && wx == wy && lx == ly
}
impl Analysis {
    pub fn is_caster(&self, caster: Option<usize>, who: usize) -> bool {
        if let Some(c) = caster { self.cast.same(c, who) } else { false }
    }

    pub fn span_stacks(
        &self,
        e: &Effect,
        marks: &Marks,
        code: &str,
        hits: &[usize],
        who: usize,
        others: &Set<String>,
        taken_as: &[String],
    ) -> Option<Vec<Option<Vec<f64>>>> {
        let Some(spans) = &self.team.events.spans else {
            return None;
        };
        if marks.modifiers.is_empty() && !e.lines.iter().any(|l| !l.modifiers.is_empty()) {
            return None;
        }
        let mut own = Set::<String>::default();
        for m in &marks.modifiers {
            let _ = own.insert(m.0.clone());
        }
        for l in &e.lines {
            for m in &l.modifiers {
                let _ = own.insert(m.clone());
            }
        }
        let mut of_item: Vec<bool> = Vec::new();
        let mut of_wearer: Vec<bool> = Vec::new();
        for n in &self.team.events.buffs {
            let bare = n.prefix.is_empty()
                && !has_ability_code(&n.modifier)
                && own.contains(&n.modifier)
                && !others.contains(&n.modifier)
                && self.is_caster(n.caster, who);
            of_item.push(if !n.prefix.is_empty() { n.prefix == code } else { code_in(&n.modifier, code) || bare });
            of_wearer.push(of_item[of_item.len() - 1] || (n.prefix.is_empty() && taken_as.contains(&n.modifier)));
        }
        if !spans.iter().any(|s| {
            (of_item[s.n] || (of_wearer[s.n] && self.cast.same(s.holder, who)))
                && (self.team.events.buffs[s.n].caster.is_none() || self.is_caster(self.team.events.buffs[s.n].caster, who))
        }) {
            return None;
        }
        let mut out: Vec<Option<Vec<f64>>> = Vec::new();
        let mut most = 0;
        for l in &e.lines {
            most = most.max(l.n + 1);
        }
        for _ in 0..most {
            out.push(None);
        }
        for l in &e.lines {
            let Some(bucket) = l.bucket else {
                continue;
            };
            if !l.is_windowed() {
                continue;
            }
            if l.scope == Scope::Enemy {
                out[l.n] = Some(vec![0.0; hits.len()]);
                continue;
            }
            let mut el: Vec<Attr> = Vec::new();
            if let Some(r) = &l.reach
                && !r.elements.is_empty()
            {
                el = if bucket == DMG_BONUS { r.elements.iter().copied().map(|x| x.for_damage()).collect::<Vec<_>>() } else { r.elements.clone() };
            }
            let mut cands: Vec<String> = Vec::new();
            if !l.modifiers.is_empty() {
                cands = l.modifiers.clone();
            } else {
                if !el.is_empty() {
                    cands = marks
                        .modifiers
                        .iter()
                        .filter(|&m| {
                            m.1.iter().any(|s| takes_bucket(bucket, s) && writer_lock(s) != Attr::Unset && el.iter().any(|&x| x.reaches(writer_lock(s))))
                        })
                        .map(|m| m.0.clone())
                        .collect::<Vec<_>>();
                }
                if cands.is_empty() {
                    cands = marks
                        .modifiers
                        .iter()
                        .filter(|&m| m.1.iter().any(|s| takes_bucket(bucket, s) && writer_lock(s) == Attr::Unset))
                        .map(|m| m.0.clone())
                        .collect::<Vec<_>>();
                }
            }
            if cands.is_empty() {
                return None;
            }
            if l.modifiers.is_empty() && cands.len() > 1 {
                for x in &e.lines {
                    let Some(xb) = x.bucket else {
                        continue;
                    };
                    if x.n != l.n && anomaly_group(xb) == anomaly_group(bucket) && same_reach_element(x, l) {
                        return None;
                    }
                }
            }
            let enemy = l.modifier_on_target;
            let rows = spans
                .iter()
                .filter(|&s| {
                    (if enemy { of_item[s.n] } else { of_wearer[s.n] })
                        && cands.iter().any(|it| it == &self.team.events.buffs[s.n].modifier)
                        && (if enemy {
                            !self.actors.iter().any(|m| self.cast.same(s.holder, m.who)) && !self.cast.same(s.holder, who)
                        } else {
                            (self.team.events.buffs[s.n].caster.is_none() || self.is_caster(self.team.events.buffs[s.n].caster, who))
                                && self.cast.same(s.holder, who)
                        })
                })
                .cloned()
                .collect::<Vec<_>>();
            let plain_rows = rows.iter().filter(|&s| s.stat.is_empty()).cloned().collect::<Vec<_>>();
            let used = if plain_rows.is_empty() {
                rows.iter().filter(|&s| !s.stat.is_empty() && takes_bucket(bucket, &s.stat)).cloned().collect::<Vec<_>>()
            } else {
                plain_rows
            };
            let anomaly_only = anomaly_group(bucket) == ANOM_DMG;
            let mut hit_stats: Vec<String> = Vec::new();
            for m in &marks.modifiers {
                if !cands.iter().any(|it| it == &m.0) {
                    continue;
                }
                for s in &m.1 {
                    if takes_bucket(bucket, s) {
                        hit_stats.push(s.clone());
                    }
                }
            }
            let direct_only = !anomaly_only && (enemy || (!hit_stats.is_empty() && !hit_stats.iter().any(|s| !s.ends_with("@hit"))));
            let strict = enemy || !l.trigger_hit_benefits;
            let mut counts: Vec<f64> = Vec::new();
            for &i in hits {
                let h = &self.report.rows[i];
                if (anomaly_only && !h.is_anomaly) || (direct_only && h.is_anomaly) {
                    counts.push(0.0);
                    continue;
                }
                let t = h.ms();
                let foe: Option<usize> = if enemy && !h.target.is_empty() { self.cast.known(&h.target) } else { None };
                let mut k: f64 = 0.0;
                for s in &used {
                    let on = if strict { s.start < t - 0.000001 } else { s.start <= t + 0.000001 };
                    if on && t < s.end - 0.000001 && (foe.is_none() || self.cast.same(s.holder, foe.unwrap_or(0))) {
                        k += 1.0;
                    }
                }
                counts.push(k);
            }
            let mut shared = false;
            for x in &e.lines {
                let Some(xb) = x.bucket else {
                    continue;
                };
                if x.n == l.n || !x.per_stack || !x.is_windowed() {
                    continue;
                }
                shared = shared || marks.modifiers.iter().any(|m| cands.iter().any(|it| it == &m.0) && m.1.iter().any(|s| takes_bucket(xb, s)));
            }
            if !l.per_stack && !shared {
                out[l.n] = Some(counts.iter().copied().map(|k| if k > 0.0 { l.at_stacks.unwrap_or(1.0) } else { 0.0 }).collect::<Vec<_>>());
                continue;
            }
            if l.per_stack && l.max_stacks.unwrap_or(1.0) > 1.0 {
                let per_unit = if let Some(t) = &l.trigger { t.stack_per_unit } else { false };
                if per_unit || !counts.iter().any(|&k| k >= 2.0) {
                    return None;
                }
            }
            out[l.n] = Some(counts);
        }
        Some(out)
    }

    pub fn measured_by(&self, n: usize, e: &Effect, stacks: &[Option<Vec<f64>>]) -> Option<Measured> {
        let me = &self.actors[n];
        let b = self.line_buckets(
            &Target { hits: &me.hits, attr: me.element },
            e,
            &Wear { wearer: Wearer { who: me.who, attr: me.element }, class: me.class, stacks: Some(stacks.to_vec()), squad: false, stats: None, shift: None },
        );
        if !b.at.iter().any(|x| x.iter().any(|&v| abs(v) > 0.000000000001)) {
            return None;
        }
        Some(Measured { at: b.at, stacks: Some(stacks.to_vec()), covered: None, replayed: Vec::new() })
    }

    fn measure_spans(&self, r: &Registry, n: usize, w: &Worn) -> WornMeasure {
        let mut out = WornMeasure::default();
        let me = &self.actors[n];
        let mut g_marks: Vec<(Piece, usize, Marks)> = Vec::new();
        if let Some(g) = r.engines.get(&w.engine_id) {
            g_marks.push((Piece::Engine, w.engine_id, g.marks.clone()));
        }
        if let Some(g) = r.discs.get(&w.four_id) {
            g_marks.push((Piece::Four, w.four_id, g.marks.clone()));
        }
        if let Some(g) = r.discs.get(&w.twos[0]) {
            g_marks.push((Piece::Two, w.twos[0], g.marks.clone()));
        }
        for g in &g_marks {
            if g.0 == Piece::Two {
                continue;
            }
            let effect = if g.0 == Piece::Engine { w.engine.clone() } else { w.four.clone() };
            let Some(e) = &effect else {
                continue;
            };
            let mut others = Set::<String>::default();
            for o in &g_marks {
                if o.1 == g.1 && (o.0 == Piece::Engine) == (g.0 == Piece::Engine) {
                    continue;
                }
                for m in &o.2.modifiers {
                    let _ = others.insert(m.0.clone());
                }
            }
            let code = if g.0 == Piece::Engine { format!("{}", g.1) } else { format!("504{}", g.1) };
            let Some(stacks) = self.span_stacks(e, &g.2, &code, &me.hits, me.who, &others, &Vec::new()) else {
                continue;
            };
            let m = self.measured_by(n, e, &stacks);
            if g.0 == Piece::Engine {
                out.engine = m;
            } else {
                out.four = m;
            }
        }
        out
    }

    pub fn stale_names(&self) -> bool {
        let mut n = 0;
        for i in 0..self.report.rows.len() {
            if !self.report.rows[i].ours {
                continue;
            }
            if self.sources.lists[self.sources.own[i]].iter().any(|t| t.value != 0.0 && self.sources.names[t.name].bare.ends_with("CDModifier")) {
                n += 1;
            }
            if n >= 5 {
                return true;
            }
        }
        false
    }

    pub fn measure_worn(&self, r: &Registry, n: usize, w: &Worn, stale: bool) -> WornMeasure {
        let mut m = self.measure_named(r, n);
        let spans = if let Some(s) = &self.team.events.spans { !s.is_empty() } else { false };
        let old = spans && stale;
        if !old && ((m.engine.is_some() && m.four.is_some()) || self.sources.any) {
            return m;
        }
        let s = if spans { self.measure_spans(r, n, w) } else { self.measure_steps(r, n, w) };
        if old {
            if s.engine.is_some() {
                m.engine = s.engine.clone();
            }
            if s.four.is_some() {
                m.four = s.four.clone();
            }
        } else {
            if m.engine.is_none() {
                m.engine = s.engine.clone();
            }
            if m.four.is_none() {
                m.four = s.four.clone();
            }
        }
        m.unread = s.unread.clone();
        m
    }
}
