"""H2 checks on real validation frames, before the fit and before the play test.

    python -m training4.h2_checks warmstart --init terra11-main --data DATA --plan h2-plan.json
    python -m training4.h2_checks precheck  --base terra11-main --model terra12 --data DATA --plan h2-plan.json

`warmstart` (stop point 2): terra11-main with a zero pilot table must answer exactly as terra11-main,
output for output, on real frames and for every pilot class. `precheck` (gate): on held-out trajectories
of the pilot class `--class`, how often the net's top choice is the recorded teacher choice, for the
base net (it knows no class) and the fitted net (given the class). Both walk whole trajectories as a
player does: an observation at depth 0, a decision at `--thinking-steps`, each net carrying its memory.
Exit status 1 when the check fails; the report is printed and written to `--out`.
"""
from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path

import numpy as np
import torch

import dataset4 as D4
import h2_pilots
import model4 as M

TERRA_LOW = "llm:gpt-6.1-terra@low"


def load_net(path, device):
    from export_onnx4 import load_export_checkpoint
    checkpoint, net, _ = load_export_checkpoint(Path(path).expanduser() / "net.pt")
    net.rules = net.rules.freeze()
    return checkpoint, net.to(device)


def zero_table_net(checkpoint, classes, device):
    """The checkpoint's net with a zero pilot table over `classes`: the H2 start."""
    import model5 as M5
    config = M5.Config5(**{**checkpoint["config"], "pilot_classes": list(classes)})
    net = M5.PlayerNet5(config).eval()
    net.attach_structure(checkpoint["structure"])
    net.load_state_dict(M5.warmstart_pilot_table(checkpoint["state_dict"], net), strict=True)
    net.rules = net.rules.freeze()
    return net.to(device)


def val_dataset(data, plan, checkpoint, split="val"):
    dataset = D4.TrajectoryDataset4(Path(data).expanduser(), split=split, unroll_len=32,
                                    encoder_version=checkpoint["encoder_version"])
    h2_pilots.attach(dataset, plan, split)
    return dataset


def frames(dataset, trajectory):
    """`(segment item, step)` of a trajectory's real frames, in order."""
    for segment in trajectory:
        item = dataset[segment]
        for t in range(len(item["step_valid"])):
            if item["step_valid"][t]:
                yield item, t


def step_inputs(item, t, device):
    return tuple(torch.from_numpy(item[name][t:t + 1]).to(device) for name in M.INPUT_NAMES[:-2])


def warmstart(args):
    device = torch.device(args.device)
    if device.type == "cuda":
        # TF32 (default on Ampere/Hopper) rounds the two nets' matmuls differently; the check is about structure.
        torch.backends.cuda.matmul.allow_tf32 = False
        torch.backends.cudnn.allow_tf32 = False
        torch.set_float32_matmul_precision("highest")
    plan = h2_pilots.load_plan(args.plan)
    checkpoint, base = load_net(args.init, device)
    zero = zero_table_net(checkpoint, plan["classes"], device)
    dataset = val_dataset(args.data, plan, checkpoint)
    classes = len(plan["classes"]) + 1
    worst, frames_seen, began = 0., 0, time.perf_counter()
    for number, trajectory in enumerate(dataset.trajectories[::args.every]):
        h_base = torch.zeros(1, M.RECURRENT_SLOTS, base.cfg.d_model, device=device)
        h_zero = h_base.clone()
        for item, t in frames(dataset, trajectory):
            depth = torch.tensor([args.thinking_steps if item["is_decision"][t] else 0], dtype=torch.int64, device=device)
            inputs = step_inputs(item, t, device)
            # The recorded seat's class and a rotating one: a zero table has to ignore both.
            pilot = torch.tensor([int(item["pilot_class"][t]) if frames_seen % 2 == 0 else frames_seen % classes], device=device)
            with torch.inference_mode():
                want = base(*inputs, h_base, depth)
                got = zero(*inputs, h_zero, depth, pilot_class=pilot)
            worst = max(worst, max(float((a.float() - b.float()).abs().max()) for a, b in zip(got, want)))
            h_base, h_zero = want[0], got[0]
            frames_seen += 1
            if frames_seen >= args.max_frames:
                break
        if frames_seen >= args.max_frames:
            break
    report = dict(check="warmstart", device=str(device), frames=frames_seen, classes=classes, max_abs_diff=worst, limit=1e-5,
                  passed=bool(frames_seen > 0 and worst < 1e-5), seconds=time.perf_counter() - began)
    return report


def identity(args):
    """M2-deep: a deepened net must answer exactly as its source (no pilot table in either), on real frames."""
    device = torch.device(args.device)
    if device.type == "cuda":
        torch.backends.cuda.matmul.allow_tf32 = False
        torch.backends.cudnn.allow_tf32 = False
        torch.set_float32_matmul_precision("highest")
    plan = h2_pilots.load_plan(args.plan)
    checkpoint, base = load_net(args.init, device)
    _, deep = load_net(args.model, device)
    if args.pilot_class:   # a net with a table is played as one class: both nets add that row to the viewing seat, as the export does
        from recurrent_ppo4.checkpoint import bake_pilot_class
        bake_pilot_class(base, args.pilot_class)
        bake_pilot_class(deep, args.pilot_class)
        base.pilot_constant, deep.pilot_constant = base.pilot_constant.to(device), deep.pilot_constant.to(device)
    dataset = val_dataset(args.data, plan, checkpoint)
    worst, frames_seen, began = 0., 0, time.perf_counter()
    for trajectory in dataset.trajectories[::args.every]:
        h_base = torch.zeros(1, M.RECURRENT_SLOTS, base.cfg.d_model, device=device)
        h_deep = h_base.clone()
        for item, t in frames(dataset, trajectory):
            depth = torch.tensor([args.thinking_steps if item["is_decision"][t] else 0], dtype=torch.int64, device=device)
            inputs = step_inputs(item, t, device)
            with torch.inference_mode():
                want = base(*inputs, h_base, depth)
                got = deep(*inputs, h_deep, depth)
            worst = max(worst, max(float((a.float() - b.float()).abs().max()) for a, b in zip(got, want)))
            h_base, h_deep = want[0], got[0]
            frames_seen += 1
            if frames_seen >= args.max_frames:
                break
        if frames_seen >= args.max_frames:
            break
    return dict(check="identity", device=str(device), pilot_class=args.pilot_class or None, frames=frames_seen, layers=[base.cfg.n_layers, deep.cfg.n_layers],
                parameters=[sum(p.numel() for p in base.parameters()), sum(p.numel() for p in deep.parameters())],
                max_abs_diff=worst, limit=1e-5, passed=bool(frames_seen > 0 and worst < 1e-5), seconds=time.perf_counter() - began)


