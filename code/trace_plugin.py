"""pytest plugin: what the UNPATCHED suite executes, test by test.

Records, for source files under TRACE_ROOT (the package, never its tests):
  - the set of (file, line) each test executes
  - how often each target function is called, and whether its caller is
    package code or not
  - exception types seen passing through each target function's frames
  - up to CAP pickled argument sets per target function, for later replay
  - up to ENTRY_PER_TEST pickled argument sets per test, taken where code
    outside the package (the test or a fixture) calls into the package
  - for each captured entry call (ruling D23), what the calling test frame did
    with the value it got back, read from the opcodes that frame executed next:
      discarded      popped unused
      compared       a comparison or an assert* call within a few opcodes
      checked_later  stored, then loaded later and compared or asserted on
      stored_used    stored and loaded later, never compared
      stored_unused  stored and never loaded again
      raised         the call raised instead of returning
      other          used some other way (passed on, returned, attribute read)
      unwatched      the caller was not test code
    and, per test, how many comparisons and assert* calls its frames executed
    after its first captured entry call.

  - fork-at-entry replay (Route 3 of #10): where a call's arguments cannot be
    pickled, the process forks at the call's entry; each child calls the
    untouched function, or one patched version of it, on the LIVE arguments,
    reports how it returned, and exits without resuming the test. No test runs
    on patched code and no assertion is evaluated.

It reads no test source text and no expected value, and evaluates no
assertion: opcode names and the names of local variables, as executed, are
all it looks at. It runs on the base tree only.
"""
import ast
import collections
import dis
import json
import os
import pickle
import select
import signal
import sys
import textwrap
import threading
import types

import pytest

ROOT = os.environ.get("TRACE_ROOT", "")
OUT = os.environ.get("TRACE_OUT", "")
CAP = 40          # captured argument sets per function
PER_TEST = 3      # at most this many from one test, so captures spread over tests
MAX_BLOB = 8192
ENTRY_PER_TEST = 6   # calls made from outside the package (a test or fixture) captured per test
ENTRY_BLOB = 4096

_targets = {}     # (file, qualname) -> (start, end, group)
_patches = {}     # group -> [(mutant id, replacement text)]
if os.environ.get("TRACE_TARGETS"):
    for t in json.load(open(os.environ["TRACE_TARGETS"])):
        _targets[(t["file"], t["qualname"])] = (t["start"], t["end"], t["group"])
        _patches[t["group"]] = [(p["id"], p["replacement"]) for p in t.get("patches", [])]
FORK_CAP = 12        # forked calls per function
FORK_PER_TEST = 2    # at most this many from one test
FORK_SECONDS = 2.0
FORK_TRIES = 3       # attempts allowed per reading the caps allow: a call whose untouched version fails in the child still costs seconds
_forks = collections.defaultdict(list)                # group -> [(test, {mutant id: code})]
_fork_tries = collections.Counter()                   # group -> forked attempts; (group, test) -> the same, per test
_patched_code = {}                                     # (group, mutant id) -> code object or a reason it has none

_files = {}
_current = [None]
_busy = [False]
_lines = collections.defaultdict(set)                 # test -> {(fid, line)}
_hits = collections.Counter()                         # (fid, line) -> executions
_calls = collections.defaultdict(collections.Counter)  # group -> {test: calls}
_direct = collections.Counter()                       # group -> calls whose caller is not package code
_exc = collections.defaultdict(lambda: collections.defaultdict(set))  # group -> type -> {tests}
_caps = collections.defaultdict(list)                 # group -> [(test, blob)]
_cap_seen = collections.defaultdict(set)
_cap_fail = collections.Counter()
_entries = collections.defaultdict(list)              # test -> [(file, qualname, blob)]
_entry_use = collections.defaultdict(list)            # test -> [use code], aligned with _entries[test]
_checks = collections.Counter()                       # test -> comparisons and assert* calls after its first captured entry
_pending = {}                                          # id(package frame) -> (test, index, test frame)
_watch = collections.defaultdict(list)                # id(test frame) -> [watch dicts]
_raised = set()                                        # id(package frame) whose last event was an exception
_ops = {}                                              # code object -> {offset: (opname, argval as str)}
COMPARE = {"COMPARE_OP", "CONTAINS_OP", "IS_OP"}
WINDOW = 4
_entry_fail = collections.Counter()
_group_of_code = {}


