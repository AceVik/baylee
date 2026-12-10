"""A step reads its long-menu lanes apart (`--long-menu-candidates`).

A lane batch pads every frame to the longest menu of any lane in it. A name-a-card frame
offers more than 16,000 candidates, so one such lane in a batch of four took the candidate
inputs and activations of four such lanes (over 11 GB on a 12 GB card, B15). The step sends
the lanes with a menu over the limit through the net in narrow lane batches of their own,
and the others in one batch.

Exactness. Every loss of the step is still computed once, over the whole batch, from the
outputs of all lanes put back in their places: a part's outputs are padded to the batch's
width with the net's own masked value (-1e9) and the parts are concatenated in lane order.
So every denominator (weights per head and frame, valid frames, distillation or auxiliary
terms) is the full step's, the anchor penalty is added by the caller once, and the gradient
equals the unsplit step's up to rounding (the matrix products run over fewer rows). A step
without a lane over the limit never reaches this module and is unchanged bit for bit.

Memory. Each part prepares the rule table of its own cards (the table of a long menu, which names
every card, would otherwise sit in everyone's graph). The lanes without a long menu keep their graph in the loss. A part of long-menu lanes
first runs without a graph, only for its outputs, which enter the loss as leaves; once the loss's
backward has freed the first graph and given the leaves their gradients, the part runs again with
its graph and the leaves' gradients go through it (`after_backward`, called by
`optimizer_step.update_parameters`). So a step's peak is the larger of its parts', not their sum,
for one extra forward of the long lanes.

A frozen reference of `--anchor-kl` (`training4.anchor`) goes through the same parts, without a graph, and its
outputs are put back in the lanes' places; the anchor's loss is then one more term of the whole batch's loss.

Not split (the caller falls back to the whole batch): a distillation reference, window
training, a passive-gradient window, the thinking loss and reference execution; they keep
state or per-batch inputs that follow the whole batch.
"""
from typing import NamedTuple

import torch
import torch.nn.functional as F

import dataset4 as D4
from .device_loss import compute_device_loss, compute_unroll_device_loss
from .execution import encode_boards, plan_batch, pilot_kwargs, transfer_batch
from .deferred import deferred_readouts

#: A lane whose longest menu has more candidates than this goes through the net apart. Menus on
#: the collections of December 2026 are either at most 377 candidates or name any card (over
#: 16,000); 512 sits well inside the gap and is the limit critic5 uses (`MENU_LIMIT`).
MENU_LIMIT = 512
#: Lanes of one part of long-menu lanes. One lane of 27,367 candidates (the largest menu of the
#: search-distillation data) takes some 5 GB of graph on a 12 GB card (B15), two would not fit.
#: critic5 uses two for its menus of 16,000.
LONG_MENU_LANES = 1
MASKED = -1e9


def blockers(*, distillation, windows, passive_window, think_loss, reference_execution, dropout=False,
             frozen_weights=False):
    """Why this run cannot split a step (empty: it can). A long part runs twice, which needs the same
    forward both times (no dropout); with frozen weights a step's loss may reach no trainable weight
    and then makes no update, which the leaves of a split step would hide."""
    return [name for name, present in (("distillation reference", distillation), ("window training", windows),
                                        ("passive gradient window", passive_window), ("thinking loss", think_loss),
                                        ("reference execution", reference_execution), ("dropout", dropout),
                                        ("frozen weights", frozen_weights)) if present]


class Expanded:
    """A loader whose batches (collated with a menu limit) come back as the batch every lane's width gives.

    Validation batches are small and its evaluators read whole-width inputs; the narrow collation only spares
    the workers' hand-over. The result is the unlimited collation's batch, entry for entry
    (`D4.expand_menus`); `len` and `dataset` are the loader's."""

    def __init__(self, loader):
        self.loader = loader

    def __len__(self):
        return len(self.loader)

    @property
    def dataset(self):
        return self.loader.dataset

    def __iter__(self):
        for batch in self.loader:
            yield D4.expand_menus(batch)


def menu_sizes(host):
    """The largest menu of each lane's segment, `[B]`."""
    return host["cand_mask"].sum(-1).amax(dim=1)


class Parts(NamedTuple):
    """How a step's lanes go through the net: `together` (the lanes without a long menu, in one graph
    with the loss) and `apart` (parts of long-menu lanes, each its own graph)."""
    together: list
    apart: list


