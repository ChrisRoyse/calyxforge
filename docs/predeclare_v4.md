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
  The bootstrap is pinned in code (`autosense_assay::boot::cluster_bootstrap` via `anchors::interval`):
  percentile, 20,000 resamples of the served functions with replacement, ChaCha8 seed 0x5EED_B007, statistic
  Σ wrong / Σ served over the resampled functions, upper bound = order statistic 19,979 (0-based) of the sorted
  20,000. J4 re-implements it in numpy with its own random stream and must agree within 0.005.
  Splits are by function, so all 52 packages appear in every split. The bootstrap resamples functions, the
  unit the split draws; it is an approximation, and with errors correlated within packages it may be
  optimistic. A bootstrap resampling packages (52 clusters) is reported beside it; if its upper bound exceeds
  0.05 the headline says so. Because the percentile bootstrap at α = 0.001 has no finite-sample guarantee
  that far in the tail, **"verified" also requires** the calibration's own without-replacement betting test,
  run on the sealed rows at α = 0.001 (reading order from the seal seed XOR a fixed constant), to reject
  "risk among served ≥ 0.05". That test is valid in finite samples whatever the dependence between functions,
  by the argument in §4. Decided after J5's review of this document, before any v4 data.
* **Confirmed by J4** (§6): the claim "unlocked and verified" is stated without qualification only if
  confseq's adaptive-Kelly betting test also rejects at α = 0.01 at the certified threshold. If it does not, the
  report states "unlocked by the pipeline's test, not confirmed by a second test", because a second valid
  test that is less powerful may fail to reject without the first being wrong.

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
   `R = ceil((T + 600 − 1595431050) / 30) + 1`. (drand's round 1 is at genesis, so round R is emitted at
   genesis + 30·(R − 1); hence the + 1. Checked against the live chain on 2026-12-12: latest round 6,721,498 at
   unix time 1,797,075,989, which the rule gives.)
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

What the three new senses read (none reads a test verdict, an expected value, an anchor, or a split):
* `reveal`: from one run of the test suite on the **untouched** code, for each call of the target function
  captured at entry, what the calling test frame does with the returned value (discards it, compares it,
  checks it later, stores and uses it, stores and never uses it, expects a raise, other, not watched), read from
  the bytecode of the lines the frame executes. It never runs a mutant.
* `reveal_x_entry`: those codes crossed with the existing entry replay (whether the mutant's return value at
  each captured call differs from the original's).
* `fork_replay`: where arguments cannot be pickled, the process forks at entry; each child runs the untouched
  body or one mutant body on the live arguments and reports whether the return value or raised exception
  differs, then exits without returning to the test. The test's assertions never run on a mutant there.
Labels come only from the oracle's separate full mutant runs (J1).

The boundary, stated plainly: senses may read the untouched code and its tests' source and execution, and may
run a mutant's **body** on captured arguments. They may not run a test's assertions on a mutant, read whether
any test passed or failed on a mutant, or read an anchor or a split. "Expects a raise" is read from the test's
own code on the untouched run (a `pytest.raises` block around the call), not from any mutant run. Combining
"the mutant's value differs at this call" with "the test compares this value" does approach the label's
mechanism. That is the intended route to sufficiency (computing the answer, not reading it), and it is why the
label is set by J1's full run, which these senses never see.

## 4. The D22 calibration, exactly

* Predictor: the panel's linear stack (the assay's own reader) on Y_bin, fitted on Design-Train + Design-Select.
  The same fitted predictor is applied to Sealed-Final (it is not refitted on Eval-Certify), so the certificate
  covers the predictor that serves.
* Threshold grid, from design splits only: the predictor fitted on Design-Train scores Design-Select; the
  confidences reaching coverages 0.20, 0.25, …, 0.95 are the candidate thresholds. The sequence starts at the
  coverage with the most expected evidence `coverage × (0.05 − design risk)` and loosens from there.
