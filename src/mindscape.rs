use crate::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    None,
    Line,
    Named,
    AnomalyCrit,
    ForcedCrit,
    SkillSwap,
    AddedBase,
    WindowChange,
    ValueLine,
    AbloomRatio,
    DisorderRatio,
    Kit,
    SheerLevel,
    DamageFactor,
    UbmDelta,
    WindDelta,
    ScaleTerm,
    BurnDuration,
    EmberScar,
    StunDmg,
    SpaceCap,
    Held,
    Level,
}

#[derive(Clone)]
pub struct Per {
    pub skill: usize,
    pub factor: f64,
    pub of: String,
}

#[derive(Clone)]
pub struct StunPart {
    pub name: String,
    pub name_below: String,
    pub stat: String,
    pub below: f64,
    pub at: f64,
    pub max_stacks: f64,
    pub debuff: String,
}

#[derive(Clone)]
pub struct MsArgs {
    pub name: String,
    pub also: String,
    pub names: Vec<String>,
    pub stat: String,
    pub stats: Vec<String>,
    pub field: String,
    pub read: String,
    pub column: usize,
    pub below: Option<f64>,
    pub at: Option<f64>,
    pub factor: f64,
    pub delta: f64,
    pub delta_by_patch: Vec<(String, f64)>,
    pub max_stacks: f64,
    pub seconds: f64,
    pub skill_ids: Option<Vec<usize>>,
    pub client_names: Vec<String>,
    pub at_m6: Vec<usize>,
    pub below_m6: Vec<usize>,
    pub up_factor: f64,
    pub down_factor: f64,
    pub up_estimate: bool,
    pub per: Vec<Per>,
    pub per_listed: bool,
    pub by_name: bool,
    pub up_unpriced: String,
    pub down_unpriced: String,
    pub measure_only: bool,
    pub whole: bool,
    pub own_term: bool,
    pub any_owner: bool,
    pub except_tag: String,
    pub only: Option<(Vec<String>, bool)>,
    pub keep: Option<Win>,
    pub by_value: Option<(Vec<usize>, f64, f64)>,
    pub logged: Option<(f64, f64)>,
    pub duration_at: (f64, f64),
    pub anchor: Option<(String, bool)>,
    pub anchor_ids: Option<Vec<usize>>,
    pub anchor_within: f64,
    pub prolong: bool,
    pub value_stat: String,
    pub value_rate: f64,
    pub not_with: Vec<String>,
    pub kits: Vec<String>,
    pub per_ap: Vec<f64>,
    pub ticks: Option<(usize, usize)>,
    pub sheer: Option<[f64; 6]>,
    pub from: f64,
    pub to: f64,
    pub cap_from: f64,
    pub cap_to: f64,
    pub veil: String,
    pub stun: StunPart,
    pub not_stunned: Option<StunPart>,
    pub shared_with: Vec<String>,
    pub window: Option<Win>,
    pub armed: Option<Armed>,
    pub taker: Class,
    pub after: Option<Pick>,
    pub hits: ArgHits,
}

#[derive(Clone)]
pub struct Armed {
    pub skill_ids: Vec<usize>,
    pub names: Vec<String>,
    pub every: usize,
}

#[derive(Clone)]
pub struct ArgHits {
    pub skill_ids: Option<Vec<usize>>,
    pub names: Vec<String>,
    pub clients: Vec<String>,
    pub index: Vec<usize>,
    pub during_stun: Option<bool>,
    pub anomaly: Vec<String>,
    pub tags: Vec<String>,
    pub attacker: String,
    pub mates: bool,
}

#[derive(Clone)]
pub struct MsLine {
    pub id: String,
    pub line: Line,
    pub shaped: Line,
    pub mode: Mode,
    pub recipe: String,
    pub has_value: bool,
    pub a: MsArgs,
    pub up: Vec<UpWindow>,
    pub up_given: bool,
    pub unsupported: String,
    pub kind: String,
    pub reach: String,
    pub anomaly: bool,
    pub needs_class: bool,
}

#[derive(Clone)]
pub struct MsLogName {
    pub names: Vec<String>,
    pub stats: Vec<String>,
    pub on_enemy: bool,
    pub raw: String,
}

#[derive(Clone)]
pub struct MsTime {
    pub label: String,
    pub short: String,
    pub kind: String,
}

#[derive(Clone)]
pub struct MsNewHit {
    pub label: String,
    pub short: Option<String>,
    pub price: NewPrice,
}

