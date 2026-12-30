'use strict';

const { run, CASES, dropColumns } = require('./compare-common.js');

const DAY = process.env.DAY || '2026-12-30';
const seen = new Map();
const count = (k) => seen.set(k, (seen.get(k) || 0) + 1);
if (process.env.COVER) process.on('exit', () => require('node:fs').appendFileSync(process.env.COVER, `${[...seen].map(([k, n]) => `${k}\t${n}`).join('\n')}\n`));

const FIELDS = ['dmgBonusMult', 'dmgBonusPct', 'anomalyDmgMult', 'critRatePct', 'critDmgPct', 'critMult', 'anomalyCritMult', 'atk', 'hp', 'def', 'scalingValue', 'sheerForce',
  'sheerDmgMult', 'sharpDmgMult', 'finalMult', 'windsweptTakenMult', 'dmgTakenMult', 'unnamedBonusMult', 'resMult', 'defMult', 'penRatioPct', 'flatPen',
  'anomalyProficiencyMult', 'anomalyProficiency', 'damage'];

const FACTORS = ['dmg_bonus_multiplier', 'res_multiplier', 'base_damage'];
const refreshed = (log) => {
  const t = log.buffSpans;
  if (!t) return;
  const at = Object.fromEntries(t.columns.map((c, i) => [c, i]));
  const name = (r) => String((t.values || {}).buff ? t.values.buff[r[at.buff]] : r[at.buff]);
  if (at.refreshes == null) { at.refreshes = t.columns.length; t.columns.push('refreshes'); t.rows.forEach((r) => r.push(0)); }
  if (t.values) delete t.values.refreshes;
  t.rows.forEach((r, i) => { r[at.refreshes] = /^AbnormalBuff_/.test(name(r)) ? i % 4 : 0; const start = (t.values || {}).start_s; if (!start && r[at.start_s] > 1) r[at.start_s] -= 0.03; });
};
const forged = (log) => {
  const t = log.hits;
  const put = (name, value) => {
    let at = t.columns.indexOf(name);
    if (at < 0) { at = t.columns.length; t.columns.push(name); t.rows.forEach((r) => r.push(null)); }
    if (t.values) delete t.values[name];
    t.rows.forEach((r, i) => { r[at] = value(i); });
  };
  put('sheer_force', (i) => (i % 9 ? 1500 + (i % 700) : null));
  put('sheer_dmg_multiplier', (i) => (i % 3 ? 1 + (i % 5) / 10 : null));
  put('sharp_dmg_multiplier', (i) => (i % 4 ? 1 + (i % 7) / 20 : null));
  put('laceration_multiplier', (i) => (i % 5 ? 1.2 + (i % 6) / 5 : null));
  put('scaling_stat', (i) => ['ATK', 'DEF', 'HP', null][i % 4]);
  put('scaling_value', (i) => (i % 3 ? 900 + (i % 400) : null));
  put('def', (i) => (i % 6 ? 700 + (i % 200) : null));
  put('hp', (i) => (i % 6 ? 12000 + (i % 3000) : null));
};
const cases = process.env.OLD ? {
  'refreshed anomalies': refreshed,
  'Sheer Force and Sharp': forged,
  'Sheer Force and Sharp, no factor columns': (log) => { forged(log); dropColumns(log, FACTORS); },
  'no factor columns': (log) => dropColumns(log, FACTORS),
  'no Stun timer or stretches': (log) => { delete log.stunTimer; delete log.buffSpans; },
  'no build-up either': (log) => { delete log.stunTimer; delete log.buffSpans; delete log.veils; dropColumns(log, ['anomaly_buildup', 'buildup_requested', 'target_def', 'effective_def']); }
} : { 'as logged': CASES['as logged'] };

