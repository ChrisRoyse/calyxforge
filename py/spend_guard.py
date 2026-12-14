"""A hard spending limit for paid API calls (owner's rule, 2026-12-14: $20 of DeepSeek for v6, no more).

Every call is charged in advance at a ceiling price and settled with the tokens it used; a call that
would take the run past its allowance is not made. Every 25 calls the account balance is read, and the
run stops if it is below the floor. The balance lags, so the token tally is the primary limit.
Prices are ceilings set above the 2026-12-14 cost pilot (54 Flash calls: $0.37 of balance for 265k output and
19k input tokens, so at most $1.4 per million output tokens). The account-level floor is the backstop.
"""
import json
import os
import threading
import urllib.request

PRICE_IN, PRICE_OUT = 0.6e-6, 1.8e-6  # dollars per token, ceilings
RESERVE = 0.10  # dollars held back per call in flight


class SpendLimit(Exception):
    pass


class Guard:
    def __init__(self, allowance, floor, url="https://api.deepseek.com", ledger=None):
        self.allowance, self.floor, self.url, self.ledger = allowance, floor, url, ledger
        self.spent = 0.0
        self.calls = 0
        self.lock = threading.Lock()
        self.stopped = None
        self.check_balance()

    def balance(self):
        req = urllib.request.Request(self.url + "/user/balance", headers={"Authorization": "Bearer " + os.environ["DEEPSEEK_API_KEY"]})
        with urllib.request.urlopen(req, timeout=60) as r:
            v = json.load(r)
        return float(next(b for b in v["balance_infos"] if b["currency"] == "USD")["total_balance"])

    def check_balance(self):
        b = self.balance()
        if b < self.floor:
            self.stopped = f"balance {b:.2f} is below the floor {self.floor:.2f}"
            raise SpendLimit(self.stopped)
        return b

    def begin(self):
        with self.lock:
            if self.stopped:
                raise SpendLimit(self.stopped)
            if self.spent + RESERVE > self.allowance:
                self.stopped = f"allowance {self.allowance:.2f} reached (tallied {self.spent:.4f})"
                raise SpendLimit(self.stopped)
            self.spent += RESERVE
            self.calls += 1
            due = self.calls % 25 == 0
        if due:
            self.check_balance()

    def settle(self, usage):
        cost = usage.get("prompt_tokens", 0) * PRICE_IN + usage.get("completion_tokens", 0) * PRICE_OUT
        with self.lock:
            self.spent += cost - RESERVE
            if self.ledger:
                with open(self.ledger, "a") as f:
                    f.write(json.dumps({"calls": self.calls, "tallied_usd": round(self.spent, 6)}) + "\n")

    def report(self):
        return {"calls": self.calls, "tallied_usd_ceiling": round(self.spent, 4), "allowance": self.allowance, "floor": self.floor, "stopped": self.stopped}
