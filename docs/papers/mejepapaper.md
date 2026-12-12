Dynamic / ME-JEPA
An Audited, Domain-Portable World-Model Runtime
on a Single RTX 5090, with a New Class of Training Data
Chris Royse
Independent Researcher • chrisroyseai@gmail.com
May 2026 • Release candidate mejepa_5090_artifact_v2.0.0_rc1
Zenodo DOI: 10.5281/zenodo.19977981 • Concept DOI: 10.5281/zenodo.19953950
Abstract
Joint-embedding predictive architectures (JEPA) learn to predict latent representations of the future instead of reconstructing
pixels or tokens. Most JEPA work targets representational quality on natural images or video. We ask a different question.
What does it take to make every step of a JEPA runtime physically auditable on a single commodity GPU? Data ingest, panel
materialization, action-conditioned training, planning, surprise recording, and artifact provenance, all of it.
Dynamic / ME-JEPA is one Rust binary that does all of it. A new domain ships only as a TOML manifest. Every operation
writes typed rows into 25 RocksDB column families plus an append-only audit log, and a structurally separate verifier reads
everything back. The same code path runs three domains: counter_world (480 trainable parameters), gridworld_5x5 (16,960),
and a new public-taxonomy career benchmark career_taxonomy.v1 (15,344) that walks the related- occupation graph of
O*NET 30.2 starting from Software Developers 15-1252.00. Five seeds of paper_small_1k (1,000 events each) on an RTX 5090
give career validation cosine 0.905 ± 0.044 (BCa 95% CI 0.861–0.931), test cosine 0.868 ± 0.068, and validation action-contrast
accuracy 0.960 ± 0.043. The negative-action ablation A3 collapses to validation cosine 0.790, exactly as the design predicts
and the verifier confirms.
The second contribution is conceptual. Each immutable bundle produced by the runtime is itself a structured training-data
artifact. Most of its bytes are deterministic functions of a public source ZIP. The small model-output slice is paired with
the observed next-state and with random-init and shuffled-target baselines in the same record. Counterfactual ablations and
failed runs are persisted as first-class records. We argue that bundles form a new class of training data, audited execution
traces with cryptographic provenance, distinct from web text, pure model-generated synthetic data, and rejection-sampled
chain-of-thought, and with a substantially lower recursion-replacement collapse hazard. The v2.0.0-rc1 reproducibility artifact
is a deterministic Docker + Apptainer (SIF) release archive published on Zenodo. Docker tar SHA-256 830304d5...e1940b; SIF
SHA-256 78c87c55...f386bad; release archive mejepa_5090_artifact_v2.0.0_rc1.tar.gz SHA-256 91461515...b1a01; Zenodo
DOI 10.5281/zenodo.19977981.
Keywords. JEPA, world models, auditable ML, reproducibility, training data, model collapse, process supervision, RTX 5090.
1 Introduction
Suppose a paper claims a new latent world-model trains
on a single GPU and beats baselines on a career-domain
task. You try to reproduce it. You download the weights,
hunt down the dataset, spin up a few-machine cluster,
hope your CUDA versions match, and then notice that
the path from raw event → training row → predictor
weights → planning trace → verified output is nowhere
written down as one deterministic pipeline. The model
reruns. The pipeline does not get proven.
That gap is the motivation for this work.
This paper does not propose a new JEPA representation objective. The premise of latent prediction is taken
as established [2, 3, 17]. The question is one level up:
What would it take to make a complete latent
world-model runtime physically auditable endto-end on a single commodity GPU? Data ingest,
multi-instrument latent panel materialization,
action-conditioned training, planning, surprise
recording, and artifact provenance, all auditable.
Dynamic / ME-JEPA is one Rust binary that answers it. Twenty-nine subcommands compose into one
immutable bundle per run. A new domain ships as a
TOML manifest. Twenty-five typed RocksDB column
families plus an append-only audit log capture every persistent state. A structurally separate verifier code path
reads everything back. Three domains are instantiated
by domain pack alone, including a new public-taxonomy
career benchmark grounded in O*NET 30.2 [30]. Five
seeds with bias-corrected and accelerated bootstrap confidence intervals [8] and paired sign-flip permutation tests
give the headline numbers in §8. A deterministically
1
built Docker + Singularity (SIF) artifact ships with full
SHA-256 chains in §9.
The second contribution is conceptual. After running the system, each immutable bundle is itself a small
structured corpus. The deterministic walk over O*NET,
the materialized panels, the audit log, the typed edgecase rows, the ablation rows, and the failed- run records
make a bundle a candidate training-data artifact in its
own right. §7 argues that bundles form a new class of
training data and that this class carries lower recursionreplacement collapse hazard [29] than typical synthetic
data because most of the bytes are deterministic functions of a public source rather than model outputs.
1.1 A Domain-Portable Runtime
The dominant pattern in JEPA papers is a representational claim backed by a custom training stack. Good
for the claim, hard to extend. Each new domain rebuilds
the audit and provenance infrastructure from scratch, if
it builds it at all. The domain-pack abstraction in §3
writes that infrastructure once and reuses it everywhere
a TOML manifest can be written.
1.2 A Public-Taxonomy Career Benchmark
Career data pipelines benefit from provenance recorded
inline, even when the model is small. O*NET 30.2 is
the canonical public occupation taxonomy in the United
States, distributed under CC BY 4.0 with explicit attribution requirements. A benchmark that walks O*NET’s
related-occupation graph deterministically yields a substrate where every generated transition traces back to a
public source row by SHA-256 hash. Section 4 specifies
the benchmark.
1.3 Single-GPU Feasibility
Restricting compute to a single host does two useful
things at once. The “hidden cluster” reproduction barrier
that makes most public ML results expensive to verify
is gone. Training-budget honesty is forced: a five-seed
paper-small ladder, plus container build, plus container
verify, plus manual edge-case audits, fits in roughly two
hours of wall time on the RTX 5090 used here.
1.4 Contributions
In order:
1. A domain-pack-driven JEPA runtime. One Rust
binary runs three domains by TOML manifest alone,
with no domain-specific code branches (§3, App. A).
2. The career_taxonomy.v1 public benchmark. Generated deterministically from O*NET 30.2 starting
at 15-1252.00, with per-edge walk hashes and an
archive preflight (§4).
3. A strict full-state verification protocol. Every claim
in §8 has a corresponding RocksDB row, file SHA256, and decoded readback through a separate code
path (§6).
4. A new training-data class: audited execution traces
with cryptographic provenance. Bundles are structured corpora of deterministic-from-source records,
tiny-model outputs paired with observed targets,
and independent verifier readbacks. Counterfactual
ablations and failed runs are first-class records (§7).
5. Multi-seed paper-small results with BCa CI and
paired permutation tests. Five-seed career validation
cosine 0.905 ± 0.044 with BCa 95% CI [0.861, 0.931];
every cited number reads from a CSV in the verified
release bundle (§8).
6. A meaning-compression layer added in v2.0.0-rc1:
pairwise instrument readings, constellation and
centroid records, a Gτ guard verifier, signal-yield
accounting via the MC-ratio command, pairwise
mutual-information audit outputs, cross-domain
transfer evidence between counter_world and
gridworld_5x5, and a bundle-to-training-corpus
exporter that emits verified (state, action,
expected_persisted_delta, actual_readback,
verifier_status, error_code, remediation) rows
(§3.8).
7. A reproducibility artifact. The v2.0.0-rc1 Docker
plus Apptainer (SIF) release archive with
full SHA-256 chain, published on Zenodo at
doi:10.5281/zenodo.19977981 (§9).
1.5 Scope
The trained models are deliberately small: 480, 16,960,
and 15,344 trainable parameters. The claim being made
here is about verifiability, not scale. Every stage of
a portable JEPA system can be physically verified on
commodity hardware, and the verification itself produces
a structured corpus.
2 Related Work
This work sits at the intersection of four lines of literature.
2.1 Joint-Embedding Predictive Architectures
I-JEPA [2] predicts the representations of target image
blocks from a context block, in a self-distilled latent space.
V-JEPA [3] extends the idea to video by feature prediction, with downstream evaluations showing that latent
prediction recovers strong representations without reconstruction, negatives, or text supervision. The official
Meta / FAIR V-JEPA repository is the reference engineering implementation [20]. LeCun’s "A Path Towards
Autonomous Machine Intelligence" frames the family as
a step toward predictive systems that reason in abstract
representation space [17]. Recent JEPA work continues
to refine the training-stability and modality-coverage
axes: LeWorldModel [19] demonstrates stable end-to-end
JEPA training from raw pixels with a single regularizer,
and VL-JEPA [5] extends the predictive-latent formulation to vision-language with parameter-efficiency gains
over token-space objectives. The Dynamic / ME-JEPA
2
contribution is orthogonal to both. We do not propose a
new representation objective, and instead ask what infrastructure is required to make a complete JEPA runtime
physically auditable end-to-end, including data, training,
planning, and provenance.
The Dynamic / ME-JEPA architectural change is in
how target representations are sourced. Instead of an
exponential-moving- average target encoder, ME-JEPA
uses a panel of frozen, externally-defined per-domain
instruments declared by the domain pack (§3). The
narrower claim is that external frozen targets eliminate
target-encoder collapse but do not eliminate predictor
degeneracy, so VICReg-style diagnostics [4] and explicit
ablations are still required.
Self-supervised pre-cursors that inform the regularization choices: BYOL [11] (asymmetric online/target with
stop-gradient as collapse mitigation) and Contrastive
Predictive Coding [31] (latent forecast objective).
2.2 World Models and Latent Planning
The planning, surprise, and guard plane is informed by
World Models [12], the Dreamer line including DreamerV3 [13], and MuZero [25]. The imagined-rollout idea
conceptually informs the candidate-action planner (§3),
but rollouts are constrained to one step in the present runtime; multi-step (H>1) rollouts are an explicit deferred
axis (§11).
2.3 Generalist and Multi-Modal Architectures
Gato [24] demonstrated multi-modal multi-task multiembodiment tokenized policies; Perceiver IO [14] showed
that one attention-based architecture handles arbitrary
structured inputs and outputs. Dynamic / ME-JEPA
borrows neither as engineering, but inherits the constraint
they imposed: a general-purpose latent runtime must
not hard-code modality. The domain-pack abstraction is
the answer.
2.4 Career and Occupational Taxonomies
The U.S. Department of Labor and Employment Training
Administration’s O*NET database [30] is the canonical
public occupation taxonomy used here, currently at release 30.2, distributed under CC BY 4.0. The European
Skills, Competences, Qualifications and Occupations classification (ESCO) [9] is the EU counterpart and a planned
cross-walk replication source. Recent career-trajectory
dataset papers including KARRIEREWEGE [27] and
JobHop [15] are relevant as future extensions. The only
ingested source in the present runtime is O*NET 30.2.
2.5 Auditable ML Systems
The runtime’s evidence-bundle design is informed by
MLflow Tracking [21] (run, experiment, artifact, metric lineage). The reproducibility ladder follows Docker
reproducible-build guidance [7] and Apptainer SIF-fromdocker-archive guidance [1]: a pinned base image digest,
a deterministic build, a deterministic tar export, and a
container DOI. PyTorch’s reproducibility notes [23] are
inherited as a caveat. Exact GPU result reproducibility across releases or platforms is not guaranteed, so
cross-run comparisons use structural and tolerance checks
rather than byte-equal model-file diffs.
2.6 Synthetic Data, Model Collapse, Process
Supervision
Recent work establishes a non-trivial taxonomy of
training-data classes and their effect on model quality
under recursive training. Shumailov et al. introduced
model collapse: training generative models on recursively
generated data leads to irreversible loss of distribution
tails and eventual convergence to a degenerate distribution [28, 29]. Gerstgrasser et al. [10] subsequently showed
that accumulating real and synthetic data avoids the collapse pattern that replacement triggers. The dangerous
recursion-with-replacement case is distinct from the safer
accumulation case.
In parallel, the highest-quality synthetic reasoning
corpora have moved away from pure LLM generation
toward verifier-grounded data: process supervision and
the PRM800K dataset of step-level labels [18]; codeexecution-grounded supervision [16]; SYNTHETIC-1 [22]
(1.4M verified reasoning traces); and Enigmata [26]. Section 7 extends this taxonomy with a class of training
data the Dynamic / ME-JEPA runtime produces by
construction.
3 The Dynamic / ME-JEPA Runtime
The runtime is a single Rust binary, context-graph, with
the DynamicJEPA subcommand surface listed in §3.6.
The core abstraction is a typed transition over a multiinstrument latent panel:
(st, at, ct, gt) −→ sˆt+1
where st is the panel-encoded state, at is a typed action,
ct is contextual scaffolding, and gt is an optional goal
panel. The target st+1 is the panel produced by frozen,
externally-defined instruments declared by the domain
pack; the trainable predictor Pψ produces sˆt+1.
3.1 Domain Packs
A domain pack is a strict TOML manifest registering
a domain into the DynamicJEPA RocksDB column families. Required fields: [domain], [time],
repeated [[state.fields]], [[action.fields]],
[[outcome.fields]], and [[entity.fields]]. Field kinds
are categorical{variants}, i64{min,max}, f64{min,max},
vector{dim,min,max}, string, and bool. Validation
is strict: out-of-range values, missing required fields,
undeclared categorical variants, and vector dimension
mismatches each produce typed errors with field paths.
There is no fallback or coercion.
Three domain packs ship with the artifact:
counter_world.v1 (480 trainable parameters; sanity
3
domain), gridworld_5x5.v1 (16,960 parameters; compositional next-state prediction), and career_taxonomy.v1
(15,344 parameters at the headline panel; defined in §4).
The full career_taxonomy.v1 TOML is reproduced in
Appendix 13.
3.2 Storage: 25 Typed Column Families plus
Audit Log
DynamicJEPA stores data in a dedicated RocksDB instance with 25 column families, all prefixed dj_*: domain
packs, instrument and adapter registries, raw events, normalized states, actions, outcomes, transitions, adapter
runs, instrument readings, latent panels, bindings, trajectories, dataset shards, training runs, model artifacts,
predictions, skill policies, plan traces, guard decisions,
surprise events, verification runs, and the append-only
audit log.
Every mutating subcommand writes one or more
CFs and always writes a corresponding dj_audit_log
row. Reading a CF back is a separate code path
(inspect-counts, inspect-cf, get-*) that opens the
database read-only and re-decodes the bytes. This keeps
the writer from being the verifier. Read-only opens were
hardened during smoke-B FSV so they cannot accidentally create or repair a missing database.
For a 1,000-event career bundle, the persisted CF row
counts (verified by independent inspect-counts on every
release-C seed bundle) are:
dj_raw_events 1,004
dj_adapter_runs 1,004
dj_normalized_states 1,000
dj_instrument_readings 10,000
dj_latent_panels 1,000
dj_transitions 1,000
dj_outcomes 1,000
dj_dataset_shards 3
dj_training_runs 1
dj_model_artifacts 1
dj_predictions 6
dj_plan_traces 1
dj_guard_decisions 5
dj_verification_runs 1
dj_audit_log 3,019
The four-row delta between dj_raw_events and
dj_normalized_states corresponds to four edge-case
events (missing source manifest, invalid action, wrong
skill-vector dimension, out-of-bounds job zone) that are
intentionally rejected by the adapter.
3.3 Multi-Instrument Latent Panel
For each declared event, the runtime materializes a
LatentPanel whose slots are the outputs of declared instruments. An instrument is a frozen function from a
typed event to a structured feature output (a vector,
scalar, one-hot, or pairwise feature). Career-taxonomy
uses ten instruments at A1: the occupation-cluster onehot, the job-zone scalar, the skill vector, the action-kind
one-hot, the action-effort scalar, the outcome cluster onehot, the next skill vector, plus three pairwise features.
The A2 panel adds a transition-distance instrument (11
slots, input dim 31, target dim 31, latent dim 24); A4
adds occupation-move-pair pairwise features (12 slots,
input dim 51, target dim 51, latent dim 24, 16,688 parameters).
The full ablation panel matrix is in Table 1.
3.4 Predictor and Objective
The predictor Pψ is an MLP over the input-panel representation producing the predicted target panel, sˆt+1 =
Pψ(st, at). Training minimizes a composite loss
Ltotal = αLpanel + βLpairwise + γLaction
+ δLconstellation + εLanti-pole
+ ζLuncertainty + ηLinvariant
implemented inside the
context-graph-dynamicjepa crate’s train_dataset
entrypoint, with weights persisted as part of the modelartifact config so a reviewer can read them back from
dj_model_artifacts. For the present paper-small results
the dominant terms are Lpanel (per-slot MSE/cosine to
the frozen target panel) and Laction (action-conditioning
regularizer); Lpairwise is active only in A4.
3.5 Planning, Guard, and Surprise
dynamicjepa plan enumerates the five candidate actions (skill_gain_adjacent, skill_gain_high_demand,
role_move_near, experience_gain, noop), runs Pψ on
each, evaluates a constellation / anti-pole guard, and
writes one dj_plan_traces row plus five dj_predictions
and five dj_guard_decisions rows. The selected action
is the one whose guarded utility maximizes the domainpack-declared scalar. dynamicjepa record-surprise
compares an observed outcome to the corresponding
prediction; if the surprise exceeds the threshold a
dj_surprise_events row is persisted.
3.6 Subcommand Surface
The DynamicJEPA subcommand surface in v2.0.0-rc1
is 44 commands, grouped in Table 2. The original v1
surface was 29 commands. v2 adds 15: 3 for constellations (build-constellation, list-constellations,
get-constellation), 2 for threshold calibration
(calibrate-threshold, recalibrate-threshold), and single commands for compute-mc-ratio, audit-pairwise-mi,
and cross-domain-transfer, plus five secondary readback and bundle-export commands. The headline
command for paper experiments is research-smoke,
which composes domain registration, ingest, panel
materialization, trajectory and dataset compilation,
training, prediction, planning, ablation runs, edge-case
4
Table 1: Ablation panel matrix for career_taxonomy.v1. All numbers read from
paper_tables/table_ablation_multiseed.csv. “Action” = action conditioning; “Pairwise” = pairwise interaction
features in the panel; “VICReg” = variance/covariance regularization weights non-zero.
Ablation Panel Action Pairwise VICReg Slots Input dim Latent dim Params
A0 taxonomy only yes no yes 8 22 24 14,832
A1 + skill vector yes no yes 10 30 24 15,344
A2 + transition distance yes no yes 11 31 24 15,408
A3 A2, action removed no no yes 11 31 24 15,408
A4 A2 + pairwise yes yes yes 12 51 24 16,688
A5 A2, no VICReg yes no no 11 31 24 15,408
verification, artifact hashing, paper-table generation,
and FSV evidence emission into one immutable bundle.
3.7 Hardware
All experiments run on a single host: an NVIDIA
GeForce RTX 5090 (compute capability 12.0, driver
596.21, 32,607 MiB VRAM, CUDA 13.2 V13.2.78), an
AMD Ryzen 9 9950X3D 16-core CPU with 30 logical
threads and 110 GiB of RAM, on Linux 6.6.87.2 (WSL2).
The Rust toolchain is rustc 1.95.0 / cargo 1.95.0. The file
docs2/systemspecs.md, hashed into every research-smoke
bundle as acdc549a5913c59f46376414c08373a8363d646fd3c36d
1fc6289a193c0e1205, records this environment so reviewers
can verify the host description against the bundle.
3.8 Meaning Compression and Signal-Yield Accounting
v2.0.0-rc1 adds a meaning-compression layer on top of
the v1 runtime. The motivation is that a panel can carry
many slots while expressing little independent signal. v1
measured cosine to a frozen panel; v2 also measures how
many bits of mutually independent typed information a
bundle carries.
Five mechanisms compose this layer.
Pairwise instrument readings. An instrument can
declare a pairwise output that is a function of two
other slots. The pairwise output is persisted in
dj_instrument_readings alongside the unary slots and
is included in the predictor target.
Constellation and centroid records. A constellation is
the set of acceptable predicted next-state panels for a
given state and candidate action. build-constellation
fits the constellation from the deterministic walk and
persists the centroid plus per-slot acceptance bands into
a new column family. calibrate-threshold sweeps a
threshold τ over the constellation and records the verifieraccept rate at each threshold.
Gτ guard verification. At plan time, plan calls the
constellation guard before admitting a candidate action.
The guard scores the predicted panel against the constellation and the centroid; below τ the candidate is rejected
and a typed error is persisted in dj_guard_decisions.
Signal-yield accounting (MC-ratio). compute-mc-ratio
counts total typed signals emitted per bundle and divides by event count. For paper-small bundles the v2 release reports career_taxonomy = 59.069, counter_world
= 7.333, gridworld_5x5 = 10.003 (five-seed mean, std
0; source paper_tables/table_mc_ratio_multiseed.csv).
The diagnostic intent is to detect bundles whose slot
count grew without the typed signal count growing in
step.
Pairwise mutual-information audit. audit-pairwise-mi
computes the pairwise MI matrix between panel slots
and persists three artifacts: pairwise_mi_matrix.csv,
table_pairwise_mi_summary.csv, and a heatmap. The
audit flags slots whose MI with another slot exceeds
a configurable ceiling, indicating a redundant feature
whose contribution to the predictor target is largely
captured by another slot.
A cross-domain transfer pilot (cross-domain-transfer
counter_world → gridworld_5x5) measures how well a
constellation built on one domain transfers to another.
The pilot result is included in v2 bundles as a transfer score row but is not yet promoted to a paper-cited
number.
The bundle-to-training-corpus exporter (also new in
v2) emits one row per verifier event of the form (state,
action, expected_persisted_delta, actual_readback,
verifier_status, error_code, remediation). These
rows form the shape of the audited execution trace
described in §7, exported as CSV for downstream
process-supervision use.
4 The career_taxonomy.v1 Public-Taxonomy
Benchmark
career_taxonomy.v1 is a public benchmark for actionconditioned latent transition prediction over occupational
data. The benchmark is deterministically generated from
the O*NET 30.2 text database under CC BY 4.0.
4.1 Source
The single source is the official O*NET 30.2 text database
from the O*NET Resource Center, fetched once and
verified by SHA-256 b5479271931796b838f7173dc0f673a9ec96
1b7833ac87168fd11e92e7453741. The runtime preflights this
archive on every research-smoke run and fails closed if
any of these invariants fail:
5
Table 2: The 44 DynamicJEPA CLI subcommands in v2.0.0-
rc1 (29 inherited from v1, plus 15 added in v2).
Group Subcommands
Domain pack register-domain,
list-domains, get-domain
Inspection inspect-counts, inspect-cf
Ingest & adapt ingest-event, run-adapter
Panel materialize-panel,
get-panel,
list-instrument-readings,
bind, list-bindings
Trajectory & dataset compile-trajectories,
get-trajectory,
list-trajectories,
compile-dataset,
get-dataset-shard,
inspect-dataset
Train, predict, plan train, get-training-run,
get-artifact, predict,
plan, record-surprise,
get-prediction,
get-plan-trace,
get-surprise
Constellation (v2) build-constellation,
list-constellations,
get-constellation
Calibration (v2) calibrate-threshold,
recalibrate-threshold
Signal yield (v2) compute-mc-ratio,
audit-pairwise-mi,
cross-domain-transfer
Verify per domain verify-counter-world,
verify-gridworld,
verify-career-taxonomy
Research bundle research-smoke, hp-sweep,
multiseed-aggregate
Reference capture-reference,
check-reference,
check-releaseaggregate-reference
• archive entry count = 42, file count = 41;
• root prefix = db_30_2_text/;
• release marker text “O*NET 30.2 Database” present;
• license marker “Creative Commons Attribution 4.0
International License” present;
• per-file row counts: Occupation Data.txt = 1,016,
Job Zones.txt = 923, Skills.txt = 62,580, Related
Occupations.txt = 18,460;
• per-file required header columns present;
• no archive member path may escape the archive
root.
Persisted preflight evidence lives at onet_source_preflight.json
inside every bundle.
4.2 Walk Generator
research-smoke –onet-text-zip ... reads the four required files, selects the core computer-occupation relatedoccupation graph starting at O*NET-SOC 15-1252.00
Software Developers, and walks until the requested number of career events is reached. Of the 1,016 source occupations, 218 are selected; of the related-occupation edges,
330 are selected. For 1,000-event paper-small runs the
generator emits 1,000 events; the same seed-set produces
five different deterministic walks under the same selected
edge set. Each generated event’s source_hash is bound to
the source-ZIP SHA-256, and each transition is recorded
with a per-edge hash in career_taxonomy_onet_walk.csv
(1,001 lines: header plus 1,000 transitions). The first generated rows anchor to Software Developers 15-1252.00
and Database Architects 15-1243.00.
4.3 Schema
State has six required fields: occupation_cluster (categorical: software, data, systems, management), job_zone
(i64, 1≤x≤5), skill_vector (vector[4], 0.0≤xi≤1.0),
experience_years (f64, 0.0≤x≤40.0), wage_band (categorical: low, mid, high), and step_index (time, i64).
Action is one categorical field move taking values skill_gain_adjacent, skill_gain_high_demand,
role_move_near, experience_gain, noop.
Outcome has four required fields: next_occupation_cluster,
next_job_zone, next_skill_vector, and mobility_label
(same, near_transition, far_transition).
The full TOML is reproduced in Appendix 13. The
schema choices are deliberately small (4-D skill vector, 4-
cluster occupation, 5-action discrete space) so the entire
ablation matrix fits in a 1,000-event paper-small bundle
in well under one hour.
4.4 Splits, Provenance, Edge Cases
The 1,000 generated transitions are deterministically split into train = 699, val = 200, test =
100 (read from db_counts_after.json plus the
dj_dataset_shards decoded readback). Splits are
persisted in dj_dataset_shards with leakage checks; no
trajectory or transition appears in more than one shard.
Eleven edge-case rows are generated per bundle and
verified against expected before/after deltas:
Edge case Raw Adp. State Trans. Audit
empty input 0 0 0 0 1
missing source manifest 1 1 0 0 2
invalid action 1 1 0 0 2
wrong skill-vector dim 1 1 0 0 2
out-of-bounds job zone 1 1 0 0 2
plus six CLI-level edge cases (bad ZIP path, missing
–onet-text-zip for paper purpose, custom event count
without ZIP, unsafe ZIP member path, incomplete ZIP
file count, too-small –career-event-count).
4.5 Reusability
The benchmark is the smallest reproducible occupational
substrate that requires only the public O*NET ZIP and
6
a recorded SHA-256. Future work can register an additional domain pack (App. A) without changing the
runtime, the FSV harness, or the reproducibility chain.
5 Experiments
This section enumerates the experimental matrix. Numerical results are in §8 and read directly from CSVs
in the verified release bundle. Every paper-cited number is derived from five real O*NET-backed seeds
{42, 43, 44, 45, 46}, each run as paper_small_1k (1,000
career events) and aggregated through dynamicjepa
multiseed-aggregate with –min-passed 5 and BCa bootstrap (10,000 iterations, seed 20260430, confidence 0.95).
5.1 Experiment A — Runtime Universality
Does the same runtime, storage, trainer, and FSV
harness handle three unrelated domains by domain pack
alone, with no domain- specific code branches? Domains:
counter_world.v1 (480 params), gridworld_5x5.v1
(16,960 params), career_taxonomy.v1 (15,344 params
at A1). Pass requires that all three domains produce a dj_verification_runs row with status passed;
that the same five artifact files are persisted in
dj_model_artifacts for each; that all artifact registry
hashes equal recomputed file hashes; and that the same
research-smoke command produces all three.
5.2 Experiment B — Career Next-State Prediction
Does the trained predictor beat random-init and shuffledtarget baselines on career_taxonomy.v1? Headline metrics in Table 5.
5.3 Experiment C — Action-Conditioned Planning
Do different candidate actions produce different predicted next- state panels, and do guard decisions vary
with predicted utility? research-smoke runs dynamicjepa
plan on a chosen state with the five candidate actions;
five dj_predictions and five dj_guard_decisions rows
are persisted; one dj_plan_traces row records the full
search.
5.4 Experiment D — Ablation Matrix
Six ablations A0–A5 (Table 1). A3 is the negative control for action conditioning: it persists
model.predictor.ignore_action=true in the config;
training and inference zero the action vector rather
than inventing a fallback path. The ablation effective seed is the source-fixture control seed unless
–career-ablation-training-seed is explicitly supplied,
preventing main-seed variation from polluting ablation
comparisons.
5.5 Experiment E — Auditability and Failure
Behavior
Does the system fail closed and leave usable diagnostics for every named edge case? Section 6 catalogs the
data-side and infrastructure-side edges (eleven per career bundle, six aggregate- level, seven release-level). All
emitted typed error codes; none mutated the output
filesystem unless a real bundle was being created.
5.6 Experiment F — Single-GPU Feasibility
Smoke (120 events) wall time is 169,132 ms (∼169 s) for
a full run with 78 commands, 9 verification domains, 11
edge cases, and 6 ablations. A complete five-seed releaseC gate (paper-small seeds + aggregate + container build
+ container verify + manual edges) fits in roughly two
hours.
6 Full-State Verification
Full-state verification (FSV) is the central methodological
contribution: every claim in §8 is paired with a physical
readback from a different code path than the one that
wrote it, and every edge case is verified to fail closed
without mutating the filesystem.
6.1 The FSV Rule
For every operation:
1. Define the source of truth (RocksDB CF rows, file
paths, table rows).
2. Print before counts and state.
3. Execute the trigger command.
4. Re-read the source of truth through a separate code
path (inspect-counts, inspect-cf, get-*, file SHA-256
recomputation).
5. Decode and verify expected values.
6. Run at least three edge cases.
7. Print after counts and state.
8. Write a dated evidence report.
The rule is enforced at three levels: the integration test dynamicjepa_research_smoke_fsv.rs (real
CLI binary, real RocksDB, real O*NET ZIP, real
CUDA training); the local_ci_gate.sh script for tier
A/B/C runs; and manual edge-FSV log files under
tmp/mejepa_local_ci_runs/<run_id>_manual_fsv/ with
before / after state printed to disk.
6.2 The FSV Harnesses
The original FSV-1 through FSV-8 cover the runtime’s v1 stages: domain pack registration; instrument registration; event → panel; binding and trajectory; predictor dataset; predictor training; planning and skill execution; guard and surprise. Each
has a corresponding test in crates/context-graph-cli/-
tests/dynamicjepa_phase{3,4,5,6,7,8}_fsv.rs.
v2 added four additional phases in the same harness style: Phase 7’s tightened model-output gates;
Phase 8’s physical-row FSV that checks RocksDB
row bytes against expected schema-encoded values; Phase 9’s GitHub workflow verification path
7
(dynamicjepa_phase9_fsv.rs); and Phase 12’s MCratio FSV harness (dynamicjepa_phase12_fsv.rs)
that re-derives the MC-ratio readback from
dj_audit_log and dj_instrument_readings alone.
The pairwise-MI audit ships its own Phase 5 FSV
(dynamicjepa_pairwise_mi_phase5_fsv.rs). The full integration suite passes at 10 passed, 0 failed, 190.92 s
on the final release-D rerun for v2.0.0-rc1.
6.3 Edge-Case Catalog
Eleven data-shape and CLI-shape edge-case rows
per career bundle (§4); six aggregate-level edges
(existing output root, count mismatch, duplicate
seed, missing required seed, zero matched bundles,
empty seed-failures table); seven release-level edges
(invalid reference kind, missing aggregate path, numeric
drift, existing release output dir, missing Docker tar,
–require-apptainer without SIF, invalid-SIF-content).
All were manually triggered and produced typed error
codes (VALIDATION, SCHEMA, RELEASE_REFERENCE_MISMATCH,
RELEASE_ARCHIVE_APPTAINER_INSPECT_FAILED, etc.) without mutating the output filesystem.
6.4 Read-Only Inspection Hardening
A subtle defect was found during smoke-B FSV:
inspect-counts and inspect-cf previously used the
standard writer/open path, which would create a
missing RocksDB directory rather than fail. A read-only
inspection tool that creates the source of truth makes
FSV unsound. Fix: the TeleologicalStoreConfig’s
create_missing_column_families flag was added; the
inspection commands now open existing stores only. A
hidden –allow-missing flag exists for explicit beforestate reads on a not-yet-created database, returning
db_exists=false with zero counts and not creating the
directory.
6.5 Hash Reference for the Bundle
The release-C aggregate bundle is the reference for §8.
Critical SHA-256s in Table 3. A reviewer can recompute these locally from the bundle directory and check
equality.
7 Bundles as a Training-Data Class
Up to here this paper has been a verification result. This
section makes a separate claim: the bundles produced
by the runtime are not just a verification artifact. They
are also a structured training- data artifact in their own
right, and the class is genuinely new.
Takeaway
A bundle is mostly deterministic-from-public-source
bytes plus an independent verifier readback. Only
a small slice is model- generated, and that slice is
paired with the deterministic observed target in the
same record. Counterfactual ablations and failed
Table 3: Aggregate bundle file hashes.
File SHA-256 (truncated)
aggregate_manifest.json 734a698c...8670e0
aggregate_fsv_report.json 9b1bc096...b6a9b6
table_prediction_metrics...
.csv
6bd81ee3...02608e7
table_ablation_multiseed.cs
v
1934260c...936c6a9
table_paired_ablation_tests
.csv
26218e97...88d80
table_seed_failures.csv 8c4e8bfb...5ec52d53
multiseed_val_mse_box.svg 69db6c4d...23ed77c
multiseed_paired_delta_fore
st.svg
79f8050a...b04e4
runs are first-class records. The result is a class
of training data distinct from web text, pure synthetic LLM output, and rejection- sampled chain-ofthought, with substantially lower recursion- replacement collapse risk.
7.1 The Synthetic-Data Taxonomy
The current consensus on training-data quality and
model-collapse risk has four operative categories.
1. Real source data: text, images, audio, structured
records captured from human or natural processes.
The substrate against which collapse is measured.
2. Pure model-generated synthetic data: outputs of a
generative model fed back as training data with no external validator. Shumailov et al. [28, 29] showed that
this pattern, under recursive replacement, irreversibly
removes distribution tails.
3. Verifier-grounded synthetic data: model outputs filtered by an external validator (math checker, unit
test, physics envelope, step-level human label). Process supervision and the PRM800K corpus [18], codeexecution-grounded supervision [16], SYNTHETIC-1
[22], and Enigmata [26] sit here.
4. Process-trace data anchored to a deterministic system
over real source: execution traces, code-executiongrounded supervision, world-model rollouts, and other
settings where the bytes of the dataset are deterministic functions of a real source plus a runtime, with
model outputs forming only a small slice of the record
and paired with independent verification.
The collapse-vs-retain distinction matters: Gerstgrasser et al. [10] showed that even with the same generators, accumulating synthetic data alongside real data
avoids the collapse Shumailov demonstrated for replacement. The pattern that breaks generative models is recursive replacement of real distributions by model-induced
distributions, not synthetic data as such.
8
7.2 Anatomy of a Bundle as Training Signal
A research-smoke career bundle decomposes into three
byte-slices with very different provenance.
Slice 1 — Deterministic-from-public-source.
Generated by walking the O*NET 30.2 relatedoccupation graph from 15-1252.00 under a fixed
seed. These records are deterministic functions of
(source_zip_sha256, walk_seed, domain_pack_hash):
dj_raw_events, dj_normalized_states, dj_actions,
dj_outcomes, dj_transitions (1,004 / 1,000 /
1,005 / 1,000 / 1,000 rows for a 1K-event career
bundle); dj_instrument_readings (10,000 rows);
dj_latent_panels (1,000 rows); dj_trajectories,
dj_dataset_shards (with leakage checks). A reviewer
can reproduce these byte-for-byte from the public ZIP
and the published walk seed. This slice carries no model
outputs.
Slice 2 — Tiny-model outputs paired with
observed targets. For each plan invocation:
dj_predictions (6 rows per bundle); dj_plan_traces (1
row, candidate set, predictions per candidate, guard decisions, utility scores, selected action, model artifact SHA256); dj_guard_decisions (5 rows); dj_surprise_events
(0 or 1 row when observed-vs-predicted delta exceeds
threshold). These are model outputs from the 15,344-
parameter predictor. Crucially, every prediction lives
in the same record as the deterministic observed
next-state from Slice 1, plus the random_init_cosine and
shuffled_target_cosine baselines tabulated in §8.
Slice 3 — Independent verifier readbacks.
Persisted through a code path structurally separate
from the writer: dj_verification_runs (1 row per
domain); dj_audit_log (∼3,019 rows for a 1K career
bundle); paper_tables/table_edge_cases.csv (11 typed
(scenario, error_code, field_path, remediation)
records); paper_tables/table_ablation*.csv (6 ablation
rows + paired tests); artifact_hashes.json (registry-vsrecomputed file hashes); onet_source_preflight.json
(per-bundle source-ZIP integrity).
By byte count, Slice 1 ≫ Slice 3 > Slice 2 in a typical
career bundle. Predictions, plans, and guards account
for tens of rows; the deterministic walk records and audit
log account for thousands.
7.3 Properties Relative to Existing Classes
Table 4 compares ME-JEPA bundles to the nearest existing classes. The line item ME-JEPA bundles ̸= rejectionsampled CoT is the most counter-intuitive. Rejection
sampling throws away the negative samples; the data the
next-generation model sees is the validator-passing slice
only, which is precisely how the distribution narrows over
iterations even with a validator. ME-JEPA bundles persist the failures (the seed-43 and seed-45 ablation failures,
the v1.0.0-rc1 missing-binary release-candidate failure,
and the A3 negative-control ablation that deliberately
collapses to validation cosine 0.790). Failures are not
noise. They are the tail of the distribution, preserved by
construction.
7.4 Collapse-Hazard Analysis
For the dangerous sense of model collapse, the Shumailov
/ Curse-of-Recursion phenomenon in which recursively
generated content displaces real source data and the resulting model loses distribution tails, ME-JEPA bundles
have a substantially lower hazard than typical synthetic
data. Three reasons.
Reason 1: Most of the bytes are not modelgenerated. Slice 1 is a deterministic function of the
public O*NET ZIP plus a fixed walk seed. Slice 3 is
a separate verifier’s readback. Only Slice 2 is modelgenerated, and Slice 2 is small. Adding the bundle to a
real-data corpus is closer to adding a structured reference
dataset than to recursive synthesis.
Reason 2: Accumulation, not replacement. The
intended use is to accumulate bundle data alongside existing corpora. Per Gerstgrasser et al. [10], accumulation
does not collapse even with the same generators that
cause collapse under replacement.
Reason 3: Tails are explicitly preserved. The
defining symptom of model collapse is loss of distribution
tails. Bundles preserve tails by three structural mechanisms: failed bundles are preserved alongside passed
runs; eleven edge-case rows per bundle are typed tail-ofdistribution training examples by construction; and the
A3 negative-control ablation forces a low-cosine tail row
into every bundle.
The remaining collapse-hazard slice is Slice 2. Mitigation: every prediction row is paired with the deterministic
observed-next-state from Slice 1 and the random-init /
shuffled-target baselines, so the natural supervised signal
is (state, observed-next-state), with predictions and
guards available as auxiliary process-supervision targets
rather than primary labels.
7.5 What This Data Class Is Useful For
Ranked by where it would be worth investing first:
1. Agentic / tool-use models that operate the
runtime. Plan traces are exactly what an agent
needs to learn the predict → guard → act → log →
audit loop on a typed action space.
2. Process-supervised reasoning anchored to a
verifier. Lightman-style step-by-step supervision [18],
but where the verifier is a separate code path that
physically re-reads the source of truth rather than an
LLM-judge.
3. Audit / FSV-style reasoning. Teaching a model to
always emit before / after counts, cite a SHA-256, and
verify via a structurally separate path. This pattern is
rare in current training corpora and would be valuable
for any system that needs to operate on regulated or
9
Table 4: Properties of ME-JEPA bundles relative to existing training-data classes.
Property Web text Pure synth. CoT SYNTHETIC-1 / PRM800K Code-exec traces World-model rollouts ME-JEPAAnchored to real source yes no partial yes (program) indirect yes (O*NECrypto. provenance rare no no rare no yes, everPer-step verifier no no yes yes no yes (FCounterfactuals first-class no some. no no some. yes (A0Failed runs preserved n/a no no no no yes, by pTyped schema per row no no partial yes yes yes (TORecursion-replace risk n/a high med-low low medium lowauditable data.
4. Error-typing and remediation. The 11 edge-case
rows plus 6 aggregate-level edges plus 7 release-level
edges form a small, high-quality corpus of (scenario,
typed-error, field-path, remediation-string)
quadruples. Almost no public dataset has this shape.
5. Schema and domain-pack composability. TOML
domain packs → typed records → typed errors form
a high- quality corpus for training models that read
schemas and emit valid records.
6. World-model imagination data, scoped. Plan
traces are MuZero / Dreamer-style imagined-rollout
data on a typed action space.
7. Code-execution-grounded supervision over a
domain runtime. In the spirit of [16], but grounding
supervision in runtime operation rather than program
execution.
7.6 What This Data Class Is Not Useful For
A bundle teaches the runtime’s behavior on a bounded
slice of O*NET, not careers in general. Specifically: not
for general world knowledge (218 selected occupations,
4 clusters, 5 actions); not for continuous-time or finegrained temporal dynamics (events are step-indexed integers); not for modalities outside the declared instruments
(no images, audio, or text-token sequences); not for openended generation (everything is typed). A model trained
naively on a bundle as if it were a general-purpose text
corpus will pick up the schema and the runtime’s habits,
which is sometimes useful and sometimes not.
7.7 Naming the Class
The proposed working name is audited execution traces
with cryptographic provenance (or audited execution
traces for short). The defining properties:
Most of the bytes are deterministic functions of
a public source plus a runtime; the small modeloutput slice is paired in the same record with an
independent verifier readback; counterfactuals
and failures are persisted; every record carries
a SHA-256 chain back to the source.
The closest existing class is code-execution-grounded
supervision [16]. ME-JEPA bundles generalize that idea
from program execution to typed domain-pack runtime
execution and add three properties code-execution traces
do not routinely carry: cryptographic provenance to a
public source ZIP, independent verifier readback as a
separate record class, and typed counterfactual ablations
as first-class records.
7.8 Recommendations for Downstream Training
If a future system uses bundles as part of its training
corpus, the following pattern reduces the risk of importing the runtime’s biases while preserving the data class’s
strengths:
1. Treat Slice 1 and Slice 3 as primary signal.
They are the largest, lowest-risk, highest-provenance
portion of the bundle.
2. Treat Slice 2 as process-supervision targets
paired with the observed next-state, not as primary labels. The supervised label for next-state is
the deterministic observed next-state from the same
record; predictions and guards are auxiliary targets
used for process-reward modeling [18].
3. Keep failed bundles in the corpus. They are
precisely the tail-preserving slice that prevents distribution narrowing under the Shumailov pattern.
4. Mix with real corpora rather than replacing.
Per [10], accumulation avoids the collapse pattern that
replacement triggers.
5. Bound the claim to the runtime’s competence.
A model trained on bundle data has learned the runtime’s behavior on the benchmark’s declared schemas.
It has not learned the world the schemas approximate.
The result is a downstream model that has learned to
operate the audit-aware runtime: predict, plan, guard,
log, verify, fail closed, and emit typed errors with field
paths. That skill set is orthogonal to general world
knowledge and currently under-represented in public
training corpora.
8 Results
All numbers in this section read directly from CSVs in
the multi-seed aggregate bundle’s paper_tables/ directory inside the release-C run 20260501T_release_c_gate_v2.
Hand-typed numbers are intentionally absent.
10
8.1 Headline Multi-Seed Prediction Metrics
Five seeds {42, 43, 44, 45, 46} of paper_small_1k. BCa
bootstrap: 10,000 iterations, seed 20260430, confidence
0.95. Career-taxonomy headline:
• Validation cosine = 0.905 ± 0.044, BCa 95% CI
[0.861, 0.931].
• Test cosine = 0.868 ± 0.068, BCa 95% CI
[0.806, 0.912].
• Validation action-contrast accuracy = 0.960 ± 0.043,
BCa 95% CI [0.916, 0.982].
• Random-init cosine = 0.107 ± 0.255, BCa 95% CI
[−0.063, 0.370].
• Shuffled-target cosine = 0.770 ± 0.107, BCa 95% CI
[0.671, 0.838].
The trained predictor’s BCa lower bound for validation
cosine (0.861) exceeds the shuffled-target’s BCa upper
bound (0.838) by 0.023. The two BCa CIs do not overlap.
Random-init’s BCa upper (0.370) is far below the trained
model’s BCa lower (0.861), which is a clean positiveversus-random comparison.
For the two sanity domains: counter_world reaches
validation / test cosine 0.99963 / 0.99916 at 480 trainable
parameters; gridworld_5x5 reaches 0.99473 / 0.99472 at
16,960 parameters with very tight BCa intervals (stddev
< 0.0003 on cosine).
Table 5 reproduces the relevant rows of
table_prediction_metrics_multiseed.csv.
8.2 Multi-Seed Ablation Table
Table 6 shows career-taxonomy A0–A5 across the five
main career seeds. The ablation training seed is fixed at
the source-fixture control seed for A0, A2, A3, A4, A5
(only A1 varies the main career training seed); cross-seed
std for those rows is therefore zero by design, and the
across-ablations comparison is the informative one.
A3 (action removed) is the predicted negative
control. Validation cosine collapses from A2’s 0.951 to
A3’s 0.790; test cosine collapses from 0.897 to 0.654. A3
still passes its gate because the floor target was deliberately set to 0.50 for the no-action ablation, not because
the cosine is high.
A0 (taxonomy only) achieves the highest validation cosine. This is unintuitive at first glance but
consistent with the diagnostic that the bare taxonomy
panel is the easiest-to-fit target manifold (small, low-dim,
mostly categorical). Adding the skill vector (A1) reduces
validation cosine because the 4-D continuous skill vector
is harder to predict than one-hot occupation cluster. A1
is the headline panel because the test-set generalization
gap (test cosine = 0.868) is the most relevant downstream
signal.
A4 (pairwise features added) improves test cosine from A2’s 0.897 to 0.927. That is the largest test-set
gain in the matrix, at the cost of 1,280 additional parameters (16,688 vs 15,408).
A5 (VICReg removed) does not collapse validation cosine (0.915 vs A2’s 0.951) but loses 0.080 on test
cosine (0.816 vs A2’s 0.897). The pattern is the predicted
one: no variance / covariance regularization ⇒ predictor
degeneracy in the generalization gap.
8.3 Paired Sign-Flip Permutation Tests
Source: paper_tables/table_paired_ablation_tests.csv.
Baseline = A0; n = 5; full sign-flip enumeration over
2
5 = 32 sign assignments. The smallest possible
two-sided p at n = 5 is 2/32 = 0.0625, which sits above
the conventional α = 0.05 threshold. Per the protocol,
deltas are reported with BCa CI and explicit sign-flip p
rather than as “significantly different”.
The economically meaningful comparison, A3 vs A0 on
validation cosine, has mean delta −0.18549, BCa CI identically [−0.18549, −0.18549], sign-flip p = 0.0625. The
largest delta in the matrix and the one most directly tied
to the design hypothesis (action conditioning matters).
8.4 Single-GPU Feasibility
Smoke (120 events): wall time 169 s, 78 commands, 9 verification domains, 11 edge cases, 6 ablations. Paper-small
(1,000 events): per-seed runs bounded by training; the
integration FSV suite passes in 190.92 s. Release-C gate
(5 seeds + aggregate + container build + container verify
+ manual edges): ∼2 hours wall time. Peak VRAM is
far below the RTX 5090’s 32 GiB. The trainer’s working
set never exceeds ∼8 GiB during career-taxonomy training. Headline numbers are time- and quality-bound, not
memory-bound.
8.5 Failed Runs as Evidence
The project preserves rather than deletes failed
bundles, so each fixed defect remains traceable.
Examples: 20260430T_paper_small_1k_seed45_v2
(original seed-45 A3 ablation gate failure, before –career-ablation-training-seed separation);
20260430T_paper_small_1k_multiseed_42_46_v3
(first all-pass aggregate attempt that failed
because empty table_seed_failures.csv
was rejected by a generic CSV reader);
20260501T_local_smoke_b_free_gate_v3_hp_sweep_batch_size
(120-event HP sweep proxy that failed at batch_size=32
A2); mejepa_5090_artifact_v1.0.0_rc1 (the v1.0.0-rc1
release-candidate, missing a packaged verifier binary; not
to be confused with the published v2.0.0-rc1 archive).
All preserved intentionally as part of the artifact’s
evidence chain.
9 Reproducibility Artifact
The reproducibility artifact is the canonical mechanism
for a third party to regenerate §8’s numbers from a clean
machine. The current release is v2.0.0-rc1, published on
Zenodo on 2026-05-02 at doi:10.5281/zenodo.19977981
11
Table 5: Multi-seed prediction metrics across three domains. Source: paper_tables/table_prediction_metrics_multiseed.csv.
N=5 seeds; BCa bootstrap 10,000 iters, seed 20260430, confidence 0.95.
Domain Metric Mean Stddev BCa Low BCa High Min Max
career_taxonomy val_latent_mse 0.15221 0.01027 0.14463 0.16088 0.14072 0.16601
career_taxonomy val_latent_cosine 0.90487 0.04364 0.86150 0.93113 0.83555 0.94767
career_taxonomy test_latent_mse 0.26847 0.07205 0.22411 0.34576 0.20173 0.38497
career_taxonomy test_latent_cosine 0.86764 0.06766 0.80630 0.91214 0.77014 0.93346
career_taxonomy val_action_contrast 0.96000 0.04345 0.91600 0.98200 0.89500 1.00000
career_taxonomy random_init_cosine 0.10703 0.25516 -0.06326 0.37000 -0.15406 0.51009
career_taxonomy shuffled_target_cosine 0.77046 0.10672 0.67072 0.83775 0.61607 0.88490
counter_world val_latent_cosine 0.99963 0.00000 0.99963 0.99963 0.99963 0.99963
counter_world test_latent_cosine 0.99916 0.00000 0.99916 0.99916 0.99916 0.99916
counter_world shuffled_target_cosine 0.95389 0.00000 0.95389 0.95389 0.95389 0.95389
gridworld_5x5 val_latent_cosine 0.99473 0.00025 0.99457 0.99497 0.99451 0.99512
gridworld_5x5 test_latent_cosine 0.99472 0.00021 0.99459 0.99495 0.99455 0.99507
gridworld_5x5 shuffled_target_cosine 0.77882 0.01142 0.77001 0.78734 0.76625 0.79514
Table 6: Multi-seed ablation table (career_taxonomy). Source: paper_tables/table_ablation_multiseed.csv. “Val cos.”
= validation cosine; “Test cos.” = test cosine; “Val ACA” = validation action-contrast accuracy.
Ablation Params Val cos. (mean±std) Test cos. (mean±std) Val ACA
A0 (taxonomy only) 14,832 0.97557 ± 0 0.96301 ± 0 1.000 ± 0
A1 (+ skill vector) 15,344 0.90487 ± 0.04364 0.86764 ± 0.06766 0.960 ± 0.04345
A2 (+ transition dist.) 15,408 0.95071 ± 0 0.89696 ± 0 1.000 ± 0
A3 (A2, action removed) 15,408 0.79008 ± 0 0.65359 ± 0 0.985 ± 0
A4 (A2 + pairwise) 16,688 0.94159 ± 0 0.92688 ± 0 1.000 ± 0
A5 (A2, no VICReg) 15,408 0.91483 ± 0 0.81635 ± 0 1.000 ± 0
(concept DOI 10.5281/zenodo.19953950 for cite-allversions).
9.1 The Reviewer Path
tar -xf mejepa_5090_artifact_v2.0.0_rc1.tar.gz
cd mejepa_5090_artifact_v2.0.0_rc1
singularity exec --nv --cleanenv --no-home \
-B "$PWD/bundles/20260502T_release_d_gate_v3_paper_small_m ⌋
ultiseed_aggregate:/work/agg:ro"
\
,→
,→
container/contextgraph-mejepa.sif \
/workspace/reproduce.sh verify-aggregate \
--aggregate /work/agg \
--reference /workspace/reference_release_v2.0.0.json \
--json
The Docker invocation is identical except for docker
load -i container/contextgraph-mejepa.docker.tar followed by docker run –gpus all ... verify-aggregate.
Either invocation should print: { status: ok,
diff_count: 0, manifest: passed, fsv: passed,
passed_count: 5, rows: { ablation_multiseed_rows:
78, paired_ablation_test_rows: 35, prediction_multiseed_rows:
33, seed_failure_rows: 0 } }.
9.2 Container Strategy
Two images, same content, two formats. The Docker image is built on nvidia/cuda:13.2.0-devel-ubuntu24.04
pinned by digest sha256:d266e59b88c295bc5fa0e4ce
f9064eaff84939381b09e2c3d76a5532a303e42d. Determinism is checked with two consecutive docker
buildx build exports using SOURCE_DATE_EPOCH and
type=docker,rewrite-timestamp=true. Both exports
must hash to the same SHA-256. Observed for v2.0.0-
rc1: 830304d56887b54d72c34f51c05176f2c39557e97829468fab37
9f403ae1940b for both image_1.tar and image_2.tar.
The Apptainer SIF is built from the Docker tar via
the docker-archive bootstrap agent [1] and run with
–cleanenv –no-home –nv. Resulting SIF: 3.37 GiB, SHA256 78c87c55406996d711f4ecff7c12fe66610dc8d53110766784cf7
ed80f386bad. The packager refuses to include a supplied
SIF unless singularity inspect, singularity sif list,
and singularity exec ... verify-aggregate all pass.
9.3 Build Determinism
Every Rust dependency is pinned by Cargo.lock; the
CUDA base image is pinned by digest, not tag; the
binary is built on the verified host and copied in (no
apt update && apt install inside the Dockerfile); two
consecutive exports must be byte-identical. There is no
claim of byte-equality across hosts or sm versions: per
[23], GPU training can produce small numeric differences
across releases, platforms, or even reruns on the same
host. The release reference therefore uses a structuralplus-numeric-tolerance schema; cross-run model-weight
bytes are diagnostic evidence, not the pass/fail criterion.
9.4 Artifact Layout
The v2.0.0-rc1 archive layout (top-level, abridged):
README.md, CITATION.cff, LICENSE (PolyForm Noncommercial 1.0.0), THIRD_PARTY_LICENSES/ONET.md,
12
bin/context-graph (e 6 0 1 3 c c b 7 2 e 1 8 7 8 e 6 2 2 9 e 5 e
4 3 c 8 d 3 1 7 b 5 d b 5 c 4 6 b a 7 9 4 b 9 9 b d b b e 9 1 a 9 4 2 5 8 9 4 9 4),
container/ (Docker tar plus SIF plus manifest),
bundles/20260502T_release_d_gate_v3_paper_small_multiseed_aggregate
and bundles/20260502T_release_d_gate_v3_paper_small_seed42,
paper_tables_reference/ (the CSVs cited in §8),
reference_hashes.json, reference_release_v2.0.0.json
(70eebc518feb8786c006cbc02bd4df00bebaa42ac29fdc6998d60da
74acd9b57), reproduce.sh, manifests/ (LDD readback,
SIF inspect, SIF verify), release_manifest.json,
archive_file_hashes.json, build_report.json,
CHANGELOG.md.
Top-level archive hash: 9 1 4 6 1 5 1 5 e 2 9 c 8 5 1 0 1
7 e f 9 b d d 5 f b 5 8 4 e d 6 b c 4 0 4 a b e d c a 5 2 b e 4 b 8 1 0 7 f b 3 d 4 b 1 a 0
1 for mejepa_5090_artifact_v2.0.0_rc1.tar.gz
(7,430,206,664 bytes). Published on Zenodo at
doi:10.5281/zenodo.19977981.
9.5 Reviewer Reproducibility Mapping
Standard reproducibility-checklist questions are pre-filled
from bundle paths: code release (bin/context-graph
+ container/...sif + container/...docker.tar);
hardware (bundles/<seed>/hardware.json); software
(environment.json); seeds (run_manifest.json); hyperparameters (training_metrics.json); datasets
+ licenses (data_manifest.json); compute budget
(run_manifest.json); limitations (§11).
10 Discussion
10.1 What Dynamic / ME-JEPA Demonstrates
• One Rust binary provides the entire surface; new
domains ship as TOML.
• Twenty-five RocksDB column families plus an
append-only audit log capture every persistent state;
readbacks are a separate code path.
• Action-conditioned latent prediction is verifiable endto-end on a single RTX 5090 in under two hours of
wall time.
• Multi-seed BCa CIs and paired sign-flip permutation tests are reported uniformly; every paper-cited
number reads from a CSV in the aggregate bundle,
not a hand-typed cell.
• The runtime fails closed across every named edge
case without mutating the filesystem (§6).
• Each immutable bundle is itself a structured trainingdata artifact (§7). The deterministic walk records
and verifier readbacks dominate the bytes; the small
model-output slice is paired in the same record with
deterministic observed targets and the random-init
/ shuffled-target baselines.
10.2 Failure Modes Observed and Fixed
Each was found through FSV and persisted as a failed
bundle.
1. Seed-45 / Seed-46 A3 ablation gate failure before
–career-ablation-training-seed separation. Fix: ablations stay on the source-fixture control seed unless
explicitly overridden.
2. All-pass aggregate read failure because the empty
table_seed_failures.csv was rejected by a generic
CSV reader. Fix: allow empty rows only for that
table.
3. Inspection commands silently creating missing
RocksDB paths. Fix: read-only opens via
create_missing_column_families = false; hidden
–allow-missing flag for explicit before-state reads.
4. HP sweep batch_size=32 proxy failure at 120 events.
Fix: HP sweeps use the verified 1K real-O*NET scale
and scale epochs across batch-size cells.
5. Ruby host verifier inside CUDA container. Fix:
verifier moved into the compiled Rust CLI
(check-release-aggregate-reference).
6. Container determinism failure on Docker iidfile compare. Fix: gate compares full deterministic Docker
tar exports.
7. Container libcuda.so.1 load failure without –gpus
all. Fix: release-C runs container verification under the NVIDIA container runtime with –gpus all.
8. Stale release reference. Fix: reference recaptured from
a preserved passed five-seed aggregate.
9. v1.0.0-rc1 missing a packaged verifier binary.
Fix: packager requires CONTEXT_GRAPH_BIN and
copies it into bin/context-graph with a recorded
manifests/context_graph_ldd.txt dynamic-link readback. (This is unrelated to the published v2.0.0-rc1
archive, which packages the verifier and was caught
by the v2 packager gate before the v1 fix landed.)
10. SIF passed without runtime verification. Fix:
packager requires singularity inspect –json,
sif list, and exec –nv –cleanenv –no-home ...
verify-aggregate.
11 Limitations
11.1 Modeling
All trained models are tiny: 480, 16,960, and 15,344 trainable parameters. They are sufficient to demonstrate the
runtime and the FSV protocol but are not state-of-the-art
for any task. Only H=1 action-conditioned prediction
is trained; multi-step rollouts are a deferred axis. The
runtime is latent- only; top-k occupation prediction and
skill-vector reconstruction require a decoder that is also a
deferred axis. All numbers come from one RTX 5090 host;
per [23] exact GPU bit-reproducibility across releases or
platforms is not guaranteed, so cross-run comparisons
use tolerance-based comparison.
13
11.2 Statistical
The paired sign-flip permutation test floor at n = 5
is p = 2/32 = 0.0625, above the conventional α = 0.05
threshold. Deltas are therefore reported with BCa CI and
explicit sign-flip p rather than as “significantly different”.
A sample- size increase to n = 6 would lower the floor to
p = 0.03125 and resolve the threshold.
The cross-seed standard deviation for A0, A2, A3,
A4, A5 is zero because the protocol fixes the ablation
training seed at the source-fixture control seed (only A1
varies the main career seed). The cross-seed variance
reported for those rows is therefore non-informative about
generalization; the across-ablations comparison is the
informative one.
A0–A5 are each compared against A0; Ai vs Aj for
i, j ̸= 0 are not multiple-tested. The paper-safe consequence is that no claim is made of “Ai significantly
outperforms Aj ” for i, j ̸= 0.
11.3 Data
O*NET’s coverage reflects U.S. occupational structure;
ESCO cross-walk replication is a deferred axis. The current generator restricts to core computer occupations
rooted at Software Developers 15-1252.00; this is sufficient for the runtime contribution but is not coveragebalanced across O*NET’s 1,016 occupations or across
O*NET’s job-zone distribution.
11.4 Reproducibility
The release reference is host-specific: rerunning it on a
different sm_120 / driver / Cargo.lock may produce a
slightly different reference hash and is correctly rejected
by the gate. Cross-host portability is future work. The
CI gate is local and self-hosted to keep evidence on disk;
a reviewer without RTX 5090 access cannot run the full
release-C gate.
12 Code and Data Availability
The Dynamic / ME-JEPA Rust runtime is currently
maintained as a private codebase. Reviewers and researchers requiring source-level access for verification or
reproduction may request a time-bounded private grant
by writing to the author at chrisroyseai@gmail.com;
reasonable requests from established research institutions
are accommodated.
The canonical reproducible release is the Docker
plus Apptainer artifact described in §9 and §B of
the appendix: a single deterministic Docker tar
(SHA-256 830304d5...e1940b), a single Apptainer
SIF (78c87c55...f386bad), the verified release archive
mejepa_5090_artifact_v2.0.0_rc1.tar.gz (91461515...b
1a01, 7,430,206,664 bytes), and the per-seed bundles
whose SHA-chained contents this paper’s figures and
tables are read directly from. The release archive is
self-contained. A reviewer with an RTX 5090 host
matching the environment fingerprint in §3.7 can
reproduce every headline number from the artifact
alone, without source-code access. The full release
lives at doi:10.5281/zenodo.19977981; the concept DOI
10.5281/zenodo.19953950 resolves to the latest version.
The career-taxonomy data substrate (§4) derives from
O*NET 30.2 [30] under CC BY 4.0; the source ZIP
SHA-256 and per-edge walk hash are recorded in every generated bundle and are therefore deterministically
reproducible from the public source. A public companion implementation that demonstrates the same multiembedder MCP-server architecture in the video understanding domain is available at https://github.com/
ChrisRoyse/clipcannon (5 frozen embedders — SigLIPSO400M, Nomic Embed v1.5, Wav2Vec2-large, WavLMbase-plus-sv, ECAPA-TDNN — BSL 1.1, converting to
Apache 2.0 on 2030-03-31).
The artifact itself is distributed under PolyForm Noncommercial 1.0.0; this license choice is intended to support reproducibility and academic verification while preserving commercial-licensing optionality, and is not intended to discourage research use.
13 Acknowledgments
The author received no external funding for this work
and declares no competing interests.
The runtime builds on prior JEPA work [2, 3, 19, 5]
for the latent-prediction premise; on VICReg [4] for the
variance / covariance regularization; on World Models
[12], Dreamer [13], and MuZero [25] for the planningwith-a- learned-model framing; and on Perceiver IO [14]
and Gato [24] for the generality argument. The careertaxonomy substrate uses O*NET 30.2 [30] under CC
BY 4.0; ESCO [9] is a planned cross-walk source. The
training-data analysis in §7 builds on Shumailov et al.
[28, 29] for the model- collapse phenomenon, Gerstgrasser
et al. [10] for the accumulation-versus- replacement distinction, Lightman et al. [18] for process supervision,
Jung et al. [16] for code-execution-grounded supervision,
and the SYNTHETIC-1 [22] and Enigmata [26] corpora
as reference points. The reproducibility chain follows
Docker reproducible-build guidance [7, 6], Apptainer SIF
documentation [1], and MLflow Tracking [21] artifactlineage patterns. Statistical reporting follows BCa bootstrap [8] and the PyTorch reproducibility caveats [23].
References
[1] Apptainer / SingularityCE Project. Build a
container; appendix (docker-archive bootstrap).
https://apptainer.org/docs/user/main/
build_a_container.html; https://apptainer.
org/docs/user/main/appendix.html, 2025.
[2] Mahmoud Assran, Quentin Duval, Ishan Misra, Piotr Bojanowski, Pascal Vincent, Michael Rabbat,
Yann LeCun, and Nicolas Ballas. Self-supervised
14
learning from images with a joint-embedding predictive architecture. arXiv preprint arXiv:2301.08243,
2023.
[3] Adrien Bardes, Quentin Garrido, Jean Ponce,
Michael Rabbat, Yann LeCun, Mahmoud Assran,
and Nicolas Ballas. Revisiting feature prediction for
learning visual representations from video. arXiv
preprint arXiv:2404.08471, 2024.
[4] Adrien Bardes, Jean Ponce, and Yann LeCun. VICReg: Variance-invariance-covariance regularization for self-supervised learning. arXiv preprint
arXiv:2105.04906, 2022.
[5] Delong Chen, others, and Yann LeCun. VL-JEPA:
Joint embedding predictive architecture for visionlanguage. arXiv preprint arXiv:2512.10942, 2026.
[6] Docker, Inc. Build best practices. https://docs.
docker.com/build/building/best-practices/,
2024.
[7] Docker, Inc. Reproducible builds — GitHub
actions. https://docs.docker.com/build/ci/
github-actions/reproducible-builds/, 2025.
[8] Bradley Efron and Balasubramanian Narasimhan.
The automatic construction of bootstrap confidence
intervals. Journal of Computational and Graphical
Statistics (PMC7958418), 2020.
[9] European Commission, Directorate-General for Employment, Social Affairs and Inclusion. ESCO classification, v1.2.1. https://esco.ec.europa.eu/en/
use-esco/download, 2025.
[10] Matthias Gerstgrasser, Rylan Schaeffer, Apratim
Dey, Rafael Rafailov, Henry Sleight, John Hughes,
Tomasz Korbak, Rajashree Agrawal, Dhruv Pai,
Andrey Gromov, Daniel A. Roberts, Diyi Yang,
David L. Donoho, and Sanmi Koyejo. Is model
collapse inevitable? breaking the curse of recursion
by accumulating real and synthetic data. arXiv
preprint arXiv:2404.01413, 2024.
[11] Jean-Bastien Grill, Florian Strub, Florent Altché,
Corentin Tallec, Pierre H. Richemond, Elena
Buchatskaya, Carl Doersch, Bernardo Avila Pires,
Zhaohan Daniel Guo, Mohammad Gheshlaghi Azar,
Bilal Piot, Koray Kavukcuoglu, Rémi Munos, and
Michal Valko. Bootstrap your own latent: A new
approach to self-supervised learning. arXiv preprint
arXiv:2006.07733, 2020.
[12] David Ha and Jürgen Schmidhuber. World models.
arXiv preprint arXiv:1803.10122, 2018.
[13] Danijar Hafner, Jurgis Pasukonis, Jimmy Ba,
and Timothy Lillicrap. Mastering diverse domains through world models. arXiv preprint
arXiv:2301.04104, 2023.
[14] Andrew Jaegle, Sebastian Borgeaud, Jean-Baptiste
Alayrac, Carl Doersch, Catalin Ionescu, David
Ding, Skanda Koppula, Daniel Zoran, Andrew
Brock, Evan Shelhamer, Olivier Hénaff, Matthew M.
Botvinick, Andrew Zisserman, Oriol Vinyals, and
João Carreira. Perceiver io: A general architecture
for structured inputs and outputs. arXiv preprint
arXiv:2107.14795, 2022.
[15] Iman Johary, Raphael Romero, Alexandru C. Mara,
and Tijl De Bie. JobHop: A large-scale dataset of
career trajectories. arXiv preprint arXiv:2505.07653,
2025.
[16] Dongwon Jung, Wenxuan Zhou, and Muhao Chen.
Code execution as grounded supervision for LLM
reasoning. EMNLP 2025; arXiv:2506.10343, 2025.
[17] Yann LeCun. A path towards autonomous machine intelligence. OpenReview / Meta AI position paper. https://openreview.net/forum?id=
BZ5a1r-kVsf, 2022.
[18] Hunter Lightman, Vineet Kosaraju, Yura Burda,
Harri Edwards, Bowen Baker, Teddy Lee, Jan
Leike, John Schulman, Ilya Sutskever, and Karl
Cobbe. Let’s verify step by step. arXiv preprint
arXiv:2305.20050, 2023.
[19] Lucas Maes, Quentin Le Lidec, Damien Scieur,
Yann LeCun, and Randall Balestriero. LeWorldModel: Stable end-to-end joint-embedding predictive architecture from pixels. arXiv preprint
arXiv:2603.19312, 2026.
[20] Meta AI Research / FAIR. V-jepa: Pytorch code
and models for v-jepa self-supervised learning from
video. https://github.com/facebookresearch/
jepa, 2024.
[21] MLflow Project. MLflow tracking documentation. https://mlflow.org/docs/latest/ml/
tracking/, 2024.
[22] Prime Intellect. SYNTHETIC-1: Scaling distributed synthetic data generation for verified reasoning. https://www.primeintellect.ai/blog/
synthetic-1, 2025.
[23] PyTorch. Reproducibility notes (v2.11).
https://docs.pytorch.org/docs/2.11/notes/
randomness.html, 2026.
15
[24] Scott Reed, Konrad Zolna, Emilio Parisotto, Sergio
Gomez Colmenarejo, Alexander Novikov, Gabriel
Barth-Maron, Mai Gimenez, Yury Sulsky, Jackie
Kay, Jost Tobias Springenberg, Tom Eccles, Jake
Bruce, Ali Razavi, Ashley Edwards, Nicolas Heess,
Yutian Chen, Raia Hadsell, Oriol Vinyals, Mahyar
Bordbar, and Nando de Freitas. A generalist agent.
arXiv preprint arXiv:2205.06175, 2022.
[25] Julian Schrittwieser, Ioannis Antonoglou, Thomas
Hubert, Karen Simonyan, Laurent Sifre, Simon
Schmitt, Arthur Guez, Edward Lockhart, Demis
Hassabis, Thore Graepel, Timothy Lillicrap, and
David Silver. Mastering atari, go, chess and shogi
by planning with a learned model. arXiv preprint
arXiv:1911.08265, 2019.
[26] Seed. Enigmata: Scaling logical reasoning in large
language models with synthetic verifiable puzzles.
https://seed-enigmata.github.io/, 2025.
[27] Elena Senger, Yuri Campbell, Rob van der Goot,
and Barbara Plank. KARRIEREWEGE: A large
scale career path prediction dataset. arXiv preprint
arXiv:2412.14612, 2024.
[28] Ilia Shumailov, Zakhar Shumaylov, Yiren Zhao,
Yarin Gal, Nicolas Papernot, and Ross Anderson. The curse of recursion: Training on generated data makes models forget. arXiv preprint
arXiv:2305.17493, 2023.
[29] Ilia Shumailov, Zakhar Shumaylov, Yiren Zhao,
Nicolas Papernot, Ross Anderson, and Yarin Gal.
AI models collapse when trained on recursively generated data. Nature, 631:755–759, 2024.
[30] U.S. Department of Labor / Employment and Training Administration. O*net 30.2 database. https:
//www.onetcenter.org/database.html; License:
https://www.onetcenter.org/license_db.html;
Text ZIP: https://www.onetcenter.org/dl_
files/database/db_30_2_text.zip, 2026.
[31] Aaron van den Oord, Yazhe Li, and Oriol Vinyals.
Representation learning with contrastive predictive
coding. arXiv preprint arXiv:1807.03748, 2019.
16
Appendix
A. Domain Pack: career_taxonomy.v1
The full career_taxonomy.v1 TOML, verbatim from configs/dynamicjepa/domain_packs/career_taxonomy.v1.toml:
17
[domain]
id = "career_taxonomy"
version = "1.0.0"
title = "Career Taxonomy - Public Occupational Transition Smoke Benchmark"
schema_version = 1
[time]
field = { name = "step_index", kind = "i64", required = true, min = 0, max = 1000000 }
[[state.fields]]
name = "occupation_cluster"
kind = { type = "categorical", variants = ["software", "data", "systems", "management"] }
required = true
[[state.fields]]
name = "job_zone"
kind = { type = "i64" }
required = true
min = 1
max = 5
[[state.fields]]
name = "skill_vector"
kind = { type = "vector", dim = 4 }
required = true
min = 0.0
max = 1.0
[[state.fields]]
name = "experience_years"
kind = { type = "f64" }
required = true
min = 0.0
max = 40.0
[[state.fields]]
name = "wage_band"
kind = { type = "categorical", variants = ["low", "mid", "high"] }
required = true
[[action.fields]]
name = "move"
kind = { type = "categorical", variants =
["skill_gain_adjacent", "skill_gain_high_demand",
"role_move_near", "experience_gain", "noop"] }
required = true
[[outcome.fields]]
name = "next_occupation_cluster"
kind = { type = "categorical", variants =
["software", "data", "systems", "management"] }
required = true
[[outcome.fields]]
name = "next_job_zone"
kind = { type = "i64" }
required = true
min = 1
max = 5
[[outcome.fields]]
name = "next_skill_vector"
kind = { type = "vector", dim = 4 }
required = true
min = 0.0
max = 1.0
[[outcome.fields]]
name = "mobility_label"
kind = { type = "categorical", variants =
["same", "near_transition", "far_transition"] }
required = true
[[entity.fields]]
name = "trajectory_id"
kind = { type = "string" }
required = true
18
B. Hash Reference
• O*NET 30.2 source ZIP
b5479271931796b838f7173dc0f673a9ec961b7833ac87168fd11e92e7453741
• Aggregate aggregate_manifest.json
734a698c7ed946c292cf9005c4083f7205a2a37b271037870418103eb68670e0
• Aggregate aggregate_fsv_report.json
9b1bc096c850fbd87d44447f53d33da58c35cd4337292ffbde82f63cc6b6a9b6
• table_prediction_metrics_multiseed.csv
6bd81ee3b53b90c495263378c492a7fed2b123cbcfd5007ee0a14a99702608e7
• table_ablation_multiseed.csv
1934260ce6d0a39b6d04d0c857e097ff3d19c3e407fca6b00760548e5936c6a9
• table_paired_ablation_tests.csv
26218e9705c2170b25a7251f51234a4fb18b02eed9ab92339189f22a6dd88d80
• table_seed_failures.csv
8c4e8bfb875f646993fb453e8e35203faca6fd99c41373ed8ef1ed455ec52d53
• Docker tar v2.0.0-rc1 (deterministic, two-of-two)
830304d56887b54d72c34f51c05176f2c39557e97829468fab379f403ae1940b
• Apptainer SIF v2.0.0-rc1
78c87c55406996d711f4ecff7c12fe66610dc8d53110766784cf7ed80f386bad
• CUDA base image (pinned by digest)
sha256:d266e59b88c295bc5fa0e4cef9064eaff84939381b09e2c3d76a5532a303e42d
• Release archive mejepa_5090_artifact_v2.0.0_rc1.tar.gz
91461515e29c851017ef9bdd5fb584ed6bc404abedca52be4b8107fb3d4b1a01 (7,430,206,664 bytes)
• bin/context-graph
e6013ccb72e1878e6229e5e43c8d317b5db5c46ba794b99bdbbe91a942589494
• Reference release reference_release_v2.0.0.json
70eebc518feb8786c006cbc02bd4df00bebaa42ac29fdc6998d60da74acd9b57
• Pairwise MI summary table_pairwise_mi_summary.csv
f14f9dd7cc2e8e8b52b3b8d0715fcaa65f86dde6f4d5ad529b615c65beb40e74
• Pairwise MI matrix pairwise_mi_matrix.csv
72aa94f16054aab76e5540cdbe02d6f646ca3b5b7355fc3cd48568eba68b1a4e
• MC-ratio multiseed table table_mc_ratio_multiseed.csv
(sourced from v2 aggregate; row count 6, three domains)
• Host environment fingerprint (docs2/systemspecs.md)
acdc549a5913c59f46376414c08373a8363d646fd3c36d1fc6289a193c0e1205
• Zenodo version DOI: 10.5281/zenodo.19977981
• Zenodo concept DOI (cite-all-versions): 10.5281/zenodo.19953950
C. Glossary
JEPA. Joint-Embedding Predictive Architecture. Predicts target representations rather than reconstructing observations.
ME-JEPA. Multi-Embedder JEPA. Targets are produced by a panel of frozen, externally-defined per-domain
instruments.
Dynamic / ME-JEPA. The runtime in this paper. Adds domain packs, source-of-truth storage, full-state
verification, and audited planning / surprise.
Domain pack. A TOML manifest declaring state schema, action schema, instruments, and panel slots; the only
thing a new domain ships.
FSV. Full-State Verification. Every operation has a separate read path that re-reads the source of truth.
CF. RocksDB column family. The runtime uses 25 DynamicJEPA-prefixed CFs plus the audit log.
BCa bootstrap. Bias-corrected and accelerated bootstrap confidence interval. 10,000 iterations, seed 20260430,
confidence 0.95.
Sign-flip permutation test. Paired-sample non-parametric test with two-sided p obtained by enumerating all 2
n
sign assignments (p = 0.0625 floor at n = 5).
Audited execution traces. The training-data class introduced in §7. Most bytes are deterministic functions of a
public source plus a runtime; the small model-output slice is paired with deterministic observed targets and external
19
baselines; counterfactuals and failures are persisted; every record carries a SHA-256 chain back to source.
Slice 1 / Slice 2 / Slice 3. The three byte-slices of a bundle for training-data purposes (§7): deterministic-fromsource, tiny-model-output paired with observed targets, and independent verifier readbacks, respectively.
Model collapse. The Shumailov-et-al. phenomenon in which recursively-replaced model-generated training data
causes irreversible loss of distribution tails.
Process supervision. Per-step labels for reasoning chains, as opposed to outcome-only labels.
Release v2.0.0-rc1. The Zenodo-published Docker plus SIF release archive at doi:10.5281/zenodo.19977981.
MC-ratio. A signal-yield diagnostic introduced in v2, ratio of total typed signals emitted per bundle to event
count. Career-taxonomy: 59.069; counter_world: 7.333; gridworld_5x5: 10.003 (five-seed mean, std 0). Tracks how
much structured training signal a bundle carries beyond raw event count.
Pairwise MI audit. The v2 mutual-information audit between panel slots, persisted as pairwise_mi_matrix.csv
and table_pairwise_mi_summary.csv in every aggregate. Used to detect feature collinearity and to flag panel slots
that duplicate signal already present elsewhere in the panel.
Constellation guard (Gτ ). A v2 verifier that scores predicted next-state panels against a learned constellation of
acceptable targets. Below threshold τ the guard rejects the candidate action; above threshold the action is admitted
into the plan trace.
20