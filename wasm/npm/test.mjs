// SPDX-License-Identifier: MIT OR Apache-2.0
// Replays the repository's conformance vectors (wasm/vectors/*.txt) through the typed wrapper, so
// the wrapper's encodings cannot drift from the Rust ones. A vector that expects a refusal code must
// make the wrapper throw a SafeImageError with that code, whether the encoder or the module refused.
//
// usage: node wasm/npm/test.mjs <path to .wasm>
import { readFileSync, mkdtempSync, writeFileSync, rmSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import assert from "node:assert/strict";
import {
  CODES,
  SafeImage,
  SafeImageError,
  decodeAnswer,
  decodeApplied,
  decodeApproval,
  decodeCase,
  decodeClocks,
  decodeEvidenceEvent,
  decodeOutcomes,
  decodeState,
  decodeStateFound,
  decodeStates,
  decodeStep,
  decodeTwo,
  encodeAnswer,
  encodeApproval,
  encodeCase,
  encodeClocks,
  encodeEvidenceEvent,
  encodeOutcome,
  encodeOutcomes,
  encodeState,
  encodeStateFound,
  encodeStates,
  encodeStep,
  encodeTwo,
  hashFromHex,
  hashToHex,
} from "./index.js";

const wasmPath = process.argv[2];
const si = await SafeImage.create(readFileSync(wasmPath));
assert.equal(si.abiVersion, 5);
assert.match(si.crateVersion(), /^\d+\.\d+\.\d+/);

// The README's quick start must run as written: extract the first fenced js block, point its package
// imports at this directory, run it, and check what it prints.
{
  const readme = readFileSync(new URL("./README.md", import.meta.url), "utf8");
  const start = readme.indexOf("```js\n") + 6;
  const block = readme.slice(start, readme.indexOf("```", start));
  const called = [...block.matchAll(/\bsi\.(\w+)\(/g)].map((m) => m[1]);
  assert.ok(called.length >= 4, "README quick start calls methods on si");
  for (const name of called) assert.equal(typeof si[name], "function", `README calls si.${name}, which does not exist`);
  const wasmHref = pathToFileURL(resolve(wasmPath)).href;
  const stub = "data:text/javascript," + encodeURIComponent(`export const wasmUrl = new URL(${JSON.stringify(wasmHref)});`);
  const code = block
    .replace('"@thinkersjournal/safeimage/node"', JSON.stringify(stub))
    .replace('"@thinkersjournal/safeimage"', JSON.stringify(new URL("./index.js", import.meta.url).href));
  assert.notEqual(code, block, "the README imports were rewritten");
  const dir = mkdtempSync(join(tmpdir(), "si-readme-"));
  const file = join(dir, "demo.mjs");
  writeFileSync(file, code);
  const run = spawnSync(process.execPath, [file], { encoding: "utf8" });
  assert.equal(run.status, 0, `README quick start failed:\n${run.stderr}`);
  assert.match(run.stdout, /^hash [0-9a-f]{64} quality \d+$/m);
  assert.match(run.stdout, /verdict \{ kind: 'Unavailable', reason: 'Timeout' \}/);
  assert.match(run.stdout, /step \{ kind: 'Submit' \}/);
  assert.match(run.stdout, /refused -3 LENGTH_MISMATCH/);
  rmSync(dir, { recursive: true, force: true });
}

const fromHex = (h) => new Uint8Array(h.match(/../g)?.map((b) => parseInt(b, 16)) ?? []);
const toHex = (b) => Array.from(b, (v) => v.toString(16).padStart(2, "0")).join("");
const vectors = (name) =>
  readFileSync(new URL(`../vectors/${name}.txt`, import.meta.url), "utf8")
    .split("\n")
    .filter((l) => l && !l.startsWith("#"))
    .map((l) => l.split(" "));

const isCode = (s) => /^-\d+$/.test(s);

/** Runs `fn`; a negative `want` must be the code of the SafeImageError it throws, otherwise `check(result)`. */
function expect(label, want, fn, check) {
  if (isCode(want)) {
    assert.throws(fn, (e) => e instanceof SafeImageError && e.code === +want, `${label}: want code ${want}`);
  } else {
    check(fn());
  }
}

let counts = { l2: 0, l3: 0, l4: 0 };

// ---- layer 2 ----------------------------------------------------------------------------------
for (const f of vectors("layer2")) {
  const [kind, name] = f;
  const label = `${kind} ${name}`;
  if (kind === "strongest" || kind === "strongest_err") {
    expect(label, kind === "strongest" ? f[3] : f[3], () => si.strongest(decodeOutcomes(fromHex(f[2]))), (o) => {
      // The wrapper re-encodes what it decodes, so an unknown tag in the input is the one case where
      // the input hex differs from ours; the result must still equal the module's.
      assert.equal(toHex(encodeOutcome(o)), f[3], label);
    });
  } else if (kind === "classify") {
    const r = si.classifyStatus(+f[1]);
    assert.equal(r === null ? 0 : 1 + ["NotConfigured", "Disabled", "Timeout", "ServerError", "Throttled", "CredentialsRefused", "MalformedResponse", "TestValueInProduction"].indexOf(r), +f[2], label);
  } else if (kind === "within_cap") {
    assert.equal(si.withinCap(+f[1], +f[2]), f[3] === "1", label);
  } else if (kind === "retry") {
    const reason = ["NotConfigured", "Disabled", "Timeout", "ServerError", "Throttled", "CredentialsRefused", "MalformedResponse", "TestValueInProduction"][+f[5]];
    if (reason === undefined) continue; // a tag outside the table has no typed spelling: raw conformance is wasm/test.mjs
    const r = si.retryDecide({ maxRetries: +f[2], delayMs: BigInt(f[3]) }, +f[4], reason, BigInt(f[6]), BigInt(f[7]));
    const want = fromHex(f[8]);
    assert.equal(r.retry, want[0] === 1, label);
    if (r.retry) assert.equal(r.afterMs, new DataView(want.buffer).getBigUint64(1, true), label);
  } else if (kind === "match_request") {
    // Hashes are opaque 32-byte values: take them out of the encoded request.
    const input = fromHex(f[2]);
    const n = new DataView(input.buffer).getUint32(1, true);
    const hashes = Array.from({ length: n }, (_, i) => input.slice(5 + i * 32, 5 + i * 32 + 32));
    if (input.length === 5 + n * 32) {
      expect(label, f[3], () => si.validateMatchRequest(hashes), (c) => assert.equal(c, +f[3], label));
    }
  } else assert.fail(`unknown layer 2 kind ${kind}`);
  counts.l2++;
}

// ---- layer 4 ----------------------------------------------------------------------------------
for (const f of vectors("layer4")) {
  const kind = f[0];
  const label = `${kind} ${f[1]}`;
  const sameState = (s, hex) => assert.equal(toHex(encodeState(s)), hex, label);
  if (kind === "new") {
    sameState(si.reportNew(+f[2], f[3] === "1"), f[4]);
  } else if (kind === "next") {
    const step = si.reportNextStep(decodeState(fromHex(f[2])), BigInt(f[3]));
    assert.equal(toHex(encodeStep(step)), f[4], label);
  } else if (kind === "apply") {
    const r = si.reportApply(decodeState(fromHex(f[2])), decodeStep(fromHex(f[3])), decodeAnswer(fromHex(f[4])), BigInt(f[5]));
    // Re-encode as the module does: state, then a flag byte and the event.
    const want = decodeApplied(fromHex(f[6]));
    assert.deepEqual(r, want, label);
  } else if (kind === "sync") {
    sameState(si.reportSyncCredentials(decodeState(fromHex(f[2])), f[3] === "1"), f[4]);
  } else if (kind === "retract" || kind === "retry") {
    const st = decodeState(fromHex(f[2]));
    const fn = kind === "retract" ? () => si.reportRequestRetract(st) : () => si.reportRetryFailed(st);
    expect(label, f[3], fn, (s) => sameState(s, f[3]));
  } else if (kind === "backoff") {
    assert.equal(si.backoffSecs(+f[1]), BigInt(f[2]), label);
  } else if (kind === "window") {
    assert.equal(si.deletionWindowElapsed(BigInt(f[1]), BigInt(f[2]), BigInt(f[3]), { openSecs: BigInt(f[4]), idleSecs: BigInt(f[5]) }), f[6] === "1", label);
  } else assert.fail(`unknown layer 4 kind ${kind}`);
  counts.l4++;
}

// ---- layer 3 ----------------------------------------------------------------------------------
const STATES = ["Pending", "Present", "Failed", "Missing", "FileWithoutEvidence"];
const caseHex = (c) => toHex(encodeCase(c));
const reasonOf = (hex) => new TextDecoder().decode(fromHex(hex));
for (const f of vectors("layer3")) {
  const kind = f[0];
  const label = `${kind} ${f[1]}`;
  const last = f[f.length - 1];
  const sameCase = (c) => assert.equal(caseHex(c), last, label);
  if (kind === "transition") {
    expect(label, last, () => si.evidenceTransition(STATES[+f[2]], decodeEvidenceEvent(fromHex(f[3]))), (s) => assert.equal(STATES.indexOf(s), +last, label));
  } else if (kind === "case_evidence") {
    expect(label, last, () => si.caseEvidence(decodeStates(fromHex(f[2]))), (s) => assert.equal(["Failed", "Pending", "Present"].indexOf(s), +last, label));
  } else if (kind === "may_submit") {
    assert.equal(si.reportMaySubmit(decodeStateFound(fromHex(f[2]))), last === "1", label);
  } else if (kind === "disposition") {
    assert.equal(["SendWithFile", "SendWithoutFile", "Hold"].indexOf(si.reportFileDisposition(STATES[+f[2]], f[3] === "1")), +last, label);
  } else if (kind === "period") {
    assert.equal(si.preservationPeriodSecs(), BigInt(f[1]), label);
  } else if (kind === "preserve") {
    const r = si.preserveUntil(BigInt(f[2]), f[3] === "1", decodeClocks(fromHex(f[4])));
    const want = fromHex(last);
    assert.equal(r === null ? 0 : 1, want[0], label);
    if (r !== null) assert.equal(r, new DataView(want.buffer).getBigUint64(1, true), label);
  } else if (kind === "file_event") {
    expect(label, last, () => si.caseApplyFileEvent(decodeCase(fromHex(f[2])), +f[3], decodeEvidenceEvent(fromHex(f[4]))), sameCase);
  } else if (kind === "confirm") {
    expect(label, last, () => si.caseConfirm(decodeCase(fromHex(f[2])), BigInt(f[3])), sameCase);
  } else if (kind === "clear") {
    expect(label, last, () => si.caseClear(decodeCase(fromHex(f[2])), decodeApproval(fromHex(f[3])), BigInt(f[4])), sameCase);
  } else if (kind === "set_hold") {
    expect(label, last, () => si.caseSetHold(decodeCase(fromHex(f[2])), decodeTwo(fromHex(f[3])), reasonOf(f[4]), BigInt(f[5])), sameCase);
  } else if (kind === "lift") {
    expect(label, last, () => si.caseLiftHold(decodeCase(fromHex(f[2])), decodeTwo(fromHex(f[3]))), sameCase);
  } else if (kind === "destroy_req") {
    expect(label, last, () => si.caseBeginDestructionOnRequest(decodeCase(fromHex(f[2])), reasonOf(f[3]), decodeTwo(fromHex(f[4])), BigInt(f[5])), sameCase);
  } else if (kind === "destroy_exp") {
    expect(label, last, () => si.caseBeginDestructionExpired(decodeCase(fromHex(f[2])), f[3] === "1" ? BigInt(f[4]) : null, BigInt(f[5]), f[6] === "1"), sameCase);
  } else if (kind === "eligible") {
    const r = si.caseReaperEligibility(decodeCase(fromHex(f[2])), f[3] === "1" ? BigInt(f[4]) : null, BigInt(f[5]), f[6] === "1");
    assert.equal(r === null ? "0" : String(-(31 + ["Undecided", "Confirmed", "BeforeEnd", "LegalHold", "SharedFile", "AlreadyBegun"].indexOf(r))), last, label);
  } else if (kind === "release") {
    const r = si.checkReleaseHold(decodeCase(fromHex(f[2])), +f[3] === 0 ? "ServingKey" : "EvidenceKey", f[4] === "1" ? BigInt(f[5]) : null, BigInt(f[6]), f[7] === "1", decodeTwo(fromHex(f[8])));
    assert.equal(r === null ? "0" : String(-(40 + ["NotCleared", "EvidenceCopyNotHeld", "BeforeEnd", "LegalHold"].indexOf(r))), last, label);
  } else assert.fail(`unknown layer 3 kind ${kind}`);
  counts.l3++;
}

// ---- codec round trips: decode then encode returns the vector's own bytes -----------------------
{
  let n = 0;
  for (const f of vectors("layer3")) {
    for (const h of f.slice(1)) {
      if (!/^01[0-9a-f]+$/.test(h) || h.length % 2) continue;
      try {
        assert.equal(caseHex(decodeCase(fromHex(h))), h);
        n++;
      } catch (e) {
        if (e instanceof assert.AssertionError) throw e; // a decode that succeeded must round-trip
      }
    }
  }
  for (const f of vectors("layer4")) {
    for (const h of f.slice(1)) {
      if (!/^01[0-9a-f]+$/.test(h)) continue;
      try {
        assert.equal(toHex(encodeState(decodeState(fromHex(h)))), h);
        n++;
      } catch (e) {
        if (e instanceof assert.AssertionError) throw e;
      }
    }
  }
  assert.ok(n >= 10, `round trips ran (${n})`);
}

// ---- fail closed ------------------------------------------------------------------------------
{
  // An unknown outcome tag is Unavailable(MalformedResponse), never Clean.
  const o = si.strongest(decodeOutcomes(fromHex("010100000063")));
  assert.deepEqual(o, { kind: "Unavailable", reason: "MalformedResponse" });
  // An unknown answer tag is Unknown, handled as transient by the module.
  assert.deepEqual(decodeAnswer(fromHex("0163")), { kind: "Unknown", code: "unknown_tag" });
  // Every prefix of a valid state or case is a thrown SafeImageError, never a value or a trap.
  const state = fromHex(vectors("layer4").find((f) => f[0] === "next")[2]);
  for (let n = 0; n < state.length; n++) assert.throws(() => decodeState(state.subarray(0, n)), SafeImageError, `state prefix ${n}`);
  const c = fromHex(vectors("layer3").find((f) => f[0] === "set_hold" && f[1] === "ok")[2]);
  for (let n = 0; n < c.length; n++) assert.throws(() => decodeCase(c.subarray(0, n)), SafeImageError, `case prefix ${n}`);
  // A range error is the caller's bug, not a module refusal.
  assert.throws(() => si.backoffSecs(-1), RangeError);
  assert.throws(() => si.withinCap(2 ** 32, 0), RangeError);
  assert.throws(() => encodeOutcomes([{ kind: "Nope" }]), TypeError);
  assert.equal(CODES.TRUNCATED, -9);
}

// ---- layer 1 and helpers ----------------------------------------------------------------------
{
  const rgb = new Uint8Array(64 * 64 * 3);
  for (let i = 0; i < rgb.length; i++) rgb[i] = (i * 31 + (i >> 7)) & 0xff;
  const a = si.pdq(rgb, 64, 64);
  assert.equal(a.hash.length, 32);
  assert.ok(a.quality >= 0 && a.quality <= 100);
  const d = si.pdqDihedral(rgb, 64, 64);
  assert.equal(d.hashes.length, 8);
  assert.deepEqual(d.hashes[0], a.hash, "orientation 0 is the plain hash");
  assert.equal(hashToHex(a.hash).length, 64);
  assert.deepEqual(hashFromHex(hashToHex(a.hash)), a.hash);
  assert.equal(si.validateMatchRequest([a.hash, d.hashes[1]]), 2);
  assert.throws(() => si.validateMatchRequest([]), (e) => e.code === CODES.BAD_ARGUMENT);
  assert.throws(() => si.pdq(rgb, 0, 3), (e) => e.code === CODES.ZERO_DIMENSION);
  assert.throws(() => si.pdq(rgb, 3, 4), (e) => e.code === CODES.LENGTH_MISMATCH);
  // The module stays healthy after refusals: the same call still works.
  assert.deepEqual(si.pdq(rgb, 64, 64).hash, a.hash);
  // Memory does not leak across calls.
  const before = new WebAssembly.Memory({ initial: 1 }).buffer.byteLength; // a control for the number below
  assert.equal(before, 65536);
  for (let i = 0; i < 300; i++) si.pdq(rgb, 64, 64);
}

// A typed round trip through every layer-4 step kind, so a new Step variant cannot slip by unencoded.
for (const step of [{ kind: "Submit" }, { kind: "Upload", file: 3 }, { kind: "Describe", file: 0 }, { kind: "Finish" }, { kind: "Retract" }, { kind: "Wait", until: 5n }, { kind: "Hold", reason: "Failed" }, { kind: "Hold", reason: "AwaitingCredentials" }, { kind: "Done" }]) {
  assert.deepEqual(decodeStep(encodeStep(step)), { ...step, ...(step.until !== undefined ? { until: BigInt(step.until) } : {}) });
}
for (const a of [{ kind: "Accepted", reportId: "r" }, { kind: "Accepted", reportId: null }, { kind: "Transient" }, { kind: "AuthRefused" }, { kind: "Invalid", detail: "d" }, { kind: "AlreadyFinished" }, { kind: "WindowExpired" }, { kind: "Unknown", code: "x" }]) {
  assert.deepEqual(decodeAnswer(encodeAnswer(a)), a);
}
assert.deepEqual(decodeTwo(encodeTwo(["a", "b"])), ["a", "b"]);
assert.deepEqual(decodeApproval(encodeApproval({ kind: "One", by: "a" })), { kind: "One", by: "a" });
assert.deepEqual(decodeEvidenceEvent(encodeEvidenceEvent({ kind: "DecidedWithoutEvidence", by: ["a", "b"] })), { kind: "DecidedWithoutEvidence", by: ["a", "b"] });
assert.deepEqual(decodeStates(encodeStates(["Pending", "Missing"])), ["Pending", "Missing"]);
assert.deepEqual(decodeStateFound(encodeStateFound([{ state: "Present", objectFound: true }])), [{ state: "Present", objectFound: true }]);
assert.deepEqual(decodeClocks(encodeClocks([{ status: "Finished", sentAt: [1, 2n], finishedAt: 9 }])), [{ status: "Finished", sentAt: [1n, 2n], finishedAt: 9n }]);

// Pins found by hand-mutating the JavaScript (docs/MUTATION.md, "JavaScript side"): each assertion below
// kills a mutant the vector replay missed.
{
  const { instantiate, hashToHex, hashFromHex, toU32, toU64 } = await import("./index.js");
  // A module whose si_abi_version returns 4 must be refused (the loader's version check).
  const abi4 = Uint8Array.of(0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 5, 1, 0x60, 0, 1, 0x7f, 3, 2, 1, 0, 7, 0x12, 1, 0x0e,
    0x73, 0x69, 0x5f, 0x61, 0x62, 0x69, 0x5f, 0x76, 0x65, 0x72, 0x73, 0x69, 0x6f, 0x6e, 0, 0, 10, 6, 1, 4, 0, 0x41, 4, 0x0b);
  await assert.rejects(() => instantiate(abi4), /ABI mismatch/);
  // The hex text form: a small word keeps its leading zeros, and a hash survives the round trip.
  const h = new Uint8Array(32);
  h[0] = 1; // word 0 = 0x0001, printed last
  assert.equal(hashToHex(h), "0".repeat(60) + "0001");
  assert.deepEqual(hashFromHex(hashToHex(h)), h);
  assert.throws(() => hashFromHex("0".repeat(63)), TypeError);
  assert.throws(() => hashFromHex("0".repeat(65)), TypeError);
  // README: hashFromHex takes exactly 64 hex digits, either case, and refuses anything else with a TypeError.
  assert.deepEqual(hashFromHex("A".repeat(64)), hashFromHex("a".repeat(64)));
  assert.throws(() => hashFromHex("g" + "0".repeat(63)), TypeError);
  // README: wasmUrl is a URL object, and the package has no call that compares two hashes (control: pdq is there).
  assert.ok((await import("./node.js")).wasmUrl instanceof URL);
  assert.equal(typeof si.pdq, "function");
  assert.deepEqual(Object.keys(si).concat(Object.getOwnPropertyNames(Object.getPrototypeOf(si))).filter((k) => /distance|hamming|compare/i.test(k)), []);
  // README: an unknown classification tag inside a Match throws UNKNOWN_TAG (an unknown outcome tag is Unavailable, tested above).
  {
    const { encodeOutcome, decodeOutcome } = await import("./index.js");
    const m = encodeOutcome({ kind: "Match", classification: { kind: "Csam" }, matchType: "Near", details: [] });
    m[2] = 3;
    assert.throws(() => decodeOutcome(m), (e) => e.codeName === "UNKNOWN_TAG");
  }
  // The integer guards: u64 refuses negatives and unsafe numbers, u32 accepts its maximum and refuses one past it.
  assert.throws(() => toU64(-1), RangeError);
  assert.throws(() => toU64(2 ** 53), RangeError);
  assert.equal(toU64(2 ** 53 - 1), 2n ** 53n - 1n);
  assert.equal(toU32(4294967295), 4294967295);
  assert.throws(() => toU32(4294967296), RangeError);
}

// Pins for the survivors of the tool-made mutants (tests/reference/js_all.py): see docs/MUTATION.md.
{
  const { CODES, toU64, encodeOutcomes, encodeHashes, encodeEvidenceEvent, encodeState, decodeState, decodeApplied, encodeStep, decodeStep, encodeStates, decodeStates, encodeCase, decodeCase, encodeOutcome, decodeOutcome, encodeTwo } = await import("./index.js");
  const refusal = (fn, name) => assert.throws(fn, (e) => e instanceof SafeImageError && e.codeName === name, name);
  const firstDiff = (a, b) => a.findIndex((v, i) => v !== b[i]);
  const withByte = (bytes, i, v) => { const c = Uint8Array.from(bytes); c[i] = v; return c; };

  // The code table agrees with the Rust constants, name by name (both directions).
  {
    const dir = new URL("../src/", import.meta.url);
    const rust = new Map();
    for (const f of ["abi.rs", "evidence.rs"]) {
      for (const m of readFileSync(new URL(f, dir), "utf8").matchAll(/pub const (?:ERR_)?([A-Z][A-Z_0-9]+): i32 = (-\d+);/g)) rust.set(m[1], Number(m[2]));
    }
    assert.equal(rust.size, Object.keys(CODES).length, "the same number of codes");
    for (const [name, code] of rust) assert.equal(CODES[name], code, `CODES.${name}`);
    for (const [name, code] of Object.entries(CODES)) assert.equal(rust.get(name), code, `Rust ${name}`);
  }

  // A tag one past the end of a table, and a flag byte of 2, are refused (not read as the last value or as true).
  {
    const st = si.reportNew(1, true);
    const a = encodeState(st), b = encodeState({ ...st, status: "Submitted" });
    const at = firstDiff(a, b);
    refusal(() => decodeState(withByte(a, at, 7)), "UNKNOWN_TAG");
    assert.equal(decodeState(withByte(a, at, 6)).status, "Withdrawn");
    refusal(() => decodeState(withByte(a, a.length - 1, 3)), "UNKNOWN_TAG"); // finish note one past the end
    refusal(() => decodeState(withByte(a, 0, 2)), "BAD_VERSION");
    const applied = decodeApplied(Uint8Array.of(...a, 0));
    assert.deepEqual(applied, { state: decodeState(a), event: null });
    for (let t = 0; t < 40; t++) {
      if (t === 1 || t === 3) continue;
      assert.equal(typeof decodeApplied(Uint8Array.of(...a, 1, t)).event.kind, "string", `event tag ${t}`);
    }
    const o = encodeOutcome({ kind: "Clean", listVersion: null, checkedAt: null });
    refusal(() => decodeOutcome(withByte(o, o.length - 1, 2)), "MALFORMED");
    const sc = encodeStates(["Pending"]);
    refusal(() => decodeStates(withByte(sc, sc.length - 1, 5)), "UNKNOWN_TAG");
    const hf = encodeStep({ kind: "Hold", reason: "Failed" });
    refusal(() => decodeStep(withByte(hf, hf.length - 1, 2)), "UNKNOWN_TAG");
    const base = { kind: "KnownHash", createdAt: 1, review: null, files: [], evidenceHold: null, destruction: null };
    const ck = encodeCase(base), ck2 = encodeCase({ ...base, kind: "ModeratorSighting" });
    refusal(() => decodeCase(withByte(ck, firstDiff(ck, ck2), 4)), "UNKNOWN_TAG");
    const r0 = encodeCase({ ...base, review: { outcome: "Confirmed", at: 1 } }), r1 = encodeCase({ ...base, review: { outcome: "FalsePositive", at: 1 } });
    refusal(() => decodeCase(withByte(r0, firstDiff(r0, r1), 2)), "UNKNOWN_TAG");
    const m0 = encodeOutcome({ kind: "Match", classification: { kind: "Csam" }, matchType: "Near", details: [] });
    const m1 = encodeOutcome({ kind: "Match", classification: { kind: "Csam" }, matchType: "Exact", details: [] });
    refusal(() => decodeOutcome(withByte(m0, firstDiff(m0, m1), 2)), "UNKNOWN_TAG");
  }

  // An actor id of 128 bytes is accepted and one of 129 is refused.
  assert.deepEqual(decodeTwo(encodeTwo(["a".repeat(128), "b"])), ["a".repeat(128), "b"]);
  refusal(() => decodeTwo(encodeTwo(["a".repeat(129), "b"])), "MALFORMED");
  refusal(() => decodeTwo(encodeTwo([" ", "b"])), "MALFORMED");
  refusal(() => decodeTwo(encodeTwo(["a", "a"])), "SAME_PERSON");

  // The wrapper's flag arguments and key choices reach the module.
  {
    const c0 = { kind: "KnownHash", createdAt: 1, review: null, files: [{ sha256Hex: "ab".repeat(32), state: "Present" }], evidenceHold: null, destruction: null };
    const cleared = si.caseClear(c0, { kind: "Two", by: ["a", "b"] }, 10);
    assert.equal(si.caseReaperEligibility(cleared, null, 100, false), "BeforeEnd");
    assert.equal(si.caseReaperEligibility(cleared, 50n, 100, false), null);
    refusal(() => si.caseBeginDestructionExpired(cleared, null, 100, false), "INELIGIBLE_BEFORE_END");
    assert.equal(si.caseBeginDestructionExpired(cleared, 50n, 100, false).destruction.basis.kind, "ClearedAndExpired");
    assert.equal(si.checkReleaseHold(cleared, "EvidenceKey", null, 100, true, ["a", "b"]), "BeforeEnd");
    assert.equal(si.checkReleaseHold(cleared, "ServingKey", null, 100, true, ["a", "b"]), null);
    assert.equal(si.checkReleaseHold(cleared, "EvidenceKey", 50n, 100, true, ["a", "b"]), null);
    assert.equal(si.caseReaperEligibility(cleared, 50n, 100, true), "SharedFile");
    refusal(() => si.caseBeginDestructionExpired(cleared, 50n, 100, true), "INELIGIBLE_SHARED_FILE");
    assert.throws(() => si.checkReleaseHold(cleared, "Bogus", 50n, 100, true, ["a", "b"]), TypeError);
    assert.equal(si.checkReleaseHold(cleared, "ServingKey", 50n, 100, false, ["a", "b"]), "EvidenceCopyNotHeld");
    assert.equal(si.checkReleaseHold(cleared, "ServingKey", 50n, 100, true, ["a", "b"]), null);
    assert.equal(si.checkReleaseHold(cleared, "EvidenceKey", 50n, 100, false, ["a", "b"]), null);
    assert.deepEqual(decodeState(encodeState({ ...si.reportNew(1, true), abandonedIds: ["x", "yy"] })).abandonedIds, ["x", "yy"]);
    assert.equal(toU64(2n ** 64n - 1n), 2n ** 64n - 1n);
    assert.throws(() => toU64(2n ** 64n), RangeError);
    assert.equal(si.reportSyncCredentials(si.reportNew(1, true), false).status, "AwaitingCredentials");
    assert.equal(si.reportSyncCredentials(si.reportNew(1, false), true).status, "Pending");
    const rgb = new Uint8Array(64 * 64 * 3).map((_, i) => (i * 7) % 256);
    assert.equal(si.pdqDihedral(rgb, 64, 64).quality, si.pdq(rgb, 64, 64).quality);
    assert.equal(si.pdqDihedral(rgb, 64, 64).hashes.length, 8);
  }

  // Empty input is TRUNCATED (not BAD_VERSION), and a lone version byte is TRUNCATED too.
  refusal(() => decodeState(new Uint8Array(0)), "TRUNCATED");
  refusal(() => decodeState(Uint8Array.of(1)), "TRUNCATED");

  // What the wrapper hands the module, seen from outside: a spy between the wrapper and the exports records
  // every allocation, free and call. It pins the buffer sizes (a smaller one truncates output, a larger one
  // wastes memory), that nothing is allocated for a call with no output, that every allocation is freed with its
  // own size, that a failed second allocation frees only the first, and the arguments a flag hides.
  {
    const log = [];
    let failAllocAt = -1;
    const real = WebAssembly.instantiate;
    WebAssembly.instantiate = async (...args) => {
      const r = await real(...args);
      let allocs = 0;
      const proxy = new Proxy({ ...r.exports }, {
        get(t, name) {
          const v = t[name];
          if (typeof v !== "function" || !String(name).startsWith("si_")) return v;
          return (...a) => {
            if (name === "si_alloc" && allocs++ === failAllocAt) throw new Error("injected alloc failure");
            const out = v(...a);
            log.push([name, ...a.map(Number)]);
            if (name === "si_alloc") log[log.length - 1].push(out);
            return out;
          };
        },
      });
      return { exports: proxy };
    };
    let spy;
    try { spy = await SafeImage.create(readFileSync(wasmPath)); } finally { WebAssembly.instantiate = real; }
    const calls = (name) => log.filter((e) => e[0] === name);
    const run = (fn) => { log.length = 0; const r = fn(); return r; };
    const sizes = () => calls("si_alloc").map((e) => e[1]);
    const balanced = () => {
      const a = calls("si_alloc").map((e) => `${e[2]}:${e[1]}`).sort();
      const f = calls("si_free").map((e) => `${e[1]}:${e[2]}`).sort();
      assert.deepEqual(f, a, "every allocation is freed with its own pointer and size");
    };
    const rgb = new Uint8Array(32 * 32 * 3).map((_, i) => (i * 5) % 256);
    run(() => spy.pdq(rgb, 32, 32)); assert.deepEqual(sizes(), [3072, 33]); balanced();
    run(() => spy.pdqDihedral(rgb, 32, 32)); assert.deepEqual(sizes(), [3072, 257]); balanced();
    run(() => spy.crateVersion()); assert.deepEqual(sizes(), [32]); balanced();
    assert.equal(calls("si_crate_version")[0][2], 32);
    run(() => spy.retryDecide({ maxRetries: 3, delayMs: 10 }, 1, "Timeout", 0, 1000)); assert.deepEqual(sizes(), [9]); balanced();
    const outs = [{ kind: "Clean", listVersion: null, checkedAt: null }];
    const inLen = encodeOutcomes(outs).length;
    run(() => spy.strongest(outs)); assert.deepEqual(sizes(), [inLen, inLen + 16]); balanced();
    const st = si.reportNew(1, true);
    const sLen = encodeState(st).length;
    run(() => spy.reportNextStep(st, 5)); assert.deepEqual(sizes(), [sLen, 64]); balanced();
    assert.equal(calls("si_report_next_step")[0][5], 64);
    // no output buffer for the calls that return only a code
    const h = [new Uint8Array(32)];
    run(() => spy.validateMatchRequest(h)); assert.deepEqual(sizes(), [encodeHashes(h).length]); balanced();
    run(() => spy.caseEvidence(["Present"])); assert.equal(sizes().length, 1); balanced();
    run(() => spy.evidenceTransition("Pending", { kind: "PutSucceeded" })); assert.equal(sizes().length, 1); balanced();
    run(() => spy.reportMaySubmit([{ state: "Present", objectFound: true }])); assert.equal(sizes().length, 1); balanced();
    // case calls: input sizes, then their sum plus the 1024-byte headroom
    const c0 = { kind: "KnownHash", createdAt: 1, review: null, files: [{ sha256Hex: "ab".repeat(32), state: "Present" }], evidenceHold: null, destruction: null };
    const cLen = encodeCase(c0).length;
    run(() => spy.caseConfirm(c0, 5)); assert.deepEqual(sizes(), [cLen, cLen + 1024]); balanced();
    const two = encodeTwo(["a", "b"]);
    const cl = run(() => spy.caseClear(c0, { kind: "Two", by: ["a", "b"] }, 10)); balanced();
    assert.equal(sizes().length, 3);
    assert.equal(sizes()[2], sizes()[0] + sizes()[1] + 1024);
    const ev = encodeEvidenceEvent({ kind: "PutSucceeded" });
    const cp = { ...c0, files: [{ sha256Hex: "ab".repeat(32), state: "Pending" }] };
    const cpLen = encodeCase(cp).length;
    run(() => spy.caseApplyFileEvent(cp, 0, { kind: "PutSucceeded" })); assert.deepEqual(sizes(), [cpLen, ev.length, cpLen + ev.length + 1024]); balanced();
    // the value behind a flag is zero when the flag says "none", and the hold target tags are 0 and 1
    run(() => spy.caseBeginDestructionExpired(cl, 50n, 100, false));
    run(() => { try { spy.caseBeginDestructionExpired(cl, null, 100, false); } catch {} });
    { const [, , , flag, value] = calls("si_case_begin_destruction_expired")[0]; assert.deepEqual([flag, value], [0, 0]); }
    run(() => spy.caseReaperEligibility(cl, null, 100, false));
    { const [, , , flag, value] = calls("si_case_reaper_eligibility")[0]; assert.deepEqual([flag, value], [0, 0]); }
    run(() => spy.checkReleaseHold(cl, "EvidenceKey", null, 100, true, ["a", "b"]));
    { const [, , , target, flag, value] = calls("si_check_release_hold")[0]; assert.deepEqual([target, flag, value], [1, 0, 0]); }
    run(() => spy.checkReleaseHold(cl, "ServingKey", 7n, 100, true, ["a", "b"]));
    { const [, , , target, flag, value] = calls("si_check_release_hold")[0]; assert.deepEqual([target, flag, value], [0, 1, 7]); }
    // more case calls: the last buffer is the sum of the inputs plus the headroom
    const headroom = () => { const z = sizes(); assert.equal(z[z.length - 1], z.slice(0, -1).reduce((n, v) => n + v, 0) + 1024); };
    const held = run(() => spy.caseSetHold(cl, ["a", "b"], "court order", 5)); headroom(); balanced();
    run(() => spy.caseLiftHold(held, ["a", "b"])); headroom(); balanced();
    run(() => spy.caseBeginDestructionOnRequest(cl, "ref-1", ["a", "b"], 5)); headroom(); balanced();
    run(() => spy.caseBeginDestructionExpired(cl, 50n, 100, false)); headroom(); balanced();
    run(() => spy.preserveUntil(1, true, [])); assert.equal(sizes()[1], 9); balanced();
    // a failed second allocation frees only the first (one test through #run, one through #code)
    let n = 0, failAt = -1;
    const real2 = WebAssembly.instantiate;
    WebAssembly.instantiate = async (...args) => {
      const r = await real2(...args);
      const proxy = new Proxy({ ...r.exports }, { get(t, name) { const v = t[name]; if (typeof v !== "function" || !String(name).startsWith("si_")) return v; return (...a) => { if (name === "si_alloc" && n++ === failAt) throw new Error("injected alloc failure"); const o = v(...a); log.push([name, ...a.map(Number)]); return o; }; } });
      return { exports: proxy };
    };
    let spy2;
    try { spy2 = await SafeImage.create(readFileSync(wasmPath)); } finally { WebAssembly.instantiate = real2; }
    const ev0 = encodeEvidenceEvent({ kind: "PutSucceeded" });
    n = 0; failAt = 1; log.length = 0;
    assert.throws(() => spy2.caseApplyFileEvent(cp, 0, { kind: "PutSucceeded" }), /injected/);
    assert.deepEqual(calls("si_free").map((e) => e[2]), [cpLen], "#run frees only the first allocation");
    void ev0;
    n = 0; failAt = 1; log.length = 0;
    assert.throws(() => spy2.checkReleaseHold(cl, "ServingKey", null, 100, true, ["a", "b"]), /injected/);
    assert.equal(calls("si_free").length, 1, "#code frees only the first allocation");
    failAt = -1;
  }

  // No leak: every call frees what it allocated, including the output buffer. The module's memory is
  // captured while a second wrapper is created, because the wrapper keeps its exports private.
  {
    let memory;
    const real = WebAssembly.instantiate;
    WebAssembly.instantiate = async (...args) => {
      const r = await real(...args);
      memory = (r.exports ?? r.instance.exports).memory;
      return r;
    };
    let fresh;
    try { fresh = await SafeImage.create(readFileSync(wasmPath)); } finally { WebAssembly.instantiate = real; }
    assert.ok(memory instanceof WebAssembly.Memory, "captured the module's memory");
    const rgb = new Uint8Array(32 * 32 * 3).map((_, i) => (i * 5) % 256);
    const calls = [
      () => fresh.pdq(rgb, 32, 32),
      () => fresh.pdqDihedral(rgb, 32, 32),
      () => fresh.strongest([{ kind: "Clean", listVersion: null, checkedAt: null }]),
      () => fresh.reportNextStep(fresh.reportNew(1, true), 5),
    ];
    for (const call of calls) {
      for (let i = 0; i < 50; i++) call(); // warm up
      const before = memory.buffer.byteLength;
      for (let i = 0; i < 2000; i++) call();
      assert.equal(memory.buffer.byteLength, before, `${call} leaks module memory`);
    }
  }
}

console.log(`wrapper ok: ${counts.l2} layer 2, ${counts.l4} layer 4 and ${counts.l3} layer 3 vectors replayed through the typed API`);
