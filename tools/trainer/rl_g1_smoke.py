"""Smoke-test nets of RL generation 1: a tiny v5 net with a pilot table (terra12b's shape) and a tiny critic without one, both on the real rule catalog
of a source checkpoint, so eval4, convert4 and the trainer read them like the real ones. `python rl_g1_smoke.py --source terra11-main/ --out DIR`
writes DIR/policy/{net.pt,meta.json} (pilot table with the terra-low class last) and DIR/critic/{net.pt,meta.json}."""
import argparse
import json
import shutil
from pathlib import Path

import torch

from checkpoint4 import atomic_save
import model5 as M5

TERRA_LOW = "llm:gpt-6.1-terra@low"
CLASSES = ["llm:claude-opus-5-5@low", "llm:gpt-6.1-sol@medium", TERRA_LOW]


def tiny(source, pilot_classes, layers=1, d_model=32, seed=11):
    saved = torch.load(Path(source) / "net.pt", map_location="cpu", weights_only=False)
    config = dict(saved["config"], d_model=d_model, n_heads=4, n_layers=layers, d_ff=2 * d_model, pilot_classes=list(pilot_classes))
    with torch.random.fork_rng(devices=[]):
        torch.manual_seed(seed)
        net = M5.PlayerNet5(M5.Config5(**config)).eval()
    net.attach_structure(saved["structure"])
    if pilot_classes:
        with torch.no_grad():
            net.pilot_table.weight.copy_(torch.randn_like(net.pilot_table.weight) * .1)
    kept = {key: value for key, value in saved.items() if key not in ("config", "state_dict", "provenance", "optimizer")}
    return {**kept, "config": net.cfg.to_dict(), "state_dict": net.state_dict()}


def write(source, out, pilot_classes, **kw):
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    atomic_save(tiny(source, pilot_classes, **kw), out / "net.pt")
    shutil.copy(Path(source) / "meta.json", out / "meta.json")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--source", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--layers", type=int, default=1)
    args = ap.parse_args()
    write(args.source, Path(args.out) / "policy", CLASSES, layers=args.layers)
    write(args.source, Path(args.out) / "critic", [], layers=args.layers, seed=12)
    print(json.dumps({"policy": str(Path(args.out) / "policy"), "critic": str(Path(args.out) / "critic")}))


if __name__ == "__main__":
    main()
