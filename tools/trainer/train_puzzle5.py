"""Fit the G3 deliberation block on Sol's paired pass-versus-tap decisions.

Each row is one verified divergence. Repeated depths share the same frozen
proposal and recurrent memory. Report development results only after fitting.
"""
import argparse
from collections import Counter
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
MULTI_CONTRACT = "sol_timing_v2"
DTYPES = {"bool": torch.bool, "f32": torch.float32, "i64": torch.int64}
INTEGER_INPUTS = {"edge_index", "edge_type", "cand_entity_idx", "cand_seat_idx",
                  "pair_index", "entity_rules", "cand_rules", "thinking_steps"}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read_pairs(path, source):
    raw = path.read_bytes()
    data = json.loads(raw)
    contract = data["contract"]
    require(contract in (CONTRACT, MULTI_CONTRACT), "expected Sol timing pairs")
    require(data["source_sha256"] == source, "pairs and net.pt have different SHA-256 digests")
    positions = {}
    decisions = set()
    windows = set()
    roots = set()
    directions = set()
    for row in data["rows"]:
        sha = row.get("position_sha256")
        require(isinstance(sha, str) and re.fullmatch("[0-9a-f]{64}", sha),
                "invalid position SHA-256")
        split = row["split"]
        require(split in ("fit", "dev"), "unknown split")
        require(positions.setdefault(sha, split) == split, f"position in both splits {sha}")
        require(type(row["prefer_pass"]) is bool, f"{sha} needs a boolean preference")
        if contract == MULTI_CONTRACT:
            decision = row.get("decision_sha256")
            require(isinstance(decision, str) and re.fullmatch("[0-9a-f]{64}", decision)
                    and decision not in decisions, f"invalid or repeated decision SHA-256 {decision}")
            decisions.add(decision)
            prefix = row.get("prefix_len")
            require(type(prefix) is int and prefix >= 0, f"invalid prefix_len for {decision}")
            if prefix:
                require((sha, prefix) not in windows, f"repeated decision point {sha} at {prefix}")
                windows.add((sha, prefix))
                continue
        else:
            require("decision_sha256" not in row and "prefix_len" not in row,
                    "decision IDs and prefixes require sol_timing_v2")
        require(sha not in roots, f"repeated root position {sha}")
        roots.add(sha)
        directions.add((split, row["prefer_pass"]))
    require(directions == {(s, p) for s in ("fit", "dev") for p in (False, True)},
            "fit and dev must each have both pass and tap preferences at the root")
    require(roots == set(positions), "every position needs a root decision")
    return data["rows"], hashlib.sha256(raw).hexdigest(), contract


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
    decision_sha256: str | None = None
    prefix_len: int = 0

    def logits(self, block, depth):
        steps = torch.tensor([depth], dtype=torch.long, device=self.proposal[0].device)
        return block(*self.proposal, depth=steps, limit=depth)[0]

    def margin(self, logits):
        gap = logits[self.passing] - logits[self.taps].amax()
        return gap if self.prefer_pass else -gap

    def log_policy(self, logits):
        # Include every valid action, even those without a timing label.
        return F.log_softmax(logits[self.proposal[2][0]], dim=0)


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
    case = Case(sha, row["split"], row["prefer_pass"], row["pass"], row["taps"], captures[0],
                row.get("decision_sha256"), row.get("prefix_len", 0))
    direct = case.logits(net.deliberation, 3)
    torch.testing.assert_close(direct, full, rtol=1e-5, atol=1e-5)
    require(full.argmax().item() == direct.argmax().item() == row["baseline"],
            f"{sha} K3 top differs from Rust (PyTorch {full.argmax().item()}, Rust {row['baseline']})")
    return case


def position_weights(cases):
    """Split each position's equal share among its observed decision points."""
    counts = Counter(case.sha for case in cases)
    return [1 / (len(counts) * counts[case.sha]) for case in cases]


@torch.no_grad()
def metrics(block, cases):
    result = {"fit": {}, "dev": {}}
    for split, scores in result.items():
        subset = [case for case in cases if case.split == split]
        weights = position_weights(subset)
        for depth in G3_DEPTHS:
            rows = []
            for case in subset:
                logits = case.logits(block, depth)
                require(torch.isfinite(logits).all(), f"nonfinite scores for {case.sha}")
                top = logits.argmax().item()
                rows.append(dict(position_sha256=case.sha, decision_sha256=case.decision_sha256,
                                 prefix_len=case.prefix_len, prefer_pass=case.prefer_pass,
                                 top=top, correct=top == case.passing if case.prefer_pass else top in case.taps,
                                 margin=case.margin(logits).item()))
            scores[str(depth)] = dict(
                count=len(rows), correct=sum(row["correct"] for row in rows),
                positions=len({case.sha for case in subset}),
                accuracy=math.fsum(w * r["correct"] for w, r in zip(weights, rows)),
                margin=math.fsum(w * r["margin"] for w, r in zip(weights, rows)), rows=rows)
    return result


