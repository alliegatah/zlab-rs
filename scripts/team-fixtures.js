'use strict';

const fs = require('node:fs');
const path = require('node:path');

function random(seed) {
  let s = seed;
  return () => { s = (s * 1103515245 + 12345) % 2147483648; return s / 2147483648; };
}

function open(t) {
  if (!t || !Array.isArray(t.columns)) return t;
  const lists = t.columns.map((c) => (t.values || {})[c]);
  t.rows = t.rows.map((r) => r.map((v, i) => (lists[i] && v != null ? lists[i][v] : v)));
  delete t.values;
  return t;
}

const LISTS = { skillIds: 'ids', anchorSkillIds: 'ids', atM6: 'ids', belowM6: 'ids', beforeSkillIds: 'ids', refuseSkillIds: 'ids', notSkillIds: 'ids', clientNames: 'clients', starts: 'clients', tags: 'tags' };

function poolOf(...roots) {
  const pool = { ids: new Set(), clients: new Set(), tags: new Set(), buffs: new Set(), debuffs: new Set(), starts: new Set(), terms: [] };
  const walk = (v) => {
    if (Array.isArray(v)) { v.forEach(walk); return; }
    if (!v || typeof v !== 'object') return;
    Object.entries(v).forEach(([k, x]) => {
      if (LISTS[k] && Array.isArray(x)) x.filter((y) => typeof y !== 'object').forEach((y) => pool[LISTS[k]].add(String(y)));
      if ((k === 'spans' || k === 'buff') && typeof x === 'string') pool.buffs.add(x);
      if (k === 'debuff' && typeof x === 'string') { pool.debuffs.add(x); pool.buffs.add(x); }
      if (k === 'tag' && typeof x === 'string') pool.tags.add(x);
      if (k === 'skillStarts' && Array.isArray(x)) x.forEach((y) => pool.starts.add(String(y)));
      if (k === 'skills' && Array.isArray(x)) x.forEach((y) => { if (y && y.skillId) pool.ids.add(String(y.skillId)); });
      if (k === 'logNames' && Array.isArray(x)) {
        x.forEach((n) => (n.stats || []).filter((s) => /^[A-Z]/.test(s)).forEach((stat) => String(n.name).split(' / ').forEach((name) => pool.terms.push({ name, stat, value: Number(n.value) || 0.1, enemy: n.to === 'enemy' }))));
      }
      if (k === 'recipeArgs' && x && (x.name || x.names)) {
        const stats = [].concat(x.stats || x.stat || []);
        const value = x.logged ? [x.logged.below, x.logged.atOrAbove] : [Number(v.value) || Number(x.below) || Number(x.delta) || 0.1, Number(x.at) || Number(v.value) || 0.1];
        (stats.length ? stats : ['AddedDamageRatio']).forEach((stat) => [].concat(x.names || [], x.name || [], x.alsoName || [], x.nameBelow || []).forEach((name) => value.forEach((w) => pool.terms.push({ name, stat, value: w, enemy: x.column === 'target_stat_sources' || /^(NotStun|Stun)DamageTake/.test(stat) }))));
      }
      if (k === 'log' && x && x.name) [].concat(x.stat || x.stats || []).forEach((stat) => pool.terms.push({ name: x.name, stat, value: 0.12, enemy: false }));
      walk(x);
    });
  };
  roots.forEach(walk);
  return Object.fromEntries(Object.entries(pool).map(([k, v]) => [k, [...v]]));
}

