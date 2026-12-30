(function () {
  'use strict';

  const DATA = ['patches', 'agents_registry', 'da_stat_bases', 'effect-registry', 'gear-effects', 'kit-effects', 'potential-unlocks', 'mindscape-effects'];
  const PICKS = ['mindscape', 'engineId', 'refine', 'disc4', 'disc2'];
  const MOST_WORKERS = navigator.deviceMemory <= 4 || (navigator.hardwareConcurrency || 4) <= 4
    || navigator.userAgentData?.mobile || /Android|iPhone|iPad/i.test(navigator.userAgent) ? 2 : 8;
  const $ = (id) => document.getElementById(id);
  const text = new TextDecoder();
  const files = {};
  let program;
  let data;
  let lab;
  let searches = 0;
  const busy = [];

  const load = async (url) => {
    const r = await fetch(url);
    if (!r.ok) throw new Error(`${url} did not load (${r.status})`);
    return new Uint8Array(await r.arrayBuffer());
  };

  const ask = (...args) => {
    try {
      lab = lab || openLab(program, data);
      return lab(...args);
    } catch (e) {
      if (!(e instanceof WebAssembly.RuntimeError)) throw e;
      lab = null;
      throw new Error('The Lab could not read this battle.');
    }
  };
  const fill = (id, options, value) => {
    $(id).replaceChildren(...options.map(([v, label]) => new Option(label, v)));
    $(id).value = String(value);
  };
  const line = (tag, content) => {
    const el = document.createElement(tag);
    el.textContent = content;
    return el;
  };

  function show(view) {
    stopSearch();
    fill('agent', view.agents.map((a) => [a, a]), view.agent);
    fill('mindscape', [0, 1, 2, 3, 4, 5, 6].map((n) => [n, `M${n}`]), view.mindscape);
    fill('engineId', view.engines.map((e) => [e.id, e.name]), view.engine);
    fill('refine', [1, 2, 3, 4, 5].map((n) => [n, `R${n}`]), view.refine);
    const sets = view.sets.map((s) => [s.id, s.name]);
    fill('disc4', sets, view.four);
    fill('disc2', sets, view.two);
    $('status').textContent = view.status;
    $('result').replaceChildren(...view.rows.map((r) => {
      const row = document.createElement('tr');
      row.append(...[r.name, r.played, r.priced, r.change].map((x) => line('td', x)));
      return row;
    }));
    $('unread').hidden = !view.unread.length;
    $('unread').querySelector('ul').replaceChildren(...view.unread.map((x) => line('li', x)));
    $('lab').hidden = false;
  }

  const view = (worn) => show(ask('lab_view', [new TextEncoder().encode($('agent').value)], worn ? 1 : 0, ...PICKS.map((id) => Number($(id).value))));

  function stopSearch() {
    searches += 1;
    busy.splice(0).forEach((w) => w.terminate());
    $('best').hidden = true;
  }

  function helper() {
    const w = new Worker('js/worker.js');
    busy.push(w);
    w.postMessage({ program, data, log: files.log, loadout: files.loadout });
    return (agent, numbers) => new Promise((done, fail) => {
      w.onmessage = ({ data: m }) => (m.error ? fail(new Error(m.error)) : done(m.found));
      w.onerror = () => fail(new Error('The search could not start.'));
      w.postMessage({ agent, numbers });
    });
  }

  function showBest(rows) {
    rows.sort((a, b) => b.value - a.value);
    $('best-rows').replaceChildren(...rows.map((r) => {
      const row = document.createElement('tr');
      row.append(...[r.engine, r.four, r.two, r.mains, r.subs, r.dps, r.change].map((x) => line('td', x)));
      return row;
    }));
  }

  async function findBest() {
    stopSearch();
    const mine = searches;
    const agent = new TextEncoder().encode($('agent').value);
    const numbers = [...PICKS, 'subs'].map((id) => Number($(id).value));
    const rows = [];
    let tried = 0;
    let engines = 0;
    let next = 0;
    let finished = 0;
    $('best').hidden = false;
    $('best-rows').replaceChildren();
    $('best-status').textContent = 'Searching…';
    const work = async (search) => {
      while (next < engines) {
        const k = next;
        next += 1;
        const found = await search(agent, [...numbers, k]);
        if (mine !== searches) return;
        finished += 1;
        tried += found.tried;
        rows.push(...found.rows);
        showBest(rows);
        $('best-status').textContent = `Searched ${finished} of ${engines} W-Engines…`;
      }
    };
    engines = ask('lab_best', [agent], ...numbers, 1e6).engines;
    try {
      const count = Math.min(navigator.hardwareConcurrency || 4, MOST_WORKERS, engines);
      await Promise.all(Array.from({ length: count }, () => work(helper())));
    } finally {
      if (mine === searches) busy.splice(0).forEach((w) => w.terminate());
    }
    if (mine === searches) $('best-status').textContent = `${tried.toLocaleString('en-GB')} builds priced.`;
  }

  function open() {
    if (!data || !files.log || !files.loadout) return;
    show(ask('lab_open', [files.log, files.loadout]));
  }

  async function start() {
    const [wasm, ...bytes] = await Promise.all([load('lab.wasm'), ...DATA.map((name) => load(`data/${name}.json`))]);
    program = await WebAssembly.compile(wasm);
    data = DATA.map((name, i) => [new TextEncoder().encode(name), bytes[i]]);
    $('status').textContent = 'Choose a combat log and its loadout file.';
    open();
  }

  const guard = (fn) => async (event) => {
    try { await fn(event); } catch (e) { $('lab').hidden = true; $('status').textContent = e.message; }
  };
  ['log', 'loadout'].forEach((id) => $(id).addEventListener('change', guard(async (event) => {
    const file = event.target.files[0];
    files[id] = null;
    stopSearch();
    $('lab').hidden = true;
    if (!file) return;
    const bytes = new Uint8Array(await file.arrayBuffer());
    try { JSON.parse(text.decode(bytes)); } catch (e) { throw new Error(`${file.name} is not valid JSON.`); }
    files[id] = bytes;
    open();
  })));
  $('agent').addEventListener('change', guard(() => view(true)));
  $('subs').addEventListener('change', guard(() => { if (!$('best').hidden) return findBest(); }));
  $('find').addEventListener('click', guard(findBest));
  $('reset').addEventListener('click', guard(() => view(true)));
  PICKS.forEach((id) => $(id).addEventListener('change', guard(() => view(false))));
  guard(start)();
})();
