'use strict';

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { execFileSync } = require('node:child_process');

const [labDir, exe, logDir] = process.argv.slice(2).map((p) => path.resolve(p));
const { loadLab } = require(path.join(labDir, 'lab.js'));
const only = process.argv[5];
const TOLERANCE = 1e-12;

let compared = 0;
const wrong = [];
const used = {};
function same(where, js, rust) {
  if (js !== null && typeof js === 'object') {
    if (Array.isArray(js) && js.length !== (rust || []).length) { wrong.push(`${where}: ${js.length} entries, Rust has ${(rust || []).length}`); return; }
    for (const k of Object.keys(js)) same(`${where}.${k}`, js[k], rust == null ? undefined : rust[k]);
    return;
  }
  compared += 1;
  const near = typeof js === 'number' && typeof rust === 'number' && Math.abs(js - rust) <= TOLERANCE * Math.max(1, Math.abs(js));
  if (!near && !Object.is(js, rust)) wrong.push(`${where}: ${JSON.stringify(js)}, Rust has ${JSON.stringify(rust)}`);
}

function expected(lab, a) {
  const DM = lab.ctx.DamageModel;
  const rows = a.model.rows;
  const at = new Map(rows.map((h, i) => [h, i]));
  const idx = (h) => (h ? at.get(h) : null);
  const none = (v) => (v === undefined ? null : v);
  const ours = new Set(a.dealt);
  const hits = rows.map((h) => {
    const own = a.ctx.ownerByHit.get(h);
    const w = a.ctx.snapWindowByHit.get(h);
    const n = (v) => DM.num(v);
    return {
      actor: h.attacker, attr: DM.canonicalEl(h.element), agentAttr: ours.has(h) ? h.agentEl || '' : undefined, causeStun: ours.has(h) ? none(h.causeStun) : null,
      derived: DM.isDerivedAnomaly(h), summon: DM.summonStatsHit(h), skill: DM.skillIdOf(h),
      terms: DM.hitModTerms(h).map((t) => ({ stat: t.stat, name: t.name, value: t.value })),
      owner: own ? own.name : '', proc: own && own.proc ? idx(own.proc) : null, ambiguous: !!(own && own.ambiguous),
      root: idx(a.ctx.snapRootByHit.get(h)), seen: idx(a.ctx.snapSeenByHit.get(h)),
      windowAtk: w ? w.atk : null, windowDmg: w ? w.dmg : null, windowHits: w ? w.parts.map((p) => idx(p.hit)) : [], windowShares: w ? w.parts.map((p) => p.w) : [],
      sharp: n(h.lacerationMult) ?? none(n(DM.parseKv(h.otherFactors).DamageCal_SharpCriticalDamage)),
      armorer: DM.armorerCritRatio(h, 0.2, 0.1), crit: DM.critRatio(h, n(h.critMult) ?? 1, 0.1, 0.2),
      defCut: DM.hitDefReduction(h, a.parseEnemyDef, (n(h.penRatioPct) || 0) / 100, n(h.flatPen) || 0), rolled: DM.sharpExpectedOverRolled(h)
    };
  });
  hits.forEach((h) => { if (h.agentAttr === undefined) delete h.agentAttr; });
  const projected = new Map(rows.map((h, i) => [h, h.damage * (1 + (i % 7) * 0.05)]));
  const ember = [];
  for (let from = 0; from < 7; from += 1) {
    for (let to = 0; to < 7; to += 1) {
      ember.push([...DM.emberScarRatios(rows, (h) => projected.get(h), { gameVersion: a.gameVersion, mindscape: from, toMindscape: to }).values()]);
    }
  }
  const count = (k, n) => { used[k] = (used[k] || 0) + n; };
  count('anomaly owners', hits.filter((h) => h.owner).length);
  count('ambiguous owners', hits.filter((h) => h.ambiguous).length);
  count('buildup windows', hits.filter((h) => h.windowAtk != null).length);
  count('replaced elements', rows.filter((h) => h.loggedElement !== undefined).length);
  count('Ember Scar hits', ember[0].length);
  count('hits that cause Stun', hits.filter((h) => h.causeStun).length);
  count('source terms', hits.reduce((s, h) => s + h.terms.length, 0));
  return {
    enemyDef: a.parseEnemyDef, recoveredDef: a.enemyDefCheck.recovered, durationSec: a.durationSec, hits, ember,
    actors: a.actors.map((x) => {
      const s = a.ctx.screenCache[x.name];
      const eq = x.runActor.equipment;
      const digits = (v) => Number(String(v).replace(/\D/g, '')) || 0;
      return {
        name: x.name, id: x.agentId, element: x.element, class: x.cls, engine: x.equipped.engineId, refine: x.equipped.refine,
        mindscape: digits(eq.mindscape), potential: none(eq.potential), four: x.equipped.disc4, mains: ['slot4', 'slot5', 'slot6'].map((k) => eq[k] || ''),
        twos: [x.equipped.disc2, x.equipped.disc2b, x.equipped.disc2c].filter(Boolean),
        screen: s ? [s.baseAtk, s.acc.atkPct, s.acc.flatAtk, s.acc.hpPct, s.acc.flatHp, s.acc.defPct, s.acc.flatDef, s.atk, s.hp, s.def] : [],
        hits: x.hits.map(idx), damage: x.agentTotal
      };
    })
  };
}

