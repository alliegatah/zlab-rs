#[cfg(feature = "standalone")]
use crate::vector::lane;
use crate::*;

#[derive(Clone)]
pub struct Assumed {
    pub line: String,
    pub kind: String,
    pub assumed: String,
    pub why: String,
    pub text: String,
    pub source: String,
}

#[derive(Clone)]
pub struct FlatMate {
    pub mate: usize,
    pub sheer: bool,
    pub flat: f64,
}

#[derive(Clone)]
pub struct Prep {
    pub build: Build,
    pub worn: Worn,
    pub moved: Seat,
    pub notes: Vec<Note>,
    pub assumptions: Vec<Assumed>,
    pub team_notes: Vec<Note>,
}

pub fn live_delta(shift: f64, shown: f64, pct: f64, flat: f64, combat: f64) -> f64 {
    shift * (1.0 + combat + pct) + shown * pct + flat
}
pub fn screen_delta(now: [f64; 3], worn: [f64; 3]) -> [f64; 3] {
    [now[0] - worn[0], now[1] - worn[1], now[2] - worn[2]]
}
pub fn note(source: &str, why: &str) -> Note {
    Note { source: source.to_string(), why: why.to_string(), text: String::new(), line: String::new() }
}
impl Analysis {
    pub fn shift_at(&self, n: usize, d: impl Fn(usize) -> f64, i: usize, screen: [f64; 3], eq: [f64; 3], stat: Live) -> f64 {
        let c = &self.combat[self.actors[n].hits[i]];
        let live = |k: usize| live_delta(screen[k], eq[k], d(k * 2), d(k * 2 + 1), c[k]);
        match stat {
            Live::CritRate => d(CRIT_RATE) * 100.0,
            Live::CritDmg => d(CRIT_DMG) * 100.0,
            Live::PenRatio => d(PEN_RATIO) * 100.0,
            Live::Ap => d(AP),
            Live::Atk => live(0),
            Live::Def => live(2),
            Live::Sheer => d(FLAT_SHEER) + (if self.actors[n].class == Class::Rupture { 0.3 * live(0) + 0.1 * live(1) } else { 0.0 }),
            Live::Am | Live::Impact | Live::HpLeft => 0.0,
        }
    }

    pub fn shift_of(&self, n: usize, d: &Columns, screen: [f64; 3], eq_screen: [f64; 3]) -> Shift {
        let mut out = Shift { at: vec![[0.0; 10]; d.n] };
        for i in 0..d.n {
            for s in LIVES {
                out.at[i][s.at()] = self.shift_at(n, |k| d.get(i, k), i, screen, eq_screen, s);
            }
        }
        out
    }
}

impl Effect {
    pub fn is_stat_gated(&self) -> bool {
        self.lines.iter().any(|l| l.is_stat_gated())
    }
}

impl Lab {
    pub fn apply_columns(&self, n: usize, c: &Worn, choice: &Choice, eq: &mut Buckets, cb: &mut Buckets, kept: [bool; 2], only: Option<bool>) {
        let b = &self.base[n];
        let me = &self.a.actors[n];
        let mut handled: Vec<(String, String)> = Vec::new();
        for r in &b.reads {
            let Some(bucket) = r.line.bucket else {
                continue;
            };
            if only.is_some_and(|x| x != r.engine) || if r.engine { b.measured.engine.is_some() } else { b.measured.four.is_some() } {
                continue;
            }
            let same = if r.engine { !choice.replay_engine && c.engine_id == b.worn.engine_id } else { !choice.replay_four && c.four_id == b.worn.four_id };
            let mut value: Option<f64> = None;
            let effect = if r.engine { &c.engine } else { &c.four };
            if same
                && !kept[if r.engine { 0 } else { 1 }]
                && let Some(e) = effect
                && r.line.n < e.lines.len()
            {
                value = Some(e.lines[r.line.n].value);
            }
            let mut rep: Option<Buckets> = None;
            if r.from_hp {
                let e = Effect { name: r.item.clone(), key: String::new(), lines: vec![r.line.clone()] };
                rep = Some(self.a.line_buckets(
                    &Target { hits: &me.hits, attr: me.element },
                    &e,
                    &Wear { wearer: Wearer { who: me.who, attr: me.element }, class: me.class, squad: false, stats: None, shift: None, stacks: None },
                ));
            }
            if !r.from_hp || !r.n.iter().any(|&x| x.is_none()) {
                handled.push((r.item.clone(), r.line.stat.clone()));
            }
            for i in 0..r.n.len() {
                let Some(k) = r.n[i] else {
                    continue;
                };
                let mut replayed: f64 = 0.0;
                if let Some(x) = &rep
                    && r.line.value != 0.0
                {
                    replayed = x.at[i][bucket] / r.line.value;
                }
                eq.at[i][bucket] += (k - replayed) * r.line.value;
                if let Some(v) = value {
                    cb.at[i][bucket] += (k - replayed) * v;
                }
            }
            if r.ambiguous > 0 {
                eq.unread.push(Note {
                    source: "W-Engine".to_string(),
                    text: r.item.clone(),
                    line: r.line.stat.clone(),
                    why: format!(
                        "{} hits: its step in {} is ambiguous there (another buff could make the same value), so it is not read on them",
                        r.ambiguous, r.line.column_step
                    ),
                });
            }
        }
        if handled.is_empty() {
            return;
        }
        eq.unread.retain(|u| u.why.contains("ambiguous") || !handled.iter().any(|h| h.0 == u.text && h.1 == u.line));
        cb.unread.retain(|u| u.why.contains("ambiguous") || !handled.iter().any(|h| h.0 == u.text && h.1 == u.line));
    }
}