def lane_parts(host, limit=MENU_LIMIT, lanes=LONG_MENU_LANES):
    """The step's `Parts`, or None for the whole batch: nothing over `limit`, a limit of 0 (off), or a
    batch of nothing but long lanes that fit one part."""
    if limit <= 0:
        return None
    sizes = menu_sizes(host)
    long = (sizes > limit).nonzero().flatten().tolist()
    if not long or len(long) == len(sizes) and len(long) <= lanes:
        return None
    return Parts((sizes <= limit).nonzero().flatten().tolist(),
                 [long[start:start + lanes] for start in range(0, len(long), lanes)])


def take_lanes(host, lanes):
    """The batch of these lanes alone, its padding trimmed to them (a long lane's menu inputs come from
    the batch's `long_*` entries, `D4.expand_menus`)."""
    return D4.trim_padding(D4.expand_menus(host, lanes))


def _put_back(pieces, order, device):
    """Rows of the parts' tensors concatenated, in the lanes' own order."""
    stacked = torch.cat(pieces, dim=0)
    inverse = torch.empty(len(order), dtype=torch.long)
    inverse[torch.as_tensor(order, dtype=torch.long)] = torch.arange(len(order))
    return stacked.index_select(0, inverse.to(device))


def _widened(tensor, width):
    return tensor if tensor.shape[1] == width else F.pad(tensor, (0, width - tensor.shape[1]), value=MASKED)


def merge_frames(parts, order, device):
    """Per frame `(memory, candidate logits, pair logits, scalar, value)` of all lanes from the
    parts' lists of them; menus are padded to the widest part's, as the net pads masked ones."""
    merged = []
    for frames in zip(*parts):
        cand = max(frame[1].shape[1] for frame in frames)
        pair = max(frame[2].shape[1] for frame in frames)
        merged.append((_put_back([frame[0] for frame in frames], order, device),
                       _put_back([_widened(frame[1], cand) for frame in frames], order, device),
                       _put_back([_widened(frame[2], pair) for frame in frames], order, device),
                       _put_back([frame[3] for frame in frames], order, device),
                       _put_back([frame[4] for frame in frames], order, device)))
    return merged


def _frames(net, M, host, part_lanes, hidden, plans, *, device, bf16, depth_schedule, step_num, board_chunk,
            decision_chunk, prune_heads):
    """One part's per-frame `(memory, candidate logits, pair logits, scalar, value)` and its final
    memory: the net over the part's lanes alone, as `driver.main` runs it over a whole batch."""
    part = take_lanes(host, part_lanes)
    rows = torch.as_tensor(part_lanes, dtype=torch.long, device=device)
    return run_part(net, M, part, hidden.index_select(0, rows), device=device, bf16=bf16,
                    depth_schedule=depth_schedule, step_num=step_num, board_chunk=board_chunk,
                    decision_chunk=decision_chunk, prune_heads=prune_heads)


def run_part(net, M, part, h, *, device, bf16, depth_schedule, step_num, board_chunk, decision_chunk,
             prune_heads, rules=True):
    """The net over `part` (a batch of its own, `h` the memory entering it); `rules` False leaves the
    net's rule table as the caller prepared it (validation reads the whole table)."""
    # The rule table of the part's own cards: a long menu names every card, and its table (with its
    # graph) would ride along in every other part's memory.
    if rules:
        net.clear_structure()
        with torch.autocast(device_type=device.type, dtype=torch.bfloat16, enabled=bf16):
            net.prepare_structure((part["entity_rules"], part["cand_rules"]))
    part_plans = plan_batch(part, step_num, schedule=depth_schedule)
    batch = transfer_batch(part, device)
    with torch.autocast(device_type=device.type, dtype=torch.bfloat16, enabled=bf16):
        boards = encode_boards(net, batch, board_chunk, device)
    if decision_chunk > 1:
        return deferred_readouts(net, batch, boards, h, part_plans, decision_chunk, device, bf16)
    frames = []
    for t in range(part["step_valid"].shape[1]):
        k = batch["is_decision"][:, t].to(device).long() * depth_schedule.depth(step_num, t)
        with torch.autocast(device_type=device.type, dtype=torch.bfloat16, enabled=bf16):
            output = net(*[batch[name][:, t].to(device) for name in M.INPUT_NAMES[:-2]], h, k,
                         execution_hint=part_plans[t].hint, encoded_board=None if boards is None else boards[t],
                         policy_heads=part_plans[t].heads if prune_heads else None,
                         **pilot_kwargs(net, batch, t, device))
        h_next = output[0]
        valid = batch["step_valid"][:, t].to(device)
        h = torch.where(valid.view(-1, 1, 1), h_next.float(), h)
        frames.append(output)
    return frames, h


