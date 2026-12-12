# Product Requirements Document: Calyx-Forge / AutoSense v1.0

**Automated Representation Invention, Multiplicity-Audited Assay, and Dual-Gate Verification (ShadowBox.v1 + ME-JEPA-Code.v2)**

This is the owner's specification, as the build received it. Issues and commit messages cite it as "PRD §n". Where the build departed from it, the departure and its reason are recorded in [issue #3](https://github.com/ChrisRoyse/calyxforge/issues/3); this file is not edited to match the outcome.

- **Target workspace:** Calyx / context-graph (assay, Loom, Lodestar, Ward, ME-JEPA) plus a Python/PyTorch proposer bridge
- **Target hardware:** one workstation: NVIDIA RTX 5090 (32 GiB VRAM), AMD Ryzen 9 9950X3D, 110 GiB RAM, Linux/WSL2
- **Authoring alignment:** conforms to the measurement chain and constants of *Bits of Grounded Information* (10 Nov 2026), *The Calculus of Association* (3rd ed., 30 Oct 2026), and *Dynamic / ME-JEPA* (May 2026). The papers are in [`docs/papers/`](papers/).

## 1. Executive summary and problem statement

### 1.1 The gap

Across Calyx, Leapable Law, CalyxCash, ME-JEPA and MNLM, the system enforces a strict honesty rule: when a frozen panel Φ carries fewer conditional bits than the outcome's entropy (L_Φ < H(Y)), it refuses to train or predict. In June 2026, ME-JEPA-Code obeyed that gate and refused to train after nine form-only syntax sensors measured only 0.096 / 0.125 / 0.461 bits against a roughly 1-bit pass/fail Docker test oracle (largest leave-one-out drop 0.031 bits).

Today, closing that deficit requires human intervention: a person inspects errors, hypothesises the missing structural relation (for example actor-to-event bindings or field roles), codes a new encoder, freezes it, and re-runs Assay. The framework treats frozen embedders as static transducers over existing corpora. It can measure, differentiate and refuse. It cannot yet invent a missing representation from scratch when its senses see only surface shadows.

### 1.2 The mathematical opportunity

By the data-processing inequality (*Bits*, Prop. 1), no transform T(X) can exceed the Shannon mutual information I(X; Y). But by Xu et al. (2020) (*Bits* §8.1), a deterministic structural transform T(X) can raise V-usable information I_V(T(X); Y) from about 0 toward H(Y), by turning intractable or hidden dependencies (synergies, XORs, execution dynamics, relational invariants) into coordinates a bounded estimator or learner can read.

### 1.3 Product vision

Build AutoSense v1.0: an end-to-end, fail-closed automated representation invention pipeline inside Calyx that:

1. starts from a confirmed sensory blindness (`INSUFFICIENT` / `UNDERPOWERED`);
2. mines panel collisions (Φ(x_i) ≈ Φ(x_j), Y_i ≠ Y_j) on an isolated design split;
3. automatically proposes, compiles and tests candidate representations T_k(X), across non-LLM mathematical/residual proposers and a hash-pinned local coding LLM, operating in sequential Wake/Sleep GPU phases;
4. pays a strict execution-ledger multiplicity tax and defeats known-zero, planted-positive and direct-description fingerprint controls;
5. proves discovery by conditional bit gain (≥ 0.05 bits) and Lodestar kernel shrinkage on an untouched SHA-256-sealed split;
6. unlocks downstream prediction behind a two-tier gate (formal verifier + empirical scorekeeper, Ward G_τ); and
7. continues to refuse cleanly when an outcome lacks support or an oracle fails its validity audit.

## 2. Goals, non-goals and acceptance criteria

### 2.1 Primary goals

