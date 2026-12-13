"""The v5 rule that names the calibrated arm (predeclaration v5 section 3), from design-split probes only.

Each arm with at least 5 admitted senses has a probe (`code_run.sh selprobe`): the D22 procedure under the v5 serving
rule, fitted on Design-Train and tested on Design-Select. The arm whose probe certifies, with the smaller p-value at its
serving threshold, is calibrated. If only one certifies, that one. If neither, the arm with more admitted senses. Ties
go to arm3c. Prints the arm name; nothing here reads Eval-Certify.
  python choose_arm_v5.py <run_dir>
"""
import json
import os
import sys

run = sys.argv[1]
arms = {"arm3a": "panel/arm3a.json", "arm3c": "panel_c/arm3c.json"}
cand = []
for a, p in arms.items():
    path = os.path.join(run, p)
    if not os.path.exists(path):
        continue
    n = len(json.load(open(path))["panel"])
    if n < 5:
        continue
    probe = json.load(open(os.path.join(run, f"selprobe_{a}.json")))
    cert = probe["calibration_on_design_select"].get("certified")
    cand.append({"arm": a, "senses": n, "certified": cert is not None, "p": cert["p_value"] if cert else 1.0,
                 "coverage": cert["coverage"] if cert else 0.0})
if not cand:
    sys.exit("no arm has 5 admitted senses: nothing to calibrate")
# Certified first; then smaller p; then more senses; then arm3c.
cand.sort(key=lambda c: (not c["certified"], c["p"] if c["certified"] else 0.0, -c["senses"], c["arm"] != "arm3c"))
json.dump({"rule": "predeclaration v5 section 3", "candidates": cand, "chosen": cand[0]["arm"]}, open(os.path.join(run, "arm_choice.json"), "w"), indent=1)
print(cand[0]["arm"])