* Test: for each threshold in order, H0 "row-weighted risk among served ≥ 0.05 over the population P", where
  P is every function in Eval-Certify or Sealed-Final: the functions the design-fitted predictor never saw.
  N = |P| comes from the seal manifest (function counts per split; no label). Statistic per function:
  `(wrong_served − 0.05·served + 0.05·8) / (1.05·8)` in [0, 1]; aGRAPA betting test (Waudby-Smith & Ramdas 2023)
  in its without-replacement form (Waudby-Smith & Ramdas 2020), over Eval-Certify's functions in an order from
  the seal seed (`sha256("autosense.d22.order" 0x1f SEAL_SEED)`, first 8 bytes); p = 1 / max capital.
  Level α = 0.01.
  Why this is a valid test, and why dependence between functions (a shared package) does not matter. Write
  r = 0.05, M = 8, and for a function g, w_g wrong served rows and s_g served rows (0 ≤ w_g ≤ s_g ≤ M, enforced).
  u_g = (w_g − r·s_g + r·M) / ((1 + r)·M) lies in [0, 1/(1+r)]. Risk among served over P is Σ_P w / Σ_P s, so
  H0 is Σ_P (w − r·s) ≥ 0, which is mean_P(u) ≥ m with m = r/(1+r). (The +r·M term is a shift that makes u
  nonnegative; it adds the same constant to u and to m.) P and every u_g are fixed numbers once the design
  splits and the predictor are fixed. The only randomness the test uses is the drand-seeded split: given the
  design splits, each remaining function lands in Eval-Certify or Sealed-Final by a hash of the function name
  and the seal seed, so Eval-Certify is a uniformly random subset of P, and the seal-seeded order makes the
  reading a uniformly random sequential draw without replacement. Before the t-th function, the most H0
  allows the rest of P to average is no less than m_t = (N·m − S_{t−1}) / (N − t + 1), with S the sum seen so
  far; each bet λ_t ≥ 0 on "below m_t" is chosen from earlier functions only and kept below 0.9/(1 − m_t),
  so every factor 1 + λ_t(m_t − u_t) is positive with conditional expectation ≤ 1 under H0. The capital is a
  nonnegative supermartingale and Ville's inequality gives P(max capital ≥ 1/α) ≤ α. Nothing here assumes
  functions are independent of each other: how errors cluster by package changes the numbers in P, not the
  draw. What the certificate is about is therefore P, the unseen functions of these 52 packages, and not new
  packages (§7).
  Tested in `crates/autosense/src/selective.rs`: on a finite population whose bad functions are all in two of
  forty "packages" and whose risk is exactly 0.05, random halves reject at or below α; read in a non-random
  order (bad functions last), the same halves reject far more often, so the random order carries the
  argument; the finite-population test is at least as strong as the independent one on a clear alternative.
  The level test catches an error of 0.01 in the null mean but not one of 0.005; smaller arithmetic errors are
  J4's job, which recomputes every p-value exactly (§6).
* Shots and α: the 50-shot budget is the family-wise α = 0.05 split into units of 0.001 (Bonferroni over every
  look at Eval-Certify). The calibration is **one** look: one fixed-sequence test at α = 0.01, which spends
  10 units. The 16 thresholds share that single α by the fixed-sequence argument below; the 10 shots are not
  10 separate tests. The other 40 units are the admission gate's looks (≤ 18 + ≤ 10 + ≤ 12): each admits or
  refuses one sense on Eval-Certify, H0 "the sense adds no more than δ = 0.05 bits over the seated panel", by a
  cluster-bootstrap interval at α_adj = 0.001, as in v3 and the contract.
  Fixed-sequence: the certified threshold is the last rejected before the first that is not. Testing
  hypotheses in an order fixed in advance, each at the full α and stopping at the first non-rejection,
  controls the family-wise error at α (Bauer 1991; the Learn-then-Test fixed-sequence procedure, Angelopoulos
  et al. 2021), so α is not divided among the 16 thresholds. The order and the grid are fixed before
  Eval-Certify is read.
* The grid comes from a Design-Train fit scoring Design-Select; the serving predictor is refitted on both. The
  grid is only a list of candidate thresholds fixed before calibration: validity of the test does not depend on
  how it was chosen, only power does, and the certificate is computed for the serving predictor itself.
* Changes made to this procedure on v3 design data, all before v4 data, each in a commit:
  the sequence start (v3 design data showed low-coverage thresholds carry too little evidence to start a
  fixed sequence), α via 10 shots, aGRAPA bets instead of a fixed-variance bet, row counts scaled by 8 instead of
  per-function shares (row-weighted risk is what the sealed check scores); and, after J5's review of the draft,
  the without-replacement form over the population P with a seal-seeded order, in place of an argument that
  leaned on functions being independent.
* On v3 design data (Design-Select as a stand-in for Eval-Certify, so optimistic): Arm 3a certifies 0.50
  coverage, Arm 3b 0.40, Arm 3a plus the Y_bin reader 0.60 (point values, one split, no interval).

