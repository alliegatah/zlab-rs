'use strict';

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const vm = require('node:vm');
const { execFileSync } = require('node:child_process');

const [labDir, exe, logDir] = process.argv.slice(2).map((p) => path.resolve(p));
const { loadLab } = require(path.join(labDir, 'lab.js'));

let compared = 0;
const wrong = [];
function same(where, js, rust) {
  if (js !== null && typeof js === 'object') {
    for (const k of Object.keys(js)) same(`${where}.${k}`, js[k], rust == null ? undefined : rust[k]);
    if (Array.isArray(js) && js.length !== (rust || []).length) wrong.push(`${where}: ${js.length} entries, Rust has ${(rust || []).length}`);
    return;
  }
  compared += 1;
  if (!Object.is(js, rust) && !(js === 0 && rust === 0)) wrong.push(`${where}: ${JSON.stringify(js)}, Rust has ${JSON.stringify(rust)}`);
}

function expected(model) {
  const group = (g) => ({ agent: g.agent, category: g.category, hits: g.hits, damage: g.damage, daze: g.daze });
  return {
    fought: model.enemy ? model.enemy.fought : '',
    foughtDamage: model.enemy ? model.enemy.dealt : 0,
    durationSec: model.durationSec,
    totalDamage: model.totalDamage,
    totalDaze: model.totalDaze,
    cut: model.cut,
    agents: model.agentOrder.map((a) => model.totals[a]),
    categories: model.categoryDaze.map(group),
    skills: model.skillRows.map((s) => ({ ...group(s), ability: s.ability, skillId: s.skillId })),
    anomalies: model.anomalyRows.map((a) => ({ ...a, agents: a.agents.split(', ') })),
    stunWindows: model.stunWindows,
    stunSeconds: model.stunSeconds,
    rows: model.rows
  };
}

function randomFrom(seed) {
  let s = seed;
  return () => {
    s = (s + 0x6D2B79F5) | 0;
    let x = Math.imul(s ^ (s >>> 15), s | 1);
    x ^= x + Math.imul(x ^ (x >>> 7), x | 61);
    return ((x ^ (x >>> 14)) >>> 0) / 4294967296;
  };
}

const TAGS = ['Buff', 'Abloom', 'Burn', 'Electric', 'Erosion', 'Frozen', 'Frost', 'Shatter', 'Strike', 'Wind', 'Catalysis', 'Disorder',
  'None', 'VoidRust', 'ExQTE', 'NormalQTE', 'ExSp', 'ParryAid', 'BeHitAid', 'AssaultAid', 'AttackAid', 'Counter', 'BangbooAttack',
  'MaimWound', 'AttackSpecial', 'AttackQTE', 'Rush', 'AttackNormal', 'Normal', 'ExtraElementAbnormalAttack', 'Unknown'];
const FACTORS = ['sheer_dmg_multiplier', 'sharp_dmg_multiplier', 'dmg_bonus_multiplier', 'space_damage_multiplier', 'dmg_taken_multiplier',
  'dmg_taken_list_multiplier', 'res_multiplier', 'not_stunned_taken_multiplier', 'stun_multiplier', 'final_multiplier',
  'windswept_taken_multiplier', 'distance_attenuation', 'unnamed_bonus_multiplier', 'unnamed_multiplier', 'def_multiplier',
  'anomaly_proficiency_multiplier', 'anomaly_dmg_multiplier', 'level_multiplier', 'anomaly_crit_multiplier', 'laceration_multiplier', 'crit_multiplier'];