def split_step(net, M, host, plans, hidden, parts, *, device, bf16, depth_schedule, step_num,
               loss_config, auxiliary_readout, board_chunk, decision_chunk, prune_heads, anchor=None):
    """The step's loss with the lanes of `parts` (`Parts`) through the net apart.

    `host` is the whole batch on the host, `plans` its execution plans, `hidden` the memory
    entering it (`[B, slots, d]`, on `device`). Each part prepares the rule table of its own
    cards; the table of the lanes without a long menu stays until the first backward has used it
    (checkpointed layers read it again there), and the caller clears it after the step.

    Each part of long-menu lanes first runs without a graph, only for its outputs; then the lanes
    without a long menu (`parts.together`) run with their graph in this loss. The long outputs
    enter the loss as leaves, so the loss is the whole batch's and its backward gives the leaves
    their gradients. Then
    `after_backward()` runs each long part again with its graph, one at a time, and backpropagates
    the leaves' gradients through it: the long part's graph never lives beside the others', and the
    parameters' gradients are the sums of all parts'.

    Returns `(loss, stats [5], final memory, after_backward)`; the stats are the step's summed
    per-frame statistics as the whole batch's loss functions give them."""
    batch_size, unroll = host["step_valid"].shape
    order = parts.together + [lane for lanes in parts.apart for lane in lanes]
    if sorted(order) != list(range(batch_size)):
        raise ValueError("The parts of a step are not its lanes")
    options = dict(device=device, bf16=bf16, depth_schedule=depth_schedule, step_num=step_num, board_chunk=board_chunk,
                   decision_chunk=decision_chunk, prune_heads=prune_heads)
    # The frozen reference (`--anchor-kl`) goes through the same parts first, without a graph.
    anchored = None if anchor is None else anchor.frames(host, parts, **options)
    # The long parts first: their transient memory then adds to no graph.
    apart, outputs, memory = [], [], []
    for part_lanes in parts.apart:
        with torch.no_grad():
            frames, h = _frames(net, M, host, part_lanes, hidden, plans, **options)
        frames = [tuple(tensor.detach().requires_grad_() for tensor in frame) for frame in frames]
        apart.append((part_lanes, frames))
        outputs.append(frames)
        memory.append(h)
    if parts.together:
        frames, h = _frames(net, M, host, parts.together, hidden, plans, **options)
        outputs.insert(0, frames)
        memory.insert(0, h)
    prepared = merge_frames(outputs, order, device)
    final = _put_back(memory, order, device)
    stats = torch.zeros(5, device=device)
    if decision_chunk > 1 or loss_config.version == 5:
        with torch.autocast(device_type=device.type, dtype=torch.bfloat16, enabled=bf16):
            aux = auxiliary_readout(net, torch.stack([frame[0][:, 0] for frame in prepared], dim=1), loss_config)
        if decision_chunk == 1:
            prepared = [(m, c.float(), p.float(), s.float(), v.float()) for m, c, p, s, v in prepared]
        loss, st = compute_unroll_device_loss(prepared, aux.float(), host, plans, loss_config)
        stats[:3] += st[:3] / unroll
        stats[3:] += st[3:]
    else:
        loss = torch.zeros((), device=device)
        for t, (h_next, cand, pair, scalar, value) in enumerate(prepared):
            with torch.autocast(device_type=device.type, dtype=torch.bfloat16, enabled=bf16):
                aux = auxiliary_readout(net, h_next[:, 0], loss_config)
            loss_t, st = compute_device_loss(cand.float(), pair.float(), scalar.float(), value.float(), aux.float(),
                                             host, t, plans[t])
            loss = loss + loss_t / unroll
            stats[:3] += st[:3] / unroll
            stats[3:] += st[3:]
    if anchor is not None:
        loss = loss + anchor.loss(prepared, anchored, host, plans)

    def after_backward():
        for part_lanes, leaves in apart:
            outputs, gradients = [], []
            frames, _ = _frames(net, M, host, part_lanes, hidden, plans, **options)
            for frame, leaf in zip(frames, leaves):
                for tensor, held in zip(frame, leaf):
                    if tensor.requires_grad and held.grad is not None:
                        outputs.append(tensor)
                        gradients.append(held.grad)
            if outputs:
                torch.autograd.backward(outputs, gradients)

    return loss, stats, final, after_backward

