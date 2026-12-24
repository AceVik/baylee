# Training operations and agent handover

Operational entry point for BayleeAI training. Read [AGENTS.md](../AGENTS.md),
[trained-ai](trained-ai.md), the [research notes](history/2026-12-30-proposals/trained-ai-v5-refactor-training.md)
and the [29 October evidence report](history/trained-ai-v5-rust-refactor-2026-10-29.md)
before changing a contract. This document explains how to continue work; dated
measurements and failed attempts belong in the evidence report and run artifacts.
The [old handover](history/2026-09-30-trainer-handover.md) is not a restart recipe.

**Opus takeover, 30 October:** start with the
[session handover](history/training-opus-handover-2026-10-30.md). The owner
authorized ten simultaneous Terra self-play games through the remaining current
Codex weekly allowance. Its independent Rust supervisor, live status and stop
commands are separate from the deliberately stopped old training controller.

## Trainer runtime: PyTorch 2.15

The current trainer requires `torch>=2.15,<2.16`. `tools/trainer/uv.lock`
pins 2.15.0, including the CUDA 13.2 wheel on Linux, Triton 3.9.0 and the
CUDA 13.2.2 dependency set. Python remains 3.12 or 3.13; the migration was
tested on Python 3.13.15 and an RTX 4070 Ti with driver 595.99.02.
The explicit Linux `cuda-toolkit[curand]` dependency is required: PyTorch 2.15
stopped installing cuRAND, but the native ONNX CUDA provider still links
`libcurand.so.10`. A working Torch CUDA test alone does not check that dependency.
Install from the checkout you intend to use, without changing a sealed run's
environment:

```text
uv sync --locked --project tools/trainer
uv pip check --python tools/trainer/.venv/bin/python
```

The active research checkout uses
`~/Projects/baylee-ai-payment/tools/trainer/.venv/bin/python`.
The old `~/Projects/baylee/tools/trainer/.venv` remains at 2.14.0
because historical immutable manifests seal files under that exact path.
New attempts must name and seal the new environment, worker and lockfile.
Do not substitute it into an old manifest or assume bit-identical optimizer
continuation across PyTorch versions. Recheck the frozen source-probability
audit before using a new runtime for on-policy updates.

