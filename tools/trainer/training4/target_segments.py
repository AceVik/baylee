"""`--target-segments-only`: gradient only where a segment holds a training target, memory exact everywhere.

A search-distillation dataset labels about one frame in 400; most steps of a pass carry nothing to fit. With
this option a pass is cut down to what a fit needs:

  * the sampler (`TargetSegmentSampler`) drops every segment of a game after the game's last segment with a
    target (`loss_weight > 0` on a decision), and every game without one; the rest is the ordinary sampler's
    walk (lanes, shuffle per epoch under `--seed`, balanced lanes), so the memory entering any kept segment is
    what full-game training gives there;
  * a batch step with no target in any lane (`lane_counts` of the collated batch) is passive: the net (and the
    `--anchor-kl` reference) run over it without a graph to carry the memory (`passive_memory`), nothing is
    scored, no optimizer step, no step counted. Every other step is an ordinary training step, whatever its
    other lanes hold (a lane without a target is then held by the anchor only).

So a step the run counts is a gradient step, and there are at most as many of them per pass as there are target
segments.
"""
import numpy as np
import torch

from sampler4 import StatefulBatchSampler4
from . import long_menus


def row_targets(dataset):
    """Bool per store row: a decision frame with `loss_weight > 0`, read from the frame headers alone."""
    store = dataset.store
    flags = np.asarray(store.index["flags"])
    found = np.zeros(len(flags), dtype=bool)
    for row in range(len(flags)):
        if not flags[row] & 1:
            continue
        try:
            weight = store.read_header(row)[13]
        except ValueError:  # a frame stored as JSON
            weight = store.read(row).get("loss_weight", 1.0)
        found[row] = weight > 0
    return found


def segment_targets(dataset):
    """Bool per segment of `dataset`: it holds a target frame."""
    rows = row_targets(dataset)
    return np.array([bool(rows[segment].any()) for segment in dataset.segments])


class TargetSegmentSampler(StatefulBatchSampler4):
    """`StatefulBatchSampler4` over each game cut after its last target segment."""

    def __init__(self, dataset, batch_size, seed=42, targets=None):
        super().__init__(dataset, batch_size, shuffle=True, seed=seed)
        self.targets = segment_targets(dataset) if targets is None else targets
        self.cut = []
        for trajectory in dataset.trajectories:
            held = [i for i, segment in enumerate(trajectory) if self.targets[segment]]
            self.cut.append(trajectory[:held[-1] + 1] if held else [])

    def _trajectories(self):
        return self.cut

    def plan(self):
        """What a pass reads: games and segments kept of the dataset's, target segments among them."""
        every = [s for t in self.dataset.trajectories for s in t]
        kept = [s for t in self.cut for s in t]
        return dict(trajectories=sum(1 for t in self.cut if t), of=len(self.dataset.trajectories),
                    segments=len(kept), of_segments=len(every), target_segments=int(self.targets[kept].sum()))


def lane_counts(host):
    """`(target, other)` real lanes of a collated batch: with a target frame, and without (padding lanes are
    neither)."""
    real = host["segment_index"] >= 0
    held = ((host["loss_weight"] > 0) & host["is_decision"].bool() & host["step_valid"].bool()).any(1) & real
    return int(held.sum()), int((real & ~held).sum())


@torch.no_grad()
def passive_memory(net, M, host, hidden, parts, *, anchor, device, bf16, depth_schedule, step_num, board_chunk,
                   decision_chunk, prune_heads):
    """The memory after a batch nobody trains on: the net over `host` as a training step runs it (`parts` as
    `long_menus.lane_parts` gives them, None for the whole batch), no graph; the anchor's reference advances
    its own stream the same way. `hidden` enters the batch; the memory leaving it is returned."""
    options = dict(device=device, bf16=bf16, depth_schedule=depth_schedule, step_num=step_num,
                   board_chunk=board_chunk, decision_chunk=decision_chunk, prune_heads=prune_heads)
    if anchor is not None:
        anchor.frames(host, parts, **options)
    if parts is None:
        final = long_menus.run_part(net, M, host, hidden, **options)[1]
    else:
        order = parts.together + [lane for lanes in parts.apart for lane in lanes]
        memory = [long_menus._frames(net, M, host, lanes, hidden, None, **options)[1]
                  for lanes in ([parts.together] if parts.together else []) + list(parts.apart)]
        final = long_menus._put_back(memory, order, device)
    net.clear_structure()
    return final
