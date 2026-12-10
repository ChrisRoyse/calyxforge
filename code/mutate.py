"""Enumerates candidate patches: single-site AST edits of one function.

Runs inside the oracle image, so the AST is that of the pinned interpreter.
Every choice is a function of (seed, package, module, function, site): the
same image and seed give the same file byte for byte.

One record per line:
  kind      "mutant" (a candidate patch) or "sentinel" (the function body
            replaced by a raise; used only to ask "does the suite call this?")
  group     package::module::qualname  (the lineage group)
  operator  name of the edit
  pre, post the function's source before and after, both normalised by ast.unparse
  patch     how to apply it: replace lines start..end of `module` by `replacement`
"""
import argparse
import ast
import copy
import hashlib
import json
import os
import sys

CORPUS = "/corpus"
CMP = {ast.Lt: ast.LtE, ast.LtE: ast.Lt, ast.Gt: ast.GtE, ast.GtE: ast.Gt, ast.Eq: ast.NotEq, ast.NotEq: ast.Eq, ast.In: ast.NotIn, ast.NotIn: ast.In, ast.Is: ast.IsNot, ast.IsNot: ast.Is}
BIN = {ast.Add: ast.Sub, ast.Sub: ast.Add, ast.Mult: ast.FloorDiv, ast.FloorDiv: ast.Mult, ast.Div: ast.Mult, ast.Mod: ast.Mult, ast.BitAnd: ast.BitOr, ast.BitOr: ast.BitAnd, ast.LShift: ast.RShift, ast.RShift: ast.LShift}
EXC = {"ValueError": "TypeError", "TypeError": "ValueError", "KeyError": "IndexError", "IndexError": "KeyError", "AttributeError": "TypeError", "RuntimeError": "ValueError", "StopIteration": "RuntimeError"}


def h(*parts):
    return hashlib.sha256("\x1f".join(map(str, parts)).encode()).hexdigest()


def sites(fn):
    """Every (operator, node index) edit available in the function, in walk order."""
    out = []
    doc = fn.body[0].value if fn.body and isinstance(fn.body[0], ast.Expr) and isinstance(fn.body[0].value, ast.Constant) and isinstance(fn.body[0].value.value, str) else None
    for i, n in enumerate(ast.walk(fn)):
        # The function itself, its docstring, and nested docstrings are not edit sites.
        if n is fn or n is doc or (isinstance(n, ast.Expr) and isinstance(n.value, ast.Constant) and isinstance(n.value.value, str)):
            continue
        if isinstance(n, ast.Constant) and isinstance(n.value, str) and any(isinstance(p, ast.Expr) and p.value is n for p in ast.walk(fn)):
            continue
        if isinstance(n, ast.Compare) and len(n.ops) == 1 and type(n.ops[0]) in CMP:
            out.append(("compare_swap", i))
        elif isinstance(n, ast.BinOp) and type(n.op) in BIN:
            out.append(("arith_swap", i))
        elif isinstance(n, ast.BoolOp):
            out.append(("bool_swap", i))
        elif isinstance(n, (ast.If, ast.While)) or isinstance(n, ast.IfExp):
            out.append(("negate_test", i))
        elif isinstance(n, ast.Constant) and isinstance(n.value, bool):
            out.append(("const_bool", i))
        elif isinstance(n, ast.Constant) and isinstance(n.value, int):
            out.append(("const_int", i))
        elif isinstance(n, ast.Constant) and isinstance(n.value, str) and 0 < len(n.value) < 40:
            out.append(("const_str", i))
        elif isinstance(n, ast.Return) and n.value is not None and not (isinstance(n.value, ast.Constant) and n.value.value is None):
            out.append(("return_none", i))
        elif isinstance(n, (ast.Assign, ast.AugAssign, ast.Expr)) and not (isinstance(n, ast.Expr) and isinstance(n.value, ast.Constant)):
            out.append(("drop_statement", i))
        elif isinstance(n, ast.Break):
            out.append(("break_continue", i))
        elif isinstance(n, ast.Continue):
            out.append(("break_continue", i))
        elif isinstance(n, ast.Call) and len(n.args) >= 2 and not any(isinstance(a, ast.Starred) for a in n.args[:2]):
            out.append(("swap_args", i))
        elif isinstance(n, ast.Raise) and n.exc is not None:
            name = n.exc.func if isinstance(n.exc, ast.Call) else n.exc
            if isinstance(name, ast.Name) and name.id in EXC:
                out.append(("raise_type", i))
        elif isinstance(n, ast.Subscript) and isinstance(n.slice, ast.Constant) and isinstance(n.slice.value, int):
            out.append(("index_shift", i))
        elif isinstance(n, ast.UnaryOp) and isinstance(n.op, (ast.Not, ast.USub)):
            out.append(("drop_unary", i))
    return out


