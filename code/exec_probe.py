"""Calls one function on a fixed battery of arguments and runs its doctests.
Run as a subprocess inside the sandbox: argv = root, src, module_rel, qualname.
Prints one JSON object; never reads a test file."""
import doctest
import hashlib
import importlib
import io
import itertools
import json
import os
import random
import re
import signal
import sys
import contextlib

POOL = [0, 1, -1, 2, 7, 1.5, "", "a", "abc", "Hello World", "a_b-c d", [], [1, 2, 3], [3, 1, 2], ["b", "a"], (), (1, 2), {}, {"a": 1, "b": 2}, None, True,
        "RANGE", "IDENT", "PRED", str, int]
CALLS = 40


def value(v):
    return iter(range(5)) if v == "RANGE" else (lambda x: x) if v == "IDENT" else (lambda x: bool(x) and x != 1) if v == "PRED" else v


class Timeout(Exception):
    pass


def alarm(_s, _f):
    raise Timeout()


def show(out):
    try:
        if hasattr(out, "__next__") or type(out).__name__ in ("generator", "map", "filter", "zip", "chain", "islice"):
            out = ["ITER"] + list(itertools.islice(out, 50))
        text = repr(out)
    except Timeout:
        raise
    except BaseException as e:
        return "repr-raises:" + type(e).__name__
    return hashlib.sha256(re.sub(r"0x[0-9a-fA-F]+", "0x", text)[:4000].encode()).hexdigest()[:10]


def main():
    root, src, module_rel, qualname = sys.argv[1:5]
    sys.path.insert(0, os.path.join(root, src) if src != "." else root)
    rel = module_rel[len(src) + 1:] if src != "." and module_rel.startswith(src + "/") else module_rel
    module = rel[:-3].replace("/", ".")
    module = module[:-9] if module.endswith(".__init__") else module
    out = {"import_error": None, "calls": [], "doctest": [0, 0], "bound": False}
    signal.signal(signal.SIGALRM, alarm)
    try:
        signal.alarm(10)
        mod = importlib.import_module(module)
        obj = mod
        parts = qualname.split(".")
        for p in parts:
            owner, obj = obj, getattr(obj, p)
        signal.alarm(0)
    except BaseException as e:
        signal.alarm(0)
        out["import_error"] = type(e).__name__
        print(json.dumps(out))
        return
    fn = obj
    if len(parts) == 2:
        try:
            signal.alarm(2)
            fn = getattr(owner(), parts[1])
            out["bound"] = True
        except BaseException:
            fn = obj
        finally:
            signal.alarm(0)
    code = getattr(getattr(obj, "__wrapped__", obj), "__code__", None)
    defaults = len(getattr(getattr(obj, "__wrapped__", obj), "__defaults__", None) or ())
    arity = max(0, (code.co_argcount if code else 1) - defaults - (1 if out["bound"] else 0))
    arity = min(arity, 3)
    rng = random.Random(int(hashlib.sha256(qualname.encode()).hexdigest()[:8], 16))
    tuples = [()] if arity == 0 else [tuple(rng.randrange(len(POOL)) for _ in range(arity)) for _ in range(CALLS)]
    sink = io.StringIO()
    for t in tuples:
        try:
            signal.setitimer(signal.ITIMER_REAL, 0.5)
            with contextlib.redirect_stdout(sink), contextlib.redirect_stderr(sink):
                res = "ok:" + show(fn(*[value(POOL[i]) for i in t]))
        except Timeout:
            res = "timeout"
        except BaseException as e:
            res = "exc:" + type(e).__name__
        finally:
            signal.setitimer(signal.ITIMER_REAL, 0)
        out["calls"].append(res)
    try:
        signal.alarm(10)
        runner = doctest.DocTestRunner(verbose=False, optionflags=doctest.ELLIPSIS | doctest.NORMALIZE_WHITESPACE)
        for test in doctest.DocTestFinder(recurse=False).find(obj, qualname, module=mod, globs=dict(vars(mod))):
            with contextlib.redirect_stdout(sink), contextlib.redirect_stderr(sink):
                runner.run(test, out=lambda s: None)
        out["doctest"] = [runner.tries, runner.failures]
    except BaseException as e:
        out["doctest"] = [-1, -1]
    finally:
        signal.alarm(0)
    print(json.dumps(out))


if __name__ == "__main__":
    main()
