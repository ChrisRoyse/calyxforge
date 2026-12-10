# calyxforge

Calyx-Forge / AutoSense v1.0: a system that tries to invent new "senses"
(representations) for a prediction task it starts out blind to, admits a
candidate only if an audited assay says it carries information, and refuses
to serve an answer when it does not have enough.

Project state lives in GitHub issues: #1 DOCTRINE (operating rules), #2
CONTEXT, #3 DECISIONS (every ruling and departure from the PRD), #4–#9 one
per phase, with predeclarations written before each run and results after.

## What has been measured (as of 2026-12-10)

Two domains were run end to end. Each has a sealed split that was opened once.

**ShadowBox.v1** (synthetic; 2,340 sealed rows, 6 classes)

| arm | senses | accuracy | ECE | certified bits (of 2.573) | served |
|---|---|---|---|---|---|
| Arm 3a, symbolic search | 5 | 1.000 | 0.001 | 2.572 | yes (bounded-error tier) |
| Arm 3b, senses written by a local 7B model | 5 | 0.184 | 0.011 | 0.000 | no |
| Arm 2, frozen embedders | 0 | 0.184 | 0.012 | 0.000 | no |
| Arm 1, the 7B model alone | — | 0.168 | 0.751 | — | ungated |

The runtime guard (Calyx Ward) on Arm 3a accepted 0 of 11,700 wrong labels
and rejected 0 of 2,340 right ones.

**ME-JEPA-Code.v2** (mutants of functions in 10 PyPI packages, judged by
their real test suites; 1,925 sealed rows, 12 classes)

| arm | senses | accuracy | ECE | certified bits (of 3.247) | served |
|---|---|---|---|---|---|
| Arm 3a, static and execution senses | 2 | 0.282 | 0.012 | 0.169 | no |
| Arm 3b, senses written by the 7B model | 3 | 0.187 | 0.008 | 0.000 | no |
| Arm 2, syntax baseline | 0 | 0.287 | 0.016 | 0.173 | no |
| Arm 1, the 7B model alone | — | 0.096 | 0.788 | — | ungated |

## What that does and does not show

- **Shown:** the assay and gates refuse. Blind panels, memorising encoders,
  an overconfident language model and panels that cannot separate the labels
  were all refused or left unserved, on both domains.
- **Not shown:** invention of useful senses on a real task. On code, the
  searched panel is no better than the syntax baseline, and the PRD's
  "at least 5 admitted senses" criterion **failed** (2 and 3; only 1 sense
  carries outcome information). Five learned encoders were tried there and
  none was admitted.
- **Caveat on ShadowBox:** the 5 senses of Arm 3a are deterministic symbolic
  expressions found by a search whose building blocks were written by the
  same author as the data generator. Under the strict rule that only learned
  encoders count as senses, the admitted count is 0 on both domains.

## Who has checked this

Every test, verifier and truth script in this repository was written by the
same author as the code it checks (Claude, working for the owner). One
external review of commit 19cb1a8 found real faults; the triage is in #3
(D18). Nobody independent has re-run anything. Known open weaknesses are
listed at the end of that triage.

## Verifying a finished bundle

Run data is not in the repository (it lives under `var/` on the build host).
With a bundle at `var/`:

    ./reproduce.sh verify-autosense            # read-only; never opens a seal
    ./reproduce.sh verify-autosense --build    # rebuild and run the tests first

This regenerates ShadowBox from its seed, re-derives hashes, the split seal,
the ledger chain, shot counts, panels and the sealed Merkle roots, and runs
16 edge cases that must each end in a named refusal without changing the
bundle. `release/Dockerfile` packages the same thing (CPU only; it does not
build the kernel or Ward features). `release/autosense.def` is an Apptainer
definition that has never been built.

It does **not** re-run the estimators: stored numbers are checked for
integrity, not recomputed.

## Layout

- `crates/autosense` — splits, sealing, role-checked store, ledger, training gate, oracle audit
- `crates/autosense-assay` — conditional-gain and identity estimators, cluster bootstrap
- `crates/autosense-pipeline` — candidates, sleep (screen + certify), control battery, sealed test, runtime gate; `autosense-run`
- `crates/autosense-shadowbox` — the synthetic domain's generator
- `crates/autosense-kernel`, `crates/autosense-ward` — thin wrappers over Calyx's Lodestar kernel and Ward guard (optional features)
- `py/` — ShadowBox Python bridge (frozen panel, learned pair tables, local-model proposer, Arm 1)
- `code/` — code domain: container oracle, mutator, cohort builder, senses, proposers, Arm 1
- `scripts/` — stage scripts, truth scripts, mutation checks, edge cases, console

## Dependencies

Built on `calyx-core`, `calyx-assay`, `calyx-lodestar`, `calyx-paths` and
`calyx-ward` from `ChrisRoyse/Calyx` at a pinned revision. The PRD also named
`calyx-loom` and `calyx-ledger`; this build uses its own nearest-neighbour
graph and hash-chained ledger instead (see #3). The Calyx repository is not
public, so a build needs access to it. This repository has no LICENSE file
yet; that is the owner's decision.
