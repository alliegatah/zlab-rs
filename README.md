# Loadout Lab

Re-prices a Zenless Zone Zero run on other gear or another Mindscape, with its own combat log as the fixed timeline, and
searches for the best build. It runs as a command-line program and, as WebAssembly, in the browser.

## Command line

```sh
cargo build --release
target/release/lab log.json log_loadout.json                                    # damage by Agent and Anomaly
target/release/lab log.json log_loadout.json --mindscape=M6                     # price a change to the first Agent
target/release/lab log.json log_loadout.json --agent=Kafka --engine="Weeping Gemini" --refine=R1 --four="Chaos Jazz"
target/release/lab log.json log_loadout.json --agent=Kafka --best               # best build for each W-Engine (--subs=crit, --subs=worn)
target/release/lab log.json log_loadout.json --agent=Kafka --boss=32300 --season=3.4.3   # in a Deadly Assault fight
```

Add `--json` for the full result, and `--data=FOLDER` when not running from this folder.
Without a loadout file, every attacker counts as the team.

The x86-64 build needs a processor with AVX2; change `.cargo/config.toml` for an older one.

## Page

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/loadout_lab.wasm lab.wasm
python -m http.server
```

`index.html` needs `page.js`, `lab.js`, `worker.js`, `lab.wasm` and `data/` beside it. Files stay in the browser.

## The search

`--best` and "Find the best builds" try every W-Engine of the Agent's Specialty with every 4-piece set, and find the
2-piece, main stats and substats for each. `--subs` says what may happen to the substats:

- `all` (the default) moves every roll. The three best 4-pieces of each W-Engine get a closer search.
- `crit` only splits CRIT Rate against CRIT DMG, as the site's optimiser does.
- `worn` leaves them.

Substats follow the site's standards (`subs.rs`):

- Each substat keeps 2 base rolls. The run's other rolls can move, 28 at most.
- A substat stops at 14 rolls, less 2 for each main stat of the same kind.
- One substat that matches a main stat gets 2 of those back when only two of CRIT Rate, CRIT DMG, ATK%, AP, HP% and DEF%
  have added rolls (24 at most between them), or when a flat substat has 6 or more added rolls.

What the search does not do:

- Gear that would change the timeline (Energy, Daze, Impact, Anomaly Buildup, Anomaly Mastery) is held as worn.
- W-Engines that are not worn are priced at R1 if S-rank, else R5 (Sol Exuvia too). Beta gear is only tried when worn.
- It does not try every build, so it can miss the best one by a little. `examples/exhaust.rs` and
  `examples/exhaust_subs.rs` measure by how much.

Every price goes through `strike.rs`, which works on several hits at once with vector instructions (`vector.rs`).
`session.rs` keeps what did not change between two builds, and `optimise.rs` is the search.

## Checking

`cargo test` runs the unit tests. Each script below runs this and the JavaScript Lab on the same battles
(`battle12_NAME.json` with `battle12_loadout.json`) and lists every value that differs:

```sh
node compare-price.js ../loadout-lab target/release/lab FOLDER_OF_LOGS [battle12]
```

| Script | Checks |
| --- | --- |
| `compare.js` | hits and totals, on real, edited and random logs |
| `compare-analysis.js` | Anomaly owners, buildup windows, stat screens |
| `compare-timelines.js` | Energy, Decibels, casts, buffs, Veils, field time |
| `compare-gear.js`, `compare-worn.js` | what W-Engines and Drive Discs gave each hit |
| `compare-price.js` | prices, notes and assumptions for random builds |
| `compare-conversions.js`, `compare-lineup.js`, `compare-identity.js` | stat conversions, gear line-ups, the model's self-check |
| `compare-fights.js` | Deadly Assault fights |
| `compare-optimise.js` | the search, against the site's (`SITE` is the site's folder, `../ZZZ` by default) |
| `compare-page.js` | the whole page, step by step |

`node compare-best.js target/release/lab FOLDER_OF_LOGS` checks that the page's search and the program's agree, and
`compare-legal.js` that the substat rule is the site's and that every best build keeps to it.
With `LOG LOADOUT` after `--`, `cargo run --release --example agree` checks the session against the full price on random
builds, `exhaust` and `exhaust_subs` check the search against every build, and `speed` times both.

## On the site

ZZZ Analytics runs its optimiser in this program: `site.rs` reads the gear, corrections and cut-off the site sends with a
stored run, and `hold.rs` keeps the kit conditions the site keeps. `lab_ask` in `web.rs` answers it.

## Left out

Only the site needs these: Bangboo, chart points, and the Deadly Assault buff tray with its custom buffs and exports.
Logs with `hits` as a plain list are not read.

[AGPL-3.0-only](LICENSE).
