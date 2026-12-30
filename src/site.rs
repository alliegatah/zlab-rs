use crate::*;

pub struct Edit {
    pub row: usize,
    pub field: String,
    pub text: Option<String>,
    pub value: Option<f64>,
}

pub struct Crew {
    pub names: Set<String>,
    pub builds: Vec<Build>,
    pub limit: f64,
    pub keep: Option<usize>,
    pub seconds: f64,
    pub version: Option<String>,
    pub edits: Vec<Edit>,
    pub pen_mults: bool,
    pub extra: Vec<(usize, Vec<(usize, usize, f64)>)>,
}

fn list<'a>(n: Node<'a>, key: &str) -> Vec<Node<'a>> {
    n.get(key).filter(|v| v.is_array()).map_or_else(Vec::new, |v| v.elems().collect())
}

impl Crew {
    pub fn read(log: Node<'_>, team: Node<'_>, r: &Registry) -> Result<Crew, Fault> {
        if team.get("actors").is_some() { Ok(Crew::of_run(team, r)) } else { Crew::of_loadout(log, team, r) }
    }

    pub fn of_loadout(log: Node<'_>, loadout: Node<'_>, r: &Registry) -> Result<Crew, Fault> {
        let seconds = Some(loose(log, "durationSeconds")).filter(|s| *s != 0.0).unwrap_or(180.0);
        Ok(Crew { builds: Build::all(loadout, r)?, seconds, ..Crew::named(log, loadout, &r.names)? })
    }

    pub fn named(log: Node<'_>, loadout: Node<'_>, names: &Names) -> Result<Crew, Fault> {
        let logged = number(log, "durationSeconds");
        Ok(Crew {
            names: team_of(loadout, names)?,
            builds: Vec::new(),
            limit: (if logged > 0.0 { logged } else { 180.0 }) + 0.5,
            keep: None,
            seconds: 0.0,
            version: None,
            edits: Vec::new(),
            pen_mults: true,
            extra: Vec::new(),
        })
    }

    fn of_run(run: Node<'_>, r: &Registry) -> Crew {
        let actors = list(run, "actors");
        let mut names = actors.iter().map(|a| r.names.of(loose(*a, "agentId") as usize)).collect::<Set<_>>();
        let bangboo = word(run, "bangboo");
        if !bangboo.is_empty() {
            names.insert(r.names.logged(&bangboo));
        }
        Crew {
            names,
            builds: actors.iter().map(|a| Build::of_actor(*a)).collect(),
            limit: f64::INFINITY,
            keep: Some(loose(run, "keep") as usize),
            seconds: loose(run, "durationSec"),
            version: Some(word(run, "version")).filter(|v| !v.is_empty()),
            edits: list(run, "edits")
                .into_iter()
                .map(|e| Edit { row: loose(e, "row") as usize, field: word(e, "field"), text: e.get("value").and_then(|v| v.as_str()), value: opt(e, "value") })
                .collect(),
            pen_mults: run.get("penMults").and_then(|v| v.as_bool()).unwrap_or(true),
            extra: list(run, "extra")
                .into_iter()
                .map(|x| {
                    let at = list(x, "at").into_iter().map(|p| p.elems().map(|v| v.as_f64().unwrap_or(0.0)).collect::<Vec<_>>());
                    (loose(x, "actor") as usize, at.filter(|p| p.len() == 3).map(|p| (p[0] as usize, p[1] as usize, p[2])).collect())
                })
                .collect(),
        }
    }
}

impl Build {
    fn of_actor(a: Node<'_>) -> Build {
        let c = Choice::read(
            a,
            &Build {
                agent: 0,
                engine: 0,
                refine: 1,
                mindscape: 0,
                potential: None,
                four: 0,
                twos: Vec::new(),
                mains: Vec::new(),
                subs: Substats::default(),
                empty: Vec::new(),
            },
        );
        Build {
            agent: loose(a, "agentId") as usize,
            engine: c.engine.unwrap_or(0),
            refine: c.refine.unwrap_or(1),
            mindscape: c.mindscape.unwrap_or(0),
            potential: c.potential.map(|p| p as f64),
            four: c.four.unwrap_or(0),
            twos: c.twos.iter().map(|t| t.unwrap_or(0)).collect(),
            mains: c.mains.into_iter().map(|m| m.unwrap_or_default()).collect(),
            subs: c.subs.unwrap_or_default(),
            empty: Vec::new(),
        }
    }
}