- **G1. Visual proof (ShadowBox.v1).** Demonstrate a "shadows → unifying object" transition in which 10 frozen standard embedders read about 0 bits and refuse, while AutoSense invents the unifying cross-stream transform from scratch and passes sufficiency on a sealed split.
- **G2. Real-world proof (ME-JEPA-Code.v2).** Reverse the June 2026 0.46-bit refusal on real Python patch evaluation (weak and leaked test suites purged by oracle-validity filtering), admitting ≥ 5 differentiated behavioural/structural senses and unlocking a verified predictor.
- **G3. Zero-LLM versus local-LLM separation.** Show the invention loop works both with zero-LLM residual/symbolic search (ShadowBox.v1) and with a small, hash-pinned offline local coder model (14B–32B quantised) on ME-JEPA-Code.v2, removing cloud-API drift and memorisation claims.
- **G4. Dual-gate integration.** Separate formal verifiers (zero false-accept deductive, execution and provenance invariants) from empirical scorekeepers (Assay + Ward G_τ conformal geometry), and show they catch opposite failure modes.
- **G5. Full-state verification (FSV).** Every reported bit count, kernel size, dead candidate and sealed verdict is persisted in RocksDB, hash-chained in the ledger, and verifiable through a separate read-only binary path.

### 2.2 Non-goals for v1.0

- **NG1.** Open-ended natural-language composition in MNLM/JIK.
- **NG2.** Live financial or prediction-market trading.
- **NG3.** Cloud frontier APIs inside the reproducible artifact. All runtime discovery runs locally on one RTX 5090.
- **NG4.** Modifying any contract constant (δ = 0.05, ρ_max = 0.6, the five-sense floor, 0.95 kernel recall).

### 2.3 Top-level success criteria (all must pass)

| Metric | Requirement |
|---|---|
| ShadowBox conditional bits | Baseline panel < 0.05 bits (`INSUFFICIENT`); invented panel lower bound L_Φ ≥ 0.85 · H(Y) on the sealed split |
| ME-JEPA-Code senses | Baseline 0.46 bits (refused) → ≥ 5 senses admitted under D1–D4 against a multi-test outcome budget (H(Y) ≥ 3.0 bits) |
| Kernel shrinkage | Lodestar kernel fraction strictly decreases after admitting invented senses, at fixed ≥ 0.95 held-out recall |
| Control integrity | 100% of known-zero controls < 0.05 bits; 100% of planted-positive controls ≥ 0.05 bits; a synthetic key/fingerprint candidate caught and rejected |
| Multiplicity accounting | 100% of compiled candidates touching design/eval splits logged in the assay ledger with the family correction applied |
| Negative refusal test | An intentionally unanchored or corrupted-oracle probe returns `INSUFFICIENT` or `ORACLE_INVALID` (0% false certification) |
| Four-arm margin | Arm 3 (proposer + Calyx) beats Arm 1 (standalone local LLM) and Arm 2 (frozen panel) on sealed accuracy and calibration |

## 3. System architecture and data isolation

### 3.1 Strict four-split data topology

To prevent the winner's curse when searching hundreds of candidates T_k, every dataset is partitioned by lineage group (repository/issue family in code; generator seed in ShadowBox) and SHA-256 sealed before any code runs.

- **Split 0, Design-Train (40%).** Used by the proposer to mine collisions, fit residual heads, or train contrastive set-transformers.
- **Split 1, Design-Select (20%).** Used by Assay during the search loop to rank candidates and prune obvious failures.
- **Split 2, Eval-Certify (20%).** Used only to score surviving candidates with multiplicity correction and emit provisional admission verdicts.
- **Split 3, Sealed-Final (20%).** Cryptographically locked (`sealed_manifest.sha256` recorded at t = 0). Opened at most once by `open-sealed-test` at the end of the pipeline. Once opened it is permanently marked `CONSUMED` in the ledger and cannot be reused.

### 3.2 Sequential two-phase GPU execution

Proposer LLMs and frozen embedder panels must never share VRAM. This enforces memory safety and an air gap between proposer and judge.

**Phase A, WAKE (propose).**
- Load the local proposer (a hash-pinned 14B–32B Q4_K_M coding model, or a non-LLM symbolic/PyTorch proposer).
- Read only the collision store (at most 50 sampled collision pairs from Design-Train) and the current deficit report Δ_i.
- Emit candidate transforms T_1 … T_B as declarative specs or sandboxed modules to disk (`proposals/gen_G/`).
- Hard unload: drop the LLM process and assert free VRAM ≥ 30 GiB before Phase B.

