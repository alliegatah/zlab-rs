'use strict';

const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const { random } = require('./compare-choices.js');

const [labDir, , logDir] = process.argv.slice(2, 5).map((p) => path.resolve(p));
const only = process.argv[5];
const PICKS = ['mindscape', 'engineId', 'refine', 'disc4', 'disc2'];

function element() {
  const own = { value: '', kids: [], on: {} };
  return {
    hidden: false, textContent: '', files: [],
    get kids() { return own.kids; },
    get value() { return own.value; },
    set value(v) { own.value = own.kids.some((k) => k.value === String(v)) ? String(v) : ''; },
    replaceChildren(...kids) { own.kids = kids; own.value = kids.length ? kids[0].value : ''; },
    append(...kids) { own.kids.push(...kids); },
    addEventListener(type, fn) { own.on[type] = fn; },
    fire(type) { return own.on[type]({ target: this }); }
  };
}

async function openPage(dir) {
  const at = {};
  const get = (id) => {
    if (!at[id]) {
      at[id] = element();
      const list = element();
      at[id].querySelector = () => list;
    }
    return at[id];
  };
  const ctx = vm.createContext({ console, navigator: {}, performance, structuredClone, setTimeout, clearTimeout, TextDecoder, TextEncoder, WebAssembly, t: (x) => x, tn: (x) => x, APP_STATE: {} });
  ctx.window = ctx;
  ctx.document = { getElementById: get, createElement: element };
  ctx.Option = function (text, value) { return { text, value: String(value) }; };
  ctx.fetch = async (url) => {
    const bytes = fs.readFileSync(path.join(dir, String(url).split('?')[0]));
    return { ok: true, json: async () => JSON.parse(bytes), arrayBuffer: async () => new Uint8Array(bytes).buffer };
  };
  const html = fs.readFileSync(path.join(dir, 'index.html'), 'utf8');
  for (const [, src] of html.matchAll(/<script src="([^"]+)"/g)) vm.runInContext(fs.readFileSync(path.join(dir, src), 'utf8'), ctx, { filename: src });
  while (/^$|Loading/.test(get('status').textContent)) await new Promise((r) => setTimeout(r, 5));
  return get;
}

function state(get) {
  if (get('lab').hidden) return { status: get('status').textContent };
  const none = (v) => (v === 'none' ? '0' : v);
  return {
    status: get('status').textContent,
    picks: ['agent', ...PICKS].map((id) => none(get(id).value)),
    lists: ['agent', ...PICKS].map((id) => get(id).kids.map((k) => `${none(k.value)} ${k.text}`)),
    rows: get('result').kids.map((r) => r.kids.map((c) => c.textContent)),
    unread: get('unread').hidden ? [] : get('unread').querySelector('ul').kids.map((k) => k.textContent)
  };
}

const choose = (get, id, file) => {
  const bytes = fs.readFileSync(file);
  get(id).files = [{ name: path.basename(file), text: async () => bytes.toString(), arrayBuffer: async () => new Uint8Array(bytes).buffer }];
  return get(id).fire('change');
};

(async () => {
  const pages = [await openPage(labDir), await openPage(path.dirname(__dirname))];
  const spent = [0, 0];
  let steps = 0;
  let wrong = 0;
  let noted = 0;
  const both = async (label, act) => {
    for (const [i, get] of pages.entries()) {
      const t = performance.now();
      await act(get);
      spent[i] += performance.now() - t;
    }
    const [a, b] = pages.map((get) => JSON.stringify(state(get)));
    steps += 1;
    noted += state(pages[0]).unread && state(pages[0]).unread.length ? 1 : 0;
    if (a !== b) {
      wrong += 1;
      const x = JSON.parse(a);
      const y = JSON.parse(b);
      Object.keys({ ...x, ...y }).filter((k) => JSON.stringify(x[k]) !== JSON.stringify(y[k])).forEach((k) => console.log(`${label} ${k}\n   ${JSON.stringify(x[k]).slice(0, 700)}\n   ${JSON.stringify(y[k]).slice(0, 700)}`));
    }
  };
  const next = random(Number(process.env.SEED) || 3);
  for (const name of fs.readdirSync(logDir).filter((f) => /^battle\d+_(?!loadout).*\.json$/.test(f) && (!only || f.startsWith(only)))) {
    const loadout = path.join(logDir, name.replace(/_.*/, '_loadout.json'));
    await both(`${name} log`, (get) => choose(get, 'log', path.join(logDir, name)));
    await both(`${name} loadout`, (get) => choose(get, 'loadout', loadout));
    for (let k = 0; k < (Number(process.env.STEPS) || 60); k += 1) {
      const id = ['agent', 'reset', ...PICKS, ...PICKS][Math.floor(next() * 12)];
      const at = next();
      await both(`${name} step ${k} ${id}`, (get) => {
        if (id === 'reset') return get(id).fire('click');
        const { kids } = get(id);
        if (kids.length) get(id).value = kids[Math.floor(at * kids.length)].value;
        return get(id).fire('change');
      });
    }
  }
  console.log(`${steps} steps, ${noted} with effects not priced, ${wrong} different; JavaScript ${Math.round(spent[0])} ms, Rust ${Math.round(spent[1])} ms`);
  process.exitCode = wrong ? 1 : 0;
})();