function randomLog(seed) {
  const rand = randomFrom(seed);
  const pick = (list) => list[Math.floor(rand() * list.length)];
  const maybe = (p, make) => (rand() < p ? make() : null);
  const values = {
    attacker: ['Nangong Yu', 'nangongyu', 'SilverAnby', 'Yixuan', 'Somebody'], target: ['Boss', 'Add'], crit: ['Yes', 'No', 'Laceration'],
    during_stun: ['Yes', 'No'], client_name: ['Attack UniqueSkill Talent04', 'Slash #2 ', 'Prodigious Idol'],
    ability: ['Anomaly proc', 'Abloom (Prodigious Idol)', 'Slash #2', 'Burn', 'Prodigious Idol', ' ', '#4']
  };
  const columns = ['time_s', ...Object.keys(values), 'skill_id', 'attack_tags', 'element', 'scaling_stat', 'base_damage', 'damage', 'daze',
    'damage_mv_pct', 'added_damage', 'atk', 'def', 'hp', 'sheer_force', 'heavy', 'cause_stun', 'attacker_zone_tags', 'attacker_hp_pct', ...FACTORS];
  let time = 0;
  let stunned = false;
  const rows = Array.from({ length: 4000 }, () => {
    time += rand() * 0.15;
    if (rand() < 0.12) stunned = !stunned;
    const atk = 2000 + rand() * 2000;
    const mv = maybe(0.9, () => Math.round(rand() * 90000) / 100);
    const row = {
      time_s: time, attacker: maybe(0.98, () => Math.floor(rand() * 5)), target: rand() < 0.8 ? 0 : 1, crit: Math.floor(rand() * 3),
      during_stun: stunned ? 0 : 1, client_name: maybe(0.8, () => Math.floor(rand() * 3)), ability: maybe(0.95, () => Math.floor(rand() * 7)),
      skill_id: pick(['anomaly', 'anomaly', 1561007, 1561021, '1561020', 1011001, null]),
      attack_tags: maybe(0.9, () => Array.from({ length: 1 + Math.floor(rand() * 3) }, () => pick(TAGS)).join(pick(['|', ' | ']))),
      element: maybe(0.3, () => 'Fire'), scaling_stat: maybe(0.2, () => 'ATK'), damage: rand() < 0.2 ? 0 : rand() * 1e6, daze: rand() * 500,
      base_damage: maybe(0.5, () => (atk * (mv || 100)) / 100 * (1 + (rand() - 0.5) * 0.06)),
      damage_mv_pct: mv, added_damage: maybe(0.1, () => rand() * 20), atk, def: maybe(0.8, () => String(atk * (1 + (rand() - 0.5) * 0.05))),
      hp: maybe(0.8, () => 9000 * rand()), sheer_force: maybe(0.5, () => atk * (1 + (rand() - 0.5) * 0.05)),
      heavy: maybe(0.5, () => Math.round(rand())), cause_stun: maybe(0.5, () => Math.round(rand())), attacker_zone_tags: maybe(0.3, () => 'Zone'),
      attacker_hp_pct: maybe(0.7, () => rand() * 100)
    };
    FACTORS.forEach((f) => { row[f] = maybe(0.75, () => 0.3 + rand() * 2); });
    const kind = rand();
    if (kind < 0.05) Object.assign(row, { attacker: 0, target: 0, damage: 0, client_name: 0 });
    else if (kind < 0.2) Object.assign(row, { attacker: 1, skill_id: 'anomaly', ability: 1 });
    return columns.map((c) => row[c]);
  });
  return { format: 'combat-log/2', combat_log_format: 2, durationSeconds: time, hits: { columns, values, rows } };
}

const asTable = (log) => {
  if (!Array.isArray(log.hits)) return log;
  const columns = [...new Set(log.hits.flatMap((r) => Object.keys(r)))];
  log.hits = { columns, rows: log.hits.map((r) => columns.map((c) => r[c] ?? null)) };
  return log;
};

(async () => {
  const lab = await loadLab();
  const build = vm.runInContext('buildCombatDetailModel', lab.ctx);
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'lablog-'));
  const read = (f) => JSON.parse(fs.readFileSync(f, 'utf8'));
  const check = (label, logFile, loadoutFile) => {
    const log = read(logFile);
    const run = loadoutFile ? lab.ctx.runFromLoadout(lab.registry, log, read(loadoutFile)) : null;
    if (run) run.actors = lab.LoadoutModel.buildAnalysis(lab.registry, log, run).actors.map((a) => ({ agent_name: a.name }));
    const before = [compared, wrong.length];
    const args = [logFile, ...(loadoutFile ? [loadoutFile] : []), '--json'];
    const rust = JSON.parse(execFileSync(exe, args, { encoding: 'utf8', maxBuffer: 1 << 30 }));
    same(label, JSON.parse(JSON.stringify(expected(build(log, run)))), rust);
    console.log(`${label}: ${rust.rows.length} hits, ${compared - before[0]} values, ${wrong.length - before[1]} different`);
    return rust;
  };
  for (const name of fs.readdirSync(logDir).filter((f) => /^battle\d+_(?!loadout).*\.json$/.test(f))) {
    const file = path.join(logDir, name);
    const loadout = path.join(logDir, name.replace(/_.*/, '_loadout.json'));
    const paired = fs.existsSync(loadout);
    check(name, file, paired ? loadout : null);
    if (paired) check(`${name} (no loadout)`, file, null);

    const log = asTable(read(file));
    const last = Math.max(...log.hits.rows.map((r) => r[log.hits.columns.indexOf('time_s')]));
    const boss = build(log, null).enemy.fought;
    log.stunTimer = {
      columns: ['event', 'enemy', 'time_s'], values: { event: ['start', 'end'] },
      rows: [[0, 'Add', 1], [0, boss, last * 0.6], [1, boss, last * 0.4], [0, boss, last * 0.3], [0, boss, last * 0.65], [1, boss, last * 0.95]]
    };
    log.durationSeconds = last * 0.8;
    const made = path.join(tmp, name);
    fs.writeFileSync(made, JSON.stringify(log));
    check(`${name} (cut short, stun timer)`, made, paired ? loadout : null);
    fs.unlinkSync(made);
  }
  for (let seed = 1; seed <= 6; seed += 1) {
    const made = path.join(tmp, 'random.json');
    fs.writeFileSync(made, JSON.stringify(randomLog(seed)));
    const { rows } = check(`random log ${seed}`, made, null);
    if (!rows.some((r) => r.modifiedVibrato) || !rows.some((r) => r.baseDerived)) throw new Error('the random logs miss a branch');
    fs.unlinkSync(made);
  }
  fs.rmdirSync(tmp);
  wrong.slice(0, 40).forEach((w) => console.log(w));
  console.log(`${compared} values compared, ${wrong.length} different`);
  process.exitCode = wrong.length ? 1 : 0;
})();