**Phase B, SLEEP (compile, assay, kernel, train).**
- Run CandidateSandbox (compile, determinism probe, resource cap).
- Run the frozen panel plus new candidate readings on Design-Select, then Eval-Certify.
- Run AssayGate (controls, redundancy, conditional bits, multiplicity ledger).
- Recompute the Loom graph and Lodestar kernel; verify kernel recall ≥ 0.95.
- If the sufficiency gate passes, unlock ME-JEPA / predictor training and calibrate Ward G_τ.

### 3.3 The two-tier gate

Every runtime prediction or decision passes both gates in sequence.

**Tier 1, formal verifier (exact, false-accept rate 0).**
- Provenance and content-address check (`NOT_IN_CORPUS`, `OUT_OF_SCOPE`).
- Schema, finite-value, determinism-probe and unit/type invariants.
- Domain-specific formal checks (in code: syntax/AST validity, type-check, sandboxed test execution).

**Tier 2, empirical scorekeeper (Assay + Ward G_τ).**
- Panel sufficiency check (L_Φ ≥ H(Y), or a calibrated partial-sufficiency tier with explicit Fano / Hellman-Raviv error bounds).
- Per-slot conformal geometric threshold cos(φ_m(ŷ), c_m) ≥ τ_m across ≥ 5 admitted senses, calibrated on ≥ 50 known-bad inputs by a Clopper-Pearson upper bound FAR* ≤ 0.03.

## 4. Domain 1: ShadowBox.v1

### 4.1 Purpose

A zero-contamination, zero-ambiguity synthetic testbed showing the "shadows of one hidden object" dynamic in under 15 minutes on one GPU.

### 4.2 Hidden world and observable shadows

A hidden state Z = (u, v, θ, r) ∈ ℝ⁴ represents a latent dynamical/algebraic object sampled across N = 12,000 atoms, grouped into 1,200 independent trajectories so that no trajectory straddles splits. Each atom emits three shadow modalities X = (X_table, X_text, X_graph):

- **X_table (structured numeric shadow).** Eight columns that appear marginally independent of Y (rotated projections plus nuisance noise, with key components split across coordinates so that I(X_table,j; Y) < 0.01 bits for every single column).
- **X_text (surface text shadow).** Procedural English event descriptions reflecting local state, with deliberate surface aliases and boilerplate templates.
- **X_graph (relational neighbourhood shadow).** Local one-hop incidence counts and structural degrees whose parity or cross-stream invariant joins with X_table to determine Y.

### 4.3 Multi-class anchor budget (Proposition 3 compliance)

A six-class grounded outcome Y ∈ {0, …, 5} (H(Y) = log₂ 6 = 2.585 bits), formed by combining hidden cross-shadow invariants (an algebraic cross-stream parity bit, a conserved geometric phase regime across X_table and X_graph, a semantic condition in X_text), plus a separate decoy subset of 1,000 rows where Y_noise is independent noise (I(X; Y_noise) = 0) to test refusal.

- **Baseline expectation.** Standard frozen text/table embedders read < 0.05 conditional bits on each shadow (L_Φ < 0.15 ≪ 2.585): `INSUFFICIENT`.
- **Invention expectation.** AutoSense discovers the cross-shadow invariants and relational transforms T_1 … T_5, lifting L_Φ ≥ 2.20 bits and shrinking the Lodestar kernel from > 30% to < 10%.

## 5. Domain 2: ME-JEPA-Code.v2

### 5.1 Purpose

Turn the published June 2026 0.46-bit refusal (*Calculus* §5.8; *Bits* §14) into a verifiable, real-world result on Python code changes.

### 5.2 Oracle validity preflight (*Bits* §3.4 and §15)

Raw SWE-bench Lite suffers from weak tests and solution leakage, so no anchor is trusted until audited.

- **Source corpus.** Verified Python issue-patch pairs, expanded with mutated/perturbed failing and passing patch variants per issue, grouped strictly by repository and issue so that no lineage straddles splits.
- **Flakiness check.** Run each base and candidate test suite three times in deterministic Docker containers; reject any task with a non-deterministic exit status (`ORACLE_FLAKY`).
- **Weak-test / mutation check.** Verify that a trivial no-op or single-line mutation fails the suite; reject leaked or trivial tasks (`ORACLE_WEAK_TEST`).
- **Record.** Persist the exact Docker image digest, test exit codes and `oracle_self_consistency = 1.0`.

