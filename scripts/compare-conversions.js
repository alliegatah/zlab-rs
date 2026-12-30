'use strict';

const { run } = require('./compare-common.js');
const { choicesFor } = require('./compare-choices.js');

const seen = new Set();
if (process.env.COVER) process.on('exit', () => require('node:fs').appendFileSync(process.env.COVER, `${[...seen].join('\n')}\n`));

const row = (key, c) => {
  if (c.id) seen.add(`${c.id}|${c.timeline === null ? 'kit' : 'timeline'}|${c.old === c.new ? 'same' : 'moved'}`);
  return {
    key: `${key}|${c.id}`, id: c.id, label: c.label, kind: c.kind || c.timeline || '', output: c.output, old: c.old, new: c.new,
    ...(key.includes('|all|') ? { input: c.input, exact: c.exact, why: c.why || '', holds: !!c.holds, caution: c.caution || '' } : {})
  };
};

run({
  flags: ['--analysis', '--price', '--conversions'],
  input: choicesFor,
  expected(lab, a, asked) {
    const M = lab.LoadoutModel;
    const out = Object.entries(asked).flatMap(([label, choices]) => a.actors.flatMap((m) => {
      const c = choices[m.name] || {};
      return M.timelineConversions(lab.registry, a, m.name, c).map((x) => row(`${label}|${m.name}|all|${/^Potential P/.test(x.why || '')}`, x))
        .concat(M.kitConversions(lab.registry, a, m.name, c).map((x, k) => row(`${label}|${m.name}|moved|${k}`, x)));
    }));
    Object.keys(lab.registry.mindscapes).filter((id) => /^\d+$/.test(id)).forEach((id) => {
      for (let from = 0; from < 7; from += 1) for (let to = 0; to < 7; to += 1) out.push({ key: `${from}-${to}|${id}|`, kind: M.mindscapeTimeline(lab.registry, id, from, to).join(' ') });
    });
    return out;
  }
});
