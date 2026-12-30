'use strict';

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const ROOT = path.dirname(__dirname);
const { execFileSync } = require('node:child_process');

const [labDir, exe, logDir] = process.argv.slice(2, 5).map((p) => path.resolve(p));
const only = process.argv[5];

const BUCKETS = ['atkPct', 'flatAtk', 'hpPct', 'flatHp', 'defPct', 'flatDef', 'critRate', 'anomDmg', 'critDmg', 'penRatio', 'flatPen', 'resIgnore',
  'defShred', 'ap', 'dmgBonus', 'sheerPct', 'flatSheer', 'laceration', 'sharp', 'disorderDmg', 'windTaken', 'lnScale', 'anomCritDmg'];

const SOURCES = ['attacker_stat_sources', 'hit_modifier_sources', 'target_stat_sources'];
function dropColumns(log, names) {
  Object.values(log).forEach((t) => {
    if (!t || !Array.isArray(t.columns) || !Array.isArray(t.rows)) return;
    names.forEach((n) => {
      const at = t.columns.indexOf(n);
      if (at < 0) return;
      t.columns.splice(at, 1);
      t.rows.forEach((r) => { if (Array.isArray(r)) r.splice(at, 1); });
    });
  });
}

const CASES = {
  'as logged': () => {},
  'no buff names': (log) => dropColumns(log, SOURCES),
  'no buff names or stretches': (log) => { dropColumns(log, SOURCES); delete log.buffSpans; }
};

function playedAt(loadout, level) {
  loadout.avatars.forEach((a) => { a.mindscape = { level }; });
}

async function openLab(names, keepPatches) {
  const read = fs.readFileSync;
  fs.readFileSync = function (file, ...rest) {
    const text = read.call(fs, file, ...rest);
    return String(file).endsWith('loadout-model.js') && typeof text === 'string'
      ? text.replace('  return {\n    buildAnalysis,', `  return {\n    inside: { ${names.join(', ')} },\n    buildAnalysis,`) : text;
  };
  const { loadLab } = require(path.join(labDir, 'lab.js'));
  const lab = await loadLab();
  fs.readFileSync = read;
  if (!keepPatches) lab.registry.patches = null;
  if (!lab.LoadoutModel.inside) throw new Error('could not open the model');
  return lab;
}

const near = (a, b) => (a == null || b == null ? a == b : typeof a === 'number' && typeof b === 'number' ? Math.abs(a - b) <= 1e-8 * Math.max(1, Math.abs(a)) : a === b);

const sums = (b) => BUCKETS.map((k, i) => [i, (b[k] || []).reduce((s, v) => s + (v || 0), 0), (b[k] || []).reduce((s, v, j) => s + (v || 0) * (j + 1), 0)])
  .filter((x) => Math.abs(x[1]) > 1e-9 || Math.abs(x[2]) > 1e-9);

function differs(want, have, at, out) {
  if (Array.isArray(want) || Array.isArray(have)) {
    const a = want || [];
    const b = have || [];
    if (a.length !== b.length) { out.push(`${at}: ${JSON.stringify(a).slice(0, 900)} <> ${JSON.stringify(b).slice(0, 900)}`); return 1; }
    return a.reduce((n, x, i) => n + differs(x, b[i], `${at}[${i}]`, out), 0);
  }
  if (want && typeof want === 'object') return Object.keys(want).reduce((n, k) => n + differs(want[k], have && have[k], `${at}.${k}`, out), 0);
  if (!near(want, have)) out.push(`${at}: ${JSON.stringify(want)} <> ${JSON.stringify(have)}`);
  return 1;
}

function teamCases(labDir, name, extra) {
  const { applyTeamFixture } = require('./team-fixtures.js');
  const ids = Object.keys(JSON.parse(fs.readFileSync(path.join(labDir, 'data', 'mindscape-effects.json'), 'utf8')).agents).map(Number);
  const at = Number(process.env.PART);
  const seed = Number(process.env.TEAM_FIXTURE);
  const out = {};
  if (process.env.TEAM) {
    const team = process.env.TEAM.split(' ').map(Number);
    return { [`as ${team.join(' ')}`]: (log, loadout) => { applyTeamFixture(labDir, log, loadout, team, seed * 100 + at); if (process.env.VERSION) log.gameVersion = process.env.VERSION; if (extra) extra(log); } };
  }
  for (let g = at; g * 3 < ids.length; g += 10) {
    const team = [0, 1, 2].map((k) => ids[(g * 3 + k * (1 + seed) + seed) % ids.length]);
    if (name.startsWith('battle22')) return out;
    out[`as ${team.join(' ')}`] = (log, loadout) => applyTeamFixture(labDir, log, loadout, team, seed * 100 + g);
  }
  return out;
}