#[derive(Clone)]
pub struct MsLevel {
    pub label: String,
    pub no_damage: String,
    pub lines: Vec<MsLine>,
    pub log_names: Vec<MsLogName>,
    pub timeline: Vec<MsTime>,
    pub new_hits: Vec<MsNewHit>,
}

#[derive(Clone)]
pub struct SkillLevels {
    pub at: [usize; 7],
    pub skills: Map<usize, Vec<(usize, f64)>>,
    pub abloom: Vec<(String, Vec<(usize, f64)>)>,
}

#[derive(Clone)]
pub struct Mindscapes {
    pub name: String,
    pub levels: Vec<Option<MsLevel>>,
    pub skill: Option<SkillLevels>,
}

pub fn bare_name(s: &str) -> String {
    let mut t = s.trim().to_string();
    while let Some(b) = last_brackets(&t) {
        t = t[0..b.0].trim_end().to_string();
    }
    t.clone()
}
pub fn bare_names(s: &str) -> Vec<String> {
    s.split(" / ").filter(|&x| !bare_name(x).is_empty()).map(bare_name).collect::<Vec<_>>()
}
pub fn add_names(out: &mut Vec<String>, s: &str) {
    for x in bare_names(s) {
        if !out.iter().any(|it| it == &x) {
            out.push(x.clone());
        }
    }
}
fn event_name(ev: &str) -> String {
    let at = ev.find("_").unwrap_or(0);
    let mut rest = if at > 0 { ev[at + 1..ev.len()].to_string() } else { ev.to_string() };
    let cut = rest.find("_AttackProperty_").unwrap_or(rest.len());
    if cut < rest.len() {
        rest = format!("{} #{}", &rest[0..cut], &rest[cut + 16..rest.len()]);
    }
    rest.replace("_", " ")
}
fn some_ids(n: Node<'_>, key: &str) -> Option<Vec<usize>> {
    if n.get(key).is_some() { Some(ids(n, key)) } else { None }
}
fn column_of(n: Node<'_>) -> usize {
    match word(n, "column").as_str() {
        "attacker_stat_sources" => 1,
        "hit_modifier_sources" => 2,
        "target_stat_sources" => 3,
        _ => 0,
    }
}
impl StunPart {
    pub fn read(n: Node<'_>) -> StunPart {
        StunPart {
            name: word(n, "name"),
            name_below: word(n, "nameBelow"),
            stat: word(n, "stat"),
            below: number(n, "below"),
            at: number(n, "at"),
            max_stacks: number(n, "maxStacks"),
            debuff: word(n, "debuff"),
        }
    }
}

impl ArgHits {
    pub fn read(n: Option<Node<'_>>) -> ArgHits {
        let mut out = ArgHits {
            skill_ids: None,
            names: Vec::new(),
            clients: Vec::new(),
            index: Vec::new(),
            during_stun: None,
            anomaly: Vec::new(),
            tags: Vec::new(),
            attacker: String::new(),
            mates: false,
        };
        let Some(h) = n else {
            return out;
        };
        out.skill_ids = some_ids(h, "skillIds");
        out.clients = texts(h, "clientNames");
        out.names = out.clients.clone();
        for e in texts(h, "animEvents") {
            out.names.push(event_name(&e));
        }
        out.index = ids(h, "hitIndex");
        if let Some(v) = h.get("duringStun") {
            out.during_stun = v.as_bool();
        }
        out.anomaly = Reach::read(h).anomaly;
        out.tags = texts(h, "tags");
        out.attacker = word(h, "attacker");
        out.mates = yes(h, "mates");
        out
    }
}