## 4b. A control corrected before v4 data (Route 5, item 2)

v3 lost dataflow, exec_diff and fn_reach to CONTROL_FAILED. The failing control was almost always
`known_zero:sin3` (sometimes `known_zero:rotation45`) **on the identity anchor**, at 0.05–0.57 bits for about
thirty candidates, and never on the outcome anchor. That is not instability. The identity anchor reads an
instrument through row similarities; sin(3a) and the rotation are functions of the conditioning set, but
their similarities are not functions of its similarities, so this reader gains from them. Two tests in
`gate_fresh_world.rs` show it on planted data: sin(3a) adds 0.21 bits over a (99.9% interval 0.08–0.32); the
rotation adds 0.13 (0.06–0.20) over its two inputs. From v4 on, the identity anchor's known-zero set is copy,
negation, doubling, Gaussian noise and discrete noise; the outcome anchor keeps all seven. v3's verdicts are
not re-read. This narrows the identity anchor's controls after seeing them fail on v3, on evidence from my own
tests (a goalpost risk J5 flagged on the draft); the outcome anchor's seven controls are untouched, and the
v4 report lists every sense the identity anchor admits only because sin3 or rotation45 was dropped. The other failing control, `planted:weak:conditional`, is unchanged: it fails when the panel
already explains the label, which is the gate admitting it cannot see a weak planted signal there.

## 5. Criteria and forecasts

Forecasts are my probabilities, to be Brier-scored after the seal (judge J6).

| # | statement about v4 | P |
|---|---|---|
| F1 | the D22 calibration unlocks the tier for Arm 3a (Eval-Certify coverage ≥ 0.40) | 0.8 |
| F2 | **unlocked and verified** (F1 and the sealed criterion of §1) | 0.5 |
| F3 | sealed served coverage ≥ 0.50 | 0.45 |
| F4 | sealed risk among served (point) ≤ 0.03 | 0.6 |
| F5 | Arm 3a admits ≥ 5 senses | 0.92 |
| F6 | `reader_ybin` or `reader_ydiag` is admitted | 0.75 |
| F7 | at least one of `reveal`, `reveal_x_entry` is admitted | 0.35 |
| F8 | `fork_replay` is admitted | 0.35 |
| F9 | the strict gate refuses every arm | 0.95 |
| F10 | Arm 3a's sealed Y_diag accuracy exceeds Arms 1 and 2 (point) | 0.92 |
| F11 | kernel-first (concatenated graph, as in v3) for Arm 3a below the baseline's | 0.25 |
| F12 | the Ward guard evaluates on Arm 3a's served answers (is built, not refused) | 0.55 |
| F13 | judge J4 agrees with every recomputed figure | 0.9 |
| F14 | judge J5 returns ACCEPT on this predeclaration | 0.25 |
| F15 | confseq's test (J4) also rejects at Arm 3a's certified threshold ("confirmed", §1) | 0.6 |

J4 run on the v3 Arm 3a design probe (`var/study/j4_probe/`), two ways: as independent draws, and with the
without-replacement arithmetic switched on with the v3 seal's population and order (an arithmetic exercise
only: Design-Select is not drawn from that population). Both times every recomputed figure agrees, and every
p-value matches the pipeline's to the last digit. It fails as it should on a flipped label, a dropped row, a
looser reported certificate, a changed coverage, a p-value changed by one part in a million, and a population
changed by 50; on coin-flip labels confseq rejects nothing (p = 1). As independent draws, confseq's test at its
default prior is less powerful than aGRAPA (p = 0.014 at the certified threshold against 0.0089) and would leave
the certificate "not confirmed"; in the without-replacement exercise it confirms (0.0041 against 0.0027). Its
settings stay at confseq's defaults; F15 is my forecast knowing both. (A first version of J4 passed aKelly's
signed bet to confseq's negative process unnegated, which bets the wrong way; it could never have confirmed
anything. Found by this run, fixed in 6e40712. Its first p-value tolerance was absolute and let the
one-in-a-million change through on a small p; made relative.)

Measured on v3 design data and reported here so the forecasts can be read against it: the rank-fused kernel
graph made kernel-first worse for every panel (baseline 0.668 → 0.815, Arm 3a 0.734 → 0.898; point values on
one design split, no interval), so Route 5's kernel hypothesis was not borne out on that split; the concatenated graph
stays the measure, rank-fused is reported beside it.

