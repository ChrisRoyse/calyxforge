"""Image build step: fetch each package's sdist from PyPI, check its sha256
against the index, unpack it under /corpus/<name>, and record what was fetched.
The package itself is NOT installed: tests import the unpacked (later patched) tree."""
import hashlib, io, json, os, sys, tarfile, time, urllib.request, zipfile


def get(url, timeout):
    """Name resolution inside a build container fails now and then; retry before giving up."""
    for attempt in range(8):
        try:
            return urllib.request.urlopen(url, timeout=timeout).read()
        except Exception:
            if attempt == 7:
                raise
            time.sleep(2 + 3 * attempt)


def main(listing, root):
    os.makedirs(root, exist_ok=True)
    sources = {}
    for line in open(listing):
        line = line.split("#")[0].strip()
        if not line:
            continue
        name, version, imp = line.split()
        try:
            meta = json.loads(get(f"https://pypi.org/pypi/{name}/{version}/json", 60))
            sd = next(u for u in meta["urls"] if u["packagetype"] == "sdist")
            blob = get(sd["url"], 120)
            digest = hashlib.sha256(blob).hexdigest()
            if digest != sd["digests"]["sha256"]:
                raise RuntimeError("sha256 mismatch")
            dest = os.path.join(root, name)
            if sd["filename"].endswith(".zip"):
                zipfile.ZipFile(io.BytesIO(blob)).extractall(dest + ".x")
            else:
                tarfile.open(fileobj=io.BytesIO(blob)).extractall(dest + ".x", filter="data")
            (top,) = os.listdir(dest + ".x")
            os.rename(os.path.join(dest + ".x", top), dest)
            os.rmdir(dest + ".x")
            src = "src" if os.path.exists(os.path.join(dest, "src", imp)) or os.path.exists(os.path.join(dest, "src", imp + ".py")) else "."
            tests = next((t for t in ("tests", "test", os.path.join(src, imp, "tests"), "testing") if os.path.isdir(os.path.join(dest, t))), None)
            if tests is None:
                loose = sorted(f for f in os.listdir(dest) if f.startswith("test") and f.endswith(".py"))
                tests = " ".join(loose) if loose else None
            sources[name] = {"version": version, "import": imp, "sdist": sd["filename"], "sha256": digest, "src": src, "tests": tests, "fixture": False}
            print("fetched", name, version, "src=" + src, "tests=" + str(tests), flush=True)
        except Exception as e:  # recorded, and the package is simply absent from the corpus
            sources[name] = {"version": version, "import": imp, "error": repr(e)}
            print("FAILED", name, e, flush=True)
    json.dump(sources, open(os.path.join(root, "SOURCES.json"), "w"), indent=1, sort_keys=True)

if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
