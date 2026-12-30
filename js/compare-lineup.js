'use strict';

const { run, BUCKETS } = require('./compare-common.js');
const { choicesFor } = require('./compare-choices.js');

const target = process.env.PATCH || '';
const four = (s) => ({ min: s.min, mean: s.mean, median: s.median, max: s.max });
const stats = (s) => BUCKETS.map((k, i) => [k, i]).filter(([k]) => s && s[k]).map(([k, i]) => ({ bucket: i, mean: s[k].mean, max: s[k].max }));
const effect = (e) => e && {
  kind: e.kind, fires: e.fires, uptime: e.uptime, mean_stacks: e.meanStacks, stats: stats(e.stats),
  lines: e.lines.map((l) => ({ stat: l.stat, value: l.value, trigger: l.trigger || '', duration: l.duration, reach: l.reach, uptime: l.uptime, fires: l.fires }))
};
const engine = (e) => e && {
  id: Number(e.id), refine: e.refine, label: e.label, base_atk: e.baseAtk, stat: (e.staticStats[0] || {}).stat || '', value: (e.staticStats[0] || {}).value || 0, passive: effect(e.passive), off_class: e.offClass
};
const disc = (d) => ({
  four_id: Number(d.id4) || 0, four_label: d.label4.replace('undefined', 'null').replace('#0', '#null'), two_label: d.label2.replace('undefined', 'null').replace('#0', '#null'),
  four: effect(d.fourPiece), two: stats(d.twoPiece && d.twoPiece.stats)
});
const priced = (key, label, p) => ({
  key, label, total: p.total, baseline: p.baseline, changed: p.changed,
  unread: p.unread.map((u) => `${u.source || ''}|${u.text || ''}|${u.line || ''}|${u.why}`).sort(), assumed: p.assumptions.map((x) => `${x.line}|${x.source}`).sort()
});

run({
  names: ['attackerTerms', 'hitModTerms', 'parseSourceTerms'],
  keepPatches: !!target,
  flags: ['--analysis', '--price', '--lineup', ...(target ? [`--patch=${target}`] : [])],
  input: choicesFor,
  tidy: (x) => ({ ...x, unread: x.unread.sort(), assumed: x.assumed.sort() }),
  expected(lab, played, asked) {
    const M = lab.LoadoutModel;
    const a = target ? M.withPatch(lab.registry, played, target) : played;
    return a.actors.flatMap((m) => {
      const c = M.compare(lab.registry, a, m.name);
      return c.engineRows.concat(c.discRows).map((p, k) => priced(`${m.name}|${k}`, p.label, p)).concat(Object.entries(asked).map(([label, choices]) => {
        const choice = choices[m.name] || {};
        const d = M.diagnostics(lab.registry, a, m.name, choice);
        return {
          ...priced(`${m.name}|${label}`, '', M.projectActor(lab.registry, a, m.name, choice)),
          more: {
            hits: d.hits, logged: ['atk', 'dmgBonus', 'critDmg', 'critRate', 'penRatio', 'resIgnore'].map((k) => four(d.baseline[k])),
            ladders: ['critDmg', 'dmgBonus', 'resIgnore', 'critRate'].map((k) => d.observed[k]), engine: [engine(d.engine.old), engine(d.engine.new)], disc: [disc(d.disc.old), disc(d.disc.new)],
            parts: ['atk', 'dmgBonus', 'crit', 'res', 'def'].map((k) => four(d.components[k])).concat(four(d.factor)), baseline: d.totals.baseline, projected: d.totals.projected
          }
        };
      }));
    });
  }
});