def train(block, fit, cycles, lr, trust_kl=0.0):
    require(fit and all(case.split == "fit" for case in fit), "fit positions only")
    require(math.isfinite(trust_kl) and trust_kl >= 0, "trust-kl must be finite and nonnegative")
    params = list(block.parameters())
    optimizer = torch.optim.AdamW(params, lr=lr, weight_decay=0)
    weights = params[0].new_tensor(position_weights(fit))
    if trust_kl:
        # Cache every depth before the very first update. Later depths in the
        # cycle must also compare against the untouched initial policy.
        with torch.no_grad():
            reference = {depth: [case.log_policy(case.logits(block, depth)) for case in fit]
                         for depth in G3_DEPTHS}
    history = []
    for cycle in range(cycles):
        for depth in G3_DEPTHS:
            optimizer.zero_grad(set_to_none=True)
            logits = [case.logits(block, depth) for case in fit]
            gaps = torch.stack([case.margin(z) for case, z in zip(fit, logits)])
            pairwise = weights @ F.softplus(-gaps)
            loss = pairwise
            if trust_kl:
                kl = weights @ torch.stack([
                    F.kl_div(case.log_policy(z), initial, log_target=True, reduction="sum")
                    for case, z, initial in zip(fit, logits, reference[depth])])
                loss = loss + trust_kl * kl
            require(torch.isfinite(loss), "nonfinite pairwise loss")
            loss.backward()
            norm = torch.nn.utils.clip_grad_norm_(params, 1.0, error_if_nonfinite=True)
            optimizer.step()
            history.append(dict(cycle=cycle + 1, depth=depth, loss=loss.item(), grad_norm=norm.item()))
            if trust_kl:
                history[-1].update(pairwise=pairwise.item(), kl=kl.item())
    return history


def recompose(checkpoint, net, trial, source, digest, contract=CONTRACT):
    """Rebuild a weights-only G3 for offline export without inheriting the base scores."""
    updates = trial["optimizer_updates"]
    require(contract in (CONTRACT, MULTI_CONTRACT) and trial["contract"] == contract
            and trial["source_sha256"] == source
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
    if "trust_kl" in trial:
        result["sol_timing"]["trust_kl"] = trial["trust_kl"]
    result["step_num"] = updates
    return result


def run(args):
    require(args.cycles > 0 and math.isfinite(args.lr) and args.lr > 0, "positive cycles and lr required")
    require(not args.out.exists(), "choose a fresh output directory")
    path = args.init / "net.pt"
    with path.open("rb") as stream:
        source = hashlib.file_digest(stream, "sha256").hexdigest()
    rows, digest, contract = read_pairs(args.pairs, source)
    checkpoint, net, _ = load_export_checkpoint(path)
    require(checkpoint["model_version"] == 5 and checkpoint["encoder_version"] == 11
            and net.cfg.thinking_revision == 3, "need a G3 Encoder11 checkpoint")
    if args.apply_delta is not None:
        trial = torch.load(args.apply_delta, map_location="cpu", weights_only=True)
        candidate = recompose(checkpoint, net, trial, source, digest, contract)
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
    history = train(block, [case for case in cases if case.split == "fit"], args.cycles, args.lr, args.trust_kl)
    final = metrics(block, cases)
    delta = {"deliberation." + key: value.detach().cpu() for key, value in block.state_dict().items()}
    require(delta.keys() == original.keys() and all(torch.isfinite(v).all() for v in delta.values()),
            "incomplete or nonfinite deliberation state")
    changed = [key for key, value in delta.items() if not torch.equal(value, original[key])]
    require(changed, "no deliberation tensor changed")
    updates = len(history)
    run_info = dict(contract=contract, source_sha256=source, pairs_sha256=digest, optimizer_updates=updates,
                    trust_kl=args.trust_kl)
    report = dict(**run_info, weighting="equal_positions", device=args.device,
                  cycles=args.cycles, lr=args.lr, initial=initial,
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
    parser.add_argument("--trust-kl", type=float, default=0.0,
                        help="penalty on KL(initial || current) across each full fit menu at the same depth")
    args = parser.parse_args()
    if args.device == "cpu":
        torch.set_num_threads(min(4, torch.get_num_threads()))
    run(args)


if __name__ == "__main__":
    main()