#[cfg(feature = "standalone")]
pub fn assumptions_of(c: &Worn, worn: &Worn) -> Vec<Assumed> {
    let mut out: Vec<Assumed> = Vec::new();
    for own in [false, true] {
        let source = if own { "worn" } else { "candidate" };
        let w = if own { worn } else { c };
        for x in [(w.engine.clone(), format!("R{}", w.refine)), (w.four.clone(), "4pc".to_string())] {
            let (effect, piece) = &x;
            let Some(e) = effect else {
                continue;
            };
            for l in &e.lines {
                let Some(a) = &l.assumption else {
                    continue;
                };
                let line = format!("{} {piece}: {}", e.name, if a.label.is_empty() { l.stat.as_str() } else { a.label.as_str() });
                let k = out.iter().position(|y| y.line == line).unwrap_or(out.len());
                if k < out.len() {
                    if out[k].source != source {
                        out[k].source = "worn and candidate".to_string();
                    }
                    continue;
                }
                out.push(Assumed {
                    line: line.clone(),
                    kind: a.kind.clone(),
                    assumed: a.value.clone(),
                    why: a.why.clone(),
                    text: a.text.clone(),
                    source: source.to_string(),
                });
            }
        }
    }
    out
}
#[derive(Clone)]
pub struct FlatSplit {
    pub base: f64,
    pub atk: f64,
    pub flat: f64,
    pub from_modifiers: bool,
}

impl Hit {
    pub fn split_flat(&self, expected: f64) -> Option<FlatSplit> {
        let share = self.disorder_ratio.unwrap_or(1.0);
        let base = self.base_damage.unwrap_or(0.0);
        if self.base_damage.is_none() {
            let mut term: f64 = 0.0;
            for part in self.other_modifiers.split(";") {
                let at = part.find("=").unwrap_or(part.len());
                if at == part.len() {
                    continue;
                }
                let key = part[0..at].trim().to_lowercase();
                if key == "addedattackdelta" || key == "actor_addedattackdelta" {
                    term += parse_number(part[at + 1..part.len()].trim()).unwrap_or(0.0);
                }
            }
            if term > 0.0
                && let Some(a) = self.atk
                && let Some(m) = self.damage_mv_pct
            {
                let part = a * (m / 100.0) * share;
                if part >= 0.0 {
                    return Some(FlatSplit { base: part + term, atk: part, flat: term, from_modifiers: true });
                }
            }
            return None;
        }
        if base <= 0.0 {
            return None;
        }
        let mut part = base - expected;
        if let Some(a) = self.atk
            && let Some(m) = self.damage_mv_pct
        {
            part = a * (m / 100.0) * share;
        }
        let flat = base - part;
        if flat <= base * 0.001 || part < 0.0 {
            return None;
        }
        Some(FlatSplit { base, atk: part, flat, from_modifiers: false })
    }
}

