# ME-JEPA-Code.v4: final report

Sealed 2026-12-13 14:33Z; verdict written 15:16Z. Predeclaration: `docs/predeclare_v4.md`, frozen at 8aed5be.
Departures D25, D26 and D27 on #3. Every figure is from the build host's run files, by my scripts, unless a
judge is named. Nobody outside has rerun any of it.

## 1. The answer

**v4 did not reach its goal.** The goal was a code predictor that is **unlocked and verified** (predeclaration
§1).

**No confirmatory claim is made.** The predeclared criterion was for Arm 3a, and Arm 3a was never calibrated. The
procedure as frozen stopped at shot 14 with no unlock. Everything after that is post-hoc, including the unlock
below. The sealed figures are a clean test of one arm, but that arm was chosen after seeing Eval-Certify results
for other arms. Read them as a lead for a predeclared v5, not as evidence for v4's goal.

- **Unlocked: yes, but on a different arm than predeclared.** The partial tier was unlocked on Eval-Certify for
  arm3c. arm3c is an arm added after Eval-Certify results had been seen (D27).
- **Sealed criterion: not met.** On Sealed-Final the same predictor and threshold served 57.9% of queries. Risk
  among served was 0.031, with a function-resampled 99.9% upper bound of 0.0490, under 0.05.
  - The required finite-sample betting test did not reject: p = 0.0043 against α = 0.001.
  - The package-resampled bound is 0.0530, above 0.05 (J4).
  - So the predeclared verdict is **not verified**.
- **The strict gate refused every arm, as forecast.** Its test is all queries, Y_diag, certified bits ≥ H(Y).

| sealed, 3,714 rows | arm3a (rulers + reader, 13) | arm3c (learned HSIC encoders, 8) | arm2 (form only, 9) | Arm 1 (local 14B, direct) |
|---|---|---|---|---|
| Y_diag accuracy (99.9% interval) | 0.648 (0.613–0.684) | 0.620 (0.584–0.656) | 0.287 (0.255–0.320) | 0.125 (0.106–0.143) |
| ECE | 0.026 | 0.017 | 0.021 | 0.751 |
| certified bits / H(Y) = 3.295 | 1.572 | 1.436 | 0.156 | — |
| strict gate | refused (deficit 1.72 bits) | refused (deficit 1.86 bits) | refused (0 senses) | no gate |

**arm3c's partial tier on Sealed-Final** (threshold 0.9266, certified on Eval-Certify at coverage 0.561, p = 0.0054):

| | value | criterion | met |
|---|---|---|---|
| served coverage | 0.579 (2,150 of 3,714) | ≥ 0.40 | yes |
| risk among served, cluster bootstrap over functions, 99.9% upper | 0.0490 (point 0.0307) | ≤ 0.05 | yes, by 0.001; see note |
| finite-sample betting test, α = 0.001 | p = 0.0043, does not reject | must reject | **no** |
| same, packages resampled (J4, 48 packages served) | upper 0.0530 | reported; the headline must say if > 0.05 | **it is** |
| one row per function | 7 wrong of 312, Clopper-Pearson upper 0.062 | reported | — |

Note on the bootstrap row: the percentile bootstrap that far in the tail has no finite-sample guarantee (the
predeclaration says so), so a margin of 0.001 carries little weight. The betting test is the criterion that
decides, and it fails.

**The served region is easy.** A predictor that always gives the majority class there is right 93.3% of the time.
arm3c is right 96.9% of the time (95.1–98.4%: the same cluster bootstrap over the 504 served functions, 20,000
resamples, 99.9%), and the served region carries 0.086 certified bits of its 0.356 bits
of entropy. What the tier mostly does is find the queries whose answer is the common one.

**The Ward guard served nothing.** Its load-bearing slots were hsic_replay and hsic_reveal. Under AllRequired it
served 0 of the 2,150 tier-served answers: 2,031 were refused as claims no slot can separate, and 119 by the guard.
k-of-m, reported beside it (D27): k = 1 of 2 would serve 32, 26 of them right, at a false-accept rate of 0.102.
That is above 0.03, the guard's per-slot false-accept target. The target is a Calyx Ward constant
(`autosense_ward::TARGET_FAR`), fixed before v3 and not set in the predeclaration. Rates are over the sealed
rows: every wrong label of every row, and the true label of every row.

## 2. What happened, in order

1. **Trace stage (D25).** Fixing the tracer and the replays took eight commits after the freeze, all for
   determinism. tqdm is read as untraced.
2. **arm3a as predeclared** (shots 1–14). Weakest-first seated `doctest` (zero on 97% of rows). Every later
   redundancy interval against it was [0, 1], and the frozen rule refused all 13 other candidates. 0 certified
   bits. **The procedure as frozen ends here, with no unlock.**
