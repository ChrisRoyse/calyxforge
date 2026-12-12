"""Turn a list of candidate package names into a pinned corpus listing (name version import_name).

A name is kept only if:
  - it is in none of the earlier corpora given with --exclude-listing (a listing's first column);
  - its latest PyPI release has an sdist;
  - every dependency it requires unconditionally (no extra, marker true for the image's Python)
    is already installed in the image (--installed: a pip freeze), and the package is not itself
    installed there (a corpus copy would shadow the one pytest imports);
  - the sdist holds a test directory or loose test_*.py files, and one importable top-level name.
Every decision is printed with its reason. Usage:
  python resolve_packages.py <candidates.txt> <installed_freeze.txt> <out_listing> --exclude-listing a.txt b.txt
"""
import argparse
import io
import json
import re
import sys
import tarfile
import time
import urllib.request
import zipfile

from packaging.markers import default_environment
from packaging.requirements import Requirement
from packaging.utils import canonicalize_name

ENV = dict(default_environment(), python_version="3.12", python_full_version="3.12.16", sys_platform="linux", platform_system="Linux", implementation_name="cpython")


def get(url, timeout=60):
    for attempt in range(5):
        try:
            return urllib.request.urlopen(url, timeout=timeout).read()
        except Exception:
            if attempt == 4:
                raise
            time.sleep(2 + 3 * attempt)


def names_in(listing):
    out = set()
    for line in open(listing):
        line = line.split("#")[0].strip()
        if line:
            out.add(canonicalize_name(line.split()[0]))
    return out


def members(blob, filename):
    if filename.endswith(".zip"):
        return zipfile.ZipFile(io.BytesIO(blob)).namelist()
    return tarfile.open(fileobj=io.BytesIO(blob)).getnames()


def import_name(paths):
    """The single top-level importable name at the sdist root or under src/, ignoring tests, docs, setup files."""
    top = set()
    for p in paths:
        parts = p.split("/")[1:]  # drop the sdist's own top directory
        if parts and parts[0] == "src":
            parts = parts[1:]
        if len(parts) >= 2 and parts[1] == "__init__.py":
            top.add(parts[0])
        elif len(parts) == 1 and parts[0].endswith(".py"):
            top.add(parts[0][:-3])
    bad = re.compile(r"^(test|tests|testing|docs?|examples?|setup|conftest|noxfile|tasks|fabfile|bench.*|_?version|runtests|ez_setup|build|scripts?)$|^test_")
    top = sorted(t for t in top if not bad.match(t))
    return top


def has_tests(paths):
    rel = ["/".join(p.split("/")[1:]) for p in paths]
    return any(r.split("/")[0] in ("tests", "test", "testing") for r in rel if "/" in r) or any(re.match(r"^test.*\.py$", r) for r in rel) or any(re.search(r"/tests?/test_[^/]*\.py$", r) for r in rel)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("candidates")
    ap.add_argument("installed")
    ap.add_argument("out")
    ap.add_argument("--exclude-listing", nargs="*", default=[])
    a = ap.parse_args()
    installed = {canonicalize_name(l.split("==")[0]) for l in open(a.installed).read().split() if "==" in l}
    earlier = set().union(*[names_in(f) for f in a.exclude_listing]) if a.exclude_listing else set()
    cands = []
    for line in open(a.candidates):
        cands += line.split("#")[0].split()
    kept, report = [], []
    for name in dict.fromkeys(cands):
        cn = canonicalize_name(name)
        why = None
        try:
            if cn in earlier:
                why = "in an earlier corpus"
            elif cn in installed:
                why = "installed in the image"
            else:
                meta = json.loads(get(f"https://pypi.org/pypi/{name}/json"))
                ver = meta["info"]["version"]
                sd = next((u for u in meta["urls"] if u["packagetype"] == "sdist"), None)
                reqs = []
                for r in meta["info"].get("requires_dist") or []:
                    q = Requirement(r)
                    if q.marker is None or q.marker.evaluate(dict(ENV, extra="")):
                        reqs.append(canonicalize_name(q.name))
                missing = sorted(set(reqs) - installed)
                if sd is None:
                    why = "no sdist"
                elif missing:
                    why = "needs " + ",".join(missing)
                else:
                    paths = members(get(sd["url"], 120), sd["filename"])
                    imp = import_name(paths)
                    if not has_tests(paths):
                        why = "no tests in the sdist"
                    elif len(imp) != 1:
                        why = f"top-level names {imp}"
                    else:
                        kept.append((name, ver, imp[0]))
        except Exception as e:
            why = f"error {e!r}"[:120]
        report.append({"name": name, "kept": why is None, "why": why})
        print(json.dumps(report[-1]), flush=True)
    with open(a.out, "w") as f:
        f.write("# name version import_name   (v4 candidates, resolved by scripts/resolve_packages.py from code/candidates_v4.txt)\n")
        for n, v, i in kept:
            f.write(f"{n} {v} {i}\n")
    print(json.dumps({"candidates": len(report), "kept": len(kept)}))


if __name__ == "__main__":
    main()
