"""Static senses of a candidate patch. Runs inside the oracle image (pinned
interpreter, no network). Reads code_atoms.jsonl (id, package, module,
qualname, pre, post) and the pre-patch package source under /corpus, never a
test file. Writes one JSON line per atom: {"id", "<family>": [floats], ...}.
"""
import ast
import json
import math
import os
import re
import sys

CORPUS = "/corpus"
KINDS = ["compare_op", "arith_op", "bool_op", "test_negated", "const_bool", "const_int", "const_str", "return_none", "stmt_dropped", "break_continue",
         "args_swapped", "raise_type", "index_changed", "unary_dropped", "other"]
TEST_PARTS = ("tests", "test", "testing")


def locate(a, b, path):
    """Deepest pair of nodes at which the two trees first differ, with the ancestors of the first."""
    if type(a) is not type(b):
        return a, b, path
    for name in a._fields:
        x, y = getattr(a, name, None), getattr(b, name, None)
        if isinstance(x, list) and isinstance(y, list):
            if len(x) != len(y):
                return a, b, path
            for u, v in zip(x, y):
                if isinstance(u, ast.AST) and isinstance(v, ast.AST):
                    if ast.dump(u) != ast.dump(v):
                        return locate(u, v, path + [a])
                elif u != v:
                    return a, b, path
        elif isinstance(x, ast.AST) and isinstance(y, ast.AST):
            if ast.dump(x) != ast.dump(y):
                return locate(x, y, path + [a])
        elif x != y:
            return a, b, path
    return a, b, path


def kind(a, b, path):
    parent = path[-1] if path else None
    if isinstance(parent, ast.Compare) and isinstance(a, ast.cmpop):
        return "compare_op"
    if isinstance(parent, ast.BoolOp) and isinstance(a, ast.boolop):
        return "bool_op"
    if isinstance(parent, ast.BinOp) and isinstance(a, ast.operator):
        return "arith_op"
    if isinstance(b, ast.UnaryOp) and isinstance(b.op, ast.Not) and ast.dump(b.operand) == ast.dump(a):
        return "test_negated"
    if isinstance(a, ast.UnaryOp) and ast.dump(a.operand) == ast.dump(b):
        return "unary_dropped"
    if isinstance(a, ast.Constant) and isinstance(b, ast.Constant):
        if isinstance(parent, ast.Subscript):
            return "index_changed"
        if isinstance(parent, ast.Return) and b.value is None:
            return "return_none"
        return "const_bool" if isinstance(a.value, bool) else "const_int" if isinstance(a.value, int) else "const_str" if isinstance(a.value, str) else "other"
    if isinstance(b, ast.Constant) and b.value is None and isinstance(parent, ast.Return):
        return "return_none"
    if isinstance(b, ast.Pass):
        return "stmt_dropped"
    if isinstance(a, (ast.Break, ast.Continue)) and isinstance(b, (ast.Break, ast.Continue)):
        return "break_continue"
    if isinstance(a, ast.Call) and isinstance(b, ast.Call) and len(a.args) >= 2 and len(b.args) >= 2 and ast.dump(a.args[0]) == ast.dump(b.args[1]):
        return "args_swapped"
    if isinstance(a, ast.Name) and any(isinstance(p, ast.Raise) for p in path[-2:]):
        return "raise_type"
    return "other"


def stmt_of(path, node):
    for n in reversed(path + [node]):
        if isinstance(n, ast.stmt):
            return n
    return None


def names(node, ctx):
    return [n.id for n in ast.walk(node) if isinstance(n, ast.Name) and isinstance(n.ctx, ctx)]


