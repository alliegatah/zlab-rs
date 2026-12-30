use crate::*;

#[derive(Clone, Serialize)]
pub struct ShownLine {
    pub source: String,
    pub stat: String,
    pub value: f64,
    pub modelled: bool,
    pub series: String,
    pub gated: bool,
    pub skills: Vec<String>,
}

#[derive(Clone, Serialize)]
pub struct FightRow {
    pub key: String,
    pub season: String,
    pub boss: String,
    pub stage: String,
    pub card: String,
    pub stacks: f64,
    pub total: f64,
    pub enemy_def: f64,
    pub upper_bound: bool,
    pub lines: Vec<ShownLine>,
    pub assumed: Vec<BossAssumed>,
    pub full: Vec<FullStrength>,
    pub sums: Vec<f64>,
    pub damage: Vec<f64>,
}

impl Given {
    pub fn all(n: Node<'_>) -> Vec<Given> {
        let mut out: Vec<Given> = Vec::new();
        let Some(list) = object(n, "estimates") else {
            return out;
        };
        let it = list.fields();
        for f in it {
            let mut values: Vec<Option<f64>> = Vec::new();
            if f.value.is_array() {
                let each = f.value.elems();
                for x in each {
                    values.push(x.as_f64());
                }
            } else {
                values.push(f.value.as_f64());
            }
            out.push(Given { key: f.key(), values, listed: f.value.is_array() });
        }
        out
    }
}

impl DaAsk {
    pub fn read(n: Node<'_>) -> DaAsk {
        DaAsk {
            season: id_text(n, "seasonId"),
            boss: id_text(n, "bossId"),
            card: id_text(n, "buffId"),
            stacks: opt(n, "stacks"),
            stall: number(n, "stallSec"),
            estimates: Given::all(n),
        }
    }
}

impl DaFight {
    pub fn sums(&self, a: &Analysis) -> Vec<f64> {
        let mut out: Vec<f64> = vec![0.0; 26];
        for k in 0..self.hits.len() {
            let h = &a.report.rows[self.hits[k].0];
            let w = (k % 97 + 1) as f64;
            let all: [Option<f64>; 26] = [
                h.dmg_bonus_mult,
                h.dmg_bonus_pct,
                h.anomaly_dmg_mult,
                h.crit_rate_pct,
                h.crit_dmg_pct,
                h.crit_mult,
                h.anomaly_crit_mult,
                h.atk,
                h.hp,
                h.def,
                h.scaling_value,
                h.sheer_force,
                h.sheer_dmg_mult,
                h.sharp_dmg_mult,
                h.final_mult,
                h.windswept_taken_mult,
                h.dmg_taken_mult,
                h.unnamed_bonus_mult,
                h.res_mult,
                h.def_mult,
                h.pen_ratio_pct,
                h.flat_pen,
                h.anomaly_proficiency_mult,
                h.anomaly_proficiency,
                Some(h.damage),
                Some(1.0),
            ];
            for i in 0..26 {
                out[i] += w * all[i].unwrap_or(-1.0);
            }
        }
        out
    }
}

pub fn probe_da(loadout: Node<'_>, log: Node<'_>, r: &Registry, d: &DaData, asked: Node<'_>, day: &str) -> Result<String, Fault> {
    let mut out: Vec<FightRow> = Vec::new();
    let it = asked.fields();
    let mut a = Analysis::build(r, log, loadout)?;
    for q in it {
        let mut plan: Option<PatchPlan> = None;
        let target = word(q.value, "patch");
        if !target.is_empty() {
            plan = Some(r.patches.plan(&version_text(&a.report.game_version), &target));
        }
        let f = a.fight(r, d, &DaAsk::read(q.value), day, &plan);
        let before = (0..a.report.rows.len()).filter(|&i| a.report.rows[i].ours).map(|i| (i, a.report.rows[i].clone())).collect::<Vec<_>>();
        a.enter(&f);
        out.push(FightRow {
            key: q.key(),
            season: f.season.clone(),
            boss: f.boss.clone(),
            stage: f.stage.clone(),
            card: f.card.clone(),
            stacks: f.stacks,
            total: f.total,
            enemy_def: f.enemy_def,
            upper_bound: f.upper_bound,
            lines: f
                .lines
                .iter()
                .map(|l| ShownLine {
                    source: l.source.clone(),
                    stat: l.stat_name.clone(),
                    value: l.value,
                    modelled: l.modelled,
                    series: l.series.clone(),
                    gated: l.gated,
                    skills: l.skills.clone(),
                })
                .collect::<Vec<_>>(),
            assumed: f.assumed.clone(),
            full: f.full.clone(),
            sums: f.sums(&a),
            damage: a.actors.iter().map(|m| m.damage).collect::<Vec<_>>(),
        });
        for (i, h) in &before {
            a.report.rows[*i] = h.clone();
        }
    }
    Ok(encode(&out))
}
