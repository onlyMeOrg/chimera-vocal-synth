import { expect, test } from "bun:test";
import { GESTURE_RECORD, LAYOUT_VERSION } from "../src/wasm/wire.ts";
import { wasmModule } from "./harness.ts";

function engine() {
  return new WebAssembly.Instance(wasmModule, {}).exports as WebAssembly.Exports & {
    memory: WebAssembly.Memory;
    chimera_layout_version(): number;
    chimera_gesture_record_size(): number;
    engine_new(rate: number): number;
    engine_free(handle: number): void;
    engine_render(handle: number, frames: number): number;
    engine_clock(handle: number): number;
    engine_telemetry(handle: number): number;
    engine_n_ph(handle: number): number;
    engine_n_or(handle: number): number;
  };
}

test("Rust and TypeScript agree on the gesture ABI", () => {
  const wasm = engine();
  expect(wasm.chimera_layout_version()).toBe(LAYOUT_VERSION);
  expect(wasm.chimera_gesture_record_size()).toBe(GESTURE_RECORD);
});

test("idle blocks advance the clock and expose consistent telemetry", () => {
  const wasm = engine();
  for (const rate of [16000, 48000]) {
    const handle = wasm.engine_new(rate);
    expect(handle).not.toBe(0);
    try {
      for (const size of [128, 71, 57]) {
        const output = wasm.engine_render(handle, size);
        expect(output).not.toBe(0);
        expect(new Float32Array(wasm.memory.buffer, output, size).every(Number.isFinite)).toBe(true);
        const clock = wasm.engine_clock(handle);
        const ptr = wasm.engine_telemetry(handle);
        expect(ptr).not.toBe(0);
        const header = new Float64Array(wasm.memory.buffer, ptr, 16);
        expect(header.every(Number.isFinite)).toBe(true);
        expect(header[10]).toBe(clock);
        expect(header[12]).toBe(wasm.engine_n_ph(handle));
        expect(header[13]).toBe(wasm.engine_n_or(handle));
      }
      // O relógio avança em passos de controle. Após 71 + 57, voltamos a uma fronteira exata.
      expect(wasm.engine_clock(handle)).toBeCloseTo(256 / rate, 9);
    } finally {
      wasm.engine_free(handle);
    }
  }
});
