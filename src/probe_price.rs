use crate::*;

#[derive(Clone, Serialize)]
pub struct PriceRow {
    pub key: String,
    pub total: f64,
    pub baseline: f64,
    pub changed: bool,
    pub ratios: Vec<Vec<f64>>,
    pub unread: Vec<String>,
    pub assumed: Vec<String>,
    pub block: MsBlock,
}

fn two_sums(list: &[f64]) -> Vec<f64> {
    let mut sum: f64 = 0.0;
    let mut placed: f64 = 0.0;
    for i in 0..list.len() {
        sum += list[i];
        placed += list[i] * (i + 1) as f64;
    }
    vec![sum, placed]
}
pub fn probe_price(a: Analysis, r: Registry, asked: Node<'_>, target: &str) -> String {
    let mut lab = Lab::open(a, r);
    lab.price_at(target);
    let mut out: Vec<PriceRow> = Vec::new();
    let it = asked.fields();
    for f in it {
        let mut choices: Vec<Option<Choice>> = Vec::new();
        for m in &lab.a.actors {
            let mut c: Option<Choice> = None;
            if let Some(x) = object(f.value, &lab.a.cast.names[m.who]) {
                c = Some(Choice::read(x, &m.build));
            }
            choices.push(c);
        }
        let t = lab.price(&choices);
        for n in 0..t.agents.len() {
            let p = &t.agents[n];
            let mut ratios: Vec<Vec<f64>> = vec![two_sums(&p.rows.iter().map(|x| x.projected).collect::<Vec<_>>())];
            for k in 0..10 {
                ratios.push(two_sums(&p.rows.iter().map(|x| x.ratios[k]).collect::<Vec<_>>()));
            }
            let unread = p.unread.iter().map(|u| format!("{}|{}|{}|{}", u.source, u.text, u.line, u.why)).collect::<Vec<_>>();
            let assumed = p.assumptions.iter().map(|x| format!("{}|{}|{}|{}|{}|{}", x.line, x.kind, x.assumed, x.why, x.text, x.source)).collect::<Vec<_>>();
            out.push(PriceRow {
                key: format!("{}|{}", f.key(), lab.a.cast.names[lab.a.actors[n].who]),
                total: p.total,
                baseline: p.baseline,
                changed: p.changed,
                ratios,
                unread,
                assumed,
                block: p.block.clone(),
            });
        }
    }
    encode(&out)
}
