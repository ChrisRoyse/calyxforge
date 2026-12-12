"""Calls one function on argument sets captured from the unpatched suite's run.
Subprocess inside the sandbox: argv = root, src, captures.json
(captures.json: list of [module_rel, qualname, base64 pickle]). Prints one JSON object. Reads no test file,
runs no test, evaluates no assertion."""
import base64
import contextlib
import hashlib
import importlib
import io
import itertools
import json
import os
import pickle
import random
import re
import signal
import sys


class Timeout(BaseException):
    pass


def alarm(_s, _f):
    raise Timeout()


def show(out):
    try:
        if hasattr(out, "__next__"):
            out = ["ITER"] + list(itertools.islice(out, 50))
        text = repr(out)
    except Timeout:
        raise
    except BaseException as e:
        return "repr-raises:" + type(e).__name__
    return hashlib.sha256(re.sub(r"0x[0-9a-fA-F]+", "0x", text)[:4000].encode()).hexdigest()[:10]


LOOKUP_MAX = 64   # objects visited under one name before the lookup gives up (decorator chains are a handful deep)


def raw_function(mod, qualname):
    """The plain function object whose code is `qualname`, under any decorator."""
    obj = mod
    parts = qualname.split(".")
    for p in parts[:-1]:
        obj = getattr(obj, p)
    first = obj.__dict__.get(parts[-1]) if isinstance(obj, type) else getattr(obj, parts[-1])
    seen, todo = set(), [first]
    while todo:
        c = todo.pop()
        if c is None or id(c) in seen:
            continue
        if len(seen) >= LOOKUP_MAX:   # a Mock answers every attribute with a new Mock: such a chain has no function under it
            return None
        seen.add(id(c))
        code = getattr(c, "__code__", None)
        if code is not None and getattr(code, "co_qualname", None) == qualname:
            return c
        for attr in ("__func__", "__wrapped__", "fget", "fset", "fdel", "func"):
            todo.append(getattr(c, attr, None))
    return None


def module_name(src, module_rel):
    rel = module_rel[len(src) + 1:] if src != "." and module_rel.startswith(src + "/") else module_rel
    module = rel[:-3].replace("/", ".")
    return module[:-9] if module.endswith(".__init__") else module


def main():
    root, src, caps_path = sys.argv[1:4]
    sys.path.insert(0, os.path.join(root, src) if src != "." else root)
    out = {"calls": []}
    signal.signal(signal.SIGALRM, alarm)
    found = {}

    def resolve(module_rel, qualname):
        key = (module_rel, qualname)
        if key not in found:
            try:
                signal.alarm(10)
                found[key] = raw_function(importlib.import_module(module_name(src, module_rel)), qualname)
                signal.alarm(0)
            except BaseException as e:
                signal.alarm(0)
                found[key] = "import:" + type(e).__name__
        return found[key]

    sink = io.StringIO()
    for module_rel, qualname, blob in json.load(open(caps_path)):
        fn = resolve(module_rel, qualname)
        if fn is None:
            out["calls"].append("unusable:unbound")
            continue
        if isinstance(fn, str):
            out["calls"].append("exc:" + fn[7:])
            continue
        co = fn.__code__
        pos = co.co_varnames[:co.co_argcount]
        kwonly = co.co_varnames[co.co_argcount:co.co_argcount + co.co_kwonlyargcount]
        k = co.co_argcount + co.co_kwonlyargcount
        star = co.co_varnames[k] if co.co_flags & 4 else None
        k += 1 if star else 0
        dstar = co.co_varnames[k] if co.co_flags & 8 else None
        try:
            signal.setitimer(signal.ITIMER_REAL, 2.0)
            vals = pickle.loads(base64.b64decode(blob))
            args = [vals[n] for n in pos] + (list(vals[star]) if star else [])
            kw = {n: vals[n] for n in kwonly if n in vals}
            kw.update(vals[dstar] if dstar else {})
        except BaseException as e:
            signal.setitimer(signal.ITIMER_REAL, 0)
            out["calls"].append("unusable:" + type(e).__name__)
            continue
        try:
            random.seed(0)
            with contextlib.redirect_stdout(sink), contextlib.redirect_stderr(sink):
                value = show(fn(*args, **kw))
                res = "ok:" + value + ":" + show(vals)
        except Timeout:
            res = "timeout"
        except BaseException as e:
            res = "exc:" + type(e).__name__
        finally:
            signal.setitimer(signal.ITIMER_REAL, 0)
        out["calls"].append(res)
    print(json.dumps(out))


if __name__ == "__main__":
    main()