def _skip(path):
    parts = path[len(ROOT):].replace("\\", "/").split("/")
    return any(p in ("tests", "test", "testing", "_vendor", "vendor") or p.startswith("test_") or p == "conftest.py" for p in parts)


def _fid(path):
    if path not in _files:
        _files[path] = None if _skip(path) else len([v for v in _files.values() if v is not None])
    return _files[path]


def _capture(frame, group, test):
    got = _caps[group]
    if len(got) >= CAP or sum(1 for t, _ in got if t == test) >= PER_TEST:
        return
    co = frame.f_code
    n = co.co_argcount + co.co_kwonlyargcount + bool(co.co_flags & 4) + bool(co.co_flags & 8)
    _busy[0] = True
    failed = False
    try:
        vals = {k: frame.f_locals[k] for k in co.co_varnames[:n] if k in frame.f_locals}
        blob = pickle.dumps(vals, protocol=4)
        if len(blob) > MAX_BLOB:
            _cap_fail[group] += 1
            failed = True
        elif blob not in _cap_seen[group]:
            _cap_seen[group].add(blob)
            got.append((test, blob))
    except (Exception, RecursionError):
        _cap_fail[group] += 1
        failed = True
    finally:
        _busy[0] = False
    if failed and _patches.get(group):
        _fork(frame, group, test)


def _patched(group, mid, text, original):
    """The code object of one patched version of `original` (a function), or a string saying why there is none."""
    key = (group, mid)
    if key in _patched_code:
        return _patched_code[key]
    try:
        tree = ast.parse(textwrap.dedent(text))
        fn = next(n for n in tree.body if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef)))
        fn.decorator_list = []
        free = original.__code__.co_freevars
        # Free variables (a closure, or the __class__ cell super() needs) are bound by an enclosing function of the same names.
        outer = ast.parse(f"def __outer({', '.join(free)}):\n    pass\n").body[0] if free else None
        if outer is not None:
            outer.body = [fn, ast.Return(value=ast.Name(id=fn.name, ctx=ast.Load()))]
            tree.body = [outer]
        else:
            tree.body = [fn]
        ast.fix_missing_locations(tree)
        ns = {}
        exec(compile(tree, original.__code__.co_filename, "exec"), dict(original.__globals__), ns)
        made = ns["__outer"](*[None] * len(free)) if free else ns[fn.name]
        code = made.__code__
        if sorted(code.co_freevars) != sorted(free):
            code = "freevars-differ"
    except Exception as e:  # recorded: this mutant has no forked reading
        code = "compile:" + type(e).__name__
    _patched_code[key] = code
    return code


def _fork(frame, group, test):
    """Fork at this call's entry: one child per version (untouched first), each calling it on the live arguments."""
    got = _forks[group]
    if len(got) >= FORK_CAP or sum(1 for t, _ in got if t == test) >= FORK_PER_TEST:
        return
    if _fork_tries[group] >= FORK_TRIES * FORK_CAP or _fork_tries[(group, test)] >= FORK_TRIES * FORK_PER_TEST:
        return
    _busy[0] = True
    try:
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        import replay_probe as rp
        co = frame.f_code
        fn = rp.raw_function(sys.modules.get(frame.f_globals.get("__name__")), co.co_qualname) if frame.f_globals.get("__name__") in sys.modules else None
        if fn is None or fn.__code__ is not co:
            return
        pos = co.co_varnames[:co.co_argcount]
        kwonly = co.co_varnames[co.co_argcount:co.co_argcount + co.co_kwonlyargcount]
        k = co.co_argcount + co.co_kwonlyargcount
        star = co.co_varnames[k] if co.co_flags & 4 else None
        k += 1 if star else 0
        dstar = co.co_varnames[k] if co.co_flags & 8 else None
        loc = frame.f_locals
        args = [loc[n] for n in pos] + (list(loc[star]) if star else [])
        kw = {n: loc[n] for n in kwonly if n in loc}
        kw.update(loc[dstar] if dstar else {})
        cells = dict(zip(co.co_freevars, fn.__closure__ or ()))
        versions = [(None, co)] + [(mid, _patched(group, mid, text, fn)) for mid, text in _patches[group]]
        out = {}
        base = None
        _fork_tries[group] += 1
        _fork_tries[(group, test)] += 1
        for mid, code in versions:
            if isinstance(code, str):
                out[mid] = "unusable"
                continue
            res = _run_forked(rp, fn, code, cells, args, kw)
            if mid is None:
                base = res
                if base.startswith(("unusable", "timeout")):
                    return
            else:
                out[mid] = _code_of(base, res)
        got.append((test, out))
    except Exception:
        return
    finally:
        _busy[0] = False


