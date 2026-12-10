"""`--anchor-kl W`: hold the net's own answers at the frozen `--init` policy while the dataset moves others.

A search-distillation dataset (`search_distillation_v1`) gives a positive policy weight to the few decisions
a lookahead search answered differently, and weight 0 to every other frame. Nothing then holds the net's own
decisions, and a fit drifts on them. This adds `W * KL(r1 || student)` at every decision that

  (a) is a genuine choice: valid, a decision, and more than one legal option (single choice), a free binary
      entry (subset, pair), or a scalar head (the diagnostics' `genuine_choice` without its weight clause),
  (b) carries no positive policy weight in the batch (`loss_weight <= 0`), and
  (c) was answered by the net seat: `source_kind` Net (0) or Search (3) (`dataset4.SOURCE_KIND_MAP`).
      House (1), Forced (2) and External (4) frames are never anchored: the net's policy on an opponent's
      frame is irrelevant, and a forced one has no choice. A search answer whose override was set aside
      (weight 0) is anchored too: the net keeps its own answer there.

r1 is `distill.Reference`, a frozen copy of the --init weights; it reads the same inputs through the same
execution as the student (eager or deferred, the long-menu parts of a split step) but encodes its own boards
and carries its own memory, one stream per lane like the student's. The KL terms are those of the distillation
loss (`distill.categorical_kl`, `_bernoulli_kl`, the scalar's squared distance), each as a mean over its
rows; their sum is the anchor's value.
"""
import copy

import torch

from . import long_menus
from .distill import Reference, _bernoulli_kl, categorical_kl, log_policies

#: `source_kind` values of the net seat (Net, Search).
NET_SEAT = (0, 3)
KIND_NAMES = ("single", "subset", "pair", "scalar")
#: Layout of the stats vector: per-kind sums, per-kind row counts, then rows kept out by source (House,
#: Forced, External: genuine weight-0 decisions the anchor did not take).
STATS = 2 * len(KIND_NAMES) + 3


def anchor_terms(prepared, ref, batch, plans):
    """`(sums, counts)` of the anchor's four KL terms over the batch (`sums` carries the graph) and the
    stats vector `[sums(4), counts(4), skipped by source House, Forced, External]`."""
    device = prepared[0][4].device
    if "source_kind" not in batch:
        raise ValueError("--anchor-kl needs the dataset's source_kind (the net seat's decisions)")
    get = lambda key: batch[key].to(device, non_blocking=True)
    valid, heads = get("step_valid"), get("head")
    decision = valid & get("is_decision")
    source, weight = get("source_kind"), get("loss_weight")
    unweighted = decision & (weight <= 0)
    seat = (source == NET_SEAT[0]) | (source == NET_SEAT[1])
    sums = torch.zeros(len(KIND_NAMES), device=device)
    counts = torch.zeros(len(KIND_NAMES), device=device)
    skipped = torch.zeros(3, device=device)
    for t, plan in enumerate(plans):
        for kind in range(4):
            if not plan.heads[kind]:
                continue
            candidates = unweighted[:, t] & (heads[:, t] == kind)
            selected = candidates & seat[:, t]
            if kind == 0:
                student, reference = prepared[t][1].float(), ref[t][1].float()
                mask = get("cand_mask")[:, t, :student.shape[1]]
                genuine = mask.sum(-1) > 1
                log_s, log_r = log_policies(student, reference, mask)
                values = categorical_kl(log_s, log_r, mask)
                rows, row_weight = selected & genuine, torch.ones_like(values)
                seen = candidates & genuine
            elif kind in (1, 2):
                prefix = "cand" if kind == 1 else "pair"
                student, reference = prepared[t][kind].float(), ref[t][kind].float()
                width = student.shape[1]
                mask = get(prefix + "_mask")[:, t, :width]
                free = (get(prefix + "_free_mask")[:, t, :width] > 0) & mask
                eligible = selected[:, None] & free
                values = torch.where(eligible, _bernoulli_kl(torch.where(eligible, student, 0.),
                                                             torch.where(eligible, reference, 0.)), 0.)
                rows, row_weight = eligible, eligible.float()
                seen = candidates & free.any(-1)
            else:
                values = (prepared[t][3].float() - ref[t][3].float()).square()
                rows, row_weight = selected, torch.ones_like(values)
                seen = candidates
            if kind in (1, 2):
                sums[kind] = sums[kind] + (values * row_weight).sum()
                counts[kind] = counts[kind] + row_weight.sum()
            else:
                sums[kind] = sums[kind] + (torch.where(rows, values, 0.)).sum()
                counts[kind] = counts[kind] + rows.sum()
            if kind != 3:
                outside = seen & ~seat[:, t]
                for slot, code in enumerate((1, 2, 4)):
                    skipped[slot] = skipped[slot] + (outside & (source[:, t] == code)).sum()
    return sums, counts, torch.cat((sums.detach(), counts.detach(), skipped))