pub fn is_snapshot(k: usize) -> bool {
    k <= CRIT_RATE || k == CRIT_DMG || k == PEN_RATIO || k == FLAT_PEN || k == AP || k == DMG_BONUS
}
pub fn live_direct(rows: &[Hit], hits: &[usize]) -> Vec<Option<usize>> {
    let mut out: Vec<Option<usize>> = Vec::new();
    let mut last: Option<usize> = None;
    for k in 0..hits.len() {
        if !rows[hits[k]].is_anomaly {
            last = Some(k);
        }
        out.push(last);
    }
    let mut k = hits.len();
    let mut next: Option<usize> = None;
    while k > 0 {
        k -= 1;
        if !rows[hits[k]].is_anomaly {
            next = Some(k);
        }
        if out[k].is_none() {
            out[k] = next;
        }
    }
    out
}
#[cfg(feature = "standalone")]
impl Lab {
    fn potential_notes(&self, n: usize, choice: &Choice) -> Vec<Note> {
        let me = &self.a.actors[n];
        let was = me.played_potential(&self.r);
        let now = choice.priced_potential().unwrap_or(was);
        if now == was {
            return Vec::new();
        }
        let old = self.a.kit_effects(&self.r, n, me.build.mindscape, true, was);
        let new = self.a.kit_effects(&self.r, n, me.build.mindscape, true, now);
        let mut moved = old.iter().filter(|&e| !new.iter().any(|x| x.id == e.id)).cloned().collect::<Vec<_>>();
        for x in &new {
            if !old.iter().any(|e| e.id == x.id) {
                moved.push(x.clone());
            }
        }
        moved
            .iter()
            .map(|e| Note {
                source: format!("{}: {}", self.a.cast.names[me.who], e.label),
                why: format!(
                    "Potential P{was} -> P{now}: {}, held as played (not priced)",
                    match e.timeline.as_str() {
                        "daze" => "Daze",
                        "buildup" => "Anomaly buildup",
                        "energy" => "Energy",
                        _ => "timeline",
                    }
                ),
                text: String::new(),
                line: String::new(),
            })
            .collect::<Vec<_>>()
    }

    pub fn prepare(&self, n: usize, choice: &Choice, ext: &Buckets) -> Prep {
        let level = self.level(n, choice);
        let kit = &level.kit;
        let me = &self.a.actors[n];
        let b = &self.base[n];
        let hits = me.hits.as_slice();
        let name = self.a.cast.names[me.who].as_str();
        let built = me.build.with(choice);
        let c = self.candidate(&built, me.class);
        let mut patch_notes = Vec::new();
        let (same_engine, m_engine, own_engine) = self.resolve_measured(n, &c, choice, true, &mut patch_notes);
        let (same_four, m_four, own_four) = self.resolve_measured(n, &c, choice, false, &mut patch_notes);
        let patch_kit = self.patch_kit(n, level.to, &mut patch_notes);
        let mut eq = b.eq.clone();
        let screen = screen_delta(c.screen, b.worn.screen);
        let mut cb = self.a.worn_buckets(n, &c, &m_engine, &m_four, true, &None, &own_engine, &own_four);
        let mut gated = c.two_effects.iter().any(|e| e.is_stat_gated());
        if let Some(e) = &c.engine
            && m_engine.is_none()
        {
            gated = gated || e.is_stat_gated();
        }
        if let Some(e) = &c.four
            && m_four.is_none()
        {
            gated = gated || e.is_stat_gated();
        }
        if gated && !choice.is_empty() {
            let mut d = Columns::zero(hits.len());
            d.add_rows(&cb.at, 1.0);
            d.add_rows(&eq.at, -1.0);
            d.add_rows(&ext.at, 1.0);
            let shift = self.a.shift_of(n, &d, screen, b.worn.screen);
            cb = self.a.worn_buckets(n, &c, &m_engine, &m_four, true, &Some(shift), &own_engine, &own_four);
        }
        self.apply_columns(n, &c, choice, &mut eq, &mut cb, [m_engine.is_some(), m_four.is_some()], None);
        let mut notes = cb.unread.to_vec();
        for u in self.potential_notes(n, choice) {
            notes.push(u.clone());
        }
        for k in 0..kit.pairs.len() {
            let e = &kit.pairs[k].e;
            let source = format!("{name}: {}", e.label);
            if kit.spans[k].is_some() {
                notes.push(note(&source, "estimated: read from the buff stretches (this log names no buff sources), at the formula amount"));
            } else if kit.assumed[k] {
                notes.push(note(&source, "estimated: assumed up on every hit (this log names no buff sources and has no buff stretches)"));
            } else if let Some(u) = &level.plan.ups[k] {
                if !u.unread.is_empty() {
                    notes.push(note(&source, &u.unread));
                } else if let Some(x) = &u.estimate
                    && u.on.contains(&true)
                {
                    notes.push(note(
                        &source,
                        &(if x.is_empty() {
                            "priced on a window read approximately from the log (an estimate)".to_string()
                        } else {
                            format!("{x} (an estimate)")
                        }),
                    ));
                }
            } else if !kit.seen[k] && (e.named_only || !e.always) {
                notes.push(note(&source, if kit.pairs[k].old.is_some() { "not named in this log" } else { "not in the run (Mindscape), window unknown" }));
            }
        }
        for u in &patch_notes {
            notes.push(u.clone());
        }
        for u in &eq.unread {
            if (u.source == "W-Engine" && !same_engine) || (u.source == "4pc" && !same_four) {
                notes.push(Note {
                    source: format!("worn {}", u.source),
                    text: u.text.clone(),
                    line: u.line.clone(),
                    why: format!("left in the logged damage: {}", u.why),
                });
            }
        }
        let times = Some(b.times.clone());
        for p in &kit.pairs {
            if !p.e.assumes.is_empty() && p.e.always && hits.iter().any(|&i| self.a.kit_hit(&p.e.hits, i, &times)) {
                notes.push(note(&format!("{name}: {}", p.e.label), &format!("assumed {}", p.e.assumes)));
            }
        }
        if let Some(p) = &kit.refringe {
            let read = if let Some(x) = &self.a.team.refringes { x.from_factors } else { false };
            if !read {
                notes.push(note(&format!("{name}: {}", p.e.label), if self.a.team.refringes.is_some() {
"this log's unnamed_bonus_multiplier is 1 on every Anomaly row though her Voidflares show Refringes, so the Refringed Anomalies are not readable: not priced"
} else {
"this log has no unnamed_bonus_multiplier, so the Refringed Anomalies are not readable: not priced"
}));
            }
        }
        for &(k, assumed) in &level.plan.init_assumed {
            notes.push(note(
                &format!("{name}: {}", kit.pairs[k].e.label),
                &format!("assumed on all {assumed} of its hits (this log has no starting stats to check their ATK against)"),
            ));
        }
        let io = self.r.inputs(&me.build, &b.worn, &b.played, &Some((built.clone(), c.clone())));
        let resources = self.r.resources(&me.build).zip(self.r.resources(&built));
        let mut d = Columns::zero(hits.len());
        d.add_rows(&cb.at, 1.0);
        d.add_rows(&eq.at, -1.0);
        d.add_rows(&ext.at, 1.0);
        d.add_sparse(&level.at);
        if let Some(x) = &patch_kit {
            d.add_rows(x, 1.0);
        }
        let mut moved = Seat {
            n,
            d,
            ratios: lane(hits.len(), 1.0),
            flats: Vec::new(),
            screen,
            eq_screen: b.worn.screen,
            crit_overflow: choice.crit_overflow.max(0.0),
            level: level.clone(),
            windows: Vec::new(),
            worth: Vec::new(),
        };
        self.settle(n, &mut moved, &self.self_inputs(n, &io, resources), Some(&mut notes));
        if level.plan.hp_estimated {
            let labels = kit.pairs.iter().filter(|&p| p.e.input == KitInput::Hp).map(|p| p.e.label.clone()).collect::<Vec<_>>().join(", ");
            notes.push(note(&format!("{name}: {labels}"), "estimated: this log has no hp column, so her battle-start HP stands in for the live HP"));
        }
        Prep { assumptions: assumptions_of(&c, &b.worn), build: built, worn: c, moved, notes, team_notes: Vec::new() }
    }