fn two_of(n: Node<'_>, a: &str, b: &str) -> (f64, f64) {
    (number(n, a), number(n, b))
}
fn at_index(list: &[f64], i: usize) -> f64 {
    if i < list.len() { list[i] } else { 0.0 }
}
pub fn numbers(n: Node<'_>, key: &str) -> Vec<f64> {
    texts(n, key).into_iter().map(|s| parse_number(&s).unwrap_or(0.0)).collect::<Vec<_>>()
}
impl MsArgs {
    pub fn read(a: Node<'_>) -> MsArgs {
        let mut per: Vec<Per> = Vec::new();
        let mut listed = false;
        if let Some(p) = a.get("addPerHit") {
            if p.is_array() {
                listed = true;
                let it = p.elems();
                for x in it {
                    per.push(Per { skill: number_of(x, "skillId"), factor: number(x, "factor"), of: word(x, "of") });
                }
            } else {
                per.push(Per { skill: number_of(p, "skillId"), factor: number(p, "factor"), of: word(p, "of") });
            }
        }
        let mut by_patch: Vec<(String, f64)> = Vec::new();
        if let Some(m) = object(a, "loggedDeltaByPatch") {
            let it = m.fields();
            for f in it {
                by_patch.push((f.key(), f.value.as_f64().unwrap_or(0.0)));
            }
        }
        let mut per_ap: Vec<f64> = Vec::new();
        if let Some(m) = object(a, "perAp") {
            let it = m.fields();
            for f in it {
                if let Some(v) = f.value.as_f64()
                    && v > 0.0
                {
                    per_ap.push(v);
                }
            }
        }
        let mut sheer: Option<[f64; 6]> = None;
        if let Some(s) = object(a, "sheer") {
            let rate = numbers(s, "rate");
            let cap = numbers(s, "cap");
            sheer = Some([number(s, "flat"), number(s, "per"), at_index(&rate, 0), at_index(&rate, 1), at_index(&cap, 0), at_index(&cap, 1)]);
        }
        let value_from = object(a, "valueFrom");
        let mut anchor: Option<(String, bool)> = None;
        if let Some(x) = object(a, "anchor")
            && !word(x, "spans").is_empty()
        {
            anchor = Some((word(x, "spans"), word(x, "at") == "start"));
        }
        let mut armed: Option<Armed> = None;
        if let Some(x) = object(a, "armedBy") {
            let h = ArgHits::read(Some(x));
            armed = Some(Armed { skill_ids: ids(x, "skillIds"), names: h.names.clone(), every: number(x, "every").max(1.0) as usize });
        }
        let mut only: Option<(Vec<String>, bool)> = None;
        if let Some(x) = object(a, "onlyHits") {
            only = Some((texts(x, "clientNames"), yes(x, "duringStun")));
        }
        let mut by_value: Option<(Vec<usize>, f64, f64)> = None;
        if let Some(x) = object(a, "byValue") {
            by_value = Some((ids(x, "skillIds"), number(x, "band"), number(x, "bands")));
        }
        let mut logged: Option<(f64, f64)> = None;
        if let Some(x) = object(a, "logged") {
            logged = Some(two_of(x, "below", "atOrAbove"));
        }
        let mut ticks: Option<(usize, usize)> = None;
        if let Some(x) = object(a, "ticks") {
            ticks = Some((number(x, "below") as usize, number(x, "at") as usize));
        }
        let within = number(a, "anchorWithinSec");
        MsArgs {
            name: word(a, "name"),
            also: word(a, "alsoName"),
            names: texts(a, "names"),
            stat: word(a, "stat"),
            stats: texts(a, "stats"),
            field: word(a, "field"),
            read: word(a, "read"),
            column: column_of(a),
            below: opt(a, "below"),
            at: opt(a, "at"),
            factor: number(a, "factor"),
            delta: number(a, "delta"),
            delta_by_patch: by_patch,
            max_stacks: number(a, "maxStacks"),
            seconds: number(a, "seconds"),
            skill_ids: some_ids(a, "skillIds"),
            client_names: texts(a, "clientNames"),
            at_m6: ids(a, "atM6"),
            below_m6: ids(a, "belowM6"),
            up_factor: number(a, "upDamageFactor"),
            down_factor: number(a, "downDamageFactor"),
            up_estimate: yes(a, "upIsEstimate"),
            per,
            per_listed: listed,
            by_name: yes(a, "byName"),
            up_unpriced: word(a, "upUnpriced"),
            down_unpriced: word(a, "downUnpriced"),
            measure_only: yes(a, "measureOnly"),
            whole: yes(a, "wholeLogged"),
            own_term: yes(a, "ownTerm"),
            any_owner: yes(a, "anyOwner"),
            except_tag: word(a, "exceptTag"),
            only,
            keep: object(a, "keepWindow").map(Win::read),
            by_value,
            logged,
            duration_at: if let Some(d) = object(a, "durationAt") { two_of(d, "below", "atOrAbove") } else { (0.0, 0.0) },
            anchor,
            anchor_ids: some_ids(a, "anchorSkillIds"),
            anchor_within: if within == 0.0 { 0.1 } else { within },
            prolong: word(a, "stacking") == "Prolong",
            value_stat: if let Some(v) = value_from { word(v, "stat") } else { String::new() },
            value_rate: if let Some(v) = value_from { number(v, "rate") } else { 0.0 },
            not_with: texts(a, "notWith"),
            kits: texts(a, "pricedByKit"),
            per_ap,
            ticks,
            sheer,
            from: number(a, "from"),
            to: number(a, "to"),
            cap_from: number(a, "capFrom"),
            cap_to: number(a, "capTo"),
            veil: word(a, "veil"),
            stun: StunPart::read(a),
            not_stunned: object(a, "notStunned").map(StunPart::read),
            shared_with: texts(a, "sharedWith"),
            window: object(a, "window").map(Win::read),
            armed,
            taker: if let Some(t) = object(a, "recipient") { Class::any_case(&word(t, "specialty")) } else { Class::Unset },
            after: object(a, "upAfter").map(Pick::read),
            hits: ArgHits::read(object(a, "hits")),
        }
    }
}

