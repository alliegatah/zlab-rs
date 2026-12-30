'use strict';

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const ROOT = path.dirname(__dirname);
const vm = require('node:vm');
const { execFileSync } = require('node:child_process');
const { random } = require('./compare-choices.js');

const [exe, logDir] = process.argv.slice(2, 4).map((p) => p && path.resolve(p));
const only = process.argv[4];
const site = path.resolve(process.env.SITE || path.join(ROOT, '..', 'ZZZ'), 'js', 'app.js');
const source = fs.readFileSync(site, 'utf8');
const part = source.slice(source.indexOf('function normalizeSubstatName'), source.indexOf('function calculateActorSubstatsLive'));
const statusOf = vm.runInNewContext(`${part}; const getAgentClassAndElement = () => 'Attack • Fire'; const getDefaultSubstatsAndMainstats = () => ({}); getSubstatBudgetStatus`);
const KEYS = ['crit_rate', 'crit_dmg', 'atk_pct', 'ap', 'hp_pct', 'def_pct', 'flat_atk', 'flat_hp', 'flat_def', 'flat_pen'];
const NAMES = ['CRIT Rate', 'CRIT DMG', 'ATK%', 'AP', 'HP%', 'DEF%', 'ATK', 'HP', 'DEF', 'PEN'];
const MAINS = [['CRIT Rate', 'CRIT DMG', 'ATK%', 'HP%', 'DEF%', 'AP'], ['ATK%', 'HP%', 'DEF%', 'PEN Ratio', 'DMG%'], ['ATK%', 'HP%', 'DEF%', 'ER', 'AM', 'Impact']];
const legal = (rolls, [slot4, slot5, slot6]) => !statusOf({ has_custom_substats: true, slot4, slot5, slot6, substats: Object.fromEntries(KEYS.map((k, i) => [k, rolls[i]])) }, '').illegal;

const next = random(11);
const pick = (list) => list[Math.floor(next() * list.length)];
const made = Array.from({ length: 200000 }, () => {
  const rolls = KEYS.map(() => (next() < 0.1 ? Math.floor(next() * 2) : 2));
  const used = Array.from({ length: 1 + Math.floor(next() * 5) }, () => Math.floor(next() * 10));
  for (let left = 20 + Math.floor(next() * 10); left > 0; left -= 1) rolls[pick(used)] += 1;
  return [rolls, MAINS.map(pick)];
});
const file = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'lab-')), 'made.json');
fs.writeFileSync(file, JSON.stringify(made));
const said = execFileSync(exe, [file, '--legal'], { encoding: 'utf8', maxBuffer: 1 << 28 }).trim();
fs.unlinkSync(file);
fs.rmdirSync(path.dirname(file));
const wanted = made.map((m) => (legal(...m) ? '1' : '0')).join('');
let wrong = [...wanted].filter((x, i) => x !== said[i]).length;
console.log(`${made.length} random builds, ${[...wanted].filter((x) => x === '1').length} legal, ${wrong} judged differently`);

for (const name of logDir ? fs.readdirSync(logDir).filter((f) => /^battle\d+_(?!loadout).*\.json$/.test(f) && (!only || f.startsWith(only))) : []) {
  const files = [name, name.replace(/_.*/, '_loadout.json')].map((f) => path.join(logDir, f));
  for (const { name: agent } of JSON.parse(execFileSync(exe, [...files, '--json'], { cwd: ROOT, encoding: 'utf8', maxBuffer: 1 << 28 })).agents.map((a) => ({ name: a.agent }))) {
    const { rows } = JSON.parse(execFileSync(exe, [...files, `--agent=${agent}`, '--best', '--json'], { cwd: ROOT, encoding: 'utf8' }));
    const bad = rows.filter((r) => {
      const rolls = NAMES.map((n) => { const x = r.subs.split(', ').find((t) => t.slice(t.indexOf(' ') + 1) === n); return x ? parseFloat(x) : 2; });
      return !legal(rolls, r.mains.split(', '));
    });
    wrong += bad.length;
    console.log(`${name.replace(/_.*/, '')} ${agent}: ${rows.length} best builds, ${bad.length} over the site's limit${bad.length ? ` ${JSON.stringify(bad[0])}` : ''}`);
  }
}
process.exitCode = wrong ? 1 : 0;
