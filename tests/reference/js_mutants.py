# SPDX-License-Identifier: MIT OR Apache-2.0
"""Hand-written mutants of the JavaScript side (wasm/npm/*.js), applied by hand-written text replacement
in a throwaway copy; each runs wasm/npm/test.mjs, and a mutant is killed when it exits non-zero.

usage: python tests/reference/js_mutants.py <path to safeimage_wasm.wasm>

Not cargo-mutants and not a JavaScript mutation tool: 15 mutants chosen by hand. Each anchor must occur
exactly once, so a mutant that did not apply cannot count as caught."""
import shutil, subprocess, sys, pathlib, tempfile
SRC = pathlib.Path(__file__).resolve().parents[2]
WASM = sys.argv[1]
M = [
 ("loader: ABI constant 5 to 4", "loader.js", "export const ABI_VERSION = 5;", "export const ABI_VERSION = 4;"),
 ("loader: ABI mismatch not refused", "loader.js", "if (got !== ABI_VERSION) throw", "if (false) throw"),
 ("hashToHex: start word 14", "safeimage.js", "for (let i = 15; i >= 0; i--) {\n    const w = hash[i * 2]", "for (let i = 14; i >= 0; i--) {\n    const w = hash[i * 2]"),
 ("hashToHex: pad 3", "safeimage.js", 'w.toString(16).padStart(4, "0")', 'w.toString(16).padStart(3, "0")'),
 ("hashFromHex: high byte shift 7", "safeimage.js", "out[i * 2 + 1] = w >> 8;", "out[i * 2 + 1] = w >> 7;"),
 ("hashFromHex: length 63", "safeimage.js", "/^[0-9a-fA-F]{64}$/", "/^[0-9a-fA-F]{63,64}$/"),
 ("withinCap: strict", "safeimage.js", "si_within_cap(toU32(bodyLen), toU32(cap)) === 1", "si_within_cap(toU32(cap), toU32(bodyLen)) === 1"),
 ("classifyStatus: tag off by one", "safeimage.js", "unavailableFromTag(rc - 1)", "unavailableFromTag(rc)"),
 ("toU64: unsafe integer accepted", "codec.js", "Number.isSafeInteger(v) ? BigInt(v) : null", "Number.isInteger(v) ? BigInt(v) : null"),
 ("toU64: negative accepted", "codec.js", "b === null || b < 0n || b > U64_MAX", "b === null || b > U64_MAX"),
 ("toU32: max exclusive", "codec.js", "v < 0 || v > U32_MAX", "v < 0 || v >= U32_MAX"),
 ("Writer.u32: big endian", "codec.js", "setUint32(0, toU32(v), true)", "setUint32(0, toU32(v), false)"),
 ("Reader: u32 big endian", "codec.js", "return this.view.getUint32(at, true);", "return this.view.getUint32(at, false);"),
 ("crateVersion: 31-byte buffer", "safeimage.js", '[], 32, (_ptrs, o) => this.#x.si_crate_version(o, 32)', '[], 32, (_ptrs, o) => this.#x.si_crate_version(o, 5)'),
 ("backoffSecs: drops toU32 (accepts negative)", "safeimage.js", "si_backoff_secs(toU32(attempts))", "si_backoff_secs(attempts)"),
]
res = []
for name, f, old, new in M:
    d = pathlib.Path(tempfile.mkdtemp(prefix="jsmut-"))
    shutil.copytree(SRC / "wasm" / "npm", d / "wasm" / "npm")
    shutil.copytree(SRC / "wasm" / "vectors", d / "wasm" / "vectors"); shutil.copytree(SRC / "wasm" / "src", d / "wasm" / "src")
    p = d / "wasm" / "npm" / f
    t = p.read_text(encoding="utf-8")
    n = t.count(old)
    if n != 1:
        res.append((name, f"NOT APPLIED ({n} anchors)")); shutil.rmtree(d, ignore_errors=True); continue
    p.write_text(t.replace(old, new), encoding="utf-8", newline="")
    r = subprocess.run(["node", str(d / "wasm" / "npm" / "test.mjs"), WASM], capture_output=True, text=True)
    res.append((name, "killed" if r.returncode != 0 else "SURVIVED"))
    shutil.rmtree(d, ignore_errors=True)
# control: unmutated copy passes
d = pathlib.Path(tempfile.mkdtemp(prefix="jsmut-"))
shutil.copytree(SRC / "wasm" / "npm", d / "wasm" / "npm"); shutil.copytree(SRC / "wasm" / "vectors", d / "wasm" / "vectors"); shutil.copytree(SRC / "wasm" / "src", d / "wasm" / "src")
r = subprocess.run(["node", str(d / "wasm" / "npm" / "test.mjs"), WASM], capture_output=True, text=True)
print("baseline (unmutated copy) exit", r.returncode); shutil.rmtree(d, ignore_errors=True)
for n, s in res: print(f"{s:12} {n}")
print(sum(1 for _, s in res if s == "killed"), "killed of", len(res))
