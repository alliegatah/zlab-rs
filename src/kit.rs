use crate::*;

#[derive(Clone, Copy, PartialEq)]
pub enum KitScope {
    Own,
    Team,
    Teammates,
}

#[derive(Clone, Copy, PartialEq)]
pub enum KitInput {
    None,
    CritRate,
    CritDmg,
    PenRatio,
    Ap,
    Am,
    Impact,
    Atk,
    Def,
    Hp,
    Sheer,
    Mate,
    InitCritRate,
    InitCritDmg,
    InitPen,
    InitEr,
    InitAm,
    InitAtk,
    InitHp,
    InitDef,
}

impl KitInput {
    pub fn named(s: &str) -> KitInput {
        match s {
            "crit_rate" => KitInput::CritRate,
            "crit_dmg" => KitInput::CritDmg,
            "pen_ratio" => KitInput::PenRatio,
            "ap" => KitInput::Ap,
            "am" => KitInput::Am,
            "impact" => KitInput::Impact,
            "atk" => KitInput::Atk,
            "def" => KitInput::Def,
            "hp" => KitInput::Hp,
            "sheer_force" => KitInput::Sheer,
            "mate" => KitInput::Mate,
            "initial_crit_rate" => KitInput::InitCritRate,
            "initial_crit_dmg" => KitInput::InitCritDmg,
            "initial_pen_ratio" => KitInput::InitPen,
            "initial_er" => KitInput::InitEr,
            "initial_am" => KitInput::InitAm,
            "initial_atk" => KitInput::InitAtk,
            "initial_hp" => KitInput::InitHp,
            "initial_def" => KitInput::InitDef,
            _ => KitInput::None,
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            KitInput::None => "null",
            KitInput::CritRate => "crit_rate",
            KitInput::CritDmg => "crit_dmg",
            KitInput::PenRatio => "pen_ratio",
            KitInput::Ap => "ap",
            KitInput::Am => "am",
            KitInput::Impact => "impact",
            KitInput::Atk => "atk",
            KitInput::Def => "def",
            KitInput::Hp => "hp",
            KitInput::Sheer => "sheer_force",
            KitInput::Mate => "mate",
            KitInput::InitCritRate => "initial_crit_rate",
            KitInput::InitCritDmg => "initial_crit_dmg",
            KitInput::InitPen => "initial_pen_ratio",
            KitInput::InitEr => "initial_er",
            KitInput::InitAm => "initial_am",
            KitInput::InitAtk => "initial_atk",
            KitInput::InitHp => "initial_hp",
            KitInput::InitDef => "initial_def",
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct KitHits {
    pub category: Vec<String>,
    pub element: Vec<Attr>,
    pub skill_ids: Vec<String>,
    pub tag: String,
    pub ability: String,
    pub during_stun: Option<bool>,
    pub polarity: Option<bool>,
    pub refringed: Option<bool>,
    pub after_owner_hit: Option<f64>,
}

#[derive(Clone)]
pub struct ImpactAtGain {
    pub window: String,
    pub per_hit: f64,
    pub max: f64,
    pub duration: f64,
    pub max_stacks: f64,
    pub engine: usize,
    pub engine_log: String,
    pub estimated: String,
}

#[derive(Clone)]
pub struct Gain {
    pub skill_ids: Vec<String>,
    pub tag: String,
    pub stacks: f64,
}

#[derive(Clone)]
pub struct KitEffect {
    pub id: String,
    pub label: String,
    pub scope: KitScope,
    pub timeline: String,
    pub output: String,
    pub bucket: Option<usize>,
    pub input: KitInput,
    pub logs: Vec<String>,
    pub hits: Option<KitHits>,
    pub rate: f64,
    pub flat: f64,
    pub cap: Option<f64>,
    pub multiplier: f64,
    pub per: f64,
    pub above: f64,
    pub at_least: Option<f64>,
    pub below: f64,
    pub whole_steps: bool,
    pub crit_dmg: f64,
    pub own_unit: Option<f64>,
    pub always: bool,
    pub named_only: bool,
    pub invert: bool,
    pub spans: bool,
    pub read_steps: bool,
    pub instances: f64,
    pub up_uncrit: bool,
    pub by_mindscape: bool,
    pub from_mindscape_model: bool,
    pub min_mindscape: usize,
    pub max_mindscape: usize,
    pub min_potential: Option<usize>,
    pub max_potential: Option<usize>,
    pub min_patch: String,
    pub max_patch: String,
    pub assumes: String,
    pub inexact: String,
    pub mate_class: Vec<Class>,
    pub mate_attribute: bool,
    pub alone_in_attribute: bool,
    pub shared_attribute: bool,
    pub value_unknown: bool,
    pub target: Vec<Class>,
    pub not_target: Vec<Class>,
    pub split: bool,
    pub logged_flat: Option<(f64, usize)>,
    pub mate: Vec<(Class, Live, f64)>,
    pub gain: Option<ImpactAtGain>,
    pub by_anomaly_count: Vec<f64>,
    pub holder_buff: String,
    pub holds_with: Option<(Vec<usize>, f64, String)>,
    pub selects: Option<(Class, KitInput)>,
    pub assumption: Option<Assumption>,
    pub crit_stat: Option<usize>,
    pub per_stack: f64,
    pub max_stacks: f64,
    pub durations: Vec<f64>,
    pub gains: Vec<Gain>,
    pub reach_ids: Vec<String>,
    #[cfg(feature = "mindscapes")]
    pub up: Vec<UpWindow>,
}

#[derive(Clone)]
pub struct Kit {
    pub name: String,
    pub effects: Vec<KitEffect>,
}

fn flag_of(n: Node<'_>, key: &str) -> Option<bool> {
    let v = n.get(key)?;
    v.as_bool()
}
impl KitHits {
    pub fn read(n: Node<'_>) -> KitHits {
        KitHits {
            category: texts(n, "category"),
            element: texts(n, "element").into_iter().map(|e| Attr::of(&e)).collect::<Vec<_>>(),
            skill_ids: texts(n, "skillIds"),
            tag: word(n, "tag"),
            ability: word(n, "ability"),
            during_stun: flag_of(n, "duringStun"),
            polarity: flag_of(n, "polarity"),
            refringed: flag_of(n, "refringed"),
            after_owner_hit: opt(n, "afterOwnerHit"),
        }
    }
}

fn floats(n: Node<'_>, key: &str) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::new();
    if let Some(v) = n.get(key) {
        if v.is_array() {
            let it = v.elems();
            for x in it {
                out.push(x.as_f64().unwrap_or(0.0));
            }
        } else if let Some(x) = v.as_f64() {
            out.push(x);
        }
    }
    out
}
impl KitEffect {
    pub fn read(n: Node<'_>) -> KitEffect {
        let mut gain: Option<ImpactAtGain> = None;
        if let Some(g) = object(n, "impactAtGain") {
            let mut engine = 0;
            let mut engine_log = String::new();
            if let Some(b) = object(g, "engineBuff") {
                engine = number(b, "engine") as usize;
                engine_log = word(b, "log");
            }
            gain = Some(ImpactAtGain {
                window: word(g, "window"),
                per_hit: number(g, "perHit"),
                max: number(g, "max"),
                duration: number(g, "duration"),
                max_stacks: number(g, "maxStacks"),
                engine,
                engine_log,
                estimated: word(g, "estimated"),
            });
        }
        let mut mate: Vec<(Class, Live, f64)> = Vec::new();
        if let Some(m) = object(n, "mate") {
            let it = m.fields();
            for f in it {
                mate.push((Class::of(&f.key()), if word(f.value, "stat") == "sheer_force" { Live::Sheer } else { Live::Atk }, number(f.value, "rate")));
            }
        }
        let mut gains: Vec<Gain> = Vec::new();
        if let Some(list) = n.get("gains") {
            let it = list.elems();
            for g in it {
                let k = number(g, "stacks");
                gains.push(Gain { skill_ids: texts(g, "skillIds"), tag: word(g, "tag"), stacks: if k == 0.0 { 1.0 } else { k } });
            }
        }
        let mut assumption: Option<Assumption> = None;
        if let Some(a) = object(n, "assume") {
            assumption =
                Some(Assumption { kind: word(a, "kind"), value: word(a, "value"), label: word(a, "label"), why: word(a, "why"), text: word(a, "text") });
        }
        let output = word(n, "output");
        let mut durations = floats(n, "durations");
        if durations.is_empty() {
            durations = floats(n, "duration");
        }
        durations.retain(|&d| d > 0.0);
        let per = number(n, "per");
        KitEffect {
            id: word(n, "id"),
            label: word(n, "label"),
            scope: match word(n, "scope").as_str() {
                "team" => KitScope::Team,
                "teammates" => KitScope::Teammates,
                _ => KitScope::Own,
            },
            timeline: word(n, "timeline"),
            bucket: if output == "lnScale" { None } else { bucket_named(&output) },
            output,
            input: KitInput::named(&word(n, "input")),
            logs: texts(n, "log"),
            hits: object(n, "hits").map(KitHits::read),
            rate: number(n, "rate"),
            flat: number(n, "flat"),
            cap: opt(n, "cap"),
            multiplier: opt(n, "multiplier").unwrap_or(1.0),
            per: if per == 0.0 { 1.0 } else { per },
            above: number(n, "above"),
            at_least: opt(n, "atLeast"),
            below: number(n, "below"),
            whole_steps: yes(n, "wholeSteps"),
            crit_dmg: number(n, "critDmg"),
            own_unit: opt(n, "ownUnit"),
            always: yes(n, "always"),
            named_only: yes(n, "namedOnly"),
            invert: yes(n, "invert"),
            spans: yes(n, "spans"),
            read_steps: yes(n, "readSteps"),
            instances: number(n, "instances").max(1.0),
            up_uncrit: yes(n, "upUncrit"),
            by_mindscape: yes(n, "levelByMindscape"),
            from_mindscape_model: !word(n, "mindscapeModel").is_empty(),
            min_mindscape: number(n, "minMindscape") as usize,
            max_mindscape: opt(n, "maxMindscape").unwrap_or(99.0) as usize,
            min_potential: opt(n, "minPotential").map(|p| p as usize),
            max_potential: opt(n, "maxPotential").map(|p| p as usize),
            min_patch: word(n, "minPatch"),
            max_patch: word(n, "maxPatch"),
            assumes: word(n, "assumes"),
            inexact: word(n, "inexact"),
            mate_class: texts(n, "teammateCls").into_iter().map(|c| Class::any_case(&c)).collect::<Vec<_>>(),
            mate_attribute: yes(n, "teammateSameAttribute"),
            alone_in_attribute: yes(n, "onlyAttributeMember"),
            shared_attribute: yes(n, "sharedAttributeMember"),
            value_unknown: yes(n, "valueUnknown"),
            target: texts(n, "targetCls").into_iter().map(|c| Class::of(&c)).collect::<Vec<_>>(),
            not_target: texts(n, "notTargetCls").into_iter().map(|c| Class::of(&c)).collect::<Vec<_>>(),
            split: word(n, "flatFrom") == "split",
            logged_flat: object(n, "loggedFlat").map(|f| (number(f, "value"), number(f, "minMindscape") as usize)),
            mate,
            gain,
            by_anomaly_count: floats(n, "rateByAnomalyCount"),
            holder_buff: word(n, "holderBuff"),
            holds_with: object(n, "holdsWith").map(|h| (ids(h, "teammates"), number(h, "critAtLeast"), word(h, "caution"))),
            selects: object(n, "selects").map(|s| (Class::of(&word(s, "cls")), KitInput::named(&word(s, "input")))),
            assumption,
            crit_stat: bucket_named(&word(n, "stat")),
            per_stack: number(n, "perStack"),
            max_stacks: number(n, "maxStacks").max(1.0),
            durations,
            gains,
            reach_ids: if let Some(r) = object(n, "reach") { texts(r, "skillIds") } else { Vec::new() },
            #[cfg(feature = "mindscapes")]
            up: if let Some(w) = object(n, "upWindow") { vec![UpWindow::kit(w)] } else { Vec::new() },
        }
    }
}

impl Kit {
    pub fn read(n: Node<'_>) -> Kit {
        let mut k = Kit { name: word(n, "name"), effects: Vec::new() };
        if let Some(list) = n.get("effects") {
            let it = list.elems();
            for e in it {
                k.effects.push(KitEffect::read(e));
            }
        }
        k
    }
}

impl KitEffect {
    pub fn names_log(&self, name: &str) -> bool {
        self.logs.len() == 1 && name.starts_with(&self.logs[0])
    }
}