function asks(lab) {
  const d = lab.ctx.APP_STATE.daEffects;
  const out = { default: {}, unknown: { seasonId: 'x', bossId: 'y', buffId: 'z' } };
  let n = 0;
  const seed = Number(process.env.SEED) || 0;
  d.seasons.forEach((s, k) => {
    s.enemies.forEach((e, i) => {
      const card = s.buffIds[(k + i + seed) % s.buffIds.length];
      const ask = { seasonId: s.id, bossId: e.id };
      if (n % 5) ask.buffId = card;
      if (n % 7 === 3) ask.stacks = n % 4;
      if (n % 6 === 2) ask.stallSec = 3 * (n % 11);
      const boss = d.bosses.find((b) => String(b.id) === String(e.id));
      const model = boss && boss.stages[e.desc] && boss.stages[e.desc].stackModel;
      if (model && model.estimates && (n + seed) % 2) {
        ask.estimates = {};
        Object.keys(model.estimates).forEach((key, j) => { ask.estimates[key] = [[12, 55, 90], 3, [2], 300, []][(n + j + seed) % 5]; });
      }
      if (process.env.MOVED) ask.patch = '9.9.9';
      out[`${s.id}|${e.id}|${n}`] = ask;
      n += 1;
    });
  });
  return out;
}

const STATS = ['dmgPct', 'basicPct', 'anomDmgPct', 'disorderPct', 'critRate', 'critDmg', 'anomCritRate', 'anomCritDmg', 'combatAtkPct', 'flatAtk', 'combatHpPct', 'flatHp', 'combatDefPct', 'flatDef',
  'flatSheer', 'defShred', 'penRatio', 'penFlat', 'resShred', 'stunBonus', 'notStunBonus', 'uniqueDmgPct', 'laceration', 'ap', 'sheerPct', 'enemyDefPct', 'finalDmgPct', 'windDirectDmg',
  'dmgTakenPct', 'unnamedBonusPct', 'nothing'];
const FLAT = { ap: 60, penFlat: 40, flatAtk: 300, flatHp: 1500, flatDef: 200, flatSheer: 150 };
const SKILLS = ['Sharp', 'Laceration', 'Aftershock', 'Basic Attack', 'Dash Attack', 'Anomaly', 'Disorder', 'Abloom', 'Vortex', 'Assist', 'Ultimate', 'EX Special', 'Dodge Counter'];
const ELEMENTS = ['Ice', 'Fire', 'Ether', 'Electric', 'Physical', 'Wind', 'Frost', 'Auric Ink'];
const CLASSES = ['Attack', 'Stun', 'Anomaly', 'Support', 'Defense', 'Rupture', 'Armorer'];

function madeEffects(lab, a) {
  const { random } = require('./compare-choices.js');
  const next = random(Number(process.env.MADE) * 1000 + a.dealt.length);
  const pick = (l) => l[Math.floor(next() * l.length)];
  const d = JSON.parse(JSON.stringify(lab.ctx.APP_STATE.daEffects));
  let k = 0;
  const effect = (stage) => {
    const stat = STATS[k % STATS.length];
    k += 1;
    const e = { stat, value: (next() < 0.2 ? -1 : 1) * (Number(process.env.BIG) || 1) * (FLAT[stat] || 0.3) * (0.2 + next()), notes: '' };
    if (next() < 0.35) e.skillTypes = [pick(SKILLS), pick(SKILLS)];
    if (next() < 0.25) e.element = pick(ELEMENTS);
    if (next() < 0.2) e.specialty = pick(CLASSES);
    if (next() < 0.1) e.excludeAnomaly = true;
    if (next() < 0.08) e.aftershockOnly = true;
    if (next() < 0.06) e.abloom = true;
    if (next() < 0.1) e.stunOnly = true;
    if (next() < 0.1) e.notStunOnly = true;
    if (next() < 0.1) e.minAnomalyCount = 1 + Math.floor(next() * 3);
    if (next() < 0.1) e.minSpecialtyCount = { specialty: pick(CLASSES), count: 1 + Math.floor(next() * 2) };
    if (stage) {
      if (next() < 0.4) e.perStack = true; else if (next() < 0.4) e.gated = true;
      if (next() < 0.1) e.unseen = 'made up';
      if (next() < 0.2) e.series = pick(['stacks', 'impaired', 'maims', 'laceration', 'dissonant', 'transmutation', 'stunned', 'intoFlames', 'flamesLost', 'missing']);
      if (e.perStack) e.value /= 4;
    }
    return e;
  };
  d.buffs.forEach((c) => { for (let i = 0; i < 4; i += 1) c.effects.push(effect(false)); });
  d.bosses.forEach((b) => b.stages.forEach((s) => { for (let i = 0; i < 3; i += 1) s.effects.push(effect(true)); }));
  d.bosses.forEach((b) => b.stages.forEach((s) => {
    const m = s.stackModel;
    if (!m) return;
    if (m.cadenceSec) m.cadenceSec = 5 + 30 * next();
    if (m.everySec) m.everySec = 5 + 20 * next();
    if (m.windowSec) m.windowSec *= 0.3 + next();
    if (m.kind === 'marks' && next() < 0.7) m.windowSec = 20;
    if (next() < 0.5) s.maxStacks = 1 + Math.floor(next() * 8);
    [m, ...Object.values(m.series || {})].forEach((x) => {
      if (x.durationSec && next() < 0.6) x.durationSec *= 0.3 + next();
      if (x.refreshAll && next() < 0.4) delete x.refreshAll;
      (x.grants || []).forEach((g) => { if (g.count && next() < 0.4) g.count = 1 + Math.floor(next() * 3); });
    });
  }));
  lab.ctx.APP_STATE.daEffects = d;
  return { da_effects: d };
}

