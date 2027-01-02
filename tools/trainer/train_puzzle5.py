"""Fit the G3 deliberation block on Sol's paired decisions.

Each row is one verified divergence. Repeated depths share the same frozen
proposal and recurrent memory. Report development results only after fitting.
"""
import argparse
from collections import Counter
from copy import copy
from dataclasses import dataclass
import hashlib
from itertools import batched
import json
import math
from pathlib import Path
import re
import struct

import torch
from torch.nn import functional as F

from export_onnx4 import load_export_checkpoint
from model4 import INPUT_NAMES
from model4.config import CAND_FEAT_WIDTH11
from model5.deliberation import Deliberation, G3_DEPTHS, NEG


CONTRACT = "sol_timing_v1"
MULTI_CONTRACT = "sol_timing_v2"
CHOICE_CONTRACT = "sol_choice_v1"
TAP_CONTRACT = "sol_choice_tap_v2"
MANA_CONTRACT = "sol_expired_tap_v1"
CHOICE_CONTRACTS = (CHOICE_CONTRACT, TAP_CONTRACT)
CONTRACTS = (CONTRACT, MULTI_CONTRACT, *CHOICE_CONTRACTS)
METRIC_BATCH_SIZE = 32
DTYPES = {"bool": torch.bool, "f32": torch.float32, "i64": torch.int64}
INTEGER_INPUTS = {"edge_index", "edge_type", "cand_entity_idx", "cand_seat_idx",
                  "pair_index", "entity_rules", "cand_rules", "thinking_steps"}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def validate_choice(row):
    """Check the label against the exported mask before loading any model."""
    require(not {"prefer_pass", "pass", "taps"}.intersection(row), "timing label in choice pair")
    require("kind" not in row or isinstance(row["kind"], str), "expected a string kind")
    mask = row.get("tensors", {}).get("cand_mask", {})
    data = mask.get("data")
    require(isinstance(data, list) and all(type(bit) is bool for bit in data)
            and mask.get("dtype") == "bool" and mask.get("dims") == [1, len(data)],
            "expected one boolean candidate menu")
    require(all(type(i) is int and 0 <= i < len(data) and data[i]
                for i in (row.get("preferred"), row.get("rejected"), row.get("baseline")))
            and row["preferred"] != row["rejected"],
            "preferred and rejected must be distinct legal candidates and baseline must be legal")


def validate_opening(row):
    """Cross-check a pinned opening. Only Rust can certify the two commands' effects."""
    tensors = row["tensors"]
    mask = tensors["cand_mask"]["data"]
    count = len(mask)
    require(row.get("kind") == "Priority" and row.get("prefix_len") == 0
            and count == (3 if "tap_alias" in row else 2) and all(mask),
            "expected a complete opening priority menu")
    width = CAND_FEAT_WIDTH11
    feat = tensors.get("cand_feat", {})
    values = feat.get("data")
    require(feat.get("dtype") == "f32" and feat.get("dims") == [1, count, width]
            and isinstance(values, list) and len(values) == count * width
            and all(type(v) in (int, float) and math.isfinite(v) for v in values),
            "invalid opening candidate features")
    # Encoder 11 retains the priority action flags and group size from Encoder 7.
    flags = [values[i:i+6] for i in range(0, len(values), width)]
    passes = [i for i, f in enumerate(flags) if f[0] == 1]
    require(len(passes) == 1 and passes[0] in (row["preferred"], row["rejected"])
            and ("mana_waste" not in row or passes[0] == row["preferred"]),
            "opening must compare passing with another action")
    if count == 2:
        return
    alias = row["tap_alias"]
    require(isinstance(alias, list) and all(type(i) is int for i in alias)
            and sorted(alias) == [0, 1, 2] and alias[0] == passes[0],
            "expected distinct pass, direct and indexed tap indices")
    passing, direct, indexed = alias
    require(all(flags[i] == [int(j == column) for j in range(6)]
                for i, column in zip(alias, (0, 5, 4), strict=True))
            and all(values[i * width + 46] == 0 for i in (direct, indexed)),
            "expected an ungrouped direct and indexed tap")
    entities = tensors.get("cand_entity_idx", {})
    ids = entities.get("data")
    visible = tensors.get("entity_mask", {}).get("data")
    require(entities.get("dtype") == "i64" and entities.get("dims") == [1, count]
            and isinstance(ids, list) and len(ids) == count and all(type(i) is int for i in ids)
            and ids[passing] == -1 and ids[direct] == ids[indexed]
            and isinstance(visible, list) and 0 <= ids[direct] < len(visible)
            and visible[ids[direct]] is True, "tap aliases must reference the same visible entity")


