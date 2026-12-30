use crate::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Scope {
    None,
    Own,
    Squad,
    Teammates,
    Enemy,
    OnField,
}

#[derive(Clone, Copy, PartialEq)]
pub enum By {
    Squad,
    Own,
    Teammate,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Refresh {
    None,
    All,
    Each,
    Extend,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Assume {
    No,
    On,
    Off,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    None,
    Active,
    NotActive,
    OnStage,
    OffStage,
    Invincible,
}

#[derive(Clone, PartialEq)]
pub struct Trigger {
    pub on: String,
    pub by: By,
    pub what: String,
    pub skills: Option<usize>,
    pub skill_ids: Vec<usize>,
    pub tags: Vec<String>,
    pub client_names: Vec<String>,
    pub anomaly: Vec<String>,
    pub via: Option<usize>,
    pub at_cast: bool,
    pub at_cast_skills: usize,
    pub element: String,
    pub element_of_wearer: bool,
    pub enemy_states: Vec<String>,
    pub crit: bool,
    pub switch_in: bool,
    pub once: bool,
    pub once_per_use: bool,
    pub per_damage: bool,
    pub stack_per_type: bool,
    pub stack_per_unit: bool,
    pub cause_stun: bool,
    pub extends: bool,
    pub own_veil: bool,
    pub resets: bool,
    pub wearer_not_active: bool,
    pub per: f64,
    pub energy_min: f64,
    pub seconds_per_20: f64,
    pub stacks: f64,
    pub any_of: Vec<Trigger>,
}

#[derive(Clone, PartialEq)]
pub struct Reach {
    pub direct: bool,
    pub skills: Option<usize>,
    pub skill_ids: Vec<usize>,
    pub client_name: String,
    pub client_names: Vec<String>,
    pub tags: Vec<String>,
    pub not_tags: Vec<String>,
    pub during_stun: Option<bool>,
    pub backstab: bool,
    pub anomaly: Vec<String>,
    pub disorder_by: Option<f64>,
    pub elements: Vec<Attr>,
    pub wearer_element: bool,
    pub element_listed: bool,
}

#[derive(Clone)]
pub struct Threshold {
    pub name: String,
    pub stat: Option<Live>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub at_most: Option<f64>,
}

#[derive(Clone)]
pub struct Condition {
    pub class: Class,
    pub attrs: Vec<Attr>,
    pub agent: usize,
    pub place: Place,
    pub at_trigger: bool,
    pub off_field: bool,
    pub on_field: bool,
    pub enemy_state: String,
    pub threshold: Option<Threshold>,
}

#[derive(Clone)]
pub struct FromStat {
    pub name: String,
    pub stat: Option<Live>,
    pub above: f64,
    pub per: f64,
    pub every: f64,
}

#[derive(Clone)]
pub struct Consume {
    pub skills: Option<usize>,
    pub element: Attr,
}

#[derive(Clone)]
pub struct Estimate {
    pub agents: Vec<usize>,
    pub uptime: Option<f64>,
    pub mean_stacks: f64,
    pub why: String,
}

#[derive(Clone)]
pub struct Assumption {
    pub kind: String,
    pub value: String,
    pub label: String,
    pub why: String,
    pub text: String,
}

#[derive(Clone)]
pub struct Line {
    pub n: usize,
    pub stat: String,
    pub bucket: Option<usize>,
    pub value: f64,
    pub scope: Scope,
    pub recipient: String,
    pub trigger: Option<Trigger>,
    pub reach: Option<Reach>,
    pub when: Condition,
    pub assume: Assume,
    pub assumption: Option<Assumption>,
    pub duration: Option<f64>,
    pub max_stacks: Option<f64>,
    pub per_stack: bool,
    pub at_stacks: Option<f64>,
    pub cadence: f64,
    pub refresh: Refresh,
    pub start_stacks: f64,
    pub gain: f64,
    pub gain_by_field: Option<(f64, f64)>,
    pub from: Option<FromStat>,
    pub chance: Option<f64>,
    pub charges: Option<f64>,
    pub consume: Consume,
    pub spent_by: Option<Trigger>,
    pub ramp: Option<(f64, Option<f64>)>,
    pub max_duration: Option<f64>,
    pub start_duration: f64,
    pub pauses_off_field: bool,
    pub trigger_hit_benefits: bool,
    pub one_by_one: bool,
    pub clear_on: String,
    pub on_screen: bool,
    pub screen_only: bool,
    pub conditional: bool,
    pub modifiers: Vec<String>,
    pub modifier_on_target: bool,
    pub not_with: String,
    pub column_step: String,
    pub same_name_once: bool,
    pub other_stat: String,
    pub estimate: Option<Estimate>,
}

#[derive(Clone)]
pub struct Effect {
    pub name: String,
    pub key: String,
    pub lines: Vec<Line>,
}

pub fn yes(n: Node<'_>, key: &str) -> bool {
    if let Some(v) = n.get(key) { v.as_bool().unwrap_or(false) } else { false }
}
pub fn opt(n: Node<'_>, key: &str) -> Option<f64> {
    let v = n.get(key)?;
    v.as_f64()
}
pub fn object<'a>(n: Node<'a>, key: &'a str) -> Option<Node<'a>> {
    let v = n.get(key)?;
    if v.is_object() { Some(v) } else { None }
}
pub fn texts(n: Node<'_>, key: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Some(v) = n.get(key) {
        if let Some(s) = v.as_str() {
            out.push(s.clone());
        }
        if v.is_array() {
            let it = v.elems();
            for x in it {
                if let Some(s) = x.as_str() {
                    out.push(s.clone());
                } else if let Some(f) = x.as_f64() {
                    out.push(plain(f));
                }
            }
        }
    }
    out
}
pub fn ids(n: Node<'_>, key: &str) -> Vec<usize> {
    texts(n, key).into_iter().map(|s| parse_count(&s).unwrap_or(0)).collect::<Vec<_>>()
}
pub fn skill_set(n: Node<'_>, key: &str) -> Option<usize> {
    let v = n.get(key)?;
    if !v.is_array() {
        return None;
    }
    let mut out = 0;
    for s in texts(n, key) {
        out |= skill_bit(&s);
    }
    Some(out)
}
pub fn seen_as(name: &str) -> String {
    if name == "Freeze" || name == "Frostbite" { "Shatter".to_string() } else { name.to_string() }
}
impl Trigger {
    pub fn read(n: Node<'_>) -> Trigger {
        let mut any_of: Vec<Trigger> = Vec::new();
        if let Some(list) = n.get("anyOf") {
            let it = list.elems();
            for x in it {
                any_of.push(Trigger::read(x));
            }
        }
        let mut states: Vec<String> = Vec::new();
        for key in ["enemyState", "targetState"] {
            let s = word(n, key);
            if !s.is_empty() {
                states.push(s);
            }
        }
        let cast_skills = skill_set(n, "atCast");
        Trigger {
            on: word(n, "on"),
            by: match word(n, "by").as_str() {
                "self" => By::Own,
                "teammate" => By::Teammate,
                _ => By::Squad,
            },
            what: word(n, "what"),
            skills: skill_set(n, "skills"),
            skill_ids: ids(n, "skillIds"),
            tags: texts(n, "tags"),
            client_names: texts(n, "clientNames"),
            anomaly: texts(n, "anomaly").into_iter().map(|a| seen_as(&a)).collect::<Vec<_>>(),
            via: skill_set(n, "via"),
            at_cast: yes(n, "atCast"),
            at_cast_skills: cast_skills.unwrap_or(0),
            element: word(n, "element"),
            element_of_wearer: yes(n, "elementMatchesWearer"),
            enemy_states: states,
            crit: yes(n, "crit"),
            switch_in: yes(n, "switchIn"),
            once: yes(n, "oncePerSkill") || yes(n, "oncePerUse"),
            once_per_use: yes(n, "oncePerUse"),
            per_damage: word(n, "instance") == "damage",
            stack_per_type: yes(n, "stackPerSkillType"),
            stack_per_unit: yes(n, "stackPerUnit"),
            cause_stun: yes(n, "causeStunHit"),
            extends: yes(n, "extends"),
            own_veil: yes(n, "ownVeil"),
            resets: yes(n, "resets"),
            wearer_not_active: yes(n, "wearerNotActive"),
            per: number(n, "per"),
            energy_min: number(n, "energySpentMin"),
            seconds_per_20: number(n, "secondsPer20Energy"),
            stacks: number(n, "stacks"),
            any_of,
        }
    }
}

impl Reach {
    pub fn read(n: Node<'_>) -> Reach {
        let elements = texts(n, "element");
        Reach {
            direct: yes(n, "direct"),
            skills: skill_set(n, "skills"),
            skill_ids: ids(n, "skillIds"),
            client_name: word(n, "clientName"),
            client_names: texts(n, "clientNames"),
            tags: texts(n, "tags"),
            not_tags: texts(n, "notTags"),
            during_stun: if let Some(v) = n.get("duringStun") { v.as_bool() } else { None },
            backstab: yes(n, "backstab"),
            anomaly: texts(n, "anomaly").into_iter().map(|a| seen_as(&a)).collect::<Vec<_>>(),
            disorder_by: opt(n, "disorderBy"),
            elements: elements.iter().filter(|&e| *e != "wearer").map(|e| Attr::of(e)).collect::<Vec<_>>(),
            wearer_element: elements.iter().any(|it| it == "wearer"),
            element_listed: if let Some(v) = n.get("element") { v.is_array() } else { false },
        }
    }
}

impl Class {
    pub fn any_case(name: &str) -> Class {
        match name.to_lowercase().as_str() {
            "attack" => Class::Attack,
            "stun" => Class::Stun,
            "anomaly" => Class::Anomaly,
            "support" => Class::Support,
            "defense" => Class::Defense,
            "rupture" => Class::Rupture,
            "armorer" => Class::Armorer,
            _ => Class::Unset,
        }
    }
}

impl Condition {
    pub fn read(line: Node<'_>) -> Condition {
        let mut c = Condition {
            class: Class::Unset,
            attrs: Vec::new(),
            agent: 0,
            place: Place::None,
            at_trigger: false,
            off_field: false,
            on_field: false,
            enemy_state: String::new(),
            threshold: None,
        };
        let Some(n) = object(line, "condition") else {
            return c;
        };
        c.class = Class::any_case(&word(n, "specialty"));
        let mut attrs = texts(n, "wearerAttribute");
        if attrs.is_empty() {
            attrs = texts(n, "attribute");
        }
        c.attrs = attrs.iter().map(|a| Attr::of(a)).collect::<Vec<_>>();
        c.agent = number(n, "wearerAgentId") as usize;
        c.place = match word(n, "field").as_str() {
            "active" => Place::Active,
            "notActive" => Place::NotActive,
            "onStage" => Place::OnStage,
            "offStage" => Place::OffStage,
            "invincible" => Place::Invincible,
            _ => Place::None,
        };
        c.at_trigger = word(n, "fieldAt") == "trigger";
        c.off_field = yes(n, "offField");
        c.on_field = yes(n, "onField");
        c.enemy_state = word(n, "enemyState");
        if let Some(t) = object(n, "threshold") {
            let name = word(t, "stat");
            c.threshold = Some(Threshold { stat: Live::of(&name), name, min: opt(t, "min"), max: opt(t, "max"), at_most: opt(t, "atMost") });
        }
        c
    }
}

impl Line {
    pub fn read(l: Node<'_>, n: usize) -> Line {
        let stat = word(l, "stat");
        let mut assumption: Option<Assumption> = None;
        if let Some(a) = object(l, "assume") {
            assumption =
                Some(Assumption { kind: word(a, "kind"), value: word(a, "value"), label: word(a, "label"), why: word(a, "why"), text: word(a, "text") });
        }
        let mut from: Option<FromStat> = None;
        if let Some(f) = object(l, "stacksFrom") {
            let name = word(f, "stat");
            from = Some(FromStat { stat: Live::of(&name), name, above: number(f, "above"), per: opt(f, "per").unwrap_or(1.0), every: number(f, "every") });
        }
        let mut by_field: Option<(f64, f64)> = None;
        if let Some(g) = object(l, "stacksPerTrigger") {
            by_field = Some((number(g, "onField"), number(g, "offField")));
        }
        let mut consume = Consume { skills: None, element: Attr::Unset };
        if let Some(c) = object(l, "consume") {
            consume = Consume { skills: skill_set(c, "skills"), element: Attr::of(&word(c, "element")) };
        }
        let mut ramp: Option<(f64, Option<f64>)> = None;
        if let Some(r) = object(l, "ramp") {
            ramp = Some((opt(r, "every").unwrap_or(0.5), opt(r, "maxSteps")));
        }
        let mut estimate: Option<Estimate> = None;
        if let Some(e) = object(l, "estimate") {
            estimate = Some(Estimate { agents: ids(e, "agents"), uptime: opt(e, "uptime"), mean_stacks: number(e, "meanStacks"), why: word(e, "why") });
        }
        Line {
            n,
            bucket: bucket_of_stat(&stat),
            stat,
            value: number(l, "value"),
            scope: match word(l, "scope").as_str() {
                "self" => Scope::Own,
                "squad" => Scope::Squad,
                "teammates" => Scope::Teammates,
                "enemy" => Scope::Enemy,
                "onfield" => Scope::OnField,
                _ => Scope::None,
            },
            recipient: word(l, "recipient"),
            trigger: object(l, "trigger").map(Trigger::read),
            reach: object(l, "hits").map(Reach::read),
            when: Condition::read(l),
            assume: if let Some(a) = &assumption {
                if a.value == "on" {
                    Assume::On
                } else if a.value == "off" {
                    Assume::Off
                } else {
                    Assume::No
                }
            } else {
                Assume::No
            },
            assumption,
            duration: opt(l, "duration"),
            max_stacks: opt(l, "maxStacks"),
            per_stack: yes(l, "perStack"),
            at_stacks: opt(l, "atStacks"),
            cadence: number(l, "cadence"),
            refresh: match word(l, "refresh").as_str() {
                "all" => Refresh::All,
                "each" => Refresh::Each,
                "extend" => Refresh::Extend,
                _ => Refresh::None,
            },
            start_stacks: number(l, "startStacks"),
            gain: opt(l, "stacksPerTrigger").unwrap_or(1.0),
            gain_by_field: by_field,
            from,
            chance: opt(l, "chance"),
            charges: opt(l, "charges"),
            consume,
            spent_by: object(l, "spentBy").map(Trigger::read),
            ramp,
            max_duration: opt(l, "maxDuration"),
            start_duration: number(l, "startDuration"),
            pauses_off_field: yes(l, "pausesOffField"),
            trigger_hit_benefits: if let Some(v) = l.get("triggerHitBenefits") { v.as_bool().unwrap_or(true) } else { true },
            one_by_one: word(l, "decay") == "oneStackPerDuration",
            clear_on: word(l, "clearOn"),
            on_screen: yes(l, "onStatScreen"),
            screen_only: is_screen_line(l),
            conditional: object(l, "condition").is_some(),
            modifiers: texts(l, "modifier"),
            modifier_on_target: word(l, "modifierOn") == "target",
            not_with: word(l, "notWith"),
            column_step: if let Some(c) = object(l, "columnStep") { word(c, "field") } else { String::new() },
            same_name_once: yes(l, "sameNameOnce"),
            other_stat: word(l, "otherStat"),
            estimate,
        }
    }
}

pub fn lines_of(list: Node<'_>) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    let it = list.elems();
    for l in it {
        out.push(Line::read(l, out.len()));
    }
    out
}
impl Line {
    pub fn is_windowed(&self) -> bool {
        self.trigger.is_some() || !self.modifiers.is_empty() || self.when.place != Place::None
    }

    pub fn is_stat_gated(&self) -> bool {
        if self.when.threshold.is_some() {
            return true;
        }
        if let Some(f) = &self.from { !f.name.is_empty() } else { false }
    }

    pub fn unit_receives(&self) -> bool {
        self.recipient == "allies" || (self.scope == Scope::Enemy && (self.bucket == Some(DEF_SHRED) || self.bucket == Some(RES_IGNORE)))
    }
}
