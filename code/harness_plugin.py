"""pytest plugin: one JSON record of what failed and with which exception type."""
import json
import os

import pytest

_fail, _collect, _counts = [], [], {"passed": 0, "failed": 0, "skipped": 0}


@pytest.hookimpl(hookwrapper=True)
def pytest_runtest_makereport(item, call):
    outcome = yield
    report = outcome.get_result()
    report.harness_exc = call.excinfo.typename if call.excinfo is not None else None


def pytest_runtest_logreport(report):
    if report.when == "call" and report.passed:
        _counts["passed"] += 1
    elif report.skipped and report.when != "teardown":
        _counts["skipped"] += 1
    elif report.failed:
        _counts["failed"] += 1
        typ = getattr(report, "harness_exc", None) or "Unknown"
        if typ == "Failed" and "Timeout" in str(report.longrepr)[-400:]:
            typ = "Timeout"
        _fail.append([report.nodeid, typ, report.when])


def pytest_collectreport(report):
    if report.failed:
        lines = [l for l in str(report.longrepr).strip().splitlines() if l.strip()]
        head = lines[-1].lstrip("E ").split(":", 1)[0].strip() if lines else ""
        _collect.append([report.nodeid, head.split(".")[-1] if head.replace(".", "").replace("_", "").isalnum() else "Unknown"])


def pytest_sessionfinish(session, exitstatus):
    out = os.environ.get("HARNESS_OUT")
    if out:
        with open(out, "w") as f:
            json.dump({"exit": int(exitstatus), "counts": _counts, "failures": sorted(_fail), "collect_errors": sorted(_collect)}, f)