function applyTeamFixture(labDir, log, loadout, wanted, seed) {
  const data = (f) => JSON.parse(fs.readFileSync(path.join(labDir, 'data', `${f}.json`), 'utf8'));
  const names = data('agents_registry');
  const nameOf = new Map(Object.entries(names).map(([n, x]) => [String(x.id), [n, x]]));
  const levels = data('mindscape-effects').agents;
  const kits = data('kit-effects');
  const next = random(seed * 7919 + 17);
  const pick = (list) => list[Math.floor(next() * list.length)];
  const team = loadout.avatars.map((a) => String(a.avatar_id));
  const swaps = [];
  team.forEach((id, k) => {
    const to = String(wanted[k]);
    if (!nameOf.has(id) || !nameOf.has(to) || team.includes(to) || swaps.some((x) => x.id === to)) return;
    swaps.push({ id: to, from: nameOf.get(id)[0], to: nameOf.get(to)[0], element: nameOf.get(to)[1].element, pool: poolOf(levels[to], (kits.agents || kits)[to]) });
    loadout.avatars[k].avatar_id = Number(to);
    loadout.avatars[k].mindscape = { level: Math.floor(next() * 7) };
  });
  let text = JSON.stringify(log);
  const alias = new Map(Object.entries(names).map(([n]) => [n, n]));
  const said = new Set([].concat(...['attacker'].map(() => (log.hits.values ? log.hits.values.attacker : log.hits.rows.map((r) => r[log.hits.columns.indexOf('attacker')])))));
  swaps.forEach((s) => {
    const spelt = [...said].find((n) => n === s.from) || [...said].find((n) => String(n).includes(s.from)) || alias.get(s.from);
    s.old = spelt;
    text = text.split(JSON.stringify(spelt)).join(JSON.stringify(`@@${s.to}`)).split(`(${spelt})`).join(`(@@${s.to})`);
  });
  const out = JSON.parse(text.split('@@').join(''));
  Object.keys(log).forEach((k) => { delete log[k]; });
  Object.assign(log, out);
  open(log.hits);
  open(log.buffSpans);
  open(log.skillStarts);
  const c = Object.fromEntries(log.hits.columns.map((n, i) => [n, i]));
  const end = Math.max(...log.hits.rows.map((r) => Number(r[c.time_s]) || 0));
  const windows = () => Array.from({ length: 3 + Math.floor(next() * 3) }, () => { const a = next() * end; return [a, a + 4 + next() * 25]; });
  const inside = (list, t) => list.some(([a, b]) => t >= a && t <= b);
  const add = (r, col, piece, glue) => { if (c[col] != null) r[c[col]] = r[c[col]] ? `${r[c[col]]}${glue}${piece}` : piece; };
  swaps.forEach((s) => {
    const p = s.pool;
    const as = new Map();
    log.hits.rows.forEach((r) => {
      if (r[c.attacker] !== s.to) return;
      const anomaly = String(r[c.skill_id]) === 'anomaly';
      const key = `${r[c.skill_id]}|${r[c.client_name]}|${Math.floor(r[c.time_s] / 20)}`;
      if (!as.has(key)) {
        as.set(key, {
          id: p.ids.length && next() < 0.7 ? pick(p.ids) : null, client: p.clients.length && next() < 0.6 ? pick(p.clients) : null,
          tag: p.tags.length && next() < 0.4 ? pick(p.tags).split('+').join('|') : null
        });
      }
      const x = as.get(key);
      if (!anomaly) {
        if (x.id && /^\d+$/.test(x.id)) r[c.skill_id] = Number(x.id);
        if (x.client) r[c.client_name] = x.client;
        if (next() < 0.8) r[c.element] = s.element;
      }
      if (x.tag) add(r, 'attack_tags', x.tag, '|');
      if (c.space_damage_multiplier != null && !anomaly && next() < 0.15) r[c.space_damage_multiplier] = pick([1.5, 1.7, 1.6, 2]);
      if (c.windswept_taken_multiplier != null && !anomaly && next() < 0.2) r[c.windswept_taken_multiplier] = pick([1.1, 1.35]);
      if (anomaly && c.unnamed_bonus_multiplier != null && next() < 0.4) r[c.unnamed_bonus_multiplier] = pick([1.05, 1.4]);
      if (anomaly && c.anomaly_crit_multiplier != null && next() < 0.4) { r[c.anomaly_crit_multiplier] = 1.5; r[c.crit] = next() < 0.8 ? 1 : r[c.crit]; add(r, 'other_modifiers', 'BuffCriticalDamageRatioDelta=0.5; BuffCriticalDelta=0.6', '; '); }
    });
    p.terms.forEach((t) => {
      if (next() < 0.35) return;
      const on = windows();
      const name = `${t.name} (${s.to})`;
      const own = next() < 0.5;
      const all = next() < 0.4;
      log.hits.rows.forEach((r) => {
        if (!inside(on, Number(r[c.time_s])) || (!t.enemy && !all && r[c.attacker] !== s.to)) return;
        const col = t.enemy ? 'target_stat_sources' : own ? 'attacker_stat_sources' : 'hit_modifier_sources';
        add(r, col, `${t.stat} ${t.value}${col === 'hit_modifier_sources' ? '' : ' (sum)'} = ${name} ${t.value}`, '; ');
        if (!t.enemy && next() < 0.5) add(r, 'other_modifiers', `${t.stat}=${/^Definitely/.test(t.stat) ? 1 : t.value}`, '; ');
      });
    });
    p.debuffs.forEach((d) => {
      const on = windows();
      log.hits.rows.forEach((r) => { if (inside(on, Number(r[c.time_s]))) add(r, 'enemy_debuffs', d, '; '); });
    });
    if (log.buffSpans && log.buffSpans.columns) {
      const at = Object.fromEntries(log.buffSpans.columns.map((n, i) => [n, i]));
      const enemy = log.hits.rows.map((r) => r[c.target]).find(Boolean);
      p.buffs.forEach((b) => [s.to, enemy].forEach((holder) => windows().forEach(([a, z]) => {
        const row = new Array(log.buffSpans.columns.length).fill(null);
        row[at.buff] = `${b} (${s.to})`;
        row[at.holder] = holder;
        row[at.start_s] = a;
        row[at.end_s] = z;
        log.buffSpans.rows.push(row);
      })));
    }
    if (log.skillStarts && log.skillStarts.columns) {
      const at = Object.fromEntries(log.skillStarts.columns.map((n, i) => [n, i]));
      p.starts.forEach((x) => windows().forEach(([a]) => {
        const row = new Array(log.skillStarts.columns.length).fill(null);
        row[at.time_s] = a;
        row[at.member] = s.to;
        row[at.skill] = x;
        log.skillStarts.rows.push(row);
      }));
    }
  });
  const stun = windows();
  log.hits.rows.forEach((r) => { if (inside(stun, Number(r[c.time_s]))) add(r, 'enemy_stats', 'Actor_StunDamageTakeRatio=0.3', '; '); });
  return swaps.map((s) => s.to);
}

module.exports = { applyTeamFixture };
