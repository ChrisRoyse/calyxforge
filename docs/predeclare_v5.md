# ME-JEPA-Code.v5: predeclaration

Written 2026-12-13; frozen after J5's second review (§6.2). No v5 cohort, split, reading or label exists yet. The v5 oracle record is being written
(image built, base audit done, mutant runs under way); no split has been assigned and no sense has read a label. The owner asked for the
design with the highest probability of success and left the choices to me; every choice and its reason is below.

Two design studies read **v4's spent rows**: v4's sealed split, opened once on 2026-12-13, and its Eval-Certify rows.
- They inform v5, which shares no package with v4.
- They are looks at outcomes, so their numbers are reported here (§7), and so are the rules they changed.

## 1. What v5 is for

The goal is unchanged from v4 (PRD G2, ruling D22): a code predictor that is **unlocked and verified** on the
decision anchor Y_bin (pass / does not pass). **No criterion is relaxed.**

* **Unlocked.** On Eval-Certify, a serve/refuse threshold is certified by Learn-then-Test to have risk ≤ 0.05 among
  served queries. Its served coverage must be ≥ 0.40, and the panel must be grounded, with ≥ 5 admitted senses.
* **Verified.** On Sealed-Final, opened once, the same predictor and threshold must:
  - serve ≥ 0.40 of queries;
  - have a cluster-bootstrap upper bound (α = 0.001, functions resampled, pinned as in v4 §1) on risk among served
    of ≤ 0.05;
  - and have the without-replacement aGRAPA betting test reject "risk among served ≥ 0.05" at α = 0.001.

  The test runs over the population P of unseen functions, in the seal-seeded reading order, as in v4.
* **Reported beside, never the criterion:**
  - the package-resampled bootstrap (the headline says so if its upper bound exceeds 0.05);
  - one row per function with its Clopper-Pearson bound;
  - the sealed betting test run as independent draws over the Sealed-Final functions (no finite population). The
    senses were admitted on Eval-Certify, which is part of P, so the without-replacement argument's "P and every
    u_g are fixed once the predictor is fixed" leans on that admission not tilting the split. This figure does not
    lean on it, but it assumes functions are independent;
  - the majority-class accuracy in the served region.
* **Confirmed by J4.** confseq's adaptive-Kelly test must also reject at α = 0.01 at the serving threshold, as in v4.

The criterion holds for **the arm the rule in §3 names**, whichever it is. That rule is fixed here, before any v5
data, so the v4 problem (an unlock on an arm added after Eval-Certify results were seen) cannot recur. The strict gate
is computed and reported for every arm and is expected to refuse.

## 2. The cohort

* **Image.** `autosense-code-oracle:v5`, from `code/Dockerfile.v5`. It is v4's environment, with the same base image
  digest and pins, and a new corpus.
* **Packages.** 122 packages, resolved by `scripts/resolve_packages.py` from `code/candidates_v5.txt` and
  `code/candidates_v5b.txt`. None was in the v2, rehearsal, v3 or v4 corpus. 58 passed the base audit (`var/logs/v5_oracle_base.log`): a repeatable suite with ≥ 20 passing tests, under 40 s, and ≤ 5% failing on untouched code, as in v4.
* **Cohort build.** Uncollectable test files are left out, as in v4. `build_cohort.py --max-per-function 8` and the
  label classes are also as in v4.
