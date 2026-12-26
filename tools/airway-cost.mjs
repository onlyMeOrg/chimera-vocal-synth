// node tools/airway-cost.mjs antes.wasm depois.wasm antes-nativo depois-nativo
// O mesmo estímulo numérico de examples/airway_cost.rs. Nunca abre saída de áudio.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

const paths = process.argv.slice(2);
assert.equal(paths.length, 4);
const modules = paths.slice(0, 2).map(path => new WebAssembly.Module(readFileSync(path)));
for (const key of ["imports", "exports"]) {
  assert.deepEqual(WebAssembly.Module[key](modules[0]), WebAssembly.Module[key](modules[1]));
}

function render(module, moving) {
  const x = new WebAssembly.Instance(module, {}).exports;
  assert.equal(x.chimera_layout_version(), 1);
  assert.equal(x.chimera_gesture_record_size(), 272);
  const h = x.engine_new(48000);
  const records = x.engine_records(h);
  if (moving) {
    for (let i = 0; i < 10; i++) {
      const g = new Float64Array(x.memory.buffer, records + i * 272, 30);
      const t = i * 0.1;
      g.fill(NaN);
      g.set([t, t + 0.1, 0.02, 0.03, 1]);
      g[8] = i % 2 ? 0.65 : 0.15;
      g[15] = i % 2 ? 0.8 : 0;
    }
    x.engine_schedule(h, 10, 0, 1);
  }
  x.engine_set_gate(h, 1);
  const pcm = new Float32Array(48000);
  const memory = x.memory.buffer;
  const ptr = x.engine_render(h, 0);
  const view = new Float32Array(memory, ptr, 128);
  const start = performance.now();
  for (let i = 0; i < pcm.length; i += 128) {
    assert.equal(x.engine_render(h, 128), ptr);
    pcm.set(view, i);
  }
  const ms = performance.now() - start;
  assert.equal(x.memory.buffer, memory);
  assert.equal(x.engine_records(h), records);
  assert.ok(pcm.every(Number.isFinite) && pcm.some(v => Math.abs(v) > 0.01));
  x.engine_free(h);
  return { ms, pcm: Buffer.from(pcm.buffer) };
}

for (const moving of [false, true]) {
  const args = moving ? ["moving"] : [];
  const reference = render(modules[0], moving).pcm;
  for (const path of paths.slice(2)) {
    const hex = execFileSync(path, [...args, "--bits"], { encoding: "utf8" }).trim();
    assert.ok(reference.equals(Buffer.from(hex, "hex")), "PCM nativo e Wasm diferentes");
  }
  for (const native of [true, false]) {
    const times = [[], []];
    for (let i = -2; i < 10; i++) {
      for (const j of i % 2 ? [1, 0] : [0, 1]) {
        let ms;
        if (native) {
          ms = Number(execFileSync(paths[2 + j], args).toString().trim());
        } else {
          const sample = render(modules[j], moving);
          assert.ok(reference.equals(sample.pcm), "PCM diferente");
          ms = sample.ms;
        }
        if (i >= 0) times[j].push(ms);
      }
    }
    const summary = times.map(values => {
      values.sort((a, b) => a - b);
      return { median: (values[4] + values[5]) / 2, min: values[0], max: values[9] };
    });
    console.log(native ? "native" : "wasm", moving ? "moving" : "held", JSON.stringify(summary));
  }
}