class Edit(ast.NodeTransformer):
    def __init__(self, op, target):
        self.op, self.target = op, target

    def visit(self, node):
        if node is not self.target:
            return self.generic_visit(node)
        op, n = self.op, node
        if op == "compare_swap":
            n.ops = [CMP[type(n.ops[0])]()]
        elif op == "arith_swap":
            n.op = BIN[type(n.op)]()
        elif op == "bool_swap":
            n.op = ast.Or() if isinstance(n.op, ast.And) else ast.And()
        elif op == "negate_test":
            n.test = ast.UnaryOp(op=ast.Not(), operand=n.test)
        elif op == "const_bool":
            n.value = not n.value
        elif op == "const_int":
            n.value = n.value + 1
        elif op == "const_str":
            n.value = n.value + "x"
        elif op == "return_none":
            n.value = ast.Constant(value=None)
        elif op == "drop_statement":
            return ast.copy_location(ast.Pass(), n)
        elif op == "break_continue":
            return ast.copy_location(ast.Continue() if isinstance(n, ast.Break) else ast.Break(), n)
        elif op == "swap_args":
            n.args[0], n.args[1] = n.args[1], n.args[0]
        elif op == "raise_type":
            name = n.exc.func if isinstance(n.exc, ast.Call) else n.exc
            name.id = EXC[name.id]
        elif op == "index_shift":
            n.slice = ast.Constant(value=n.slice.value + 1)
        elif op == "drop_unary":
            return n.operand
        return n


def functions(tree):
    """(qualname, node) for module-level functions and methods of module-level classes."""
    for n in tree.body:
        if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef)):
            yield n.name, n
        elif isinstance(n, ast.ClassDef):
            for m in n.body:
                if isinstance(m, (ast.FunctionDef, ast.AsyncFunctionDef)):
                    yield f"{n.name}.{m.name}", m


def body_size(fn):
    body = fn.body[1:] if fn.body and isinstance(fn.body[0], ast.Expr) and isinstance(getattr(fn.body[0], "value", None), ast.Constant) and isinstance(fn.body[0].value.value, str) else fn.body
    return len(body)


def render(fn, indent):
    text = ast.unparse(ast.fix_missing_locations(fn))
    return "\n".join((" " * indent + l) if l else l for l in text.split("\n"))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--packages", nargs="+", required=True)
    ap.add_argument("--seed", default="mejepa-code.v2")
    ap.add_argument("--per-function", type=int, default=10)
    ap.add_argument("--max-functions", type=int, default=140, help="per package")
    ap.add_argument("--min-statements", type=int, default=2)
    args = ap.parse_args()
    sources = json.load(open(os.path.join(CORPUS, "SOURCES.json")))
    for pkg in args.packages:
        info = sources[pkg]
        root = os.path.join(CORPUS, pkg)
        base = os.path.join(root, info["src"])
        target = os.path.join(base, info["import"])
        files = [target + ".py"] if os.path.isfile(target + ".py") else sorted(
            os.path.join(d, f) for d, _, fs in os.walk(target) for f in fs if f.endswith(".py"))
        cands = []
        for path in files:
            rel = os.path.relpath(path, root)
            parts = rel.replace("\\", "/").split("/")
            if any(p in ("tests", "test", "_vendor", "vendor", "testing") or p.startswith("test_") or p == "conftest.py" for p in parts):
                continue
            try:
                src = open(path, encoding="utf-8").read()
                tree = ast.parse(src)
            except (SyntaxError, UnicodeDecodeError):
                continue
            for qual, fn in functions(tree):
                if body_size(fn) >= args.min_statements and sites(fn):
                    cands.append((h(args.seed, pkg, rel, qual), rel, qual, fn))
        cands.sort(key=lambda c: c[0])
        for _, rel, qual, fn in cands[:args.max_functions]:
            group = f"{pkg}::{rel}::{qual}"
            start = min([fn.lineno] + [d.lineno for d in fn.decorator_list])
            pre = ast.unparse(fn)
            common = {"package": pkg, "version": info["version"], "module": rel, "qualname": qual, "group": group, "pre": pre}
            sentinel = copy.deepcopy(fn)
            sentinel.body = [ast.Raise(exc=ast.Call(func=ast.Name(id="AssertionError", ctx=ast.Load()), args=[ast.Constant(value="autosense-sentinel")], keywords=[]), cause=None)]
            print(json.dumps({**common, "id": "s" + h(args.seed, group, "sentinel")[:15], "kind": "sentinel", "operator": "sentinel", "post": ast.unparse(ast.fix_missing_locations(sentinel)),
                              "patch": {"module": rel, "start": start, "end": fn.end_lineno, "replacement": render(sentinel, fn.col_offset)}}))
            all_sites = sites(fn)
            order = sorted(range(len(all_sites)), key=lambda k: h(args.seed, group, k))
            emitted, seen = 0, {pre}
            for k in order:
                if emitted >= args.per_function:
                    break
                op, idx = all_sites[k]
                mutant = copy.deepcopy(fn)
                target_node = list(ast.walk(mutant))[idx]
                mutant = Edit(op, target_node).visit(mutant)
                try:
                    post = ast.unparse(ast.fix_missing_locations(mutant))
                    compile(post if not post.startswith("async") else post, "<mutant>", "exec")
                except Exception:
                    continue
                if post in seen:
                    continue
                seen.add(post)
                emitted += 1
                print(json.dumps({**common, "id": "m" + h(args.seed, group, op, idx)[:15], "kind": "mutant", "operator": op, "site": idx, "site_line": getattr(list(ast.walk(fn))[idx], "lineno", fn.lineno) - fn.lineno,
                                  "post": post, "patch": {"module": rel, "start": start, "end": fn.end_lineno, "replacement": render(mutant, fn.col_offset)}}))


if __name__ == "__main__":
    main()
