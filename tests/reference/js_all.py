# SPDX-License-Identifier: MIT OR Apache-2.0
"""Tool-made mutants of the JavaScript side (wasm/npm/*.js), JavaScript only.

usage: python tests/reference/js_all.py <safeimage_wasm.wasm> [--list] [--jobs N] [--only FILE]

Enumerates every mutation site in code (comments, strings, template literals and regular expressions are
skipped): each `===`, `!==`, `<`, `<=`, `>`, `>=` (flipped to its neighbour), each integer literal (+1 and -1),
each `await ` (dropped) and each `return <expr>;` on one line (value dropped). Each mutant is applied to its own
throwaway copy of wasm/npm and wasm/vectors and run through wasm/npm/test.mjs (60 s limit; a timeout counts
as caught). The unmutated copy must pass first. Prints one line per survivor and the totals.

A site is a place the tool can change; some changes are equivalent (the program behaves the same), so a miss is
a question, not proof of a test gap. Not a general JavaScript mutation tool."""
import concurrent.futures, pathlib, re, shutil, subprocess, sys, tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
NPM = ROOT / "wasm" / "npm"
FILES = ["codec.js", "index.js", "loader.js", "node.js", "safeimage.js"]


def scan(text):
    """Yield (start, end, kind, original) for each code token of interest."""
    i, n, out = 0, len(text), []
    prev_sig = ""  # last significant character, to tell a regex from a division
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            j = text.find("\n", i)
            i = n if j < 0 else j
            continue
        if text.startswith("/*", i):
            j = text.find("*/", i + 2)
            i = n if j < 0 else j + 2
            continue
        if c in "\"'":
            j = i + 1
            while j < n and text[j] != c:
                j += 2 if text[j] == "\\" else 1
            i = j + 1
            prev_sig = c
            continue
        if c == "`":
            j = i + 1
            while j < n and text[j] != "`":
                j += 2 if text[j] == "\\" else 1
            i = j + 1
            prev_sig = c
            continue
        if c == "/" and prev_sig in "(,=:[!&|?{};\n" or (c == "/" and prev_sig == ""):
            j = i + 1
            cls = False
            while j < n and (text[j] != "/" or cls):
                if text[j] == "\\":
                    j += 1
                elif text[j] == "[":
                    cls = True
                elif text[j] == "]":
                    cls = False
                j += 1
            i = j + 1
            prev_sig = "/"
            continue
        m = re.compile(r"===|!==|<=|>=|<<|>>>?|=>|\+\+|--|[<>]").match(text, i)
        if m:
            tok = m.group(0)
            if tok in ("===", "!==", "<=", ">=", "<", ">"):
                out.append((i, i + len(tok), "op", tok))
            i += len(tok)
            prev_sig = tok[-1]
            continue
        m = re.compile(r"(?<![\w.$])\d+(?![\w.])").match(text, i)
        if m and not text.startswith("0x", i):
            out.append((i, m.end(), "int", m.group(0)))
            i = m.end()
            prev_sig = "0"
            continue
        m = re.compile(r"\bawait\s+").match(text, i)
        if m:
            out.append((i, m.end(), "await", m.group(0)))
            i = m.end()
            prev_sig = "t"
            continue
        m = re.compile(r"\breturn\s+[^;\n]+;").match(text, i)
        if m and "=>" not in m.group(0):
            out.append((i, m.end(), "return", m.group(0)))
            i = m.end()
            prev_sig = ";"
            continue
        if not c.isspace():
            prev_sig = c
        i += 1
    return out


FLIP = {"===": "!==", "!==": "===", "<": "<=", "<=": "<", ">": ">=", ">=": ">"}


def mutate(site):
    s, e, kind, orig = site
    if kind == "op":
        return [FLIP[orig]]
    if kind == "int":
        v = int(orig)
        return [str(v + 1)] + ([str(v - 1)] if v > 0 else [])
    if kind == "await":
        return [""]
    return ["return;"]


def sites():
    out = []
    for f in FILES:
        text = (NPM / f).read_text(encoding="utf-8")
        for site in scan(text):
            for new in mutate(site):
                out.append((f, site, new))
    return out


def fresh(parent):
    d = pathlib.Path(tempfile.mkdtemp(prefix="jsall-", dir=parent))
    shutil.copytree(NPM, d / "wasm" / "npm")
    shutil.copytree(ROOT / "wasm" / "vectors", d / "wasm" / "vectors")
    shutil.copytree(ROOT / "wasm" / "src", d / "wasm" / "src")  # test.mjs compares the code table with the Rust constants
    return d


def run(d, wasm):
    try:
        r = subprocess.run(["node", str(d / "wasm" / "npm" / "test.mjs"), wasm], capture_output=True, text=True, timeout=60)
        return r.returncode == 0
    except subprocess.TimeoutExpired:
        return False


def line_of(text, pos):
    return text.count("\n", 0, pos) + 1


def one(args):
    f, site, new, wasm, parent = args
    d = fresh(parent)
    try:
        p = d / "wasm" / "npm" / f
        t = p.read_text(encoding="utf-8")
        s, e, kind, orig = site
        assert t[s:e] == orig, "site moved"
        p.write_text(t[:s] + new + t[e:], encoding="utf-8", newline="")
        return (f, line_of(t, s), kind, orig.strip(), new.strip(), run(d, wasm))
    finally:
        shutil.rmtree(d, ignore_errors=True)


def main():
    argv = sys.argv[1:]
    wasm = argv[0]
    jobs = int(argv[argv.index("--jobs") + 1]) if "--jobs" in argv else 4
    only = argv[argv.index("--only") + 1] if "--only" in argv else None
    all_sites = [x for x in sites() if only is None or x[0] == only]
    print(f"{len(all_sites)} mutants over {sorted({x[0] for x in all_sites})}")
    if "--list" in argv:
        return
    parent = tempfile.mkdtemp(prefix="jsall-run-")
    try:
        base = fresh(parent)
        if not run(base, wasm):
            print("BASELINE FAILS: the unmutated copy does not pass test.mjs")
            sys.exit(2)
        with concurrent.futures.ThreadPoolExecutor(jobs) as ex:
            results = list(ex.map(one, [(f, s, n, wasm, parent) for f, s, n in all_sites]))
    finally:
        shutil.rmtree(parent, ignore_errors=True)
    missed = [r for r in results if r[5]]
    for f, line, kind, orig, new, _ in missed:
        print(f"SURVIVED {f}:{line} {kind} {orig!r} -> {new!r}")
    print(f"{len(results) - len(missed)} caught, {len(missed)} missed, {len(results)} total")


if __name__ == "__main__":
    main()
