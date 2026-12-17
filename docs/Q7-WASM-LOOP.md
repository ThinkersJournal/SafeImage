# Q7: a 512 x 512 `si_pdq_dihedral` loop, measured outside workerd

Community's local spike of 2026-10-10 (workerd under `wrangler dev`) ran a 512 x 512 `si_pdq_dihedral`
loop. Its latencies were 50, 511, 22, 122, 536, 2089 and 10268 ms, then the runtime crashed twice.
The iteration count per request was not logged and the cause was not diagnosed. **Q7 stays unproven:
the crashes are not reproduced.** This page records what the module does under a bounded loop in
Node (V8) and in local workerd so the question narrows; a host can repeat the Node loop with `wasm/loop.mjs`.

## What was measured

Module: the CI artifact `safeimage-wasm-39eb278b` (main at 0.3.44), 64,885 bytes. Host: Node 26.5.0 on
Windows. Frame: 512 x 512 pseudo-random RGB (786,432 bytes). Each call allocates the input and the
output with `si_alloc`, calls `si_pdq_dihedral`, and (normally) frees both with `si_free`.

| Loop | Calls | Per call | Linear memory |
|---|---|---|---|
| Buffers freed after each call | 300 | median 11.2 ms, max 19.0 ms (first call), no upward trend | 4.0 MiB from the first call to the last; never grew again |
| Buffers never freed (`leak`) | 200 | median 12.2 ms, max 17.6 ms, no upward trend | grew by about 0.77 MiB per call: 36.9 MiB at call 43, 121.9 MiB at 157, 153.9 MiB at 200 |

## The same loop in local workerd

`workerd` 1.20261216.1 (npm `workerd`, Windows 64) installs and runs; no build slot is needed. A worker bound
to the module (`wasm` module binding, instantiated at global scope) ran the same loop per request
(`?n=<calls>&side=512&leak=0|1`), compatibility date 2026-12-01, no CPU or memory limit configured:

Setup, in an empty directory: `npm init -y && npm i workerd --ignore-scripts` (installs `workerd` 1.20261216.1
and its platform binary; `<pkg>/bin/workerd serve config.capnp` runs a config with one `worker` and one `wasm`
module binding). The worker and config are about 30 lines and are not kept in the repository.
The spike's own loop (Community, 2026-10-10) is **unrecoverable**: per Community's report (not read by this lane)
it lived untracked in a worktree that was removed and was never committed, so whether it called `si_free`,
its calls per request and its `n` are unknown. Only the frame size (512 x 512) is recorded.

| Request | Calls | Time | Linear memory after |
|---|---|---|---|
| freed | 1, 10, 100, 100, 100 | 20, 116, 1104, 1099, 1096 ms (about 11 ms per call, no trend) | 4 MiB |
| freed | 1000, 1000, 1000 | 11171, 11213, 11192 ms | 4 MiB |
| never freed | 60 each, four requests | 674, 714, 739, 783 ms | 48.6, 93.3, 138.9, 183.9 MiB |

- No crash, in 3,591 calls over 15 requests. Local workerd did not enforce a 128 MB limit here (183.9 MiB ran).
- A single request of about 900 to 1000 calls takes about 10 to 11 s at 512 x 512. That matches the spike's
  10,268 ms request **if** that request ran roughly 900 calls; the spike did not log its count. This is a
  candidate for the latency climb (the per-request count rising), not a finding.
- The crashes are **not reproduced**. The spike used a different workerd build (October), `wrangler dev`,
  and code that cannot be recovered.

## What follows, and what does not

- The module itself holds no state between calls and does not grow when the host frees its buffers:
  the working set of one 512 x 512 hash fits inside the first 4 MiB, far under the 128 MB isolate limit.
- A host that does **not** call `si_free` for the input and output of each call leaks the whole frame
  per call. At 512 x 512 that crosses 128 MiB at about call 165, which is the shape of a crash after
  a few hundred calls. The npm wrapper frees in a `finally`; a hand-written loop over the raw exports
  may not. This fits the crash and is a candidate, nothing more: the spike's code cannot be read.
- Latency did not rise with iteration count in Node or in workerd in either loop, so the module's own work
  does not explain a 50 ms to 10 s climb; a rising per-request call count would.

## To close Q7

Run `node wasm/loop.mjs <module.wasm> 512 <n> [leak]` for the same numbers on your host, then run the
published package's `SafeImage.pdq` loop inside workerd with the iteration count and `memory.buffer`
size logged per request, under production limits (the 128 MB isolate limit was not enforced locally). Report cold start, per-call time and memory against the 128 MB limit.