### 5.3 The Proposition 3 anchor-budget trap

A binary pass/fail anchor has H(Y) ≤ 1.0 bit. By Proposition 3, K ≤ 1 + (H(Y) − I₁)/(δ + w): a 1-bit anchor cannot seat five differentiated senses if the first carries more than 0.60 bits. The solution is a dual anchor.

- **Primary sufficiency anchor Y_diag (diagnostic outcome signature, H ≥ 3.5 bits).** A deterministic, Docker-executed tuple: pass/fail × failure archetype (pass, assertion mismatch, type/attribute error, key/index error, boundary exception, timeout regression) × affected test cluster, giving 12–16 well-populated classes (about 3.5–4.0 bits), plus a patch-to-failing-test identity anchor (log₂ N ≈ 9–11 bits) for high-capacity sense differentiation.
- **Product / decision anchor Y_bin (binary pass/fail, H ≈ 1.0 bit).** Evaluated through the stacked probe once senses are admitted, gating deployment behind Fano and Hellman-Raviv error bounds.

### 5.4 Baseline reproduction and candidate representation space

- **Step 0, baseline lock.** Re-run the nine June form-only syntax sensors (token/AST features, diff size, lexical embeddings) through the exact v2 stacked-posterior / Ross-KSG path and persist the `INSUFFICIENT` baseline (about 0.10–0.46 bits on Y_bin).
- **Allowed raw atom inputs X.** Pre-patch file ASTs, post-patch diff ASTs, the static repository import/call graph, and sandboxed partial execution / static-analysis primitives: symbol reachability from failing test entry points, control-flow branch deltas, type-annotation diffs, exception-handler coverage, variable dataflow/taint slices, and lightweight contrastive encoders trained on Design-Train execution-equivalence clusters.
- **Anti-leakage rule ("no reading the answer sheet").** No candidate transform may inspect held-out test assertion code or the ground-truth patch label. T_k sees only (pre-patch codebase, candidate patch, public failing-test trace before the patch).

## 6. Functional modules

### Module 1: CollisionMiner

- **Input.** Design-Train atoms X, frozen panel readings Φ(X), stacked baseline predictions q₀(Y | Φ(X)), true anchors Y.
- **Behaviour.** Compute per-row log-loss surprise −log₂ q₀(y_i | Φ(x_i)) and nearest-neighbour pairs in Φ-space. Emit collision pairs (x_i, x_j) maximising Φ-similarity subject to y_i ≠ y_j. Emit residual clusters: top-decile high-loss strata grouped by raw metadata. Persist structured collision packets, never exposing Eval-Certify or Sealed-Final.

### Module 2: RepresentationProposer (three tracks)

- **Track A, residual neural head (zero-LLM).** Fits a compact two-layer set-transformer or MLP f_θ(X) → ℝ²⁴ on Design-Train, directly maximising stacked conditional log-loss gain (*Bits* Eq. 34) over the frozen q₀, regularised against redundancy with Φ. Also extracts collision-contrastive embeddings: InfoNCE training that pulls same-Y Φ-neighbours together and pushes colliding opposite-Y Φ-neighbours apart, from raw X only.
- **Track B, symbolic / evolutionary DSL search (zero-LLM, ShadowBox).** Searches typed expression trees over table columns, graph invariants and text tokens (+, −, ×, ÷, mod, xor, dot, cosine, deg, cycle_count, rank, abs_diff).
- **Track C, hash-pinned local coder LLM.** Runs in Wake with an open-weight 14B–32B coding model (SHA-256 weight-pinned, temperature 0.2–0.6, fixed seed). Prompted strictly with (a) the typed input schema of X, (b) 10 sampled CollisionMiner diffs showing where current senses fail, (c) the signature template, and (d) prior rejected candidates and their failure codes from the ledger. Emits B = 32 candidates per generation, at most G = 5 generations (160 candidates).

### Module 3: CandidateSandbox and DeterminismProbe

Every candidate must pass before entering Assay.