ARCH = {"AssertionError": "assert", "TypeError": "type", "AttributeError": "type", "NameError": "type", "UnboundLocalError": "type", "KeyError": "key", "IndexError": "key", "LookupError": "key"}


def _code_of(b, c):
    """The same codes as the differential replay (senses_replay.py)."""
    if c == b:
        return "same"
    if c == "timeout":
        return "timeout"
    if c.startswith("exc:"):
        return ARCH.get(c[4:], "other")
    if c.startswith("unusable"):
        return "other"
    return "diff" if b.startswith("ok:") else "newly_ok"


def _run_forked(rp, fn, code, cells, args, kw):
    r, w = os.pipe()
    pid = os.fork()
    if pid == 0:  # child: never returns into the test
        try:
            sys.settrace(None)
            threading.settrace(None)
            os.close(r)
            null = os.open(os.devnull, os.O_WRONLY)
            os.dup2(null, 1)
            os.dup2(null, 2)
            signal.signal(signal.SIGALRM, rp.alarm)
            closure = tuple(cells[n] for n in code.co_freevars) if code.co_freevars else None
            f = types.FunctionType(code, fn.__globals__, fn.__name__, fn.__defaults__, closure)
            f.__kwdefaults__ = fn.__kwdefaults__
            try:
                signal.setitimer(signal.ITIMER_REAL, FORK_SECONDS)
                import random
                random.seed(0)
                value = rp.show(f(*args, **kw))
                res = "ok:" + value + ":" + rp.show((args, kw))
            except rp.Timeout:
                res = "timeout"
            except BaseException as e:
                res = "exc:" + type(e).__name__
            finally:
                signal.setitimer(signal.ITIMER_REAL, 0)
            os.write(w, res.encode()[:200])
        finally:
            os._exit(0)
    os.close(w)
    data = b""
    ready, _, _ = select.select([r], [], [], FORK_SECONDS + 3.0)
    if ready:
        data = os.read(r, 256)
    os.close(r)
    if not ready:
        os.kill(pid, signal.SIGKILL)
    os.waitpid(pid, 0)
    return data.decode() or ("timeout" if not ready else "unusable:child")


def _is_test_code(path):
    return path.startswith(ROOT) and _fid(path) is None


def _code_ops(co):
    """Per code object: offset -> (opname, argval), and line -> [(opname, argval)] in offset order."""
    t = _ops.get(co)
    if t is None:
        by_off, by_line, line = {}, collections.defaultdict(list), None
        for i in dis.get_instructions(co):
            if i.opname == "CACHE":
                continue
            if i.positions is not None and i.positions.lineno is not None:
                line = i.positions.lineno
            v = str(i.argval) if i.opname.startswith(("LOAD_", "STORE_")) else ""
            by_off[i.offset] = (i.opname, v, line)
            by_line[line].append((i.opname, v))
        t = _ops[co] = (by_off, dict(by_line), sorted(by_off))
    return t


def _names(val):
    return val.replace("(", " ").replace(")", " ").replace(",", " ").replace("'", " ").split()


def _is_load(name):
    return name.startswith("LOAD_FAST") or name in ("LOAD_NAME", "LOAD_DEREF", "LOAD_GLOBAL")


def _is_store(name):
    return name.startswith("STORE_FAST") or name in ("STORE_NAME", "STORE_DEREF", "STORE_GLOBAL")


def _settle(w, code):
    w["code"], w["state"] = code, "done"
    _entry_use[w["test"]][w["idx"]] = code


