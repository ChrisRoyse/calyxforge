"""Runs one model-written feature function over atoms, inside the sandbox
(no network, read-only root, memory and time capped by the container).
argv[1]: the candidate's source. argv[2:]: sources of earlier admitted
features, callable from the candidate as helper_0, helper_1, ...
stdin: JSON lines with "pre", "post" and (when the cohort has one) "trace".
stdout: one JSON list of floats per atom, or one {"error": ...} line and exit 3.

The candidate's namespace already holds the standard-library modules the
prompt names, so a function that forgets an import still runs."""
import ast
import collections
import difflib
import io
import itertools
import json
import math
import re
import signal
import sys
import tokenize

STDLIB = {"ast": ast, "collections": collections, "difflib": difflib, "io": io, "itertools": itertools, "math": math, "re": re, "tokenize": tokenize}


def load(path, extra):
    scope = dict(STDLIB, **extra)
    exec(compile(open(path, encoding="utf-8").read(), "<candidate>", "exec"), scope)
    fn = scope["feature"]
    arity = fn.__code__.co_argcount
    return (lambda pre, post, trace: fn(pre, post, trace)) if arity >= 3 else (lambda pre, post, trace: fn(pre, post))


def main():
    try:
        helpers = {f"helper_{i}": load(p, {}) for i, p in enumerate(sys.argv[2:])}
        # A helper called with two arguments gets an empty trace.
        wrapped = {k: (lambda h: lambda pre, post, trace=None: h(pre, post, trace or {}))(h) for k, h in helpers.items()}
        fn = load(sys.argv[1], wrapped)
    except BaseException as e:
        print(json.dumps({"error": f"does not define feature(): {type(e).__name__}: {e}"[:300]}))
        sys.exit(3)
    width = None
    signal.signal(signal.SIGALRM, lambda *_: (_ for _ in ()).throw(TimeoutError("one atom took over 2 s")))
    for n, line in enumerate(sys.stdin):
        a = json.loads(line)
        try:
            signal.alarm(2)
            v = [float(x) for x in fn(a["pre"], a["post"], a.get("trace") or {})]
            signal.alarm(0)
            if not v or len(v) > 8 or any(not math.isfinite(x) for x in v) or (width is not None and len(v) != width):
                raise ValueError(f"must return 1 to 8 finite floats, the same count every time; got {v[:10]}")
            width = len(v)
        except BaseException as e:
            print(json.dumps({"error": f"atom {n}: {type(e).__name__}: {e}"[:300]}))
            sys.exit(3)
        print(json.dumps(v))


if __name__ == "__main__":
    main()
