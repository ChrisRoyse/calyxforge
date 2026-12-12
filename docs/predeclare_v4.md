# ME-JEPA-Code.v4: predeclaration

Written 2026-12-12, before any v4 cohort, split, reading or label exists. The v4 oracle record is being
written (no split assigned, no label read by any sense). Plan: #10. Rulings: D22, D23, D24 in #3.
Every number below that comes from earlier data is from **v3 design splits only** (Design-Train fit,
Design-Select scored), by my own scripts; nobody independent has checked them.

## 1. What v4 is for

PRD G2: a code predictor that is **unlocked and verified**. Under D22 that means the partial-sufficiency
tier on the decision anchor Y_bin (pass / does not pass):

* **Unlocked**: on Eval-Certify, a serve/refuse threshold is certified by Learn-then-Test to have risk
  ≤ 0.05 among served queries, with served coverage ≥ 0.40, for a grounded panel of ≥ 5 admitted senses.
* **Verified**: on Sealed-Final, opened once, the same predictor and threshold serve ≥ 0.40 of queries and
  the cluster-bootstrap upper bound (α = 0.001, functions resampled) on risk among served is ≤ 0.05.

Both must hold for Arm 3a. The strict gate (all queries, Y_diag, certified bits ≥ H(Y)) is computed and
reported for every arm and is expected to refuse. v3's refusal stands unchanged.

## 2. The cohort

* Image `autosense-code-oracle:v4` from `code/Dockerfile.v4`; 101 packages resolved by
  `scripts/resolve_packages.py`, none in the v2, rehearsal or v3 corpus; 52 passed the base audit.
* Test files that cannot be collected on the untouched code (a missing test-only dependency) are left out of
  every run, named per package in the oracle record (`collect_probe.jsonl`). No test is edited.
* `build_cohort.py --max-per-function 8`: at most 8 rows per function, the first by id. The calibration
  statistic is scaled by that bound, fixed here, before any label is read.
* Label classes are built as in v3 (failure archetype × failing-test count, min share 0.015).

### 2.1 The seal seed is not mine to choose (judge J2)

1. This document is committed and pushed. Its commit SHA is posted in a comment on #3.
2. Let T be that comment's `created_at`, set by GitHub. Let R be the first round of the drand **default**
   chain (`8990e7a9…b2ce`, period 30 s, genesis 1595431050) whose round time is ≥ T + 600 s:
   `R = ceil((T + 600 − 1595431050) / 30) + 1`.
3. `SEAL_SEED = "mejepa-code.v4|drand-default|<R>|<randomness of round R>"`, read from two relays
   (api.drand.sh and drand.cloudflare.com), which must agree. R, the randomness and both responses go into #3
   before the seal is taken. Anyone can refetch round R.

## 3. Arms

| arm | what | shots |
|---|---|---|
| 1 | local Qwen2.5-Coder-14B (sha c1e65973…) answers directly from the patch; `--parallel 2` (the v3 OOM fix) | 0 |
| 2 | the 9 form-only baseline sensors, frozen, unadmitted | 0 |
| 3a | deterministic senses (static, exec, trace, replay, entry replay, **reveal, reveal_x_entry, fork_replay**), then Track A encoders and the **cross-fitted gradient-boosted readers** | ≤ 18, then ≤ 10 |
| 3b | three generations of the local 14B proposer | ≤ 4 per generation, ≤ 12 in all |
| D22 | the selective tier, calibrated for Arm 3a only | exactly 10 |

Shot order: Arm 3a deterministic (≤ 18) → Track A (≤ 10) → Arm 3b (≤ 12) → D22 calibration (10). Total ≤ 50.
v3's no-replay ablation is not repeated (it would spend shots on a question v3 answered).

## 4. The D22 calibration, exactly

* Predictor: the panel's linear stack (the assay's own reader) on Y_bin, fitted on Design-Train + Design-Select.
  The same fitted predictor is applied to Sealed-Final (it is not refitted on Eval-Certify), so the certificate
  covers the predictor that serves.
* Threshold grid, from design splits only: the predictor fitted on Design-Train scores Design-Select; the
  confidences reaching coverages 0.20, 0.25, …, 0.95 are the candidate thresholds. The sequence starts at the
  coverage with the most expected evidence `coverage × (0.05 − design risk)` and loosens from there.
* Test: for each threshold in order, H0 "row-weighted risk among served ≥ 0.05". Statistic per function:
  `(wrong_served − 0.05·served + 0.05·8) / (1.05·8)` in [0, 1]; aGRAPA betting test (Waudby-Smith & Ramdas 2023)
  over functions in a seeded order (seed 0xD22); p = 1 / max capital. Level α = 0.01 = 10 shots × 0.001.
  Fixed-sequence: the certified threshold is the last rejected before the first that is not.