- **Static safety and purity.** No network I/O, no filesystem writes, no clock or RNG syscalls, no reading of external ground-truth paths.
- **Resource caps.** At most 250 ms CPU per atom (or bounded batch GPU), at most 512 MiB RAM.
- **Determinism probe.** Run T_k twice on 64 held-out design atoms in separate subprocesses; require byte-identical output (`NONDETERMINISTIC_TRANSFORM` otherwise).
- **Degenerate output.** Refuse constant columns, zero norms, NaN/Inf, or ≥ k exact same-class duplicates (*Bits* §6.3).

Failures are logged as `COMPILE_REJECTED` / `DEGENERATE_OUTPUT` and do not touch evaluation splits.

### Module 4: AssayGate and MultiplicityLedger

**Design-Select screen (Split 1).**
- Pairwise redundancy ρ(T_k, φ_j) against every seated sense by Spearman pair-correlation (≤ 0.6) and centroid NMI (≤ 0.6), plus analytic monotone-twin rejection (raw, log, rank, z-score, min-max).
- Standalone and conditional gain (Ross-KSG with k = 3 and 999 subsamples without replacement, or stacked five-seed cross-fitted posterior gain for multi-dimensional readings).
- Candidates with L_design < δ are logged `PRUNED_IN_DESIGN` and never touch Eval-Certify.

**Eval-Certify certification (Split 2).**
- **Multiplicity budget (*Bits* §11.7).** M is the cumulative count of candidates ever evaluated on Eval-Certify, stored in the append-only ledger, with a pre-allocated maximum M_max = 50 shots. The confidence level is α_adj = 0.05 / M_max = 0.001, one-sided.
- **Control battery, through the exact same code path.**
  - Known-zero: copy, 2× scaling, negation, 45° rotation, sin(3a), independent Gaussian noise. Every lower bound < 0.05 bits.
  - Planted-positive: weak (≈ 0.18 bits) and strong (≈ 2.89 bits) controls must clear 0.05 bits on the lower bound and recover ≥ 50% of the planted signal.
  - Random-lens and label-permutation controls: < 0.05 bits.
  - Direct-description / key fingerprint killer: T_k must add ≥ 0.05 conditional bits beyond a naive exact-key / surface-attribute baseline and hold on held-out lineage groups.

**Admission verdict (*Bits* Eq. 51).**
- `ADMITTED`: gate usable ∧ L_eval(α_adj) ≥ 0.05 ∧ ρ_U ≤ 0.6 ∧ passes the fingerprint check. Freeze and SHA-256 pin T_k into the active panel.
- `NOT_ADMITTED` (`LOW_SIGNAL` / `REDUNDANT`): gate usable ∧ U < 0.05, or ρ_L > 0.6.
- `UNDERPOWERED`: the interval straddles 0.05, or the control battery failed.

### Module 5: LodestarKernelMonitor

- Before generation 0, build the Loom association graph and Lodestar kernel on Design-Train + Design-Select and measure the kernel fraction |K₀|/|D| at held-out recall ≥ 0.95 (Eval-Certify queries).
- After each admitted sense, rebuild the multi-instrument graph and kernel at the same recall gate.
- Record Δ|K|/|D| beside ΔL_Φ in the ledger.

### Module 6: DualGateRunner and SealedTestExecutor

- **Training gate.** Downstream training stays hard-blocked (`ERR_SUFFICIENCY_UNMET`) until there are ≥ 5 admitted senses (D4) and the cumulative chain-rule certificate (*Bits* Prop. 6) clears the sufficiency threshold, or explicitly enters a bounded-error regime with the Fano floor and Hellman-Raviv ceiling printed.
- **Single-use sealed evaluation (`open-sealed-test`).** Verifies the sealed manifest's integrity and that it is unconsumed; evaluates all four arms once on Split 3; persists `sealed_verdict.json` and a Merkle root; flips `sealed_consumed = true` permanently.
- **Runtime dual gate.** Calibrates per-slot τ_m on ≥ 50 known-bad predictions (Design-Select) at FAR* = 0.03. Serves an answer only when both the formal checks and Ward G_τ pass; emits a typed refusal otherwise.

## 7. Storage, typed errors and CLI

### 7.1 RocksDB column families

