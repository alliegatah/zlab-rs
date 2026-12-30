'use strict';

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { execFileSync } = require('node:child_process');

const [labDir, exe, logDir] = process.argv.slice(2, 5).map((p) => path.resolve(p));
const only = process.argv[5];
const { applyTeamFixture } = require('./team-fixtures.js');
const { random } = require('./compare-choices.js');

const { openLab } = require('./compare-common.js');

const near = (a, b) => a === b || (typeof a === 'number' && typeof b === 'number' && Math.abs(a - b) <= 1e-9 * Math.max(1, Math.abs(a)));
const n = (v) => (v == null || !Number.isFinite(v) ? null : v);
const yes = (v) => (v ? 1 : 0);
const row = (who, kind, ...nums) => ({ who: who || '', kind: String(kind == null ? '' : kind), n: nums.map(n) });

function expected(lab, a, log) {
  const L = lab.LoadoutModel;
  const DM = lab.ctx.DamageModel;
  const e = L.teamEventsOf(a);
  const list = (v, f) => (v || []).map(f);
  const statuses = L.inside.anomalyStatusesOf(e);
  const seen = L.inside.veilTimelineOf(a.dealt);
  const field = a.field;
  const p = a.aidPrompts;
  const spanName = (b) => {
    let s = String(b || '').trim();
    let caster = '';
    const c = /\s*\(([^()]+)\)\s*$/.exec(s);
    if (c) { caster = c[1]; s = s.slice(0, c.index).trim(); }
    const m = /^(?:Suit|Weapon)_Ability_(\d+)(?:_\d+)?\s+(.+)$/.exec(s);
    return m ? `${m[2].trim()}|${m[1]}|${caster}` : `${s}||${caster}`;
  };
  return {
    castRows: list(a.castRows, (x) => row(x.member, x.category, x.t, x.activated)),
    switchIns: list(a.switchIns, (x) => row(x.who, x.from, x.t, x.switchType, x.aidType, x.avatarSwitchType)),
    energy: list(a.energy, (x) => row(x.member, '', x.t, x.amount, yes(x.single), yes(x.derived), yes(x.fromCosts))),
    decibels: list(a.decibels, (x) => row(x.member, '', x.t)),
    voidflares: a.voidflares ? [row('', 'cap', a.voidflares.cap), ...a.voidflares.rows.map((x) => row(x.member, '', x.t, x.change, x.balance))] : [],
    veils: list(a.veils, (x) => row(x.holder, x.caster, x.start, x.end)),
    veilTable: list(a.veilTable, (x) => row(x.caster, `${x.type} ${x.kind}`, x.t)),
    enemyStates: list(a.enemyStates, (x) => row('', x.group, x.s, x.e)),
    buffSpans: list(a.buffSpans, (x) => row(x.holder, `${x.buff}|${x.stat || ''}`, x.start, x.end)),
    spanNames: list(a.buffSpans, (x) => row('', spanName(x.buff))),
    hpLosses: list(a.hpLosses, (x) => row(x.member, '', x.t, x.share)),
    hpGains: list(a.hpGains, (x) => row(x.member, '', x.t)),
    hitsTaken: list(a.hitsTaken, (x) => row(x.target, x.reaction, x.t)),
    shieldEvents: list(a.shieldEvents, (x) => row(x.member, `${x.event}|${x.source}`, x.t, x.amount, yes(x.rise))),
    skillStarts: list(a.skillStarts, (x) => row(x.member, x.skill, x.t)),
    stunResets: list(a.stunResets, (x) => row('', '', x)),
    decibelEvents: a.decibelEvents ? [...a.decibelEvents.interrupts.map((x) => row('', 'interrupt', x)), ...a.decibelEvents.perfectDodges.map((x) => row('', 'dodge', x))] : [],
    anomalyBuffs: list(DM.anomalyBuffsOf(log), (x) => row('', DM.canonicalEl(x.attr), x.t, x.end, x.refreshes)),
    applications: e.applications.map((x) => row(x.attacker, x.cat, x.t)),
    stun: [...e.stunStarts.map((x) => row('', 'start', x)), ...e.stunEnds.map((x) => row('', 'end', x))],
    uses: a.model.rows.map((h) => {
      const m = /^(.*)\|(.*)#(\d+)$/.exec(e.uses.get(h) || '');
      return m ? row(m[1], m[2], Number(m[3])) : row('', '');
    }),
    casts: e.casts ? a.model.rows.map((h) => row('', '', e.casts.get(h))) : [],
    refringes: e.refringes ? [row(e.refringes.by, 'by', yes(e.refringes.fromFactors)), ...e.refringes.events.map((x) => row(x.who, '', x.t))] : [],
    entries: [row('', e.aidEntries.source, yes(e.aidEntries.exact)), ...e.aidEntries.real.map((x) => row(x.who, x.from, x.t)),
      ...e.aidEntries.inferred.map((x) => row(x.who, x.from, x.t, 1)), ...(e.aidEntries.prompts || []).map((x) => row(x.holder, 'prompt', x.s, x.e, x.close))],
    statuses: statuses.map((x) => row('', x.cat, x.s, x.e)),
    seenVeils: [...seen.marks.map((x) => row(x.caster, x.kind, x.t)), ...seen.stretches.map((x) => row(x.caster, 'stretch', x.start, x.end)), ...seen.unread.map((x) => row('', `unread ${x}`))],
    prompts: p ? [...(p.windows || []).map((x) => row(x.holder, 'window', x.s, x.e, x.close)), ...(p.spends || []).map((x) => row('', 'spend', x))] : [],
    field: field ? [row('', `${field.source.active || ''}|${field.source.offStage || ''}|${field.source.staying || ''}`, field.end, yes(field.source.invincible), yes(field.source.dodges)),
      ...a.actors.flatMap((x) => {
        const g = field.agents[x.name];
        const spans = (k, v) => v.map((s) => row(x.name, k, s.s, s.e));
        return [row(x.name, `source ${g.source.offStage || ''}`), ...spans('active', g.active), ...spans('off', g.offStage), ...spans('staying', g.staying), ...spans('invincible', g.invincible),
          row(x.name, 'entries', ...g.entries), row(x.name, 'dodges', ...g.dodges),
          ...(x.field ? [row(x.name, 'shares', x.field.active, x.field.offStage, x.field.staying, x.field.invincible)] : [])];
      })] : []
  };
}

