use crate::*;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HitProbe {
    pub actor: String,
    pub attr: String,
    pub agent_attr: String,
    pub cause_stun: Option<bool>,
    pub derived: bool,
    pub summon: bool,
    pub skill: String,
    pub terms: Vec<Term>,
    pub owner: String,
    pub proc: Option<usize>,
    pub ambiguous: bool,
    pub root: Option<usize>,
    pub seen: Option<usize>,
    pub window_atk: Option<f64>,
    pub window_dmg: Option<f64>,
    pub window_hits: Vec<usize>,
    pub window_shares: Vec<f64>,
    pub sharp: Option<f64>,
    pub armorer: f64,
    pub crit: f64,
    pub def_cut: f64,
    pub rolled: f64,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActorProbe {
    pub name: String,
    pub id: usize,
    pub element: String,
    pub class: String,
    pub engine: usize,
    pub refine: usize,
    pub mindscape: usize,
    pub potential: Option<f64>,
    pub four: usize,
    pub twos: Vec<usize>,
    pub mains: Vec<String>,
    pub screen: Vec<f64>,
    pub hits: Vec<usize>,
    pub damage: f64,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Probe {
    pub enemy_def: f64,
    pub recovered_def: Option<f64>,
    pub duration_sec: f64,
    pub actors: Vec<ActorProbe>,
    pub hits: Vec<HitProbe>,
    pub ember: Vec<Vec<f64>>,
}

impl Analysis {
    pub fn probe(&self, version: &str) -> String {
        let mut actors: Vec<ActorProbe> = Vec::new();
        for x in &self.actors {
            let b = &x.build;
            let screen: Vec<f64> = if let Some(s) = &x.screen {
                vec![s.base_atk, s.atk_pct, s.flat_atk, s.hp_pct, s.flat_hp, s.def_pct, s.flat_def, s.atk, s.hp, s.def]
            } else {
                Vec::new()
            };
            actors.push(ActorProbe {
                name: self.cast.names[x.who].clone(),
                id: x.id,
                element: x.element.name().to_string(),
                class: x.class.name().to_string(),
                engine: b.engine,
                refine: b.refine,
                mindscape: b.mindscape,
                potential: b.potential,
                four: b.four,
                twos: b.twos.clone(),
                mains: b.mains.into_iter().map(|m| m.as_str().to_string()).collect(),
                screen,
                hits: x.hits.clone(),
                damage: x.damage,
            });
        }
        let mut hits: Vec<HitProbe> = Vec::new();
        for i in 0..self.info.len() {
            let h = &self.report.rows[i];
            let n = &self.info[i];
            let mut p = HitProbe {
                actor: self.cast.names[n.who].clone(),
                attr: n.attr.name().to_string(),
                agent_attr: n.agent.name().to_string(),
                cause_stun: n.cause_stun,
                derived: h.is_derived(),
                summon: h.uses_summon_stats(),
                skill: h.skill_key(),
                terms: h.modifier_terms(&terms_of(&h.hit_modifier_sources)),
                owner: String::new(),
                proc: None,
                ambiguous: false,
                root: self.owners.root[i],
                seen: self.owners.seen[i],
                window_atk: None,
                window_dmg: None,
                window_hits: Vec::new(),
                window_shares: Vec::new(),
                sharp: h.sharp_crit_mult(),
                armorer: h.armorer_crit_ratio(0.2, 0.1),
                crit: h.crit_ratio(h.crit_mult.unwrap_or(1.0), 0.1, 0.2),
                def_cut: h.def_reduction(self.enemy_def, h.pen_ratio_pct.unwrap_or(0.0) / 100.0, h.flat_pen.unwrap_or(0.0)),
                rolled: h.sharp_expected_over_rolled(),
            };
            if let Some(o) = self.owners.owner[i] {
                p.owner = self.cast.names[o.who].clone();
                p.proc = o.proc;
                p.ambiguous = o.ambiguous;
            }
            if let Some(w) = self.windows.of[i] {
                p.window_atk = Some(self.windows.list[w].atk);
                p.window_dmg = Some(self.windows.list[w].dmg);
                p.window_hits = self.windows.list[w].parts.iter().map(|x| x.hit).collect::<Vec<_>>();
                p.window_shares = self.windows.list[w].parts.iter().map(|x| x.w).collect::<Vec<_>>();
            }
            hits.push(p);
        }
        let mut projected: Vec<f64> = Vec::new();
        for i in 0..self.report.rows.len() {
            projected.push(self.report.rows[i].damage * (1.0 + (i % 7) as f64 * 0.05));
        }
        let mut ember: Vec<Vec<f64>> = Vec::new();
        for from in 0..7 {
            for to in 0..7 {
                ember.push(ember_scar_ratios(&self.report.rows, &projected, version, from, to).into_iter().map(|x| x.1).collect::<Vec<_>>());
            }
        }
        encode(&Probe { enemy_def: self.enemy_def, recovered_def: self.recovered_def, duration_sec: self.duration_sec, actors, hits, ember })
    }
}