def mana_inputs_digest(tensors):
    """Hash the captured tensor bytes without relying on Rust's float formatting."""
    digest = hashlib.sha256()
    codes = {"i64": "q", "f32": "f", "bool": "?"}
    for name, entry in sorted(tensors.items()):
        dtype, values = entry["dtype"], entry["data"]
        require(dtype in codes, "unknown mana tensor type")
        header = [name, dtype, entry["dims"], len(values)]
        digest.update(json.dumps(header, separators=(",", ":"), ensure_ascii=False).encode())
        digest.update(struct.pack(f"<{len(values)}{codes[dtype]}", *values))
    return digest.digest()


def mana_binding_digest(data):
    """Match puzzle4's ordered export, including rows without a penalty."""
    bindings = []
    seen = set()
    for row in data["rows"]:
        proof = row.get("mana_waste")
        charge = None if proof is None else [proof["turn"], proof["units"], proof["milli"]]
        fingerprint = mana_inputs_digest(row["tensors"])
        require(fingerprint not in seen, "repeated neural inputs in mana export")
        seen.add(fingerprint)
        bindings.append([row["position_sha256"], row["decision_sha256"], row["prefix_len"],
                         row["split"], row["preferred"], row["rejected"], row["baseline"],
                         charge, list(fingerprint)])
    encoded = json.dumps([data["source_sha256"], bindings], separators=(",", ":")).encode()
    return hashlib.sha256(encoded).hexdigest()


def tap_binding_digest(mana_digest, rows):
    aliases = [row.get("tap_alias") for row in rows]
    encoded = json.dumps([TAP_CONTRACT, mana_digest, aliases], separators=(",", ":")).encode()
    return hashlib.sha256(encoded).hexdigest()


def check_mana_binding(data):
    # Tap evidence always binds the entire ordered input, even without a penalty.
    digest = mana_binding_digest(data)
    if "mana_binding_sha256" in data:
        require(data["mana_binding_sha256"] == digest,
                "mana evidence no longer matches the exported decisions")
    if data["contract"] == TAP_CONTRACT:
        require(data.get("tap_binding_sha256") == tap_binding_digest(digest, data["rows"]),
                "tap evidence no longer matches the exported decisions")


def validate_mana(data, *, require_binding=False):
    """Validate trusted Rust labels. Never infer waste from a pass preference."""
    proofs = [row for row in data["rows"] if "mana_waste" in row]
    bound = "mana_binding_sha256" in data
    require(not require_binding or bound, "mana penalty needs a fresh bound puzzle4 export")
    if "mana_contract" in data or proofs or bound:
        require(data["contract"] in CHOICE_CONTRACTS and data.get("mana_contract") == MANA_CONTRACT,
                "expected replay-verified choice pairs for mana supervision")
    turns, games = Counter(), Counter()
    for row in sorted(proofs, key=lambda r: r["prefix_len"]):
        proof = row["mana_waste"]
        require(row["split"] == "fit" and row.get("kind") == "Priority"
                and isinstance(proof, dict) and set(proof) == {"turn", "units", "tap", "pass", "milli"}
                and all(type(n) is int for n in proof.values())
                and proof["turn"] > 0 and proof["units"] == 1
                and proof["tap"] == row["rejected"] and proof["pass"] == row["preferred"],
                "expected an exact fit-only basic mana tap against passing")
        sha = row["position_sha256"]
        key = (sha, proof["turn"])
        debit = min(2 * proof["units"], 20 - turns[key], 500 - games[sha])
        require(proof["milli"] == debit, "inconsistent mana budget")
        turns[key] += debit
        games[sha] += debit
    if bound or data["contract"] == TAP_CONTRACT:
        check_mana_binding(data)