- `dj_oracle_audits`: Docker digests, 3× repeatability logs, mutation-kill status, `oracle_valid`.
- `dj_collisions`: design-split collision pairs (Φ-similarity, Y₁, Y₂) and residual strata.
- `dj_proposals`: proposer arm, prompt/seed hash, source of T_k, SHA-256 of the compiled module, determinism-probe attestation.
- `dj_assay_ledger`: append-only test-family counter M, every evaluated candidate (win or lose), control outputs, α_adj bounds, kernel shrinkage, typed verdict.
- `dj_sealed_verdicts`: single-write sealed results and the `sealed_consumed` lock.

### 7.2 Typed error and refusal codes (fail-closed)

| Code | Meaning |
|---|---|
| `ERR_SYNTAX_OR_SANDBOX` | Proposal failed compile, purity or resource cap |
| `ERR_NONDETERMINISTIC_TRANSFORM` | Two runs of T_k differed |
| `ERR_FAILED_KNOWN_ZERO` | Estimator or candidate manufactured ≥ 0.05 bits on copy/rotation/noise |
| `ERR_FINGERPRINT_KEY_DETECTED` | Candidate carries 0 bits beyond direct surface attributes, or fails held-out group transfer |
| `ERR_MULTIPLICITY_BUDGET_EXHAUSTED` | Reached M_max = 50 Eval-Certify tests without clearing the gate |
| `ERR_ORACLE_INVALID` | Flaky or weak test suite; refuses to manufacture bits against a bad anchor |
| `ERR_SENSORY_GAP` | Fewer than five admitted senses |
| `ERR_INSUFFICIENT_BITS` | L_Φ < H(Y); returns per-slot deficit Δ_i and Fano / Hellman-Raviv bounds |
| `ERR_SEALED_ALREADY_CONSUMED` | Blocks re-opening Split 3 |

### 7.3 CLI subcommands

```
autosense seal-splits       --dataset <id> --manifest <toml> --out <dir>
autosense audit-oracle      --dataset <id> --docker-repeats 3 --mutation-check
autosense mine-collisions   --dataset <id> --panel <panel_id> --split design-train
autosense propose-wake      --arm <symbolic|residual|local-llm> --model-sha256 <hash> --budget 32
autosense assay-sleep       --dataset <id> --proposals <dir> --eval-budget 50
autosense measure-kernel    --dataset <id> --panel <panel_id> --recall-gate 0.95
autosense train-gated       --dataset <id> --panel <panel_id>   # fails closed if <5 senses or insufficient
autosense open-sealed-test  --dataset <id> --confirm-single-use
autosense verify-fsv        --bundle <dir> --read-only
```

## 8. Experimental matrix and full-state verification

### 8.1 Four-arm comparison (identical on both domains)

- **Arm 1, standalone LLM.** The hash-pinned local model prompted directly with chain-of-thought; no Calyx panel, no bit gate. Measures accuracy, calibration error, and hallucination rate on the unanchored decoy subset.
- **Arm 2, static frozen panel (the June baseline).** Existing pretrained embedders / nine syntax sensors, no invention. Expected to be refused.
- **Arm 3a, zero-LLM AutoSense.** CollisionMiner + Track A + Track B + AssayGate + Lodestar + DualGate.
- **Arm 3b, local-LLM AutoSense.** CollisionMiner + Track C in Wake/Sleep cycles + AssayGate + Lodestar + DualGate.

### 8.2 Mandatory edge-case suite (must pass 100%, non-mutating)

A separate read-only verifier must confirm typed failures without mutating persisted state for at least these ten cases:

1. `propose-wake` given an Eval-Certify or Sealed-Final path → `ERR_SPLIT_ISOLATION_VIOLATION`.
2. `open-sealed-test` run twice → `ERR_SEALED_ALREADY_CONSUMED`.
3. Bypassing `audit-oracle` with a flaky test fixture → `ERR_ORACLE_INVALID`.
4. A non-deterministic candidate (T_k using wall-clock time) → `ERR_NONDETERMINISTIC_TRANSFORM`.
5. A monotone twin (log of an existing sense) → caught analytically (`REDUNDANT_MONOTONE_TWIN`).
6. A 45° rotation of two seated senses → caught by known-zero (< 0.05 bits).
7. A primary-key lookup candidate → `ERR_FINGERPRINT_KEY_DETECTED`.
8. `train-gated` with four admitted senses → `ERR_SENSORY_GAP`.
9. Assay on an ungrounded / blank-source anchor → tagged `PROVISIONAL` and refused admission.
10. Read-only inspection of a nonexistent store returns `db_exists=false` without creating directories.

