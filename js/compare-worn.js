'use strict';

const { run, sums, BUCKETS } = require('./compare-common.js');

const covered = (m, effect) => {
  if (!m) return ['none'];
  const out = m.covered ? BUCKETS.filter((k) => m.covered.has(k)) : [];
  if (m.fallback) {
    const n = Object.values(m.fallback)[0].length;
    for (let i = 0; i < n; i += 1) {
      const bits = BUCKETS.reduce((s, k, b) => s + (m.fallback[k] && m.fallback[k][i] ? 2 ** b : 0), 0);
      if (bits) out.push(`${i}:${bits}`);
    }
  }
  if (m.spanStacks) effect.lines.forEach((l, n) => { if (m.spanStacks.has(l)) out.push(`${n}=${m.spanStacks.get(l).reduce((s, v, i) => s + v * (i + 1), 0)}`); });
  return out;
};

run({
  names: ['measureWorn', 'addStatic', 'zeroBuckets'],
  flags: ['--analysis', '--worn'],
  expected(lab, a) {
    const L = lab.LoadoutModel;
    const team = L.teamEventsOf(a);
    return a.actors.map((me) => {
      const b = L.buildFor(me.runActor, me.agent, lab.registry.bases, lab.registry);
      const m = L.inside.measureWorn(lab.registry, a, me.runActor, me.agent, me.hits, team, me.name);
      return {
        key: me.name, screen: [b.screen.atk, b.screen.hp, b.screen.def],
        fixed: sums(L.inside.addStatic(L.inside.zeroBuckets(me.hits.length), b.lines, me.hits, me.agent, me.agent.element)),
        engine: m.engine ? sums(m.engine) : [], four: m.disc4 ? sums(m.disc4) : [],
        engine_covered: covered(m.engine, b.engineEffect), four_covered: covered(m.disc4, b.fourPieceEffect),
        unread: (m.unread || []).map((u) => `${u.source}|${u.why}`),
        squad: L.squadSourcesOf(lab.registry, me.runActor, me.agent).map((s) => `${s.key}:${s.effect.lines.length}`)
      };
    });
  }
});