def static(atom, usage):
    pre, post = ast.parse(atom["pre"]).body[0], ast.parse(atom["post"]).body[0]
    a, b, path = locate(pre, post, [])
    k = kind(a, b, path)
    site_kind = [1.0 if k == x else 0.0 for x in KINDS]
    anc = path + [a]
    has = lambda *t: 1.0 if any(isinstance(n, t) for n in anc) else 0.0
    line = getattr(a, "lineno", None) or next((getattr(n, "lineno", None) for n in reversed(path) if getattr(n, "lineno", None)), 1)
    span = max(1, (pre.end_lineno or 1) - pre.lineno)
    body = pre.body
    top = next((s for s in body if any(n is s for n in anc)), None)
    in_test = 1.0 if any(isinstance(p, (ast.If, ast.While, ast.IfExp, ast.Assert)) and any(n is getattr(p, "test", None) for n in anc) for p in path) else 0.0
    context = [has(ast.For, ast.While, ast.AsyncFor), in_test, has(ast.Return), has(ast.Raise), has(ast.Try), has(ast.ExceptHandler), has(ast.With, ast.AsyncWith),
               has(ast.ListComp, ast.SetComp, ast.DictComp, ast.GeneratorExp, ast.Lambda), has(ast.Yield, ast.YieldFrom), min(1.0, len(path) / 12.0), (line - pre.lineno) / span,
               1.0 if top is body[0] or (len(body) > 1 and top is body[1]) else 0.0, 1.0 if top is body[-1] else 0.0]
    s = stmt_of(path, a)
    defined = names(s, ast.Store) if s is not None else []
    after = False
    later_loads, later_return_reads = 0, 0
    for n in ast.walk(pre):
        if n is s:
            after = True
        elif after and isinstance(n, ast.Name) and isinstance(n.ctx, ast.Load) and n.id in defined:
            later_loads += 1
    if s is not None:
        end = s.end_lineno or 0
        for r in ast.walk(pre):
            if isinstance(r, ast.Return) and r.lineno > end and r.value is not None and set(names(r.value, ast.Load)) & set(defined):
                later_return_reads += 1
    n_returns = sum(isinstance(n, ast.Return) for n in ast.walk(pre))
    dataflow = [min(1.0, len(defined) / 3.0), math.log1p(later_loads) / 3.0, min(1.0, later_return_reads / 2.0), 1.0 if isinstance(s, ast.Return) else 0.0,
                min(1.0, len(names(s, ast.Load)) / 6.0) if s is not None else 0.0, 1.0 if isinstance(s, (ast.Expr,)) else 0.0, min(1.0, n_returns / 4.0),
                1.0 if any(isinstance(n, (ast.Yield, ast.YieldFrom)) for n in ast.walk(pre)) else 0.0]
    name = atom["qualname"].split(".")[-1]
    doc = ast.get_docstring(pre) or ""
    args = pre.args
    required = len(args.posonlyargs) + len(args.args) - len(args.defaults)
    u = usage[atom["package"]]
    api = [0.0 if name.startswith("_") else 1.0, 1.0 if "." in atom["qualname"] else 0.0, 1.0 if name.startswith("__") and name.endswith("__") else 0.0,
           min(1.0, len(pre.decorator_list) / 2.0), min(1.0, required / 4.0), math.log1p(u["calls"].get(name, 0)) / 5.0, 1.0 if name in u["exported"] else 0.0,
           min(1.0, atom["module"].count("/") / 3.0), 1.0 if doc else 0.0, 1.0 if ">>>" in doc else 0.0, math.log1p(span) / 5.0,
           math.log1p(sum(isinstance(n, ast.Call) for n in ast.walk(pre))) / 4.0]
    return {"site_kind": site_kind, "site_context": context, "dataflow": dataflow, "api_surface": api}


def package_usage(pkg, info):
    """How often each bare name is called across the package's non-test source, and what its top-level __init__ names."""
    root = os.path.join(CORPUS, pkg, info["src"])
    target = os.path.join(root, info["import"])
    files = [target + ".py"] if os.path.isfile(target + ".py") else sorted(os.path.join(d, f) for d, _, fs in os.walk(target) for f in fs if f.endswith(".py"))
    calls, exported = {}, set()
    for path in files:
        parts = os.path.relpath(path, root).split(os.sep)
        if any(p in TEST_PARTS or p.startswith("test_") or p == "conftest.py" for p in parts):
            continue
        try:
            tree = ast.parse(open(path, encoding="utf-8").read())
        except (SyntaxError, UnicodeDecodeError):
            continue
        for n in ast.walk(tree):
            if isinstance(n, ast.Call):
                f = n.func
                nm = f.id if isinstance(f, ast.Name) else f.attr if isinstance(f, ast.Attribute) else None
                if nm:
                    calls[nm] = calls.get(nm, 0) + 1
        if os.path.basename(path) == "__init__.py" and os.path.dirname(path) == target or path == target + ".py":
            exported |= set(re.findall(r"[A-Za-z_][A-Za-z0-9_]*", open(path, encoding="utf-8").read())) if path.endswith("__init__.py") else set()
    return {"calls": calls, "exported": exported}


def main():
    sources = json.load(open(os.path.join(CORPUS, "SOURCES.json")))
    usage = {}
    for line in sys.stdin:
        atom = json.loads(line)
        if atom["package"] not in usage:
            usage[atom["package"]] = package_usage(atom["package"], sources[atom["package"]])
        print(json.dumps({"id": atom["id"], **static(atom, usage)}))


if __name__ == "__main__":
    main()
