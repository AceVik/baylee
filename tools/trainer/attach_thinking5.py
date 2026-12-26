"""Attaches the deliberation block (revision 2 or G3) to a v5 checkpoint.

The result plays exactly as its source: the block's correction starts at zero
(`model5.deliberation.warmstart_thinking`). It is what a cost measurement or a
plumbing check exports before any training; the trainer does the same transfer
itself with `--thinking-warmstart`.

`--random-correction STD` gives the untrained block a nonzero correction so
that depths differ. That is for checking the seat's plumbing only, never a
model to play or train from, and the checkpoint says so.

Usage:
    python3 tools/trainer/attach_thinking5.py --init DIR --out DIR
"""
from __future__ import annotations

import argparse
from pathlib import Path

import torch

import model5 as M
from checkpoint4 import atomic_save
from torch_io4 import file_digest


def attach_g3(checkpoint, width=256, candidates=16, seed=0):
    """Make a fresh supervised model from the same pilot row as the G2-C export."""
    config = dict(checkpoint["config"])
    classes = config.pop("pilot_classes", None)
    if (type(classes) is not list or not all(type(name) is str and name for name in classes)
            or len(set(classes)) != len(classes) or M.G3_PILOT not in classes):
        raise ValueError("G3 requires the original G2-C pilot classes")
    source = M.Config5(**config)
    if (checkpoint.get("model_version") != 5 or source.thinking_revision != 1
            or source.default_thinking_steps != 2 or source.relational_revision != 2
            or checkpoint.get("architecture") != M.architecture_for_config(source)
            or checkpoint.get("trajectory_version") != M.TRAJECTORY_VERSION
            or checkpoint.get("sampling_version") != M.SAMPLING_VERSION
            or checkpoint.get("encoder_version") != 11):
        raise ValueError("G3 expects a G2-C Encoder11 relational v2 K2 source")
    state = dict(checkpoint["state_dict"])
    table = state.pop("pilot_table.weight", None)
    if (table is None or table.shape != (len(classes) + 1, source.d_model)
            or "fixed_pilot" in state or not torch.isfinite(table).all()):
        raise ValueError("Invalid source pilot table")
    pilot_index = classes.index(M.G3_PILOT)
    state["fixed_pilot"] = table[pilot_index].clone()
    cfg = M.Config5(**{**config, "thinking_revision": 3, "scratchpad_steps": 2,
                       "default_thinking_steps": M.G3_DEPTHS[0], "max_thinking_steps": M.G3_DEPTHS[-1],
                       "deliberation_steps": M.G3_DEPTHS[-1], "deliberation_width": width,
                       "deliberation_candidates": candidates})
    with torch.random.fork_rng(devices=[]):
        torch.manual_seed(seed)
        net = M.PlayerNet5(cfg)
        net.attach_structure(checkpoint["structure"])
    state = M.warmstart_thinking(state, net)
    # No PPO optimizer, cursor, results or acceptance flags belong to this new net.
    kept = {key: checkpoint[key] for key in ("architecture", "model_version", "encoder_version",
            "trajectory_version", "sampling_version", "structure", "critic_semantics") if key in checkpoint}
    return {**kept, "config": cfg.to_dict(), "state_dict": state,
            "thinking": {"contract": M.G3_CONTRACT, "depths": list(M.G3_DEPTHS)},
            "thinking_warmstart": {"kind": "weights_only", "seed": seed,
                "source_config": checkpoint["config"], "target_config": cfg.to_dict(),
                "pilot": M.G3_PILOT, "pilot_index": pilot_index}}


def attach(checkpoint, steps, width, candidates, random_correction=0.0, seed=0):
    """A copy of `checkpoint` declaring thinking revision 2, with the block's weights."""
    if checkpoint.get("model_version") != 5:
        raise ValueError("The deliberation block attaches to a v5 checkpoint")
    source = M.Config5(**checkpoint["config"])
    if source.thinking_revision != 1:
        raise ValueError("The checkpoint already has a deliberation block")
    config = M.Config5(**{**source.to_dict(), "thinking_revision": 2,
                          "scratchpad_steps": source.default_thinking_steps,
                          "deliberation_steps": steps, "deliberation_width": width,
                          "deliberation_candidates": candidates})
    torch.manual_seed(seed)
    net = M.PlayerNet5(config)
    net.attach_structure(checkpoint["structure"])
    state = M.warmstart_thinking(checkpoint["state_dict"], net)
    receipt = {"kind": "weights_only", "source_config": source.to_dict(), "target_config": config.to_dict()}
    if random_correction:
        generator = torch.Generator().manual_seed(seed)
        state["deliberation.correction.weight"] = torch.randn(
            state["deliberation.correction.weight"].shape, generator=generator) * random_correction
        receipt["random_correction_std"] = random_correction
        receipt["use"] = "plumbing_measurement_only"
    kept = {key: value for key, value in checkpoint.items() if key not in ("state_dict", "config", "optimizer")}
    return {**kept, "config": config.to_dict(), "state_dict": state,
            "thinking": {"contract": "deliberation_v1"}, "thinking_warmstart": receipt}


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--init", required=True, help="Source checkpoint directory (net.pt)")
    ap.add_argument("--out", required=True, help="New directory for the checkpoint with the block")
    ap.add_argument("--g3", action="store_true", help="Transfer the G2-C fixed pilot with K=3,5,7,11")
    ap.add_argument("--source-sha256", help="Expected net.pt digest, required for --g3")
    ap.add_argument("--deliberation-steps", type=int)
    ap.add_argument("--deliberation-width", type=int, default=256)
    ap.add_argument("--deliberation-candidates", type=int, default=16)
    ap.add_argument("--random-correction", type=float, default=0.0)
    ap.add_argument("--seed", type=int, default=0)
    args = ap.parse_args()
    if args.g3 and (not args.source_sha256 or args.deliberation_steps is not None or args.random_correction):
        ap.error("--g3 requires --source-sha256 and uses fixed depths and zero initial correction")
    if not args.g3 and args.deliberation_steps is None:
        args.deliberation_steps = 4
    source_path = Path(args.init).expanduser() / "net.pt"
    out = Path(args.out).expanduser()
    if (out / "net.pt").exists():
        raise FileExistsError("The output holds a checkpoint already")
    digest = file_digest(source_path)
    if args.source_sha256 is not None and digest != args.source_sha256:
        raise ValueError("Unexpected source checkpoint digest")
    out.mkdir(parents=True, exist_ok=True)
    checkpoint = torch.load(source_path, map_location="cpu", weights_only=False)
    if args.g3:
        attached = attach_g3(checkpoint, args.deliberation_width, args.deliberation_candidates, args.seed)
    else:
        attached = attach(checkpoint, args.deliberation_steps, args.deliberation_width,
                          args.deliberation_candidates, args.random_correction, args.seed)
    attached["thinking_warmstart"]["source_checkpoint_sha256"] = digest
    atomic_save(attached, out / "net.pt")
    block = sum(value.numel() for key, value in attached["state_dict"].items() if key.startswith("deliberation."))
    print(f"[attach] {out / 'net.pt'}: deliberation block {block / 1e6:.2f}M parameters, "
          f"{M.G3_DEPTHS if args.g3 else args.deliberation_steps} steps, width {args.deliberation_width}")


if __name__ == "__main__":
    main()