def _after_call(w, back):
    """The opcodes that run straight after the call returns: up to WINDOW of them, same line."""
    by_off, _, offs = _code_ops(back.f_code)
    # While the callee runs, the caller's f_lasti points into the CALL instruction's inline caches.
    at = max((o for o in offs if o <= back.f_lasti), default=None)
    line = by_off[at][2] if at is not None else None
    k = 0
    for off in offs:
        if off <= back.f_lasti:
            continue
        name, val, ln = by_off[off]
        if ln != line or k >= WINDOW:
            break
        k += 1
        if name == "POP_TOP" and k == 1:
            return _settle(w, "discarded")
        if name in COMPARE:
            return _settle(w, "compared")
        if _is_store(name) and k == 1:
            w["code"], w["var"], w["state"] = "stored_unused", val, "track"
            _entry_use[w["test"]][w["idx"]] = "stored_unused"
            # The rest of the same line (pytest's rewritten assert stores the call's value, then compares it there).
            rest = [by_off[o][:2] for o in offs if o > off and by_off[o][2] == line]
            for j, (n, v) in enumerate(rest):
                if _is_load(n) and val in _names(v):
                    if any(m in COMPARE for m, _ in rest[j + 1:j + 1 + WINDOW]):
                        return _settle(w, "compared")
                    w["code"] = "stored_used"
                    _entry_use[w["test"]][w["idx"]] = "stored_used"
            return
        if name.startswith(("CALL", "RETURN", "STORE_", "JUMP", "POP_JUMP")):
            break
    # Used some other way; an assert* call before the frame's next line still counts as a check.
    w["code"], w["state"] = "other", "window"
    _entry_use[w["test"]][w["idx"]] = "other"


def _test_local(frame, event, arg):
    if _busy[0]:
        return _test_local
    ws = _watch.get(id(frame))
    if event == "line" and ws:
        ops = _code_ops(frame.f_code)[1].get(frame.f_lineno, [])
        _checks[ws[0]["test"]] += sum(1 for n, _ in ops if n in COMPARE)
        for w in ws:
            if w["state"] == "window":
                w["state"] = "done"
            elif w["state"] == "track":
                w["k"] = 0
                for j, (n, v) in enumerate(ops):
                    if _is_load(n) and w["var"] in _names(v):
                        if w["code"] == "stored_unused":
                            w["code"] = "stored_used"
                            _entry_use[w["test"]][w["idx"]] = "stored_used"
                        w["k"] = 1
                        if any(m in COMPARE for m, _ in ops[j + 1:j + 1 + WINDOW]):
                            _settle(w, "checked_later")
                            break
                    elif _is_store(n) and v == w["var"] and w["k"] == 0:
                        w["state"] = "done"
                        break
    elif event == "return":
        _watch.pop(id(frame), None)
    return _test_local


def _assert_call(frame):
    """An assert* (or fail*) method called from a watched test frame counts as a check of what that frame holds."""
    back = frame.f_back
    if back is None or id(back) not in _watch:
        return
    _checks[_watch[id(back)][0]["test"]] += 1
    for w in _watch[id(back)]:
        if w["state"] == "window":
            _settle(w, "compared")
        elif w["state"] == "track" and w["k"] > 0:
            _settle(w, "checked_later")


def _entry(frame, path, test):
    """A call into the package from outside it: where a test hands the package its inputs."""
    got = _entries[test]
    co = frame.f_code
    if len(got) >= ENTRY_PER_TEST or "<" in co.co_qualname:
        return
    n = co.co_argcount + co.co_kwonlyargcount + bool(co.co_flags & 4) + bool(co.co_flags & 8)
    _busy[0] = True
    try:
        blob = pickle.dumps({k: frame.f_locals[k] for k in co.co_varnames[:n] if k in frame.f_locals}, protocol=4)
        item = (path[len(ROOT):], co.co_qualname, blob)
        if len(blob) > ENTRY_BLOB:
            _entry_fail[test] += 1
        elif item not in got:
            got.append(item)
            _entry_use[test].append("unwatched")
            back = frame.f_back
            if back is not None and _is_test_code(back.f_code.co_filename):
                _pending[id(frame)] = (test, len(got) - 1, back)
    except (Exception, RecursionError):
        _entry_fail[test] += 1
    finally:
        _busy[0] = False


def _returned(frame):
    """A captured entry call returns (or raises) into its test frame: classify what runs next, keep watching that frame."""
    test, idx, back = _pending.pop(id(frame))
    if id(frame) in _raised:
        _raised.discard(id(frame))
        _entry_use[test][idx] = "raised"
        return
    w = {"test": test, "idx": idx, "state": "next", "code": None, "var": None, "k": 0}
    _after_call(w, back)
    if w["state"] != "done":
        back.f_trace = _test_local
        _watch[id(back)].append(w)


