"""Playernet v4 Supervised Trajectory Distillation Trainer (`train4.py`).

Trains `PlayerNet4` over unrolled `(game_id, seat)` trajectory segments `[B, U]`
using bf16 mixed precision on CUDA:
- Streams consecutive segments per batch lane via `StatefulBatchSampler4` and
  carries `h = h.detach()` across segment boundaries, resetting `h[b]` only when
  `is_new_traj[b]` is True (`P0-4`).
- Computes multi-head policy loss weighted by `loss_weight` (`SingleChoice`
  cross-entropy, `SubsetPick` free-mask binary cross-entropy, `PairPick`
  free-mask binary cross-entropy, `ScalarValue` MSE) + multiplayer side-utility
  value MSE + self-supervised `AuxTargets4` MSE (`P0-3`, `P0-4`, `P1-9`).
- Saves `net.pt` and `meta.json` in `--out`.
"""

from __future__ import annotations

import contextlib
import functools
import json
import os
import time
import random
import numpy as np
from pathlib import Path

import torch
from torch.utils.data import DataLoader

import dataset4 as D4
import model4 as M
from checkpoint4 import atomic_save, rng_state, restore_rng, move_optimizer
from torch_io4 import atomic_json


from .loss import compute_step_loss
from .validation import evaluate
from .validation_device import evaluate_device
from .device_loss import compute_device_loss, compute_unroll_device_loss
from .execution import plan_batch, transfer_batch, encode_boards, compile_regions, pilot_kwargs
from .deferred import deferred_readouts
from .prefetch import prefetch_batches
from .checkpoint_async import AsyncCheckpointWriter
from .depth_schedule import DepthSchedule, evaluate_depths
from .objective import selection_score, check_resume_objective
from .optimizer_groups import build_optimizer_groups, check_resume_schedule
from .optimizer_step import update_parameters
from .candidate_column import carries_column
from .phase_profile import NullProfile, PhaseProfile
from .long_menus import Expanded, blockers, lane_parts, menu_sizes, split_step


