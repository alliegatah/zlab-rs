'use strict';

const { run } = require('./compare-common.js');

const { choicesFor, without } = require('./compare-choices.js');
const target = process.env.PATCH || '';
const RATIOS = ['projected', 'ratioAtk', 'ratioSheer', 'ratioDmg', 'ratioCrit', 'ratioRes', 'ratioDef', 'ratioAp', 'ratioAnom', 'ratioSharp', 'ratioKit'];

const letters = (w) => w.replace(/ \((?:[^()]*, )?0 d, [^()]*\)$/, '').replace(/ \(d \/ u[^()]*\)$/, '');
const why = (list) => list.map((u) => ({ m: u.m, id: u.id, why: letters(u.why) }));
const blockOf = (b) => ({
  run: b.run, priced: b.priced, damage: b.kinds.damage, timeline: b.kinds.timeline,
  new_hits: b.kinds.newHits.map((x) => ({ m: x.m, label: x.label, short: x.short, logged: x.logged ?? null, priced: !!x.priced, expected_crit: x.expectedCrit ?? null })),
  estimate: b.estimate, unpriced: why(b.unpriced), zero: why(b.zero),
  levels: b.levels && { from: b.levels.from, to: b.levels.to, read: b.levels.hitsReadFromLog, assumed: b.levels.hitsAssumed }, data: b.data
});

const seen = new Set();
function cover(name, b) {
  const way = b.priced > b.run ? 'up' : 'down';
  b.kinds.damage.forEach((d) => d.ids.forEach((id) => seen.add(`${name}|${d.m}|${id}|${way}|priced`)));
  b.unpriced.forEach((u) => seen.add(`${name}|${u.m}|${u.id}|${way}|unpriced`));
  b.zero.forEach((u) => seen.add(`${name}|${u.m}|${u.id}|${way}|zero`));
  b.kinds.newHits.forEach((x) => { if (x.priced) seen.add(`${name}|${x.m}|${x.label}|${way}|new`); });
}
if (process.env.COVER) process.on('exit', () => require('node:fs').appendFileSync(process.env.COVER, `${[...seen].join('\n')}\n`));

const two = (list) => [list.reduce((s, v) => s + v, 0), list.reduce((s, v, i) => s + v * (i + 1), 0)];

run({
  names: ['attackerTerms', 'hitModTerms', 'parseSourceTerms'],
  keepPatches: !!target,
  flags: ['--analysis', '--price', ...[...without].map((x) => `--no-${x}`), ...(target ? [`--patch=${target}`] : [])],
  input: choicesFor,
  expected(lab, played, asked) {
    const a = target ? lab.LoadoutModel.withPatch(lab.registry, played, target) : played;
    return Object.entries(asked).flatMap(([label, choices]) => {
      const t = lab.LoadoutModel.projectTeam(lab.registry, a, choices);
      return a.actors.map((m) => {
        const p = t.perAgent[m.name];
        cover(m.name, p.mindscape);
        return {
          key: `${label}|${m.name}`, total: p.total, baseline: p.baseline, changed: p.changed,
          ratios: RATIOS.map((k) => two(p.rows.map((r) => r[k]))),
          unread: p.unread.map((u) => `${u.source || ''}|${u.text || ''}|${u.line || ''}|${u.why}`),
          assumed: p.assumptions.map((x) => `${x.line}|${x.kind}|${x.assumed}|${x.why}|${x.text}|${x.source}`),
          block: blockOf(p.mindscape)
        };
      });
    });
  }
});