def _local_for(fid, group):
    def local(frame, event, arg):
        if _busy[0]:
            return local
        if event == "line":
            key = (fid, frame.f_lineno)
            _lines[_current[0]].add(key)
            _hits[key] += 1
            _raised.discard(id(frame))
        elif event == "exception":
            if group is not None:
                _exc[group][arg[0].__name__].add(_current[0])
            if id(frame) in _pending:
                _raised.add(id(frame))
        elif event == "return" and id(frame) in _pending:
            _returned(frame)
        return local
    return local


def _tracer(frame, event, arg):
    if _busy[0] or event != "call":
        return None
    co = frame.f_code
    path = co.co_filename
    if _watch and (co.co_name.startswith(("assert", "fail")) or co.co_name in ("approx",)):
        _assert_call(frame)
    if not path.startswith(ROOT):
        return None
    fid = _fid(path)
    if fid is None:
        return None
    group = _group_of_code.get(co, 0)
    if group == 0:
        t = _targets.get((path, co.co_qualname))
        group = t[2] if t and t[0] <= co.co_firstlineno <= t[1] else None
        _group_of_code[co] = group
    test = _current[0]
    back = frame.f_back
    outside = back is None or not back.f_code.co_filename.startswith(ROOT) or _fid(back.f_code.co_filename) is None
    if test is not None and outside:
        _entry(frame, path, test)
    if group is not None and test is not None:
        _calls[group][test] += 1
        if outside:
            _direct[group] += 1
        _capture(frame, group, test)
    return _local_for(fid, group)


# A suite that draws random numbers makes different calls on every run, and a reading of it would not repeat. Under the
# tracer each test starts from the same state: `random` is seeded from the test's id, and the operating system's
# randomness (os.urandom, and through it SystemRandom, secrets, uuid4) is a counter hashed with that id.
import hashlib as _hashlib
import random as _random

_draws = [0]


def _urandom(n):
    out = b""
    while len(out) < n:
        _draws[0] += 1
        out += _hashlib.sha256(f"autosense-trace|{_current[0]}|{_draws[0]}".encode()).digest()
    return out[:n]


@pytest.hookimpl(hookwrapper=True)
def pytest_runtest_protocol(item, nextitem):
    _current[0] = item.nodeid
    _draws[0] = 0
    _random.seed(item.nodeid)
    yield
    _current[0] = None


def pytest_sessionstart(session):
    if ROOT:
        os.urandom = _urandom
        _random._urandom = _urandom
        _random.seed("autosense-trace")   # collection imports the test modules: module-level draws repeat too
        threading.settrace(_tracer)
        sys.settrace(_tracer)


def pytest_sessionfinish(session, exitstatus):
    sys.settrace(None)
    threading.settrace(None)
    if not OUT:
        return
    names = {v: k[len(ROOT):].lstrip("/") for k, v in _files.items() if v is not None}
    tests = sorted(t for t in _lines if t is not None)
    with open(OUT, "w") as f:
        json.dump({
            "files": [names[i] for i in range(len(names))],
            "tests": tests,
            "lines": {t: sorted(_lines[t]) for t in tests},
            "import_lines": sorted(_lines.get(None, ())),
            "hits": sorted([k[0], k[1], v] for k, v in _hits.items()),
            "calls": {g: dict(sorted(c.items())) for g, c in sorted(_calls.items())},
            "direct": dict(sorted(_direct.items())),
            "exceptions": {g: {k: sorted(v - {None}) for k, v in sorted(d.items())} for g, d in sorted(_exc.items())},
            "capture_failures": dict(sorted(_cap_fail.items())),
            "entry_failures": dict(sorted(_entry_fail.items())),
            "entry_use": {t: _entry_use[t] for t in tests if t in _entry_use},
            "forks": {g: [[t, codes] for t, codes in v] for g, v in sorted(_forks.items())},
            "fork_tries": {g: n for g, n in sorted((g, n) for g, n in _fork_tries.items() if isinstance(g, str))},
            "checks": {t: _checks[t] for t in tests if _checks.get(t)},
        }, f)
    with open(OUT + ".captures", "wb") as f:
        pickle.dump({"functions": {g: v for g, v in sorted(_caps.items())}, "entries": {t: v for t, v in sorted(_entries.items())}}, f, protocol=4)