fn number_of(n: Node<'_>, key: &str) -> usize {
    let list = ids(n, key);
    if list.is_empty() { 0 } else { list[0] }
}
pub fn timeline_kind(stat: &str) -> &'static str {
    match stat {
        "daze" | "impact" | "impactPct" => "daze",
        "er" | "energy" => "energy",
        "buildup" | "am" | "amPct" => "buildup",
        "decibels" | "other" => "other",
        _ => "",
    }
}
pub fn given(args: Option<Node<'_>>, key: &str) -> bool {
    if let Some(a) = args { present(a, key) } else { false }
}
fn mode_of(l: Node<'_>, line: &Line, has_value: bool, recipe: &str, unsupported: bool, levels: bool) -> Mode {
    let priced = line.bucket.is_some();
    let args = object(l, "recipeArgs");
    let has_args = args.is_some();
    let a = args.unwrap_or(l);
    match recipe {
        "burnDuration" => {
            return Mode::BurnDuration;
        }
        "emberScar" => {
            return Mode::EmberScar;
        }
        "abloomRatio" => {
            return if has_args && (word(a, "read") == "mv" || word(a, "read") == "mvPerLiveAp") { Mode::AbloomRatio } else { Mode::None };
        }
        "skillIds" => {
            if given(args, "atM6") && given(args, "belowM6") {
                return Mode::SkillSwap;
            }
            if given(args, "addPerHit") {
                return Mode::AddedBase;
            }
            if given(args, "forcedCrit") {
                return Mode::ForcedCrit;
            }
            return if has_value && priced { Mode::Line } else { Mode::None };
        }
        "namedOnHits" => {
            if given(args, "addPerHit") || given(args, "byName") {
                return Mode::AddedBase;
            }
            if given(args, "forcedCrit") {
                return Mode::ForcedCrit;
            }
            if given(args, "durationAt") && (given(args, "anchor") || given(args, "anchorSkillIds")) {
                return Mode::WindowChange;
            }
            if given(args, "valueFrom") && priced {
                return Mode::ValueLine;
            }
            return if given(args, "name") && has_value && priced && !unsupported { Mode::Named } else { Mode::None };
        }
        "scaleLogged" => {
            let field = if has_args { word(a, "field") } else { String::new() };
            let factor = has_args && number(a, "factor") > 0.0;
            let delta = has_args && number(a, "delta") != 0.0;
            let ends = given(args, "below") && given(args, "at");
            if given(args, "addPerHit") {
                return Mode::AddedBase;
            }
            if ends && word(a, "read") == "mv" && given(args, "skillIds") {
                return Mode::AbloomRatio;
            }
            if field == "disorder_ratio" && ends && given(args, "anchorSkillIds") {
                return Mode::DisorderRatio;
            }
            if given(args, "pricedByKit") {
                return Mode::Kit;
            }
            if field == "sheer_force" && given(args, "sheer") && given(args, "from") && given(args, "to") {
                return Mode::SheerLevel;
            }
            if field == "damage" && factor {
                return Mode::DamageFactor;
            }
            if field == "unnamed_bonus_multiplier" && delta {
                return Mode::UbmDelta;
            }
            if field == "windswept_taken_multiplier" && delta {
                return Mode::WindDelta;
            }
            return if given(args, "name") && (factor || delta) { Mode::ScaleTerm } else { Mode::None };
        }
        "stunDmg" => {
            let field = if has_args { word(a, "field") } else { String::new() };
            if field == "stun_multiplier" {
                return Mode::StunDmg;
            }
            return if field == "space_damage_multiplier" && given(args, "capFrom") && given(args, "capTo") && given(args, "veil") {
                Mode::SpaceCap
            } else {
                Mode::None
            };
        }
        _ => {}
    }
    if !timeline_kind(&line.stat).is_empty() && !priced {
        return Mode::Held;
    }
    if !has_value {
        if recipe == "skillLevel" {
            return if levels { Mode::Level } else { Mode::None };
        }
        return if recipe == "heldAsPlayed" { Mode::Held } else { Mode::None };
    }
    if line.stat == "critDmg"
        && let Some(r) = &line.reach
        && !r.anomaly.is_empty()
        && !r.direct
    {
        return Mode::AnomalyCrit;
    }
    if unsupported {
        return Mode::None;
    }
    if priced { Mode::Line } else { Mode::None }
}
fn reach_text(l: Node<'_>) -> String {
    let mut hits = object(l, "hits");
    if hits.is_none()
        && let Some(a) = object(l, "recipeArgs")
    {
        hits = object(a, "hits");
    }
    let Some(h) = hits else {
        return String::new();
    };
    let mut out: Vec<String> = Vec::new();
    let it = h.fields();
    for f in it {
        let key = f.key();
        if let Some(b) = f.value.as_bool() {
            if b {
                out.push(key);
            }
            continue;
        }
        if f.value.is_null() {
            continue;
        }
        let mut list = texts(h, &key).join(" / ");
        if let Some(n) = f.value.as_f64() {
            list = plain(n);
        }
        out.push(if key == "where" { list.clone() } else { format!("{key} {list}") });
    }
    out.join(", ")
}
impl MsLine {
    pub fn read(l: Node<'_>, none: Node<'_>, levels: bool) -> MsLine {
        let line = Line::read(l, 0);
        let recipe = word(l, "recipe");
        let unsupported = word(l, "unsupported");
        let has_value = opt(l, "value").is_some();
        let mode = mode_of(l, &line, has_value, &recipe, present(l, "unsupported"), levels);
        let args = object(l, "recipeArgs");
        let a = MsArgs::read(args.unwrap_or(none));
        let mut shaped = line.clone();
        if recipe == "skillIds" {
            let mut to = if let Some(x) = args { word(x, "appliesTo") } else { String::new() };
            if to.is_empty() {
                to = "hits".to_string();
            }
            let mut list = a.skill_ids.clone();
            let _given = list.is_some();
            if list.is_none()
                && let Some(r) = &line.reach
                && !r.skill_ids.is_empty()
            {
                list = Some(r.skill_ids.clone());
            }
            if to.contains("hits")
                && let Some(x) = &list
            {
                let mut r = shaped.reach.clone().unwrap_or_else(Reach::none);
                r.skill_ids = x.to_vec();
                shaped.reach = Some(r);
            }
            if to.contains("trigger")
                && let Some(t) = &shaped.trigger
                && let Some(x) = &list
            {
                let mut next = t.clone();
                next.skill_ids = x.to_vec();
                shaped.trigger = Some(next);
            }
            if let Some(x) = args
                && yes(x, "onlyDuringStun")
            {
                let mut r = shaped.reach.clone().unwrap_or_else(Reach::none);
                r.during_stun = Some(true);
                shaped.reach = Some(r);
            }
        }
        let mut up: Vec<UpWindow> = Vec::new();
        let mut up_given = false;
        if let Some(x) = args {
            up_given = present(x, "upWindow");
            if let Some(w) = object(x, "upWindow")
                && (word(w, "stat") == "Backstab" || present(w, "line") || present(w, "where") || present(w, "stacks"))
            {
                up.push(UpWindow::read(&line, w, None));
            }
        }
        let kind = timeline_kind(&line.stat);
        MsLine {
            id: word(l, "id"),
            mode,
            recipe,
            has_value,
            a,
            up,
            up_given,
            unsupported,
            kind: if kind.is_empty() { "other".to_string() } else { kind.to_string() },
            reach: reach_text(l),
            anomaly: if let Some(r) = &line.reach { !r.anomaly.is_empty() } else { false },
            needs_class: line.when.class != Class::Unset,
            line,
            shaped,
        }
    }
}

