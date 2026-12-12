"""Runs one package's UNPATCHED suite under trace_plugin and writes what it saw.

stdin: {"package", "deselect": [nodeid], "functions": [{"group", "module",
        "qualname", "start", "end", "sites": [{"id", "site"}]}]}
Prints one JSON object:
  functions   per function and per patch site: which tests reach it
  captures    argument sets seen at function entry (base64 pickles)
  entries     per test, argument sets of calls made into the package from outside it
No patch is applied anywhere in this file; no test source is parsed.
"""
import ast
import base64
import json
import os
import pickle
import shutil
import subprocess
import sys
import time

CORPUS = "/corpus"
WORK = "/tmp/w"
ARCH = {"AssertionError": "assert", "TypeError": "type", "AttributeError": "type", "NameError": "type", "UnboundLocalError": "type", "KeyError": "key", "IndexError": "key", "LookupError": "key",
        "StopIteration": "stop", "GeneratorExit": "stop"}


def find(tree, start, end):
    for n in ast.walk(tree):
        if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef)) and n.end_lineno == end and min([n.lineno] + [d.lineno for d in n.decorator_list]) == start:
            return n
    return None


def statement_lines(fn, index):
    """Lines whose execution means the statement holding walk-node `index` ran."""
    nodes = list(ast.walk(fn))
    if index >= len(nodes):
        return None
    parent = {}
    for p in nodes:
        for c in ast.iter_child_nodes(p):
            parent[c] = p
    n = nodes[index]
    while n is not fn and not isinstance(n, ast.stmt):
        n = parent[n]
    if n is fn:
        return None
    body = getattr(n, "body", None)
    if isinstance(body, list) and body and body[0].lineno > n.lineno:
        return list(range(n.lineno, body[0].lineno))
    if isinstance(body, list) and body:
        return [n.lineno]
    return list(range(n.lineno, n.end_lineno + 1))


def body_statements(fn):
    doc = fn.body[0] if fn.body and isinstance(fn.body[0], ast.Expr) and isinstance(getattr(fn.body[0], "value", None), ast.Constant) and isinstance(fn.body[0].value.value, str) else None
    return sorted({n.lineno for n in ast.walk(fn) if isinstance(n, ast.stmt) and n is not fn and n is not doc})


