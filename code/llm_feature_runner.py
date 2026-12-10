"""Runs one model-written feature function over atoms, inside the sandbox
(no network, read-only root, memory and time capped by the container).
argv[1]: the candidate's source. stdin: JSON lines with "pre" and "post".
stdout: one JSON list of floats per atom, or one {"error": ...} line and exit 3."""
import json
import math
import signal
import sys


def main():
    src = open(sys.argv[1], encoding="utf-8").read()
    scope = {}
    try:
        exec(compile(src, "<candidate>", "exec"), scope)
        fn = scope["feature"]
    except BaseException as e:
        print(json.dumps({"error": f"does not define feature(): {type(e).__name__}: {e}"[:300]}))
        sys.exit(3)
    width = None
    signal.signal(signal.SIGALRM, lambda *_: (_ for _ in ()).throw(TimeoutError("one atom took over 2 s")))
    for n, line in enumerate(sys.stdin):
        a = json.loads(line)
        try:
            signal.alarm(2)
            v = [float(x) for x in fn(a["pre"], a["post"])]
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
