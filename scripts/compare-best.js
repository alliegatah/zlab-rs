'use strict';

const fs = require('node:fs');
const path = require('node:path');
const ROOT = path.dirname(__dirname);
const { execFileSync } = require('node:child_process');

const [exe, logDir] = process.argv.slice(2, 4).map((p) => path.resolve(p));
const only = process.argv[4];
const SUBS = ['worn', 'crit', 'all'];
const DATA = [...fs.readFileSync(path.join(ROOT, 'js', 'page.js'), 'utf8').match(/const DATA = \[(.*)\]/)[1].matchAll(/'([^']+)'/g)].map((m) => m[1]);

require('../js/lab.js');

(async () => {
  const program = await WebAssembly.compile(fs.readFileSync(path.join(ROOT, 'lab.wasm')));
  const call = openLab(program, DATA.map((name) => [Buffer.from(name), fs.readFileSync(path.join(ROOT, 'data', `${name}.json`))]));
  let wrong = 0;
  for (const name of fs.readdirSync(logDir).filter((f) => /^battle\d+_(?!loadout).*\.json$/.test(f) && (!only || f.startsWith(only)))) {
    const files = [name, name.replace(/_.*/, '_loadout.json')].map((f) => path.join(logDir, f));
    const { agents } = call('lab_open', files.map((f) => fs.readFileSync(f)));
    for (const agent of agents) {
      const who = Buffer.from(agent);
      const v = call('lab_view', [who], 1, 0, 0, 0, 0, 0);
      for (const subs of [1, 2]) {
        const rows = [];
        let engines = 1;
        let tried = 0;
        let longest = 0;
        const start = performance.now();
        for (let k = 0; k < engines; k += 1) {
          const t = performance.now();
          const found = call('lab_best', [who], v.mindscape, v.engine, v.refine, v.four, v.two, subs, k);
          longest = Math.max(longest, performance.now() - t);
          engines = found.engines;
          tried += found.tried;
          rows.push(...found.rows);
        }
        const ms = performance.now() - start;
        const cli = JSON.parse(execFileSync(exe, [...files, `--agent=${agent}`, '--best', `--subs=${SUBS[subs]}`, '--json'], { cwd: ROOT, encoding: 'utf8' }));
        const text = (list) => JSON.stringify(list.map(({ value, ...r }) => ({ ...r, value: value.toPrecision(12) })).sort((a, b) => (a.engine < b.engine ? -1 : 1)));
        const same = text(rows) === text(cli.rows) && tried === cli.tried;
        wrong += same ? 0 : 1;
        console.log(`${name.replace(/_.*/, '')} ${agent}, ${SUBS[subs]} substats: ${engines} W-Engines, ${tried} builds, ${Math.round(ms)} ms in WebAssembly, longest step ${Math.round(longest)} ms${same ? '' : ', DIFFERENT'}`);
      }
    }
  }
  console.log(`${wrong} different`);
  process.exitCode = wrong ? 1 : 0;
})();
