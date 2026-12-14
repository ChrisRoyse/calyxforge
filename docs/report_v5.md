# ME-JEPA-Code.v5: final report

Sealed 2026-12-14 06:58Z. The predeclaration is `docs/predeclare_v5.md`, frozen at fc8de3d. The run used the code at
a243804, which differs from the freeze only in J3's planted faults. Every figure is from the build host's run
files, by my scripts, unless a judge is named. Nobody outside has rerun any of it.

## 1. The answer

**v5 reached its predeclared goal: unlocked and verified** (predeclaration §1).
- The run followed the procedure as frozen. There was no departure, no change of admission rule, and no change of
  arm, threshold, level or population after any v5 data was seen.
- The arm was named by the rule fixed in §3, on design splits, before the calibration.

**What it means is narrow.**
- The served region is mostly queries whose answer is the common class. A constant answer there would be right
  98.4% of the time; arm3a is right 99.0% of the time.
- So the tier certifies that, **where it chooses to answer, it is rarely wrong**. It does not show that the arm
  separates the classes well inside that region (below).
- The strict gate refused every arm, as forecast. Its test covers all queries, uses Y_diag, and needs certified
  bits ≥ H(Y).

**arm3a's partial tier on Sealed-Final**
- Threshold 0.9199, certified on Eval-Certify at coverage 0.486, p = 0.00011, α = 0.01.
- 3,403 sealed rows; 413 served functions; P = 1,017 unseen functions.

| | value | criterion | met |
|---|---|---|---|
| served coverage | 0.489 (1,664 of 3,403) | ≥ 0.40 | yes |
| risk among served: cluster bootstrap over functions, 99.9% upper | 0.0207 (point 0.0102, 17 wrong) | ≤ 0.05 | yes |
| finite-sample betting test (aGRAPA, without replacement over P, seal-seeded order), α = 0.001 | p = 0.000046 | must reject | **yes** |

**Reported beside the criterion (§1), not deciding it**

| | value |
|---|---|
| package-resampled bootstrap (J4, 54 packages served), upper | 0.0218, under 0.05 |
| one row per function: one row drawn from each of the 491 sealed functions, of which 239 rows fall in the served region | 0 wrong of 239 served; Clopper–Pearson upper 0.0285 |
| betting test as independent draws over the sealed functions (J4) | p = 0.00068, also under 0.001 |
| majority-class accuracy in the served region | **0.984** |
| arm3a's accuracy in the served region (cluster bootstrap, 99.9%) | 0.990 (0.979–0.997) |
| J4 recomputation and confseq's second test | 33 of 33 checks agree; confirms (J4's calling script is mine, §5) |

The independent-draw figure is the one that does not lean on how the senses were admitted. The senses were
admitted on Eval-Certify, which is part of P. The without-replacement test's argument assumes that admission did
not tilt the split (predeclaration §1, inherited from v4). The independent-draw test reads only sealed functions,
which no admission touched, but it assumes the functions are independent. Both reject at 0.001.

**The served region is easy, more so than in v4 (0.933).**
- Only 1.6% of served rows carry the minority class. The served region holds 0.116 bits of entropy, and the panel
  certifies 0.0 of them there.
- A constant answer on the same 1,664 rows would make about 26 errors (risk 0.016). That would also be under 0.05,
  but it is not a valid comparison: a constant predictor has no threshold to select these rows with.
- What arm3a contributes is **the selection**: finding about half the queries where the common answer holds, at a
  risk the betting test certifies. Inside that region it adds little, about 9 fewer errors than a constant answer.

**Full-coverage figures, sealed, 3,403 rows**

| | arm3a (rulers, 10) | arm3c (learned HSIC encoders, 8) | arm2 (form only, 9) | Arm 1 (local 14B, direct) |
|---|---|---|---|---|
| Y_diag accuracy (99.9% interval) | 0.626 (0.588–0.665) | 0.647 (0.610–0.684) | 0.301 (0.266–0.335) | 0.103 (0.086–0.120) |
| ECE | 0.047 | 0.022 | 0.042 | 0.772 |
| certified bits / H(Y) = 3.277 | 1.391 | 1.464 | 0.136 | — |
| strict gate | refused | refused | refused | no gate |

arm3c's point accuracy is higher than arm3a's at full coverage, but the intervals overlap, so no difference is
claimed. The rule picked arm3a on Design-Select, and no
tier was calibrated for arm3c, so there is no second tier to compare.

