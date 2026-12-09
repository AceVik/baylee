"""A step reads its long-menu lanes apart (`--long-menu-candidates`).

A lane batch pads every frame to the longest menu of any lane in it. A name-a-card frame
offers more than 16,000 candidates, so one such lane in a batch of four took the candidate
inputs and activations of four such lanes (over 11 GB on a 12 GB card, B15). The step sends
the lanes with a menu over the limit through the net in narrow lane batches of their own,
and the others in one batch, all in one graph.

Exactness. Every loss of the step is still computed once, over the whole batch, from the
outputs of all lanes put back in their places: a part's outputs are padded to the batch's
width with the net's own masked value (-1e9) and the parts are concatenated in lane order.
So every denominator (weights per head and frame, valid frames, distillation or auxiliary
terms) is the full step's, the anchor penalty is added by the caller once, and the gradient
equals the unsplit step's up to rounding (the matrix products run over fewer rows). A step
without a lane over the limit never reaches this module and is unchanged bit for bit.

Memory. Rule embeddings are prepared once for the whole batch (as ever) so the parts, and
the recomputation of checkpointed layers in backward, read the same table. The parts' graphs
live together until backward, but the long part has at most `lanes` lanes.

Not split (the caller falls back to the whole batch): a distillation reference, window
training, a passive-gradient window, the thinking loss and reference execution; they keep
state or per-batch inputs that follow the whole batch.
"""
import torch
import torch.nn.functional as F

import dataset4 as D4
from .device_loss import compute_device_loss, compute_unroll_device_loss
from .execution import encode_boards, plan_batch, transfer_batch
from .deferred import deferred_readouts

#: A lane whose longest menu has more candidates than this goes through the net apart. Menus on
#: the collections of December 2026 are either at most 377 candidates or name any card (over
#: 16,000); 512 sits well inside the gap and is the limit critic5 uses (`MENU_LIMIT`).
MENU_LIMIT = 512
#: Lanes of one part of long-menu lanes. Two lanes of 16,000 candidates took 3.8 GB on top of the
#: weights and the other part in the 12 GB check of B15; critic5 uses two as well.
LONG_MENU_LANES = 2
MASKED = -1e9


def blockers(*, distillation, windows, passive_window, think_loss, reference_execution):
    """Why this run cannot split a step (empty: it can)."""
    return [name for name, present in (("distillation reference", distillation), ("window training", windows),
                                        ("passive gradient window", passive_window), ("thinking loss", think_loss),
                                        ("reference execution", reference_execution)) if present]


def menu_sizes(host):
    """The largest menu of each lane's segment, `[B]`."""
    return host["cand_mask"].sum(-1).amax(dim=1)


def lane_parts(host, limit=MENU_LIMIT, lanes=LONG_MENU_LANES):
    """The lane index lists a step goes through the net in, or None for the whole batch: one part
    of the lanes without a long menu and parts of at most `lanes` lanes with one."""
    if limit <= 0:
        return None
    sizes = menu_sizes(host)
    long = (sizes > limit).nonzero().flatten().tolist()
    if not long or len(long) == len(sizes) and len(long) <= lanes:
        return None
    others = (sizes <= limit).nonzero().flatten().tolist()
    return ([others] if others else []) + [long[start:start + lanes] for start in range(0, len(long), lanes)]


def take_lanes(host, lanes):
    """The batch of these lanes alone, its padding trimmed to them."""
    rows = torch.as_tensor(lanes, dtype=torch.long)
    size = host["step_valid"].shape[0]
    taken = {}
    for key, value in host.items():
        if not torch.is_tensor(value) or value.ndim < 1 or value.shape[0] != size:
            raise ValueError(f"Batch entry {key!r} has no lane axis to split")
        taken[key] = value.index_select(0, rows)
    return D4.trim_padding(taken)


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


def split_step(net, M, host, plans, hidden, lanes_of_parts, *, device, bf16, depth_schedule, step_num,
               loss_config, auxiliary_readout, board_chunk, decision_chunk, prune_heads):
    """The step's loss and final memory with the lanes of `lanes_of_parts` through the net apart.

    `host` is the whole batch on the host, `plans` its execution plans, `hidden` the memory
    entering it (`[B, slots, d]`, on `device`). The rule table of the whole batch is prepared by
    the caller. Returns `(loss, stats [5], final memory)`; the stats are the step's summed
    per-frame statistics as the whole batch's loss functions give them."""
    batch_size, unroll = host["step_valid"].shape
    order = [lane for lanes in lanes_of_parts for lane in lanes]
    if sorted(order) != list(range(batch_size)):
        raise ValueError("The parts of a step are not its lanes")
    outputs, memory = [], []
    for lanes in lanes_of_parts:
        part = take_lanes(host, lanes)
        part_plans = plan_batch(part, step_num, schedule=depth_schedule)
        batch = transfer_batch(part, device)
        rows = torch.as_tensor(lanes, dtype=torch.long, device=device)
        h = hidden.index_select(0, rows)
        with torch.autocast(device_type=device.type, dtype=torch.bfloat16, enabled=bf16):
            boards = encode_boards(net, batch, board_chunk, device)
        if decision_chunk > 1:
            prepared, h = deferred_readouts(net, batch, boards, h, part_plans, decision_chunk, device, bf16)
            outputs.append(prepared)
        else:
            frames = []
            width = len(lanes)
            for t in range(unroll):
                depth = depth_schedule.depth(step_num, t)
                k = batch["is_decision"][:, t].to(device).long() * depth
                with torch.autocast(device_type=device.type, dtype=torch.bfloat16, enabled=bf16):
                    output = net(*[batch[name][:, t].to(device) for name in M.INPUT_NAMES[:-2]], h, k,
                                 execution_hint=part_plans[t].hint,
                                 encoded_board=None if boards is None else boards[t],
                                 policy_heads=part_plans[t].heads if prune_heads else None)
                h_next, cand, pair, scalar, value = output
                valid = batch["step_valid"][:, t].to(device)
                h = torch.where(valid.view(width, 1, 1), h_next.float(), h)
                frames.append((h_next, cand, pair, scalar, value))
            outputs.append(frames)
        memory.append(h)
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
        return loss, stats, final
    loss = torch.zeros((), device=device)
    for t, (h_next, cand, pair, scalar, value) in enumerate(prepared):
        with torch.autocast(device_type=device.type, dtype=torch.bfloat16, enabled=bf16):
            aux = auxiliary_readout(net, h_next[:, 0], loss_config)
        loss_t, st = compute_device_loss(cand.float(), pair.float(), scalar.float(), value.float(), aux.float(),
                                         host, t, plans[t])
        loss = loss + loss_t / unroll
        stats[:3] += st[:3] / unroll
        stats[3:] += st[3:]
    return loss, stats, final