    pub fn candidate(&self, b: &Build, class: Class) -> Worn {
        if let Some(r) = &self.cand { Worn::of(b, r, class) } else { Worn::of(b, &self.r, class) }
    }

    pub fn candidate_sources(&self, b: &Build, class: Class) -> Vec<SquadSource> {
        if let Some(r) = &self.cand { r.squad_sources(b, class) } else { self.r.squad_sources(b, class) }
    }
}

pub fn remap(stacks: &Option<Vec<Option<Vec<f64>>>>, from: &Option<Effect>, to: &Option<Effect>, same: bool) -> Option<Vec<Option<Vec<f64>>>> {
    if !same {
        return None;
    }
    let Some(x) = from else {
        return None;
    };
    let Some(y) = to else {
        return None;
    };
    if x.lines.len() == y.lines.len() { stacks.clone() } else { None }
}
impl Lab {
    pub fn resolve_measured(
        &self,
        n: usize,
        c: &Worn,
        choice: &Choice,
        is_engine: bool,
        notes: &mut Vec<Note>,
    ) -> (bool, Option<Measured>, Option<Vec<Option<Vec<f64>>>>) {
        let b = &self.base[n];
        let (same, held, own, from, effect, same_id) = if is_engine {
            (
                c.engine_id == b.worn.engine_id && c.refine == b.worn.refine && !choice.replay_engine,
                &b.measured.engine,
                &b.own_engine,
                &b.worn.engine,
                &c.engine,
                c.engine_id == b.worn.engine_id,
            )
        } else {
            (c.four_id == b.worn.four_id && !choice.replay_four, &b.measured.four, &b.own_four, &b.worn.four, &c.four, c.four_id == b.worn.four_id)
        };
        let measured = held.as_ref().filter(|_| same).map(|m| self.patch_measured(n, c, is_engine, m, notes).unwrap_or_else(|| m.clone()));
        (same, measured, remap(own, from, effect, same_id))
    }

    pub fn mate_stat(&self, m: usize, sheer: bool, h: &Hit) -> Option<f64> {
        let hits = self.a.actors[m].hits.as_slice();
        let k = self.a.latest_direct(hits, h.time_sec)?;
        if sheer { self.a.report.rows[hits[k]].sheer_force } else { self.a.report.rows[hits[k]].atk }
    }
}