* **Split by function, as in v4.** The certificate is about P, the unseen functions of these packages, not about new
  packages.
  - A split by package would make a stronger claim, but it is a harder test.
  - The owner asked for the highest probability of success, so the scope stays as in v4, and is stated in §8.
  - More packages (58 against v4's 52) make the claim cover more code and give more unseen functions. On v4, the
    sealed test rejected at tighter certified thresholds but not at the one v4 served (§7). No power figure for v5
    is computed or claimed.

### 2.1 The seal seed (judge J2)

As in v4 §2.1, with the dataset name changed:
1. This document is frozen, committed and pushed, and its SHA is posted on #3.
2. T is that comment's `created_at`. R is the first drand default-chain round with round time ≥ T + 600 s:
   `R = ceil((T + 600 − 1595431050) / 30) + 1`.
3. `SEAL_SEED = "mejepa-code.v5|drand-default|<R>|<randomness>"`. It is read from api.drand.sh and
   drand.cloudflare.com, which must agree, and both responses are posted on #3 before the seal is taken.

## 3. Arms, shots, and which arm is calibrated

| arm | what | Eval-Certify shots |
|---|---|---|
| 1 | local Qwen2.5-Coder-14B (sha c1e65973…), direct from the patch | 0 |
| 2 | the 9 form-only baseline sensors, frozen, unadmitted | 0 |
| 3a | deterministic senses as in v4 (static, exec, trace, replay, entry replay, reveal, reveal_x_entry, fork_replay), then Track A encoders and cross-fitted readers | ≤ 16, then ≤ 5 |
| 3c | one learned encoder per view, each with a 1.5 × HSIC penalty against the earlier ones, in v4's order (replay, trace, fork, reveal, static, exec, syntax, text), into a fresh panel with no ruler seated (`code/track_hsic.py`, unchanged) | ≤ 10 |
| D22 | the selective tier, calibrated for one arm | exactly 10 |

* **Admission rule.** D26 applies from the start, as code (`sleep::decide`, tests in `admission_d26.rs`):
  - REDUNDANT refuses.
  - UNRESOLVED, with a certified conditional gain, admits, and the report marks the admission "(D26)".
  - Everything else is as in v4.
* **Shots and α.** At most 41 of 50 shots are spent, in order: 3a, Track A, 3c, D22. α is 0.001 per admission look;
  the calibration spends 10 units at α = 0.01, as in v4 §4.
* **Arm 3b** (the local proposer) is not run. It cost the most GPU time in v4 and spent no shot.
* **Which arm is calibrated (`scripts/choose_arm_v5.py`).** This is decided on design splits only, after both arms
  are assayed and before any calibration.
  - Each arm with ≥ 5 admitted senses runs the D22 procedure with Design-Select standing in for Eval-Certify
    (`code_run.sh selprobe`, the v5 serving rule, independent-draw test).
  - The arm whose probe certifies, with the smaller p-value at its serving threshold, is calibrated.
  - If only one probe certifies, that arm is calibrated. If neither does, the arm with more admitted senses is. Ties
    go to arm3c.
  - The choice is written to `arm_choice.json` and posted on #3 before the calibration runs.

## 4. The D22 calibration: one change from v4

Everything in v4 §4 stands unchanged:
- the predictor, refitted on Design-Train + Design-Select;
- the grid from design splits;
- the sequence start;
- the without-replacement aGRAPA test over P in the seal-seeded order;
- α = 0.01 via 10 shots;
- fixed-sequence FWER control.

**The change is which certified threshold serves** (`ServeRule::Margin`, `SERVE_RULE=margin`).
- Every threshold the fixed sequence rejects before its first non-rejection is certified at α. That is the
  Bauer / Learn-then-Test fixed-sequence result: the family-wise error is controlled over all rejections. So
  choosing which certified threshold serves keeps the guarantee.
- v4 served the last one (the loosest). v5 serves, among certified thresholds with Eval-Certify coverage ≥ 0.45,
  the one with the smallest p-value; ties go to more coverage.
- If none reaches 0.45, the loosest certified threshold serves, as in v4. Unlocking still needs coverage ≥ 0.40.
- It is coded in `autosense::selective::serve_index`. It is tested on v4's own sequence: the loosest rule picks
  index 4, the margin rule index 2.

**Why.**
- The reason holds without v4's data. The betting statistic gains, per served row, in proportion to how far the
  served risk sits below 0.05. The loosest certified threshold is, by construction, the one whose served risk is
  nearest 0.05. It has the least margin per served row, so it is the one a fresh sample most easily pushes over.
- The 0.45 margin is meant to keep the sealed served share above 0.40. On v4 (one sample), sealed coverage at each
  certified threshold was 0.008 to 0.019 above its Eval-Certify coverage. No bound is claimed. If no certified
  threshold reaches 0.45, the fallback can serve between 0.40 and 0.45.
- The rule changes no criterion, level or population. It can only pick among thresholds the calibration has already
  certified, so the guarantee is unchanged whatever data informed it.
- v4's spent rows are the evidence that the effect is large enough to matter (§7). That is a look at outcomes, so
  it is disclosed there.

## 5. Forecasts (J6, Brier-scored after the seal)

v4's forecasts scored 0.268 as written, worse than 0.5 everywhere, mostly from overconfidence about arm 3a.

| # | statement about v5 | P |
|---|---|---|
| F1 | the calibrated arm unlocks (Eval-Certify coverage ≥ 0.40 at the serving threshold) | 0.75 |
| F2 | **unlocked and verified** (§1) | 0.45 |
| F3 | sealed served coverage ≥ 0.45 | 0.55 |
| F4 | sealed risk among served (point) ≤ 0.025 | 0.55 |
| F5 | arm 3c admits ≥ 5 senses | 0.8 |
| F6 | arm 3a admits ≥ 5 senses | 0.7 |
| F7 | the rule of §3 names arm3c | 0.45 |
| F8 | the package-resampled bootstrap upper bound is ≤ 0.05 | 0.5 |
| F9 | the strict gate refuses every arm | 0.95 |
| F10 | the calibrated arm's sealed Y_diag accuracy exceeds Arms 1 and 2 (point) | 0.9 |
| F11 | the kernel fraction for either learned or ruler panel is below the baseline's | 0.15 |
| F12 | the Ward guard (AllRequired) serves at least one sealed answer | 0.2 |
| F13 | J4 agrees with every recomputed figure | 0.9 |
| F14 | confseq confirms at the serving threshold | 0.65 |
| F15 | J5 returns ACCEPT on this predeclaration | 0.2 |

## 6. Judges (D24)

As in v4 §6:
- J1, the upstream suites;
- J2, drand;
- J4, `judge_numbers.py`, which recomputes every p-value and runs confseq's second test;
- J5, Qwen4-35B on this document and on the final report;
- J6, the forecasts.

J3 changes: it is a clean clone tested on the build host, not GitHub Actions (no paid services). It runs the full
workspace tests, the planted faults in the tier, and the known answers for reveal and fork replay. J4 is extended
to recompute the margin rule's choice from the calibration's sequence. J5's brief is mine.

### 6.1 What J5 raised on the first draft, and what changed

J5 read the first draft with v4's predeclaration and report. Verbatim: `var/review/predeclaration_v5/` on the build
host. Verdict: REVISE, with no high-severity finding.

| finding | severity | done |
|---|---|---|
| The margin rule and its 0.45 were chosen after seeing v4's sealed rows (goalpost) | medium | Kept, disclosed. §4 now gives the reason, which holds without v4's data. The rule changes no criterion, level or population, and is fixed before any v5 data. J5's alternative was to choose the rule on a held-out design split; v5's design splits do not exist yet, and choosing it on them would be a look at v5 itself. |
| Package-level correlation can make the function bootstrap optimistic | medium | Unchanged. The criterion that decides is the betting test, which does not assume independence (v4 §4). The package bootstrap is reported, and F8 forecasts it. |
| J5's brief is mine | low | Unchanged, disclosed (§6). |
| "v4's test was short of power" is stated without a power analysis | low | Reworded in §2 to what §7 shows; no power figure is claimed. |

### 6.2 J5 on the second draft

Verdict: REVISE, with two high-severity findings, both GOALPOST.

| finding | severity | done |
|---|---|---|
| The serving rule and 0.45 were chosen because they would have flipped v4's sealed verdict | high | Disagreed, and kept. No criterion, level, ceiling or population moved: they are v4's. v5's rows are untouched. A rule chosen from one experiment's results and fixed before the next one's data is how a successor is designed. A goalpost move is a change after seeing the same data. The guarantee does not depend on which certified threshold serves (§4). The finding stands on record; readers can weigh it. |
| The design is optimised for the probability of passing | high | Disagreed, same reason. Under fixed criteria, choosing a design for power is planning. What would be wrong is moving a criterion. |
| The 0.45 margin claim has no support | medium | Reworded with v4's figures and the fallback stated (§4). |
| "More functions can only help" | low | Removed. |
| J3, J4 and J5's briefs are all mine | medium | Unchanged, disclosed (§6). They cannot catch what I did not think to check. |
| The admission bootstraps assume independence, and the predictor's senses were admitted on Eval-Certify, which the calibration also reads | medium | Inherited from v4 and now stated. The admission looks are as in v4. A sealed figure that does not lean on the admission is added beside the criterion (§1). |
| The package bootstrap failed in v4 | medium | Reported beside, as in v4; F8 forecasts it. The betting test's argument needs the split to be uniform over functions, which the drand hash of the function name gives. |

v4's predeclaration was frozen after five REVISE verdicts. This one is frozen after two, with every finding on
record here.

## 7. The design studies on v4's spent rows

* **Power by threshold** (`scripts/study_power_v4.py`, `var/v5/power_v4.json` on the build host). This is arm3c's
  v4 calibration sequence, scored on its Eval-Certify rows and its sealed rows. The p-value is the pipeline's sealed
  test over P = 1,058 functions, recomputed; at v4's threshold it reproduces the pipeline's 0.00434.

| threshold | Eval-Certify coverage / risk / p | sealed coverage / risk / p |
|---|---|---|
| 0.9750 | 0.433 / 0.009 / 0.00016 | 0.441 / 0.014 / 0.00012 |
| 0.9615 | 0.484 / 0.015 / 0.00026 | 0.491 / 0.018 / 0.00014 |
| 0.9451 | 0.527 / 0.022 / 0.0013 | 0.535 / 0.025 / 0.00086 |
| 0.9266 (v4 served) | 0.561 / 0.027 / 0.0054 | 0.579 / 0.031 / 0.0043 |
| 0.8984 (first not rejected) | 0.608 / 0.033 / 0.106 | 0.628 / 0.041 / 0.54 |

  On v4, the margin rule would have served at 0.9615 and the sealed test would have rejected (p = 0.00014). This is
  the reason for §4's change. It is also exactly the kind of after-the-fact choice J5 warns about; here it is made
  before any v5 data and applied to new packages.
* **The reveal audit** (report_v4 §9). Alone, `reveal` carries 0.43 to 0.57 of 3.31 bits on Design-Select, and it
  adds −0.07 to +0.02 bits beside the other rulers. It stays in arm 3a; it is not treated as leakage.

## 8. What v5 does not claim

* Nothing about packages outside this corpus: the split is by function.
* Nothing about Y_diag beyond the strict gate's refusal.
* Nothing about real-world patches: the rows are mutants.
* The tier's guarantee is for functions drawn like these; a function with more than 8 rows is refused.
