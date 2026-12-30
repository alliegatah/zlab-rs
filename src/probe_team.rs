use crate::*;

#[derive(Clone, Serialize)]
pub struct Row {
    pub who: String,
    pub kind: String,
    pub n: Vec<Option<f64>>,
}

#[derive(Clone, Serialize)]
pub struct Listed {
    pub name: String,
    pub rows: Vec<Row>,
}

#[derive(Clone)]
pub struct Lister {
    pub cast: Cast,
    pub out: Vec<Listed>,
}

impl Lister {
    pub fn open(&mut self, name: &str) {
        self.out.push(Listed { name: name.to_string(), rows: Vec::new() });
    }

    pub fn row(&mut self, who: Option<usize>, kind: &str, n: &[Option<f64>]) {
        let i = self.out.len() - 1;
        self.out[i].rows.push(Row { who: if let Some(w) = who { self.cast.names[w].clone() } else { String::new() }, kind: kind.to_string(), n: n.to_vec() });
    }
}

pub fn some(x: f64) -> Option<f64> {
    if x.is_finite() { Some(x) } else { None }
}
fn as_num(x: bool) -> Option<f64> {
    Some(if x { 1.0 } else { 0.0 })
}
impl Analysis {
    pub fn probe_team(&self) -> String {
        let mut l = Lister { cast: self.cast.clone(), out: Vec::new() };
        let t = &self.team;
        let e = &t.events;
        l.open("castRows");
        for x in &e.cast_rows {
            l.row(Some(x.who), &x.category, &[some(x.t), x.activated]);
        }
        l.open("switchIns");
        for x in &e.switch_ins {
            l.row(Some(x.who), if let Some(f) = x.from { self.cast.names[f].as_str() } else { "" }, &[some(x.t), x.kind, x.aid, x.avatar]);
        }
        l.open("energy");
        for x in &e.energy {
            l.row(Some(x.who), "", &[some(x.t), some(x.amount), as_num(x.single), as_num(x.derived), as_num(x.from_costs)]);
        }
        l.open("decibels");
        for x in &e.decibels {
            l.row(Some(x.who), "", &[some(x.t)]);
        }
        l.open("voidflares");
        if let Some(v) = &e.voidflares {
            l.row(None, "cap", &[some(v.cap)]);
            for x in &v.rows {
                l.row(Some(x.who), "", &[some(x.t), some(x.change), some(x.balance)]);
            }
        }
        l.open("veils");
        if let Some(v) = &e.veils {
            for x in v {
                l.row(Some(x.holder), if let Some(c) = x.caster { self.cast.names[c].as_str() } else { "" }, &[some(x.start), some(x.end)]);
            }
        }
        l.open("veilTable");
        if let Some(v) = &e.veil_marks {
            for x in v {
                l.row(Some(x.caster), &format!("{} {}", x.kind, x.event), &[some(x.t)]);
            }
        }
        l.open("enemyStates");
        if let Some(v) = &e.enemy_states {
            for x in v {
                l.row(None, &x.group, &[some(x.s), some(x.e)]);
            }
        }
        l.open("buffSpans");
        if let Some(v) = &e.spans {
            for x in v {
                l.row(Some(x.holder), &format!("{}|{}", x.buff, x.stat), &[some(x.start), some(x.end)]);
            }
        }
        l.open("spanNames");
        if let Some(v) = &e.spans {
            for x in v {
                let n = SpanName::of(&x.buff);
                l.row(None, &format!("{}|{}|{}", n.modifier, n.prefix, n.caster), &Vec::new());
            }
        }
        l.open("hpLosses");
        if let Some(v) = &e.hp_losses {
            for x in v {
                l.row(Some(x.who), "", &[some(x.t), some(x.share)]);
            }
        }
        l.open("hpGains");
        if let Some(v) = &e.hp_gains {
            for x in v {
                l.row(Some(x.who), "", &[some(x.t)]);
            }
        }
        l.open("hitsTaken");
        if let Some(v) = &e.hits_taken {
            for x in v {
                l.row(Some(x.target), x.reaction.as_deref().unwrap_or(""), &[some(x.t)]);
            }
        }
        l.open("shieldEvents");
        if let Some(v) = &e.shields {
            for x in v {
                l.row(Some(x.who), &format!("{}|{}", x.event, x.source), &[some(x.t), some(x.amount), as_num(x.rise)]);
            }
        }
        l.open("skillStarts");
        if let Some(v) = &e.started {
            for x in v {
                l.row(Some(x.who), &x.skill, &[some(x.t)]);
            }
        }
        l.open("stunResets");
        if let Some(v) = &e.stun_resets {
            for &x in v {
                l.row(None, "", &[some(x)]);
            }
        }
        l.open("decibelEvents");
        if let Some(v) = &e.decibel_events {
            for &x in &v.interrupts {
                l.row(None, "interrupt", &[some(x)]);
            }
            for &x in &v.perfect_dodges {
                l.row(None, "dodge", &[some(x)]);
            }
        }
        l.open("anomalyBuffs");
        if let Some(v) = &e.anomaly_buffs {
            for x in v {
                l.row(None, x.attr.name(), &[some(x.t), x.end, some(x.refreshes)]);
            }
        }
        l.open("applications");
        for x in &t.applications {
            l.row(Some(x.who), &x.cat, &[some(x.t)]);
        }
        l.open("stun");
        for &x in &t.stun_starts {
            l.row(None, "start", &[some(x)]);
        }
        for &x in &t.stun_ends {
            l.row(None, "end", &[some(x)]);
        }
        l.open("uses");
        for &x in &t.uses.of {
            if let Some(u) = x {
                let r#use = &t.uses.list[u];
                l.row(Some(r#use.who), if r#use.ultimate { "Ultimate" } else { "Quick Assist" }, &[some(r#use.n as f64)]);
            } else {
                l.row(None, "", &Vec::new());
            }
        }
        l.open("casts");
        if let Some(v) = &t.casts {
            for &x in v {
                l.row(None, "", &[x]);
            }
        }
        l.open("refringes");
        if let Some(v) = &t.refringes {
            l.row(v.by, "by", &[as_num(v.from_factors)]);
            for x in &v.events {
                l.row(x.who, "", &[some(x.t)]);
            }
        }
        l.open("entries");
        l.row(None, &t.entries.source, &[as_num(t.entries.exact)]);
        for x in &t.entries.real {
            l.row(Some(x.who), if let Some(f) = x.from { self.cast.names[f].as_str() } else { "" }, &[some(x.t)]);
        }
        for x in &t.entries.inferred {
            l.row(Some(x.who), if let Some(f) = x.from { self.cast.names[f].as_str() } else { "" }, &[some(x.t), some(1.0)]);
        }
        if let Some(v) = &t.entries.prompts {
            for x in v {
                l.row(Some(x.holder), "prompt", &[some(x.s), some(x.e), some(x.close)]);
            }
        }
        l.open("prompts");
        if let Some(p) = &t.prompts {
            if let Some(v) = &p.windows {
                for x in v {
                    l.row(Some(x.holder), "window", &[some(x.s), some(x.e), some(x.close)]);
                }
            }
            if let Some(v) = &p.spends {
                for &x in v {
                    l.row(None, "spend", &[some(x)]);
                }
            }
        }
        l.open("field");
        if let Some(f) = &t.field {
            l.row(
                None,
                &format!("{}|{}|{}", f.active_source.name(), f.off_source.name(), f.staying_source.name()),
                &[some(f.end), as_num(f.invincible_logged), as_num(f.dodges_logged)],
            );
            for n in 0..f.agents.len() {
                let g = &f.agents[n];
                let who = Some(self.actors[n].who);
                l.row(who, &format!("source {}", g.off_source.name()), &Vec::new());
                for x in &g.active {
                    l.row(who, "active", &[some(x.s), some(x.e)]);
                }
                for x in &g.off_stage {
                    l.row(who, "off", &[some(x.s), some(x.e)]);
                }
                for x in &g.staying {
                    l.row(who, "staying", &[some(x.s), some(x.e)]);
                }
                for x in &g.invincible {
                    l.row(who, "invincible", &[some(x.s), some(x.e)]);
                }
                l.row(who, "entries", &g.entries.iter().copied().map(some).collect::<Vec<_>>());
                l.row(who, "dodges", &g.dodges.iter().copied().map(some).collect::<Vec<_>>());
                if let Some(s) = f.shares(n) {
                    l.row(who, "shares", &[some(s.active), some(s.off_stage), some(s.staying), s.invincible]);
                }
            }
        }
        l.open("statuses");
        for x in &self.statuses {
            l.row(None, &x.cat, &[some(x.s), some(x.e)]);
        }
        l.open("seenVeils");
        for x in &self.seen_veils.marks {
            l.row(Some(x.who), if x.opens { "open" } else { "extend" }, &[some(x.t)]);
        }
        for x in &self.seen_veils.stretches {
            l.row(Some(x.who), "stretch", &[some(x.start), some(x.end)]);
        }
        for x in &self.seen_veils.unread {
            l.row(None, &format!("unread {x}"), &Vec::new());
        }
        encode(&l.out)
    }
}
