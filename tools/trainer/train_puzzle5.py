"""Fit the G3 deliberation block on Sol's paired pass-versus-tap decisions.

Each row is one verified divergence. Repeated depths share the same frozen
proposal and recurrent memory. Report development results only after fitting.
"""
import argparse
from copy import copy
from dataclasses import dataclass
import hashlib
import json
import math
from pathlib import Path
import re

import torch
from torch.nn import functional as F

from export_onnx4 import load_export_checkpoint
from model4 import INPUT_NAMES
from model5.deliberation import G3_DEPTHS


CONTRACT = "sol_timing_v1"
DTYPES = {"bool": torch.bool, "f32": torch.float32, "i64": torch.int64}
INTEGER_INPUTS = {"edge_index", "edge_type", "cand_entity_idx", "cand_seat_idx",
                  "pair_index", "entity_rules", "cand_rules", "thinking_steps"}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read_pairs(path, source):
    raw = path.read_bytes()
    data = json.loads(raw)
    require(data["contract"] == CONTRACT, "expected Sol timing pairs")
    require(data["source_sha256"] == source, "pairs and net.pt have different SHA-256 digests")
    seen = set()
    directions = set()
    for row in data["rows"]:
        sha = row["position_sha256"]
        require(re.fullmatch("[0-9a-f]{64}", sha) and sha not in seen,
                f"invalid or repeated position SHA-256 {sha}")
        seen.add(sha)
        require(type(row["prefer_pass"]) is bool, f"{sha} needs a boolean preference")
        directions.add((row["split"], row["prefer_pass"]))
    require(directions == {(s, p) for s in ("fit", "dev") for p in (False, True)},
            "fit and dev must each have both pass and tap preferences")
    return data["rows"], hashlib.sha256(raw).hexdigest()


def inputs_for(row, device):
    tensors = row["tensors"]
    require(set(tensors) == set(INPUT_NAMES), "incomplete or unexpected G3 inputs")
    inputs = {}
    for name in INPUT_NAMES:
        entry = tensors[name]
        dtype = "bool" if name.endswith("_mask") else "i64" if name in INTEGER_INPUTS else "f32"
        dims = entry["dims"]
        require(entry["dtype"] == dtype and dims and dims[0] == 1
                and all(type(n) is int and n > 0 for n in dims)
                and math.prod(dims) == len(entry["data"]), f"invalid tensor {name}")
        value = torch.tensor(entry["data"], dtype=DTYPES[dtype]).reshape(dims)
        require(torch.isfinite(value).all(), f"nonfinite tensor {name}")
        inputs[name] = value
    require(inputs["thinking_steps"].tolist() == [3], "need a K3 capture")
    mask = inputs["cand_mask"]
    require(mask.ndim == 2, "expected one candidate menu")
    valid = set(mask[0].nonzero().flatten().tolist())
    taps = row["taps"]
    require(isinstance(taps, list) and taps, "missing mana taps")
    indices = [row["pass"], *taps]
    require(all(type(i) is int for i in [*indices, row["baseline"]])
            and len(indices) == len(set(indices)) and set(indices) <= valid and row["baseline"] in valid,
            "pass, distinct taps and baseline must be valid candidates")
    return tuple(inputs[name].to(device) for name in INPUT_NAMES)


@dataclass
class Case:
    sha: str
    split: str
    prefer_pass: bool
    passing: int
    taps: list[int]
    proposal: tuple

    def logits(self, block, depth):
        steps = torch.tensor([depth], dtype=torch.long, device=self.proposal[0].device)
        return block(*self.proposal, depth=steps, limit=depth)[0]

    def margin(self, logits):
        gap = logits[self.passing] - logits[self.taps].amax()
        return gap if self.prefer_pass else -gap


@torch.no_grad()
def cache_case(net, row, device):
    # Keep ordinary detached tensors. The block needs them for backward later.
    inputs = inputs_for(row, device)
    captures = []

    def capture(_block, args):
        captures.append(tuple(t.detach() for t in args[:5]))

    hook = net.deliberation.register_forward_pre_hook(capture)
    try:
        full = net(*inputs)[1][0]
    finally:
        hook.remove()
    sha = row["position_sha256"]
    require(len(captures) == 1 and torch.isfinite(full).all(), f"invalid K3 output for {sha}")
    case = Case(sha, row["split"], row["prefer_pass"], row["pass"], row["taps"], captures[0])
    direct = case.logits(net.deliberation, 3)
    torch.testing.assert_close(direct, full, rtol=1e-5, atol=1e-5)
    require(full.argmax().item() == direct.argmax().item() == row["baseline"],
            f"{sha} K3 top differs from Rust (PyTorch {full.argmax().item()}, Rust {row['baseline']})")
    return case


@torch.no_grad()
def metrics(block, cases):
    result = {"fit": {}, "dev": {}}
    for split, scores in result.items():
        for depth in G3_DEPTHS:
            rows = []
            for case in cases:
                if case.split != split:
                    continue
                logits = case.logits(block, depth)
                require(torch.isfinite(logits).all(), f"nonfinite scores for {case.sha}")
                top = logits.argmax().item()
                rows.append(dict(position_sha256=case.sha, prefer_pass=case.prefer_pass,
                                 top=top, correct=top == case.passing if case.prefer_pass else top in case.taps,
                                 margin=case.margin(logits).item()))
            count = len(rows)
            correct = sum(row["correct"] for row in rows)
            scores[str(depth)] = dict(count=count, correct=correct, accuracy=correct / count,
                                      margin=sum(r["margin"] for r in rows) / count, rows=rows)
    return result


