# ShadowBox.v2: final report

Sealed 2026-12-14. Predeclaration: `docs/predeclare_sb2.md`, frozen at f91fb4b, which is also the commit that ran.
The seal seed is drand round 6726988 (#3). Every figure is from the build host's run files, by my code, unless a
judge is named. Nobody outside has rerun any of it.

## 1. The answer

**A panel of learned senses only reached the training gate on ShadowBox and held on a sealed split, opened once.**
That is the result ShadowBox.v1 missed by one sense.

**The caveat belongs in the headline.** README level 2 asks for a method "not written by someone who knew the
generator". Track A's pair tables were written by the generator's author line (§4). That condition is **not met** and
not claimed. What is shown is narrower: under the contract, unchanged, a learned-only panel certifies the outcome on
a world it had never seen. The world's seed and split are drand's. The generator family is mine, and a dev world
from the same generator informed the one change (predeclaration §7).

| Sealed-Final, 2,510 atoms in 251 trajectories | learned arm | Arm 2 (10 frozen embedders) |
|---|---|---|
| admitted senses | **6, all `learned_encoder`** | 0 |
| training gate | **BOUNDED_ERROR** at declared ceiling 0.01: deficit 0.003239 bits (2.573354 − 2.570116), Hellman-Raviv ceiling 0.00162, Fano floor 0.00020 | ERR_SENSORY_GAP |
| certified bits / H(Y) | **2.5701 / 2.5734 (99.87%)**, against the ≥ 85% of v1 §6 | 0.0 |
| accuracy | **1.000**: all 2,510 atoms right. The cluster bootstrap collapses when every cluster is right, so the bound is exact instead: 251 of 251 trajectories right gives a one-sided 99.9% lower bound of **0.973** (0.001^(1/251)) | 0.199 (0.138–0.269, cluster bootstrap) |
| ECE | 0.0018 | 0.022 |
| Ward (AllRequired) | served 2,510 of 2,510; refused 0 right answers; accepted 369 of 12,550 wrong labels = 2.94% (Wilson 95%, rows treated as independent: 2.66–3.25%), against a target of 0.03 | not built |

**Before the seal**
- Eval-Certify, 219 trajectories: 2.5650 of 2.5682 bits certified (error ceiling 0.0016), dry-run accuracy 1.000.
  Unlocked. 6 of 50 shots spent, α = 0.001 each.
- The decoy (noise labels): **the learned arm's six frozen encoders**, applied unchanged to the decoy's shadows (`py/apply_frozen.py`), read 0.0 certified bits. INSUFFICIENT, as required. Caveat from v1: the decoy's Design-Select holds only about 12 trajectories.
- Kernel at 0.95 recall: learned 0.935 of the corpus, frozen 0.943. Lower, but only just. ShadowBox.v1's
  symbolic panel reached 0.17, so the learned senses do **not** compress this world the way the symbolic ones did.

## 2. What happened, in order

1. **Freeze:** f91fb4b, posted on #3 (comment 7693608494).
2. **Seed:** drand round 6726988. Both relays agree, and the responses are on #3. The generator seed is
   0xabee38e6e0489331. J1 (`shadowbox_check.py`): 0 of 12,000 atoms decode differently from the truth, and the
   largest single-observable MI with y is 0.0019 bits.
3. **Arm 2:** INSUFFICIENT on Design-Select.
4. **Learned arm, weakest-first:** the five pair tables went first, each admitted on identity, then the residual
   head on the outcome. 6 shots.
5. **Kernel, Ward probe, decoy, dry run.** The rehearsal was posted on #3 before the seal (comment 7694259561).
6. **Seal,** opened once. A second opening is refused with `ERR_SEALED_ALREADY_CONSUMED`.

## 3. Checks

| judge | what it said |
|---|---|
| J1, the generator's truth (`shadowbox_check.py`, a separate decoder) | 0 decode mismatches; the world is as specified |
| J2, drand round 6726988 | the world and the split; I chose neither |
| J3, fresh clone of f91fb4b on the build host | all workspace tests pass; every planted fault in the gates killed (25 shown) |
| `verify-fsv`, read-only (mine) | 11 of 11 checks pass, on the second run (below) |
| J5, Qwen4-35B (**my brief**) | predeclaration: REVISE, answered in predeclaration §6.1. This report: §6. |
| J6, the forecasts | §5 |
| J4 | **none for this world**: no independent recomputation of the assay's certificate exists |

**`verify-fsv`'s first run failed one check: my fault.** It reads panels from `panel*/` directories of the run,
with their reading files beside them. My driver left the panel file at the run root and its readings in `tracka/`.
The check found no panel and failed. I copied the panel file and its pinned reading files into `panel/` and ran it
again: 11 of 11. The hashes it compares were written to the ledger before the seal, so copying cannot make a wrong
bundle pass. The driver now writes `panel/` itself (`scripts/sb_v2.sh`).

## 4. What it shows, stated narrowly

**The learned-only floor was an ordering fault, not a missing sense.**
- In v1 the strongest-first screen seated the residual outcome head first. The outcome plus two constants
  determine the other two, so two learned senses that carried real bits were refused as having nothing to add.
- Seated weakest-first, every constant encoder certifies its own identity bits, and the head still adds the
  outcome: no linear reader can form y's parity from separate readings of its two parts.
- This is a property of the gate's sequential admission: **what a sense adds depends on what was seated before it**.

**The method was written knowing the generator.**
- A pair table is an embedding of the joint values of two fields. It is a natural design for a world whose
  constants are sums of two fields.
- A more generic method (Track S, predeclaration §7: one set-transformer per subset of the shadows, collision-mined
  batches) found 4 of the 5 constants with no field named. It lost the fifth to memorisation. It is the lead for
  level 2 as the README states it.

**Definitions of the two error bounds.**
- The Hellman-Raviv ceiling (Hellman and Raviv, 1970) is half the deficit in bits: the Bayes error is at most
  H(Y | X) / 2, and the gate bounds H(Y | X) by the certified deficit.
- The Fano floor is the smallest error any rule can reach with that deficit: it solves H_b(p) + p log2(n − 1) =
  deficit (`train_gate.rs`).
- Both assume the certified deficit bounds H(Y | X) on the population the sealed rows are drawn from. The interval
  behind it resamples trajectories, because atoms of one trajectory share their constants.

**The kernel barely moved.** Six learned senses that read the outcome perfectly still need 93.5% of the corpus to
reach 0.95 recall. Certified bits and a compressed kernel are different achievements.

## 5. Forecasts (J6), Brier-scored

| # | statement | P | outcome |
|---|---|---|---|
| F1 | ≥ 5 learned senses admitted | 0.85 | 1 (6) |
| F2 | 6 admitted | 0.6 | 1 |
| F3 | unlocked on Eval-Certify | 0.8 | 1 |
| F4 | verified on the seal | 0.75 | 1 |
| F5 | sealed accuracy ≥ 0.99 | 0.8 | 1 (1.000) |
| F6 | sealed sufficiency ≥ 0.85 × H(Y) | 0.85 | 1 (99.87%) |
| F7 | learned kernel below frozen | 0.65 | 1 (0.935 against 0.943) |
| F8 | sealed Ward false-accept rate ≤ 0.03 | 0.55 | 1 (0.0294) |
| F9 | Arm 2 refused | 0.95 | 1 |
| F10 | decoy INSUFFICIENT | 0.9 | 1 |
| F11 | J5 accepts the predeclaration | 0.15 | 0 |

Brier: **0.064**, against 0.25 for a coin. The forecasts were underconfident, most of all about Ward (F8). F8 was
scored on the point estimate, as written. The margin, 0.0006, is inside sampling noise: the 95% interval reaches
3.25%. So F8 is true as written, but it is not evidence that Ward meets its target.

## 6. J5's review of this report

J5 (Qwen4-35B, my brief) read the first version with the predeclaration and returned **REVISE**. Verbatim:
`var/review/final_sb2/review_20261214T095610Z.json` on the build host. It found no leakage path and no moved
criterion.

| J5 finding | severity | done |
|---|---|---|
| The deciding certificate has no independent recomputation; every judge but drand and the truth is mine | high | Stands, as stated in §3. Nothing I can add closes it; an outside rerun would. |
| The accuracy interval 1.000–1.000 is a degenerate bootstrap | medium | Replaced with the exact bound: 0.973 at 99.9% over 251 trajectories (§1). |
| Ward's 0.0006 margin is inside sampling noise | medium | Interval added (2.66–3.25%), and F8's scoring qualified (§5). |
| The kernel comparison has no interval | medium | Agreed. It is a single build of the kernel at the recall gate, and the difference, 0.008, is not claimed as one. |
| §6 was empty | medium | This section. |
| The deficit does not reconcile when rounded | low | Unrounded figures given (§1): 0.003239 bits. |
| The bound's assumptions and the Fano floor are not defined | low | Defined in §4. |
| The decoy may have tested the wrong arm | low | It tested the learned arm's own encoders (§1). |
| "A world nobody chose" overstates freshness | low | Reworded (§1): drand chose the seed and split; the generator family is mine. |
| Weakest-first was chosen after a failure against the floor | low | Disclosed and frozen before v2 (predeclaration §6.1). |

The revised report was not sent back to J5.