def main():
    req = json.load(sys.stdin)
    pkg = req["package"]
    info = json.load(open(os.path.join(CORPUS, "SOURCES.json")))[pkg]
    shutil.copytree(os.path.join(CORPUS, pkg), WORK, symlinks=True)
    targets = [{"file": os.path.join(WORK, f["module"]), "qualname": f["qualname"], "start": f["start"], "end": f["end"], "group": f["group"], "patches": f.get("patches", [])} for f in req["functions"]]
    json.dump(targets, open("/tmp/targets.json", "w"))
    res_path, trace_path = "/tmp/result.json", "/tmp/trace.json"
    env = dict(os.environ, HARNESS_OUT=res_path, TRACE_OUT=trace_path, TRACE_ROOT=WORK + "/", TRACE_TARGETS="/tmp/targets.json",
               PYTHONPATH=os.pathsep.join(["/harness", "/tools", os.path.join(WORK, info["src"]), WORK]), HOME="/tmp", PYTHONHASHSEED="0")
    cmd = [sys.executable, "-m", "pytest", *info["tests"].split(), "-q", "-p", "harness_plugin", "-p", "trace_plugin", "-p", "no:cacheprovider", "--tb=short", "-o", "addopts=", "-W", "ignore",
           "--timeout=900", "--timeout-method=signal"]
    for d in req.get("deselect", []):
        cmd += ["--deselect", d]
    for g in req.get("ignore", []):
        cmd += ["--deselect", g] if "::" in g else ["--ignore", g]
    t0 = time.time()
    try:
        p = subprocess.run(cmd, cwd=WORK, env=env, capture_output=True, text=True, timeout=req.get("suite_timeout", 3000))
        code, tail = p.returncode, p.stdout[-600:] + p.stderr[-600:]
    except subprocess.TimeoutExpired:
        code, tail = -9, "suite timeout"
    result = json.load(open(res_path)) if os.path.exists(res_path) else {}
    head = {"package": pkg, "returncode": code, "seconds": round(time.time() - t0, 1), "exit": result.get("exit"), "counts": result.get("counts"), "failures": result.get("failures", []),
            "collect_errors": result.get("collect_errors", [])}
    if not os.path.exists(trace_path):
        print(json.dumps({**head, "error": "no trace written", "tail": tail}))
        return
    tr = json.load(open(trace_path))
    both = pickle.load(open(trace_path + ".captures", "rb"))
    caps, entries = both["functions"], both["entries"]
    tindex = {t: i for i, t in enumerate(tr["tests"])}
    fid = {name: i for i, name in enumerate(tr["files"])}
    tests = tr["tests"]
    by_file = {}   # fid -> line -> [test index]
    for ti, t in enumerate(tests):
        for f, line in tr["lines"][t]:
            by_file.setdefault(f, {}).setdefault(line, []).append(ti)
    hits = {(f, line): n for f, line, n in tr["hits"]}
    test_file = [t.split("::")[0] for t in tests]
    functions = []
    for f in req["functions"]:
        row = {"group": f["group"], "found": False, "sites": {}}
        functions.append(row)
        try:
            tree = ast.parse(open(os.path.join(WORK, f["module"]), encoding="utf-8").read())
        except (SyntaxError, UnicodeDecodeError, OSError):
            continue
        fn = find(tree, f["start"], f["end"])
        if fn is None:
            continue
        lines = by_file.get(fid.get(f["module"], -1), {})
        k = fid.get(f["module"], -1)
        stmts = body_statements(fn)
        reach = sorted({t for l in stmts for t in lines.get(l, ())})
        calls = tr["calls"].get(f["group"], {})
        exc = {}
        for typ, ts in tr["exceptions"].get(f["group"], {}).items():
            a = ARCH.get(typ, "other")
            exc[a] = sorted(set(exc.get(a, [])) | set(ts))
        row.update({
            "found": True, "statements": len(stmts), "statements_run": sum(1 for l in stmts if l in lines), "tests": reach, "test_files": len({test_file[t] for t in reach}),
            "calls": sum(calls.values()), "tests_calling": len(calls), "direct_calls": tr["direct"].get(f["group"], 0),
            "exception_tests": {a: len(ts) for a, ts in sorted(exc.items())}, "exception_tests_any": len({t for ts in exc.values() for t in ts}),
            "captures": len(caps.get(f["group"], [])), "capture_failures": tr["capture_failures"].get(f["group"], 0),
            "lines_before_first_statement": (stmts[0] - fn.lineno) if stmts else 0, "def_line": fn.lineno,
        })
        for s in f["sites"]:
            sl = statement_lines(fn, s["site"])
            if sl is None:
                row["sites"][s["id"]] = {"found": False}
                continue
            ts = sorted({t for l in sl for t in lines.get(l, ())})
            row["sites"][s["id"]] = {"found": True, "tests": ts, "test_files": len({test_file[t] for t in ts}), "hits": max([hits.get((k, l), 0) for l in sl] + [0]),
                                     "line": sl[0] - fn.lineno, "is_last_statement": sl[0] == stmts[-1] if stmts else False}
    print(json.dumps({**head, "tests_traced": len(tests), "found": sum(r["found"] for r in functions), "with_captures": sum(1 for r in functions if r.get("captures")),
                      "tail": tail if code not in (0, 1) else "", "tests": tests, "functions": functions,
                      "tests_with_entries": len(entries), "entry_failures": sum(tr["entry_failures"].values()),
                      "captures": {g: [[t, base64.b64encode(b).decode()] for t, b in v] for g, v in caps.items()},
                      "entries": {str(tindex[t]): [[m, q, base64.b64encode(b).decode()] for m, q, b in v] for t, v in entries.items() if t in tindex},
                      "entry_use": {str(tindex[t]): v for t, v in tr.get("entry_use", {}).items() if t in tindex},
                      "forks": {g: [[tindex[t], c] for t, c in v if t in tindex] for g, v in tr.get("forks", {}).items()},
                      "checks": {str(tindex[t]): n for t, n in tr.get("checks", {}).items() if t in tindex}}))


if __name__ == "__main__":
    main()
