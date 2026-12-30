'use strict';

const without = new Set((process.env.WITHOUT || '').split(',').filter(Boolean));
const cases = Number(process.env.CASES) || 16;
const SUBS = ['crit_rate', 'crit_dmg', 'atk_pct', 'ap', 'hp_pct', 'def_pct', 'flat_atk', 'flat_hp', 'flat_def', 'flat_pen'];

function random(seed) {
  let s = seed;
  return () => { s = (s * 1103515245 + 12345) % 2147483648; return s / 2147483648; };
}

function choicesFor(lab, a) {
  if (without.has('kits')) lab.registry.kits = null;
  if (without.has('mindscapes')) lab.registry.mindscapes = null;
  const { wengines, discs } = lab.registry.gear;
  const mains = Object.keys(lab.registry.bases.mainstats);
  const next = random(7);
  const pick = (list) => list[Math.floor(next() * list.length)];
  const names = a.actors.map((m) => m.name);
  const out = { nothing: {}, empty: Object.fromEntries(names.map((n) => [n, {}])), replay: Object.fromEntries(names.map((n) => [n, { forceReplay: { engine: true, disc4: true } }])) };
  for (let k = 0; k < cases; k += 1) {
    const one = {};
    a.actors.forEach((m) => {
      if (next() < 0.25) return;
      const c = {};
      const cls = String(m.agent.cls).toLowerCase();
      const fits = Object.values(wengines).filter((w) => String(w.specialty || w.cls || w.type || '').toLowerCase() === cls);
      if (next() < 0.5) c.engineId = pick(fits.length && next() < 0.9 ? fits : Object.values(wengines)).id;
      if (next() < 0.3) c.refine = 1 + Math.floor(next() * 5);
      if (next() < 0.5) c.disc4 = pick(Object.values(discs)).id;
      if (next() < 0.4) c.disc2 = pick(Object.values(discs)).id;
      if (next() < 0.1) { c.disc4 = 'none'; c.disc2b = pick(Object.values(discs)).id; c.disc2c = pick(Object.values(discs)).id; }
      ['slot4', 'slot5', 'slot6'].forEach((s) => { if (next() < 0.25) c[s] = pick(mains); });
      if (next() < 0.4) { c.substats = {}; SUBS.forEach((s) => { if (next() < 0.4) c.substats[s] = Math.floor(next() * 14); }); }
      if (next() < (Number(process.env.POTENTIAL) || 0.15)) c.potential = Math.floor(next() * 7);
      if (next() < 0.1) c.critOverflow = 1;
      if (next() < 0.1) c.forceReplay = { engine: true };
      if (process.env.MINDSCAPE && next() < 0.6) c.mindscape = Math.floor(next() * 7);
      one[m.name] = c;
    });
    out[`c${k}`] = one;
  }
  return out;
}

module.exports = { choicesFor, without, random };