def read_pairs(path, source, *, require_binding=False):
    raw = path.read_bytes()
    data = json.loads(raw)
    contract = data["contract"]
    require(contract in CONTRACTS, "expected Sol timing or choice pairs")
    require(data["source_sha256"] == source, "pairs and net.pt have different SHA-256 digests")
    require("tap_alias" not in data and ("tap_binding_sha256" in data) == (contract == TAP_CONTRACT),
            "tap binding requires the tap choice contract")
    if contract == TAP_CONTRACT:
        require(data.get("skipped", []) == [] and any("tap_alias" in row for row in data["rows"]),
                "expected a complete opening export with at least one tap alias")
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
        require("tap_binding_sha256" not in row and ("tap_alias" not in row or contract == TAP_CONTRACT),
                "unexpected tap evidence in decision")
        if contract in CHOICE_CONTRACTS:
            validate_choice(row)
            if contract == TAP_CONTRACT:
                validate_opening(row)
        else:
            require(type(row["prefer_pass"]) is bool, f"{sha} needs a boolean preference")
        if contract != CONTRACT:
            decision = row.get("decision_sha256")
            require(isinstance(decision, str) and re.fullmatch("[0-9a-f]{64}", decision)
                    and decision not in decisions, f"invalid or repeated decision SHA-256 {decision}")
            decisions.add(decision)
            prefix = row.get("prefix_len")
            require(type(prefix) is int and prefix >= 0, f"invalid prefix_len for {decision}")
            if prefix or contract in CHOICE_CONTRACTS:
                require((sha, prefix) not in windows, f"repeated decision point {sha} at {prefix}")
                windows.add((sha, prefix))
                continue
        else:
            require("decision_sha256" not in row and "prefix_len" not in row,
                    "decision IDs and prefixes require sol_timing_v2")
        require(sha not in roots, f"repeated root position {sha}")
        roots.add(sha)
        directions.add((split, row["prefer_pass"]))
    if contract in CHOICE_CONTRACTS:
        require(set(positions.values()) == {"fit", "dev"}, "choice pairs need both fit and dev")
    else:
        require(directions == {(s, p) for s in ("fit", "dev") for p in (False, True)},
                "fit and dev must each have both pass and tap preferences at the root")
        require(roots == set(positions), "every position needs a root decision")
    validate_mana(data, require_binding=require_binding)
    return data["rows"], hashlib.sha256(raw).hexdigest(), contract


def inputs_for(row, device, contract=CONTRACT):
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
    if contract not in CHOICE_CONTRACTS:
        valid = set(mask[0].nonzero().flatten().tolist())
        taps = row["taps"]
        require(isinstance(taps, list) and taps, "missing mana taps")
        indices = [row["pass"], *taps]
        require(all(type(i) is int for i in [*indices, row["baseline"]])
                and len(indices) == len(set(indices)) and set(indices) <= valid and row["baseline"] in valid,
                "pass, distinct taps and baseline must be valid candidates")
    return tuple(inputs[name].to(device) for name in INPUT_NAMES)


class Menu:
    fixed_gap = None
    depth_inputs = None

    def logits(self, block, depth):
        steps = (self.depth_inputs[depth] if self.depth_inputs is not None else
                 torch.tensor([depth], dtype=torch.long, device=self.proposal[0].device))
        return block(*self.proposal, depth=steps, limit=depth)[0]

    def top_index(self, logits):
        return logits.masked_fill(~self.proposal[2][0], -torch.inf).argmax()

    def top(self, logits):
        return self.top_index(logits).item()

    def log_policy(self, logits):
        # Include every valid action, even those without a preference label.
        return F.log_softmax(logits[self.proposal[2][0]], dim=0)


