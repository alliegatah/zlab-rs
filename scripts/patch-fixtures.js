'use strict';

function random(seed) {
  let s = seed * 7919 + 13;
  return () => { s = (s * 1103515245 + 12345) % 2147483648; return s / 2147483648; };
}

function terms({ attackerTerms, hitModTerms, parseSourceTerms }, hits) {
  const out = new Map();
  hits.forEach((h) => attackerTerms(h).concat(hitModTerms(h), parseSourceTerms(h.targetStatSources)).forEach((t) => out.set(`${t.stat}|${t.name}|${t.value}`, t)));
  return [...out.values()];
}

function buildPatchFixture(lab, a, seed) {
  const next = random(seed);
  const { registry } = lab;
  const pick = (list) => list[Math.floor(next() * list.length)];
  const round = (v) => Math.round(v * 1e5) / 1e5;
  const worn = new Set(a.actors.flatMap((m) => [`e${m.equipped.engineId}`, `d${m.equipped.disc4}`, `d${m.equipped.disc2}`]));
  const played = /(\d+\.\d+\.\d+)/.exec(a.gameVersion)[1];
  const steps = [['1.0.0', played], [played, '9.9.1'], ['9.9.1', '9.9.2']].map(([from, to]) => ({ from, to, label: `to ${to}`, changes: [] }));
  const chain = (make, first) => {
    let old = first;
    steps.forEach((s) => {
      if (next() < 0.35) return;
      const by = 0.6 + next() * 0.8;
      const nu = Array.isArray(old) ? old.map((v) => round(v * by)) : round(old * by);
      s.changes.push({ ...make(next), old, new: nu });
      old = nu;
    });
  };
  const setOf = (l) => {
    const x = next();
    if (x < 0.5) return undefined;
    if (x < 0.65) return { duration: 4 + Math.floor(next() * 20) };
    if (x < 0.75) return { condition: null };
    if (x < 0.85) return { trigger: null, perStack: false };
    return l.maxStacks ? { maxStacks: l.maxStacks + 1 } : { hits: null };
  };
  const all = a.actors.flatMap((m) => terms(lab.LoadoutModel.inside, m.hits));
  const logOf = (code) => {
    const fits = all.filter((t) => t.name.includes(code));
    if (!fits.length || next() < 0.3) return undefined;
    const t = pick(fits);
    return { name: t.name.replace(/\s*\([^()]*\)\s*$/, ''), ...(next() < 0.8 ? { stat: t.stat } : {}) };
  };
  Object.values(registry.gear.wengines).forEach((w) => {
    if (!worn.has(`e${w.id}`) && next() > 0.4) return;
    (w.refines['1'] || []).forEach((l, i) => {
      if (next() < 0.3) return;
      const old = [1, 2, 3, 4, 5].map((r) => (w.refines[r] && w.refines[r][i] ? Number(w.refines[r][i].value) : 0));
      const log = logOf(String(w.id));
      chain(() => ({ kind: 'gear', id: Number(w.id), item: w.name, what: `line ${i}`, line: { stat: l.stat }, log, set: setOf(l) }), old);
    });
  });
  Object.values(registry.gear.discs).forEach((d) => [[4, d.fourPiece], [2, d.twoPiece]].forEach(([piece, lines]) => {
    if (!worn.has(`d${d.id}`) && next() > 0.4) return;
    (lines || []).forEach((l, i) => {
      if (next() < 0.3) return;
      const log = logOf(String(d.id));
      chain(() => ({ kind: 'gear', id: Number(d.id), piece, item: d.name, what: `${piece}pc line ${i}`, line: { stat: l.stat }, log, set: setOf(l) }), Number(l.value));
    });
  }));
  const kitTerms = all.filter((t) => t.value && !/Weapon|Suit|^W\d/.test(t.name));
  a.actors.forEach((m) => {
    const own = kitTerms.filter((t) => t.name.includes(`(${m.name})`));
    for (let k = 0; k < 4 && own.length; k += 1) {
      const t = pick(own);
      const old = next() < 0.8 ? [Math.abs(t.value)] : [round(Math.abs(t.value) * 0.5), round(Math.abs(t.value) * 0.9)];
      const base = { kind: 'kit', id: m.agentId, agent: m.name, item: m.name, what: `buff ${k}`, log: { name: t.name.replace(/\s*\([^()]*\)\s*$/, ''), ...(next() < 0.8 ? { stat: t.stat } : {}), ...(next() < 0.7 ? { caster: m.name } : {}) } };
      if (next() < 0.3) base.minMindscape = Math.floor(next() * 7);
      if (next() < 0.4) { base.always = true; base.assumes = next() < 0.5 ? 'Core Lv.7' : undefined; }
      chain(() => base, old);
    }
    if (!own.length) {
      ['AddedDamageRatio', 'CriticalDelta', 'AddedDamageRatio_Fire', 'DefenceRatio', 'EtherDamageResist'].forEach((stat) => {
        const base = { kind: 'kit', id: m.agentId, agent: m.name, item: m.name, what: stat, log: { name: `Any_${stat}`, stat }, always: next() < 0.8, minMindscape: Math.floor(next() * 4) };
        chain(() => base, next() < 0.5 ? [0.2] : [0.1, 0.25]);
      });
    }
    const rec = registry.mindscapes && registry.mindscapes[String(m.agentId)];
    Object.entries((rec && rec.mindscapes) || {}).forEach(([k, level]) => {
      (level.lines || []).forEach((l) => {
        const args = l.recipeArgs || {};
        [args, args.notStunned].forEach((p) => {
          if (p && p.name && p.at != null) chain(() => ({ kind: 'kit', id: m.agentId, agent: m.name, item: m.name, what: `M${k} ${p.name}`, minMindscape: Number(k), log: { name: p.name, stat: p.stat } }), [Number(p.at)]);
        });
        const names = (level.logNames || []).filter((n) => (n.stats || []).length);
        if (l.value == null || !names.length) return;
        const n = pick(names);
        chain(() => ({ kind: 'kit', id: m.agentId, agent: m.name, item: m.name, what: `M${k} line`, minMindscape: Number(k), log: { name: String(n.name).split(' ')[0], stat: pick(n.stats) } }), [Number(l.value)]);
      });
    });
  });
  steps.forEach((s) => s.changes.forEach((c) => { if (next() < 0.03) c.timeline = true; }));
  if (process.env.PATCH_FILTER) steps.forEach((s) => { s.changes = s.changes.filter((c) => new RegExp(process.env.PATCH_FILTER).test(JSON.stringify(c))); });
  return JSON.parse(JSON.stringify({ data: '1.0.0', latest: '9.9.2', patches: steps }));
}

module.exports = { buildPatchFixture };