3. **D26** (owner's choice). An unresolved redundancy check no longer refuses a candidate with a certified
   conditional gain. Re-assay, shots 15–27: 11 of 13 admitted, 1.294 bits.
   - Two of those, `site_reach` and `reveal`, sit near ρ_max against `entry_kind` (point 0.57, upper 0.67–0.68).
     The frozen rule would have refused them even with the `doctest` problem fixed.
4. **Track A** (shot 28). Only `reader_ydiag` passed the design screen and was admitted: arm3a reaches 13 senses
   and 1.494 bits.
5. **D27** (owner's choice, after an outside briefing that could not be checked). Arm 3b was dropped before it
   spent a shot.
   - Arm 3c: one encoder per view, each trained with a 1.5 × HSIC penalty against the earlier ones, assayed into
     a fresh panel with no ruler seated.
   - Shots 29–36: **8 of 8 learned encoders admitted.** Every redundancy check came back DISTINCT, so no
     admission relies on D26. 1.387 bits on Eval-Certify.
   - A rule fixed before that assay named arm3c for the calibration.
6. **Calibration** (shots 37–46). Unlocked, coverage 0.561. J4 recomputed every p-value. confseq's
   adaptive-Kelly test also rejects at the certified threshold: **confirmed** (§1 of the predeclaration).
7. **Rehearsal on Eval-Certify**, posted before the seal. It already showed the finite-sample test failing to
   reject there (p = 0.0026). The seal was opened anyway, as planned, with the rehearsal's binary.
8. **Seal.** Verdict above. 46 of 50 shots spent, 4 unused.

## 3. What the departures cost

- Every admission after shot 14 and the calibration came after Eval-Certify results had been seen. They are not
  confirmatory.
- The sealed split was not touched until step 8, so the sealed figures are a clean test of **the arm that was
  calibrated**. But that arm was chosen after seeing Eval-Certify results for other arms.
- Four arms were scored on the seal (arm3a, arm3c, arm2, Arm 1). Only arm3c has a calibrated tier, so there was
  one tier result and none to choose between.

## 4. Kernel

Kernel fraction at the recall gate, concatenated graph (rank-fused in brackets):

| panel | kernel fraction |
|---|---|
| baseline | 0.905 (0.906) |
| arm3a | 0.954 (0.955) |
| arm3c | 0.910 (0.913) |

Senses made the kernel **larger**. The hypothesis that admitted senses compress the corpus to a smaller
generating set is not borne out here.

## 5. Forecasts (J6), Brier-scored

Scored two ways:

- **"As written":** a forecast naming Arm 3a is false if Arm 3a did not do it, and D26 admissions do not count.
- **"After departures":** arm3c stands in for Arm 3a's tier, and D26 admissions count.

| # | statement | P | as written | after departures |
|---|---|---|---|---|
| F1 | tier unlocks for Arm 3a | 0.8 | 0 | 1 (arm3c) |
| F2 | unlocked and verified | 0.5 | 0 | 0 |
| F3 | sealed served coverage ≥ 0.50 | 0.45 | 1 | 1 |
| F4 | sealed risk among served (point) ≤ 0.03 | 0.6 | 0 (0.0307) | 0 |
| F5 | Arm 3a admits ≥ 5 senses | 0.92 | 0 (1) | 1 (13) |
| F6 | a reader is admitted | 0.75 | 0 | 1 |
| F7 | reveal or reveal_x_entry admitted | 0.35 | 0 | 1 (borderline) |
| F8 | fork_replay admitted | 0.35 | 0 | 1 |
| F9 | strict gate refuses every arm | 0.95 | 1 | 1 |
| F10 | Arm 3a's sealed Y_diag accuracy beats Arms 1 and 2 | 0.92 | 1 | 1 |
| F11 | Arm 3a's kernel below the baseline's | 0.25 | 0 | 0 |
| F12 | Ward is built and evaluates on Arm 3a's served answers | 0.55 | 0 | 1 (arm3c; serves 0) |
| F13 | J4 agrees with every recomputed figure | 0.9 | 1 | 1 |
| F14 | J5 accepts the predeclaration | 0.25 | 0 | 0 |
| F15 | confseq confirms at Arm 3a's certified threshold | 0.6 | 0 | 1 (arm3c) |

Brier: **0.268 as written**, worse than forecasting 0.5 for everything (0.25); **0.158 after departures**.

## 6. Judges

| judge | what it said |
|---|---|
| J1, upstream suites | every label |
| J2, drand round 6721697 | the split; I did not choose the sealed functions |
| J3, fresh clone on the build host | at ecc3b09: all tests pass, 13 of 13 planted faults in the tier killed, known answers for fork replay and reveal match in the image. My machine, not GitHub Actions. |
| J4, `judge_numbers.py` | calibration 30 of 30 checks agree; sealed 36 of 36 agree; confseq confirms; package bootstrap upper 0.0530 |
| J5, Qwen4-35B (Alibaba's model; **the adversarial brief is mine**, so it is not an independent judge of what to look for) | REVISE (§8) |
| J6, the calendar | §5 |

No human other than the owner has rerun anything.

## 7. What v4 shows, stated narrowly

- **A learned-only arm can work under the contract.** On real code, an arm of 8 learned encoders, trained with an
  independence penalty and assayed with no ruler seated ahead of them, passed every redundancy check and every
  control. It certified about as many bits as 13 hand-written instruments: 1.44 against 1.57 on the seal.
  - This is one run, one β, one order. The arm was added after seeing Eval-Certify results.
- **A served-region risk under 0.05 is within reach on these 52 packages.** It is not proven to the finite-sample
  standard the predeclaration set, and not across packages.
- **The Ward guard as built cannot serve on this panel**, under AllRequired or k-of-m.
- **The kernel did not shrink.**

## 8. J5's review of this report, and what was changed

J5 (Qwen4-35B, my brief) read the first version of this report with the predeclaration and returned **REVISE**.
Verbatim: `var/review/final/review_20261213T153019Z.json` on the build host, posted on #3.

| J5 finding | severity | done |
|---|---|---|
| D27 moved the unlock to an arm added after Eval-Certify results; the criterion named Arm 3a | high | Accepted. §1 now states that no confirmatory claim is made. It cannot be fixed by re-running: the seal is spent. |
| D26 changed the admission rule after Eval-Certify results | high | Accepted, same answer. As frozen, the procedure ends at shot 14 with no unlock. |
| `reveal` approaches the label's mechanism and was never audited row by row | medium | Audited after the report, on design rows only (§9). No sign it decides the label. |
| the 0.03 Ward target is unsourced | medium | Sourced in §1. |
| a 0.001 bootstrap margin in the far tail means little | medium | Accepted; note added in §1. The betting test decides, and it failed. |
| J5 is listed without saying its brief is mine | medium | Stated in §6. |
| the accuracy interval's construction is not stated | low | Stated in §1. |
| "two arms were scored" is wrong | low | Corrected: four. |
| the betting test's argument does not say what happens if m_t > 1 | low | The code (`selective.rs`) returns p = 0, because the rest of the population would have to average above the largest possible value, so H0 is false. It places no bet when m_t ≤ 0. Since u ≤ 1/(1 + r) < 1, the bound on λ_t is always defined. |

The revised report was not sent back to J5.

## 9. The `reveal` audit (added 2026-12-13, after the report)

`scripts/audit_reveal.py`, fitted on Design-Train (7,248 rows) and scored on Design-Select (3,716 rows). No Eval-Certify
or sealed row was read, and no shot was spent. Output on the build host: `var/v5/audit/reveal_audit.json`. Y_diag
entropy on Design-Select is 3.31 bits. Bits below are bits carried on Design-Select; linear reader first, boosted
reader second.

| reading | Y_diag bits | Y_diag accuracy |
|---|---|---|
| `reveal` alone | 0.43 / 0.57 | 0.34 / 0.38 |
| `reveal` alone, labels shuffled within package (20 times, linear) | mean 0.14, max 0.15 | — |
| `entry_kind` alone | 0.84 / 0.95 | 0.46 / 0.48 |
| `reveal` + `entry_kind` | 0.98 / 1.17 | 0.48 / 0.53 |
| the arm3a rulers without `reveal` and `reveal_x_entry` | 1.28 / 1.62 | 0.59 / 0.65 |
| the same, with them | 1.21 / 1.63 | 0.59 / 0.65 |
| `hsic_reveal` alone | 0.62 / 0.57 | 0.38 / 0.40 |
| arm3c without `hsic_reveal` → with it | 1.35 → 1.37 / 1.43 → 1.47 | 0.58 → 0.59 / 0.61 → 0.61 |

- **`reveal` does not decide the label.** Alone it carries about a sixth of Y_diag's entropy. About 0.14 bits of
  that is package identity: the shuffled-label null keeps that much.
- **Next to the other rulers it adds almost nothing**: −0.07 to +0.02 bits. In arm3c, `hsic_reveal` adds 0.03 to
  0.04 bits.
- **Patterns:** 10 distinct `reveal` patterns occur at least 20 times on Design-Train. One of them is 95% or more
  pure on Design-Select, and it covers 3 of 3,716 rows.
- **Limits:**
  - These are design rows only.
  - Two reader families were tried, so a cleverer reader could find more.
  - This was not predeclared, so it answers J5's question rather than certifying anything.