const drop = (...keys) => (log) => keys.forEach((k) => { delete log[k]; });
const VEIL_SKILLS = { 1451: [1451007, 1451015, 1451010], 1491: [1491008], 1511: [1511012], 1501: [1501016], 1521: [1521013], 1431: [1431028, 1431025, 1431019, 1431027] };
const names = JSON.parse(fs.readFileSync(path.join(labDir, 'data', 'agents_registry.json'), 'utf8'));
const nameOf = (id) => Object.keys(names).find((k) => names[k].id === id);

const casting = (team, seed) => (log, loadout) => {
  if (Array.isArray(log.hits)) return;
  applyTeamFixture(labDir, log, loadout, team, seed);
  const next = random(seed * 31 + log.hits.rows.length);
  const at = Object.fromEntries(log.hits.columns.map((c, i) => [c, i]));
  const by = Object.fromEntries(loadout.avatars.map((v) => [nameOf(Number(v.avatar_id)), VEIL_SKILLS[v.avatar_id]]));
  log.hits.rows.forEach((r) => {
    const list = by[r[at.attacker]];
    if (list && String(r[at.skill_id]) !== 'anomaly' && next() < 0.05) r[at.skill_id] = list[Math.floor(next() * list.length)];
  });
};

const tables = (seed) => (log, loadout) => {
  const next = random(seed * 57 + 5);
  const end = Number(log.durationSeconds) || 180;
  const team = loadout.avatars.map((v) => nameOf(Number(v.avatar_id)));
  const pick = (l) => l[Math.floor(next() * l.length)];
  const make = (count, f) => Array.from({ length: count }, () => f(Math.round(next() * end * 1000) / 1000));
  log.veils = make(30, (t) => ({ time_s: t, event: pick(['open', 'open', 'extend', 'close']), veil: pick(['Type_01', 'Type_02', 'Type_03']), by: pick([pick(team), `${pick(team)} EX Special`, `${pick(team)} Ultimate (2)`, `${pick(team)} Veil re-trigger`, 'unknown', '', null]) }));
  log.hpEvents = make(40, (t) => ({ time_s: t, member: pick(team), change: Math.round((next() - 0.5) * 4000), max_hp: pick([0, 9000, 12000]) }));
  const bullets = make(30, (t) => ({ time_s: t, member: pick(team), resource: 'CurrentLumenBullet', change: pick([-1, 1, 2]), balance_after: pick([0, 1, 2, 3, null]) }));
  if (seed % 2) bullets.push({ time_s: 0, member: team[0], resource: 'MaxLumenBullet', change: 0, balance_after: 5 });
  const join = (key, rows) => {
    const r = log[key];
    if (!r || !r.columns) { log[key] = rows; return; }
    const lists = r.columns.map((c) => (r.values || {})[c]);
    r.rows = r.rows.map((x) => x.map((v, i) => (lists[i] && v != null ? lists[i][v] : v)));
    delete r.values;
    rows.forEach((b) => r.rows.push(r.columns.map((c) => b[c] ?? null)));
  };
  join('resourceEvents', bullets);
  join('buffSpans', make(25, (t) => ({ buff: `ThemeSpaceBuff_${pick(['Type_01', 'Type_02'])}${pick([` (${pick(team)})`, ''])}`, holder: pick(team), stat: pick([null, null, 'AttackDelta']), start_s: t, end_s: pick([null, t + 12, t + 30]) })));
  log.shieldEvents = make(30, (t) => ({ time_s: t, member: pick(team), event: pick(['seen', 'refilled', 'broken', 'gone']), amount: pick([0, 500, 1200, null]), source: pick(['', 'Shield A', null]) }));
  log.stunTimer = make(24, (t) => ({ time_s: t, enemy: pick(['A', 'B', 'B']), event: pick(['start', 'end', 'reset']) }));
};

