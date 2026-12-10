"""pytest plugin: what the UNPATCHED suite executes, test by test.

Records, for source files under TRACE_ROOT (the package, never its tests):
  - the set of (file, line) each test executes
  - how often each target function is called, and whether its caller is
    package code or not
  - exception types seen passing through each target function's frames
  - up to CAP pickled argument sets per target function, for later replay
  - up to ENTRY_PER_TEST pickled argument sets per test, taken where code
    outside the package (the test or a fixture) calls into the package

It reads no test source and no assertion. It runs on the base tree only.
"""
import collections
import json
import os
import pickle
import sys
import threading

import pytest

ROOT = os.environ.get("TRACE_ROOT", "")
OUT = os.environ.get("TRACE_OUT", "")
CAP = 40          # captured argument sets per function
PER_TEST = 3      # at most this many from one test, so captures spread over tests
MAX_BLOB = 8192
ENTRY_PER_TEST = 6   # calls made from outside the package (a test or fixture) captured per test
ENTRY_BLOB = 4096

_targets = {}     # (file, qualname) -> (start, end, group)
if os.environ.get("TRACE_TARGETS"):
    for t in json.load(open(os.environ["TRACE_TARGETS"])):
        _targets[(t["file"], t["qualname"])] = (t["start"], t["end"], t["group"])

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
    try:
        vals = {k: frame.f_locals[k] for k in co.co_varnames[:n] if k in frame.f_locals}
        blob = pickle.dumps(vals, protocol=4)
        if len(blob) > MAX_BLOB:
            _cap_fail[group] += 1
        elif blob not in _cap_seen[group]:
            _cap_seen[group].add(blob)
            got.append((test, blob))
    except (Exception, RecursionError):
        _cap_fail[group] += 1
    finally:
        _busy[0] = False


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
    except (Exception, RecursionError):
        _entry_fail[test] += 1
    finally:
        _busy[0] = False


def _local_for(fid, group):
    def local(frame, event, arg):
        if _busy[0]:
            return local
        if event == "line":
            key = (fid, frame.f_lineno)
            _lines[_current[0]].add(key)
            _hits[key] += 1
        elif event == "exception" and group is not None:
            _exc[group][arg[0].__name__].add(_current[0])
        return local
    return local


def _tracer(frame, event, arg):
    if _busy[0] or event != "call":
        return None
    co = frame.f_code
    path = co.co_filename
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


@pytest.hookimpl(hookwrapper=True)
def pytest_runtest_protocol(item, nextitem):
    _current[0] = item.nodeid
    yield
    _current[0] = None


def pytest_sessionstart(session):
    if ROOT:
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
        }, f)
    with open(OUT + ".captures", "wb") as f:
        pickle.dump({"functions": {g: v for g, v in sorted(_caps.items())}, "entries": {t: v for t, v in sorted(_entries.items())}}, f, protocol=4)