## 9. Demo console and release deliverable

### 9.1 Three-pane showcase

- **Left, the measurement chain and ledger.** Live store counts, SHA-256 split seals, the multiplicity counter (m/50), and dead or rejected candidates beside admitted senses.
- **Centre, invention and kernel compression.** Cumulative certified conditional bits L_Φ climbing toward H(Y) while the Lodestar kernel fraction shrinks at fixed ≥ 0.95 recall.
- **Right, the two-tier gate output.** Direct answer / formal + Ward proof / honest limits, showing REFUSED (0.46 bits) → SOLVED + VERIFIED → REFUSED (noise / invalid oracle) on the intentional negative probe.

### 9.2 Reproducibility artifact

- A deterministic Docker image and Apptainer `.sif` with pinned `Cargo.lock` and pinned open-weight local-model SHA-256.
- The full ShadowBox.v1 generator seed and the filtered ME-JEPA-Code.v2 manifest.
- Failed candidates and negative runs preserved inside the bundle as first-class audit traces.
- One command, `reproduce.sh verify-autosense`, re-deriving hashes, the ledger chain and the sealed tables.

## 10. Phased delivery (six weeks, one workstation)

| Phase | Milestone and exit gate |
|---|---|
| 1. Isolation and harness | Four-split SHA-256 sealing, the multiplicity counter (M_max = 50), all ten edge cases passing |
| 2. ShadowBox.v1 end to end | Generate the world; show Arm 2 refuses (< 0.05 bits); CollisionMiner + Tracks A/B + AssayGate + Lodestar; clear the sealed split and the decoy refusal |
| 3. Local-LLM Wake/Sleep bridge | The hash-pinned local coder in strict Phase A (unload) → Phase B (sandbox + determinism probe); Arm 3b on ShadowBox.v1 |
| 4. ME-JEPA-Code.v2 oracle and baseline | `audit-oracle` (3× repeatability + mutation filter); build the multi-bit Y_diag anchor; reproduce the June 0.46-bit refusal |
| 5. Automated behavioural invention | The Wake/Sleep loop (AST, call-graph, dataflow, execution-contrastive senses) on design splits; ≥ 5 senses admitted and kernel shrinkage on Eval-Certify |
| 6. Sealed test, dual gate and demo | `open-sealed-test` once across Arms 1/2/3a/3b; Ward G_τ + the formal Docker gate; the three-pane console and the deterministic container release |

## 11. Risk register

| Risk | Severity | Mitigation |
|---|---|---|
| Multiplicity hallucination (testing too many T_k fits noise) | High | Hard cap M_max = 50 on Eval-Certify, Bonferroni α_adj, single-use Sealed-Final |
| Proposer memorisation / benchmark contamination | High | A clean synthetic benchmark, lineage-grouped splits, a hash-pinned small local model |
| Proposition 3 starvation (a 1-bit anchor cannot hold five senses) | High | The multi-class Y_diag (H ≥ 3.5 bits) and an identity capacity anchor beside Y_bin |
| Weak or flaky Docker tests corrupting ground truth | Medium | The mandatory `audit-oracle` preflight before any assay |
| VRAM exhaustion on a 32 GiB card | Medium | Strict Wake/Sleep process separation with an explicit free-memory assertion |
| The local LLM emitting trivial or uncompilable code | Medium | A 14B–32B coder model, the pre-assay sandbox, and the zero-LLM tracks as fallback |

## Pre-registered falsification criteria

This project succeeds only if the sealed split confirms the thesis. It is falsified, and must be reported as a negative result, if:

1. neither Track A/B nor Track C discovers ≥ 5 senses clearing L_eval(α_adj) ≥ 0.05 on ME-JEPA-Code.v2 within M_max = 50 eval shots;
2. admitted senses fail to shrink the Lodestar kernel on Eval-Certify; or
3. Arm 3 fails to beat Arm 1 (standalone local LLM) and Arm 2 (frozen panel) on the untouched Sealed-Final cohort.
