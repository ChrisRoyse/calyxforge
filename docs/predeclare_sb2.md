# ShadowBox.v2: predeclaration

Written 2026-12-14, before the v2 world exists. Its generator seed and its split seal both come from one drand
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