* Changes made to this procedure on v3 design data, all before v4 data, each in a commit:
  the sequence start (v3 design data showed low-coverage thresholds carry too little evidence to start a
  fixed sequence), α via 10 shots, aGRAPA bets instead of a fixed-variance bet, row counts scaled by 8 instead of
  per-function shares (row-weighted risk is what the sealed check scores).
* On v3 design data (Design-Select as a stand-in for Eval-Certify, so optimistic): Arm 3a certifies 0.50
  coverage, Arm 3b 0.40, Arm 3a plus the Y_bin reader 0.60.

## 4b. A control corrected before v4 data (Route 5, item 2)

v3 lost dataflow, exec_diff and fn_reach to CONTROL_FAILED. The failing control was almost always
`known_zero:sin3` (sometimes `known_zero:rotation45`) **on the identity anchor**, at 0.05–0.57 bits for about
thirty candidates, and never on the outcome anchor. That is not instability. The identity anchor reads an
instrument through row similarities; sin(3a) and the rotation are functions of the conditioning set, but
their similarities are not functions of its similarities, so this reader gains from them. Two tests in
`gate_fresh_world.rs` show it on planted data: sin(3a) adds 0.21 bits over a (99.9% interval 0.08–0.32); the
rotation adds 0.13 (0.06–0.20) over its two inputs. From v4 on, the identity anchor's known-zero set is copy,
negation, doubling, Gaussian noise and discrete noise; the outcome anchor keeps all seven. v3's verdicts are
not re-read. The other failing control, `planted:weak:conditional`, is unchanged: it fails when the panel
already explains the label, which is the gate admitting it cannot see a weak planted signal there.

## 5. Criteria and forecasts

Forecasts are my probabilities, to be Brier-scored after the seal (judge J6).

| # | statement about v4 | P |
|---|---|---|
| F1 | the D22 calibration unlocks the tier for Arm 3a (Eval-Certify coverage ≥ 0.40) | 0.75 |
| F2 | **unlocked and verified** (F1 and the sealed criterion of §1) | 0.62 |
| F3 | sealed served coverage ≥ 0.50 | 0.45 |
| F4 | sealed risk among served (point) ≤ 0.03 | 0.6 |
| F5 | Arm 3a admits ≥ 5 senses | 0.92 |
| F6 | `reader_ybin` or `reader_ydiag` is admitted | 0.75 |
| F7 | at least one of `reveal`, `reveal_x_entry` is admitted | REVEAL_P |
| F8 | `fork_replay` is admitted | 0.35 |
| F9 | the strict gate refuses every arm | 0.95 |
| F10 | Arm 3a's sealed Y_diag accuracy exceeds Arms 1 and 2 (point) | 0.92 |
| F11 | kernel-first (concatenated graph, as in v3) for Arm 3a below the baseline's | 0.25 |
| F12 | the Ward guard evaluates on Arm 3a's served answers (is built, not refused) | 0.55 |
| F13 | judge J4 agrees with every recomputed figure | 0.9 |
| F14 | judge J5 returns ACCEPT on this predeclaration | 0.25 |

Measured on v3 design data and reported here so the forecasts can be read against it: the rank-fused kernel
graph made kernel-first worse for every panel (baseline 0.668 → 0.815, Arm 3a 0.734 → 0.898), so Route 5's
kernel hypothesis is falsified there; the concatenated graph stays the measure, rank-fused is reported beside it.

## 6. Judges (D24) and who wrote them

| judge | written by | its no would mean |
|---|---|---|
| J1 upstream test suites, run in the image | package authors | every label |
| J2 drand round R | League of Entropy | I chose the sealed functions |
| J3 GitHub Actions: tests, planted faults in the tier, known answers for reveal and fork replay | GitHub runs it; I wrote the tests | it only passes on my machine |
| J4 `scripts/judge_numbers.py`, from the per-row files: counts, coverage, served risk and the "verified" verdict recomputed with numpy; the cluster bootstrap re-implemented in numpy; Clopper-Pearson from scipy; and a **second, different** betting test, confseq's own `betting_mart` with its adaptive-Kelly bets, which must also reject at the certified threshold (it does not recompute the pipeline's aGRAPA p-value; it is an independent test of the same hypothesis) | method authors' code (scipy, confseq); the script by me | the pipeline's arithmetic is wrong, or its test rejects where another valid test would not |
| J5 `scripts/judge_review.py`: Qwen4-35B, a model I did not train, with a fixed adversarial brief, on this document and on the final report, verbatim | Alibaba | leakage, moved goalposts, unsupported claims |
| J6 these forecasts, Brier-scored | the calendar | my story after the fact |

Not confirmed by anyone: a human other than me re-running `reproduce.sh`.

## 7. What v4 does not claim

* Nothing about Y_diag beyond the strict gate's refusal and the reported second tier.
* Nothing about real-world patches: the rows are mutants of 52 packages' functions.
* The tier's guarantee is for functions drawn like these; a function with more than 8 rows is refused.
