'use strict';

importScripts('lab.js');

let call;

onmessage = ({ data: m }) => {
  try {
    if (m.program) {
      call = openLab(m.program, m.data);
      call('lab_open', [m.log, m.loadout]);
    } else {
      postMessage({ found: call('lab_best', [m.agent], ...m.numbers) });
    }
  } catch (e) {
    postMessage({ error: e instanceof WebAssembly.RuntimeError ? 'The Lab could not search this battle.' : e.message });
  }
};
