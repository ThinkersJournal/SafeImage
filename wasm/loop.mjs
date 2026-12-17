// SPDX-License-Identifier: MIT OR Apache-2.0
// Bounded call loop over the built module (docs/Q7-WASM-LOOP.md). Usage: node wasm/loop.mjs <module.wasm> <side> <iterations> [leak]
import { readFileSync } from "node:fs";
const [wasmPath, side, iters, leak] = [process.argv[2], Number(process.argv[3]), Number(process.argv[4]), process.argv[5] === "leak"];
const { exports: x } = await WebAssembly.instantiate(new WebAssembly.Module(readFileSync(wasmPath)), {});
const rgb = new Uint8Array(side * side * 3);
for (let i = 0; i < rgb.length; i++) rgb[i] = (i * 2654435761 >>> 24) & 255;
const OUT = 8 * 32 + 1;
let prevMem = x.memory.buffer.byteLength;
const times = [];
for (let i = 0; i < iters; i++) {
  const t0 = performance.now();
  const inP = x.si_alloc(rgb.length), outP = x.si_alloc(OUT);
  new Uint8Array(x.memory.buffer, inP, rgb.length).set(rgb);
  const rc = x.si_pdq_dihedral(inP, rgb.length, side, side, outP);
  if (!leak) { x.si_free(inP, rgb.length); x.si_free(outP, OUT); }
  const dt = performance.now() - t0;
  times.push(dt);
  const mem = x.memory.buffer.byteLength;
  if (i < 5 || i % 50 === 0 || mem !== prevMem) console.log(`i=${i} rc=${rc} ms=${dt.toFixed(1)} mem=${(mem / 1048576).toFixed(1)}MiB${mem !== prevMem ? " (grew)" : ""}`);
  prevMem = mem;
}
times.sort((a, b) => a - b);
console.log(`n=${iters} side=${side} median=${times[times.length >> 1].toFixed(1)}ms max=${times[times.length - 1].toFixed(1)}ms finalMem=${(x.memory.buffer.byteLength / 1048576).toFixed(1)}MiB`);