**The Ward guard served nothing.**
- arm3a: no slot is load-bearing for the binary label pairs, so every claim is refused ("no claim is coverable").
- arm3c's guard was built on design splits, but arm3c was not the calibrated arm.

## 2. What happened, in order

1. **Oracle.** 66,173 suite runs over 58 packages, exit 0. Corpus: 10,748 rows.
2. **Build**, with the seal seed (drand round 6725146, both relays agreeing, posted on #3).
3. **arm3a** (shots 1–13). 10 of 13 admitted: site_kind, fork_replay, dataflow, site_context, entry_kind,
   replay_kind, site_reach, exec_diff, reveal and test_set.
   - `reveal` was admitted under D26: its redundancy against entry_kind was unresolved, and its gain conditional
     on entry_kind was certified. D26 was part of the frozen rule from the start (§3).
   - `doctest` and `fn_reach` were refused as low-signal; `call_profile` failed its planted control.
4. **Track A** (shots 14–15). Both candidates failed their planted controls, and none was admitted.
5. **arm3c** (shots 16–23). 8 of 8 learned encoders were admitted, as in v4.
6. **Arm choice**, on Design-Select (posted on #3 before the calibration).
   - Both probes certified: arm3a at p = 0.00036, arm3c at p = 0.00084, both at coverage 0.500.
   - The rule picks the smaller p: **arm3a**.
7. **Calibration** (shots 24–33, α = 0.01).
   - The fixed sequence rejected its first two thresholds: 0.9199 (p 0.00011) and 0.8873 (p 0.0024).
   - Both have coverage ≥ 0.45, so the margin rule served 0.9199. The loosest rule (v4's) would have served 0.8873.
   - J4: 27 of 27 checks agree; confseq rejects the same two.
8. **Measure and rehearsal**, posted before the seal.
9. **Seal**, opened once. 33 of 50 shots were spent, under the predeclared 41.

**Did the margin rule decide the verdict? No, by a post-hoc look.**
- J5 asked this. I computed it after the verdict, on the spent sealed rows (`scripts/study_power_v4.py`,
  `var/v5/posthoc_thresholds.json` on the build host).
- It reproduces the pipeline's sealed p at 0.9199 exactly.
- It changes nothing in the verdict, which was made under the predeclared rule.

| threshold | sealed coverage | sealed risk (point) | sealed betting p |
|---|---|---|---|
| 0.9199 (margin rule, served) | 0.489 | 0.0102 | 0.000046 |
| 0.8873 (v4's loosest rule) | 0.527 | 0.0178 | 0.00018 |
| 0.8442 (first not certified) | 0.579 | 0.0320 | 0.0068 |

Under v4's rule, the betting test would also have rejected at 0.001. Its bootstrap bounds were not computed.

## 3. Kernel

Kernel fraction at the recall gate, concatenated graph (rank-fused in brackets):

| panel | kernel fraction |
|---|---|
| baseline | 0.899 (0.901) |
| arm3a | 0.956 (0.958) |
| arm3c | 0.916 (0.919) |

As in v4, senses made the kernel **larger**, not smaller.

## 4. Forecasts (J6), Brier-scored

| # | statement | P | outcome |
|---|---|---|---|
| F1 | the calibrated arm unlocks | 0.75 | 1 (coverage 0.486) |
| F2 | unlocked and verified | 0.45 | 1 |
| F3 | sealed served coverage ≥ 0.45 | 0.55 | 1 (0.489) |
| F4 | sealed risk among served (point) ≤ 0.025 | 0.55 | 1 (0.0102) |
| F5 | arm 3c admits ≥ 5 senses | 0.8 | 1 (8) |
| F6 | arm 3a admits ≥ 5 senses | 0.7 | 1 (10) |
| F7 | the rule of §3 names arm3c | 0.45 | 0 (arm3a) |
| F8 | the package-resampled upper bound is ≤ 0.05 | 0.5 | 1 (0.0218) |
| F9 | the strict gate refuses every arm | 0.95 | 1 |
| F10 | the calibrated arm's sealed Y_diag accuracy beats Arms 1 and 2 | 0.9 | 1 |
| F11 | either panel's kernel is below the baseline's | 0.15 | 0 |
| F12 | the Ward guard serves at least one sealed answer | 0.2 | 0 |
| F13 | J4 agrees with every recomputed figure | 0.9 | 1 |
| F14 | confseq confirms at the serving threshold | 0.65 | 1 |
| F15 | J5 accepts the predeclaration | 0.2 | 0 |

Brier: **0.107**, against 0.25 for forecasting 0.5 everywhere (v4: 0.268). Most of the loss is in F2, F3, F4 and
F8: the forecasts were underconfident about the seal.

## 5. Judges

| judge | what it said |
|---|---|
| J1, upstream suites | every label |
| J2, drand round 6725146 | the split; I did not choose the sealed functions |
| J3, fresh clone on the build host | at fc8de3d and a243804: all tests pass. Planted faults in the tier: 12 killed at fc8de3d, with one not applied because its target line had been replaced; 15 of 15 killed at a243804. And the known answers for fork replay and reveal match in the image. This ran on my machine, not GitHub Actions. |
| J4, `judge_numbers.py` (numpy, scipy and confseq do the arithmetic; **the calling script is mine**, so an error in how I understood the test could be shared by pipeline and judge; confseq's own betting test is the part I did not write) | calibration 27 of 27 agree; sealed 33 of 33 agree; confseq confirms; package bootstrap upper 0.0218 |
| J5, Qwen4-35B (Alibaba's model; **the adversarial brief is mine**) | on the predeclaration: REVISE twice, with two high GOALPOST findings I disagreed with on record (predeclaration §6.2). On this report: §8. |
| J6, the calendar | §4 |

No human other than the owner has rerun anything.

## 6. What v5 shows, stated narrowly

- **Under a procedure frozen before the data, the selective tier certifies a served region on real code.** The
  criterion was met with margin:
  - the betting test's p is 0.000046, against 0.001;
  - the function bootstrap upper is 0.021, the package bootstrap upper 0.022, against 0.05.
- **The certified region is the easy one.** The claim is "rarely wrong where it answers", not "discriminates well".
  Inside the served region, the panel certifies 0 bits.
- **The scope is that of §8 of the predeclaration.**
  - The certificate holds for unseen functions of these 58 packages (split by function), not for new packages.
  - It holds for mutants, not for real-world patches.
  - Functions with more than 8 rows are refused.
- **The predeclaration's GOALPOST objection stands on record.** J5 called the margin rule a goalpost informed by
  v4's sealed rows. The rule moved no criterion, and it was fixed before any v5 data. By a post-hoc look, it was not
  needed here: v4's rule would also have passed the betting test (§2).
- **The kernel did not shrink, and the Ward guard served nothing.** Both are as in v4.

## 7. Open questions, not claims

- **Is the tier worth more than finding the common answer?** Answering that needs a predeclared criterion on a
  harder served region: for example, served accuracy above the majority class by a certified margin, or a balanced
  risk.
- **A split by package** would test the claim on new code. It is a harder test, and it was not run.

## 8. J5's review of this report

J5 (Qwen4-35B, my brief) read the first version of this report with the predeclaration and returned **REVISE**.
Verbatim: `var/review/final_v5/review_20261214T071147Z.json` on the build host.

| J5 finding | severity | done |
|---|---|---|
| The margin rule was chosen after v4's sealed rows; the loosest rule's sealed result was never computed, so the verdict may be an artifact of the rule | high | Computed, post-hoc (§2). Under v4's rule the betting test also rejects (p = 0.00018). The GOALPOST objection to how the rule was chosen stays on record. |
| J4 is builder-written but presented as independent | medium | Stated in §5. confseq's test is the only part I did not write. |
| 239 one-row-per-function rows against 413 served functions, unexplained | medium | Explained in §1: one row drawn per sealed function (491), of which 239 are served. |
| §8 was empty | medium | This section. |
| Senses admitted on Eval-Certify weaken the Learn-then-Test guarantee for "unlocked" | medium | Inherited from v4 and disclosed in predeclaration §1. The sealed independent-draw test, which no admission touched, also rejects (§1). Not resolved for the Eval-Certify unlock. |
| What `reveal` reads is not documented here | low | It is defined in `code/trace_features.py` and audited on design rows in report_v4 §9. |
| "arm3c did slightly better" without a test | low | Reworded: intervals overlap, no difference claimed. |

The revised report was not sent back to J5.
