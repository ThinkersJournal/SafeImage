# Q7: a 512 x 512 `si_pdq_dihedral` loop, measured in Node and in local workerd

Q7 (the workerd proof of the pdq module: cold start, memory, CPU fit) **stays unproven**. This page records
what a bounded call loop measured, so a host can repeat it; it makes no claim about any other run.
`wasm/loop.mjs` is the Node loop.

## Setup

Module: the CI artifact `safeimage-wasm-39eb278b` (main at 0.3.44), 64,885 bytes. Frame: 512 x 512
pseudo-random RGB (786,432 bytes). Each call allocates the input and the output with `si_alloc`, calls
`si_pdq_dihedral`, and (unless stated) frees both with `si_free`.

## Node (V8, Node 26.5.0, Windows)

| Loop | Calls | Per call | Linear memory |
|---|---|---|---|
| Buffers freed after each call | 300 | median 11.2 ms, max 19.0 ms (first call), no upward trend | 4.0 MiB from the first call to the last |
| Buffers not freed | 200 | median 12.2 ms, max 17.6 ms, no upward trend | about 0.77 MiB more per call: 36.9 MiB at call 43, 121.9 MiB at 157, 153.9 MiB at 200 |

## Local workerd

`workerd` 1.20261216.1 (`npm init -y && npm i workerd --ignore-scripts` in an empty directory; run
`<pkg>/bin/workerd serve config.capnp` with a config of one `worker` and one `wasm` module binding). A worker
bound to the module, instantiated at global scope, ran the same loop per request (`?n=<calls>&side=512&leak=0|1`),
compatibility date 2026-12-01, no CPU or memory limit configured. The worker and config are about 30 lines and
are not kept in the repository.

| Request | Calls | Time | Linear memory after |
|---|---|---|---|
| freed | 1, 10, 100, 100, 100 | 20, 116, 1104, 1099, 1096 ms (about 11 ms per call, no trend) | 4 MiB |
| freed | 1000, 1000, 1000 | 11171, 11213, 11192 ms | 4 MiB |
| not freed | 60 each, four requests | 674, 714, 739, 783 ms | 48.6, 93.3, 138.9, 183.9 MiB |

In all, 3,591 calls over 15 requests.

## Local workerd through the typed wrapper

Same `workerd` and settings, but the worker imports the package's own files (`index.js`, `loader.js`,
`codec.js`, `safeimage.js` from `wasm/npm/` at 0.3.48 sources) and the module from the CI artifact
`safeimage-wasm-39eb278b` (crate version 0.3.44, ABI 5). It calls `SafeImage.create(module)` once at the first
request, then `pdqDihedral` on a 512 x 512 frame per call (`?n=<calls>&side=<n>`). The wrapper does not expose
the module's memory, so memory was not read here.

| Request | Calls | Time | Per call |
|---|---|---|---|
| 512 x 512 | 1, 10, 100, 100, 500, 1000 | 19, 121, 1111, 1314, 5659, 11607 ms | about 11 to 13 ms, no trend |
| 1024 x 1024 | 100 | 10298 ms | about 103 ms |

`SafeImage.create` took 1 ms; `abiVersion` returned 5 and `crateVersion()` returned 0.3.44 inside workerd. In
all, 1,811 calls over 7 requests, every one returned a result (no error, no restart). The cold start of a
production isolate is not measured: the process stayed up between requests.

## To close Q7

Run the published package's `SafeImage.pdq` loop inside workerd under production limits, logging the
iteration count and `memory.buffer` size per request (the wrapper would need to expose it), and report cold
start, per-call time and memory.