def precheck(args):
    device = torch.device(args.device)
    plan = h2_pilots.load_plan(args.plan)
    index = plan["classes"].index(args.pilot_class)
    checkpoint, base = load_net(args.base, device)
    _, fitted = load_net(args.model, device)
    if list(fitted.cfg.pilot_classes) != list(plan["classes"]):
        raise ValueError("The fitted net's pilot classes differ from the plan's")
    dataset = val_dataset(args.data, plan, checkpoint, args.split)
    _, pilot_of = dataset.pilot_segments
    chosen = [trajectory for trajectory in dataset.trajectories if pilot_of[trajectory[0]] == index][::args.every]
    began, n, hits_base, hits_fit, both, only_base, only_fit, seen = time.perf_counter(), 0, 0, 0, 0, 0, 0, 0
    for trajectory in chosen:
        h_base = torch.zeros(1, M.RECURRENT_SLOTS, base.cfg.d_model, device=device)
        h_fit = h_base.clone()
        for item, t in frames(dataset, trajectory):
            decision = bool(item["is_decision"][t])
            depth = torch.tensor([args.thinking_steps if decision else 0], dtype=torch.int64, device=device)
            inputs = step_inputs(item, t, device)
            pilot = torch.tensor([index], device=device)
            with torch.inference_mode():
                out_base = base(*inputs, h_base, depth)
                out_fit = fitted(*inputs, h_fit, depth, pilot_class=pilot)
            h_base, h_fit = out_base[0], out_fit[0]
            mask = item["cand_mask"][t]
            if not (decision and int(item["head"][t]) == 0 and float(item["loss_weight"][t]) > 0 and mask.sum() > 1):
                continue
            width = out_base[1].shape[1]
            valid = torch.from_numpy(mask[:width]).to(device)
            pick = lambda logits: int(torch.where(valid, logits[0, :width].float(), -torch.inf).argmax())
            target = int(item["single_idx"][t])
            hit_base, hit_fit = pick(out_base[1]) == target, pick(out_fit[1]) == target
            n += 1
            hits_base += hit_base
            hits_fit += hit_fit
            both += hit_base and hit_fit
            only_base += hit_base and not hit_fit
            only_fit += hit_fit and not hit_base
            if n >= args.max_decisions:
                break
        seen += 1
        if n >= args.max_decisions:
            break
    gain = (hits_fit - hits_base) / n if n else float("nan")
    report = dict(check="precheck", split=args.split, pilot_class=args.pilot_class, trajectories=seen, decisions=n,
                  hit_base=hits_base / max(n, 1), hit_fitted=hits_fit / max(n, 1), gain_points=100 * gain,
                  only_fitted=only_fit, only_base=only_base, both=both, required_points=args.required_points,
                  passed=bool(n > 0 and 100 * gain >= args.required_points), seconds=time.perf_counter() - began)
    return report


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="mode", required=True)
    for name in ("warmstart", "precheck", "identity"):
        p = sub.add_parser(name)
        p.add_argument("--data", required=True)
        p.add_argument("--plan", required=True)
        p.add_argument("--thinking-steps", type=int, default=2)
        p.add_argument("--every", type=int, default=1, help="Every k-th validation trajectory")
        p.add_argument("--device", default="cuda" if torch.cuda.is_available() else "cpu")
        p.add_argument("--threads", type=int, default=8)
        p.add_argument("--out", default="")
        if name in ("warmstart", "identity"):
            p.add_argument("--init", required=True, help="Directory of terra11-main (net.pt)")
            p.add_argument("--max-frames", type=int, default=2000)
            if name == "identity":
                p.add_argument("--model", required=True, help="Directory of the deepened net (net.pt)")
                p.add_argument("--pilot-class", default="", help="Nets with a pilot table: the class both are played as (terra-low)")
        else:
            p.add_argument("--split", default="val", choices=("val", "train"))
            p.add_argument("--base", required=True, help="Directory of terra11-main (net.pt)")
            p.add_argument("--model", required=True, help="Directory of the fitted net (net.pt)")
            p.add_argument("--class", dest="pilot_class", default=TERRA_LOW)
            p.add_argument("--max-decisions", type=int, default=6000)
            p.add_argument("--required-points", type=float, default=2.0)
    args = parser.parse_args(argv)
    torch.set_num_threads(args.threads)
    report = {"warmstart": warmstart, "identity": identity, "precheck": precheck}[args.mode](args)
    text = json.dumps(report, indent=1)
    if args.out:
        Path(args.out).write_text(text + "\n")
    print(text, flush=True)
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