impl Reach {
    pub fn none() -> Reach {
        Reach {
            direct: false,
            skills: None,
            skill_ids: Vec::new(),
            client_name: String::new(),
            client_names: Vec::new(),
            tags: Vec::new(),
            not_tags: Vec::new(),
            during_stun: None,
            backstab: false,
            anomaly: Vec::new(),
            disorder_by: None,
            elements: Vec::new(),
            wearer_element: false,
            element_listed: false,
        }
    }
}

fn by_level(n: Node<'_>, key: &str) -> Vec<(usize, f64)> {
    let mut out: Vec<(usize, f64)> = Vec::new();
    if let Some(m) = object(n, key) {
        let it = m.fields();
        for f in it {
            out.push((parse_count(&f.key()).unwrap_or(0), f.value.as_f64().unwrap_or(0.0)));
        }
    }
    out
}
pub fn at_level(list: &[(usize, f64)], level: usize) -> f64 {
    for &x in list {
        if x.0 == level {
            return x.1;
        }
    }
    0.0
}
impl SkillLevels {
    pub fn read(n: Node<'_>) -> Option<SkillLevels> {
        let at = object(n, "levelAt")?;
        let mut out = SkillLevels { at: [0; 7], skills: Map::default(), abloom: Vec::new() };
        for k in 0..7 {
            out.at[k] = number(at, &format!("{k}")) as usize;
        }
        if let Some(list) = n.get("skills") {
            let it = list.elems();
            for s in it {
                out.skills.insert(number_of(s, "skillId"), by_level(s, "mvPct"));
            }
        }
        if let Some(list) = n.get("abloom") {
            let it = list.elems();
            for s in it {
                if object(s, "ratio").is_some() {
                    out.abloom.push((word(s, "tag"), by_level(s, "ratio")));
                }
            }
        }
        Some(out)
    }
}