The [upstream migration notes](https://github.com/pytorch/pytorch/releases/tag/v2.15.0)
remove Python 3.10 support and require macOS 15 for MPS. The existing project
Python range already satisfies this; macOS/MPS was not tested on this Linux
host. This trainer does not use FSDP2, distributed checkpointing, nested tensor
serialization or NCCL process groups, so their 2.15 breaking changes require
no model conversion. The bounded-depth ONNX exporter explicitly retains
`dynamo=False` and opset 18; its numerical parity tests cover v4 and both v5
relational revisions. Ordinary checkpoint architecture and encoder contracts
remain enforced.

For compiler checks, `TRITON_DEFAULT_FP_FUSION=1` explicitly selects the
Triton 3.9 default rather than adopting its announced future default change.
Run the opt-in `test_compiled_runtime` with `BAYLEE_TEST_COMPILED_CUDA=1`
under the shared GPU lock and a bounded native guard. It compares dynamic
recurrent frames, FP32/BF16 outputs, gradients and SGD updates using the real
regional compiler. AdamW placement and exact same-runtime resume are checked
separately by the existing CUDA tests. These are compatibility checks, not
evidence of faster training or stronger play.

Migration verification on 30 October 2026 is retained under
`~/baylee-data/v5/ops-codex-20261028/torch-215-migration-01a18cc3-f303-76d0-82bd-f4df25dcf719/`:

- CPU discovery: 285 tests, 278 passed and seven expected CUDA opt-in skips,
  including v4/v5 ONNX export parity. The new compiler test was added afterwards.
- The 18 existing selected CUDA tests passed: prefetch lifetime, asynchronous
  snapshots, optimizer placement, FP32/BF16 input offload, exact PPO resume and
  a full-size synthetic backward/AdamW update. The new regional compiler check
  also passed for FP32 and BF16 after correcting its comparison criterion.
- The first compiler check compared AdamW updates on a softmax-invariant shared
  bias. Roundoff near zero was amplified by AdamW's denominator; the same check
  failed on 2.14. Its retained baseline distinguishes that test issue from a
  migration regression. The final compiler check uses SGD and still compares
  every gradient; production AdamW and numerical tolerances were not changed.
- The historical 75,862,632-parameter R6 v5/E7 checkpoint loaded in both runtimes.
  Three synthetic recurrent CPU frames had maximum absolute output difference
  zero. This does not certify cross-version optimizer continuation or all states.
- A PyTorch 2.15 linear export ran through the native Rust ONNX CUDA provider
  with CPU fallback disabled and the new environment's libraries. Its exact
  expected output passed after the explicit cuRAND dependency was installed.
- `uv lock --check` and `uv pip check` passed. All bounded probe processes exited.

## Current operational pointer

Last reviewed: 30 October 2026. Working checkout:
`~/Projects/baylee-ai-payment`, branch
`codex/pytorch-215-migration`, rebased on `origin/main` at `5bae245c0`.
The earlier research changes are already on main. The owner authorized pushing
the PyTorch migration as a PR and continuing Terra replay collection; model
promotion remains separate. Always check actual status before acting on this snapshot.

| Item | Authoritative pointer and interpretation |
| --- | --- |
| Terra collection handover | `~/baylee-data/v5/ops-codex-20261028/active-terra-weekly-queue.json` is published when the new independent queue starts. Follow its root, `queue-status.json`, `quota-latest.json`, `stats.json` and live systemd/process identities. Ten games, Terra low versus Terra low, human house decks, BC demonstrations from both seats. No automatic GPU training, quota-reset restart or promotion. The handover explains how to stop and inspect it |
| Research collection and downstream work | `~/baylee-data/v5/ops-codex-20261028/active-research-collection.json` names `failure-terminal-breadth-continuation-01a18b20-6cb0-713c-af18-0a8d80e1ba10/`, now `complete-reviewed`. All ten continuation cases were recorded. The combined original schedule has 16 assigned attempts: 15 recorded and one retained deadline unknown, with no duplicate or unstarted cases. Outcomes: four natural wins, nine losses, one learner loop, one recorded opponent failure and the deadline unknown. Native conversion/admission now verifies 14 histories, 14,902 frames and 3,479 genuine choices; neither unknown receives targets. No retry/refill or automatic PPO. Follow actual stage receipts before launching anything |
| Current checkpoint phase | `~/baylee-data/v5/ops-codex-20261028/active-training.json` names `research-breadth-export-validation-recovery-01a18bdd-9c30-7bfb-bfc7-d8cb904a8725/validation/execution`, now `complete-reviewed`. Native compatibility validation accepts only the proven legacy E7 default `global_feat_width: 80`; all other config fields, sealed graphs, research-critic semantics and 47 numerical checks passed. Its processes exited and watcher stopped. No Torch/export/optimizer rerun was needed. The preceding breadth update retained eight updates, 465 choices, 2,043 frames and 311 changed tensors, final KL 0.00105115049. Its matched gameplay comparison is complete; no net benefit or promotion is established |
| Completed behavior comparison | `research-breadth-paired-gameplay-01a18bf8-87a9-740e-a8f4-218d44a77c60/reviewed-events/1f92fce8c7a2bee4e4e248e4-operator-review.json` records `complete-reviewed`. All 32 fixed attempts were assigned, 16 per arm. Paired known utility: one better, one worse, nine equal, five unresolved. Eleven of 12 comparable canonical histories differ; all 12 comparable source histories reproduce the original. Source/candidate natural wins are four each, with different outcome denominators. The owned service, groups and watcher are stopped |
| Completed CPU diagnostic | `~/baylee-data/v5/ops-codex-20261028/active-cpu-followup.json` names `research-breadth-source-state-diagnostic-01a18c36-1364-7587-afcb-b0bdae5ea827/`, now `reviewed-complete`. Full source replay passed on 726 choices/2,915 frames, maximum logprob error 0.0000131131. None of the inspected divergence or late loop points was in an update loss window. The candidate remains likely to repeat earlier Fireball proposals on their original histories. No optimizer/gameplay or strength claim; service and watcher stopped |
| Completed performance probe | `~/baylee-data/v5/ops-codex-20261028/active-performance-probe.json` is `complete-reviewed`; its fixed-weight CPU-hint probe performed no updates or model writes |
| Operational decisions | `~/baylee-data/v5/ops-codex-20261028/next-actions.json`; read the newest named experiment and its receipts, rather than historical PID fields elsewhere in that file |
| Evidence root | `~/baylee-data/v5/ops-codex-20261028/refactor-investigations-20261029/` |
| Old continuous BC controller | `baylee-continuous-v5-training.service` intentionally stopped; `stop-complete.json` under the evidence root certifies cleanup. Do not resume this recipe because of a delayed monitor event |
| Preserved interrupted BC state | `preserved-round11-last.pt` and `checkpoint-audit.json` under the evidence root: round 11, step 1800, incomplete round; SHA-256 `ee976bc3e03b783c112a20da6314b5f324dc7527f628e2e8f2a9d51beb2c655c` |
| Current research direction | No demonstrated net gain from the bounded PPO trials. Source-state diagnosis confirms probability shifts at positions absent from the update windows; the old loop is not locally repaired. The owner requests outcome-independent imitation from both winning and losing LLM seats and applied card/mechanic learning. The research plan specifies separate loss5 outcome-weighting, value-gradient and relational-task ablations. New main's cards/mechanics require a separately validated catalog/engine transition; no silent resume or immediate long run. All existing diagnostic cases remain reused training/development material |
| GPU exclusion | `~/baylee-data/v5/experiments/gpu-work.lock`; every CUDA stage, including probes/export, uses this exact shared lock |
| User game service | Preserve the existing gateway on `127.0.0.1:28766`, its agent, engines, live model and active games; training does not require restarting it |
| Quota-limited external collection | The Flash hold/probe is recorded in `next-actions.json`; a clean bounded probe permits technical review, not automatic restart of the large collector |

The completed initial failure-terminal pilot is
`failure-terminal-real-e2e-01a18a9d-d0e0-7db4-b154-2cbae46d83fd/` under the
evidence root. It retains all four fixed known development attempts, with no
refill, holdout, strength claim or promotion. Raw E7/R6 FP32 K2/temperature 0.7
collection stops before House recovery: learner loop has research utility zero
and unknown MTG outcome; opponent failure, operational unknown and cap remain
target-free. The separate worker uses uncentered `A = training_utility - V_source`
with frozen source values and a utility critic, without ordinary outcome labels.
Complete-history replay must meet the unchanged maximum log-probability error
of `0.001` before any update. See the
[separate research path](#separate-failure-terminal-research-path) for contracts
and commands, implemented in `599cfe70a`, `5090f40a1` and `7ba44fc23`. The
[real-data pilot report](history/trained-ai-research-learning-pilot-2026-10-30.md)
records native admission, numerical replay and the accepted bounded update.

The breadth collection reuses the same frozen R6/native runtime, with fresh
opening seeds and 16 distinct adapted train decks. Its eight paired tables are
correlated within each pair; retain all 16 planned attempts, including unknown
and unstarted outcomes. Service `baylee-breadth-01a18b06-collection` has a
2,340-second limit, two CPU equivalents and 20 GiB memory. The durable
`baylee-breadth-01a18b06-collection-watch.timer` observed completion or failure
and was stopped after the reviewed deadline failure.
The actual controller at launch was PID 2442449/start ticks 16553759 on boot
`ebf55ae5-05a2-41fc-a994-e5da27268ced`; recheck identity instead of reusing that
PID. Both preflight loaders and cleanup passed before this single launch.
This CPU collection has no GPU or automatic downstream training stage.
Event `991344e21a106d3a03403769` is handled. Its immutable original denominator
is 16 planned, six assigned, five recorded, one deadline unknown and ten
unstarted. The frozen continuation
`failure-terminal-breadth-continuation-01a18b20-6cb0-713c-af18-0a8d80e1ba10/`
contains only original cases 166–175, with identical seeds/decks/opponents.
Case 165 remains unknown and is not repeated. Combined accounting retains 16
logical attempts, not 26; the earlier snapshot is not overwritten. The
continuation launched once after review of 20,389 input seals and the new
wrapper's final-map CLI check. Its actual controller is PID 2452410/start ticks
16706331 on the same boot; recheck identity before acting. Service
`baylee-breadth-cont-01a18b20-collection` is now inactive and its owned
`-watch.timer` was stopped after review.
Limits are 600 seconds per two-game collection, 660 per outer stage, 3,420 for
the pipeline and 3,480 for the service, with CPU200%/20 GiB and no GPU.
Wrapper commit `8ca6d1b73` adds the explicit `--retain-deadline` option; each
stage requires `collection-accounting.json`. The launch receipt is
`collection-launcher-complete.json`, SHA-256
`752c6a386018687d096b6e3b65b11d5c7906b5c1a5b2b89ef1cb5181a1378a81`.
All five continuation stages completed with `collection_complete=true` and
without retaining another deadline. The pipeline took 1,342.663 seconds.
Event `f3b1a65f5cbc32bc29ca5936` is handled. Combined review SHA-256 is
`15eb8b1b29e2123b703709eda72e0c22c42effb4d285f0a4d3d2f62b9f190a14`;
20,471 input/source seals and all 16 outer/inner guard identities were checked.
Use the eight `source_roots_for_conversion` from that review: original tables
080–082 and continuation tables 083–087. Each native ledger plans two cases;
passing these eight to `--attempt-ledger-runs` preserves exactly 16 attempts.
Do not add the old aggregate's ten unstarted placeholders again. Case 165
remains a deadline unknown; case 170 is a recorded opponent failure. Both
remain target-free. No training or promotion follows automatically.

The next native data pipeline launched once under
`research-breadth-learning-01a18b4c-d87e-7e64-88a4-48a4ef6a508e/`.
Its ready SHA-256 is
`6a047fbc37f9b3f2c5205875a5e08aacccf36ff447c14173d7d34db415b8bde8`,
and pipeline SHA-256 is
`e00722456944f3b3422de34ccf64586f0e439f2647bb720d9266ed7b556f0458`.
The controller at launch was PID 2460615/start ticks 16965668 on the same boot.
Service `baylee-research-breadth-01a18b4c-data` and its `-watch.timer` were
verified active; `convert` was the first observed stage. Conversion, cache
build/verification, native admission and independent verification each have
600 seconds; final strict data validation has 120 seconds. Pipeline/service
limits are 2,700/2,760 seconds, CPU400% and 20 GiB. The final mount map was
tested: frozen inputs are read-only, owned outputs writable, CUDA devices absent.
Original R6 weights and native runtime are reused; the trainer tree is frozen
from commit `1384b8e3d5ca8bd60e22d397adf2156fb8402451`.

Event `ec82f6a7052c2438a3263273` is now handled. That namespace's
`bin/research_breadth_ops verify-data` already passed; do not invoke it again
because it creates an immutable receipt. `data-ready.json` and
`data-verified.json` certify 14 histories, 14,902 frames, 3,479 genuine choices
and 241 U64 segments. Accounting retains 16 planned/assigned, 15 recorded,
one operational unknown and one recorded unknown. Cases 165 and 170 have no
targets. Preparation took 999.800 seconds; all five guards completed and their
owned groups exited. Its service is inactive and owned watcher stopped.
The review rechecked 526 seals. Data-ready SHA-256 is
`b3f16cc8fc362698ade454c26fa8f49a6bf4bd26e3dd419928f2135008284a25`;
data-verified SHA-256 is
`3a6de329087b218b1e330a30204176d88a92c1fcf2964302bcb158537a181429`.
Do not restart the completed data pipeline.
Prepare separate CPU-loader, CUDA-initialization, complete-history replay and
learning phases only from verified actual metadata. The proposed dose is one
epoch as an upper bound, at most eight attempted B4/U64 batches, seed 31431, original R6 and fresh
AdamW, LR `2e-5`, KL `0.02`, FP32/K2/T0.7; the learning worker has a 1,800-second
limit. Before releasing learning, record the exact Torch permutation and
selected segments/actor choices/history/return coverage without changing the
seed to obtain preferred outcomes. Eight B4 batches cover only 32 of the 241
segments, not a full epoch; all 3,479 replayed choices must not be reported as
gradient exposure. The broader dataset and larger dose change
together, so this experiment will not isolate their individual effects.
Keep both unknown cases target-free, measure worker phase timings, stop on a
rejected update and perform matched gameplay before claiming stronger play.

The CPU-loader/dose pipeline has now launched once in
`research-breadth-cpu-preflight-01a18b63-9f3f-750e-8356-deb160cee6d4/`.
Ready SHA-256 is
`93a7a4e650505c086b2d327c014640b77522b42c89038c0b65fab3ffa031e7e7`;
pipeline SHA-256 is
`00d0a39ccb1b8d0f0c4d677f153013a3aa472f575e5c1406f624c6ce2feb72fd`.
It reads the frozen trainer and admitted data from the preceding namespace.
Its actual final mount test imported the Torch CLI successfully, with pinned
venv invocation, native helpers on PATH, read-only inputs, writable owned
outputs and no CUDA devices. Two focused native tests cover malformed boolean
columns and invalid permutations. Independent review checked that the native
segment order and Torch permutation match the frozen worker.

Controller PID 2466542/start ticks 17147023 on the same boot was verified in
the owned service cgroup with exact executable and arguments. Service
`baylee-research-breadth-01a18b63-cpu` and its `-watch.timer` were active;
`loader` was the first observed stage. Bounds are 1,200 seconds for the CPU
loader, 60 for the Torch permutation and 600 for native dose accounting;
pipeline/service limits are 2,100/2,160 seconds with CPU400%/20 GiB.
The tiny Python diagnostic performs Torch `randperm`; Rust validates the
permutation and computes native actor/history/return coverage. Its result is a
maximum proposed dose: an update rejection may stop learning sooner.

This attempt failed before loading the source model or dataset. Calling
`torch.use_deterministic_algorithms(True)` imports Dynamo cache setup even
without compilation; neither `/tmp`, `/var/tmp` nor the frozen working tree
was writable. The loader exited 1 after 11.956 seconds, peak proportional
memory 726.3 MB, with guard cleanup verified. The earlier `--help` import test
did not exercise this initialization path. Preserve this failed namespace;
neither `verify-cpu` nor another `launch-cpu` is appropriate for it.
Failure event `c916ab9f99bdc95025194e75` has been reviewed and deduplicated;
22,225 seals and owned-process cleanup passed, and its watcher is stopped.
A fresh recovery must provide owned writable temporary/cache paths and invoke
the frozen worker's `configure_execution('cpu')` in its final mount preflight.
The helper has no GPU or learning launcher. CUDA initialization,
complete-history probability replay and bounded learning remain subsequent
phases requiring separate reviewed manifests.

The corrected CPU phase completed under
`research-breadth-cpu-recovery-01a18b70-7ab2-76ae-9a06-c06bc2f94018/`.
Ready SHA-256 is
`c7110a2f238c1b7c051b9b1eaa576703d7c933c1ba211119ff8cbb0f70f6dfb0`;
pipeline SHA-256 is
`5722b87a5c81350622e3064d512b380079adbd080bde7faf84dd3bb1c3ce3866`.
The actual initialization and final-mount checks passed; data, math, seed,
trainer and stage/resource limits remain unchanged. Controller PID
2468446/start ticks 17190395 on the same boot was verified with exact
executable, argv and cgroup. Service `baylee-research-breadth-01a18b70-cpu`
and its `-watch.timer` were active; the first observed stage was `loader`.

Event `3c29ba7ce0a3a10539fa3bf2` is handled. Native `verify-cpu` already passed
once; do not repeat it or restart the completed pipeline. The review rechecked
22,251 seals and all four owned identities/groups, and stopped only its owned
watcher after confirming the service/cgroup empty. CPU-verified SHA-256 is
`70ced317769de35a8a1454b18f010821aae05b3dedc5c0a4444e1d61176cbdce`;
operator-review SHA-256 is
`be481094f034e2605f0aa378333fcdd9dbb3a966c83962ab69af7cf9205f5e87`.

`cpu/loader-output/report.json` verifies all 3,479 choices and 14,902 frames.
`cpu/dose-plan.json` fixes 32 segments/2,043 frames/465 choices across 11
histories for the maximum eight updates: 103 choices from natural wins, 351
from natural losses and 11 from the learner loop. It does not count recurrent
prefix reconstruction or whole-collection audits as gradient exposure.
Dose-plan SHA-256 is
`eb56ba5e286506c33f21bd0916b24db56f4526bc5d91497e33c8216180617477`.
No seed tuning or outcome-based selection occurred; cases 165/170 stay
target-free. Planned selected segments are not accepted updates; rejection
may stop learning before all eight batches. The subsequent GPU93 audit below
completed the required numerical replay.

The CPU pipeline took 838.097 seconds. The loader guard took 410.676 seconds;
worker host timings assign 192.547 seconds to native session preparation,
192.494 to final verification and 10.226 to all tensor materialization/checks.
These timings identify native verification as the main measured CPU cost;
they do not identify its internal hashing/parsing/packing costs or predict GPU
throughput. Keep the frozen implementation unchanged for the next comparison.

The next CUDA initialization and full probability-replay pipeline launched once
under `research-breadth-gpu-audit-recovery-01a18b93-5787-7e22-91bc-94beea70c851/`.
Ready SHA-256 is
`507933ea3e9713111982e681a88c257dd9172bd83cfbae322bcb2b5d5e0b1afd`;
pipeline SHA-256 is
`087a51c789d0c872881503162a212e72520c8b2ec5b2b6b9d40ec232612b0f46`.
The final mount check passed with NVIDIA devices accessible, the exact host
GPU-lock inode bound writable, frozen inputs read-only and owned temporary/cache
directories writable. It ran actual frozen CPU initialization without creating
a CUDA context. Three focused Rust tests and an optimized `-D warnings` build
passed. The sealed `research-breadth-gpu-audit-01a18b83-aab1-7e39-9589-1bd4b22c2011/`
predecessor was never launched: review caught a launcher/worker GPU-lock race
and standalone watcher attachment that could overwrite another owner. Preserve
its `superseded-unlaunched.json`. The recovery releases the check lock before
service start, retains canonical ownership through attachment and validates
ownership under lock during standalone attachment.

Actual controller PID 2476327/start ticks 17409017 on boot
`ebf55ae5-05a2-41fc-a994-e5da27268ced` was verified by executable, argv and cgroup.
Service `baylee-research-breadth-01a18b93-audit` and its `-watch.timer` were active;
the first observed stage was `cuda_init`. Stage limits are 60 seconds for CUDA
initialization, 60 for its child/allocator cleanup validation and 1,200 for
complete-history replay. Pipeline/service limits are 1,440/1,500 seconds,
CPU400%/20 GiB host memory and an 11 GiB CUDA allocator cap. Each stage uses
the shared GPU lock. The audit must check all 14 histories/14,902 frames/3,479
choices/241 segments with unchanged FP32/K2/T0.7 and log-probability tolerance
`0.001`. The runtime estimate of roughly 500–650 seconds extrapolates small
earlier measurements and is not a validated scaling law or permission to
extend a deadline automatically.

CUDA initialization and its native validation have now completed in 21.193 and
19.715 seconds, each with exit zero and cleanup verified. The probe confirmed
the canonical `cuda:0` device, exact allocator cap, synchronization and zero
allocated bytes after cleanup. The pipeline advanced to `audit`, with the
owned Python worker observed on the GPU. Event `80ea836edb2356b8b4c7b109` then
reported completion and is now reviewed and deduplicated. Native
`bin/research_gpu_ops verify-gpu-audit` already passed once; do not repeat it
or restart the pipeline. All 14 histories, 14,902 frames, 3,479 choices and
241 segments passed FP32 replay. Maximum log-probability error was
`0.00002288818359375`, below the unchanged `0.001` tolerance. No optimizer
update or model write occurred. GPU-verified SHA-256 is
`f43774692d70a5d6e2d8b357ee35b0244b0ab75fcf7a1843ffb881337e93fcda`;
operator-review SHA-256 is
`6379be65f5dcbd17a67dfb0f2ce0f5262f27bf71eb06aa2322b449fa370b7e59`.
Review rechecked 22,285 seals and five dead owned identities/groups, confirmed
the empty service/cgroup and GPU, and stopped only the owned watcher.

The audit guard took 491.930 seconds; full pipeline time was 561.751 seconds.
Worker host timings assign 81.803 seconds to complete-history replay/target
preparation and 384.041 seconds to native handshake plus final verification.
These are host phase measurements, not synchronized GPU-kernel throughput.
Measure the native phases' internal costs before changing their implementation;
retain fresh final content verification and keep this trial's inputs frozen.

The bounded learning trial launched once under
`research-breadth-update-01a18ba0-5934-762e-961f-48b8a91e6122/` after review of
the frozen Rust controller, prerequisite seals and actual mount/CPU-init test.
Four native tests and optimized `-D warnings` compilation passed. Ready SHA-256:
`7f410e0d7260995c7b73da3d480ef7191db03c8873a5df17a80bef315796735f`;
pipeline SHA-256:
`4be7f7e81bf9cbdad41813d9f372204fb3db089b7a02c62fa2701771cf50139a`.
Controller PID 2480842/start ticks 17525475 on the same boot was verified by
executable, argv and cgroup. Service `baylee-research-breadth-01a18ba0-update`
and its `-watch.timer` were active; the first observed stage was `update`.
The owned Torch child PID 2480931/start ticks 17528919 was observed on the GPU,
with native tensor worker PID 2480966 in the same guarded process group. Both
resolve to the pinned executables; startup logs were empty, with no reported
error. This establishes worker startup, not an accepted optimizer step.

This trial uses original R6 with fresh AdamW, the frozen DATA trainer, FP32/K2/
T0.7, B4/U64, seed 31431, LR `2e-5`, target KL `0.02`, clipping `0.2` and KL
penalty `0.02`. One epoch is an upper bound; at most eight batches are attempted.
The fixed limits are 1,800 seconds for the worker, 1,920 for the pipeline and
1,980 for the service, CPU400%, 20 GiB host memory and an 11 GiB CUDA allocator
cap. The shared GPU lock covers the entire learning stage. The worker repeats
the full probability audit, stops at a rejected transaction, and rolls back to
the original source if the final complete-collection KL gate fails. The 465
choices/2,043 frames are the maximum selected gradient dose, not a completed
epoch or all 3,479 audited choices. Cases 165/170 remain target-free.

Event `eaf79da880f54c32dc9fdf88` is now reviewed and deduplicated. Native
`bin/research_update_ops verify-update` already passed once under canonical and
shared-GPU ownership locks. All eight transactions were accepted and retained;
the final whole-collection KL is `0.0010511504869043218`, below `0.02`, with no
rollback. Reports confirm 465 actor choices/2,043 frames and 311 changed tensors.
The 32 selected segments span 11 histories; no full-epoch claim is made.
Pipeline/guard times were 1,676.101/1,649.388 seconds, within the frozen limits.
Worker host timings assign 1,050.667 seconds to update transactions, 386.549 to
native handshake/final verification and 84.970 to final collection replay.
These are host phase times, not GPU-kernel timings or strength measurements.

Update-verified SHA-256 is
`9b47449b843ead98d2b61f05666da35cfd3a7f079a82c5aa33b69160b0535e1f`;
operator-review SHA-256 is
`7f52ed8e5bb461557fa77922fd46f4cfd11e14ef1d260a8dc7332c6db7278eb6`.
Review rechecked 22,313 seals and three owned identities/groups, confirmed the
empty service/cgroup/GPU and unchanged gateway, and stopped only its watcher.
Do not repeat `verify-update`, `attach-update` or `launch-update` for this
completed namespace. The verifier seals checkpoint bytes and report contracts;
independently inspect tensor/progress semantics with PyTorch before export.
Planned follow-up uses fresh R6/candidate arms on all 16 fixed breadth cases
160–175, including unknown cases, with identical opponents, seeds, focal seats
and deadlines. No automatic export, gameplay, retry or promotion follows.

The reviewed checkpoint phase subsequently launched once in
`research-breadth-checkpoint-gameplay-01a18bc2-a906-7df6-9ea9-679bcbcf5831/`.
Its ready SHA-256 is
`6ad84a219a3747b4fad190fae239c0515a6addd08b318428776dab78ec0b9a83`;
pipeline SHA-256 is
`517a2f9ae8699891b5c14aa752372c9c4eeaba3d6688c9482bbe81f67b24b15f`.
The native launcher rechecked seals and ownership before its single root release.
Actual controller PID 2489514/start ticks 17782606 on the same boot was checked
against executable, arguments and service cgroup. Service
`baylee-research-breadth-01a18bc2-export` and its `-watch.timer` were active,
and `semantic_audit` was the first observed stage. This is a launch snapshot,
not a completion claim.

The independent PyTorch audit checks finite tensors/optimizer state, recursive
equality of `last.pt` and `net.pt`, preserved source/config/catalog, exact research
contract and progress, and the actual changed parameter names. It performs no
model forwards or optimizer steps. CPU export then checks depths 0/1/2/4/8:
15 synthetic checks plus 32 recurrent diagnostic frames, with maximum absolute
error still limited to `0.001`. That fixture is not research training data.
The candidate retains its research-utility critic semantics and is not admitted
as a live win-probability model. All orchestration and verification are Rust;
the small checkpoint inspector is directly associated PyTorch code.

Stage bounds are 180/300/60 seconds for semantic audit/export/native validation;
pipeline/service limits are 660/720 seconds, CPU400% and 20 GiB. The actual mount
test passed with no GPU nodes/context, read-only checkpoints/runtime/fixture and
an owned diagnostic cache. Two native tests and three Torch fixture tests passed.
On terminal success, inspect actual artifacts and run this namespace's
`bin/research_export_ops verify-export` once to create its immutable receipt.
Then review cleanup and close its watcher before preparing/releasing fresh
32-attempt matched gameplay. No executable gameplay manifest exists at this
launch, and no automatic next phase, retry or promotion is enabled.

Event `628be11d178d2c5fffe9c242` closed that export phase as `failed-reviewed`.
Semantic inspection completed in 38.306 seconds and CPU export in 62.684 seconds;
all 47 parity checks passed with maximum error `0.000014901161193847656`.
The final Rust validator alone failed in 12.834 seconds. Its direct JSON config
equality rejected candidate `global_feat_width: 80`, absent in legacy R6 export
metadata. Frozen `model4/config.py` defines the E7 default as integer 80,
`Config5` inherits it, and the exporter serializes the constructed config.
All other compared config/architecture/catalog entries match. Checkpoint audit
also verified raw source/candidate config equality before that serialization.
This is a validator compatibility bug, not a failed gradient update or parity
failure. Do not change the sealed metadata or rerun training/export. A fresh
native-only successor must verify this exact E7 default and otherwise retain
strict config, graph, catalog, research-critic and numerical checks.

The event review rechecked 22,367 seals, all three guard groups and both Torch
children; the service/cgroup is empty, watcher stopped and gateway unchanged.
Operator-review SHA-256:
`630f43bdf775af4ea4e60926e44c5e3ce7cb01c7971f2ab86580f1f302673697`.
The failed namespace never published `export-verified.json`; preserve it and
use a separate validation receipt before gameplay preparation.

The first native successor, `research-breadth-export-validation-01a18bd2-`
`b52e-7cbf-9916-5e38b21666eb/`, stopped before a worker was created:
`job cwd must have a source identity`. Its manifest used the new evidence
directory as cwd, which has no Git identity. Event `e6df042d073e5790f8b86a5c`
is closed as `failed-reviewed`; no validation, Torch or export worker ran.
Do not retry that sealed manifest. A filesystem mapping test alone does not
test the guard's cwd contract: also exercise `git rev-parse HEAD` and
`git diff --binary HEAD` in the serialized cwd under the final mapping.

The corrected native-only namespace is
`research-breadth-export-validation-recovery-01a18bdd-9c30-7bfb-bfc7-d8cb904a8725/`.
It uses the frozen DATA trainer as cwd. Its Git identity matches the prior
successful guard (`a1f8c0da4fba4f5afc4aa10e982777590a0abd51`, empty tracked diff);
the frozen trainer implementation remains commit `1384b8e3d5ca8bd60e22d397adf2156fb8402451`
with its own file seals. Four targeted native tests and the actual final-map
source-identity check passed. Worker/pipeline/service limits stayed 60/120/180
seconds, CPU400%/20 GiB, with no CUDA or Torch execution.

Its native worker completed in 30.054 seconds. `verify-validation` already ran
once and published `validation-verified.json`, SHA-256
`ee647227e949017368538f7df2be38251d468bd2355c1e4f770f09cd6806eb74`.
Ready SHA-256 is
`0dc8139aadc5c79b4d1f7ec0ce838fdfee6c0333e27944a44734d3f53e98657b`;
pipeline SHA-256 is
`06278e8ee248e60b09da8d7f6a4f227074f438c0ba9c50aaaa9e0424a7730100`.
Event `170aa8ff1bb7ed9a2e75b5a5` is reviewed and deduplicated; operator review
SHA-256 is `1ba8743864c950a9dc5f5d43b7b4ae5b514cdd934d3235a4c1c7686134a06a75`.
Review rechecked 22,385 seals, dead owned identities/empty groups and cgroup,
stopped its watcher and confirmed the unchanged user gateway. Do not repeat
the immutable verifier or either launch. The failed predecessor receipts remain
failed; this separate receipt validates the existing graph bytes for the
bounded research comparison, without promotion or live critic certification.

The fresh comparison launched once in
`research-breadth-paired-gameplay-01a18bf8-87a9-740e-a8f4-218d44a77c60/`.
Its ready SHA-256 is
`837f73fd43e29b907e29d9c70910c7be8912d50b360f82c9553b35eb0126fddd`;
pipeline SHA-256 is
`a4764252c9005ceb31d7b68a5560ed3907140c1495848393fa8352f767566dd2`.
Service `baylee-research-breadth-01a18bf8-gameplay` owned controller PID
2500739/start ticks 18063496 on boot
`ebf55ae5-05a2-41fc-a994-e5da27268ced`. Recheck actual identity and state.
Both models use FP32/K2/T0.7 on cases 160–175, with the same seeds and fixed
historical candidate1/original R6 opponents. The original collection is only
reproducibility evidence; it is outside this fresh 32-attempt denominator.
Four zero-deal loaders passed with cleanup verified. The pipeline/service
limits are 4,740/4,800 seconds, CPU200%/20 GiB, and each table has a 240-second
inner guard plus 270-second outer guard. Deadlines remain unknown, without refill.

The launcher initially exited with `No such file or directory` while attaching
the watcher. The service had started successfully at 09:43:19 CET; its
`controller.json` appeared at 09:44:24, about 65 seconds later, exceeding the
attachment's 55-second wait after its own verification. This is an attachment
timeout, not a failed or unstarted experiment. Root rechecked the active unit,
successful launch receipt and controller, then invoked only the existing
`bin/matched_gameplay_ops attach-gameplay`. It verified sealed inputs, exact
identity/executable/argv/cgroup and canonical ownership under locks, armed the
watcher and changed the CPU pointer from `starting` to `running`. The watcher
timer was active and its first check exited zero. Do not launch again because
the launcher itself returned nonzero. Future launchers must account for
manifest-validation time and distinguish attachment failure from launch failure.

Event `1f92fce8c7a2bee4e4e248e4` is now handled as `complete-reviewed`.
`bin/matched_gameplay_ops verify-gameplay` already ran once; do not repeat it.
The immutable `gameplay-verified.json` SHA-256 is
`0c51a9333d9036cce2d410a4ab2d74de8a27565406f89e24a7f2207715a3d331`;
operator review SHA-256 is
`ae54f6bc825ab2c0846ba9ec1eb7f414b449de5d7087d4d43d32fb24c5ca69a8`.
The pipeline completed in 3,466.437 seconds. Review rechecked 20,507 input
seals, 21 outer/16 inner guards, dead identities, empty groups/cgroup and the
unchanged gateway. The owned service and watcher are inactive.

All 32 planned attempts were assigned. Source: four natural wins, six losses,
one learner loop, one recorded opponent failure and four deadline unknowns.
Candidate: four natural wins, eight losses, one recorded opponent failure and
three deadline unknowns. The natural-outcome denominators differ; they are not
unqualified 4/16 win rates. Paired known research utility is one better, one
worse, nine equal and five unresolved. Among ten pairs with natural outcomes
in both arms, each model has four wins/six losses, with two opposite flips.
All 25 indexed records have zero fallback/refused answers. Eleven of 12
comparable canonical sequences differ; all 12 comparable source sequences
exactly reproduce their original histories. Missing records are not evidence
of equal actions.

Case 160 changes loss to win; case 175 changes win to loss. Case 161 leaves
the source loop trajectory at canonical input 173 and eventually loses. Its
research utility stays zero, and early trajectory divergence does not prove
repair at the original failure state. The next bounded diagnostic examines
source-state probabilities, source-frozen advantages, KL and actual training
exposure in these three histories, with each model reconstructing its own
full-history memory. It adds no outcomes, optimizer updates or gameplay.
Original continuation tables had 600-second guards; this comparison used
240 seconds equally in both arms. Preserve all deadline unknowns; do not
refill, retry or mix old completed attempts into the fresh denominator.
The superseded `01a18be4` preparation was never launched. Full evidence is in
the [dated pilot report](history/trained-ai-research-learning-pilot-2026-10-30.md#matched-comparison-results-and-next-diagnostic).

The bounded offline successor is
`research-breadth-source-state-diagnostic-01a18c36-1364-7587-afcb-b0bdae5ea827/`.
It is frozen with ready SHA-256
`572cf674112dc515bf10844a96b062f41c127043775812e8474b7ca4ada9f648` and pipeline
SHA-256 `9b24e50a3ebd15bcacf8dfeb1ddbfb6d6ae1e8a680401c1acad508a1e3a764b4`.
Native fixtures and the actual CPU mount/Torch fixtures passed three tests
each. No source/runtime/model copies or new data admission were required.
Rust reconstructs and byte-compares every selected source frame against the
admitted cache, binds the matched first-divergence alternatives to their actual
source menus, and joins the existing eight-update exposure. Torch compares
both frozen models on the full source histories, including passive frames,
with each model's own recurrent state; it checks every genuine source choice
against the unchanged recorded log-probability tolerance `0.001`.

The prescribed points are the first divergence in each of cases 160/161/175,
the last 16 executed actor choices before case 161's boundary, and any prior
executed choice sharing its authorized view hash. The unexecuted terminal
proposal has no cache decision row and is reported separately, unevaluated.
FP32/K2/T0.7, B4/U64, four CPU threads/one interop thread, no board chunking or
CPU execution hints remain explicit. Mapping/inference/report limits are
300/1,200/60 seconds; pipeline/service limits are 1,680/1,740 seconds with
CPU400%/20 GiB and no exposed GPU devices. No gradients, optimizer, model
writes, sampled actions or gameplay are requested.

Root launched it once after reviewing the final pins and passing mount receipts.
Controller PID 2515555/start ticks 18561265 on boot
`ebf55ae5-05a2-41fc-a994-e5da27268ced` was verified by executable, exact argv
and cgroup. Service `baylee-research-breadth-01a18c36-diagnostic` and its owned
`-watch.timer` were verified active; the first observed stage is `mapping`.
The attachment completed successfully. This certifies startup, not the native
mapping, numerical inference or final result; those require actual receipts.

Read `diagnostic-launch-attempt.json`, `diagnostic-launch-result.json`,
`diagnostic/execution/status.json` and the canonical CPU owner before acting.
The one-shot release is `bin/source_state_ops launch-diagnostic --root-approved
--expected-ready-sha256 <ready SHA>`. An existing launch attempt prevents another
start. Attachment waits up to 180 seconds for initial manifest verification;
`attach-diagnostic` only attaches the existing owned controller and watcher.
This run is now reviewed complete. `verify-diagnostic` already ran successfully;
do not rerun its create-only receipt. `diagnostic-verified.json` has SHA-256
`56e5c55882dda406af3ea8f86a8d080a469bd489b7c0d86741fffc910f8e3687`, and
`diagnostic/report.json` has SHA-256
`4c601a6c0969ea700d12888ccd25c99baaee75a0f4f9f456c74102c0429986df`.
The native verifier checked input/output seals and dead controller/child groups.
The service is inactive; its watcher was stopped. `operator-review.json` and
`ops-codex-20261028/reviews/source-state-summary-01a18c36.json` retain the review.
Delayed terminal events refer to these receipts and must not start a duplicate.
No automatic retry, training or promotion follows.

Source replay covers all 726 choices and 2,915 frames of the three histories.
The eight updates selected no window from case 160 and only frames 320–383
from each of cases 161 and 175. None of the first-divergence or late loop
points was directly in an update loss window. In case 175 the original pass
mass falls from 96.97% to 94.91%, despite its positive source-frozen advantage;
shared-parameter changes elsewhere can affect an untrained position. Earlier
repeated Fireball proposals in case 161 retain approximately 66% probability
on the source histories. The final unexecuted proposal was not evaluated.
These observations neither establish optimal teacher choices nor quantify
causal outcome effects. They favor testing useful supervised decision targets
and actual exposure before spending another long outcome-only training dose.

The completed initial pilot used B2/U32 and eight updates, differentiating only
131 actor choices. Its successor used B4/U64, K2, temperature 0.7, LR `2e-6`,
fresh AdamW from original R6 and one full epoch of the same eight games. All
27 updates were retained, covering 1,575 actor choices and 6,626 learner frames;
the final whole-collection KL was `0.00007969814658532071`. Its frozen manifest
is the authority for limits and source identity. Both candidates' 16-case
comparisons showed no outcome change: each model won 4/16 with the same one
House intervention. The coverage candidate changed four canonical sequences
relative to R6; no strength gain or equivalence is established by eight
repeated development tables. Preparation is not proof of a
running job, accepted updates, full dataset exposure, resource readiness for a
long run, or stronger play. Do not substitute the head-only candidate for its
original R6 source. Keep E9 observation learning and a new failure reward as
separate experiments so the cause of any change can be measured.

## What runs where

All operations that can be Rust are Rust: orchestration, process supervision,
recording/replay, conversion, packing/cache administration, provenance,
admission, metrics, reports, monitoring and publication. Python entry points
below are PyTorch computation and tensor/model adapters only. Do not add a
Python or shell controller, data-preparation helper or monitor. Invoke existing
CLIs directly. New one-off operational logic must also be maintainable Rust.

| Tool | Responsibility |
| --- | --- |
| `train_ops pipeline` | Ordered immutable experiment, input/output seals, per-root controller lock, time/PSS limits, shared GPU stage lock and terminal receipts |
| `train_ops run` | One bounded owned process-group job; has no `--gpu-lock`, so use a pipeline for a CUDA stage |
| `train_ops collect-research`, `finalize-research` | CPU research collector supervision and durable planned/assigned/recorded/unknown counts after verified owned-group cleanup |
| `eval4` | Native CPU/CUDA actor, complete game records and sidecars; ordinary evaluation and on-policy collection are distinct purposes. An evaluation on the GPU runs `MODEL/fp16` when it exists (`--precision float32` keeps FP32); a collection always keeps FP32. Its summary counts rows (`deals`, `net_wins`, ...: one per focal seat) and games (`games`, `game_wins`, `game_draws`, `game_losses`: one per table and side the net controls, the `game` key of each row); in a team format the rows of the net's team are one game, so a team win rate is read from the game counts (`counted_as` names which are which) |
| `eval4 --explore-rules GROUPS --explore-epsilon EPS` | On-policy collection only: at each learner decision the tactical layer with GROUPS (`measured` is the bundle) answers on the same logits; where it differs from the net's sample it is played with probability ε (0 < ε < 1). Steps record π, μ = (1 − ε)·π + ε·1[a = R] and the proposer; `run.json` says `exploration`. Exploration records, outcomes their only labels: `convert4` carries ln μ and refuses every BC conversion of them, admission checks μ against π and ε (§"Rule proposals as exploration (eval4 --explore-rules)" in `docs/trained-ai.md`) |
| `convert4` | Deterministic full replay, versioned observation/target conversion and dataset publication. A record written before the activator boundary (eb40dc593) or the question boundary (c55a8c6eb) is refused by name and stops the run: convert it with the runtime that wrote it (`docs/engine-internals/simulation.md` §"Forking a simulation (training and evaluation)", `docs/history/2026-11-12-engine-records.md` §"The question boundary (c55a8c6eb, a5eb549ca)"). Every mode needs `--train-manifest`: before any replay, a game that seated a deck the manifest puts outside `train` (test, val, holdout2), read by key, cards or near (`baylee_train::decksplit::TrainOnly`), stops the run by name; `meta.json` `train_decks` names the manifest and its hash. The research subcommand is not guarded |
| `manifest_split4` | A read-only copy of a deck manifest with the decks of a list moved to another split and nothing else changed, checked against the original (`decks-20261107c/manifest.v4.holdout2.json`: the 289 train decks r1's lineage never seated, as `holdout2`). eval4 selects any split by name; collections read the copy with `--deck-split train` |
| `llm_collector4 collect --train-manifest`, `--evaluation` | A teacher collection seats only decks the manifest keeps in `train` (by key or cards), or refuses to start, naming them. `--evaluation` seats any deck and marks every request `numbers_only`, which `convert4 --llm-bc` refuses. `league` and `selfplay --decks` refuse a house deck `data/decks/manifest.v4.json` holds out of train |
| `boundary_scan4` | Read-only: per run under `--root`, the games that cross the activator boundary (a loyalty ability, a face-up, a door unlock or a prepared cast), read from their actions |
| `seated_decks4` | Read-only: which decks recorded games seated, by the split a `--manifest` gives them, read from each game's record header and row (eval4, converted language-model and v5 teacher runs; `--summary` for runs that kept only a summary), matched by key, by cards, or `near` by shared distinct cards. `--clean-out` lists the decks no game seated; `--pools-dir` writes manifest copies of them for `eval4 --decks-manifest`. Audit a dataset's lineage with it before calling a split held out |
| `convert4 research` | Separate failure-terminal research features/returns; conversion-only output, rejected by ordinary training/cache/admission |
| `trajectory_cache4` | Native packed trajectory cache, source identities, seals and tensor I/O boundaries; no Python fallback |
| `trajectory_cache4 research-build/research-verify/research-read` | Separate lossless research JSON-frame storage and diagnostic reads; not a tensor cache or PPO admission |
| `research_tensor4` | Strict native research tensor packing, pinned source/cache/conversion verification and dedicated input admission; numerical probability replay remains the Torch worker's separate gate |
| `train_ops admit-policy`, `verify-admission` | Learner-only whole-collection certification and actual-content revalidation before either PPO worker |
| `train5.py` | Supervised v5 PyTorch training; BC labels are imitation, not on-policy returns |
| `train_policy4.py` | Isolated action-head PPO; backbone, thinking, memory and critic remain frozen |
| `train_rl4.py` | Full-model FP32 recurrent PPO, current-policy history reconstruction, transactional KL rollback and strict optimizer continuation |
| `train_rl4.py`, `train_policy4.py --behavior-denominator` | `executed_policy` (the default for ordinary data) or `behavior_mixture`: ln μ of exploration records as the PPO denominator, π still replayed and kept as `executed_policy_lp`. Exploration data must name one; the full-PPO resume contract binds it |
| `train_research_ppo4.py` | Separate PyTorch failure-terminal utility objective, complete-history sampled-probability replay, bounded PPO update and strict research checkpoint/resume contract |
| `probe_recurrent_ppo4.py` | Fixed-weight PyTorch execution comparisons with complete-history parity; opt-in `--cpu-execution-hints --audit-lanes 4 --board-chunks 0` compares host metadata without changing board batches or training defaults |
| `diagnose_recurrent_chunk4.py` | Source-only PyTorch localization of chunk4 numerical differences; successful diagnosis explicitly does not accept the rejected execution variant |
| `export_onnx4.py` | PyTorch export and actual numerical parity for bounded-depth native graphs |
| `paired_eval4`, `summarize_eval4`, `report_experiment4` | Native verified gameplay comparison and reports; `paired_eval4` compares game by game, a team game once however many of its seats eval4 rowed (`evaluation::games`), while `summarize_eval4` bootstraps the rows it is given by table |
| `anomaly4` | Read-only bug harvest from a finished eval4 summary, selfplay/eval4 record directory or ladder4 root: engine refusals, house fallbacks and stalls in the net's seat, answer caps and games with no end, refused search roots, panics in the job's stderr and seat logs, seat timeouts, each with seed, deal, table and seat (and the job's command for one deal); a replay-exact audit of about one finished recorded game in 64 (by seed) with the run's runtime `convert4`, one thread; and for runs with records the counterspell watch (`gamelog4 counters`: the net seat's counterspells, their targets' kind, mana value and owner, and the share on poor targets: own or a teammate's spell, mana value 1 or less; a run above 25% is new). Writes `anomalies-<run>.json` and `.md` beside the result; `--harvest bug-harvest.md` appends the new engine/seat rows. Plays no game |
| `phase_a4 table` | Pairs runs on the same deals: arms of one build and model, `--exports` (only the model differs, seeds pooled per deal), `--builds` (only the evaluator build differs, e.g. a view change); compared game by game, its `games` column a team game once (`deal_rows` keeps the rows). `--by-deck` adds per pilot deck (at a team table every deck of the net's team) and per opponent deck the games, both arms' wins and the difference, largest first, small decks marked (`--small`); `--pilot-deck`/`--opponent-deck` keep one deck's games |
| `phase_a4 diverge` | Two recorded runs of the same deals (`eval4 --record-out DIR --decision-trace`), e.g. normal against `--memory-reset decision`: per deal the first decision of the seat under test whose answers differ, its kind and head and the reference run's logit margin, and a table of kinds by margin |
| `matrix4 plan` | A pipeline plan of evaluation runs from a spec of models × arms × tables × seed sets (`MODEL-ARM-TABLE-SEEDS`); several specs make one plan; runs whose output exists are left out, so a stopped matrix resumes. A block's `pilots` (deck keys) plans an `eval4 --write-deals` stage before its runs, which then play `--only-deals` (`played` sets their time limit); `react` (with `record`) ends the block in one `gamelog4 react` stage |
| `eval4 --deck-schedule`, `--write-deals` | `round-robin` (two seats) seats every deck against every other once per seat over `2n(n−1)` deals; `fixed`, the default and every earlier run's, gives a deck one opponent at an even deck count. `--write-deals FILE --pilot-decks KEYS\|@FILE` writes the deals whose net pilots those decks, from the decks and schedule the same flags select, and exits without playing (`baylee_train::deals4`) |
| `gamelog4 react` | Per game of recorded runs (`--run`/`--summary` pairs, side by side): counter windows, their objects countered or let resolve, what the seat's counters named and how poorly, passes through their attack and end step with a usable instant, instants cast at their end step, discarded or held to the end. A count, not a rule |
| `deck_reactivity4` | Ranks a manifest split's decks by counterspells, instant removal and flash per 60 cards, read from the card DSL (`baylee_train::reactivity`); `--keys-out` (train split only) writes the top keys for oversampling or `--pilot-decks @FILE` |
| `generation4 plan` | A pipeline plan of one expert-iteration generation from a spec: teacher collections, `convert4`, student seeds, exports; stages whose outputs exist are left out |
| `league4 plan` | A pipeline plan of one on-policy RL iteration from a spec: `eval4` on-policy collections (self-play with the current snapshot, historical runs against listed past snapshots, runs against a house profile such as `sharp`), each with deals, first deal seed and policy seed, optionally exploring; then `convert4` and `admit-policy` bound to the snapshot's checkpoint. No learner stage; stages whose outputs exist are left out |
| `ladder4 --keep-decks`, `--deck-root` | The ladder seat on the decks an `eval4` summary accepted, read from a `manifest.v4.json`: the seat path checked against the evaluator on one deck pool. A gateway admits 30 new guests per address a day and a ladder game signs in two: run more than 15 games as chunks on fresh gateway processes. An arm's mode `measured` plays what `seat4` plays by default (`baylee_train_ops::measured`: K=2, the 18-group bundle); `tactical` is the layer with no group |
| `eval4 --house-as-seat` | The house chairs answer as the ladder's `house:<level>` does (`baylee-seat --mind house`): from a socket's view, the note beside the question and the seat's own deck list (`baylee_ai::noted::answer_as_seated`), which since 10.11.2026 gives the in-process chair's answers; before, from the view alone. The opponent of a `ladder4` house rung, in the evaluator; the summary's `against` reads `seat:<level>`, so it never pairs with the in-process house. Numbers only, `--no-baseline` |
| `rating4 --spec SPEC --out TABLE.json` | One Bradley-Terry/Elo scale (`400 log10` odds) for every player: `eval4` summaries and `ladder4` roots (clean games), each input's two players named in a JSON spec with the anchor held (`sharp-2026-11` = 1000), the unfair players listed, an input's `assumption` and `first_of` candidates (the first that exists is read: a main-runtime run replaces its stand-in, never adds to it; two inputs of one pair with the same game — seed, table, side and decks — are refused, so a rerun counts once and another deck pool from the same first seed counts as its own games); one table per format, a team game counted once however many of its seats eval4 rowed. Per player a rating, 95 % bootstrap intervals by deal and by deck, the games behind it, the games that link it to the anchor (thin under `--thin-link-games`, default 200), the players every path runs through and the assumptions it rests on; per pair the observed score against the implied one. Writes JSON and markdown (`docs/trained-ai.md` §"One rating scale"); the campaign's spec and tables are `v6t-campaign/rating/spec.json` and `rating.{json,md}` |
| `eval4 --memory-reset decision\|turn`, `--decision-trace` | A measurement of the recurrent memory H: the seat under test forgets it before every view's observation update (`decision`) or before each turn's first view (`turn`); the explicit observation ledger stays. Evaluation only; `run.json` and the summary name it, `phase_a4 table` pools only runs that forget alike, `convert4` refuses the records. `--decision-trace` writes `RECORD_OUT/decisions.jsonl` for `phase_a4 diverge` |
| `watch_run4`, `monitor_ops4` | Durable terminal-event observation; neither starts a controller. `watch_run4` no longer delivers a wake to a chat (its `codex queue` helper is gone, owner, 08.12.2026) |
| `stop_job4` | Identity-bound stop of a native guard supervisor and verification that owned descendants exited |
| `seat4`, `publish_live_model4`, `live_play_maintenance4` | Live preview, verified development-model selection and completed official-record import; separate from training |

Source directories are `crates/baylee-train-ops/src/`,
`crates/baylee-train/src/bin/{eval4,convert4,seat4}/` and `tools/trainer/`.
Build only required binaries when source changed; a new build is not a reason
to replace a pinned runtime in an existing experiment:

```text
cargo build --release -p baylee-train-ops --bins
cargo build --profile selfplay -p baylee-train --features onnx --bin eval4
cargo build --profile selfplay -p baylee-train --bin convert4
```

New research-worker reports include `timings.phase_seconds` for checkpoint
loading, policy construction, the native tensor handshake, replay, update
transactions, final verification and publication. These are host wall times
without added CUDA synchronization, not kernel timings; a phase can include
previous asynchronous GPU work. Imports, the final report's own write and
subsequent cleanup are excluded. Use native guard receipts for total worker
time and cleanup. The already frozen one-update pilot predates these fields;
do not rewrite its report or infer missing phase measurements.

For a read-only runtime mount, provide owned writable `TMPDIR` and cache
directories explicitly. The earlier successful recovery set `TMPDIR` and
`XDG_CACHE_HOME`; omitting them in the broader CPU wrapper caused a startup
failure. Torch can initialize a disk cache while enabling deterministic
algorithms even when compilation is disabled. A CLI `--help` check only proves
imports/argument parsing: also exercise the frozen worker's CPU execution
configuration under the final mount and environment, without model loading,
forward passes or an optimizer. Preserve input mounts as read-only.

New exports retain the value objective in `critic_semantics`, and the native
loader binds it into model identity. Research-utility models remain usable by
offline evaluation, but the live adapter refuses them because its draw rule
assumes MTG side-outcome utility. An older unmarked research export cannot be
recognized by architecture or value range; retain its external provenance and
re-export from the original checkpoint into a fresh directory when needed.
Never relabel a frozen graph or treat a successful export as live promotion.

Native `train_ops` and `stop_job4` syntax below was checked against
release `--help` and source. Evaluator/converter and PyTorch options were checked
against their CLI definitions. Use the frozen run's binaries and worker tree
for actual continuation; current `target/` contents can differ from them.

## Take over without starting a duplicate

1. Read every canonical pointer above and its current phase, beginning with
   `active-research-collection.json`; completed training/comparison/probe
   pointers do not authorize a restart. Follow the active root's actual
   execution directory (`collection-execution/` for this collector). Read the
   newest plan, `execution/status.json`,
   `execution/controller.json`, active `execution/jobs/STAGE/job.json`, and
   `execution/watchdog/{config,state,delivered}.json` if present. A queue event
   can be late or delivered more than once: deduplicate its event ID and review
   current state before acting.
2. Check the named systemd unit and actual process identity. Native identities
   bind **PID, kernel `start_ticks` and `boot_id`**. A live PID alone is not
   ownership; a stale receipt is not an instruction to signal a reused PID.
   The native guard/watcher use the identity implementation in
   `crates/baylee-train-ops/src/process.rs`.
3. A running valid owner keeps the work. Observe it and retain the same run
   pointer; do not launch a second controller because the previous chat/model
   reached its quota. Changing chat ownership does not require changing the
   trainer, seeds, source data or process.
4. `pipeline` holds `ROOT/controller.lock`, and individual jobs hold their guard
   lock. This prevents duplicate owners **of that root**, not a second pipeline
   in a different root. Review all active run pointers and the shared resource
   locks before creating another experiment. Never delete a lock file to
   bypass exclusion: that can create two independently locked inodes.
5. If complete, verify receipts, hashes and expected outputs before interpreting
   it. If failed/interrupted/quarantined, inspect failure and cleanup evidence;
   recover explicitly into a fresh UUIDv7 attempt. Do not edit the old manifest,
   erase its status, overwrite records or count a partial stage as complete.

Useful direct read-only invocations (replace `UNIT`/paths with the named run):

```text
systemctl --user status baylee-continuous-v5-training.service
systemctl --user show UNIT --property=MainPID --property=ActiveState --property=SubState
cat /proc/sys/kernel/random/boot_id
cat /proc/PID/stat
ps -p PID -o pid,ppid,pgid,stat,args
nvidia-smi
df -h ~/baylee-data
```

`/proc/PID/stat` field 22 is the creation tick count; use the native identity
parser for automation because the parenthesized process name can contain spaces.
Do not add fragile shell parsing or use name-pattern kills.

## Plan, freeze and supervise an attempt

Choose a fresh UUIDv7 directory; `uuidgen --time-v7` is available on this host.
Write a Rust preparation command when plan construction needs program logic.
Freeze the source checkpoint, dataset seals, deck order, deal and policy seeds,
encoder/architecture/candidate/sampling contracts, loss, precision, K schedule,
budgets and required outputs before launching. Record why the chosen experiment
answers the next question. A useful artifact layout is:

```text
RUN/
  plan.json                 # research question, scope, dose, gates and budgets
  pipeline.json             # native executable plan; immutable after launch
  input-seals.json           # source/runtime/data receipts
  trainer/                  # frozen Git-identified worker snapshot
  bin/                      # pinned native runtime and required provider libraries
  execution/                # status/controller/inputs/result; jobs/STAGE/job.json
  publication/              # candidate and worker report, when successfully written
  review.json               # interpretation, coverage, cleanup and next decision
```

The pipeline schema is exactly version 1: absolute `root` and Git-identified
`cwd`, finite positive `total_timeout_seconds`, and ordered stages with `name`,
literal `command` array, finite `timeout_seconds` and `memory_gib`, `inputs`,
distinct absolute `required_outputs`, and optional absolute `gpu_lock`.
Unknown fields are rejected. A downstream generated input must be a declared
output of an earlier stage. Every stage needs at least one real required file.
Use the actual run's reviewed manifest; this structural example is not a recipe:

```json
{
  "version": 1,
  "root": "/absolute/new-uuidv7-run/execution",
  "cwd": "/absolute/new-uuidv7-run/trainer",
  "total_timeout_seconds": 1800,
  "stages": [{
    "name": "bounded_update",
    "command": ["/absolute/pinned-worker", "--its-reviewed-arguments"],
    "timeout_seconds": 1700,
    "memory_gib": 16,
    "gpu_lock": "~/baylee-data/v5/experiments/gpu-work.lock",
    "inputs": ["/absolute/sealed-input"],
    "required_outputs": ["/absolute/new-uuidv7-run/publication/net.pt"]
  }]
}
```

Include executable/worker files, imported modules, configs, provider libraries,
source checkpoint, dataset metadata/index/shards/catalog and admission in seals.
Tracked Git identity alone does not seal untracked experiment helpers. An
isolated source snapshot needs a real Git commit/receipt; create it without
changing the main checkout's branch. Dataset members must resolve inside their
declared root: symlinks out to another dataset are rejected. Copy and verify
when isolation requires a new dataset root.

Before reserving CUDA, use the **final guarded invocation and environment** to
import Torch, construct the native-backed dataset and load complete histories.
The guard preserves virtual-environment invocation semantics and records both
invocation path and canonical executable hash. Replacing a venv Python path by
its resolved interpreter can lose Torch. Pin `BAYLEE_TRAIN_OPS` to the correct
native binary for the worker and rebuild/pin `trajectory_cache4` with matching
contracts. A generic guard smoke or `--help` is not a loader preflight.

Launch the reviewed native plan directly, or through one named nonrestarting
systemd service with bounded cgroup memory and `KillMode=control-group`:

```text
/absolute/pinned/train_ops pipeline --manifest /absolute/RUN/pipeline.json
```

`pipeline` seals external inputs before its first stage, rechecks them and
earlier outputs before consumers, and verifies them again before completion.
It writes atomic `status.json`, stage logs/receipts, and final `result.json`.
The guard isolates child process groups, sums proportional memory (PSS),
enforces deadlines/memory bounds, and cleans owned descendants before reaping
their leader. A terminal file proves only its declared stage contract; inspect
the worker's acceptance and coverage report too.

For an isolated CPU follow-up using `bwrap`, test the actual mount/environment
map before launching the pipeline. On this host, a read-only bind of the host
root passed all input hashes but AppArmor denied writable `/dev/null` access:
even Git source-identity subprocess startup failed before export. A private
standard device mount (`--dev /dev`) fixed it while retaining read-only inputs
and the enforcing profile, and also omitted host GPU device nodes. This is a
CPU-only recipe, not a CUDA launch configuration. Preserve the failed attempt
and test the narrow correction in a fresh UUIDv7 run with the same cases.

There is one GPU owner at a time. Keep CPU collection/conversion threads and
RAM finite so the gateway/input remain responsive; initial native collection
used two threads and single-threaded BLAS, not all 24 hardware threads.
On the 12-GB GPU, measure representative actual large-board forward,
backward **and Adam state** before increasing batch/K or planning a long run.
Head-only probes, tiny catalogs and inference prefixes do not establish this
capacity. An optional CPU exclusion lock must be shared and explicitly acquired
by a Rust controller; `pipeline` currently exposes only the generic stage lock
named `gpu_lock`, with no independent CPU-lock or CPU-core-limit field. A memory
limit does not reserve CPU cores. Record actual budgets and resource readings.

## Record, replay and admit PPO data

Ordinary `eval4` reports are not self-certified PPO data. Initial supported
collection is 1v1, no teams, **Raw/FP32, K2, temperature 0.7**; explicit
`--collection-purpose on-policy-training` binds records, completion indices,
checkpoint identities and learner/opponent roles. Each neural actor has its own
memory and RNG. House, opponent, forced and fallback answers remain distinct;
only genuine learner stochastic actions have behavior-probability targets.

The `injective_categorical_menu_v1` contract certifies complete categorical
menus in the collector and their reconstruction during conversion. Duplicate
or aliased actions, payment rewrites, and unsupported question kinds leave
the complete decision and memory history intact with zero actor weight.
Under it, subset, pair, and scalar heads contribute no PPO ratio, advantage
normalization or sampled behavior KL. An on-policy run without a source contract
requires fresh collection before admission.

`eval4` now collects under `injective_categorical_menu_exact_combat_v2`
(`admission::ProbabilityContract::Combat`): the categorical menus as before, and
besides them attackers' subsets and blockers' assignments every draw of which is
its own legal answer (`features4::certifies_behavior_probability4`). An
attackers' menu certifies when every entry is a creature against a defender it
may attack that re-encodes to itself alone, no creature may attack only alone,
and the creatures that attack if able are named once and suffice for the
declaration's count; a blockers' menu when every pair is encoded and legal on
its own, blocking nothing is legal (no `obeying` requirement) and no attacker's
stated count can move a draw (`attacker_counts_may_move`: menace and its kin
stay out). Such a draw's probability is the product over its free entries of
the sampler's Bernoulli terms, recorded as the samplers sum them
(`bernoulli_entry_logprob`), and the trainer replays it with
`policy_math4.action_logprob_and_kl`. The converter keeps it only where the
sidecar's free entries are the canonical ones for the executed answer
(`combat_draw_is_canonical`). A collection, its conversion, its dataset and
its admission receipt name one contract; `convert4` refuses on-policy runs of
both contracts in one conversion, and admission refuses a dataset whose
metadata names another contract than its collection. A v1 collection still
converts, admits and trains exactly as before, so an iteration switches to the
combat contract by collecting with an `eval4` of this build: nothing else is
flagged. The research path stays on v1. Conversion checks it from both sides: an
answer whose menu does not certify loses its probability, and a game with a
draw (temperature above 0.35) from a menu that certifies and no probability is
refused, as is a run played with any mode that changes an answer or takes its
probability (a choice guard, tactics rules, a payable menu, free temperature, a
random or an archived opponent's policy, a tactician, a search, a memory reset,
grouped decoding, adaptive thinking, the search student) or for numbers only. The
[separate research path](#separate-failure-terminal-research-path) carries the
same contract: the conversion manifest, its cache and the tensor session name
it, and a conversion archived without it must be reconverted.

`eval4` now collects under `injective_categorical_menu_exact_combat_mana_v3`
(`ProbabilityContract::CombatMana`): everything v2 certifies, and besides it
the single choices whose one alias is a land's CR 305.6 intrinsic mana
(`ActivateManaAbility`) beside an indexed activation of the same land, or of
the same group of lands (`features4::supports_single_probability4`). On the
first PPO collection that alias alone kept 27,721 of 35,220 of the learner's
single choices out (about 108 priority menus a game), every one a basic land's
intrinsic mana beside its own printed tap ability. Two indices of such a menu
have one effect; the contract certifies the probability of the drawn index,
not of the effect. Each index decodes to its own action, the engine records
exactly that action, and it re-encodes to that index alone; besides, the
collector writes the drawn index into the sidecar (`single_idx`) and the
converter refuses a certified single choice whose recorded answer re-encodes
to another index. The trainer replays the index's softmax probability as for
any categorical menu. An alias across different copies of a land, payments,
casts and the other question kinds stay out as before.
`convert4 --probability-coverage <file>` counts the learner's single choices
under every contract and by the first reason each is left out, and the
trainer's audit (`decisions_by_kind`, `[policy-targets] gradient decisions by
kind`) gives the certified decisions' share per question kind.

Those decisions still move: they share the trunk, the memory and the candidate
scorer with the certified menus. Both PPO workers therefore measure them
(`policy_training4/drift.py`, `uncertified_drift=source_kl_per_head_v1`). Before
the first update the frozen source's own readouts of every such decision of the
admitted histories are kept in memory; after an update the current policy's are
compared with them, per head: `single` (payments, aliased menus, other uncertified
questions), `subset` (attackers) and `pair` (blockers) as KL(source || current)
over the menu's entries or the recorded draw's free entries at the recorded
temperature, `scalar` (numbers) as the change of the normalised prediction. It adds
no loss term and changes no gradient. By default it is measured and reported (the
full-model worker with each update and at the end, the head-only worker at the
end) and refuses nothing: `--target-kl` bounds a sampled divergence of one chosen
action and is no limit for it. With `--uncertified-target-kl` a head whose mean KL
exceeds that limit refuses the update exactly as the certified rows do (rollback of
model, Adam and RNG; `uncertified_drift_rejected`), and at the end the publication;
choose the limit from the drift the runs have reported. What even that does
not protect: numbers are reported and never refused (a point mass has no KL);
positions the collection never visited; a single decision far off inside a mean
within the limit (`max_kl` shows it); drift that adds up over several collections,
each of which measures from its own source; and it only stops an update, nothing
pulls these decisions back toward the source or makes them better.

Example CLI shape, inside a bounded CPU or GPU pipeline stage with frozen
runtime, model/decks and predeclared seeds:

```text
/absolute/pinned/eval4 --model /absolute/r6-export --collection-purpose on-policy-training --against sharp --seats 2 --raw-policy --thinking-steps 2 --temperature 0.7 --no-baseline --deals 2 --threads 2 --generated 0 --decks-manifest /absolute/train-decks.json --deck-split train --first-seed 10000 --policy-seed 31431 --record-out /absolute/NEW/records --out /absolute/NEW/eval.json
```

For a neural opponent use `--opponent-model PATH --opponent-role historical`,
or `self-play` only for the exact frozen source policy. Preserve the fixed deck
order and rotations; a zero-deal preflight checks model/deck acceptance but
plays no game. Pin CUDA evaluator **and** adjacent
`libonnxruntime_providers_shared.so`/`libonnxruntime_providers_cuda.so`. Copying
only the executable has failed. Exercise an actual short native CUDA match
when that provider is intended; export parity does not exercise it.

Convert complete original records with the matching producer/converter build:

```text
/absolute/pinned/convert4 --runs /absolute/collection/records --train-manifest /absolute/decks/manifest.v4.holdout2.json --out /absolute/NEW/dataset --encoder-version 7 --include-passive-obs --val-every 0 --threads 2
/absolute/pinned/trajectory_cache4 build --data-dir /absolute/NEW/dataset --split train
/absolute/pinned/train_ops admit-policy --data /absolute/NEW/dataset --source-checkpoint /absolute/r6/net.pt --collection-manifest /absolute/NEW/dataset/collection.json --out /absolute/NEW/admission.json
/absolute/pinned/train_ops verify-admission --data /absolute/NEW/dataset --source-checkpoint /absolute/r6/net.pt --admission /absolute/NEW/admission.json
```

`convert4` writes `dataset/collection.json` and names it in metadata as
`on_policy_collection_manifest`; this binds the source records/roles to actual
converted dataset seals. Do not fabricate it. Admission binds full histories/content and
selects learner histories only. The worker then replays every recorded behavior
probability before updates. Cache reuse independently checks source/data/index
digests, including before its first lazy mmap. Staged, imported or partially
converted files are not automatically admitted.

Complete losing games remain in the dataset. The initial strict contract
rejects caps, fallback, refusal, unencoded frames and incomplete histories;
retain every failed case and its reason in the denominator. Caps/technical
aborts are neither MTG draws nor manufactured losses. Preserve table pairs,
seeds and attempt limits; do not refill until a favorable clean set appears.
The planned E3/E4 design is at most 160 attempts for 128 complete games,
collection at most six hours and updates at most 32 attempts/one pass/30
minutes; smaller pilots have their own tighter limits. These are research
budgets, not guarantees of sufficient sample size.

### Separate failure-terminal research path

Use freshly built and pinned tools containing the research commands; an older
experiment's frozen binary does not acquire new commands when this checkout
changes. This path currently supports unteamed 1v1 neural self-play or a frozen
historical neural opponent, Raw/FP32 K2 and temperature 0.7. It stops before
House recovery. It has a separate native tensor/input-admission and PyTorch
research worker; live Terra games still need the executed-action/export join.

The bounded CPU wrapper receives the evaluator command literally after `--`:

```text
/absolute/pinned/train_ops collect-research --job /absolute/NEW/guard --run /absolute/NEW/records --timeout 600 --memory-gib 20 --input /absolute/train-decks.json -- /absolute/pinned/eval4 --model /absolute/r6-export --collection-purpose failure_terminal_research_v1 --opponent-role self-play --seats 2 --raw-policy --thinking-steps 2 --temperature 0.7 --no-baseline --deals 2 --threads 2 --generated 0 --decks-manifest /absolute/train-decks.json --deck-split train --first-seed 10000 --policy-seed 31431 --record-out /absolute/NEW/records --out /absolute/NEW/eval.json
/absolute/pinned/train_ops finalize-research --run /absolute/NEW/records --job /absolute/NEW/guard/job.json
```

Also bind the actual model/runtime inputs through the enclosing immutable
experiment manifest and the wrapper's repeated `--input` options. The wrapper
finalizes automatically after guard cleanup, including failed child jobs; its
exit remains unsuccessful for a failed collector. The second command is for
preserved recovery only, after the guard recorded verified cleanup and the
exact producer PID/start-ticks/boot identity is gone. It never kills a process,
retries a game or turns a technical failure into a game loss. A dead PID alone
without the required cleanup receipt is insufficient.

For predeclared independent tables only, `collect-research --retain-deadline`
may return successful **accounting** after a verified cleaned-up inner deadline.
It finalizes and re-verifies the ledger, original input/executable seals and
deadline-only unknowns; the child command must use an absolute invocation.
It then publishes `RUN/collection-accounting.json` with
`status=deadline_accounted`, `collection_complete=false` and
`deadline_retained=true`. The guard remains quarantined and unknown utility
remains null. Use this receipt as the pipeline stage's required output so the
next independent table may run; do not require a missing evaluator success
summary. Normal completion reports `status=collection_complete`. Default
collection and generic pipeline failure behavior are unchanged. Worker errors,
memory limits, interruption, changed inputs and malformed/missing ledgers still
fail. This option neither retries nor refills attempts or authorizes continuing
a dependent training stage.

`attempts.plan.json` fixes the planned deals before workers run. Each worker
durably claims a deal before entering the engine, then publishes a completion
receipt only after syncing and verifying the record/index. The final ledger
distinguishes not-started deals, assigned operational unknowns and recorded
games. Observation errors, worker panics and bounded process termination retain
unknown utility. Missing completion-seal recovery may seal only a byte-identical
recomputed ledger; changed evidence is rejected and preserved.

For a fully indexed, completed research collection:

```text
/absolute/pinned/convert4 research --runs /absolute/NEW/records --out /absolute/NEW/research-features
```

For an already finalized operational attempt ledger, including collections
with failed workers or unstarted deals, use the explicit Linux adapter:

```text
/absolute/pinned/convert4 research --attempt-ledger-runs /absolute/NEW/records --out /absolute/NEW/research-features
```

The two input options are mutually exclusive. The finalized-ledger adapter
requires the original absolute source/guard paths and both existing final
ledger seals; it does not repair evidence. It recomputes the canonical ledger,
verifies producer exit and guard cleanup, and rechecks it before publication.
Manifest v2 preserves planned, assigned, recorded, operational-unknown and
not-started counts separately. An index row without a published game receipt
remains unknown; torn tails and orphan shards remain sealed evidence. An
unstarted deal is neither a played game nor an unknown outcome.

The converter verifies original canonical replay, controlled-seat roles,
sampling provenance and exact declared termination. It writes
`research.manifest.json`, `research.complete.json`, `attempts.jsonl` and separate
compressed research episodes. Known research returns are explicitly separated
from MTG outcomes; unknown attempts emit no target rows. Ordinary `Step4`
outcome, terminal and final-state auxiliary labels are absent. The original
`--runs` adapter keeps its complete-index-v2 requirement and manifest v1;
`--attempt-ledger-runs` emits manifest v2 without changing the frame/return
contract. Operational unknowns and not-started entries receive no episode
file or target frames. Fourteen converter and eleven operational-ledger tests
plus focused Clippy passed for this integration.
Do not feed these files to ordinary trajectory caches or PPO admission.
The separate lossless storage adapter accepts manifest v2 from the
finalized-ledger converter:

```text
/absolute/pinned/trajectory_cache4 research-build --data-dir /absolute/NEW/research-features --out /absolute/NEW/research-cache --expected-manifest-sha256 FROZEN_SHA256
/absolute/pinned/trajectory_cache4 research-verify --cache-dir /absolute/NEW/research-cache --expected-manifest-sha256 FROZEN_SHA256
/absolute/pinned/trajectory_cache4 research-read --cache-dir /absolute/NEW/research-cache --expected-manifest-sha256 FROZEN_SHA256 --row 0
```

Supply the conversion-manifest SHA from externally frozen inputs. Verification
checks the original finalized ledger, catalogs, converted episodes and exact
cached frame bytes. It preserves attempt denominators, passive observations,
original masks/pick sequences and null MTG outcomes. Unknown and unstarted
attempts retain accounting but receive no target frames. `research-read` is a
single-frame diagnostic; bulk consumers must reuse the Rust `Reader` session,
not spawn a process and reverify the entire collection per frame. A completion
receipt alone does not replace verification. These artifacts explicitly remain
`admitted=false`, `ppo_eligible=false`, `tensor_cache=false` and
`producer_binary_certified=false`.

The separate `research_tensor4` executable performs strict model-input packing
in Rust. It retains every represented entity, relation, candidate, pair, mask,
pick sequence and passive observation, and rejects invalid references instead
of truncating or repairing them. Its persistent process verifies source evidence
once at opening and serves typed little-endian arrays for contiguous history
ranges. Real empty menus retain the native evaluator's false masks. Only the
Torch loader adds masked temporal padding; ordinary `Dataset4` is not used to
encode research frames.

Freeze a new `failure_terminal_research_input_pins_v1` JSON containing:

- `cache_dir`, `conversion_manifest_sha256`, `cache_manifest_sha256`;
- `source_checkpoint: {path, sha256}`, the exact `learner_model_identity` and
  `catalog` from the externally checked collection/conversion;
- one entry per source in `producers`, containing `source_run_sha256`,
  `guard_job`, `guard_job_sha256`, `executable`, `executable_sha256` and the
  exact original `collection_contract`.

Paths are canonical absolute paths. The original schema-3 guard must seal the
actual producer executable and all learner/opponent model metadata/depth graphs.
Freezing arbitrary new pins does not repair missing original guard evidence.

```text
/absolute/pinned/research_tensor4 admit --pins /absolute/NEW/pins.json --expected-pins-sha256 FROZEN_PINS_SHA --out /absolute/NEW/admission.json
/absolute/pinned/research_tensor4 verify --pins /absolute/NEW/pins.json --expected-pins-sha256 FROZEN_PINS_SHA --admission /absolute/NEW/admission.json
```

This grants only `research_input_admitted=true`; the receipt still declares
`ordinary_ppo_admitted=false` and `numerical_replay_required=true`. The lossless
storage receipt remains storage-only. The dedicated Torch entry point is:

```text
/absolute/torch-venv/bin/python /absolute/frozen/trainer/train_research_ppo4.py --init /absolute/r6/net.pt --cache-dir /absolute/NEW/research-cache --conversion-sha256 FROZEN_CONVERSION_SHA --cache-sha256 FROZEN_CACHE_SHA --pins /absolute/NEW/pins.json --pins-sha256 FROZEN_PINS_SHA --admission /absolute/NEW/admission.json --out /absolute/NEW/replay-only --device cuda --batch-size 4 --unroll 64 --audit-only
```

Use the pinned `research_tensor4` through `BAYLEE_RESEARCH_TENSOR` and pinned
`train_ops` through `BAYLEE_TRAIN_OPS`. Also place a pinned `trajectory_cache4`
on the isolated process PATH: the checkpoint loader delegates encoder-contract
validation to it, even for research tensors. Do not rely on a development
checkout's `target/` fallback. The example is the worker invocation;
run it under the usual native guard, GPU lock and immutable pipeline manifest.
The worker closes and reaps its owned native tensor server on success or error.
Its dataset must not be shared with multiprocessing DataLoader workers.
Before CUDA, use a separate output directory with `--preflight-only --device cpu`
instead of `--audit-only`. This loads the actual checkpoint and materializes and
collates every admitted segment, checking counts, dtypes and finite CPU tensors.
It performs no model forward, optimizer construction, target creation or model
write. It is not a substitute for the numerical replay. Keep the existing exact
CUDA initialization/cap/allocation prerequisite under the final launch mappings.

For the bounded learning trial, use a new output directory, omit `--audit-only`
and explicitly set `--epochs 1 --max-steps 1 --lr 0.00002 --target-kl 0.02`.
The entire input collection is replayed before any optimizer construction,
with unchanged recorded behavior log probabilities and maximum error 0.001.
At least 128 genuine stochastic choices are required for a learning run.
All known-return learner histories remain present, including passive frames;
unknown attempts stay in the admission denominators and receive no targets.
The initial worker restricts this experiment to the approved E7 observation
contract, FP32, recorded K2/T0.7, without a BC anchor or auxiliary losses.
It explicitly disables TF32, fixes deterministic cuDNN behavior and bounds the
CUDA allocator at 11 GiB before loading model tensors. Precision flags are
part of the resume contract and are rechecked before publication.

The objective marker is
`failure_terminal_utility_minus_frozen_source_value_uncentered_v1`:
`A = training_utility - V_source`, without centering or rescaling. Source values
are frozen before updates and recomputed from the same source on resume. This
avoids turning an all-zero-return sample into positive advantages by centering;
it does not establish that the penalty improves play. The critic learns the
declared research utility, never an invented MTG outcome. Current-policy hidden
state is reconstructed from each complete history prefix. Each update checks
the whole collection against recorded behavior and restores weights, Adam and
RNG together on rejection. Full-model graph, recurrence and thinking parameters
remain trainable.

Research checkpoints use `research_ppo_contract` and `research_ppo_progress`;
ordinary PPO continuations are rejected. `--resume /absolute/RUN/last.pt` needs
the identical experiment contract. `--max-steps` is a cumulative attempted-batch
budget and may increase for exact continuation; it is not a full-epoch claim.
`probability-replay.json` and `report.json` record coverage and gates. Check
accepted updates, final gate and changed weights rather than process exit alone.
No publication to the user gateway is automatic.

Before calling the new path learning-ready, retain a real, original-probability
producer→converter→native-admission→Torch-replay→update receipt. Synthetic
format fixtures cannot provide that evidence or a playing-strength claim.
Implementation evidence and exact validations are in the
[attempt-ledger report](history/trained-ai-research-attempt-ledger-2026-10-29.md)
and [research-conversion report](history/trained-ai-failure-terminal-research-conversion-2026-10-29.md),
with native protocol and pin details in the
[research-tensor report](history/trained-ai-failure-terminal-research-tensors-2026-10-30.md).

## Update and recover

The first outcome contract uses win/loss/actual draw utility 1/0/0.5,
gamma=lambda=1. Segment boundaries are not terminal events. Both PPO workers
require the native admission receipt; BC/live/LLM/shadow labels do not become
PPO behavior data. Greedy moves have no PPO sampling likelihood.

Full-model worker argument shape for the bounded E7 pilot (the manifest must
also freeze source/runtime/precision, admission and external time/memory limits):

```text
/absolute/pinned-venv/bin/python /absolute/frozen-trainer/train_rl4.py --init /absolute/r6/net.pt --rollout-data /absolute/admitted-dataset --admission /absolute/admission.json --out /absolute/NEW/publication --device cuda --thinking-steps 2 --batch-size 2 --unroll 32 --epochs 1 --max-steps 8 --lr 2e-6 --target-kl 0.02 --seed 31431
```

`--audit-only` performs the native admission/probability replay with no optimizer
update. `--max-steps` counts attempted groups, not complete exposure. Inspect
accepted steps, consumed histories/choices, KL, terminal flags and final gate.
A run can publish unchanged source weights after rejection; a `net.pt` file
alone does not prove learning. Do not raise KL or temperature merely to get an
observable change. Optional supervised anchors change the objective and need
their own sealed contract.

Full-model PPO reconstructs H using the **current** policy over each complete
preceding history, detaches at an unroll boundary, then differentiates within
the unroll. The complete-collection audit streams each history under fixed
current weights. Both retain recorded executed-action probabilities as the PPO
denominator; a small replay discrepancy does not license replacing it with a
freshly computed behavior probability. Above-limit updates roll back model,
Adam and RNG together, also where a head of the decisions without a probability
exceeds `--uncertified-target-kl` (`uncertified_drift` in each update,
`final_uncertified_drift` at the end). Resume contract v2 binds
`behavior_probability_reference=recorded_executed_action` and
`collection_audit=current_policy_streaming_v1`, and that limit where the run has
one.

Workers can support strict `--resume`, but native failed-attempt directories
remain immutable. A recovery uses a fresh UUIDv7 root, explicitly pins the old
checkpoint and receipts, and preserves the exact compatible optimizer/objective,
sampler, recurrent and RNG contract. A weights-only `--init` is a **new
experiment**, with fresh optimizer/scheduler/sampler/H where required; do not
call it an exact resume. Incompatible model/encoder/objective contracts must
fail, not be bypassed by changing labels. Never reuse optimizer state from a
head-only publication that did not export it.

Stop only the owned native job, using its actual guard receipt:

```text
/absolute/pinned/stop_job4 --job /absolute/RUN/execution/jobs/STAGE/job.json --timeout 15 --out /absolute/NEW-stop-receipt.json
```

This verifies guard/controller/child identity, signals the pinned supervisor,
and checks process-group cleanup. It rejects stale/foreign identities and does
not blindly escalate. `--job` is a **file**, not a directory or `controller.json`.
Keep the receipt and inspect final pipeline status/owned-process exit. A stale
receipt or expired stop deadline needs ownership investigation, not `pkill -f`.

## Monitor and transfer to another agent

Observe the run only after the actual controller starts; a pipeline writes
`controller.json`, not `controller.pid`. The one-shot check reads the
run's state and never starts or repairs a trainer:

```text
/absolute/pinned/monitor_ops4 --root ~/baylee-data/v5/ops-codex-20261028 --check
```

The `watch_run4 arm/check` wake to an owning chat was removed on 08.12.2026,
when no Baylee program was left to call an agent CLI. If this agent's weekly
quota expires, leave the live controller running within its existing bounds
and transfer the pointer and ownership information. Another agent reads the
same repository and run artifacts and continues the authorized bounded work;
it does not need to replay an old chat or restart a healthy job.

Paste this concise template into the handover and store its operational pointer
in `next-actions.json` after reviewing actual state:

```text
Reviewed at / checkout / branch / source commit or dirty-source receipt:
Owner instruction and experiment question:
RUN / immutable plan / pipeline SHA256 / pinned tool and worker receipts:
State: prepared | running STAGE | complete | failed | interrupted:
Controller: unit, PID, boot_id, start_ticks; stage job.json; owned-child cleanup:
Watcher: chat UUID, timer, config, event ID, delivered/reviewed status:
Source checkpoint hash / dataset+admission / encoder+architecture+candidate contract:
Bounds: remaining time, update/attempt budget, CPU/RAM, exact GPU/CPU lock paths:
Verified result: accepted updates, consumed choices/histories, KL, tensor/resource audit:
Artifacts preserved / failed attempts / holdouts and exclusions:
Next authorized bounded action and its entry criteria; open blocker/hypothesis:
Gateway28766/live selection preserved; promotion=false; push/gate status:
```

## Findings the next agent must retain

Detailed receipts and limitations are in the
[29 October report](history/trained-ai-v5-rust-refactor-2026-10-29.md) and
[research plan](history/2026-12-30-proposals/trained-ai-v5-refactor-training.md). Findings below
are evidence, not permission to reinterpret old data.

| Finding | Operational consequence and remaining question |
| --- | --- |
| The old candidate context added the same shift to categorical logits, so softmax cancelled it | A versioned multiplicative gate now changes relative scores. Preserve candidate-context revision and matched controls; successful plumbing is not stronger play |
| Payment-settlement passes were discounted as idle passes in live/LLM conversion; a separate hidden discount existed in opt-in loss5 | New conversions use `idle_pass_weighting_revision=2`; corrected loss5 declares `categorical_weighting=symmetric_v1`. Do not relabel caches or exactly resume ambiguous old loss5. E1 used loss4, so the loss5 bug cannot explain E1 |
| E1 supervised improvements were dominated by pass behavior and reused development data | Per-head/source active-choice diagnosis and paired games are required. In 16 cases each, R6 won 6 and both trained candidates won 4; fewer interventions did not establish a strength gain |
| E7/E8 target observations could alias selected X=0 and X=1; X was already stored on the object before targets | E9 adds explicit authorized X presence/value and matching clocks/hashes. This is an observation gap, not proof it caused the observed X=0 multi-target affordability loop |
| Original eight complete TRAIN games provide 1,575 genuine learner stochastic choices; one isolated head-PPO step was accepted | All 24 policy tensors changed and 542 others stayed identical; KL was `3.8877511166e-6`. Four known transfer cases had unchanged outcomes/fallbacks/reversals. This proves one technical head update, neither Full-PPO nor improvement |
| The subsequent full-model E7/R6 pilot accepted all eight attempted updates | 311 of 566 tensors changed, including trunk, relational processing and recurrent memory; final whole-collection KL `4.00522484e-5`. The update groups contained only 131 actor choices / 512 frames; all 1,575 choices / 6,626 learner frames were audited. This is a bounded prefix dose, not a full epoch or evidence of stronger play |
| Its fresh-seed paired follow-up had identical outcomes on all 16 cases, with different canonical action sequences in seven | Both R6 and candidate won 4/16 and required one House recovery in the same case; no caps/refusals. Behaviour changed, but improvement or equivalence is not established. Distinguish audited exposure from differentiated training dose before deciding PPO failed |
| The next B4/U64 experiment retained a full epoch: 27/27 updates, all 1,575 choices / 6,626 learner frames | Final whole-collection KL `7.96981466e-5`, 311 changed tensors, 2,638.27 seconds GPU-stage wall time and zero allocator retries. The separate completed comparison again has 4/16 wins per arm and identical outcomes/interventions; technical learning succeeded, but a strength gain is not demonstrated |
| Device-file access and CPU preflight did not certify CUDA initialization in the frozen mount map | A read-only `/proc` caused CUDA error 304; adding private `--proc /proc` resolved it. A second pre-model failure exposed the allocator API's explicit device-index requirement. Before a GPU run, exercise the actual frozen initialization helper, cap, tiny allocation and synchronization under the final mounts; preserve failed attempts and use fresh run namespaces |
| The full-history source B4/chunk4 probe passed every action-likelihood check but failed hidden/value parity in two histories | Keep chunk4 rejected and the original tolerances unchanged. The 38.454 versus 22.329 second instrumented pass times do not certify a speedup. A separate diagnostic found a failing local update even with identical incoming H; contiguous board storage did not repair it. Accumulated recurrence is not necessary for the first violation. Exact encoder/kernel cause remains unisolated; see the [performance report](history/trained-ai-full-ppo-performance-2026-10-29.md) |
| CPU execution hints at B4/U64/chunk0 matched source and candidate H/value/action log-probabilities/KL exactly across all eight histories | Keep the path opt-in. Single instrumented passes took 38.923→38.067 seconds for R6 and 38.501→38.221 for the candidate; these do not prove repeatable throughput gains, backward equivalence or stronger play. Prioritize the missing research admission/tensor contract and learning objective before further small execution probes |
| Behavior replay can differ slightly from recorded FP32 likelihoods | Keep the recorded executed-action denominator after passing tolerance checks. Replacing it would erase real PPO drift; above-tolerance differences still fail |
| Strictly retaining only clean terminal games censors learner failures that trigger house recovery | The original four E3 cases are not admitted. A new research failure-terminal contract needs collector/converter/target/cache/admission/resume agreement. Unknown MTG results must stay unknown |
| Streaming full-collection KL auditing eliminated repeated fixed-weight history inference | A 256-frame/60-choice prefix measured 4.21x speedup with identical logprobs; this is not a complete-episode or backward/Adam capacity result |
| v5 relational processing and E9 integration pass targeted technical checks | Neither v5 superiority to v4, human-level strength, useful extra K, E9 gameplay benefit nor a need for a larger model has been established. First repair learning signals/contracts and measure full-model learning with the current model |

The [full-model performance review](history/trained-ai-full-ppo-performance-2026-10-29.md)
identifies repeated history inference and synchronization as measurement
candidates. Its first partial audit-lane/spatial-chunk measurement failed parity;
it is not an accepted optimization. Preserve optimizer groups, recorded likelihoods, complete
collection audits and transactional rollback when testing scheduling changes.

The original learner failure prefix has 127 stochastic samples, below the
planned minimum of 128. Case 64's first recovery belongs to the **opponent**;
case 65's belongs to the learner; 96/97 are no-recovery controls. Never equate
record input numbers with evaluator decision sequence numbers. A future
`failure_terminal_research_v1` utility of zero before the first house recovery
would be an explicit task penalty with no bootstrap, not a fabricated MTG loss.
At this runbook's baseline it is **not certified end to end or admitted as
training data**. Native collection now stops before recovery; its separate
read-only Gate A v2 passes all four archived cases, with the original provenance
and canonical hashes verified. See the [native boundary report](history/trained-ai-failure-terminal-native-boundary-2026-10-29.md).
The first audit failed because legitimate scalar Net frames lack categorical
log-probabilities; the correction preserves those frames without inventing an
actor likelihood. The separate conversion-only path and durable operational
ledger are now joined through the explicit finalized-ledger adapter above. A
lossless research storage layer now preserves the converted bytes and all
attempt denominators. A strict tensor boundary, dedicated research admission,
numerical recurrent replay and Torch target/resume identity remain required.
A new flag is not completed training
validation. Opponent failure, legal cancellation, cap and engine fault need
distinct handling.
Track pass/cancel rates and full outcomes because a penalty can encourage
excessive passing. Do not combine this reward change with E9 in one purported
causal test.

The full-model pilot took 988.33 seconds in its guarded training stage, with
2,274,077,184 peak allocated CUDA bytes, 2,696,937,472 peak reserved bytes and
zero allocator retries. This measures B2/U32 on the actual eight-game catalog;
it is not a capacity guarantee for larger boards, batches or another encoder.
Before optimizing throughput, separate history reconstruction, differentiated
updates and repeated whole-collection auditing in a bounded profile. Do not
remove the correctness audit merely to increase utilization. The published
checkpoint and complete evidence are in the dated takeover receipt.

## Encoder and live boundaries

| Contract | Inputs and compatibility | Supported operational boundary |
| --- | --- | --- |
| E7 | Default; entity 128, seat 64, global 80, candidate 48 | Existing datasets/checkpoints/live path retain their identities |
| E8 | Same widths; persistent announced source and numeric prompt context; v5 relational revision 2 | Explicit offline conversion/eval only until the live wire supplies its required context; same widths do not mean same semantics |
| E9 | E8 prefix plus X presence/value: global 82, entity 128; model5/relational2/candidate revision1 or2 | Explicit offline conversion/eval/export/cache contract; live, legacy arena, shadow/LLM conversion reject unsupported paths |

`--encoder-warmstart-from7` (E8) and `--encoder-warmstart-to9` (E9) are explicit
weights-only transitions with fresh training state. E9 retains the first 80
global projection columns and zeros the added columns; a frozen trunk cannot
learn them and is rejected. E7-to-E9 includes E8 changes, so only an E8 control
isolates X. New passive ticks can change full-history H even with zero new
columns. Large raw u32 X values lose f32 precision; hashes retain the exact
integer and presence. Do not relabel E7/E8 probabilities, caches or checkpoints.
Live wire work requires its own audited capability and provenance, not removal
of an encoder rejection. Check the current `seat4` docs/source before claiming
that ongoing implementation is deployable.

The E5–E7 live foundation now supports explicit stochastic raw play and local
decision audits (`631ddec8f`); see the [native/live tooling description](trained-ai.md#native-experiment-control-and-ppo-admission).
For a separate authorized playtest, the CLI shape is:

```text
/absolute/pinned/seat4 --model /absolute/frozen-export --raw-policy --temperature 0.7 --policy-seed 77 --thinking-steps 2 --decision-audits /absolute/NEW/audits
```

It preserves model/depth-graph identity, an independent policy seed, runtime
provenance, semantic observation/history hashes, and distinct generated/sent
records. Draw-rule overrides clear the replaced probability. Exact wire-view
hashes are separate diagnostics because socket timing fields cannot be
reconstructed by ordinary offline replay. The default preview remains greedy.
These audit files are **not admitted training data**. A next agent must still
obtain a complete official anonymous game export, establish the audit/export
join and exact executed actions/authorized observation history, replay behavior
probabilities, validate full source/runtime identity and secure explicit native
admission. Maintain forced/house/clock/teacher/opponent roles and terminal
failure distinctions. E8/E9 wire collection remains blocked; adding stochastic
sampling does not supply persistent announcement/X context or relax the
existing converter/admission contract.

## Offline deck construction and refinement

`deck_lab` in `baylee-train` is an offline Rust experiment. Its input is a
[ranked facts snapshot](llm-seat.md#deck-building) and a v4 deck manifest.
It does not contact a language model, write ranked versions, or change the
playing network or the pilot's evaluation decks. Use a fresh output directory
outside the runner. Run the examples below from the repository root.

```bash
cargo run --locked -p baylee-train --features deck-lab --bin deck_lab -- \
  --facts /path/to/facts.json --format commander --seed 100 --swaps 3 --out /tmp/commander-draft

cargo run --locked -p baylee-train --features deck-lab,onnx --bin deck_lab -- \
  --facts /path/to/facts.json --format standard --shelf /path/to/decks \
  --seed 370101 --control --tables 128 --confirm-tables 256 --model /path/to/export \
  --exclude /path/to/unread-cards.txt --out /tmp/standard-trial
```

The first example builds a list and suggests up to three changes. The second
reads the newest version and up to 20 rated games of that version only.
If more than half of all rated games were lost by turn six and at least five
games have known duration, cheap interaction earns a bonus. This is a hypothesis to test.
The report keeps counts without player names or notes. Use `--base FILE` for
a standalone list without history. All three ranked formats are supported,
without sideboards or cards requiring construction choices. The source shelf
is read-only. Check current facts and the pilot's exclusions before each run.

The two statistical models fit in memory on every run. Only `train_active`
lists contribute to the tables. The command checks manifest family separation,
deck hashes and held-out cards. It reads validation lists to measure recovery
of one masked nonbasic name per list against a popularity baseline, removing
all copies of that name. It never loads the test deck files. This diagnostic
only measures card affinity, not the strength of the resulting decks.

* The card score is a regularized centered cosine of copy-weighted deck
  membership. The role score learns how frequently roles appear on distinct
  spells together relative to their individual frequencies. Cards absent
  from training can still contribute via the 24 compiled role tags.
* New builds compare several legal, mana-balanced drafts from the existing
  generator, rotating archetypes. The ranker combines learned associations
  with mechanical synergy and support for sacrifice and graveyard packages.
  Edits preserve land count and commanders, constrain coloured pips, creature
  status and mana value, and protect role counts and package bottlenecks.
  These scores are heuristics. Neither tags nor co-occurrences establish
  that a combo works. Every exported list is parsed again and checked.
* Ordinarily games test the edits against their parent. With `--reference FILE`
  a new build is compared to an independent incumbent instead. The command
  keeps the original unedited draft in `draft.txt` in that case. An explicit
  `--opponent FILE` can be repeated to supply a schedule. Otherwise use up
  to four generated opponents, rotating aggro, midrange, control and ramp.

Each table plays four duels under the current ranked rules, with both lists
in both seats against the same Expert deck and using the same shuffle seed.
For equally sized lists, the simulator aligns shared copies before shuffling
to avoid moving unrelated cards. A change to a mulligan or play can still
change later draws. Use new matchups and seeds for confirmation.

For one swap, `--control` adds two games per table. It cuts the same card and
draws a distinct legal replacement with the proposal's mana value, respecting
the same cost, creature and package limits without consulting the learned
scores. This comparison tests the addition conditional on the cut. One
alternative cannot establish a general advantage over random editing.
If a control is requested, both stages require positive lower bounds against
both the parent and the control. No suitable alternative is an error.

For small edits, each game records the first turn when a changed name appeared
in the pilot's hand, on its battlefield or on the stack under its control.
These are snapshots from the pilot's permitted view before answers. They
include mulligans and any copy of the name, can miss transient events and
cannot attribute a result to an individual copy.

A supplied ONNX pilot plays strict greedy raw K=2. Catalog
drift requires explicit `--catalog-drift` and is recorded in the comparison.
Without a model both seats use the house for a pipeline check only. No
house actions become training labels. A cap or error invalidates the score.

### Measuring the deck plan during play

Add `--plan-probe` to an offline `deck_lab` run to compute separate inputs
for the base, challenger and optional control. Before shuffling, the builder
computes four numbers for each nonland name in its own registered list,
including commanders. The first three average the builder's learned card,
role and mechanical scores across other names, weighted by copies. The last
is the decline in the sacrifice and graveyard package score when one copy
is removed. These are associations and heuristic scores. They have no
demonstrated effect on play.

Before loading the pilot, the comparison checks all plans against their
actual registered decks. It compares main-deck copies and commanders
separately, including lands. Reordering the same copies for mirrored
tables is allowed. A swapped plan, an unexpected sideboard or a missing
control fails the comparison.

At each pilot observation the probe aligns those numbers with slots in the
pilot's hand and battlefield view. Only visible cards owned and controlled
by the pilot qualify on the battlefield. A missing entry is masked, while a
known spell can have four zeros. The report retains the per-list tables,
per-game coverage counts and the first matching frame. Observations include
mulligans and opponent turns and may repeat. The projection is diagnostic.
It leaves the frozen policy, action selection, trial criteria and active
G2 runs unchanged.

On neural decisions the probe also uses the pilot's actual policy encoding,
including the pending question. It assigns visible cards to entity rows by
object identity and verifies the active card, face, zone, control and group.
Ambiguous groups stay masked. `neural_decisions` excludes passive frames and
forced actions. `with_entity_input` counts decisions with a match and
`first_entity_match.entities` retains one such input in packed row order.

For a diagnostic run, use `--plan-probe=trace` with `--model`.
Keep confirmation games separate. Each game streams one new
`plan-<table>-<arm>-<seat>.jsonl` file. Its `deck_plan_trace_v1` header
identifies the pilot's registered deck, the exact plan, export and catalog,
the rules revision, format, table, list and seat. Hash the corresponding
`plan_probe` list object and the array of `comparison.pilot`,
`comparison.model.identity` and `comparison.model.catalog` as compact
`serde_json::Value` to check the two header digests. Each subsequent row holds
the aligned features (including masked rows), a zero-based neural ordinal,
the pre-action decision number and SHA-256 digests of the pending question,
unpadded encoded state with ordered groups, and candidate menu. These use
the compact Rust JSON representation used by the shadow label checks.
Only accepted neural actions enter the file. The digests and ordinals are
for matching records, never model inputs.

Use only a complete `result.json` with zero unclean games. For each game
check the `plan_probe.trace` file name, row count and SHA-256 over the
entire file including newlines. A trace run fails if no distinct decks
can be compared or if any game is incomplete. An unfinished run may leave
a proposal and partial traces, without a final result. A receipt
alone does not establish parity with independently generated training rows.

Run the independent reader on a completed trace. With `--baseline` it
also checks that the original summary-only comparison (same decks, model,
seeds and rules) has identical per-game results, coverage and first frames.
This comparison excludes the build string and trace metadata. The reader
does not rerun inference or reconstruct the recorded states.

```bash
cargo run --locked -p baylee-train-ops --bin verify_deck_plan -- \
  /absolute/trace-trial --baseline /absolute/summary-trial
```

For an Encoder 11 input comparison use `--plan-probe=replay` with the
same neural pilot, decks and seed in a fresh directory. Both trace modes
check an exact engine replay before completing the report. The game record
stays in memory. Replay mode also reconstructs each accepted neural input
from the converter's private seat view and passive history. It matches the
seat, pre-answer decision number, question, ordered state, candidate menu
and projected entities against the live trace. A missing row fails the run.

Replay also checks the actual decision frames emitted for the pilot.
The converter buffers one step per seat. Match its output in seat order
through the final flush, including a terminal decision. Compare the
record input number, seat input index, frame cursor, seat, turn, source,
encoded state, projected candidate fields, rule references, pairs and
target with the pre-answer probe. Only the digest of these data and the
frame coordinates go into the report. It contains no new labels or
private game records.

The per-game `replayed_e11_rows` receipt separates converted decisions
from strict neural choices that value-only conversion treats as forced.
The latter can involve ordering simultaneous triggers or picking within
a single group. Replay checks these inputs separately without adding
training targets. The reader below requires all three counts to sum to
the number of neural decisions in each game and checks that every game
has an exact record digest. Keep these diagnostic games out of confirmation.

For each accepted priority decision, replay also checks the ordered links,
candidate counts and cumulative totals against the live E11 projection in
memory. Only the per-game totals appear in `trace.e11_cast_coverage`. Count
each legal hand object once per menu, including distinct copies of a card.
Split that count into missing menu rows, unsupported spells, supported
creatures without links and linked creatures. A spell may have multiple
partners. Count each partner copy per linked spell and separate unknown
entry patterns, known nonmatches (including no ability) and matches.
These counts measure opportunities in the menus, regardless of which
action the pilot chose. They cannot establish that an ability resolved.
Pass `--require-casts` to `verify_deck_plan` to require frame bindings
and these summaries for every game. It checks the denominators per game
before adding them up. Only the producer can reconstruct the links.

The separate `four_mana_triggers_on_cast_but_three_mana_does_not` test
plays both legal spells from the same opening with four mana available.
It checks the stack immediately after casting and the counters after
resolution. Lurking Lizards should grow from Giant Spider (mana value
four) only. Centaur Courser (three), Willow Elf as a control partner
and both hand orders guard against attributing the effect to a slot
or to entering the battlefield. Keep this cast trigger separate from
the entry counts in the replay report.

The link field `mana_cast_counter` checks the single printed trigger for
casting your own spell at or above a fixed mana value and adding one
+1/+1 counter to the source. It uses the card's printed mana value
verified against the hand view. Unannounced variable costs, ambiguous
faces and unsupported abilities stay unknown. A spell below the
threshold is a known miss. Compare each candidate before acting with
the stack and counters in the eight controlled branches above. This
field is separate from the four inputs of the candidate projection.

For new E11 trials pass `--require-mana-menus` to `verify_deck_plan`.
Within `e11_cast_coverage.mana_cast`, count a priority menu once if a
linked creature spell has a known matching partner. A contrast requires
another legal creature spell in that same menu with at least one known
partner and zero known matches. An unknown interaction alone cannot
supply the alternative. A spell with both a match and a miss counts
only as a hit. Count games and table indices separately. Both seats and
all deck lists share a table, so repeated hits in those games provide
only one table of evidence. A contrast describes a choice the player
could make. It says nothing about which choice was better. Older trials
with only per-cast mana counts can still use `--require-mana-casts`.
Keep one receipt version throughout a trial.

Before collecting more games, check how many training lists and distinct
manifest families could even supply that contrast. The optional Rust
test below opens only verified `train_active` decks. It excludes sideboards
and commanders, reserves one main-deck copy of a creature with the
recognized trigger, and looks for two other spells on opposite sides
of its threshold. Creature and pure artifact pairs count separately.
The format names come from the corpus. In particular, `constructed`
does not imply Standard legality. This measures printed ingredients,
without drawing cards, simulating turns or consulting outcomes.

```bash
cargo test --locked -p baylee-train --features deck-lab --bin deck_lab -- \
  training_mana_support training_entry_support training_lord_support --ignored --nocapture
```

The second check measures shared creature types and printed entry
triggers separately. Reserve one copy of the source and count a contrast
only when one other creature matches and another misses against that
same source. The shared-type report includes spare copies of the source
and also counts lists with a match between distinct card identities.
It uses the same printed creature types as the hand probe, including
changeling. No validation or test decks enter either count.

The third check looks for an unconditional static +1/+1 bonus to other
creatures of one subtype. It allows unrelated abilities and considers
only our own prospective creatures. The source must have a single static
power/toughness adjustment of the recognized form. One matching creature
and one nonmatching creature must be available against that same source
for a contrast. Keep this count separate from entry triggers, since an
effect that lasts while the source remains in play need never trigger.

The Rust `swap_delta` tests count directed +1/+1 pairs in synthetic lists.
Remove the edited copy first. Compare the old and new card against the
remaining copies both as a source and as a recipient. Two Archdruids
can support each other, but a copy cannot support itself. Check all 80
slot and replacement combinations against a full recount by name, then
reverse each edit. Shared types alone and unsupported abilities contribute
no matches. This diagnostic leaves proposal selection and scoring unchanged.

For E11 the `subtype_bonus` link describes this printed interaction with
an owned, controlled source. Count recognized partner copies and matching
copies in `lord_counts`. A creature with no abilities is a known miss.
Leave unsupported abilities masked. Replay verifies the ordered rows in
memory and keeps the existing trigger counts unchanged.
In the Rust scenarios Elvish Archdruid gives Cylian Elf +1/+1. Grizzly
Bears and Sylvok Explorer receive no bonus, even though the Explorer
shares Druid with the source. Returning the Archdruid to hand restores
the Elf's original size in that turn, with no change in counters.

The separate one-mana control holds cost and printed size fixed. In all
six hand orders, Norwood Ranger shares Elf with the Archdruid, Woodland
Druid shares Druid and Trained Jackal shares neither. Cast each from a
fresh copy of that position. Only the Ranger becomes 2/3 and it returns
to 1/2 when the source leaves. With Elvish Warrior as the partner all
three stay 1/2. These are checks of E11 alignment and rules outcomes.
They provide no evidence of a learned preference.

For a separate Rust control, put both Elvish Archdruid and General
Kudro of Drannith in one synthetic list. Place one on the battlefield
and leave the other in the library. With the same six hand orders,
the beneficiary switches from Ranger (Elf) to Woodland Druid (Human).
Test all three casts from each position, then remove the source and
check the printed size again. Check the twelve E11 menus separately
with Seal of Removal still in the library. Keep these positions outside
the original frozen transfer sample.

For the simultaneous-source control use the same list, put both sources
on the battlefield and move a third Forest into play. The six hand orders,
three choices of first spell and two possible removals give 36 scenarios.
Check six links in the initial E11 menu. Ranger and Druid each have one
bonus match and Jackal has none. Keep the unrelated trigger fields unknown.
Resolve all three spells before removing one source. Only its recipient
must lose the bonus. Check the surviving source, object identities and
counter counts in the same turn. Corrupt the E11 card ID for each source
in a separate copy. Only the other source's three links should survive.
Masking the Jackal candidate instead must leave both matching spells and
remove the menu's sole unmatched alternative.

The six `dual_*` fixtures keep the same list with Seal in the library.
Tap two Forests and retain all three cast alternatives. Identify the
source rows in Archdruid, Kudro order and the cast rows in Ranger,
Druid, Jackal order. Reverse the presentation of the two permanents and
the order of the encoded menu in a separate control. Each link must
follow the same object and action. Reject crossed card or entity IDs.
These ordering and corruption checks use only the Rust encoder.

For the independent transfer check, keep Seal of Removal in the library.
The twelve Rust fixtures use the partner name (`archdruid` or `warrior`)
and the hand permutation as their key. For example, `archdruid_201`
starts with Jackal, Ranger and Druid. The three cast rows always use
Ranger, Druid and Jackal order. Verify their current object IDs, legal
actions and distinct candidate and entity rows before any projection.
Keep the original 21 decisions and the v12 fixture format unchanged.

For new trials pass `--require-subtype-menus` to `verify_deck_plan`.
This also requires the frame and mana menu checks. In the new per-game
`e11_cast_coverage.subtype_bonus` section, count a menu once if a legal
creature cast matches. Count a contrast only if a different legal cast
in that menu misses against the same source and has zero recognized
matches across all sources. A miss against an unrelated permanent alone
cannot establish this. Count copies, casts, menus, games and distinct
tables separately. The verifier checks the public denominators. Only
the producer can check the identity of the common source in replay.
Older trials remain readable with their original flags. Mixing receipt
versions in a trial is an error.

Use `--require-subtype-menus=by-table` to print the same checks with one
additional row per table and list. Each row keeps the two seats in order,
including zero counts, and reports their combined denominators. The reader
checks the consecutive seeds and opponent rotation against the reported
schedule. Compare the starting seed, format, lists and opponent files to
the preregistration separately. With `--baseline`, the summary comparison
must pass before any rows are printed. Count a table once across lists.

For new E11 trials add `--require-subtype-sources`. This includes the
subtype menu checks. The per-game `e11_cast_coverage.subtype_sources`
counts priority menus with a recognized static bonus on an owned,
controlled creature. Include a visible source even when the encoder
omits it or the player has no legal cast. `source_copies` sums physical
copies over those menus, so one creature may be counted on several turns.
`menus_with_cast` requires a legal creature cast linked to a source.
`menus_with_alternatives` requires two distinct candidates linked to the
same physical source. Both can match or both can miss. Use the existing
`subtype_bonus` counts for actual matches and contrasts. During replay
the producer compares exact object generations and candidate indices
privately. A legacy report without this measurement cannot establish
whether a source was available.

Add `--require-subtype-hand` to include hand availability and all the
preceding source checks. For each priority menu, `subtype_hand` counts
recognized creatures in the acting player's hand, then those the engine
lists as castable, then those with a corresponding E11 cast candidate
aligned to the same object and card. Each stage reports menus and physical
copies. A missing or misaligned candidate can still be a legal cast.
These counts do not require a partner on the battlefield and cannot
establish that the player cast the spell or that it resolved. With
`--require-subtype-menus=by-table`, use `hand_by_seat` for the two seats.

The synthetic test `offered_source_only_buffs_the_other_elf_after_resolution`
plays both spells in each order and reverses the opening hand. It checks
the chosen object through hand, stack and battlefield. When the Archdruid
is cast first, the next menu contrasts Cylian Elf and Grizzly Bears.
When the Elf is cast first, it stays 2/2 until the Archdruid resolves.
Replacing the Archdruid with Elvish Warrior leaves both choices at 2/2.
This tests the relation against the rules engine without scoring a policy.

For a diagnostic sample, run the opt-in screen with a fresh gateway
catalog and an unused output path. It checks family separation before
opening only `train_active` lists. It reserves a copy of the source and
looks for a printed contrast within the main deck. Then it reconstructs
the registration with its commanders and no sideboard, and applies the
same ranked legality and card pool checks as the offline designer.

```bash
BAYLEE_DECK_FACTS=/absolute/facts.json BAYLEE_DECK_SCREEN_OUT=/absolute/new-screen \
  cargo test --locked -p baylee-train --features deck-lab --bin deck_lab -- \
  select_training_lord_decks --ignored --nocapture
```

In each format select the smallest eligible main-deck hash, breaking
ties by the full registration hash. `screen.json` records the catalog,
training manifest and selected file digests. A missing selection means
no eligible list. For these diagnostics use the resulting `train.json`
as the designer's manifest. Keep every selected list and its games
outside confirmation. This selection favors decks with ingredients
for an interaction and cannot estimate prevalence in normal play.

For each fixed base, save one unplayed proposal with its screened
`train.json`, `--control --swaps 1 --tables 0 --confirm-tables 0
--plan-probe=summary` and a predeclared diagnostic seed. Record SHA-256
of `screen.json` and each `result.json` independently. Retain the same
catalog and screen paths for the following read-only check.

```bash
BAYLEE_DECK_FACTS=/absolute/facts.json BAYLEE_DECK_SCREEN_OUT=/absolute/new-screen \
  BAYLEE_DECK_PROPOSAL=/absolute/unplayed BAYLEE_SCREEN_SHA256="$screen_digest" \
  BAYLEE_PROPOSAL_SHA256="$result_digest" cargo test --locked -p baylee-train \
  --features deck-lab --bin deck_lab -- check_training_lord_proposal --ignored --nocapture
```

The check reloads all three lists and reports printed support separately.
Keep a missing contrast in the record. Do not draw another proposal.
Only replay can show whether a real menu contains both choices.

For the archived `subtype-proposal-01` Highlander and Commander reports,
run `check_training_lord_swap_delta` once per format with the same five
variables, pins and flags. Reuse the saved catalog and report timestamp.
Compare main-deck multiplicities, require unchanged commanders and one
shared cut with distinct additions. Report both edits against the base,
including zero or opposing changes in outgoing and incoming +1/+1 pairs.
Verify each total by recounting and each direction by reversing the swap.
This historical check runs no games and establishes neither current
legality nor an improvement in play or learning.

The separate artifact probe covers pure artifacts with fixed mana costs.
Its counts stay outside the creature totals. In the frozen E11 test,
fix the direction for the mana-match column on the creature menu with
Lurking Lizards before evaluating Darksteel Ingot and Jayemdae Tome.
Measure the change in their logit difference for both hand orders.
With Willow Elf as the control, both perturbations must leave the logits
unchanged. This diagnostic uses no optimizer or game outcomes.

Use `--require-frames` for new runs. The per-game `e11_bindings` receipt
links each neural decision to the SHA-256 of its JSONL row without the
newline. Only converted decisions have a frame digest and three strictly
increasing indices. The other rows specify which forced choice was
reconstructed. The reader checks the row bytes, order, seat, counts and
the digest over the schema, trace digest, record digest and ordered rows.
It cannot recompute the frame from a digest. The producer must check it
during exact replay. For older reports with counts alone, use
`--require-replay`. Do not mix the two receipt types in one trial.

```bash
cargo run --locked -p baylee-train-ops --bin verify_deck_plan -- \
  /absolute/replay-trial --baseline /absolute/summary-trial --require-frames
```

For a frozen V5/E11 comparison, generate the current catalog separately
from the build used for the trial. Pass both paths below. The checker
requires frame receipts, an exact catalog, no omitted references and
the same FP32 K2 graph. It hashes the local checkpoint, metadata and
graphs without loading the network. The root must contain `net.pt` and
`graphs/`. A diagnostic that used `--catalog-drift` cannot pass this
check. Matching files alone do not authorize a training run.

```bash
cargo run --locked -p baylee-train --features play --bin card_structure4 -- \
  --out /absolute/current.json
cargo run --locked -p baylee-train-ops --bin verify_deck_plan -- \
  /absolute/replay-trial --baseline /absolute/summary-trial \
  --frozen-root /absolute/frozen --current-catalog /absolute/current.json
```

The offline PyTorch module `deck_plan4.DeckPlanProjection` adds a learned
offset to each eligible entity of an encoded board before thinking and
scoring. Its separate mask column preserves known zeros. Zero weights
preserve the baseline. The Rust probe does not run this layer. Neither the
released graph nor the PPO trainer reads these inputs. The following tests
use a small frozen network and an optional completed neural trial.

```bash
cargo build --locked -p baylee-train-ops --bin trajectory_cache4
cd tools/trainer
BAYLEE_DECK_PLAN_REPORT=/absolute/trial/result.json uv run --frozen python -m unittest -v test_deck_plan4
```

The PyTorch test checks the first eligible frames for summary reports, or
every decision in a full trace. It checks deck membership, tensor and mask
layout and unchanged board tokens with zero weights. This cannot certify
stronger play. A policy trial still needs independent alignment with the
training rows, a matching catalog, export parity and a fresh comparison.

For 21 accepted decisions, the opt-in test below sends the Rust
player's packed K2 tensors and aligned deck features to a local PyTorch
test through a pipe. The test compares the frozen player's outputs with its
FP32 ONNX graph and checks zero-initialized projection parity, masking and
a policy gradient. The first opening uses one spell name with all four
relationship scores zero. The second includes two distinct Bears that share
a creature type. The third adds a Giant and uses a fixed opening with two
different mechanical scores. As a control, exchange just the highest and
lowest visible scores in that opening. The zero projection must preserve
the logits. Only the mechanical weight gradient may change, by the score
difference times the difference between the two board row gradients. This
separates sensitivity to card position from the known-spell mask.

The fourth and fifth positions start in the first main phase. After tapping two
Forests, either Grizzly Bears or Cylian Elf can be cast. The Rust test
plays both legal alternatives from both starting positions and checks
the mapping from card objects to candidate and entity rows. The fourth
list includes Runeclaw Bear. The fifth replaces its twelve copies with
Elvish Warrior. Both partners are green creatures with mana value two
and no abilities. Their printed stats and mana symbols differ. The two
games share a print table, opponent, seed, board and opening hand.
Changing the registered partners must reverse the mechanical ranking
of the same two legal spells. A separate control swaps just the two
mechanical scores by hand. The resulting feature matrix must match the
Elf list exactly, including masked entries. The fixed projection must
then reproduce its board tokens and both cast logits exactly.
A fixed projection with alternating +1 and −1 coefficients on that column
must change the difference between the two cast logits above rounding
noise. The sign of this change has no training or gameplay interpretation.
All five fixtures use synthetic lists. No optimizer runs or game records
are saved.

The Rust test `casts::payoff` checks a separate rules outcome. One
registered list contains both Elvish Vanguard and Willow Elf. Start one
of these 1/1 Elves on the battlefield and leave the other in the library.
For each start, take both legal cast branches in separate sessions and
pass priority until the spell and any trigger have resolved. Only Cylian
Elf entering alongside Vanguard yields an extra +1/+1 counter. The test
checks the E11 entity mapping and the public result of all four branches.
The hand's deck features are fixed across positions. This test provides
no policy target or estimate of win probability. Repeat both starts with
the initial hand reversed. The four additional frozen decisions report
the Cylian Elf logit minus the Grizzly Bears logit, and subtract the
Willow margin from the Vanguard margin for each hand order. No sign is
required. The board and recurrent state may differ across starts.
At zero projection weights, split the gradient of this logit margin
between the two hand rows and the partner on the battlefield. Their sum
must match the full weight gradient for each start. Report the norm of
the difference between partners separately for the four deck features
and the known-spell mask. These are local sensitivities, with no updates.

The Rust probe in `plan_probe/alignment/relations.rs` links legal
creature casts from hand to visible creatures the player owns and
controls on the battlefield. It records a shared creature type separately
from a narrow printed interaction. The latter requires a single,
unconditional and untargeted trigger that adds one +1/+1 counter to its
source when another permanent of the specified creature type enters.
A creature with no printed abilities is a known negative. Other ability
patterns are unknown. Ambiguous identities, changed rules faces and
unavailable sources produce no link. Grouped members must agree before
the link can carry their count. The opt-in PyTorch test receives the
links through the same pipe as the frozen inputs. It checks both cast
rows and the partner against the actual candidate and entity masks in
both hand orders. The first five positions must have no links.
The Rust test summarizes each cast with four counts. These count the
eligible permanents, those sharing a creature type, those whose trigger
presence or absence is known, and those matching the printed trigger.
All counts include group multiplicity. A missing row stays masked.
A match does not establish that the spell
will resolve or that a counter will actually be placed. No interaction
features enter the released model or PPO.

For an offline check, `CastRelationProjection` adds a linear projection
of these four counts to the decoded candidate tokens. Mask missing and
inactive rows before multiplying. Keep all legal options in menu pooling,
including passing priority. At zero weights the four cast positions must
reproduce the frozen policy's logits bit for bit. Check the derivative of
the Elf minus Bear margin against the two candidate rows. Only the two
Vanguard positions can produce a gradient on the trigger-match column.
Batch the first 13 positions, including five without links and four
mana-value controls. For both reference
padding values (0 and −1), compare legal logits with the individual results
and check that the gradient of the four summed margins matches the sum of
their individual gradients.
Run `uv run --frozen python -m unittest -v test_cast_relation4` from
`tools/trainer` for direct CPU checks without a checkpoint.
These also test `SubtypeBonusProjection` with synthetic counts. Its two
columns represent recognized sources and matches. Reversing the cast
order must preserve the signed Elf advantage from the match column.
The control with no positive matches must have zero response on that
column. This isolates the projection before testing a frozen player.

The v12 pipe also sends four static bonus decisions, in addition to the
13 above and four artifact controls. Hold both spell identities fixed
and change the partner between Elvish Archdruid and Elvish Warrior.
Leave Seal of Removal in the library for all four decisions. Check
the Rust masks independently against the links and verify the gradient
of each Elf minus Bear margin. Batch these four with the first 13.
Both padding conventions must reproduce the sum of single gradients.
Moving only the bonus match column along the first Archdruid gradient
must affect both Archdruid margins and leave every control unchanged.
Keep the four artifact decisions in the separate transfer test.

The PyTorch test also batches its first five decisions. The training reader
pads candidate references with zero and Rust inference pads them with −1.
Check both conventions with the same candidate masks and compare all
active outputs against single decisions. Padded entities receive NaN deck
features and a deliberately true known-spell mask so the board mask has
to exclude them. The zero projection must reproduce the batch bit for bit
and its weight gradient for the summed loss must match the sum of the
five single gradients within FP32 tolerance.

Use an independently trusted V5/E11 checkpoint at `ROOT/net.pt`, its full
SHA-256 from the original training receipt and a matching export under
`ROOT/graphs`. The test uses the local `tools/trainer/.venv`. For an older
catalog, `BAYLEE_TEST_CATALOG_DRIFT=1` permits loading the model for this
diagnostic. Missing rule references in any tested decision still fail it.

```bash
cargo build --locked -p baylee-train-ops --bin train_ops --bin trajectory_cache4
BAYLEE_DECK_FROZEN_ROOT=/absolute/ROOT BAYLEE_DECK_FROZEN_SHA256=TRUSTED_SHA256 \
  cargo test --locked -p baylee-train --features deck-lab,onnx --bin deck_lab -- \
  frozen_deck_projection_on_an_accepted_decision --ignored --nocapture
```

With the same pins, run `frozen_subtype_transfer` separately using the
same test command and flags. This private diagnostic has its own schema,
`deck_plan_subtype_transfer_v1`. The two-spell Archdruid reference fixes
the Elf minus Bear gradient direction before the test reads the responses
of the three-spell positions. Perturb only the bonus-match column by
±1/64 times that direction. Keep the whole priority menu in the pool.
Report all three pairwise differences for Ranger, Woodland Druid and
Trained Jackal in each of six hand orders, with Archdruid and with Warrior.
Compare each of the 36 central differences with its analytic directional
derivative using the two-spell tolerances (relative 0.005, absolute 0.0005).
Keep every sign. Under both padding conventions compare all active logits
at both perturbations with the corresponding single-decision outputs,
including pass. The Warrior control must stay unchanged. Compare the three
summed gradients with their single-decision equivalents.
These synthetic decisions provide no training labels or play-strength
estimate.

Run `frozen_subtype_switch` with the same pins for the separate
`deck_plan_subtype_switch_v1` sample. Keep the two-spell Archdruid
reference and its perturbation fixed across both sources. For this
three-spell list, only Woodland Druid shares a type with Kudro and only
it receives his bonus. Leave the unrelated trigger columns unknown for
both sources. Repeat all 36 derivative comparisons, including both hand
orders for every pair within the six permutations, and check both padding
conventions again. Keep the earlier Warrior sample separate. A missing
rule reference still fails the test.

Run `frozen_subtype_dual` separately with the same pins. Its
`deck_plan_subtype_dual_v1` sample keeps both Archdruid and Kudro in play
in all six hand orders. Check all six spell–source links per menu using
the two explicit source rows. Each of Ranger and Woodland Druid gets
one bonus from a different source. Jackal gets neither. Hold the original
two-spell direction fixed for all 18 pairwise contrasts and repeat both
padding checks. Keep every result, including ties. These synthetic probes
measure the projection's sensitivity and cannot establish learned synergy.

Run `frozen_subtype_masks` with the same pins for
`deck_plan_subtype_masks_v1`. Reuse each dual-source position and the
same reference direction. Keep the entire board and menu fixed. Rust
recounts the extra links for Archdruid alone, Kudro alone and neither
source. Compare each with the two-source input in PyTorch. The two
single-source weight gradients must sum to the two-source gradient at
zero, for each contrast and both padded batches (relative 1e-5, absolute
1e-7). With all links masked, require zero gradients and unchanged logits.
Check the 72 directional derivatives separately at ±1/64. Finite changes
in the logits need not add. Masking the projection leaves both creatures
in play.

### Checking gradients before a catalog refresh

The CPU test `test_card_stage_gradients` checks the card stage separately
from the policy. Its synthetic example compares full-catalog gradients
with sums over smaller active subtrees, including a subtree shared by
training and held-out cards. A second synthetic test compares the joint
loss, probe and symbol gradients, global clipping norm and weights after
one AdamW step, starting from identical warmed-up probes. An optional
test uses the frozen checkpoint above. Generate `card_structure.json`
and `current-labels.json`
with `card_structure4 --out` and `--labels` on the same build. Save the
JSON from `card_structure4 --check-model ROOT/graphs --card-stage-labels
DIR/current-labels.json` as `DIR/h1-split.json`. Check the comparison
before using it. It still reports a failing exit status when known rules
changed. Supply the verified file digests and trusted checkpoint digest.

```bash
cd tools/trainer
BAYLEE_DECK_FROZEN_ROOT=/absolute/ROOT BAYLEE_DECK_FROZEN_SHA256=TRUSTED_SHA256 \
  BAYLEE_CARD_GRADIENT_DIR=/absolute/DIR BAYLEE_CARD_LABELS_SHA256=LABELS_SHA256 \
  BAYLEE_CARD_SPLIT_SHA256=SPLIT_SHA256 \
  uv run --frozen python -m unittest -v test_card_stage_gradients
```

In the frozen checkpoint test, new symbols receive temporary donor
values in memory. The same randomly initialized probes read the
training faces twice, in groups of 128 and 512. The test compares
the total loss and all symbol and probe gradients across both passes.
Each loss is weighted by its share of training examples with the
corresponding target. Every new operator reachable from training faces
must get a finite nonzero
gradient. Known operators and those absent from training must receive
zero in every batch. No optimizer runs and no weights are saved. The
second pass can reuse cached rule subtrees, so the two times are a
diagnostic and cannot establish a speedup. Keep validation cards held out.

For the separate single-step diagnostic, regenerate the comparison in
a fresh fixture directory with all four face masks and verify the
digests as above. Set `BAYLEE_CARD_STEP_CHECK=1` in addition to those
variables and select just
`test_card_stage_gradients.FrozenCardGradients.test_one_h1_step_matches_rust_face_coverage`.
This test takes two probe warm-up steps and compares a probe-only update
with a joint update of probes and new symbols. Both use fresh AdamW
state, a learning rate of 0.001, zero weight decay and one global
gradient clip at 1 per step. Each step uses the full training split in
groups of 512. The test checks the unchanged faces bit for bit in the
same batch order. It reads validation losses only after both updates
and also applies the same control probes to both sets of embeddings.
This isolates the effect of changes in the encoder from differences in
gradient clipping. Multi-label columns absent from training stay out
of these losses. The test saves no model and does not evaluate play.

For affected training faces the test reports median, 95th percentile,
99th percentile and maximum of two measures per face. The absolute
measure is the largest component change. The relative measure divides
the L2 norm of the change by the original embedding's L2 norm. Each
partition compares faces with and without a particular property,
either an operator unique to a training card or a repeated subtree
with a new operator. The two partitions overlap. These are descriptive
comparisons and do not establish which operator caused a shift.

### Reading and continuing a trial

`proposal.json` records the hypotheses. Only a complete run has `result.json`.
The reported mean is the paired score difference averaged over tables,
with a one-sided 95% Hoeffding lower bound for a single prespecified
comparison assuming independent shuffles. The example counts illustrate
usage and are not a power calculation. For small effects plan substantially
more tables. A positive lower bound with the trained pilot permits a second
comparison if requested. It uses disjoint seeds and new generated opponent
lists. The model and catalog must match the initial comparison. Only a
second successful comparison selects the proposal for `selected.txt`.
Otherwise the file retains the baseline. No result authorizes live promotion.

After a clean single-swap trial, replace `--shelf` with
`--next /tmp/standard-trial`, choose a fresh seed and a new `--out`.
The command checks the selected deck against the recorded hash and links
the previous report by digest. When the parent was retained, exploration
skips the exact cut/add pairs already tried for that list. When a new list
was confirmed, the search starts fresh and drops the old version's history.
Trials with incomplete games, no games or pending confirmation cannot feed
this loop. No outcomes are pooled or treated as training labels. For a
fresh comparison of the same swap use `--base` with the original list.

## Evaluate and decide separately from training

Export a fresh isolated candidate with actual PyTorch/CPU-ORT parity at every
required K graph (0/1/2/4/8), preserve its report and model hashes, then run a
zero-deal native load and actual bounded games. `export_onnx4.py --model DIR
--data DATA --check 32` is the PyTorch worker's CLI shape. Numerical parity is
not gameplay validity. Record raw/tactical mode, latency, caps, fallback
reasons, refusals and exact actor/deck/runtime identities.

Reserve fresh deal seeds before tuning, pair seats/decks and report all cases
with uncertainty at table-cluster level. Reused E1/E3 trigger cases and the
256-case reference are development diagnostics. Fresh seeds alone do not
establish unseen-card/deck generalization; require separate data lineage.
Do not turn evaluation fixtures, branch counterfactuals or held-out diagnostics
into training labels. Compare current source and candidate with the same
validator/runtime before attributing a metric difference to learning.

### Absolute duel target against the fair house

The separate Rust check in `baylee_train_ops::evaluation::fair_duel` currently
uses synthetic receipts. It cannot certify a model on its own. Before using
real games, independently verify the plan digest, model and runtime, house
profiles, resource limits, legal decks, round-robin schedule, excluded seeds
and engine receipts. Freeze the sample size before play. Keep development
games and earlier confirmation attempts out of the sample.

With the `play` feature, `baylee_train::fair_duel::register` derives the
private table plan in Standard, Highlander and Commander order. Pass
an independently allocated public run number, the frozen protocol digest,
three ordered pools with reserved shuffles and the complete exclusion set.
Archive the registration digest separately before the first game. Rebuild
the plan from the same inputs and match that digest before scoring.
Registration alone cannot verify the protocol or actual games.

For real deck lists, use `fair_duel::admission::admit` with the `deck-lab`
feature. Supply the original gateway rows including physical print and
copy choices, the complete trusted catalog snapshot and its UTC capture
second. A commander with a specific print goes in the main rows and is
also named in the commander list. Admission calls the ranked resolver,
checks legality and script coverage, and checks active blocks in all three
zones at capture time. The registration includes the entire serialized
snapshot and the ordered ranked deck digests. Check the origin and currency
of the snapshot independently. An old diagnostic snapshot is insufficient.
Use the immutable deck references from `Admitted::table` for both games
against each profile. Rebuilding the lists from card names loses print
identity and can change the initial libraries.

Round-robin deck positions start over in each format. The public table
index spans all three formats. Use `fair_duel::table_id` with that index
for both assignments and both opponents. The host derives two policy
seeds, one per physical seat. Never include a shuffle in the public ID.
Ranked setup draws the starting seat from the game RNG. Leave the starting
player unset and compare the resulting seat with the plan. Forcing even
the expected seat would skip a draw and change the shuffle.

With both `deck-lab` and `onnx`, `Admitted::deal` opens a recorded host
session with the network seat open for external actions. It rejects prints
without verified rules metadata, sets fair scouting and foresight, and
checks the actual house profile and policy seed after naming the table.
Keep the host and record private. Compare initial engine hashes across all
four deals. These checks cover setup only. Before scoring, independently
track the runtime settings, rejected actions and substitutions throughout
play. A rejected simulation branch does not count as a rejected game action.

Under `baylee-gamehost/simulation`, read `Session::foresight_enabled` to
check the table switch. Also check the house profile's effective tier.
An opening question may require no search. Sample `Session::house_refusals`
on the original session before dropping it. This counts rejected house
proposals before recovery, excluding stand-ins and search forks. Collect
the agent's own `fallbacks()` separately. Keep both counts with the
private record because accepted replay actions alone cannot recover them.
Check network actions at their call site. A change of controller invalidates
the game.

For the offline host use `Admitted::duel` with the registered decision
limit. For a neural seat call `Duel::initialize_network` exactly once,
before either seat plays. Set any independent policy seed beforehand.
The host uses the socket player's `init_own_deck_list` with only the
network seat's registered main, sideboard and commander counts in card
index order and the two public team assignments. This interface omits
deck names, printing metadata and per-copy choices. The host retains the
physical registration for play. Never pass the shared preset to the net.
The first authorized observation supplies starting life in each format.

For a strict raw diagnostic, call `RawPolicy::load` with an independently
pinned E10 or E11 `ModelIdentity` and a fixed depth from 1 to 8. This
loads a dedicated player with the exact catalog and greedy raw selection.
Keep the files immutable throughout play. Before any deal, load both the
observation and decision sessions. `RawPolicy::load` reuses the already
checked default graph at its depth and verifies additional graphs through
the inference loader. No observations or decisions run during this check.
Use `Duel::bind_raw` on a fresh host. It reseeds
the player with `policy_seed` on the public table ID suffixed by `/network`
and the physical seat, then initializes it and holds it for the game.
Before every decision `RawDuel::step` feeds the passive seat view to
the encoder's recurrent observation path. The encoder handles duplicate
views. A network question still receives its own deciding view. Only
strict neural and verified forced answers are accepted. The private
answer list includes their zero-based host decision positions.
`RawDuel::finish` requires a one-to-one match in order with the verified
record's network seat inputs. Positions include gaps for house decisions.
The private `RawRecord` keeps the original host record, the actual model
identity, catalog binding, policy seed, depth, every accepted answer's
provenance and separate neural and forced counts. Only neural answers
must report the configured depth. Both kinds must be greedy without
sampling probabilities. This diagnostic does not select a policy for confirmation.
The measured tactical configuration needs separate evaluation.

For a timed private diagnostic, pass the loaded policy and a positive
wall-time limit to `Duel::diagnose_raw` on a fresh deal. It calls
`bind_raw` itself. Fix both the time and decision limits in the protocol
before play. The monotonic clock starts before reseeding and initializing
the network and is checked before and after each step by either seat.
The last step must return strictly before the time limit. A rules ending
on the last allowed decision is valid if it finishes in time.

A successful `RawDiagnostic` keeps the private record, time limit and
elapsed time. The measurement excludes model loading, dealing, exact
replay and archival. Budget those separately and use an external process
deadline for the entire job, including blocked calls. A `DuelCap` error
means a capped run. Record other failures as aborted. Neither can supply
a score or a replacement game. Reserve diagnostic shuffles separately
from confirmation.

`Duel::step` checks the settings and both house counters before and
after a single decision. When both seats owe an answer, the house goes
first. The callback receives only the network seat's view. With no question
it observes and returns `None`. Otherwise it supplies its original action
or reports an error, including any network fallback. An error permanently
stops that session. A caller using individual steps must enforce the
separate time budget.
Game over alone is insufficient for scoring. Preserve and independently
verify the private record and terminal evidence before counting any game.

After a rules ending, `Duel::finish` consumes the original host and
returns a private, in-memory `HostRecord`. It checks the header and seat
assignment, action sources and numbering, the complete end line and the
winner, reason and turn observed by the host. It also requires exact
engine replay through the final hash. Truncated records, substitutions,
controller changes and concessions cannot be used. The recorded deck
lists, shuffles, actions and hashes must stay on the host. These checks
do not establish the model identity, timing or absence of corrections
inside an external policy. The complete comparison still needs an
independently verified archive of both host and policy evidence.

Play both Sharp and Expert in each of Standard, Highlander and Commander
under current ranked rules with fair scouting and foresight enabled. A
table fixes the decks in seat order, shuffle, house seeds and starting seat.
The network plays each seat once per opponent. Reject the entire comparison
if any required game is missing, duplicated, capped, aborted or unclean.

Average the two game scores per table, awarding half a point for a draw.
The provisional target is 60% of available points in every comparison.
For independent shuffles on this fixed schedule, subtract
`sqrt(ln(6 / 0.05) / (2 * tables))` from each mean, flooring at zero.
This gives simultaneous one-sided 95% lower bounds using Hoeffding's
inequality and a Bonferroni correction. Require all six bounds to reach
the target. This statement concerns the registered deck schedule only.
Do not extend the run based on intermediate scores.

### Keeping deck pairings separate from shuffles

A fresh seed set is fresh shuffles, not fresh pairings. `eval4` seats deck
`(table · seats + seat) mod n` whatever `--first-seed` is, so the test and the
fresh runs of one protocol meet the same pairs of decks: at two seats and an
even `n` a deck only ever meets one opponent. A 512-deal 1v1 run of the 78
constructed test decks covers 39 pairings, each deck piloted six or seven times
against the same partner. Read a fresh-seed result as a second sample of those
39 pairings, not of the deck pool.

On-policy collection (`--collection-purpose on-policy-training`, and any run
with `--shape all`) seats the expanded pool of its `--deck-split`, which a
collection must name `train`. Until 10.11.2026 that pool read every split of
the manifest: such collections seated the 85 test and 80 val decks of
`decks-20261107c` that hold no held-out card. Check a dataset's lineage by the
decks its games seated (`run.json` and the records), not by its flags.

```text
/absolute/pinned/paired_eval4 /absolute/candidate/eval.json /absolute/reference/eval.json --candidate-job /absolute/candidate/job.json --reference-job /absolute/reference/job.json --out /absolute/NEW/paired.json
```

The native comparator verifies completed jobs and matched evaluation inputs.
Changing K requires explicit `--allow-thinking-difference` and a declared
experiment. A development mean utility ranking or better imitation NLL does
not establish strength promotion. `publish_live_model4 --experiment DIR --out
MANIFEST` verifies a particular completed experiment layout before atomic live
selection; do not invoke it merely because training finished. A live selection
is frozen for the whole game. Preserve gateway 28766 until evidence and the
owner's current deployment scope support a change. Run both repository gates
with `DATABASE_URL` before pushing/landing; a historical green gate does not
cover subsequent contract changes.
