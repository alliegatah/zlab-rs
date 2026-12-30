use loadout_lab::*;
use std::process::ExitCode;

const USAGE: &str = "usage: lab COMBAT_LOG.json [LOADOUT.json] [--json] [--agent=NAME] [--mindscape=M6] [--engine=NAME] [--refine=R5] [--four=SET] [--two=SET] [--best --subs=all|crit|worn] [--boss=ID --season=ID] [--data=FOLDER]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let files: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    if files.is_empty() || files.len() > 3 {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let why = match run(&args, &files) {
        Ok(text) => {
            print!("{text}");
            return ExitCode::SUCCESS;
        }
        Err(Fault::NotALog(why)) => why,
        Err(Fault::Json) => "not valid JSON".to_string(),
        Err(Fault::File(path)) => format!("cannot read {path}"),
    };
    eprintln!("lab: {why}");
    ExitCode::FAILURE
}

fn read(path: &str) -> Result<Doc, Fault> {
    Doc::parse(&read_file(path)?)
}

fn run(args: &[String], files: &[&String]) -> Result<String, Fault> {
    let has = |name: &str| args.iter().any(|a| a == name);
    let given = option(args, "data");
    let folder = if given.is_empty() { "data" } else { given.as_str() };
    let log = read(files[0])?;
    if has("--legal") {
        return Ok(probe_legal(log.root()));
    }
    if files.len() < 2 || !(has("--analysis") || has("--best") || asks_page(args)) {
        let loadout = files.get(1).map(|f| read(f)).transpose()?;
        let names = Names::new();
        let crew = loadout.as_ref().map(|l| Crew::named(log.root(), l.root(), &names)).transpose()?;
        let report = Report::build(log.root(), crew.as_ref(), &names)?;
        return Ok(if has("--json") { encode(&report) } else { report.table() });
    }
    let loadout = read(files[1])?;
    let mut registry = Registry::load(folder)?;
    let mut analysis = Analysis::build(&registry, log.root(), loadout.root())?;
    let asked = files.get(2).map(|f| read(f)).transpose()?;
    if let Some(asked) = &asked
        && has("--fights")
    {
        return probe_da(loadout.root(), log.root(), &registry, &DaData::load(folder)?, asked.root(), &option(args, "day"));
    }
    if args.iter().any(|a| a.starts_with("--boss=")) {
        let number = |name: &str| parse_number(&option(args, name));
        let ask = DaAsk {
            season: option(args, "season"),
            boss: option(args, "boss"),
            card: option(args, "card"),
            stall: number("stall").unwrap_or(0.0),
            stacks: number("stacks").filter(|n| *n >= 0.0),
            ..Default::default()
        };
        let day = option(args, "day");
        let fight = analysis.fight(&registry, &DaData::load(folder)?, &ask, &if day.is_empty() { today() } else { day }, &None);
        analysis.enter(&fight);
    }
    if let Some(asked) = &asked
        && has("--price")
    {
        if has("--no-kits") {
            registry.kits = Map::default();
        }
        if has("--no-mindscapes") {
            registry.mindscapes = Map::default();
        }
        let target = option(args, "patch");
        if target.is_empty() {
            registry.patches = Patches::default();
        }
        return Ok(if has("--conversions") {
            probe_conversions(analysis, registry, asked.root())
        } else if has("--identity") {
            probe_identity(analysis, registry, &target)
        } else if has("--climb") {
            probe_climb(analysis, registry, asked.root(), &target)
        } else if has("--lineup") {
            probe_lineup(analysis, registry, asked.root(), &target)
        } else {
            probe_price(analysis, registry, asked.root(), &target)
        });
    }
    if has("--best") || asks_page(args) {
        let lab = Lab::open(analysis, registry);
        let (n, picks) = lab.asked(args)?;
        if has("--best") {
            let subs = match option(args, "subs").as_str() {
                "worn" => Subs::Worn,
                "crit" => Subs::Crit,
                "" | "all" => Subs::All,
                other => return Err(Fault::NotALog(format!("--subs is all, crit or worn, not {other}"))),
            };
            let best = lab.best(n, picks, subs, None);
            return Ok(if has("--json") { encode(&best) } else { best.table() });
        }
        let view = lab.view(n, picks);
        return Ok(if has("--json") { encode(&view) } else { view.table() });
    }
    Ok(if has("--worn") {
        analysis.probe_worn(&registry)
    } else if has("--gear") {
        analysis.probe_gear(&registry)
    } else if has("--team") {
        analysis.probe_team()
    } else {
        analysis.probe(&analysis.report.game_version)
    })
}

fn today() -> String {
    let days = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86400) as i64 + 719468;
    let era = days / 146097;
    let doe = days - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{month:02}-{:02}", yoe + era * 400 + i64::from(month <= 2), doy - (153 * mp + 2) / 5 + 1)
}