def main(default_architecture="v4") -> None:
    global M
    from .cli import parse_args
    args, M, identity = parse_args(default_architecture)
    if args.bc_advantage_probe:
        # Reads the rate files alone: nothing is loaded, nothing trains.
        from .advantage_weights import Rates, probe, probe_text
        report = probe(Rates(args.bc_advantage_weights), args.bc_advantage_beta, args.bc_advantage_clip,
                       args.bc_advantage_threshold, args.bc_advantage_with_offsets, args.bc_advantage_min_ess)
        print(probe_text(report), flush=True)
        if args.bc_advantage_probe_out:
            Path(args.bc_advantage_probe_out).expanduser().write_text(json.dumps(report, indent=1, sort_keys=True))
        return
    loss_config = args.supervised_loss
    from .supervised_options import auxiliary_readout

    # Deterministic CUDA scatter/reduction kernels make a rerun bit-identical;
    # the run's depth contract records the choice and resume must repeat it.
    os.environ.setdefault("CUBLAS_WORKSPACE_CONFIG", ":4096:8")
    torch.use_deterministic_algorithms(not args.nondeterministic_kernels)
    torch.set_num_threads(4)
    torch.manual_seed(args.seed)
    np.random.seed(args.seed)
    random.seed(args.seed)
    out_dir = Path(args.out).expanduser()
    out_dir.mkdir(parents=True, exist_ok=True)
    data_dir = Path(args.data).expanduser() if args.data else None

    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    use_bf16 = device.type == "cuda" and torch.cuda.is_bf16_supported() and args.precision == "bf16"

    stream = None
    if args.stream_manifest:
        # Start fast, stream the rest: the validation shard and the starter shard now, the others as they arrive (training4.stream).
        from . import stream as S
        stream = S.Shards(args.stream_manifest, device, args.stream_poll, args.stream_wait_timeout)
        opener = S.Opener(stream.work, args.encoder_version, args.unroll, args.max_entities, args.pilot_plan)
        validation_dir = stream.val_dir()
        stream.train_dir(0)
        starter = opener(0)
        train_ds = S.StreamDataset(opener, stream.fingerprint, starter.structure, len(starter))
        starter.store.close()
        train_sampler = S.StreamSampler(stream, opener, args.batch_size, args.seed)
        train_sampler.prepare_estimate()
        print(f"[stream] {len(stream.entries)} shards, val and starter ready; estimated {len(train_sampler)} batches", flush=True)
    else:
        validation_dir = Path(args.validation_data).expanduser() if args.validation_data else data_dir
        train_ds = D4.TrajectoryDataset4(
            data_dir,
            encoder_version=args.encoder_version,
            split="train",
            unroll_len=args.unroll,
            max_entities=args.max_entities,
            max_shards=args.max_shards,
        )
    val_ds = D4.TrajectoryDataset4(
        validation_dir,
        encoder_version=args.encoder_version,
        split="val",
        unroll_len=args.unroll,
        max_entities=args.max_entities,
        max_shards=1 if args.max_shards > 0 else 0,
    )
    if len(train_ds) == 0 or len(val_ds) == 0:
        raise ValueError("Nonempty separate training and validation trajectories are required")
    if train_ds.structure.digest != val_ds.structure.digest:
        raise ValueError("Training and validation use different public rule catalogs")
    # bundle_distillation_v1 labels train only under --distill-bundle, which reads
    # nothing else; set before any loader copies the datasets into workers.
    from .distill import check_datasets
    check_datasets((train_ds, val_ds), args.distill_bundle, args.distill_teacher)
    if args.distill_bundle:
        # Coarse answer classes beside the shards, outside the store's fingerprint, read
        # wherever the dataset has them: --distill-coarse trains on them, validation counts
        # chains on them, and training reports the pass drift at its chain starts. With
        # coarse distillation off they change no loss term.
        from .coarse import CoarseClasses
        from .distill_probe import Probes, check_splits, named
        for dataset in (train_ds, val_ds):
            directory = getattr(dataset, "data_dir", None)
            sidecar = None if directory is None else Path(directory) / "bundle-distill"
            present = sidecar is not None and (sidecar / "coarse-classes.json").is_file()
            if args.distill_coarse and not present:
                raise ValueError("--distill-coarse needs the dataset's bundle-distill/coarse-classes sidecar")
            if present:
                dataset.coarse = CoarseClasses.load(sidecar)
            # The probe sidecar, wherever meta.json names it: --distill-advantage trains on it,
            # validation reads the student's answers where R or N is ahead. Fails closed.
            probe = named(getattr(dataset, "meta", None))
            if args.distill_advantage and (probe is None or sidecar is None):
                raise ValueError("--distill-advantage needs datasets whose meta.json names their probe sidecar "
                                 "(bundle_distillation.probe, bundle-distill/probe.*), training and validation")
            if probe is not None and sidecar is not None:
                dataset.probes = Probes.load(sidecar, probe)
                if present:
                    dataset.probes.check_recorded(dataset.coarse)
        if args.distill_advantage:
            # Before anything trains: probes to learn from, and both sides of them to select on.
            probe_counts = check_splits(train_ds, val_ds, args.distill_advantage_min_worlds)
            print("[distill] probes " + json.dumps(probe_counts), flush=True)

    if stream is None:
        train_sampler = D4.StatefulBatchSampler4(
            train_ds, batch_size=args.batch_size, shuffle=True, seed=args.seed
        )
    if args.bc_replay_data:
        from .bc_mixture import BCMixture, BCMixtureSampler
        replay_path = Path(args.bc_replay_data).expanduser()
        replay = train_ds if replay_path.resolve() == data_dir.resolve() else D4.TrajectoryDataset4(
            replay_path, encoder_version=args.encoder_version, split="train", unroll_len=args.unroll, max_entities=args.max_entities)
        train_ds = BCMixture(train_ds, replay, val_ds, args.batch_size)
        train_sampler = BCMixtureSampler(train_ds, args.batch_size, args.seed, args.bc_epoch_batches)
        identity["bc_mixture"] = train_ds.contract
    print(f"[train4] plan: batches_per_epoch={len(train_sampler)} epochs={args.epochs} "
          f"total_steps={len(train_sampler) * args.epochs if args.max_steps <= 0 else min(args.max_steps, len(train_sampler) * args.epochs)}", flush=True)
    from .aux_mask import mark_cut_records
    cut_games = {name: mark_cut_records(dataset) for name, dataset in (("training", train_ds), ("validation", val_ds))}
    if any(cut_games.values()):
        if loss_config.version != 5:
            raise ValueError("Cut records (value_prefix markers) need --loss-version 5: only it masks their auxiliary targets")
        print("[aux-mask] games cut at a replay divergence, auxiliary targets masked: " + json.dumps(cut_games), flush=True)
        identity["aux_mask_cut_records"] = "value_prefix_v1"
    if args.bc_advantage_weights:
        from .advantage_weights import AdvantageWeights
        advantage = AdvantageWeights(args.bc_advantage_weights, args.bc_advantage_beta, args.bc_advantage_clip,
                                     args.bc_advantage_threshold, args.bc_advantage_min_ess,
                                     args.bc_advantage_other_weight, args.bc_advantage_with_offsets,
                                     args.bc_advantage_any_dataset)
        advantage_report = advantage.apply(train_ds)
        identity["bc_advantage_weights"] = advantage.contract()
        from .advantage_weights import probe
        print("[bc-advantage] " + json.dumps(dict(
            dataset=advantage_report, sources=probe(advantage.rates, args.bc_advantage_beta, args.bc_advantage_clip,
                                                    args.bc_advantage_threshold, args.bc_advantage_with_offsets,
                                                    args.bc_advantage_min_ess)["sources"]), sort_keys=True), flush=True)
    val_sampler = D4.StatefulBatchSampler4(
        val_ds, batch_size=args.validation_batch_size, shuffle=False, seed=args.seed
    )

    windows = None
    if args.window_burn_in >= 0:
        from .windows import WindowTraining
        windows = WindowTraining(train_ds, args.window_burn_in, args.window_length, args.batch_size, args.seed,
                                 args.window_entity_buckets, args.window_epoch_fraction)
        train_sampler = windows.sampler
        identity["window_learner"] = dict(burn_in=args.window_burn_in, length=args.window_length,
                                          entity_buckets=args.window_entity_buckets,
                                          state_refresh=args.window_state_refresh, version=1)
        print("[windows] plan " + json.dumps(windows.statistics), flush=True)
    if args.passive_grad_window >= 0:
        identity["passive_grad_window"] = args.passive_grad_window

    nw = args.num_workers if len(train_ds) >= 32 else 0
    train_loader = DataLoader(
        train_ds if windows is None else windows.lanes,
        batch_sampler=train_sampler,
        generator=torch.Generator().manual_seed(args.seed + 1000),
        # Lanes with a long menu travel apart from the others' padded inputs (B17); the loop puts a batch
        # that is not split back together.
        collate_fn=functools.partial(D4.collate_trajectories, menu_limit=args.long_menu_candidates),
        num_workers=nw,
        timeout=args.loader_timeout if nw else 0,
        pin_memory=(device.type == "cuda"),
        persistent_workers=(nw > 0),
    )
    val_loader = DataLoader(
        val_ds,
        batch_sampler=val_sampler,
        generator=torch.Generator().manual_seed(args.seed + 2000),
        # Narrow between worker and loop like training's; `Expanded` puts each batch back to the one
        # every lane's width gives before an evaluator reads it (bit-identical to the unlimited collation).
        collate_fn=functools.partial(D4.collate_trajectories, menu_limit=args.long_menu_candidates),
        num_workers=min(nw, 2),
        timeout=args.loader_timeout if nw else 0,
        pin_memory=(device.type == "cuda"),
    )
    val_loader = Expanded(val_loader)

    config_class = M.Config5 if args.architecture == "v5" else M.Config4
    cfg = config_class(
        global_feat_width=82 if args.encoder_version == 9 else 80,
        **(dict(entity_feat_width=M.ENTITY_FEAT_WIDTH11, cand_feat_width=M.CAND_FEAT_WIDTH11)
           if args.encoder_version == 11 else {}),
        **(dict(relational_revision=args.relational_revision,
                 candidate_context_revision=args.candidate_context_revision,
                 relational_steps=args.relational_steps) if args.architecture == 'v5' else {}),
        d_model=args.d_model,
        n_layers=args.layers,
        n_heads=args.heads,
        d_ff=args.d_ff if args.d_ff > 0 else args.d_model * 4,
        default_thinking_steps=args.thinking_steps,
        dropout=args.dropout,
        activation_checkpointing=args.activation_checkpointing,
    )
    if args.architecture == "v5":
        cfg.relational_steps = args.relational_steps
        cfg.relational_revision = args.relational_revision
        cfg.candidate_context_revision = args.candidate_context_revision
        if args.thinking_revision == 2:
            cfg.thinking_revision = 2
            cfg.scratchpad_steps = args.thinking_steps
            cfg.deliberation_steps = args.deliberation_steps
            cfg.deliberation_width = args.deliberation_width
            cfg.deliberation_candidates = args.deliberation_candidates
            cfg.deliberation_feedback = not args.deliberation_no_feedback
            cfg.__post_init__()
        identity["architecture"] = M.architecture_for_config(cfg)
    pilot_plan = None
    if args.pilot_plan:
        # H2: the plan names the pilot classes (the checkpoint's identity) and gives every trajectory its class and weight.
        import h2_pilots
        pilot_plan = h2_pilots.load_plan(args.pilot_plan)
        cfg.pilot_classes = list(pilot_plan["classes"])
        cfg.__post_init__()
        for dataset, split in ((train_ds, "train"), (val_ds, "val")):
            if stream is not None and split == "train":
                continue  # every shard is attached by its opener
            print(f"[pilot-plan] {split}: " + json.dumps(h2_pilots.attach(dataset, pilot_plan, split)), flush=True)
    # Extra architecture initialization must not perturb training RNG in paired runs.
    net = M.PlayerNet5(cfg) if args.architecture == "v5" else M.PlayerNet4(cfg)
    net.compact_thinking_rows = args.compact_thinking_rows
    net.detach_value_input = loss_config.detach_value_input
    net.attach_structure(train_ds.structure.data)
    net = net.to(device)
    net.saved_activation_layers = args.saved_activation_layers
    net.offload_checkpoint_inputs = args.offload_checkpoint_inputs
    net.cache_thinking_kv = args.cache_thinking_kv
    net.decision_chunk = args.decision_chunk
    net.board_token_budget = args.board_token_budget
    net.gpu_prefetch = args.gpu_prefetch
    net.prune_unused_policy_heads = args.prune_unused_policy_heads
    if args.thinking_revision == 2:
        # Training and validation always run the configured steps on every row.
        net.deliberation.steps_override = cfg.deliberation_steps
        net.deliberation.collect = args.think_loss is not None
    if args.init:
        init_p = Path(args.init).expanduser()
        init_pt = init_p / "net.pt" if init_p.is_dir() else init_p
        ckpt_init = torch.load(init_pt, map_location="cpu", weights_only=False)
        if (ckpt_init.get("trajectory_version") != M.TRAJECTORY_VERSION or ckpt_init.get("model_version") not in ((3, 5) if args.architecture == "v5" else (3,))):
            raise ValueError("Initial checkpoint uses an incompatible memory contract")
        from encoder_contract import check_initial_encoder
        provenance = check_initial_encoder(ckpt_init.get("encoder_version"), args.encoder_version,
                                           args.encoder_warmstart_from7, args.encoder_warmstart_to9,
                                           args.encoder_warmstart_to10, args.encoder_warmstart_to11)
        if provenance:
            provenance["source_checkpoint"] = str(init_pt.resolve())
            from torch_io4 import file_digest
            provenance["source_checkpoint_sha256"] = file_digest(init_pt)
            identity["encoder_warmstart"] = provenance
        from model4.structure import structure_digest
        if structure_digest(ckpt_init["structure"]) != train_ds.structure.digest:
            raise ValueError("Initial checkpoint uses a different public rules catalog")
        if args.encoder_warmstart_to9:
            from value_calibration4.model_identity import source_model
            source_net = source_model(ckpt_init)
            source_config = source_net.cfg.to_dict()
            source_config['global_feat_width'] = 82
            if source_config != cfg.to_dict():
                raise ValueError('Encoder9 transfer must preserve all other model configuration')
            upgraded = M.warmstart_encoder9(ckpt_init['state_dict'], net)
        elif args.encoder_warmstart_to11:
            source_cfg = M.Config5(**ckpt_init["config"])
            expected = cfg.to_dict()
            expected.pop("entity_feat_width"), expected.pop("cand_feat_width")
            if (ckpt_init.get("model_version") != 5 or source_cfg.to_dict() != expected
                    or ckpt_init.get("architecture") != identity.get("architecture")):
                raise ValueError("Encoder11 transfer must preserve all other model configuration")
            upgraded = M.warmstart_encoder11(ckpt_init["state_dict"], net)
        elif args.pilot_plan:
            source_cfg = M.Config5(**ckpt_init["config"])
            expected = cfg.to_dict()
            expected.pop("pilot_classes")
            source_config = source_cfg.to_dict()
            source_classes = source_config.pop("pilot_classes", [])   # terra12 already has a table: terra12b continues its class list
            if (ckpt_init.get("model_version") != 5 or source_config != expected
                    or ckpt_init.get("architecture") != identity.get("architecture")):
                raise ValueError("Pilot-table transfer must preserve all other model configuration, from a net without a table or with a prefix of the classes")
            if source_classes:
                upgraded = M.warmstart_pilot_table_extend(ckpt_init["state_dict"], net, source_classes)
            else:
                upgraded = M.warmstart_pilot_table(ckpt_init["state_dict"], net)
            from torch_io4 import file_digest
            identity["pilot_warmstart"] = {"kind": "weights_only_zero_table" if not source_classes else "weights_only_extended_table",
                                           "source_checkpoint_sha256": file_digest(init_pt), "pilot_classes": list(cfg.pilot_classes)}
        elif args.thinking_warmstart:
            source_cfg = M.Config5(**ckpt_init["config"])
            if (ckpt_init.get("model_version") != 5 or source_cfg.thinking_revision != 1
                    or source_cfg.default_thinking_steps != args.thinking_steps
                    or source_cfg.to_dict() != {key: value for key, value in cfg.to_dict().items()
                                                 if key not in M.THINKING_FIELDS}
                    or ckpt_init.get("architecture") != M.architecture_for_config(source_cfg)
                    or ckpt_init.get("encoder_version") != args.encoder_version):
                raise ValueError("Thinking transfer source architecture/config differs")
            upgraded = M.warmstart_thinking(ckpt_init["state_dict"], net)
            from torch_io4 import file_digest
            identity["thinking_warmstart"] = {
                "kind": "weights_only", "source_checkpoint_sha256": file_digest(init_pt),
                "source_config": source_cfg.to_dict(), "target_config": cfg.to_dict()}
        elif args.candidate_context_warmstart:
            source_cfg = M.Config5(**ckpt_init["config"])
            expected = cfg.to_dict()
            expected["candidate_context_revision"] = source_cfg.candidate_context_revision
            if (ckpt_init.get("model_version") != 5 or source_cfg.relational_revision != 2
                    or source_cfg.candidate_context_revision >= cfg.candidate_context_revision
                    or source_cfg.to_dict() != expected
                    or ckpt_init.get("architecture") != M.architecture_for_config(source_cfg)
                    or ckpt_init.get("encoder_version") != args.encoder_version):
                raise ValueError("Candidate context transfer source architecture/config differs")
            upgraded = M.warmstart_candidate_context(ckpt_init["state_dict"], net)
            from torch_io4 import file_digest
            source_sha = file_digest(init_pt)
            identity["candidate_context_warmstart"] = {
                "kind": "weights_only", "source_checkpoint_sha256": source_sha,
                "source_architecture": ckpt_init["architecture"], "target_architecture": identity["architecture"],
                "source_config": source_cfg.to_dict(), "target_config": cfg.to_dict()}
        elif args.architecture == "v5" and ckpt_init["model_version"] == 3:
            upgraded = M.warmstart_from_v4(ckpt_init["state_dict"], net)
        else:
            if args.architecture == "v5" and (ckpt_init.get("architecture") != M.architecture_for_config(cfg)
                    or M.Config5(**ckpt_init["config"]).to_dict() != cfg.to_dict()):
                raise ValueError("V5 initialization architecture/config differs")
            upgraded = (dict(ckpt_init["state_dict"]) if args.architecture == "v5"
                        else M.upgrade_state_dict_to_v7(ckpt_init["state_dict"], net))
        net.load_state_dict(upgraded, strict=True)
        print(f"[train4] loaded initial weights from {init_pt}")
        if args.anchor_l2 or args.anchor_kl:
            # The anchor is these weights: a resume (which names --init again) must pull toward the same ones.
            from torch_io4 import file_digest
            identity["anchor_init_sha256"] = file_digest(init_pt)
    if args.freeze_trunk:
        head_prefixes = (
            "cand_proj.",
            "cand_ctx_proj.",
            "cand_context_gate.",
            "cand_scorer.",
            "pair_blk_proj.",
            "pair_atk_proj.",
            "pair_scorer.",
            "scalar_head.",
        )
        for n, p in net.named_parameters():
            p.requires_grad_(n.startswith(head_prefixes))
    if args.train_candidate_column is not None:
        from .candidate_column import freeze_all_but_column
        freeze_all_but_column(net, args.train_candidate_column, start_from_zero=not args.resume)
    if args.train_rules_only:
        from .rules_only import freeze_all_but_rules
        freeze_all_but_rules(net)
    if args.train_thinking_only:
        for name, parameter in net.named_parameters():
            parameter.requires_grad_(name.startswith("deliberation."))
    reference_weights = None
    if args.distill_bundle:
        from .distill import Reference
        reference_weights = Reference.snapshot(net)
    kl_reference_weights = None
    if args.anchor_kl:
        from .distill import Reference
        kl_reference_weights = Reference.snapshot(net)
    from .partial import apply_partial_training, state_dict_for_save, upstream_frozen
    partial = apply_partial_training(net, args)
    if partial is not None:
        identity["partial_training"] = {k: v for k, v in partial.items() if k != "trainable_parameters"}
        print("[partial] " + json.dumps(partial), flush=True)
    reference = None
    scope = None
    if reference_weights is not None:
        from .distill import CONTRACTS, KIND_SLOTS, Scope
        reference = Reference(reference_weights.to(device), net, args.trainable_trunk_from_layer)
        house = args.distill_teacher == "house"
        # The house teacher teaches every labelled kind.
        kinds = tuple(range(KIND_SLOTS)) if house else args.distill_kinds
        advantage_rows = None
        if args.distill_advantage:
            # The training split's usable probes per training batch, one constant for the run: every
            # probed row weighs the same whatever shares its batch (`training4.distill_probe`).
            batches = len(train_sampler) / (args.window_epoch_fraction if windows is not None else 1.)
            advantage_rows = max(1., probe_counts["training"]["probed"] / max(batches, 1.))
        scope = Scope.from_options(kinds, args.distill_kl_weight, args.distill_subtypes,
                                   args.distill_group_weights, (train_ds, val_ds),
                                   args.distill_out_of_scope, args.distill_out_of_scope_weight,
                                   args.distill_coarse, args.distill_teacher, args.distill_value_weight,
                                   args.distill_advantage, args.distill_advantage_beta, args.distill_advantage_clip,
                                   args.distill_advantage_weight, args.distill_advantage_min_worlds, advantage_rows,
                                   args.distill_combat)
        identity["bundle_distillation"] = dict(contract=CONTRACTS[args.distill_teacher], kinds=list(kinds),
                                               subtypes=list(args.distill_subtypes) or None,
                                               group_weights=args.distill_group_weights or None,
                                               kl_weight=args.distill_kl_weight, version=2)
        if house:
            # Named only for the house teacher, so every bundle run's identity stays as it was.
            identity["bundle_distillation"]["house"] = dict(loss="house_distillation_loss_v1",
                                                            value_weight=args.distill_value_weight,
                                                            teacher=train_ds.meta["bundle_distillation"].get("teacher"))
        if args.distill_combat:
            # Named only when set, so every earlier run's identity stays as it was.
            identity["bundle_distillation"]["combat"] = dict(weight=args.distill_combat,
                                                             kinds=[k for k in kinds if k in (5, 6)],
                                                             loss="bce_r_subset_pair_at_n_ne_r_v1")
        if args.distill_out_of_scope != "kl":
            # Named only when set, so every earlier run's identity stays as it was.
            identity["bundle_distillation"]["out_of_scope"] = dict(mode=args.distill_out_of_scope,
                                                                   weight=args.distill_out_of_scope_weight)
        if args.distill_coarse:
            identity["bundle_distillation"]["coarse"] = dict(mode=args.distill_coarse,
                                                             rule=train_ds.coarse.header.get("rule"),
                                                             rows=len(train_ds.coarse.index))
        if args.distill_advantage:
            # Named only when set, so every earlier run's identity stays as it was.
            identity["bundle_distillation"]["advantage"] = dict(
                mode=args.distill_advantage, beta=args.distill_advantage_beta, clip=args.distill_advantage_clip,
                weight=args.distill_advantage_weight, min_worlds=args.distill_advantage_min_worlds,
                contract=train_ds.probes.header.get("contract"), rows=len(train_ds.probes.index),
                index_sha256=(train_ds.probes.header.get("index") or {}).get("sha256"),
                validation=dict(rows=len(val_ds.probes.index),
                                index_sha256=(val_ds.probes.header.get("index") or {}).get("sha256")),
                probes=probe_counts, row_weight=dict(rule="constant_v2", rows_per_batch=advantage_rows))
        if args.think_loss is not None:
            # The per-step terms take this loss's targets; no consequence term.
            identity["thinking"]["targets"] = "bundle_distillation_scope_v1"
        print(f"[distill] reference shared_trunk={reference.shared_trunk} shared_lower={reference.shared_lower} "
              f"scope={scope}", flush=True)
    kl_anchor = None
    if kl_reference_weights is not None:
        from .anchor import AnchorReference
        kl_anchor = AnchorReference(kl_reference_weights.to(device), net, args.anchor_kl, M, use_bf16)
        print(f"[anchor-kl] weight={args.anchor_kl} reference=--init weights, own boards and memory, "
              f"rules={'own' if kl_anchor.reference.own_rules else 'shared'}", flush=True)
    anchor = None
    if args.anchor_l2:
        from .rules_only import ParameterAnchor
        # A block the warm start has just attached has no trained value to stay near.
        fresh = (("deliberation.",) if args.thinking_warmstart else ()) + (("pilot_table.",) if args.pilot_plan else ())
        anchor = ParameterAnchor(net, args.anchor_l2, fresh=fresh)
        if not anchor.pairs:
            # The fresh block trains alone: nothing trained before is moving.
            anchor = None
    opt_groups, optimizer_schedule = build_optimizer_groups(
        net, args.lr, architecture=args.architecture, freeze_trunk=args.freeze_trunk,
        relational_lr=args.relational_lr, output_lr=args.relational_output_lr,
        warmup_steps=args.relational_warmup_steps,
        decay=args.train_candidate_column is None and anchor is None, thinking_lr=args.thinking_lr)
    if args.pilot_lr is not None:
        # The pilot table is a fresh module: its own rate, no decay (its anchor is zero, which decay would pull to).
        table = [p for name, p in net.named_parameters() if name.startswith("pilot_table.")]
        taken = {id(p) for p in table}
        opt_groups = [dict(group, params=[p for p in group["params"] if id(p) not in taken]) for group in opt_groups]
        opt_groups = [g for g in opt_groups if g["params"]]
        opt_groups.append(dict(params=table, name="pilot_table", lr=args.pilot_lr, weight_decay=0.))
    from .new_columns import with_new_columns, log_new_columns
    decaying = args.train_candidate_column is None and anchor is None
    opt_groups, attach_new_columns = with_new_columns(net, opt_groups, args.new_columns_lr, 1e-2 if decaying else 0.)
    opt = torch.optim.AdamW(
        opt_groups,
        fused=True if args.fused_optimizer and device.type == "cuda" else None,
    )
    attach_new_columns(opt)
    if args.new_columns_lr is not None:
        log_new_columns("train4", net, "start")
    package_parent = None
    if args.init_state and args.architecture == "v5":
        raise ValueError("V5 package continuation requires explicit verified support; use --init or --resume")
    if args.init_state:
        from .package_state import load_package_state
        package_parent = load_package_state(args.init_state, net, opt, device)
        print("[train4] package continuation " + json.dumps(package_parent), flush=True)

    n_params = sum(p.numel() for p in net.parameters())
    print(
        f"[train4] device={device} bf16={use_bf16} params={n_params / 1e6:.2f}M "
        f"train_segments={len(train_ds)} val_segments={len(val_ds)} "
        f"B={args.batch_size} U={args.unroll} K={args.thinking_steps} validation_B={args.validation_batch_size}"
    )

    depth_schedule = DepthSchedule.from_training(args.thinking_steps, args.thinking_curriculum, args.report_depths,
                                                   not args.nondeterministic_kernels)
    depth_counts = {}
    step_num = 0
    optimizer_updates = 0
    best_optimizer_updates = 0
    best_score = float("inf")
    best_step = 0
    last_validation_step = -1
    last_validation_metrics = {}
    best_state: dict[str, torch.Tensor] | None = None
    best_val_metrics: dict[str, float] = {}
    resume_epoch, resume_batch, resume_h = 1, 0, None
    if args.resume:
        saved = torch.load(Path(args.resume).expanduser(), map_location="cpu", weights_only=False)
        if (saved.get("anchor_l2"), saved.get("anchor_init_sha256")) != (identity.get("anchor_l2"), identity.get("anchor_init_sha256")):
            raise ValueError("Resume anchor differs: the checkpoint was trained with --anchor-l2 "
                             f"{saved.get('anchor_l2')} toward weights {saved.get('anchor_init_sha256')}, this run "
                             f"has {identity.get('anchor_l2')} toward {identity.get('anchor_init_sha256')}")
        # Both ways, with the defaults an older checkpoint did not name: a run resumed without a flag it began
        # with (or with one it did not) is another objective.
        for key, default in (("anchor_kl", 0.), ("precision", "bf16"), ("loss_weights", None)):
            if saved.get(key, default) != identity.get(key, default):
                raise ValueError(f"Resume {key} differs: the checkpoint was trained with {saved.get(key, default)!r}, "
                                 f"this run has {identity.get(key, default)!r}")
        if saved.get("model_version") != M.MODEL_VERSION or any(saved.get(k) != v for k, v in identity.items()):
            raise ValueError("Resume model architecture differs")
        from .bc_mixture import check_resume
        check_resume(saved, getattr(train_ds, "contract", None))
        check_resume_objective(saved, args.checkpoint_selection, loss_config)
        check_resume_schedule(saved, optimizer_schedule)
        depth_schedule.check_resume(saved)
        depth_counts = saved.get("depth_counts", {})
        if (saved.get("training_sampler_version", 1) != D4.StatefulBatchSampler4.VERSION
                or saved.get("sampler_seed") != args.seed):
            raise ValueError("Resume training sampler version/seed differs; use --init-state for fresh lanes")
        if saved.get("dataset_fingerprint") != train_ds.fingerprint:
            raise ValueError("Resume dataset differs from the checkpoint")
        if saved.get("validation_fingerprint", val_ds.fingerprint) != val_ds.fingerprint:
            raise ValueError("Resume validation dataset differs from the checkpoint")
        if (config_class(**saved["config"]).to_dict() != cfg.to_dict()) or saved["batch_size"] != args.batch_size or saved["unroll"] != args.unroll:
            raise ValueError("Resume configuration/batch lanes must match exactly")
        if saved.get("validation_batch_size", saved["batch_size"]) != args.validation_batch_size:
            raise ValueError("Resume validation batch lanes must match the saved scoring protocol")
        for receipt in ("encoder_warmstart", "candidate_context_warmstart", "thinking_warmstart", "pilot_warmstart"):
            if receipt in saved:
                identity[receipt] = saved[receipt]
        net.load_state_dict(saved["state_dict"], strict=True)
        opt.load_state_dict(saved["optimizer"])
        for group in opt.param_groups:
            group["fused"] = True if args.fused_optimizer and device.type == "cuda" else None
        move_optimizer(opt, device)
        step_num = saved["step_num"]
        optimizer_updates = saved.get("optimizer_updates", step_num)
        if not 0 <= optimizer_updates <= step_num:
            raise ValueError("Resume optimizer update count exceeds consumed batches")
        resume_epoch, resume_batch = saved["epoch"], saved["next_batch"]
        if stream is not None:
            position = saved.get("stream")
            if position is not None and position["manifest"] != stream.digest:
                raise ValueError("Resume stream manifest differs from the checkpoint's")
            if (position is None) != (resume_batch == 0):
                raise ValueError("Resume checkpoint has no stream position (not a stream run)")
            train_sampler.resume = None if position is None else (position["shard"], position["pos"])
        resume_h = saved["h"].to(device) if saved["h"] is not None else None
        if kl_anchor is not None and saved.get("anchor_kl_h") is not None:
            kl_anchor.hidden = saved["anchor_kl_h"].to(device)
        best_score = saved.get("best_score", best_score)
        restore_rng(saved["rng"])
        if (out_dir / "net.pt").exists():
            previous_best = torch.load(out_dir / "net.pt", map_location="cpu", weights_only=False)
            if previous_best.get("encoder_version") != args.encoder_version:
                raise ValueError("Best checkpoint encoder differs from resumed run")
            best_state = previous_best["state_dict"]
            best_step = previous_best["step_num"]
            best_optimizer_updates = previous_best.get("optimizer_updates", best_step)
            best_val_metrics = previous_best.get("val_metrics", {})
        print(f"[train4] resumed epoch={resume_epoch} batch={resume_batch} step={step_num}", flush=True)
    elif (out_dir / "last.pt").exists() or (out_dir / "net.pt").exists():
        raise FileExistsError("Output contains a run already; use --resume or a new output directory")

    checkpoint_writer = AsyncCheckpointWriter(device, enabled=args.async_checkpoint)

    def save_last(epoch, next_batch, hidden):
        checkpoint_writer.save({**identity, "optimizer_schedule": optimizer_schedule, "depth_schedule": depth_schedule.to_dict(), "depth_counts": depth_counts, "config": cfg.to_dict(), "structure": train_ds.structure.data, "state_dict": state_dict_for_save(net),
                     "optimizer": opt.state_dict(), "rng": rng_state(),
                     "trajectory_version": M.TRAJECTORY_VERSION, "model_version": M.MODEL_VERSION, "encoder_version": args.encoder_version, "sampling_version": M.SAMPLING_VERSION,
                     "step_num": step_num, "epoch": epoch, "next_batch": next_batch,
                     "optimizer_updates": optimizer_updates,
                     "h": None if hidden is None else (hidden.detach() if args.async_checkpoint else hidden.detach().cpu()),
                     **({} if kl_anchor is None or kl_anchor.hidden is None else
                        {"anchor_kl_h": kl_anchor.hidden.detach() if args.async_checkpoint
                         else kl_anchor.hidden.detach().cpu()}),
                     "dataset_fingerprint": train_ds.fingerprint,
                     "validation_fingerprint": val_ds.fingerprint,
                     **({} if stream is None else {"stream": train_sampler.state(next_batch)}),
                     "package_parent": package_parent,
                     "training_sampler_version": D4.StatefulBatchSampler4.VERSION,
                     "training_loss_version": loss_config.version, "supervised_loss_config": loss_config.to_dict(), "checkpoint_selection": args.checkpoint_selection,
                     "sampler_seed": args.seed,
                     "batch_size": args.batch_size, "unroll": args.unroll,
                     "validation_batch_size": args.validation_batch_size,
                     "last_validation_step": last_validation_step,
                     "last_validation_metrics": dict(last_validation_metrics),
                     "best_score": best_score}, out_dir / "last.pt")

    if args.compile_regions:
        if device.type != "cuda":
            raise ValueError("Regional compilation is currently verified on CUDA only")
        compile_regions(net, readouts=args.compile_readouts)

    def validate_and_save():
        nonlocal best_score, best_state, best_val_metrics, best_step
        nonlocal best_optimizer_updates
        nonlocal last_validation_step, last_validation_metrics
        if last_validation_step == step_num:
            return last_validation_metrics
        print(f"[validation4] starting full held-out validation at step={step_num}", flush=True)
        was_training = net.training
        if reference is not None:
            from .distill import evaluate_distill
            metrics = evaluate_distill(net, reference, val_loader, device, scope,
                                       args.board_chunk, args.distill_scalar_tolerance, depth_schedule.selection_k,
                                       think=args.think_loss, bf16=use_bf16)
        else:
            metrics = evaluate_depths(net, val_loader, device, depth_schedule,
                lambda n, loader, dev, k: evaluate(n, loader, dev, k, use_bf16) if args.reference_execution
                else evaluate_device(n, loader, dev, k, args.board_chunk, progress_every=500, use_bf16=use_bf16,
                                     anchor=None if kl_anchor is None else kl_anchor.stream()))
        net.train(was_training)
        score = selection_score(metrics, args.checkpoint_selection)
        if score < best_score:
            best_score, best_step = score, step_num
            best_optimizer_updates = optimizer_updates
            best_state = {k: v.detach().cpu().clone() for k, v in state_dict_for_save(net).items()}
            best_val_metrics = dict(metrics)
            atomic_save({**identity, "optimizer_schedule": optimizer_schedule, "depth_schedule": depth_schedule.to_dict(), "depth_counts": depth_counts, "config": cfg.to_dict(), "structure": train_ds.structure.data, "state_dict": best_state,
                         "training_loss_version": loss_config.version, "supervised_loss_config": loss_config.to_dict(), "checkpoint_selection": args.checkpoint_selection,
                         "trajectory_version": M.TRAJECTORY_VERSION, "model_version": M.MODEL_VERSION, "encoder_version": args.encoder_version,
                         "sampling_version": M.SAMPLING_VERSION, "step_num": best_step,
                         "optimizer_updates": best_optimizer_updates,
                         "validation_batch_size": args.validation_batch_size,
                         "val_metrics": metrics, "dataset_fingerprint": train_ds.fingerprint}, out_dir / "net.pt")
        last_validation_step, last_validation_metrics = step_num, metrics
        print(f"[validation4] step={step_num} " + json.dumps(metrics, sort_keys=True), flush=True)
        return metrics

    if args.vectorized_rule_closure and net.rules is not None:
        net.rules.vectorized_closure = True
    profile = NullProfile()
    if args.phase_profile:
        from .windows import trajectory_rows, decision_flags
        flags = decision_flags(train_ds, trajectory_rows(train_ds))
        profile = PhaseProfile(args.phase_profile, args.phase_profile_warmup, args.phase_profile_steps,
                               args.phase_profile_sync, device,
                               frames_per_game=sum(len(f) for f in flags) / len(flags),
                               decisions_per_game=sum(int(f.sum()) for f in flags) / len(flags))

    def refresh_windows(reason):
        began = time.perf_counter()
        if windows.states is not None and partial is not None and upstream_frozen(net):
            # Boards and memory are frozen: the stored H is exact for the whole run.
            print(f"[windows] states reason={reason} kept: everything before the heads is frozen", flush=True)
            return
        # Only the untouched --init weights may reuse a cached pass.
        initial = optimizer_updates == 0 and args.init and args.window_state_cache
        if initial:
            from torch_io4 import file_digest
            init_pt = Path(args.init).expanduser()
            init_pt = init_pt / "net.pt" if init_pt.is_dir() else init_pt
        origin = windows.refresh(net, device, args.window_state_lanes, args.thinking_steps, use_bf16,
                                 args.window_state_workers, args.board_token_budget,
                                 cache=args.window_state_cache if initial else None,
                                 source=file_digest(init_pt) if initial else None,
                                 seats=args.window_state_seats, store_bf16=args.window_state_bf16,
                                 run_dir=out_dir, prefetch=args.window_state_prefetch)
        net.train()
        print(f"[windows] states reason={reason} origin={origin} pieces={len(windows.pieces)} "
              f"seconds={time.perf_counter() - began:.1f} frames={windows.statistics['frames']} "
              f"pass={json.dumps(windows.timing if origin == 'computed' else {})}", flush=True)
        if args.report_peak_rss:
            from .memory_budget import peak_memory
            print("[memory] after window states " + json.dumps(peak_memory()), flush=True)

    if windows is not None:
        # Before any state pass: refuse a run whose host memory would not fit.
        from .memory_budget import check, check_shm, memory_limit, shm_estimate, shm_limit, window_estimate
        store_bytes = windows.store_bytes(cfg.d_model, args.window_state_seats, args.window_state_bf16)
        estimate = window_estimate(windows.statistics["frames"], len(windows.pieces), store_bytes, False,
                                   args.window_state_workers, args.window_state_lanes, args.unroll,
                                   args.num_workers, args.batch_size, args.window_length,
                                   state_prefetch=args.window_state_prefetch)
        # Loader workers hand batches over through /dev/shm, a per-user quota.
        shm = shm_estimate(args.window_state_workers, args.window_state_prefetch, args.window_state_lanes,
                           args.unroll, args.num_workers, args.batch_size, args.window_length)
        shm_bytes, shm_source = shm_limit(args.shm_limit_gib)
        shm_peak = check_shm(shm, shm_bytes, args.shm_budget_fraction)
        print("[memory] shm " + json.dumps(dict(estimate_gib=round(shm_peak / 2**30, 2),
                                                 limit_gib=round(shm_bytes / 2**30, 2), limit_source=shm_source,
                                                 fraction=args.shm_budget_fraction,
                                                 loaders_gib={k: round(v / 2**30, 2) for k, v in shm.items()})),
              flush=True)
        limit, source = memory_limit(args.memory_limit_gib)
        # Store files on disk: a new initial cache, and the run's own store once
        # the weights below the heads change (a later epoch or a refresh).
        cache = Path(args.window_state_cache).expanduser() if args.window_state_cache and args.init else None
        stores = [] if cache is None or cache.exists() else [(cache.parent, store_bytes)]
        frozen = partial is not None and upstream_frozen(net)
        if cache is None or (not frozen and (args.epochs > 1 or args.window_state_refresh > 0)):
            stores.append((out_dir, store_bytes))
        total = check(estimate, limit, args.memory_budget_fraction, stores)
        print("[memory] budget " + json.dumps(dict(estimate_gib=round(total / 2**30, 2), limit_gib=round(limit / 2**30, 2),
                                                    limit_source=source, fraction=args.memory_budget_fraction,
                                                    store_gib=round(store_bytes / 2**30, 2),
                                                    store_dirs=[str(d) for d, _ in stores],
                                                    holders_gib={k: round(v / 2**30, 2) for k, v in estimate.items()})),
              flush=True)

    def step_line(epoch, loss):
        elapsed = time.perf_counter() - t0
        shown = "" if kl_anchor is None or kl_anchor.step_stats is None else (
            f"anchor_kl={anchor_means(kl_anchor.step_stats)['kl']:.6f} ")
        return (f"[train4] step={step_num} epoch={epoch} loss={float(loss.detach()):.4f} {shown}"
                f"optimizer_updates={optimizer_updates} "
                f"batches_per_s={ep_batches / max(elapsed, 1):.2f} "
                f"gpu_peak_gb={torch.cuda.max_memory_allocated() / 1e9 if device.type == 'cuda' else 0:.2f} "
                f"gpu_alloc_retries={torch.cuda.memory_stats()['num_alloc_retries'] if device.type == 'cuda' else 0}")

    from .anchor import means as anchor_means
    from .partial import VALUE_HEADS
    def print_anchor(step):
        """The anchor KL since the last such line (one step at step 1), by kind, with the rows it took and the
        genuine weight-0 decisions it left out by source."""
        stats = kl_anchor.take_stats()
        if stats is not None:
            print(f"[anchor-kl] step={step} " + json.dumps(anchor_means(stats), sort_keys=True), flush=True)

    split_blockers = blockers(distillation=reference is not None, windows=windows is not None,
                              passive_window=args.passive_grad_window >= 0, think_loss=args.think_loss is not None,
                              reference_execution=args.reference_execution, dropout=args.dropout != 0,
                              # The value heads frozen alone leave the policy loss its trainable weights, so
                              # they do not stop a split (any other frozen weight does).
                              frozen_weights=any(not p.requires_grad for n, p in net.named_parameters()
                                                 if not n.startswith(VALUE_HEADS)))
    if args.long_menu_candidates and split_blockers:
        print("[long-menus] steps are not split: " + ", ".join(split_blockers) + " follow the whole batch", flush=True)
    t0 = time.perf_counter()
    stop = False
    distill_stats = None
    distill_drift = None
    val_metrics = dict(best_val_metrics)
    if resume_epoch > args.epochs:
        print("[train4] Requested epochs already complete; checkpoint preserved", flush=True)
        return
    # The run's own state file (B recomputes 14.6 GB of H each epoch) goes also when the run fails.
    with checkpoint_writer, contextlib.closing(windows) if windows is not None else contextlib.nullcontext():
        if args.validate_initial and not args.resume:
            validate_and_save()
        for epoch in range(resume_epoch, args.epochs + 1):
            net.train()
            ep_pol = 0.0
            ep_val = 0.0
            ep_aux = 0.0
            ep_corr = 0
            ep_tot = 0
            epoch_stats = torch.zeros(5, device=device)
            epoch_distill = None
            epoch_drift = None
            think_stats = None
            ep_batches = 0
            h = resume_h if epoch == resume_epoch else None
            train_sampler.epoch = epoch - 1
            train_sampler.start_batch = resume_batch if epoch == resume_epoch else 0
            next_batch = train_sampler.start_batch
            if windows is not None:
                refresh_windows(f"epoch{epoch}")

            for batch_idx, (host, staged) in enumerate(profile.wrap(prefetch_batches(train_loader, device, args.gpu_prefetch)),
                                                      start=train_sampler.start_batch):
                profile.begin_step(step_num, host)
                # A rare name-card question can pad many ordinary frames to a very
                # wide C. Keep large batches on the host and transfer one time step.
                plans = None if args.reference_execution else plan_batch(host, step_num, schedule=depth_schedule)
                depth_schedule.count_batch(host, step_num, depth_counts)
                # Lanes with a very long menu go through the net apart (`long_menus`); the whole batch stays on
                # the host then, and a step without such a lane is the one it always was.
                split_lanes = None
                if args.long_menu_candidates and not split_blockers:
                    split_lanes = lane_parts(host, args.long_menu_candidates, args.long_menu_lanes)
                    if split_lanes:
                        print(f"[long-menus] step={step_num} largest menu {int(menu_sizes(host).max())} candidates: "
                              f"lanes {split_lanes.apart} go through the net apart", flush=True)
                if not split_lanes and "long_lane" in host:
                    host, staged = D4.expand_menus(host), None
                batch = host if split_lanes else transfer_batch(host, device) if staged is None else staged
                B, U = batch["step_valid"].shape
                opt.zero_grad(set_to_none=True)
                is_new = batch["is_new_traj"].to(device, non_blocking=True)
                if h is None or h.shape[0] != B or windows is not None:
                    h = torch.zeros(
                        (B, M.RECURRENT_SLOTS, cfg.d_model), dtype=torch.float32, device=device
                    )
                else:
                    h = h.detach()
                    h = torch.where(is_new.view(B, 1, 1), torch.zeros_like(h), h)
                resets = None if windows is None else windows.resets(host, device)
                grad_window = None
                if args.passive_grad_window >= 0:
                    from .burn_in import GradWindow, window_mask
                    grad_window = GradWindow(window_mask(host, args.passive_grad_window), device,
                                             entity_counts=host["entity_mask"].sum(-1).reshape(-1).numpy())
                profile.mark("plan_transfer")

                if split_lanes:
                    traj_loss, split_stats, h, split_after = split_step(
                        net, M, host, plans, h, split_lanes, device=device, bf16=use_bf16,
                        depth_schedule=depth_schedule, step_num=step_num, loss_config=loss_config,
                        auxiliary_readout=auxiliary_readout, board_chunk=args.board_chunk,
                        decision_chunk=args.decision_chunk, prune_heads=args.prune_unused_policy_heads,
                        anchor=kl_anchor)
                    epoch_stats += split_stats
                    profile.mark("loss")
                else:
                    traj_loss = torch.zeros((), device=device)
                    kl_reference, kl_frames = None, []
                    if kl_anchor is not None:
                        # r1 first, without a graph: the same execution as the student's, its own memory stream.
                        kl_reference = kl_anchor.frames(
                            host, None, device=device, bf16=use_bf16, depth_schedule=depth_schedule,
                            step_num=step_num, board_chunk=args.board_chunk, decision_chunk=args.decision_chunk,
                            prune_heads=args.prune_unused_policy_heads)
                    with torch.autocast(device_type=device.type, dtype=torch.bfloat16, enabled=use_bf16):
                        net.clear_structure()
                        net.prepare_structure(
                            None if args.reference_execution else (host["entity_rules"], host["cand_rules"])
                        )
                        profile.mark("rule_structure")
                        if grad_window is None and reference is not None:
                            # Stage B: the reference reuses the inputs of the first trained layer.
                            with reference.capturing(net):
                                boards = encode_boards(net, batch, args.board_chunk, device)
                        elif grad_window is None:
                            boards = encode_boards(net, batch, args.board_chunk, device)
                        else:
                            from .burn_in import encode_boards_windowed
                            boards = encode_boards_windowed(net, batch, args.board_chunk, device, grad_window)
                    profile.mark("board_encoding")

                    prepared = None
                    if args.decision_chunk > 1:
                        prepared, final_hidden = deferred_readouts(net, batch, boards, h, plans,
                                                                  args.decision_chunk, device, use_bf16,
                                                                  grad_window=grad_window, resets=resets)
                        profile.mark("recurrence_readouts")
                        if reference is not None:
                            from .distill import AUXILIARY_TARGETS, distill_loss
                            ref_prepared = reference.outputs(host, batch, boards, h, plans, device, use_bf16,
                                                             args.board_chunk, resets=resets)
                            profile.mark("distill_reference")
                            extra = AUXILIARY_TARGETS
                            if args.think_loss is not None and any(f is not None for f in net.thinking_frames):
                                from .distill import thinking_terms

                                def think_extra(_prepared, think_batch, think_plans):
                                    nonlocal think_stats
                                    value, by_step = thinking_terms(net.thinking_frames, ref_prepared, think_batch,
                                                                    think_plans, scope, args.think_loss)
                                    if by_step.numel() > 2:
                                        think_stats = by_step if think_stats is None else think_stats + by_step
                                    return value
                                extra = {**AUXILIARY_TARGETS, "thinking": think_extra}
                            traj_loss, dstats = distill_loss(prepared, ref_prepared, batch, plans, scope, extra)
                            distill_stats = dstats if distill_stats is None else distill_stats + dstats
                            epoch_distill = dstats if epoch_distill is None else epoch_distill + dstats
                            if "coarse_chain_start" in batch:
                                # Pass drift at the chain starts this batch trains on (the sidecar's flag).
                                from .distill import chain_start_drift
                                drift = chain_start_drift(prepared, ref_prepared, batch, plans)
                                distill_drift = drift if distill_drift is None else distill_drift + drift
                                epoch_drift = drift if epoch_drift is None else epoch_drift + drift
                        else:
                            with torch.autocast(device_type=device.type, dtype=torch.bfloat16, enabled=use_bf16):
                                aux_all = auxiliary_readout(net, torch.stack([prepared[t][0][:, 0] for t in range(U)], dim=1), loss_config)
                            traj_loss, st = compute_unroll_device_loss(prepared, aux_all.float(), batch, plans, loss_config)
                            epoch_stats[:3] += st[:3] / U
                            epoch_stats[3:] += st[3:]
                            if args.think_loss is not None and any(f is not None for f in net.thinking_frames):
                                from .think_loss import thinking_loss
                                think_value, think_st = thinking_loss(net.thinking_frames, batch, plans, args.think_loss,
                                                                      loss_config.outcome_weighting)
                                traj_loss = traj_loss + think_value
                                if think_st.numel() > 2:
                                    think_stats = think_st if think_stats is None else think_stats + think_st
                        if kl_anchor is not None:
                            traj_loss = traj_loss + kl_anchor.loss(prepared, kl_reference, batch, plans)
                        h = final_hidden
                    else:
                        full_outputs, full_aux = [], []
                        for t in range(U):
                            k_val = depth_schedule.depth(step_num, t)
                            k_tensor = batch["is_decision"][:, t].to(device).long() * k_val
                            with torch.autocast(device_type=device.type, dtype=torch.bfloat16, enabled=use_bf16):
                                output = net(*[batch[name][:, t].to(device) for name in M.INPUT_NAMES[:-2]], h, k_tensor,
                                             execution_hint=None if plans is None else plans[t].hint,
                                             encoded_board=None if boards is None else boards[t],
                                             policy_heads=plans[t].heads if plans is not None and args.prune_unused_policy_heads else None,
                                             **pilot_kwargs(net, batch, t, device))
                            h_next, cand_l, pair_l, scal_p, val_p = output
                            with torch.autocast(device_type=device.type, dtype=torch.bfloat16, enabled=use_bf16):
                                aux_p = auxiliary_readout(net, h_next[:, 0], loss_config)
                            valid_t = batch["step_valid"][:, t].to(device)
                            h = torch.where(valid_t.view(B, 1, 1), h_next.float(), h)
                            if kl_anchor is not None:
                                kl_frames.append((h_next, cand_l.float(), pair_l.float(), scal_p.float(), val_p.float()))
                            if loss_config.version == 5:
                                full_outputs.append((h_next, cand_l.float(), pair_l.float(), scal_p.float(), val_p.float()))
                                full_aux.append(aux_p.float())
                            else:
                                loss_function = compute_step_loss if plans is None else compute_device_loss
                                loss_t, st = loss_function(
                                    cand_l.float(),
                                    pair_l.float(),
                                    scal_p.float(),
                                    val_p.float(),
                                    aux_p.float(),
                                    batch,
                                    t,
                                    *([] if plans is None else [plans[t]]),
                                )
                                traj_loss = traj_loss + loss_t / U
                                if plans is None:
                                    ep_pol += st["pol_loss"] / U
                                    ep_val += st["val_loss"] / U
                                    ep_aux += st["aux_loss"] / U
                                    ep_corr += st["correct_single"]
                                    ep_tot += st["total_single"]
                                else:
                                    epoch_stats[:3] += st[:3] / U
                                    epoch_stats[3:] += st[3:]
                        if loss_config.version == 5:
                            traj_loss, st = compute_unroll_device_loss(full_outputs, torch.stack(full_aux, dim=1), batch, plans, loss_config)
                            epoch_stats[:3] += st[:3] / U
                            epoch_stats[3:] += st[3:]
                        if kl_anchor is not None:
                            traj_loss = traj_loss + kl_anchor.loss(kl_frames, kl_reference, batch, plans)
                profile.mark("loss")
                # The anchor joins only a loss that reaches trainable weights,
                # so passive batches still leave Adam and the schedule alone.
                if anchor is not None and traj_loss.requires_grad:
                    traj_loss = traj_loss + anchor.penalty()
                profile.mark("anchor_penalty")
                updated = ((args.train_candidate_column is None
                            or carries_column(host, args.train_candidate_column))
                           and update_parameters(traj_loss, net, opt, checkpoint_writer,
                                                 optimizer_schedule, optimizer_updates + 1, profile=profile,
                                                 after_backward=split_after if split_lanes else None))
                optimizer_updates += int(updated)
                net.clear_structure()

                step_num += 1
                ep_batches += 1
                next_batch = batch_idx + 1
                if kl_anchor is not None and (step_num == 1 or step_num % 25 == 0):
                    print_anchor(step_num)
                if step_num % 25 == 0:
                    print(step_line(epoch, traj_loss), flush=True)
                    if distill_stats is not None:
                        from .distill import train_line
                        print("[distill] train " + json.dumps(train_line(distill_stats)), flush=True)
                        distill_stats = None
                    if distill_drift is not None:
                        from .distill import drift_means
                        print(f"[distill] drift step={step_num} " + json.dumps(drift_means(distill_drift)), flush=True)
                        distill_drift = None
                    if think_stats is not None:
                        # Share of this epoch's decisions each step answers as the target; step 0 is the first proposal.
                        per_step = (think_stats[:-1] / think_stats[-1].clamp(min=1)).tolist()
                        print("[think] step=%d right_by_step=%s" % (step_num, json.dumps([round(x, 4) for x in per_step])), flush=True)
                profile.end_step()
                if (windows is not None and args.window_state_refresh and updated
                        and optimizer_updates % args.window_state_refresh == 0):
                    refresh_windows(f"update{optimizer_updates}")
                stop = ((args.max_steps > 0 and step_num >= args.max_steps)
                        or (args.time_budget_seconds > 0 and time.perf_counter() - t0 >= args.time_budget_seconds))
                if step_num % args.checkpoint_every == 0 or stop:
                    save_last(epoch, next_batch, h)
                if args.validation_every > 0 and step_num % args.validation_every == 0:
                    validate_and_save()
                    save_last(epoch, next_batch, h)
                    # Validation can itself exhaust the wall-time budget. Stop at
                    # this already-validated checkpoint instead of taking one more
                    # update and triggering another full validation immediately.
                    stop = stop or (args.time_budget_seconds > 0 and time.perf_counter() - t0 >= args.time_budget_seconds)
                if stop:
                    break

            if ep_batches and step_num % 25:
                # The steps since the last 25-step line, so a short run prints them too.
                if kl_anchor is not None:
                    print_anchor(step_num)
                print(step_line(epoch, traj_loss), flush=True)
            if distill_stats is not None:
                from .distill import train_line
                print("[distill] train " + json.dumps(train_line(distill_stats)), flush=True)
                distill_stats = None
            if distill_drift is not None:
                from .distill import drift_means
                print(f"[distill] drift step={step_num} " + json.dumps(drift_means(distill_drift)), flush=True)
                distill_drift = None
            # Opt-in for throughput probes only: no held-out pass after the last step.
            skipped = args.skip_final_validation and stop
            val_metrics = dict(last_validation_metrics) if skipped else validate_and_save()
            if not args.reference_execution:
                ep_pol, ep_val, ep_aux, ep_corr, ep_tot = epoch_stats.cpu().tolist()
            elapsed = time.perf_counter() - t0
            missing = float("nan")
            print(
                f"[train4] epoch={epoch} step={step_num} "
                f"train_pol={ep_pol / max(ep_batches, 1):.4f} "
                f"train_val={ep_val / max(ep_batches, 1):.4f} "
                f"train_aux={ep_aux / max(ep_batches, 1):.4f} "
                f"train_acc={ep_corr / max(ep_tot, 1):.3f} | "
                f"val_pol={val_metrics.get('val_pol_loss', missing):.4f} "
                f"val_mse={val_metrics.get('val_mse', missing):.4f} "
                f"val_aux={val_metrics.get('val_aux_mse', missing):.4f} "
                f"val_acc={val_metrics.get('val_top1_acc', missing):.3f} ({elapsed:.1f}s)",
                flush=True,
            )
            if reference is not None:
                # Distillation trains none of the behaviour-cloning terms above.
                from .distill import epoch_line
                print(epoch_line(epoch, step_num, epoch_distill, val_metrics, epoch_drift), flush=True)
            save_last(epoch if stop else epoch + 1, next_batch if stop else 0, h if stop else None)
            if stop:
                break

    if args.report_peak_rss:
        from .memory_budget import peak_memory
        print("[memory] at end " + json.dumps(peak_memory()), flush=True)
    profile.finish(command=dict(batch_size=args.batch_size, unroll=args.unroll, freeze_trunk=args.freeze_trunk,
                                passive_grad_window=args.passive_grad_window, window_burn_in=args.window_burn_in,
                                window_length=args.window_length, window_entity_buckets=args.window_entity_buckets,
                                vectorized_rule_closure=args.vectorized_rule_closure),
                   window_plan=None if windows is None else windows.statistics)
    final_state = best_state if best_state is not None else state_dict_for_save(net)
    if args.new_columns_lr is not None:
        log_new_columns("train4", final_state, "end")
    final_metrics = best_val_metrics if best_val_metrics else val_metrics
    ckpt = {
        **identity, "optimizer_schedule": optimizer_schedule, "depth_schedule": depth_schedule.to_dict(), "depth_counts": depth_counts,
        "training_loss_version": loss_config.version, "supervised_loss_config": loss_config.to_dict(), "checkpoint_selection": args.checkpoint_selection,
        "validation_batch_size": args.validation_batch_size,
        "config": cfg.to_dict(),
        "trajectory_version": M.TRAJECTORY_VERSION, "model_version": M.MODEL_VERSION, "encoder_version": args.encoder_version,
        "sampling_version": M.SAMPLING_VERSION,
        "dataset_fingerprint": train_ds.fingerprint,
        "structure": train_ds.structure.data, "state_dict": final_state,
        "step_num": best_step if best_state is not None else step_num,
        "optimizer_updates": best_optimizer_updates if best_state is not None else optimizer_updates,
        "val_metrics": final_metrics,
        "validation_fingerprint": val_ds.fingerprint,
        "package_parent": package_parent,
    }
    atomic_save(ckpt, out_dir / "net.pt")
    meta_out = {
        **identity, "optimizer_schedule": optimizer_schedule, "depth_schedule": depth_schedule.to_dict(), "depth_counts": depth_counts,
        "training_loss_version": loss_config.version, "supervised_loss_config": loss_config.to_dict(), "checkpoint_selection": args.checkpoint_selection,
        "validation_batch_size": args.validation_batch_size,
        "trajectory_version": M.TRAJECTORY_VERSION, "model_version": M.MODEL_VERSION, "encoder_version": args.encoder_version,
        "sampling_version": M.SAMPLING_VERSION,
        "dataset_fingerprint": train_ds.fingerprint,
        "dsl_version": M.DSL_VERSION,
        "structure_version": 1, "structure_sha256": train_ds.structure.digest,
        "d_model": cfg.d_model,
        "n_layers": cfg.n_layers,
        "n_heads": cfg.n_heads,
        "thinking_steps": args.thinking_steps,
        "step_num": best_step if best_state is not None else step_num,
        "optimizer_updates": best_optimizer_updates if best_state is not None else optimizer_updates,
        "consumed_batches": step_num,
        "total_optimizer_updates": optimizer_updates,
        "batches_without_update": step_num - optimizer_updates,
        "val_metrics": final_metrics,
        "validation_fingerprint": val_ds.fingerprint,
        "package_parent": package_parent,
    }
    atomic_json(out_dir / "meta.json", meta_out)
    print(f"[train4] saved checkpoint to {out_dir}")
    if args.pregate_chain_start > 0:
        # After everything is saved: a failed pre-gate fails the stage, not the checkpoint.
        from .distill import pregate
        passed, verdict = pregate(final_metrics, args.pregate_chain_start)
        print("[pregate] " + json.dumps(verdict), flush=True)
        if not passed:
            raise SystemExit(3)


if __name__ == "__main__":
    main()
