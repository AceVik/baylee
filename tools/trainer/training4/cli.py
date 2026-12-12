"""Supervised trainer argument parsing and architecture dispatch."""
import argparse
import math
import model4 as M
from .long_menus import LONG_MENU_LANES, MENU_LIMIT


def parse_args(default_architecture="v4"):
    global M
    ap = argparse.ArgumentParser(description="Train BayleeAI v4/v5 via stateful TBPTT distillation")
    ap.add_argument("--data", default="", help="Dataset directory produced by convert4 (not with --stream-manifest)")
    ap.add_argument("--stream-manifest", default="", metavar="DIR",
                    help="Stream mode: DIR holds manifest.json of `cargo tools stream-pack` and, as a fetcher delivers them "
                         "(verified, atomically renamed), common.tar, val.tar and train-NNN.tar. Training starts on the starter "
                         "shard and consumes the shards in manifest order, each once (one epoch); a missing shard is waited for "
                         "with a GPU keepalive. Resume records shard and position. Use --pilot-plan stream for the packed plan")
    ap.add_argument("--stream-poll", type=float, default=1.0, help="Seconds between looks for a missing shard (and between keepalive kernels)")
    ap.add_argument("--stream-wait-timeout", type=float, default=0.0, help="Fail if a shard is still missing after this many seconds (0 = wait)")
    ap.add_argument("--bc-replay-data", default="", help="Opt-in BC-only half-lane mixture: primary data stable table half0 + replay all (same path: complementary half1)")
    ap.add_argument("--bc-epoch-batches", type=int, default=0, help="Opt-in fixed BC mixture epoch: cycle exhausted source schedules; must cover both complete first passes (0 preserves ordinary tails)")
    ap.add_argument("--bc-advantage-weights", action="append", default=[], metavar="RATES.npz",
                    help="Advantage-weighted BC: rate files of `train_critic5 --rate-out` (one per fold; repeatable, "
                         "never overlapping) whose critic-of-the-other-fold advantage A = Q(s, a) - V(s) weights each "
                         "played single-choice target by clip(exp(A / beta), 0, clip). Forced decisions and every seat "
                         "of the house get weight 0; a decision without a rating refuses the run")
    ap.add_argument("--bc-advantage-beta", type=float, default=0.03, help="exp(A / beta), A in win probability")
    ap.add_argument("--bc-advantage-clip", type=float, default=5.0, help="Upper bound of the exponential weight")
    ap.add_argument("--bc-advantage-threshold", type=float, default=None, metavar="X",
                    help="Fallback mode: weight 1 where A > X, else 0 (instead of the exponential weight)")
    ap.add_argument("--bc-advantage-min-ess", type=float, default=0.30,
                    help="Refuse the run if the effective sample of the judged decisions falls below this share")
    ap.add_argument("--bc-advantage-other-weight", type=float, default=1.0,
                    help="Weight of decisions the move head does not judge (attackers, blockers, undefined sides)")
    ap.add_argument("--bc-advantage-with-offsets", action="store_true",
                    help="Use A from the pilot-offset columns of the rate files instead of the calibrated ones")
    ap.add_argument("--bc-advantage-any-dataset", action="store_true",
                    help="Join the rate files to this dataset by game, seat and cursor although they rated another "
                         "conversion of it (the ids must be the same)")
    ap.add_argument("--bc-advantage-probe", action="store_true",
                    help="Only report, per source and pilot class, the weight distribution and the share of "
                         "decisions with |A| > beta (Fable plan 6 Vorprobe), then exit; trains nothing")
    ap.add_argument("--bc-advantage-probe-out", default="", help="Also write the probe's JSON here")
    ap.add_argument("--validation-data", default="", help="Separate immutable validation dataset; reuses its cache while training packages change")
    ap.add_argument("--out", required=True, help="Output checkpoint directory")
    ap.add_argument("--init", default="", help="Optional initial checkpoint directory (e.g. Phase A)")
    ap.add_argument("--init-state", default="", help="Continue weights/optimizer from last.pt on a new package; reset recurrent lanes and sampler")
    ap.add_argument("--d-model", type=int, default=512)
    ap.add_argument("--layers", "--n-layers", dest="layers", type=int, default=8)
    ap.add_argument("--heads", "--n-heads", dest="heads", type=int, default=8)
    ap.add_argument("--d-ff", type=int, default=0, help="FFN width (0 = 4 * d_model)")
    ap.add_argument("--batch-size", type=int, default=4)
    ap.add_argument("--validation-batch-size", type=int, default=0, help="Validation lanes (0=training batch size); keep fixed when comparing training batch sizes")
    ap.add_argument("--unroll", "--unroll-len", dest="unroll", type=int, default=16)
    ap.add_argument("--thinking-steps", type=int, default=2)
    ap.add_argument("--report-depths", type=lambda v: tuple(int(k) for k in v.split(",")), default=(1, 2, 4, 8),
                    help="Validation depths, comma-separated; each is a complete pass and K2 always selects snapshots")
    ap.add_argument("--nondeterministic-kernels", action="store_true",
                    help="Use PyTorch's default CUDA kernels: several times faster scatter/gather, "
                         "but a rerun is not bit-identical; bound into the resume contract")
    ap.add_argument("--depth-schedule", choices=("fixed", "legacy_frame_cycle"), default=None,
                    help="Explicit versioned decision-depth mode; checkpoint selection always uses K2")
    ap.add_argument(
        "--thinking-curriculum",
        action="store_true",
        help="Legacy frame cycle K=(1,2,4,8)[(optimizer_step+frame)%%4]; not a progressive curriculum",
    )
    ap.add_argument("--epochs", type=int, default=3)
    ap.add_argument("--max-steps", type=int, default=0, help="Stop after N optimizer steps if > 0")
    ap.add_argument("--max-shards", type=int, default=0, help="Limit shards loaded (0 = all)")
    ap.add_argument("--lr", type=float, default=3e-4)
    ap.add_argument("--relational-lr", type=float, default=0., help="Opt-in v5 inner learning rate; zero preserves original optimizer groups")
    ap.add_argument("--relational-output-lr", type=float, default=0., help="Relational output learning rate; zero inherits --relational-lr")
    ap.add_argument("--relational-warmup-steps", type=int, default=0, help="Linear warmup of relational groups over global optimizer updates")
    ap.add_argument("--max-entities", type=int, default=M.MAX_ENTITIES)
    ap.add_argument("--num-workers", type=int, default=0)
    ap.add_argument("--loader-timeout", type=float, default=900.,
                    help="Seconds a loader worker may take for a batch before the run fails (a worker that cannot "
                         "hand its batch over, e.g. shared memory exhausted, would otherwise leave the run waiting forever); 0 = wait")
    ap.add_argument("--seed", type=int, default=42)
    ap.add_argument("--resume", default="", help="Resume an atomic last.pt checkpoint")
    ap.add_argument("--checkpoint-every", type=int, default=100)
    ap.add_argument("--validation-every", type=int, default=1000)
    ap.add_argument("--checkpoint-selection", choices=("policy", "combined", "distill_n_ne_r", "distill_advantage"),
                    default="policy",
                    help="Supervised snapshot criterion; match evaluation is still required for promotion. "
                         "distill_n_ne_r (with --distill-bundle): top-1 agreement with R where N != R at distilled "
                         "kinds; distill_advantage (with --distill-advantage): the mean of the top-1 being R where "
                         "the probes put R ahead and N where they put N ahead")
    ap.add_argument("--validate-initial", action="store_true", help="Include the untouched initial policy in checkpoint selection")
    ap.add_argument("--activation-checkpointing", action="store_true")
    ap.add_argument("--offload-checkpoint-inputs", action="store_true", help="Offload CUDA checkpoint inputs to pinned CPU memory; requires activation checkpointing, preserves the full-unroll graph")
    ap.add_argument("--saved-activation-layers", type=int, default=0, help="Keep the last N trunk layers' activations instead of recomputing them; uses more VRAM")
    ap.add_argument("--async-checkpoint", action="store_true", help="Stage one immutable last.pt snapshot and write it in the background")
    ap.add_argument("--time-budget-seconds", type=float, default=0)
    ap.add_argument("--dropout", type=float, default=0.0)
    ap.add_argument("--reference-execution", action="store_true", help="Use the original synchronized execution for A/B checks")
    ap.add_argument("--fused-optimizer", action="store_true", help="Fuse CUDA AdamW kernels; benchmark before enabling")
    ap.add_argument("--board-chunk", type=int, default=1, help="Independent observation encodings per trunk call; recurrence remains sequential")
    ap.add_argument("--board-token-budget", type=int, default=0,
                    help="Shrink --board-chunk per batch so one trunk call holds at most this many tokens (0 = fixed chunk)")
    ap.add_argument("--compile-regions", action="store_true", help="Compile repeated transformer/thinking blocks with TorchInductor")
    ap.add_argument("--compile-readouts", action="store_true", help="Also compile recurrent updates and action/value readouts; requires --compile-regions")
    ap.add_argument("--cache-thinking-kv", action="store_true", help="Reuse this decision's board attention projections across thinking steps")
    ap.add_argument("--prune-unused-policy-heads", action="store_true", help="Skip only policy heads that contribute nothing to this frame's loss")
    ap.add_argument("--long-menu-candidates", type=int, default=MENU_LIMIT,
                    help="A step sends the lanes whose longest menu has more candidates than this through the net apart "
                         "(narrow lane batches), so one name-a-card frame no longer pads every lane; 0 = whole batch. "
                         "Not for distillation, window training, the passive gradient window, the thinking loss, dropout or frozen weights")
    ap.add_argument("--long-menu-lanes", type=int, default=LONG_MENU_LANES, help="Lanes in one part of long-menu lanes")
    ap.add_argument("--decision-chunk", type=int, default=1, help="Group independent readouts after causal memory updates; requires grouped boards and dropout=0")
    ap.add_argument("--gpu-prefetch", type=int, choices=range(4), default=0, help="Future CUDA input batches on a separate copy stream (0=off, 1=double buffer)")
    ap.add_argument("--freeze-trunk", action="store_true", help="Freeze board encoder, transformer trunk, recurrent memory, and critic; train only action/policy heads")
    ap.add_argument("--encoder-version", type=int, choices=(7, 8, 9, 10, 11), default=7)
    ap.add_argument("--encoder-warmstart-to10", action="store_true", help="Fresh E7 weights-only transfer to Encoder10; requires --init")
    ap.add_argument("--encoder-warmstart-to11", action="store_true",
                    help="Fresh Encoder10 weights-only transfer to Encoder11; the appended columns start at zero, so the source's outputs are reproduced; requires --init")
    ap.add_argument("--new-columns-lr", type=float, default=None, metavar="LR",
                    help="Encoder11 only: its own AdamW group, at this rate, for exactly the input columns Encoder 11 added "
                         "(entity_proj.0 and cand_proj.0 beyond the Encoder 10 widths); default: the rate of --lr. "
                         "Logs their L2 norm at start and end")
    ap.add_argument("--pilot-plan", default="", metavar="PLAN.json",
                    help="H2: the pilot plan of `h2_plan` (pilot class of every seat, weight scale of every game). The net gets a "
                         "zero-initialised pilot table (one vector per listed class and `unknown`) added to the viewing seat's token; "
                         "--init is a net without one, kept exactly; the table is not anchored")
    ap.add_argument("--pilot-lr", type=float, default=None, metavar="LR",
                    help="With --pilot-plan: its own AdamW group, without weight decay, for the pilot table; default: the rate of --lr")
    ap.add_argument("--train-candidate-column", type=int, default=None, metavar="SLOT",
                    help="Train only this input column of the candidate projection, from zero: every other parameter stays frozen, so a candidate with the slot at zero scores as before")
    ap.add_argument("--train-rules-only", action="store_true",
                    help="Train only the rule encoder (rules.*) through the network as --init gave it; every other weight stays frozen")
    ap.add_argument("--anchor-l2", type=float, default=0.,
                    help="Add this times the squared distance of every trainable weight from its --init value (L2-SP); replaces weight decay in the plain optimizer groups (relational groups keep theirs); needs --init")
    ap.add_argument("--anchor-kl", type=float, default=0.,
                    help="Add this times KL(r1 || student) at the net seat's decisions that carry no positive policy "
                         "weight (source Net or Search, a genuine choice; House, Forced and External frames never), r1 "
                         "being a frozen copy of the --init weights on the same inputs and its own memory stream "
                         "(training4.anchor). Holds the net's own answers while a search-distillation dataset moves "
                         "the few it changes; needs --init; its --resume names --init again, like --anchor-l2. "
                         "0 = off")
    ap.add_argument("--precision", choices=("bf16", "fp32"), default="bf16",
                    help="bf16: autocast on CUDA where supported (as ever); fp32: no autocast, in training and in "
                         "the validation this trainer runs")
    ap.add_argument("--encoder-warmstart-to9", action="store_true", help="Fresh E7/E8 weights-only transfer; zero new trainable global columns, no behavior-equivalence claim")
    ap.add_argument("--encoder-warmstart-from7", action="store_true", help="Explicit new Encoder8 experiment: load Encoder7 weights only; never resume/relabel")
    ap.add_argument("--architecture", choices=("v4", "v5"), default=default_architecture)
    ap.add_argument("--relational-steps", type=int, choices=range(5), default=2)
    ap.add_argument("--relational-revision", type=int, choices=(1, 2), default=2)
    from .supervised_options import add_options, configuration
    add_options(ap)
    ap.add_argument("--compact-thinking-rows",action="store_true",help="Opt-in thinking only for CPU-planned valid decision rows; requires deferred execution and dropout=0")
    ap.add_argument("--candidate-context-revision", type=int, choices=(1, 2, 3), default=1,
                    help="2: menu-context gate; 3: gate plus candidate-to-board attention")
    ap.add_argument("--candidate-context-warmstart", action="store_true", help="Explicit weights-only candidate context revision 1 to 2 transfer")
    ap.add_argument("--thinking-revision", type=int, choices=(1, 2), default=1,
                    help="2: deliberation over the answers (model5.deliberation); --thinking-steps is then the "
                         "scratchpad depth of the trunk and the block runs --deliberation-steps")
    ap.add_argument("--deliberation-steps", type=int, default=4)
    ap.add_argument("--deliberation-width", type=int, default=256)
    ap.add_argument("--deliberation-candidates", type=int, default=16)
    ap.add_argument("--deliberation-no-feedback", action="store_true",
                    help="Ablation: the block never reads its previous proposal")
    ap.add_argument("--thinking-warmstart", action="store_true",
                    help="Explicit weights-only transfer from a thinking revision 1 checkpoint; the block starts at a zero correction")
    ap.add_argument("--train-thinking-only", action="store_true",
                    help="Train only the deliberation block; every other weight stays frozen")
    ap.add_argument("--think-supervision", action="store_true",
                    help="Add the per-step terms of training4.think_loss (deep supervision, improvement, confidence, consequence)")
    ap.add_argument("--think-deep-weight", type=float, default=1.0)
    ap.add_argument("--think-improve-weight", type=float, default=0.5)
    ap.add_argument("--think-improve-margin", type=float, default=0.0)
    ap.add_argument("--think-confidence-weight", type=float, default=0.25)
    ap.add_argument("--think-consequence-weight", type=float, default=0.1)
    ap.add_argument("--thinking-lr", type=float, default=0.,
                    help="Learning rate of the deliberation block alone (0 = --lr); a block attached by "
                         "--thinking-warmstart is fresh and is also left out of --anchor-l2")
    from .learner_options import add_learner_options, check_learner_options
    add_learner_options(ap)
    args = ap.parse_args()
    if bool(args.data) == bool(args.stream_manifest):
        ap.error("exactly one of --data and --stream-manifest is required")
    if args.stream_manifest:
        from .stream import check_options
        check_options(args, ap)
    check_learner_options(args, ap)
    if args.depth_schedule == "fixed" and args.thinking_curriculum:
        ap.error("--depth-schedule fixed conflicts with --thinking-curriculum")
    args.depth_schedule = args.depth_schedule or ("legacy_frame_cycle" if args.thinking_curriculum else "fixed")
    args.thinking_curriculum = args.depth_schedule == "legacy_frame_cycle"
    args.supervised_loss = configuration(args, ap)
    if args.architecture == "v5":
        import model5 as M
    else:
        import model4 as M
    identity = ({"architecture": M.ARCHITECTURE, "model_family": "v5"}
                if args.architecture == "v5" else {})
    # --resume with --init is for an anchored run (`--anchor-l2`): its anchor is the --init weights.
    if sum(bool(v) for v in (args.init, args.init_state, args.resume)) > 1 and not (
            (args.anchor_l2 or args.anchor_kl) and args.init and args.resume and not args.init_state):
        ap.error("Choose one of --init, --init-state or --resume (--resume with --init only with --anchor-l2 "
                 "or --anchor-kl)")
    from encoder_contract import validate_encoder
    try:
        validate_encoder(args.encoder_version, model_version=M.MODEL_VERSION,
                         relational_revision=args.relational_revision,
                         candidate_context_revision=args.candidate_context_revision,
                         global_feat_width=82 if args.encoder_version == 9 else 80)
    except ValueError as error:
        ap.error(str(error))
    if args.encoder_version in (8, 9) and args.init_state:
        ap.error("Encoder8 package continuation is unsupported; use --init or --resume")
    if args.encoder_warmstart_from7 and (args.encoder_version != 8 or not args.init or args.resume or args.init_state):
        ap.error("--encoder-warmstart-from7 requires --encoder-version 8 and --init only")
    if args.encoder_warmstart_to10 and (args.encoder_version != 10 or not args.init or args.resume or args.init_state):
        ap.error("--encoder-warmstart-to10 requires Encoder10 and --init only")
    if args.encoder_warmstart_to11 and (args.encoder_version != 11 or not args.init or args.resume or args.init_state):
        ap.error("--encoder-warmstart-to11 requires Encoder11 and --init only")
    if args.new_columns_lr is not None:
        if args.encoder_version != 11 or args.relational_lr > 0 or args.thinking_lr or args.freeze_trunk \
                or args.train_candidate_column is not None or not args.new_columns_lr > 0:
            ap.error("--new-columns-lr is a positive rate for Encoder11 without relational/thinking rates, --freeze-trunk or --train-candidate-column")
    if args.pilot_plan:
        if (args.architecture != "v5" or not args.init or args.init_state or args.encoder_warmstart_to11 or args.thinking_warmstart
                or args.candidate_context_warmstart or args.encoder_warmstart_to9 or args.encoder_warmstart_to10
                or args.encoder_warmstart_from7 or args.freeze_trunk or args.relational_lr > 0 or args.train_candidate_column is not None
                or args.bc_replay_data or args.distill_bundle):
            ap.error("--pilot-plan needs v5 and --init (a net without a pilot table) alone, without other transfers, "
                     "--init-state, --freeze-trunk, relational rates, --train-candidate-column or mixtures")
        from h2_pilots import PLAN_VERSION
        import hashlib
        from pathlib import Path
        identity["pilot_plan"] = dict(version=PLAN_VERSION, sha256=hashlib.sha256(Path(args.pilot_plan).expanduser().read_bytes()).hexdigest())
    elif args.pilot_lr is not None:
        ap.error("--pilot-lr needs --pilot-plan")
    if args.pilot_lr is not None and not (math.isfinite(args.pilot_lr) and args.pilot_lr > 0):
        ap.error("--pilot-lr is a finite positive rate")
    if args.train_candidate_column is not None:
        if not (args.init or args.resume) or args.init_state or args.freeze_trunk or args.relational_lr > 0:
            ap.error("--train-candidate-column needs --init or --resume, without --init-state, --freeze-trunk or relational rates")
        if not 0 <= args.train_candidate_column < M.CAND_FEAT_WIDTH:
            ap.error("--train-candidate-column names no candidate slot")
        identity["candidate_column"] = args.train_candidate_column
    if args.train_rules_only:
        if (not (args.init or args.resume) or args.init_state or args.freeze_trunk or args.relational_lr > 0
                or args.train_candidate_column is not None):
            ap.error("--train-rules-only needs --init or --resume, without --init-state, --freeze-trunk, "
                     "--train-candidate-column or relational rates")
        identity["train_parts"] = "rules"
    if args.anchor_l2:
        if not math.isfinite(args.anchor_l2) or args.anchor_l2 < 0 or not args.init or args.init_state:
            ap.error("--anchor-l2 needs a finite nonnegative weight and --init, without --init-state: its anchor is the "
                     "--init weights, which a --resume of the run names again")
        identity["anchor_l2"] = args.anchor_l2
    if args.anchor_kl:
        if not math.isfinite(args.anchor_kl) or args.anchor_kl < 0 or not args.init or args.init_state:
            ap.error("--anchor-kl needs a finite nonnegative weight and --init, without --init-state: its reference "
                     "is the --init weights, which a --resume of the run names again")
        if (args.distill_bundle or args.reference_execution or args.window_burn_in >= 0 or args.passive_grad_window >= 0
                or args.thinking_revision == 2 or args.bc_replay_data or args.freeze_trunk
                or args.train_candidate_column is not None or args.train_rules_only):
            ap.error("--anchor-kl is not combined with --distill-bundle (it has its own KL), --reference-execution, "
                     "window training, --passive-grad-window, --thinking-revision 2, --bc-replay-data, --freeze-trunk, "
                     "--train-candidate-column or --train-rules-only")
        identity["anchor_kl"] = args.anchor_kl
    elif args.anchor_kl < 0:
        ap.error("--anchor-kl must be nonnegative")
    if args.precision != "bf16":
        identity["precision"] = args.precision
    loss_weights = (args.value_weight, args.auxiliary_weight)
    if loss_weights != (.5, .25):
        identity["loss_weights"] = dict(value=args.value_weight, auxiliary=args.auxiliary_weight)
    if args.encoder_warmstart_to9 and (args.encoder_version != 9 or not args.init or args.resume or args.init_state or args.encoder_warmstart_from7 or args.candidate_context_warmstart or args.freeze_trunk):
        ap.error("--encoder-warmstart-to9 requires Encoder9 and --init only, with trainable trunk and no simultaneous transfer")
    if args.candidate_context_revision >= 2 and (args.architecture != "v5" or args.relational_revision != 2):
        ap.error("Candidate context revision 2+ requires v5 relational revision 2")
    if args.candidate_context_revision == 3 and args.encoder_version == 9:
        ap.error("Candidate context revision 3 is an Encoder7/8 contract")
    if args.candidate_context_warmstart and (not args.init or args.resume or args.init_state or args.encoder_warmstart_from7 or args.architecture != "v5" or args.relational_revision != 2 or args.candidate_context_revision < 2):
        ap.error("Candidate context warmstart requires v5 relational2 candidate2+ and --init only; no simultaneous encoder transfer")
    args.think_loss = None
    if args.thinking_revision == 2:
        if args.architecture != "v5" or args.relational_revision != 2 or args.thinking_curriculum:
            ap.error("Thinking revision 2 requires v5 relational revision 2 and a fixed depth schedule")
        if args.init_state:
            ap.error("Thinking revision 2 starts from --init or --resume")
        # Every pass of this trainer runs the trunk's scratchpad depth and the
        # block's configured steps; per-step quality is read from the trace.
        args.report_depths = (args.thinking_steps,)
        identity["thinking"] = {"contract": "deliberation_v1"}
        if args.think_supervision:
            if args.decision_chunk <= 1:
                ap.error("--think-supervision reads the trace of deferred readouts: needs --decision-chunk > 1")
            from .think_loss import ThinkLossConfig
            try:
                args.think_loss = ThinkLossConfig(args.think_deep_weight, args.think_improve_weight,
                                                  args.think_improve_margin, args.think_confidence_weight,
                                                  args.think_consequence_weight)
            except ValueError as error:
                ap.error(str(error))
            identity["thinking"]["loss"] = args.think_loss.to_dict()
        if args.train_thinking_only:
            if (not (args.init or args.resume) or args.freeze_trunk or args.relational_lr > 0
                    or args.train_candidate_column is not None or args.train_rules_only):
                ap.error("--train-thinking-only needs --init or --resume and no other partial-training flag")
            identity["train_parts"] = "thinking"
        if args.train_thinking_only and (args.train_policy_head_only or args.adapter_on_candidate_head
                                         or args.trainable_trunk_from_layer >= 0):
            ap.error("--train-thinking-only trains the block alone; with the head or the upper trunk the "
                     "block trains beside them without it")
        if args.adapter_on_candidate_head and args.think_supervision:
            ap.error("The candidate adapter leaves the deliberation block frozen; nothing to supervise")
    elif (args.thinking_warmstart or args.train_thinking_only or args.think_supervision
          or args.deliberation_no_feedback or args.thinking_lr):
        ap.error("Deliberation flags require --thinking-revision 2")
    if args.thinking_warmstart and (not args.init or args.resume or args.candidate_context_warmstart
                                    or args.encoder_warmstart_from7 or args.encoder_warmstart_to9
                                    or args.encoder_warmstart_to10 or args.encoder_warmstart_to11):
        ap.error("--thinking-warmstart requires --init only and no simultaneous transfer")
    from .depth_schedule import DepthSchedule
    try:
        DepthSchedule.from_training(args.thinking_steps, args.thinking_curriculum, args.report_depths,
                                    not args.nondeterministic_kernels)
    except ValueError as error:
        ap.error(str(error))
    identity["encoder_version"] = args.encoder_version
    if args.bc_advantage_probe and not args.bc_advantage_weights:
        ap.error("--bc-advantage-probe reads --bc-advantage-weights")
    if args.bc_advantage_weights and (args.bc_replay_data or args.window_burn_in >= 0):
        ap.error("--bc-advantage-weights is not combined with --bc-replay-data or windows")
    if args.bc_advantage_weights and (not args.bc_advantage_beta > 0 or not args.bc_advantage_clip > 0
                                      or args.bc_advantage_other_weight < 0 or not 0 <= args.bc_advantage_min_ess <= 1):
        ap.error("Invalid --bc-advantage settings")
    if args.long_menu_candidates < 0 or args.long_menu_lanes < 1:
        ap.error("--long-menu-candidates is nonnegative and --long-menu-lanes positive")
    if args.batch_size < 1 or args.validation_batch_size < 0:
        ap.error("Training batch size must be positive; validation batch size must be nonnegative")
    if args.bc_epoch_batches < 0 or (args.bc_epoch_batches and not args.bc_replay_data):
        ap.error("--bc-epoch-batches requires --bc-replay-data and nonnegative batches")
    if args.bc_replay_data and (not args.validation_data or args.batch_size%2 or args.batch_size<2 or args.init_state or args.max_shards):
        ap.error("--bc-replay-data requires separate validation, even B>=2, full shards and no --init-state")
    args.validation_batch_size = args.validation_batch_size or args.batch_size
    if args.compile_readouts and not args.compile_regions:
        ap.error("--compile-readouts requires --compile-regions")
    if not 0 <= args.saved_activation_layers <= args.layers:
        ap.error("--saved-activation-layers must be between zero and --layers")
    if args.saved_activation_layers and not args.activation_checkpointing:
        ap.error("--saved-activation-layers requires --activation-checkpointing")
    if args.offload_checkpoint_inputs and not args.activation_checkpointing:
        ap.error("--offload-checkpoint-inputs requires --activation-checkpointing")

    if args.decision_chunk > 1 and (args.reference_execution or args.board_chunk < 2 or args.dropout != 0):
        ap.error("--decision-chunk > 1 requires --board-chunk >= 2, dropout=0 and optimized execution")
    if args.compact_thinking_rows and (args.dropout != 0 or args.decision_chunk <= 1):
        ap.error("--compact-thinking-rows requires --decision-chunk >1 and dropout=0")
    if args.decision_chunk < 1:
        ap.error("--decision-chunk must be positive")

    return args, M, identity