const asTable = (log) => {
  if (!Array.isArray(log.hits)) return log;
  const columns = [...new Set(log.hits.flatMap((r) => Object.keys(r)))];
  log.hits = { columns, rows: log.hits.map((r) => columns.map((c) => r[c] ?? null)) };
  return log;
};
const without = (log, columns) => {
  const t = log.hits;
  const drop = columns.map((c) => t.columns.indexOf(c)).filter((i) => i >= 0);
  t.rows.forEach((r) => drop.forEach((i) => { r[i] = null; }));
};
const EDITS = [
  (rand, names) => ({ other_modifiers: `A=1;Actor_OverrideDamageElement=${200 + Math.floor(rand() * 7)};VariantElement=${Math.floor(rand() * 2)}` }),
  () => ({ attack_tags: 'VoidRust', skill_id: 1601999 }),
  (rand) => ({ skill_id: [1601015, 1601007, 1601107, 1601011, 1601111][Math.floor(rand() * 5)] }),
  () => ({ attack_tags: 'MaimWound' }),
  () => ({ skill_id: null, ability: 'Core Passive: Temporal Patterns = Stilled Colors' }),
  () => ({ skill_id: null, client_name: 'Wood Attack 03' }),
  () => ({ skill_id: 1491005 }),
  (rand, names) => ({ skill_id: 'anomaly', attack_tags: 'Buff|Abloom', ability: 'Abloom', hit_modifier_sources: `CriticalDelta = AbnormalBuff_12 (${names[Math.floor(rand() * names.length)]}) 0.5` }),
  (rand) => ({ skill_id: 'anomaly', attack_tags: 'Buff|Abloom', ability: 'Abloom', atk: 1000 + rand() * 6000 }),
  () => ({ skill_id: 'anomaly', attack_tags: 'Buff|Disorder', ability: 'Disorder' }),
  () => ({ skill_id: 'anomaly', attack_tags: 'Buff|Burn', ability: 'Burn' }),
  () => ({ pen_ratio_multiplier: 0.8 }),
  (rand) => ({ laceration_multiplier: 1.2 + rand(), crit_rate_pct: rand() * 180 }),
  (rand, names) => ({ attacker: names[Math.floor(rand() * names.length)] })
];
function randomFrom(seed) {
  let s = seed;
  return () => {
    s = (s + 0x6D2B79F5) | 0;
    let x = Math.imul(s ^ (s >>> 15), s | 1);
    x ^= x + Math.imul(x ^ (x >>> 7), x | 61);
    return ((x ^ (x >>> 14)) >>> 0) / 4294967296;
  };
}
function scramble(log, names, seed) {
  const rand = randomFrom(seed * 7919);
  const t = log.hits;
  t.values = t.values || {};
  t.gameVersion = undefined;
  log.gameVersion = `CNBetaWin3.4.${1 + seed}`;
  const rows = [];
  let copied = null;
  t.rows.forEach((r, n) => {
    const row = r.slice();
    rows.push(row);
    if (rand() < 0.3) {
      Object.entries(EDITS[Math.floor(rand() * EDITS.length)](rand, names)).forEach(([c, v]) => {
        let i = t.columns.indexOf(c);
        if (i < 0) { i = t.columns.push(c) - 1; }
        while (row.length < i) row.push(null);
        const list = t.values[c];
        if (!list || v == null) { row[i] = v; return; }
        if (!list.includes(v)) list.push(v);
        row[i] = list.indexOf(v);
      });
    }
    if (rand() < 0.05) {
      copied = row.slice();
      const i = t.columns.indexOf('attacker');
      const who = names[Math.floor(rand() * names.length)];
      if (t.values.attacker && !t.values.attacker.includes(who)) t.values.attacker.push(who);
      copied[i] = t.values.attacker ? t.values.attacker.indexOf(who) : who;
      rows.push(copied);
    }
  });
  t.rows = rows;
}
const ELEMENTS = ['Physical', 'Fire', 'Ice', 'Electric', 'Ether', 'Wind'];
const PROCS = { Physical: 'Assault', Fire: 'Burn', Ice: 'Shatter', Electric: 'Shock', Ether: 'Corruption', Wind: 'Windswept' };
function gauges(log, names, seed, requested, own) {
  const rand = randomFrom(seed * 104729);
  const pick = (list) => list[Math.floor(rand() * list.length)];
  const columns = ['time_s', 'attacker', 'target', 'skill_id', 'ability', 'element', 'atk', 'dmg_bonus_multiplier', 'damage', 'damage_mv_pct',
    'anomaly_buildup', 'buildup_requested', 'buildup_multiplier'];
  const rows = [];
  const state = {};
  let time = 0;
  const push = (r) => rows.push(columns.map((c) => (r[c] === undefined ? null : r[c])));
  const mean = (parts) => {
    const W = parts.reduce((a, p) => a + p.w, 0);
    return { atk: parts.reduce((a, p) => a + p.w * p.atk, 0) / W, dmg_bonus_multiplier: parts.reduce((a, p) => a + p.w * p.dmg, 0) / W };
  };
  while (rows.length < 3000) {
    time += rand() * 0.06;
    const attacker = pick(names);
    const el = own ? own[attacker] : pick(ELEMENTS);
    const target = rand() < 0.9 ? 'Boss' : 'Add';
    const g = state[el + target] || (state[el + target] = { fill: 0, parts: [], size: 1200 + rand() * 4000 });
    const atk = 2000 + Math.floor(rand() * 8) * 137.5;
    const dmg = 1 + Math.floor(rand() * 5) / 10;
    const want = 50 + rand() * 400;
    const cut = g.fill + want > g.size && rand() < 0.7;
    const took = cut ? Math.max(0.5, g.size - g.fill) : want - (rand() < 0.3 ? rand() * 0.012 : 0);
    push({ time_s: time, attacker, target, skill_id: 1011001, ability: 'Hit', element: el, atk, dmg_bonus_multiplier: dmg, damage: rand() * 1e4,
      damage_mv_pct: 50 + rand() * 400, anomaly_buildup: took, buildup_requested: requested && rand() < 0.97 ? want : null, buildup_multiplier: rand() < 0.5 ? 1 + rand() : null });
    g.fill += took;
    g.parts.push({ w: took, atk, dmg });
    if (g.fill < g.size * 0.93 && !cut) continue;
    const kept = rand() < 0.6 ? g.parts : g.parts.slice(Math.floor(rand() * g.parts.length));
    const m = rand() < 0.85 ? mean(kept) : { atk: 2500, dmg_bonus_multiplier: 1.2 };
    for (let n = 0; n < 1 + rand() * 4; n += 1) {
      time += rand() * 0.02;
      push({ time_s: time, attacker: pick(names), target, skill_id: 'anomaly', ability: pick([PROCS[el], PROCS[el], 'Abloom', 'Disorder']), element: rand() < 0.8 ? el : null, damage: 1e4, ...m });
    }
    if (rand() < 0.9) { g.fill = 0; g.parts = []; }
  }
  log.hits = { columns, rows };
  log.durationSeconds = time;
}
const CASES = {
  'as logged': () => {},
  'no buildup requested': (log) => without(log, ['buildup_requested']),
  'no buildup at all': (log) => without(log, ['buildup_requested', 'anomaly_buildup']),
  'no attacker_stats': (log) => without(log, ['attacker_stats']),
  'ATK moved': (log) => {
    const i = log.hits.columns.indexOf('atk');
    log.hits.rows.forEach((r, j) => { if (typeof r[i] === 'number' && !(log.hits.values || {}).atk && j % 3 === 0) r[i] *= 1.07; });
  },
  'gauges A': (log, names) => gauges(log, names, 1, true),
  'gauges B': (log, names) => gauges(log, names, 2, true),
  'gauges in their own attribute': (log, names, own) => gauges(log, names, 5, true, own),
  'more gauges in their own attribute': (log, names, own) => gauges(log, names, 6, true, own),
  'gauges C, nothing requested': (log, names) => gauges(log, names, 3, false),
  'gauges D, no buildup': (log, names) => { gauges(log, names, 4, false); without(log, ['anomaly_buildup']); },
  'edited A': (log, names) => scramble(log, names, 1),
  'edited B': (log, names) => scramble(log, names, 2),
  'edited C, no attacker_stats': (log, names) => { scramble(log, names, 3); without(log, ['attacker_stats']); }
};