@dataclass
class Case(Menu):
    sha: str
    split: str
    prefer_pass: bool
    passing: int
    taps: list[int]
    proposal: tuple
    decision_sha256: str | None = None
    prefix_len: int = 0

    def compared(self):
        # A tap below today's maximum can overtake it after the next update.
        return (self.passing, *self.taps)

    def margin(self, logits):
        gap = logits[self.passing] - logits[self.taps].amax()
        return gap if self.prefer_pass else -gap

    def score(self, top):
        return dict(prefer_pass=self.prefer_pass,
                    correct=top == self.passing if self.prefer_pass else top in self.taps)


@dataclass
class ChoiceCase(Menu):
    sha: str
    split: str
    preferred: int
    rejected: int
    proposal: tuple
    decision_sha256: str
    prefix_len: int
    kind: str | None = None
    mana_milli: int = 0
    tap_reachable: bool = False
    tap_alias: list[int] | None = None

    def compared(self):
        if self.tap_alias is not None:
            return tuple(self.tap_alias)
        return (self.preferred, self.rejected)

    def margin(self, logits):
        if self.tap_alias is not None:
            # One greedy decision. Either spelling can become the highest tap.
            passing, direct, indexed = self.tap_alias
            gap = logits[passing] - torch.maximum(logits[direct], logits[indexed])
            return gap if self.preferred == passing else -gap
        return logits[self.preferred] - logits[self.rejected]

    def score(self, top):
        result = dict(preferred=self.preferred, rejected=self.rejected, kind=self.kind,
                      correct=top == self.preferred)
        if self.tap_alias is not None:
            result["tap_alias"] = self.tap_alias
            if self.preferred != self.tap_alias[0]:
                result["correct"] = top in self.tap_alias[1:]
        return result


def strictly_outside(offered, compared, capacity):
    """Prove that no label can receive a correction, even with arbitrary top-k ties."""
    require(capacity > 0 and compared
            and all(0 <= i < len(offered) and math.isfinite(offered[i]) for i in compared),
            "comparison missing from the frozen proposal")
    # At least M legal answers must strictly outrank *all* labelled actions.
    # Masked padding can point to index zero but cannot contribute a correction.
    best = max(offered[i] for i in compared)
    return sum(score > best for score in offered) >= capacity


@torch.no_grad()
def cache_case(net, row, device, contract=CONTRACT, *, depth_inputs=None):
    # Keep ordinary detached tensors. The block needs them for backward later.
    inputs = inputs_for(row, device, contract)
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
    if contract in CHOICE_CONTRACTS:
        case = ChoiceCase(sha, row["split"], row["preferred"], row["rejected"], captures[0],
                          row["decision_sha256"], row["prefix_len"], row.get("kind"),
                          tap_alias=row.get("tap_alias"))
    else:
        case = Case(sha, row["split"], row["prefer_pass"], row["pass"], row["taps"], captures[0],
                    row.get("decision_sha256"), row.get("prefix_len", 0))
    case.depth_inputs = depth_inputs
    block = net.deliberation
    if "mana_waste" in row:
        # All depths start with the same frozen shortlist. Only the rejected
        # tap itself can receive the auxiliary gradient, so it must be present.
        case.mana_milli = row["mana_waste"]["milli"]
        old_collect, old_trace = block.collect, block.trace
        try:
            block.collect = True
            direct = case.logits(block, 3)
            trace = block.trace
            case.tap_reachable = bool(((trace["index"] == case.rejected) & trace["chosen"]).any())
        finally:
            block.collect, block.trace = old_collect, old_trace
    else:
        direct = case.logits(block, 3)
    torch.testing.assert_close(direct, full, rtol=1e-5, atol=1e-5)
    top = case.top(full)
    require(top == case.top(direct) == row["baseline"],
            f"{sha} K3 top differs from Rust (PyTorch {top}, Rust {row['baseline']})")
    # The proposal is detached, and selection precedes every budgeted step.
    # Only the compared gap is invariant. Other logits, including the top
    # answer, may still change. Short menus cannot need this check.
    if case.split == "fit" and type(block) is Deliberation:
        _, scores, mask, _, _ = case.proposal
        labels = case.compared()
        if scores.shape[1] >= block.candidates + len(labels):
            # Match the cutoff in the proposal's own dtype before copying ranks.
            offered = scores[0].clamp(min=NEG).masked_fill(~mask[0], -torch.inf)
            if strictly_outside(offered.tolist(), labels, block.candidates):
                gap = case.margin(direct)
                require(torch.equal(gap, case.margin(scores[0])), "unexpected correction outside shortlist")
                case.fixed_gap = gap
    return case