def train(block, fit, cycles, lr):
    require(fit and all(case.split == "fit" for case in fit), "fit positions only")
    params = list(block.parameters())
    optimizer = torch.optim.AdamW(params, lr=lr, weight_decay=0)
    history = []
    for cycle in range(cycles):
        for depth in G3_DEPTHS:
            optimizer.zero_grad(set_to_none=True)
            # One vote per position, independent of how many interchangeable
            # lands it offers. The highest-scoring tap competes with the pass.
            gaps = torch.stack([case.margin(case.logits(block, depth)) for case in fit])
            loss = F.softplus(-gaps).mean()
            require(torch.isfinite(loss), "nonfinite pairwise loss")
            loss.backward()
            norm = torch.nn.utils.clip_grad_norm_(params, 1.0, error_if_nonfinite=True)
            optimizer.step()
            history.append(dict(cycle=cycle + 1, depth=depth, loss=loss.item(), grad_norm=norm.item()))
    return history


def recompose(checkpoint, net, trial, source, digest):
    """Rebuild a weights-only G3 for offline export without inheriting the base scores."""
    updates = trial["optimizer_updates"]
    require(trial["contract"] == CONTRACT and trial["source_sha256"] == source
            and trial["pairs_sha256"] == digest and trial["config"] == checkpoint["config"],
            "delta does not match the checkpoint and pairs")
    require(type(updates) is int and updates > 0 and updates % len(G3_DEPTHS) == 0
            and updates == trial["step_num"], "incomplete training cycle")
    state = checkpoint["state_dict"]
    delta = trial["delta"]
    require(delta and set(delta) == {k for k in state if k.startswith("deliberation.")},
            "expected the full deliberation block only")
    for key, value in delta.items():
        require(value.shape == state[key].shape and value.dtype == state[key].dtype
                and torch.isfinite(value).all(), f"invalid tensor {key}")
    require(any(not torch.equal(v, state[k]) for k, v in delta.items()), "unchanged delta")
    # Keep PyTorch's state_dict ordering and per-module version metadata.
    merged = copy(state)
    merged.update(delta)
    net.load_state_dict(merged, strict=True)
    keep = ("model_version", "architecture", "trajectory_version", "sampling_version",
            "encoder_version", "config", "state_dict", "structure", "critic_semantics")
    result = {k: checkpoint[k] for k in keep if k in checkpoint}
    result["state_dict"] = merged
    result["pilot_weights_only"] = True
    result["sol_timing"] = {k: trial[k] for k in ("contract", "source_sha256", "pairs_sha256", "optimizer_updates")}
    result["step_num"] = updates
    return result


def run(args):
    require(args.cycles > 0 and math.isfinite(args.lr) and args.lr > 0, "positive cycles and lr required")
    require(not args.out.exists(), "choose a fresh output directory")
    path = args.init / "net.pt"
    with path.open("rb") as stream:
        source = hashlib.file_digest(stream, "sha256").hexdigest()
    rows, digest = read_pairs(args.pairs, source)
    checkpoint, net, _ = load_export_checkpoint(path)
    require(checkpoint["model_version"] == 5 and checkpoint["encoder_version"] == 11
            and net.cfg.thinking_revision == 3, "need a G3 Encoder11 checkpoint")
    if args.apply_delta is not None:
        trial = torch.load(args.apply_delta, map_location="cpu", weights_only=True)
        candidate = recompose(checkpoint, net, trial, source, digest)
        args.out.mkdir(parents=True, exist_ok=False)
        with (args.out / "net.pt").open("xb") as stream:
            torch.save(candidate, stream)
        return
    config = checkpoint["config"]
    original = {k: v for k, v in checkpoint["state_dict"].items() if k.startswith("deliberation.")}
    del checkpoint
    net.requires_grad_(False)
    net.rules = net.rules.freeze()
    net.eval().to(args.device)
    block = net.deliberation.requires_grad_(True)
    cases = [cache_case(net, row, args.device) for row in rows]
    del net, rows
    initial = metrics(block, cases)
    history = train(block, [case for case in cases if case.split == "fit"], args.cycles, args.lr)
    final = metrics(block, cases)
    delta = {"deliberation." + key: value.detach().cpu() for key, value in block.state_dict().items()}
    require(delta.keys() == original.keys() and all(torch.isfinite(v).all() for v in delta.values()),
            "incomplete or nonfinite deliberation state")
    changed = [key for key, value in delta.items() if not torch.equal(value, original[key])]
    require(changed, "no deliberation tensor changed")
    updates = len(history)
    run_info = dict(contract=CONTRACT, source_sha256=source, pairs_sha256=digest, optimizer_updates=updates)
    report = dict(**run_info, device=args.device, cycles=args.cycles, lr=args.lr, initial=initial,
                  final=final, changed_tensors=changed, updates=history)
    text = json.dumps(report, indent=2, allow_nan=False)
    args.out.mkdir(parents=True, exist_ok=False)
    torch.save(dict(**run_info, delta=delta, config=config, step_num=updates), args.out / "delta.pt")
    (args.out / "report.json").write_text(text + "\n")
    print(text)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--init", type=Path, required=True, help="trusted local G3 directory with net.pt")
    parser.add_argument("--pairs", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--apply-delta", type=Path, help="restore an offline candidate from delta.pt and exit")
    parser.add_argument("--device", choices=("cpu", "cuda"), default="cpu")
    parser.add_argument("--cycles", type=int, default=8)
    parser.add_argument("--lr", type=float, default=0.00005)
    args = parser.parse_args()
    if args.device == "cpu":
        torch.set_num_threads(min(4, torch.get_num_threads()))
    run(args)


if __name__ == "__main__":
    main()