async function run({ names = [], flags, expected, cases = CASES, limit = 25, keepPatches = false, input = null, made: madeData = null, tidy = (x) => x }) {
  const lab = await openLab(names, keepPatches);
  const { gear } = lab.registry;
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'lab-'));
  const made = path.join(tmp, 'log.json');
  let compared = 0;
  let filled = 0;
  const wrong = [];
  for (const name of fs.readdirSync(logDir).filter((f) => /^battle\d+_(?!loadout).*\.json$/.test(f) && (!only || f.startsWith(only)))) {
    const loadoutFile = path.join(logDir, name.replace(/_.*/, '_loadout.json'));
    if (!fs.existsSync(loadoutFile)) continue;
    const played = path.join(tmp, 'loadout.json');
    const wanted = process.env.TEAM_FIXTURE ? teamCases(labDir, name, cases[process.env.EXTRA]) : cases;
    for (const [label, change] of Object.entries(wanted)) {
      const log = JSON.parse(fs.readFileSync(path.join(logDir, name), 'utf8'));
      const loadout = JSON.parse(fs.readFileSync(loadoutFile, 'utf8'));
      if (process.env.PLAYED) playedAt(loadout, Number(process.env.PLAYED));
      change(log, loadout);
      fs.writeFileSync(played, JSON.stringify(loadout));
      fs.writeFileSync(made, JSON.stringify(log));
      let a = lab.analyse(log, loadout);
      const moved = [];
      if (process.env.FIGHT) {
        const [seasonId, bossId, stacks, stallSec] = process.env.FIGHT.split(' ');
        a = lab.LoadoutModel.withDa(a, lab.ParseDaBuffs.transformHits(a.run, a.model, { seasonId, bossId, stacks: stacks == null ? null : Number(stacks), stallSec: Number(stallSec) || 0 }));
        moved.push(`--season=${seasonId}`, `--boss=${bossId}`, ...(stacks == null ? [] : [`--stacks=${stacks}`]), `--stall=${Number(stallSec) || 0}`);
      }
      let cwd = ROOT;
      const files = madeData ? madeData(lab, a) : {};
      if (process.env.PATCH_FIXTURE) {
        lab.registry.gear = { ...gear };
        lab.registry.patches = require('./patch-fixtures.js').buildPatchFixture(lab, a, Number(process.env.PATCH_FIXTURE));
        files.patches = lab.registry.patches;
      }
      if (Object.keys(files).length) {
        cwd = tmp;
        fs.mkdirSync(path.join(tmp, 'data'), { recursive: true });
        fs.readdirSync(path.join(ROOT, 'data')).forEach((f) => fs.copyFileSync(path.join(ROOT, 'data', f), path.join(tmp, 'data', f)));
        Object.entries(files).forEach(([f, x]) => fs.writeFileSync(path.join(tmp, 'data', `${f}.json`), JSON.stringify(x)));
      }
      const asked = path.join(tmp, 'asked.json');
      const extra = input ? input(lab, a) : null;
      if (input) fs.writeFileSync(asked, JSON.stringify(extra));
      const rust = JSON.parse(execFileSync(exe, [made, played, ...(input ? [asked] : []), ...flags, ...moved], { encoding: 'utf8', maxBuffer: 1 << 30, cwd })).map(tidy);
      if (process.env.PEEK) rust.slice(0, 40).forEach((x) => console.log(x.key, Math.round(x.baseline), Math.round(x.total), x.unread.length, x.assumed.length));
      const js = JSON.parse(JSON.stringify(await expected(lab, a, extra)));
      const byKey = new Map(rust.map((x) => [x.key, x]));
      if (js.length !== rust.length) wrong.push(`${label}: ${js.length} rows, Rust has ${rust.length}`);
      js.forEach((w) => {
        const out = [];
        compared += differs(w, byKey.get(w.key), '', out);
        filled += JSON.stringify(w).length > 60 ? 1 : 0;
        if (out.length) wrong.push(`${name} (${label}) ${w.key}\n   ${out.slice(0, 6).join('\n   ')}`);
      });
    }
  }
  ['log.json', 'loadout.json', 'asked.json'].map((f) => path.join(tmp, f)).filter((f) => fs.existsSync(f)).forEach((f) => fs.unlinkSync(f));
  if (fs.existsSync(path.join(tmp, 'data'))) {
    fs.readdirSync(path.join(tmp, 'data')).forEach((f) => fs.unlinkSync(path.join(tmp, 'data', f)));
    fs.rmdirSync(path.join(tmp, 'data'));
  }
  fs.rmdirSync(tmp);
  wrong.slice(0, limit).forEach((w) => console.log(w));
  console.log(`${compared} values compared, ${filled} rows filled, ${wrong.length} rows different`);
  process.exitCode = wrong.length ? 1 : 0;
}

module.exports = { openLab, run, sums, BUCKETS, CASES, dropColumns, SOURCES };
