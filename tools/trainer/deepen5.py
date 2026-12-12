"""Grow a trained v5 net (terra11-main) from 12 to more trunk layers with identity residual blocks (measurement M2-deep).

Same rule as `deepen4.deepen_network` (old block i moves to i * layers // old; the inserted blocks have zero attention and
FFN output projections, so they start as x -> x), but for `PlayerNet5`: the relational layers, candidate decoder, heads and
every other tensor are copied unchanged. The checkpoint's other keys (contracts, architecture, structure) are kept.
`python -m h2_checks identity` (training4) then checks the deeper net against the source on real frames.
"""
from __future__ import annotations

import argparse
import json
from dataclasses import replace
from pathlib import Path

import torch

from checkpoint4 import atomic_save
from torch_io4 import atomic_json, file_digest
import model5 as M5


def deepen_net5(source: M5.PlayerNet5, layers: int, seed: int = 31421):
    old = source.cfg.n_layers
    if layers <= old:
        raise ValueError("Target depth must exceed the source depth")
    if source.cfg.dropout != 0:
        raise ValueError("Function-preserving transfer requires dropout=0")
    mapping = {i: i * layers // old for i in range(old)}
    inserted = sorted(set(range(layers)) - set(mapping.values()))
    with torch.random.fork_rng(devices=[]):
        torch.random.default_generator.manual_seed(seed)
        deeper = M5.PlayerNet5(replace(source.cfg, n_layers=layers))
        deeper.attach_structure(source.rules.data)
    state = deeper.state_dict()
    for key, value in source.state_dict().items():
        if key.startswith("trunk_layers."):
            _, index, suffix = key.split(".", 2)
            key = f"trunk_layers.{mapping[int(index)]}.{suffix}"
        if key not in state:
            raise ValueError(f"{key} has no place in the deeper net")
        state[key] = value
    deeper.load_state_dict(state, strict=True)
    with torch.no_grad():
        for index in inserted:
            layer = deeper.trunk_layers[index]
            for projection in (layer.attn.out_proj, layer.ff[3]):
                projection.weight.zero_()
                projection.bias.zero_()
    return deeper, {"source_layers": old, "target_layers": layers, "copied_layer_map": mapping, "inserted_layers": inserted, "seed": seed,
                    "source_parameters": sum(p.numel() for p in source.parameters()),
                    "target_parameters": sum(p.numel() for p in deeper.parameters())}


def deepen_checkpoint(checkpoint: Path, output: Path, layers: int, seed: int = 31421):
    checkpoint = checkpoint / "net.pt" if checkpoint.is_dir() else checkpoint
    saved = torch.load(checkpoint, map_location="cpu", weights_only=False)
    if saved.get("model_version") != 5:
        raise ValueError("Only v5 checkpoints")
    source = M5.PlayerNet5(M5.Config5(**saved["config"]))
    source.attach_structure(saved["structure"])
    source.load_state_dict(saved["state_dict"], strict=True)
    deeper, report = deepen_net5(source, layers, seed)
    report.update(source_sha256=file_digest(checkpoint), source_provenance=saved.get("provenance"),
                  initialization="zero attention and FFN output projections; identity residual blocks",
                  optimizer_and_memory="fresh; use --init, not --resume")
    output.mkdir(parents=True, exist_ok=False)
    atomic_save({**{k: v for k, v in saved.items() if k not in ("config", "state_dict", "provenance")},
                 "config": deeper.cfg.to_dict(), "state_dict": deeper.state_dict(), "provenance": report}, output / "net.pt")
    atomic_json(output / "depth-transfer.json", report)
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--model", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--layers", type=int, default=18)
    parser.add_argument("--seed", type=int, default=31421)
    args = parser.parse_args()
    torch.set_num_threads(4)
    report = deepen_checkpoint(args.model.expanduser(), args.out.expanduser(), args.layers, args.seed)
    print(json.dumps({k: v for k, v in report.items() if k != "source_provenance"}, indent=1))


if __name__ == "__main__":
    main()
