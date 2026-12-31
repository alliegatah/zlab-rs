# zlab-rs

zenless zone zero loadout optimiser for the CLI and browser. it compares builds on a set of defined inputs.<br>
the lab core runs in browser on [analytics.moe](https://zzz.analytics.moe/tc).<br>
rust core compiles to CLI `lab` & webassembly.

# inputs
log `.json` obtainable from each run on analytics <br>
loadout `_loadout.json` <br>
game data <br>

# CLI
`full` = all detail we store including mindscapes and deadly assault buffs. <br>
`standalone` = all minus deadly assault buffs. <br>
`site` = site build omitting mindscapes and deadly assault buffs aswell as UI & other parsing. <br>
`.cargo/config.toml` enables `+simd128` on `wasm32` and `x86-64-v3` on `x86_64`. <br>

# browser
Clientside WASM + Web Worker. <br>
```cargo build --release --lib --target wasm32-unknown-unknown --no-default-features --features standalone```

# contributing

`cargo test`<br>
please read contributing.md & point your agent at agents.md if you are coding agentically.<br>
contributions must agree to AGPL 3.0 

`src/` — Rust scoring engine, parser, substat legality & optimiser, game data models, wasm bindings (`web.rs`), and CLI (`main.rs`). <br>
`data/` — game data json's. <br>
`js/` & `index.html` — for clientside browser, not analytics. <br>

### test only areas 
`tests/` — CI suite (`cargo test`). <br>
`examples/` — benchmarks and fuzz/parity harnesses (`agree`, `speed`, `exhaust`, `exhaust_subs`). <br>

Contributors — [alliegatah](https://github.com/alliegatah) and [KodieCalcs](https://github.com/KodieCalcs)

[Contributing](CONTRIBUTING.md) · [AGPL-3.0-only](LICENSE)

-# this tool is unaffiliated with cognosphere/hoyoverse