const CASES = {
  'as logged': () => {},
  'no switchIns': drop('switchIns'),
  'no switchIns, no buffSpans': drop('switchIns', 'buffSpans', 'switchOuts'),
  'no switchIns, buffSpans, resourceEvents': drop('switchIns', 'buffSpans', 'resourceEvents', 'casts'),
  'no switchOuts': drop('switchOuts', 'zoneTags'),
  'no switchOuts, zoneTags, positions': drop('switchOuts', 'zoneTags', 'positions'),
  'made-up tables': tables(1),
  'more made-up tables': tables(2),
  'Lucia, Sunna, Ye Shunguang': casting([1451, 1491, 1431], 3),
  'Nangong Yu, Aria, Cissia': casting([1511, 1501, 1521], 4),
  'Ye Shunguang, Zhao, Lucia': (log, loadout) => { casting([1431, 1341, 1451], 5)(log, loadout); tables(3)(log, loadout); }
};

(async () => {
  const lab = await openLab(['anomalyStatusesOf', 'veilTimelineOf']);
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'lab-'));
  const made = path.join(tmp, 'log.json');
  let compared = 0;
  let wrong = 0;
  const totals = {};
  for (const name of fs.readdirSync(logDir).filter((f) => /^battle\d+_(?!loadout).*\.json$/.test(f) && (!only || f.startsWith(only)))) {
    const loadoutFile = path.join(logDir, name.replace(/_.*/, '_loadout.json'));
    if (!fs.existsSync(loadoutFile)) continue;
    const worn = path.join(tmp, 'loadout.json');
    for (const [label, change] of Object.entries(CASES)) {
      const log = JSON.parse(fs.readFileSync(path.join(logDir, name), 'utf8'));
      const loadout = JSON.parse(fs.readFileSync(loadoutFile, 'utf8'));
      change(log, loadout);
      fs.writeFileSync(worn, JSON.stringify(loadout));
      fs.writeFileSync(made, JSON.stringify(log));
      const rust = Object.fromEntries(JSON.parse(execFileSync(exe, [made, worn, '--analysis', '--team'], { encoding: 'utf8', maxBuffer: 1 << 30, cwd: path.dirname(__dirname) })).map((x) => [x.name, x.rows]));
      const js = expected(lab, lab.analyse(log, loadout), log);
      for (const [k, want] of Object.entries(js)) {
        const have = rust[k];
        totals[k] = (totals[k] || 0) + want.length;
        let first = null;
        let count = Math.abs(want.length - have.length);
        want.forEach((w, i) => {
          compared += 2 + w.n.length;
          const b = have[i];
          if (b && w.who === b.who && w.kind === b.kind && w.n.length === b.n.length && w.n.every((v, j) => near(v, b.n[j]))) return;
          if (!first) first = i;
          if (b) count += 1;
        });
        if (!count) continue;
        wrong += count;
        console.log(`${name} (${label}) ${k}: ${want.length} rows, Rust has ${have.length}, ${count} different, at ${first}\n   ${JSON.stringify(want[first ?? want.length])}\n   ${JSON.stringify(have[first ?? want.length])}`);
      }
    }
  }
  [made, path.join(tmp, 'loadout.json')].forEach((f) => { if (fs.existsSync(f)) fs.unlinkSync(f); });
  fs.rmdirSync(tmp);
  console.log(JSON.stringify(totals));
  console.log(`${compared} values compared, ${wrong} different`);
  process.exitCode = wrong ? 1 : 0;
})();