(async () => {
  const lab = await loadLab();
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'lab-'));
  const made = path.join(tmp, 'log.json');
  for (const name of fs.readdirSync(logDir).filter((f) => /^battle\d+_(?!loadout).*\.json$/.test(f))) {
    const loadoutFile = path.join(logDir, name.replace(/_.*/, '_loadout.json'));
    if (!fs.existsSync(loadoutFile) || (only && !name.startsWith(only))) continue;
    const loadout = JSON.parse(fs.readFileSync(loadoutFile, 'utf8'));
    for (const [label, change] of Object.entries(CASES)) {
      const log = JSON.parse(fs.readFileSync(path.join(logDir, name), 'utf8'));
      const names = loadout.avatars.map((v) => lab.ctx.DamageModel.agentNameOf(v.avatar_id));
      const elementOf = (id) => ({ Frostbite: 'Ice', Auric: 'Ether', Honed: 'Physical' })[id] || id;
      const own = Object.fromEntries(loadout.avatars.map((v, i) => [names[i], lab.registry.bases.agents.find((a) => a.id === Number(v.avatar_id)).element])
        .map(([n, e]) => [n, ELEMENTS.includes(e) ? e : elementOf(e.split(' ')[0])]).map(([n, e]) => [n, ELEMENTS.includes(e) ? e : 'Fire']));
      if (label !== 'as logged') asTable(log);
      change(log, names, own);
      fs.writeFileSync(made, JSON.stringify(log));
      const rust = JSON.parse(execFileSync(exe, [made, loadoutFile, '--analysis'], { encoding: 'utf8', maxBuffer: 1 << 30, cwd: path.dirname(__dirname) }));
      const before = [compared, wrong.length];
      same(`${name} (${label})`, JSON.parse(JSON.stringify(expected(lab, lab.analyse(log, loadout)))), rust);
      console.log(`${name} (${label}): ${compared - before[0]} values, ${wrong.length - before[1]} different`);
    }
  }
  fs.unlinkSync(made);
  fs.rmdirSync(tmp);
  const kinds = new Map();
  wrong.forEach((w) => { const k = w.replace(/^.*?\)\./, '').replace(/:.*/, '').replace(/\d+/g, 'N'); if (!kinds.has(k)) kinds.set(k, [0, w]); kinds.get(k)[0] += 1; });
  kinds.forEach(([n, w]) => console.log(`${n}x ${w.slice(0, 260)}`));
  console.log(used);
  console.log(`${compared} values compared, ${wrong.length} different`);
  process.exitCode = wrong.length ? 1 : 0;
})();