F7 is set from `scripts/study_reveal.py` on v3 design data (`var/study/reveal_gain_41.json`; a fresh unpatched
trace of all 42 v3 packages, joined to the old entry replay for 15,545 of 15,929 tests whose captured calls are
identical; 6,519 Design-Train rows fit, 3,309 Design-Select rows scored). Adding the 29 reveal dimensions to the
v3 Arm 3a panel changed Y_bin by +0.004 bits (linear reader) and +0.018 bits (boosted), and Y_diag by −0.077
(linear) and +0.031 (boosted). These are point values on one split with no interval: too small to expect the
gate (α_adj = 0.001, interval must exclude zero) to admit them.

## 6. Judges (D24) and who wrote them

| judge | written by | its no would mean |
|---|---|---|
| J1 upstream test suites, run in the image | package authors | every label |
| J2 drand round R | League of Entropy | I chose the sealed functions |
| J3 GitHub Actions: tests, planted faults in the tier, known answers for reveal and fork replay | GitHub runs it; I wrote the tests | it only passes on my machine |
| J4 `scripts/judge_numbers.py`, from the per-row files: counts, coverage, served risk and the "verified" verdict recomputed with numpy; the cluster bootstrap re-implemented in numpy; every p-value of the sequence recomputed exactly (the reading order and aGRAPA without replacement written again in Python from the definitions; relative tolerance 1e-9); Clopper-Pearson from scipy; and a **second, different** betting test, confseq's own `betting_mart` with its adaptive-Kelly bets and its own without-replacement form (`N`), on the same statistic (a second valid test of the same hypothesis, with the consequence fixed in §1; the pipeline's own p-values are recomputed separately, above) | method authors' code (scipy, confseq); the script by me | a recomputed figure disagrees: the pipeline's arithmetic is wrong. The second test not rejecting: the unlock rests on one test only |
| J5 `scripts/judge_review.py`: Qwen4-35B, a model I did not train, with a fixed adversarial brief **that I wrote**, on this document and on the final report, verbatim | the model by Alibaba; the brief by me | leakage, moved goalposts, unsupported claims |
| J6 these forecasts, Brier-scored | the calendar | my story after the fact |

Not confirmed by anyone: a human other than me re-running `reproduce.sh`. J4's second test shares the
statistic with the pipeline's, so it checks the bets, not the statistic; the statistic's validity rests on the
argument in §4 and on level tests I wrote.

### 6.1 What J5 raised that this document does not change

J5 reviewed five drafts (`var/review/draft/`, `var/review/predeclaration/`, verbatim). Each verdict was
REVISE; nothing it raised was leakage it could point to. Changes made from its notes: F7 filled; the
fixed-sequence argument; the grid as candidates; J4's consequence; what the new senses read and may not; the
validity argument rebuilt on the drand-seeded split as a draw without replacement; the bootstrap pinned and
its limits stated; "verified" also requiring the finite-sample test; the drand rule shown against the live
chain; single-split results labelled. What stays, and why:
* **The narrowed identity controls (§4b).** A goalpost risk, disclosed; the outcome anchor is untouched and
  the report lists every sense admitted only because of it.
* **Procedure changes made on v3 design data.** Disclosed, each in a commit, all before any v4 cohort, split
  or label existed. v3 shares no package with v4.
* **The reveal senses approach the label's mechanism.** Computing the answer from execution is the aim;
  they never see a test verdict on a mutant. Whether that is leakage is a question for J5 on the final
  report, which will carry the senses' admitted bits.
* **No independent check that the statistic is valid** (J5's one high-severity note on the last draft). J4
  checks arithmetic and runs a second valid test on the same statistic; the statistic's validity rests on the
  argument in §4, which J5 read without finding a flaw in it, and on level tests I wrote. This stays open.
* **The 52-package bootstrap** is coarse at α = 0.001; it is reported, never the criterion.
* **The confirmation at α = 0.01 versus verification at 0.001**: the confirmation is about the calibration
  (on Eval-Certify, at the calibration's level); verification is about the sealed rows. They answer different
  questions, so different levels are expected.
* **The brief J5 works from is mine.**

## 7. What v4 does not claim

* Nothing about Y_diag beyond the strict gate's refusal and the reported second tier.
* Nothing about real-world patches: the rows are mutants of 52 packages' functions.
* The tier's guarantee is for functions drawn like these; a function with more than 8 rows is refused.
