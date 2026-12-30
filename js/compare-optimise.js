'use strict';

const path = require('node:path');
const { run } = require('./compare-common.js');

const site = path.resolve(process.env.SITE || path.join(path.dirname(__dirname), '..', 'ZZZ'), 'js');
const { optimise } = require(path.join(site, 'lab-optimise.js'));
const realloc = require(path.join(site, 'lab-realloc.js'));

const SUBS = ['crit_rate', 'crit_dmg', 'atk_pct', 'ap', 'hp_pct', 'def_pct', 'flat_atk', 'flat_hp', 'flat_def', 'flat_pen'];
const id = (x) => (x && x !== 'none' ? Number(x) : 0);

run({
  flags: ['--analysis', '--price', '--climb'],
  cases: { 'as logged': () => {} },
  input(lab, a) {
    return Object.fromEntries(a.actors.map((m) => {
      const eq = m.runActor.equipment;
      return [m.name, { engineId: m.equipped.engineId, refine: m.equipped.refine, disc4: m.equipped.disc4, disc2: m.equipped.disc2, slot4: eq.slot4, slot5: eq.slot5, slot6: eq.slot6, substats: { ...eq.substats } }];
    }));
  },
  async expected(lab, a, asked) {
    const out = [];
    for (const m of a.actors) {
      if (!m.hits.length) continue;
      const r = await optimise(lab.LoadoutModel, lab.registry, a, m.name, asked[m.name], { realloc, yieldEvery: 1000 });
      const c = r.choice;
      out.push({
        key: m.name, baseline: r.base, total: r.total, unread: [], assumed: [], engine: id(c.engineId), four: id(c.disc4), two: id(c.disc2), mains: [c.slot4, c.slot5, c.slot6],
        subs: SUBS.map((k) => Number((c.substats || {})[k]) || 0)
      });
    }
    return out;
  }
});