def position_weights(cases):
    """Split each position's equal share among its observed decision points."""
    counts = Counter(case.sha for case in cases)
    return [1 / (len(counts) * counts[case.sha]) for case in cases]


def _metric_values(block, batch, depth):
    """Keep only three scalars per decision on the device until the batch is ready."""
    finite, tops, margins = [], [], []
    for case in batch:
        logits = case.logits(block, depth)
        finite.append(torch.isfinite(logits).all())
        tops.append(case.top_index(logits))
        margins.append(case.margin(logits))
    # Queue all three stacks before reading the device. Mixing indices and
    # margins in one tensor could round an integer through a floating dtype.
    flags = torch.stack(finite)
    indices = torch.stack(tops)
    gaps = torch.stack(margins)
    return flags.tolist(), indices.tolist(), gaps.tolist()


@torch.no_grad()
def metrics(block, cases):
    result = {"fit": {}, "dev": {}}
    for split, scores in result.items():
        subset = [case for case in cases if case.split == split]
        weights = position_weights(subset)
        for depth in G3_DEPTHS:
            rows = []
            for batch in batched(subset, METRIC_BATCH_SIZE):
                finite, tops, margins = _metric_values(block, batch, depth)
                for case, valid, top, gap in zip(batch, finite, tops, margins, strict=True):
                    require(valid, f"nonfinite scores for {case.sha}")
                    rows.append(dict(position_sha256=case.sha, decision_sha256=case.decision_sha256,
                                     prefix_len=case.prefix_len, top=top, **case.score(top), margin=gap))
            scores[str(depth)] = dict(
                count=len(rows), correct=sum(row["correct"] for row in rows),
                positions=len({case.sha for case in subset}),
                accuracy=math.fsum(w * r["correct"] for w, r in zip(weights, rows)),
                margin=math.fsum(w * r["margin"] for w, r in zip(weights, rows)), rows=rows)
    return result


def mana_targets(fit):
    require(all(isinstance(case, ChoiceCase) and case.split == "fit" for case in fit),
            "mana penalty requires fit choices only")
    indices = [i for i, case in enumerate(fit) if case.mana_milli and case.tap_reachable]
    require(indices, "no verified, trainable waste taps in fit data")
    require(all(fit[i].fixed_gap is None for i in indices), "reachable tap in a fixed comparison")
    return indices


def mana_loss(case, logits):
    """Bounded pair probability. Stop the extra gradient at the pass score."""
    tap = logits[case.rejected]
    anchor = logits[case.preferred].detach()
    return (case.mana_milli / 1000) * torch.sigmoid(tap - anchor)


def fit_plan(fit, trust_kl):
    """Count guaranteed constants only. Other rows may still have zero gradient."""
    require(fit and all(case.split == "fit" for case in fit), "fit positions only")
    require(math.isfinite(trust_kl) and trust_kl >= 0, "trust-kl must be finite and nonnegative")
    fixed = {i: case.fixed_gap for i, case in enumerate(fit) if case.fixed_gap is not None}
    require(len(fixed) < len(fit), "all fit comparisons are outside the frozen shortlist")
    # Even for a fixed pair, other logits can move under full-menu KL.
    reuse = {} if trust_kl else fixed
    return reuse, dict(decisions=len(fit), fixed_margins=len(fixed), reused_per_update=len(reuse))


