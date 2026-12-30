'use strict';

globalThis.openLab = function (program, data) {
  const wasm = new WebAssembly.Instance(program).exports;
  const at = wasm.lab_new();
  const call = (name, inputs, ...rest) => {
    const held = inputs.map((bytes) => {
      const p = wasm.lab_alloc(bytes.length || 1) >>> 0;
      if (!p) throw new Error('Not enough memory for this file.');
      new Uint8Array(wasm.memory.buffer, p, bytes.length).set(bytes);
      return [p, bytes.length];
    });
    const size = wasm[name](at, ...held.flat(), ...rest) >>> 0;
    held.forEach(([p, n]) => wasm.lab_release(p, n || 1));
    if (!size) return null;
    const p = wasm.lab_alloc(size) >>> 0;
    wasm.lab_reply(at, p, size);
    const reply = JSON.parse(new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, p, size)));
    wasm.lab_release(p, size);
    if (reply.error) throw new Error(reply.error);
    return reply;
  };
  data.forEach(([name, bytes]) => call('lab_data', [name, bytes]));
  return call;
};