impl MsLevel {
    pub fn read(n: Node<'_>, none: Node<'_>, levels: bool) -> MsLevel {
        let mut out = MsLevel {
            label: word(n, "label"),
            no_damage: word(n, "noDamage"),
            lines: Vec::new(),
            log_names: Vec::new(),
            timeline: Vec::new(),
            new_hits: Vec::new(),
        };
        if let Some(list) = n.get("lines") {
            let it = list.elems();
            for l in it {
                out.lines.push(MsLine::read(l, none, levels));
            }
        }
        if let Some(list) = n.get("logNames") {
            let it = list.elems();
            for l in it {
                let raw = word(l, "name");
                out.log_names.push(MsLogName { names: bare_names(&raw), stats: texts(l, "stats"), on_enemy: word(l, "to") == "enemy", raw: raw.clone() });
            }
        }
        if let Some(list) = n.get("timeline") {
            let it = list.elems();
            for t in it {
                let kind = timeline_kind(&word(t, "stat"));
                let label = word(t, "label");
                let short = word(t, "short");
                out.timeline.push(MsTime {
                    short: if short.is_empty() { label.clone() } else { short.clone() },
                    label: label.clone(),
                    kind: if kind.is_empty() { "other".to_string() } else { kind.to_string() },
                });
            }
        }
        if let Some(list) = n.get("newHits") {
            let it = list.elems();
            for x in it {
                let short = word(x, "short");
                out.new_hits.push(MsNewHit {
                    label: word(x, "label"),
                    short: if short.is_empty() { None } else { Some(short.clone()) },
                    price: NewPrice::read(object(x, "price")),
                });
            }
        }
        out
    }
}

impl Mindscapes {
    pub fn read(n: Node<'_>, none: Node<'_>) -> Mindscapes {
        let mut skill: Option<SkillLevels> = None;
        if let Some(s) = object(n, "skillLevel") {
            skill = SkillLevels::read(s);
        }
        let mut levels: Vec<Option<MsLevel>> = vec![None];
        let list = object(n, "mindscapes");
        for k in 1..7 {
            let mut level: Option<MsLevel> = None;
            if let Some(m) = list
                && let Some(x) = object(m, &format!("{k}"))
            {
                level = Some(MsLevel::read(x, none, skill.is_some()));
            }
            levels.push(level);
        }
        Mindscapes { name: word(n, "name"), levels, skill }
    }

    pub fn between(&self, from: usize, to: usize) -> Vec<usize> {
        (from.min(to) + 1..from.max(to) + 1).filter(|&k| self.levels[k].is_some()).collect::<Vec<_>>()
    }
}
