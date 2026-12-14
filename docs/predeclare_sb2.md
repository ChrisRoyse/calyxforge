# ShadowBox.v2: predeclaration

Written 2026-12-14, before the v2 world exists; frozen after J5's review (§6.1). Its generator seed and its split seal both come from one drand
round that does not yet exist (§2). The owner asked for the strategy with the highest probability of passing
calyxforge and left the choices to me.

## 1. What v2 is for, and what it can and cannot claim

**The goal is README level 2 on a fresh world:** a panel of **learned senses only** that reaches the training gate
on ShadowBox, and holds on a sealed split opened once.

**What stopped ShadowBox.v1** (#5) was not missing senses.
- v1's learned track (Track A, `py/track_a.py`) made a residual outcome head and five pair-table encoders. The panel
  certified 2.5704 of 2.5732 outcome bits on Eval-Certify, but only **4** learned senses were admitted, one short of
  the floor of 5.
- The Design-Select screen seated senses **strongest-first**. The residual head went first, carrying the outcome. The
  outcome plus k1 and k2 determine k3 and k4, so the two pair tables carrying them added nothing after it.
- Seated **weakest-first**, the order v4 and v5 used, the five constant encoders go first and the residual head
  last. A linear reader cannot form the outcome from the separate constants, so the head still adds the outcome.

**The one change from v1 is the screen order: `--order weakest-first`.**
- Track A is used exactly as committed for v1. No line of `py/track_a.py` changes.
- Every contract constant, estimator option, control and gate is unchanged.

**The claim v2 cannot make.** README level 2 asks for a method "not written by someone who knew the generator".
- Track A's pair tables, embeddings of the joint values of two fields, were written by the same author line as the
  generator. They suit a world whose constants are sums of two fields.
- v2 cannot meet that condition, and it does not claim to. It claims only that **a learned-only panel reaches the
  gate under the contract on a world it has never seen**. The authorship caveat goes in the headline of the report.

**A more generic method was tried first and is not used** (§7). It found 4 of the 5 constants with no field or pair
named; the fifth was lost to memorisation.

## 2. The world and the seal (judge J2)

1. This document is frozen, committed and pushed, and its SHA is posted on #3.
2. T is that comment's `created_at`. R is the first drand default-chain round with round time ≥ T + 600 s:
   `R = ceil((T + 600 − 1595431050) / 30) + 1`.
3. `SEAL_SEED = "shadowbox.v2|drand-default|<R>|<randomness>"`. It is read from api.drand.sh and
   drand.cloudflare.com, which must agree, and both responses are posted on #3 before the world is generated.
4. The generator seed is the first 16 hex digits of the randomness, read as an unsigned integer
   (`scripts/sb_v2.sh world`). So **I choose neither the world nor the split**.
5. Same generator as v1 (`crates/autosense-shadowbox`, unchanged): 1,200 trajectories × 10 atoms; constants in
   Z₂, Z₃, Z₂, Z₃, Z₂; and a decoy of 100 trajectories whose labels are independent noise, sealed in its own store.

## 3. Arms

| arm | what | Eval-Certify shots |
|---|---|---|
| **learned** (the claim) | Track A unchanged: pair tables kept if they beat chance on held-out Design-Train groups, plus the residual head; assayed weakest-first into an empty panel | one per candidate that survives the screen (v1: 4; dev world: 6) |
| 2 | the ten frozen embedders of v1 (`py/frozen_panel.py`), unadmitted | 0 |

- Arm 1 (the local language model) and Arm 3b (model-written senses) are not run. v1 measured both: 0.168
  accuracy, and 0 outcome bits. Neither bears on the claim.
- The symbolic arm is not run. It is not learned.

## 4. Criteria (all from v1, none moved)

**Unlocked** (Eval-Certify): the learned arm has
- **≥ 5 admitted senses, every one with `signal_kind = learned_encoder`**;
- and the training gate passes in the bounded-error regime with **declared ceiling 0.01**, as in v1. That needs a
  Hellman-Raviv ceiling, half the certified deficit, of at most 0.01, so the deficit must be at most 0.02 bits.

**Verified** (Sealed-Final, opened once, learned and Arm 2 together): on the sealed rows, the learned arm's gate
returns `BOUNDED_ERROR` at ceiling 0.01. Sufficiency is stated as v1 §6 predeclared it: Eval entropy minus the
upper bound of the held-out joint log-loss, at least 0.85 × H(Y).

**Reported beside, not deciding:**
- sealed accuracy with its 99.9% cluster interval;
- the Ward guard: wrong labels accepted, right labels refused, against its 0.03 target;
- kernel fraction at 0.95 recall, learned against frozen;
- the decoy (must read INSUFFICIENT);
- Arm 2's verdict.

## 5. Forecasts (J6, Brier-scored after the seal)

| # | statement | P |
|---|---|---|
| F1 | the learned arm admits ≥ 5 learned senses | 0.85 |
| F2 | it admits 6 | 0.6 |
| F3 | unlocked (F1 and the bounded gate at 0.01 on Eval-Certify) | 0.8 |
| F4 | **verified** on the seal (§4) | 0.75 |
| F5 | sealed accuracy ≥ 0.99 | 0.8 |
| F6 | sealed sufficiency ≥ 0.85 × H(Y) | 0.85 |
| F7 | the learned kernel fraction is below the frozen panel's | 0.65 |
| F8 | Ward's sealed wrong-label false-accept rate ≤ 0.03 | 0.55 |
| F9 | Arm 2 is refused | 0.95 |
| F10 | the decoy reads INSUFFICIENT | 0.9 |
| F11 | J5 returns ACCEPT on this document | 0.15 |

## 6. Judges

- **J1:** the generator's truth, through `scripts/shadowbox_check.py`, a separate decoder that reads no estimator.
- **J2:** drand.
- **J3:** a clean clone on the build host: workspace tests, at the commit that runs.
- **J5:** Qwen4-35B on this document and on the report. **The brief is mine.**
- **J6:** the forecasts above.
- **No J4 for ShadowBox:** `judge_numbers.py` is written for the code world's selective tier, and no independent
  recomputation of the assay's log-loss certificate exists. That is a gap, stated here.
- All of these except drand and the generator truth are code I wrote.

### 6.1 J5 on the draft, and what changed

J5 read the draft and `scripts/sb_v2.sh`. Verdict: **REVISE**. Verbatim:
`var/review/predeclaration_sb2/review_20261214T091937Z.json` on the build host. The document is frozen after this
one round; every finding is answered here.

| J5 finding | severity | answer |
|---|---|---|
| `--planted-truth` is a second channel for the generator's truth into the assay | high | **It is not the generator's truth.** `scripts/planted_truth.py` takes only a class count and a group count and returns the true bits of the gate's own **planted** control signals (synthetic signals the gate must find). It reads no label, no shadow and no truth file, so it is the same file in any world with the same split sizes. It is how the gate knows whether it can see a weak signal, as in every run since v1. |
| The planted-truth file is keyed to the Eval-Certify split, so threshold tuning against its labels would go undetected | high | Same answer: it holds no labels. The group count is a public property of the seal. |
| Training, kernel and gate steps get the whole store, with no visible split restriction | high | The restriction is in the code, not the script. Every reader goes through the role-checked CLI or loader. The proposer (`track_a.py`) receives Design-Train ids only, through `autosense read-split --role proposer`. Asking for Eval-Certify or Sealed-Final as proposer is refused with `ERR_SPLIT_ISOLATION_VIOLATION` (#4, edge case 1; test `phase1_fsv`). `measure-kernel` and `gate-probe` read design splits and Eval-Certify queries only. Sealed-Final is read only by `open-sealed-test`, which sets a single-use flag in the store; a second opening is refused (#4, edge case 2). |
| Weakest-first was chosen because v1 missed the floor by one, and "the extra senses add no information" | high | The timing is disclosed and stands on record: the rule was chosen after v1, on a different world, and is fixed here before v2 exists. "Add no information" misreads §1. Under weakest-first each constant encoder is admitted only if the **lower** bound of its conditional gain is ≥ 0.05 bits beyond the senses already seated; each carries its own identity bits. They added nothing only when seated **after** the outcome head, which already implied them. The floor counts senses that each certified bits in the order the gate seated them. |
| The design objective is the probability of passing, and methods were chosen on a dev world from the same generator | medium | Disclosed. The dev world (seed 4242) shares the generator and nothing else. No criterion, constant, level or estimator option was chosen there. |
| The Hellman-Raviv conversion has no derivation | medium | Hellman and Raviv (1970): the Bayes error is at most H(Y \| X) / 2, in bits. The gate bounds H(Y \| X) by the certified deficit, H(Y) minus the certified lower bound. That lower bound is Eval entropy minus the 99.9% upper bound of held-out log-loss, from a cluster bootstrap that resamples trajectories, 20,000 resamples (`train_gate.rs`, `hellman_raviv_ceiling`). This is the v1 gate, unchanged. |
| The number of shots varies with the data, and no multiplicity correction is declared | medium | The correction is the contract's: every certification is one shot of a 50-shot ledger, at α = 0.05 / 50 = 0.001 each (Bonferroni over the whole budget, whatever the number spent). A shot is reserved in the hash-chained ledger before Eval-Certify is read. |
| Splits are not shown to be atom-disjoint | medium | Splits are by lineage group: every atom of a trajectory falls in one split (`seal-splits` groups by `atoms.jsonl`'s `group`). No trajectory sits in two splits. Memorising training atoms therefore cannot reach a held-out row. The dev world's memorisation showed up exactly as a held-out loss above chance. |
| "A linear reader cannot form the outcome from the constants" is asserted | medium | It is a property of the world: y's parity is (k1 + k3) mod 2, an XOR, which no linear softmax over separate readings of k1 and k3 can express. On the dev world, the residual head was admitted on the outcome after all five constants: that is the demonstration. "The outcome plus k1 and k2 determine k3 and k4" is consistent with it: that is a statement about identity bits given the outcome, not about a linear reader. |
| One dev world cannot calibrate the forecasts | medium | Agreed. They are forecasts, scored by Brier after the seal. |
| J5's brief is mine, and J4 is dropped | high | Both stand as stated in §6. No other author is available to me. The criterion that decides is computed by the assay. That is a known gap, and the report will repeat it. |
| The sealed split can be recomputed by anyone from the public seed | low | Intended. The seal gives commitment, not secrecy: anyone can check which rows are sealed. Integrity comes from the proposer's role isolation and the single-use flag. |
| The round formula `ceil(...) + 1` skips a round on a boundary | low | Round r starts at genesis + (r − 1) × 30. The first r with that time ≥ T + 600 is r = ceil((T + 600 − genesis) / 30) + 1, including on a boundary. Unchanged; it is the v4 and v5 rule.

## 7. The design study behind it: dev world seed 4242, never used again

All on a dev world (`var/sbdev`, seed 4242, its own store), which shares nothing with v2 but the generator.
`scripts/sb_dev_diag.py` reads the hidden constants, so it ran only there.

**Track S** (`py/track_subsets.py`), the generic attempt:
- One set-transformer per subset of the three shadows, trained contrastively on trajectory identity. No field, pair
  or modulus is named.
- It found k5 (in `table`), k1 and k2 (in `table`+`graph`) and k4 (in `graph`+`text`), each on 100% of held-out
  atoms.
- It never found k3 (in `table`+`text`). Supervised, k3 is learnable from the same features at 100% accuracy.
- The trace showed why: training loss fell from 6.1 to 3.0 while held-out loss rose to 11.3. The eight table
  columns make every atom unique, so the encoder memorises training trajectories atom by atom faster than it finds
  k3.
- Token dropout (25%) let it find k3 on one seed, but not reliably, and early stopping could not select it.
- On this evidence it was not used. It is a lead: what it needs is a selection rule that ignores memorised
  dimensions.
- On the way, two failures were found and fixed: with no warm-up, an encoder collapses to a constant under the HSIC
  penalty; and the biased CKA estimate is well above 0 for independent readings at batch 480. Then collision-mined
  batches replaced the penalty: each new encoder is trained only among trajectories the earlier senses cannot tell
  apart. That is the README's collision miner, used as a training signal.

**Track A, weakest-first**, on the same dev world, run as `scripts/sb_v2.sh` will run it:

| | dev world |
|---|---|
| learned senses admitted | **6 of 6**: k1…k5 pair tables on identity, then the residual head on the outcome |
| certified outcome bits on Eval-Certify | 2.5791 of 2.5817 (deficit 0.0026: error ceiling 0.0013 against 0.01) |
| dry run on Eval-Certify | accuracy 1.000, ECE 0.0016 |
| Ward | served 2,460 of 2,460 right answers; accepted 2.7% of wrong labels (target 0.03) |
| kernel at 0.95 recall | 0.939 of the corpus; v1's frozen panel never got below 1.0 |
| decoy | 0.0 certified bits, INSUFFICIENT |
| Eval-Certify shots | 6 (one per candidate) |

The dev world is one world. Nothing in it is a v2 result.

## 8. What v2 does not claim

- That the learned method was invented without knowledge of the generator (§1).
- Anything about real code. Level 3, the strict gate on real code, is a separate question.
- Independence of the judges, beyond drand and the generator truth.
