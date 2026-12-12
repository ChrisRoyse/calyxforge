"""Judge J5: an independent model (not the builder's, from another lab) reviews a document adversarially.

It sends one document to a local OpenAI-compatible server with a fixed reviewer brief and asks for
specific failures: leakage of labels into senses, a goalpost moved after the data, a claim the
evidence in the document does not support, a judge that could not have said no. The request and the
reply are written verbatim beside each other; nothing is summarised or filtered.

  python judge_review.py --doc <file> [--doc <file> ...] --out <dir> [--url http://127.0.0.1:9931]
"""
import argparse
import hashlib
import json
import os
import time
import urllib.request

BRIEF = """You are an adversarial reviewer for a machine-learning evaluation. You did not build it and you owe its builder nothing.
Read the documents and look for these failures, quoting the exact passage for each one you find:
1. LEAKAGE: any way the evaluation labels, the tests' expected values, or the sealed split could reach the predictor or its senses.
2. GOALPOST: a criterion, threshold, level or population that was chosen or changed after the relevant data could have been seen.
3. UNSUPPORTED: a claim the numbers given do not support, or a number given without the population or interval it holds for.
4. TOOTHLESS JUDGE: a check that could not have failed, or that the builder wrote and is presented as independent.
5. STATISTICS: an invalid test, a wrong multiplicity correction, dependence between rows ignored, or a bound used outside its assumptions.
Then give a verdict: ACCEPT (no failure of types 1-2 and nothing serious elsewhere), REVISE (fixable problems), or REJECT.
Reply with JSON only: {"findings": [{"type": "...", "quote": "...", "why": "...", "severity": "high|medium|low"}], "verdict": "ACCEPT|REVISE|REJECT", "summary": "..."}"""


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--doc", action="append", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--url", default="http://127.0.0.1:9931")
    ap.add_argument("--max-tokens", type=int, default=29000)
    # Greedy decoding (temperature 0) sent the reasoning model into a loop that spent 24,000 tokens
    # deliberating and never answered; these are Qwen's own recommended settings for thinking mode.
    ap.add_argument("--temperature", type=float, default=0.6)
    ap.add_argument("--presence-penalty", type=float, default=1.0)
    ap.add_argument("--carry-chars", type=int, default=40000)
    a = ap.parse_args()
    docs = []
    for d in a.doc:
        text = open(d, encoding="utf-8").read()
        docs.append({"path": d, "sha256": hashlib.sha256(text.encode()).hexdigest(), "text": text})
    user = "\n\n".join(f"=== DOCUMENT {i + 1}: {d['path']} (sha256 {d['sha256']}) ===\n{d['text']}" for i, d in enumerate(docs))
    req = {"messages": [{"role": "system", "content": BRIEF}, {"role": "user", "content": user}], "temperature": a.temperature, "top_p": 0.95, "top_k": 20,
           "presence_penalty": a.presence_penalty, "seed": 20261212, "max_tokens": a.max_tokens}
    t0 = time.time()
    body = json.dumps(req).encode()
    r = urllib.request.urlopen(urllib.request.Request(a.url + "/v1/chat/completions", data=body, headers={"Content-Type": "application/json"}), timeout=3600).read()
    resp = json.loads(r)
    # A reasoning model can spend its whole budget deliberating (it did, twice, on the predeclaration). Then its
    # own reasoning, cut to what fits, is handed back as its draft and it is asked for the JSON with thinking off.
    # Both requests and both replies are written verbatim.
    first = None
    msg = resp["choices"][0]["message"]
    if not (msg.get("content") or "").strip() and msg.get("reasoning_content"):
        first = {"request": req, "response": resp}
        notes = msg["reasoning_content"][-a.carry_chars:]
        req = {"messages": req["messages"] + [
            {"role": "assistant", "content": "My review notes so far (the end of them): " + notes},
            {"role": "user", "content": "Your reasoning budget is spent. From your notes, reply now with the JSON object only, as the brief asks."}],
            "temperature": a.temperature, "top_p": 0.95, "top_k": 20, "presence_penalty": a.presence_penalty, "seed": 20261212,
            "max_tokens": 6000, "chat_template_kwargs": {"enable_thinking": False}}
        resp = json.loads(urllib.request.urlopen(urllib.request.Request(a.url + "/v1/chat/completions", data=json.dumps(req).encode(), headers={"Content-Type": "application/json"}), timeout=3600).read())
    models = json.loads(urllib.request.urlopen(a.url + "/v1/models", timeout=30).read())
    os.makedirs(a.out, exist_ok=True)
    stamp = time.strftime("%Y%m%dT%H%M%SZ", time.gmtime())
    rec = {"judge": "J5 independent model review", "model": models.get("models", models.get("data", [{}]))[0].get("model") if isinstance(models, dict) else None, "url": a.url, "utc": stamp,
           "seconds": round(time.time() - t0, 1), "documents": [{k: d[k] for k in ("path", "sha256")} for d in docs], "request": req, "response": resp, "first_pass": first}
    path = os.path.join(a.out, f"review_{stamp}.json")
    json.dump(rec, open(path, "w"), indent=1)
    content = resp["choices"][0]["message"]["content"]
    print(json.dumps({"written": path, "reply": content[:4000]}))


if __name__ == "__main__":
    main()