function madePatches(lab, a) {
  const d = lab.ctx.APP_STATE.daEffects;
  const played = /(\d+\.\d+\.\d+)/.exec(a.gameVersion)[1];
  const changes = [];
  const add = (where, e, i) => { if (i % 2 === 0) changes.push({ kind: 'da', ...where, item: 'x', what: 'y', effect: { stat: e.stat, ...(e.skillTypes ? { skillTypes: e.skillTypes } : {}) }, old: e.value, new: e.value * 1.4 }); };
  d.buffs.forEach((c) => c.effects.forEach((e, i) => add({ card: c.id }, e, i)));
  d.bosses.forEach((b) => b.stages.forEach((s, stage) => s.effects.forEach((e, i) => add({ boss: b.id, stage }, e, i))));
  lab.registry.patches = { data: played, latest: '9.9.9', patches: [{ from: played, to: '9.9.9', changes }] };
  return { patches: lab.registry.patches };
}

const list = (v) => (v == null || typeof v === 'string' ? [] : [].concat(v));

run({
  cases,
  keepPatches: !!process.env.MOVED,
  flags: ['--analysis', '--fights', `--day=${DAY}`],
  input: asks,
  made: (lab, a) => ({ ...(process.env.MADE ? madeEffects(lab, a) : {}), ...(process.env.MOVED ? madePatches(lab, a) : {}) }),
  expected(lab, a, asked) {
    lab.ctx.__DA_TODAY__ = DAY;
    lab.ctx.APP_STATE.parseDaBuffs = null;
    return Object.entries(asked).map(([key, ask]) => {
      const sel = { ...ask };
      if (ask.patch) sel.patch = lab.LoadoutModel.withPatch(lab.registry, a, ask.patch).patch || null;
      if (sel.patch && !sel.patch.changes) delete sel.patch;
      const f = lab.ParseDaBuffs.transformHits(a.run, a.model, sel);
      const fight = lab.LoadoutModel.withDa(a, f);
      const kind = f.stage && f.stage.stackModel ? f.stage.stackModel.kind || 'cadence' : '';
      count(`kind ${kind}`);
      f.lines.forEach((l) => count(`line ${l.stat}`));
      const w = FIELDS.map(() => 0);
      a.dealt.forEach((h, k) => { const x = f.hits.get(h); FIELDS.forEach((n, i) => { w[i] += (k % 97 + 1) * (typeof x[n] === 'number' && Number.isFinite(x[n]) ? x[n] : -1); }); });
      const { series } = f;
      return {
        key, season: String(f.season.id), boss: String(f.boss.id), stage: f.stage.name, card: String(f.buff.id), stacks: f.stacks,
        total: fight.totalDamage, enemy_def: f.enemyDef, upper_bound: f.upperBound, sums: w.concat(a.dealt.reduce((s, _, k) => s + (k % 97 + 1), 0)),
        damage: fight.actors.map((m) => m.agentTotal),
        lines: f.lines.map((l) => ({ source: l.source, stat: l.stat, value: l.value, modelled: !!l.stackModel, series: l.series || '', gated: l.gated, skills: l.skillTypes || [] })),
        assumed: f.assumed.map((x) => ({
          stage: x.stage, param: x.param, label: x.label, value: list(x.value), default: list(x.default), given: !!x.given, estimate: !!x.estimate, upper_bound: !!x.upperBound, bound: x.bound || '',
          note: x.note, warning: x.warning || '', per_stun: list(x.perStun), late: x.lateSec || 0
        })),
        full: f.fullStrength
      };
    });
  }
});
