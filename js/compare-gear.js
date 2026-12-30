'use strict';

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { execFileSync } = require('node:child_process');

const [labDir, exe, logDir] = process.argv.slice(2, 5).map((p) => path.resolve(p));
const only = process.argv[5];
const { loadLab } = require(path.join(labDir, 'lab.js'));

const BUCKETS = ['atkPct', 'flatAtk', 'hpPct', 'flatHp', 'defPct', 'flatDef', 'critRate', 'anomDmg', 'critDmg', 'penRatio', 'flatPen', 'resIgnore',
  'defShred', 'ap', 'dmgBonus', 'sheerPct', 'flatSheer', 'laceration', 'sharp', 'disorderDmg', 'windTaken', 'lnScale', 'anomCritDmg'];
const FIELDS = ['critRatePct', 'critDmgPct', 'penRatioPct', 'anomalyProficiency', 'anomalyMastery', 'atk', 'impact', 'def', 'attackerHpPct', 'sheerForce'];
const near = (a, b) => Math.abs(a - b) <= 1e-8 * Math.max(1, Math.abs(a));

const row = (b) => ({
  sums: BUCKETS.map((k, i) => [i, b[k].reduce((s, v) => s + v, 0), b[k].reduce((s, v, j) => s + v * (j + 1), 0)]).filter((x) => x[1] !== 0 || x[2] !== 0),
  unread: (b.unread || []).map((u) => `${u.text || ''}|${u.line || ''}|${u.why}`)
});

function expected(lab, a) {
  const L = lab.LoadoutModel;
  const team = L.teamEventsOf(a);
  const gear = lab.registry.gear;
  const effects = [];
  Object.values(gear.wengines).forEach((w) => [1, 5].forEach((r) => effects.push({ key: `w${w.id}r${r}`, name: w.name, lines: w.refines[r] })));
  Object.values(gear.discs).forEach((d) => { effects.push({ key: `d${d.id}-2`, name: d.name, lines: d.twoPiece }); effects.push({ key: `d${d.id}-4`, name: d.name, lines: d.fourPiece }); });
  const out = new Map();
  a.actors.forEach((me) => {
    const stats = L.wearerStatsOf(me);
    const shift = Object.fromEntries(FIELDS.map((f) => [f, me.hits.map((_, i) => (i % 3) * 20)]));
    effects.filter((e) => e.lines && e.lines.length).forEach((e) => {
      const { element } = me.agent;
      const named = e.lines.find((l) => l.condition && l.condition.specialty);
      const cls = named ? named.condition.specialty : me.agent.cls;
      const agent = { ...me.agent, cls };
      out.set(`${me.name}|${e.key}`, row(L.lineBuckets(me.hits, e, agent, element, team, me.name, {})));
      if (e.lines.some((l) => (l.condition && l.condition.threshold) || (l.stacksFrom && l.stacksFrom.stat))) {
        out.set(`${me.name}|${e.key}|shifted`, row(L.lineBuckets(me.hits, e, agent, element, team, me.name, { statShift: shift })));
      }
      a.actors.filter((m) => m !== me).forEach((m) => {
        out.set(`${me.name}|${e.key}|${m.name}`, row(L.lineBuckets(m.hits, e, m.agent, m.agent.element, team, me.name, { squad: true, wearerCls: cls, wearerEl: element, wearerStats: stats })));
      });
    });
  });
  return out;
}

const drop = (...keys) => (log) => keys.forEach((k) => { delete log[k]; });
const CASES = {
  'as logged': () => {},
  'no buff spans or switches': drop('switchIns', 'switchOuts', 'buffSpans', 'zoneTags'),
  'no resources, casts or states': drop('resourceEvents', 'casts', 'hitStates', 'hpEvents', 'shieldEvents', 'enemyAttacks')
};

(async () => {
  const lab = await loadLab();
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'lab-'));
  const made = path.join(tmp, 'log.json');
  let compared = 0;
  let wrong = 0;
  let filled = 0;
  const shown = new Map();
  for (const name of fs.readdirSync(logDir).filter((f) => /^battle\d+_(?!loadout).*\.json$/.test(f) && (!only || f.startsWith(only)))) {
    const loadoutFile = path.join(logDir, name.replace(/_.*/, '_loadout.json'));
    if (!fs.existsSync(loadoutFile)) continue;
    const loadout = JSON.parse(fs.readFileSync(loadoutFile, 'utf8'));
    for (const [label, change] of Object.entries(CASES)) {
      const log = JSON.parse(fs.readFileSync(path.join(logDir, name), 'utf8'));
      change(log);
      fs.writeFileSync(made, JSON.stringify(log));
      const rust = new Map(JSON.parse(execFileSync(exe, [made, loadoutFile, '--analysis', '--gear'], { encoding: 'utf8', maxBuffer: 1 << 30, cwd: path.dirname(__dirname) })).map((x) => [x.key, x]));
      const js = expected(lab, lab.analyse(log, loadout));
      if (js.size !== rust.size) console.log(`${name} (${label}): ${js.size} rows, Rust has ${rust.size}`);
      js.forEach((want, key) => {
        const have = rust.get(key);
        compared += 1 + want.sums.length * 2 + want.unread.length;
        filled += want.sums.length ? 1 : 0;
        const same = have && want.sums.length === have.sums.length && want.unread.join('\n') === have.unread.join('\n')
          && want.sums.every((s, i) => s[0] === have.sums[i][0] && near(s[1], have.sums[i][1]) && near(s[2], have.sums[i][2]));
        if (same) return;
        wrong += 1;
        const item = key.split('|')[1];
        if (shown.has(item) || shown.size > 14) return;
        shown.set(item, 1);
        console.log(`${name} (${label}) ${key}\n   ${JSON.stringify(want)}\n   ${JSON.stringify(have && { sums: have.sums, unread: have.unread })}`);
      });
    }
  }
  fs.unlinkSync(made);
  fs.rmdirSync(tmp);
  console.log(`${compared} values compared, ${filled} rows with a bonus, ${wrong} rows different`);
  process.exitCode = wrong ? 1 : 0;
})();