def train(block, fit, cycles, lr, trust_kl=0.0, mana_penalty=False):
    reuse, _ = fit_plan(fit, trust_kl)
    targets = mana_targets(fit) if mana_penalty else []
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
            # Preserve the row order, constant loss terms and original position weights.
            logits = [None if i in reuse else case.logits(block, depth) for i, case in enumerate(fit)]
            gaps = torch.stack([reuse[i] if i in reuse else case.margin(logits[i])
                                for i, case in enumerate(fit)])
            pairwise = weights @ F.softplus(-gaps)
            loss = pairwise
            if targets:
                penalty = weights[targets] @ torch.stack([mana_loss(fit[i], logits[i]) for i in targets])
                loss = loss + penalty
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
            if targets:
                history[-1].update(pairwise=pairwise.item(), mana_loss=penalty.item())
    return history


def recompose(checkpoint, net, trial, source, digest, contract=CONTRACT):
    """Rebuild a weights-only G3 for offline export without inheriting the base scores."""
    updates = trial["optimizer_updates"]
    require(contract in CONTRACTS and trial["contract"] == contract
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
    key = "sol_choice" if contract in CHOICE_CONTRACTS else "sol_timing"
    result[key] = {k: trial[k] for k in ("contract", "source_sha256", "pairs_sha256", "optimizer_updates")}
    if "trust_kl" in trial:
        result[key]["trust_kl"] = trial["trust_kl"]
    if "mana_penalty" in trial:
        require(contract in CHOICE_CONTRACTS and trial["mana_penalty"] == MANA_CONTRACT,
                "invalid mana penalty contract")
        result[key]["mana_penalty"] = MANA_CONTRACT
    result["step_num"] = updates
    return result


def run(args):
    require(args.cycles > 0 and math.isfinite(args.lr) and args.lr > 0, "positive cycles and lr required")
    require(not args.out.exists(), "choose a fresh output directory")
    path = args.init / "net.pt"
    with path.open("rb") as stream:
        source = hashlib.file_digest(stream, "sha256").hexdigest()
    mana = getattr(args, "mana_penalty", False)
    rows, digest, contract = read_pairs(args.pairs, source, require_binding=mana)
    if mana:
        require(args.apply_delta is None and any("mana_waste" in row for row in rows),
                "mana penalty requires a new fit with verified expiry evidence")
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
    # All rows are single decisions on this device. Reuse the four immutable
    # depth inputs instead of allocating and uploading one for each forward.
    depth_inputs = {k: torch.tensor([k], dtype=torch.long, device=args.device) for k in G3_DEPTHS}
    cases = [cache_case(net, row, args.device, contract, depth_inputs=depth_inputs) for row in rows]
    del net, rows
    fit = [case for case in cases if case.split == "fit"]
    eligible = len(mana_targets(fit)) if mana else 0
    _, coverage = fit_plan(fit, args.trust_kl)
    initial = metrics(block, cases)
    history = train(block, fit, args.cycles, args.lr, args.trust_kl, mana)
    final = metrics(block, cases)
    delta = {"deliberation." + key: value.detach().cpu() for key, value in block.state_dict().items()}
    require(delta.keys() == original.keys() and all(torch.isfinite(v).all() for v in delta.values()),
            "incomplete or nonfinite deliberation state")
    changed = [key for key, value in delta.items() if not torch.equal(value, original[key])]
    require(changed, "no deliberation tensor changed")
    updates = len(history)
    run_info = dict(contract=contract, source_sha256=source, pairs_sha256=digest, optimizer_updates=updates,
                    trust_kl=args.trust_kl)
    if mana:
        run_info.update(mana_penalty=MANA_CONTRACT, mana_targets=eligible,
                        mana_outside_shortlist=sum(c.mana_milli > 0 and not c.tap_reachable for c in fit))
    report = dict(**run_info, weighting="equal_positions", fit_coverage=coverage, device=args.device,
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
    parser.add_argument("--mana-penalty", action="store_true",
                        help="also downrank verified wasted fit taps from puzzle4 --verify-mana-waste")
    parser.add_argument("--lr", type=float, default=0.00005)
    parser.add_argument("--trust-kl", type=float, default=0.0,
                        help="penalty on KL(initial || current) across each full fit menu at the same depth")
    args = parser.parse_args()
    if args.device == "cpu":
        torch.set_num_threads(min(4, torch.get_num_threads()))
    run(args)


if __name__ == "__main__":
    main()