def anchor_value(sums, counts):
    """The anchor's KL value: the sum over the four kinds of each kind's mean."""
    return (sums / counts.clamp(min=1.)).sum()


def means(stats):
    """Readable per-kind means and counts of an accumulated stats vector (CPU or device)."""
    stats = stats.detach().cpu().double()
    sums, counts = stats[:4], stats[4:8]
    per_kind = {name: (float(s / c) if float(c) else 0.) for name, s, c in zip(KIND_NAMES, sums, counts)}
    return dict(kl=sum(per_kind.values()), **{f"kl_{k}": v for k, v in per_kind.items()},
                rows={n: int(c) for n, c in zip(KIND_NAMES, counts)},
                skipped_genuine_by_source=dict(zip(("house", "forced", "external"), (int(x) for x in stats[8:11]))))


class AnchorReference:
    """The frozen --init policy and its memory streams; `weight` scales the KL in the loss."""

    def __init__(self, copied, student, weight, M, bf16):
        # Its own rule table and boards: it runs whole lane batches or long-menu parts by itself.
        self.reference = Reference(copied, student, own_rules=True, own_boards=True)
        self.weight, self.M, self.bf16 = weight, M, bf16
        self.hidden = None
        self.stats = None
        self.step_stats = None

    @property
    def net(self):
        return self.reference.net

    def stream(self):
        """The same frozen net with a memory stream of its own (validation must not move training's)."""
        other = copy.copy(self)
        other.hidden, other.stats, other.step_stats = None, None, None
        return other

    def _entering(self, host, device):
        b = host["step_valid"].shape[0]
        d = self.net.cfg.d_model
        if self.hidden is None or self.hidden.shape[0] != b:
            return torch.zeros(b, self.M.RECURRENT_SLOTS, d, dtype=torch.float32, device=device)
        new = host["is_new_traj"].to(device, non_blocking=True)
        return torch.where(new.view(b, 1, 1), torch.zeros_like(self.hidden), self.hidden)

    @torch.no_grad()
    def frames(self, host, parts, *, device, bf16, depth_schedule, step_num, board_chunk, decision_chunk,
               prune_heads, rules=True):
        """r1's per-frame outputs over the whole batch `host`, lanes in their places: in one pass, or
        (`parts`, a `long_menus.Parts`) part by part as the student's step goes. Advances r1's memory."""
        options = dict(device=device, bf16=bf16, depth_schedule=depth_schedule, step_num=step_num,
                       board_chunk=board_chunk, decision_chunk=decision_chunk, prune_heads=prune_heads)
        hidden = self._entering(host, device)
        net = self.net
        if parts is None:
            frames, final = long_menus.run_part(net, self.M, host, hidden, rules=rules, **options)
        else:
            order = parts.together + [lane for lanes in parts.apart for lane in lanes]
            outputs, memory = [], []
            for lanes in ([parts.together] if parts.together else []) + list(parts.apart):
                frames, h = long_menus._frames(net, self.M, host, lanes, hidden, None, **options)
                outputs.append(frames)
                memory.append(h)
            frames = long_menus.merge_frames(outputs, order, device)
            final = long_menus._put_back(memory, order, device)
        self.hidden = final
        if rules:
            net.clear_structure()
        return [tuple(t.detach() for t in frame) for frame in frames]

    def loss(self, prepared, ref, batch, plans):
        """`weight * anchor KL` of the step; its stats are kept for the log (`self.step_stats`)."""
        sums, counts, stats = anchor_terms(prepared, ref, batch, plans)
        self.step_stats = stats
        self.stats = stats if self.stats is None else self.stats + stats
        return self.weight * anchor_value(sums, counts)

    def take_stats(self):
        """The stats accumulated since the last call (None if none)."""
        stats, self.stats = self.stats, None
        return stats
