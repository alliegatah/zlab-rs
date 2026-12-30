'use strict';

const { run, CASES, dropColumns, SOURCES } = require('./compare-common.js');

const target = process.env.PATCH || '';
const seen = new Map();
const count = (k) => seen.set(k, (seen.get(k) || 0) + 1);
if (process.env.COVER) process.on('exit', () => require('node:fs').appendFileSync(process.env.COVER, `${[...seen].map(([k, n]) => `${k} ${n}`).join('\n')}\n`));

const damage = (d) => ({ agree: d.agree, replay_only: d.replayOnly, measured_only: d.measuredOnly, differ: d.differ });
const hits = (h) => h && { hits: h.hits, agree: h.agree, replay_only: h.replayOnly, measured_only: h.measuredOnly, differ: h.differ, damage: damage(h.damage) };
const worst = (w, agent) => w && { agent: agent || w.agent, kind: w.kind, label: w.label, team_pct: w.teamPct, path: w.path };

const opened = (log) => {
  const t = log.hits;
  const lists = t.columns.map((c) => (t.values || {})[c]);
  t.rows = t.rows.map((r) => r.map((v, i) => (lists[i] && v != null ? lists[i][v] : v)));
  delete t.values;
  return Object.fromEntries(t.columns.map((n, i) => [n, i]));
};
const wearing = (set, stat) => (log, loadout) => {
  loadout.avatars.forEach((a) => {
    const count = {};
    a.drive_discs.forEach((d) => { count[Math.floor(d.id / 100)] = (count[Math.floor(d.id / 100)] || 0) + 1; });
    a.drive_discs.forEach((d) => { if (count[Math.floor(d.id / 100)] === 2) d.id = Number(set) + (d.id % 100); });
  });
  const at = opened(log);
  log.hits.rows.forEach((r, i) => {
    if (i % 3 === 0) return;
    const text = `${stat} 0.15 (sum) = Suit_Ability_502${set}01 Test${i % 2 ? ` (${r[at.attacker]})` : ''} 0.15`;
    r[at.attacker_stat_sources] = r[at.attacker_stat_sources] ? `${r[at.attacker_stat_sources]}; ${text}` : text;
  });
};
const crafted = {
  'bare stretches': (log) => {
    dropColumns(log, SOURCES);
    const t = log.buffSpans;
    if (!t) return;
    const k = t.columns.indexOf('buff');
    const strip = (s) => String(s).replace(/^(?:Suit|Weapon)_Ability_\d+(?:_\d+)?\s+/, '');
    if (t.values && t.values.buff) t.values.buff = t.values.buff.map(strip); else t.rows.forEach((r) => { r[k] = strip(r[k]); });
  },
  'Shadow Harmony named': wearing('32900', 'AddedDamageRatio'),
  "Dawn's Bloom named": wearing('33300', 'AddedDamageRatio')
};

run({
  cases: process.env.CRAFT ? crafted : CASES,
  names: ['attackerTerms', 'hitModTerms', 'parseSourceTerms'],
  keepPatches: !!target,
  flags: ['--analysis', '--price', '--identity', ...(target ? [`--patch=${target}`] : [])],
  input: () => ({}),
  expected(lab, played) {
    const M = lab.LoadoutModel;
    const a = target ? M.withPatch(lab.registry, played, target) : played;
    const names = a.actors.map((m) => m.name);
    const per = (p) => (p && Object.keys(p).length ? names.map((n) => p[n]) : []);
    const d = M.identityCheck(lab.registry, a, {});
    const plain = (text) => String(text).replace(/d(\d+)-2s@[\d.]+/, (_, id) => lab.registry.gear.discs[id].name);
    d.items.concat(d.unpriced, d.untested, d.worst || [], Object.values(d.agents).map((x) => x.worst || {})).forEach((x) => {
      const patched = /^d(\d+)-2s@/.exec(String(x.id));
      if (patched) x.id = Number(patched[1]);
      if (x.name) x.name = plain(x.name);
      if (x.label) x.label = plain(x.label);
    });
    const rows = d.items.map((x, k) => {
      count(`${x.kind}|${x.path}|${x.truth ? 'truth' : ''}|${x.fallback ? x.fallback.seen : ''}|${x.cover ? (x.cover.bare ? 'bare' : 'spans') : ''}|${x.direction}`);
      return {
        key: String(k),
        item: {
          agent: x.agent, kind: x.kind, id: x.id || 0, name: x.name, refine: x.refine, label: x.label, path: x.path, truth: x.truth, hits: hits(x.hits), cover: x.cover, fallback: x.fallback, notes: x.notes,
          team_pct: x.teamPct, own_pct: x.ownPct, per_agent: per(x.perAgentPct), direction: x.direction, unpriced: !!x.unpriced, confounded: x.confounded || [],
          on_mates: Object.entries(x.targets || {}).map(([agent, t]) => ({ agent, hits: t.hits, agree: t.agree }))
        }
      };
    });
    if (d.continuity.length) count('continuity');
    return rows.concat({
      key: 'all',
      all: {
        log_sources: d.logHas.sources, log_spans: d.logHas.spans, patch: d.patch || '', total: d.base.team, played: d.base.played,
        agents: Object.entries(d.agents).map(([agent, x]) => ({ agent, build_pct: x.buildPct, own_pct: x.ownPct, worst: worst(x.worst, agent) })),
        worst: d.worst && { ...worst(d.worst), own_pct: d.worst.ownPct }, badge: { pct: d.badge.pct, what: d.badge.what || '', kind: d.badge.kind || '' },
        total_pct: d.totalPct, total_per_agent: per(d.totalPerAgentPct), checked: d.checked,
        untested: d.untested.map((x) => `${x.agent}|${x.kind}|${x.label}|${x.path}`), unpriced: d.unpriced.map((x) => `${x.agent}|${x.kind}|${x.label}`),
        continuity: d.continuity.map((j) => ({ agent: j.agent, bucket: j.bucket, team_pct: j.teamPct, per_agent: per(j.perAgentPct) }))
      }
    });
  }
});