impl Hit {
    pub fn edit(&mut self, e: &Edit) {
        let text = || e.text.clone().unwrap_or_default();
        match e.field.as_str() {
            "damage" => self.damage = e.value.unwrap_or(0.0),
            "baseDamage" => self.base_damage = e.value,
            "damageMvPct" => self.damage_mv_pct = e.value,
            "finalMult" => self.final_mult = e.value,
            "stunMult" => self.stun_mult = e.value,
            "dmgBonusMult" => self.dmg_bonus_mult = e.value,
            "dmgBonusPct" => self.dmg_bonus_pct = e.value,
            "lacerationMult" => self.laceration_mult = e.value,
            "anomalyDmgMult" => self.anomaly_dmg_mult = e.value,
            "anomalyDetail" => self.anomaly_detail = text(),
            "attackerStats" => self.attacker_stats = text(),
            "enemyStats" => self.enemy_stats = text(),
            "otherModifiers" => self.other_modifiers = text(),
            "attackerStatSources" => self.attacker_stat_sources = text(),
            "hitModifierSources" => self.hit_modifier_sources = text(),
            "targetStatSources" => self.target_stat_sources = text(),
            "category" => self.category = text(),
            "ability" => self.ability = text(),
            "element" => self.element = text(),
            _ => {}
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteChoice {
    pub engine_id: usize,
    pub refine: usize,
    pub disc4: usize,
    pub disc2: usize,
    pub disc2b: usize,
    pub disc2c: usize,
    pub slot4: String,
    pub slot5: String,
    pub slot6: String,
    pub substats: [f64; 10],
}

#[derive(Clone, Serialize)]
pub struct SiteFound {
    pub choice: SiteChoice,
    pub total: f64,
    pub start: f64,
    pub tried: usize,
}

impl SiteFound {
    fn of(f: Found) -> SiteFound {
        let c = f.choice;
        let mut mains = c.mains.into_iter().map(|m| m.unwrap_or_default());
        let mut slot = || mains.next().unwrap_or_default();
        SiteFound {
            choice: SiteChoice {
                engine_id: c.engine.unwrap_or(0),
                refine: c.refine.unwrap_or(1),
                disc4: c.four.unwrap_or(0),
                disc2: c.twos[0].unwrap_or(0),
                disc2b: c.twos[1].unwrap_or(0),
                disc2c: c.twos[2].unwrap_or(0),
                slot4: slot(),
                slot5: slot(),
                slot6: slot(),
                substats: c.subs.unwrap_or_default().rolls(),
            },
            total: f.total,
            start: f.start,
            tried: f.tried,
        }
    }
}

impl Lab {
    pub fn choices_of(&self, team: Option<Node<'_>>) -> Vec<Option<Choice>> {
        let read = |m: &Actor| Some(Choice::read(team?.get(&self.a.cast.names[m.who])?, &m.build));
        self.a.actors.iter().map(read).collect()
    }

    pub fn answer(&self, ask: Node<'_>) -> String {
        let mut cache = SessionCache::new(self);
        self.answer_with(ask, &mut cache)
    }

    pub fn answer_with(&self, ask: Node<'_>, cache: &mut SessionCache) -> String {
        let mut choices = self.choices_of(ask.get("team"));
        let Some(n) = ask.get("agent").and_then(|a| a.as_str()).and_then(|a| self.a.actors.iter().position(|m| self.a.cast.names[m.who] == a)) else {
            return encode(&cache.total(self, &choices));
        };
        let start = self.whole_choice(n, &choices[n].take().unwrap_or_default());
        let ids = |key: &str| list(ask, key).into_iter().filter_map(|x| x.as_usize()).collect::<Vec<_>>();
        let mut fours = ids("fours");
        if fours.is_empty() {
            fours.push(start.four.unwrap_or(0));
        }
        let what = Search {
            engines: vec![(start.engine.unwrap_or(0), start.refine.unwrap_or(1))],
            fours,
            twos: true,
            mains: true,
            subs: if ask.get("subs").and_then(|s| s.as_str()).as_deref() == Some("all") { Subs::All } else { Subs::Crit },
            hold: true,
        };
        let found = match word(ask, "stage").as_str() {
            "first" => self.first_round(n, &choices, &start, &what, Some(cache)),
            "refine" => {
                let seeds = list(ask, "seeds").into_iter().map(|v| Choice::read(v, &self.a.actors[n].build)).collect::<Vec<_>>();
                self.refine_round(n, &choices, &start, &what, &seeds, Some(cache))
            }
            _ => self.best_by_engine_cached(n, &choices, &start, &what, cache),
        };
        encode(&found.into_iter().map(SiteFound::of).collect::<Vec<_>>())
    }
}
