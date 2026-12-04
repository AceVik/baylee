"""Current-policy episode reconstruction and differentiable TBPTT unrolls."""
from contextlib import nullcontext
import torch
import dataset4 as D
import model4 as M
from policy_math4 import action_logprob_and_kl
from training4.execution import encode_boards
from .execution import recorded_depths, recorded_step_hints

#: A frame's net inputs from its batch, before `h_in` and `thinking_steps`.
FRAME_INPUTS = M.INPUT_NAMES[:-2]
#: Above this many input bytes an unroll copies its frames one by one, as before, instead of
#: holding the whole unroll on the device beside the frames autograd keeps.
WHOLE_UNROLL_BYTES = 1 << 30
#: Copy host tensors to CUDA from page-locked memory (`to_device`); `bench_unroll_inputs4` times both.
PIN_HOST = True


def episode_prefixes(dataset):
    prefixes = {}
    for trajectory in dataset.trajectories:
        prefix = []
        for segment in trajectory:
            if segment in prefixes:
                raise ValueError("Segment belongs to multiple recurrent histories")
            prefixes[segment] = tuple(prefix)
            prefix.append(segment)
    return prefixes


def to_device(tensor, device):
    """`tensor.to(device)` in one copy. A host tensor bound for CUDA is copied from page-locked
    memory without blocking the host: unless it is pinned and contiguous already, it is gathered
    into a contiguous pinned buffer first (CUDA would stage a strided one through pageable memory).
    The host allocator keeps that buffer until the copy has read it."""
    if not PIN_HOST or torch.device(device).type != "cuda" or tensor.device.type != "cpu":
        return tensor.to(device)
    if not (tensor.is_pinned() and tensor.is_contiguous()):
        tensor = torch.empty(tensor.shape, dtype=tensor.dtype, pin_memory=True).copy_(tensor)
    return tensor.to(device, non_blocking=True)


def step_inputs(batch, t, device):
    """Frame t's net inputs and thinking depth K, copied on their own."""
    values = [batch[name][:, t].to(device) for name in FRAME_INPUTS]
    return values, recorded_depths(batch["is_decision"][:, t].to(device),
                                   batch["thinking_steps"][:, t].to(device))


class UnrollInputs:
    """The net inputs of every frame of one unroll, each batch tensor copied to the device once.

    `step(t)` gives what `step_inputs(batch, t, device)` and the frame's `step_valid` gave. A frame
    of a copied tensor is made contiguous on the device, as `.to` laid out the host frame of a
    row-major batch, so the net sees the same values and strides; a tensor already on the device
    gives its view, as `.to` did. K is checked once for the whole batch, on the host, not with a
    device sync per frame. Over `WHOLE_UNROLL_BYTES` the frames are copied one by one instead.
    """

    def __init__(self, batch, device):
        k = recorded_depths(batch["is_decision"], batch["thinking_steps"])
        host = [batch[name] for name in FRAME_INPUTS] + [k, batch["step_valid"]]
        whole = sum(tensor.numel() * tensor.element_size() for tensor in host) <= WHOLE_UNROLL_BYTES
        self.device = device
        self.tensors = [(tensor, to_device(tensor, device) if whole else tensor) for tensor in host]

    def step(self, t):
        """Frame t's net inputs, its K and its `step_valid`."""
        *values, k, valid = [moved[:, t].contiguous() if moved is not host else host[:, t].to(self.device)
                             for host, moved in self.tensors]
        return values, k.contiguous(), valid


def advance(net, batch, h, device, *, board_chunk=0, phase=None, cpu_execution_hints=False):
    scope = phase or (lambda _name: nullcontext())
    metadata = None
    if cpu_execution_hints:
        if board_chunk:
            raise ValueError('CPU execution-hint probe retains per-frame board arithmetic')
        with scope('cpu_execution_metadata'):
            metadata = recorded_step_hints(batch)
    with scope("board_encoding"):
        boards = encode_boards(net, batch, board_chunk, device)
    outputs = []
    with scope("advance"):
        frames = UnrollInputs(batch, device)
        for t in range(batch["step_valid"].shape[1]):
            inputs, k, valid = frames.step(t)
            if metadata is not None:
                out = net(*inputs, h, k, execution_hint=metadata[t][1])
            elif boards is None:
                out = net(*inputs, h, k)
            else:
                out = net(*inputs, h, k, encoded_board=boards[t])
            h = torch.where(valid[:, None, None], out[0].float(), h)
            outputs.append(out)
    return outputs, h


@torch.no_grad()
def reconstruct_hidden(net, dataset, indices, prefixes, device):
    """Exact prefix burn-in under current weights, detached only at U boundary.

    No stored behavior H or spatial features enter the learner's recurrence.
    Reconstructing from the episode start avoids a stale-memory approximation.
    """
    hidden = []
    net.clear_structure()
    for segment in indices:
        if segment not in prefixes:
            raise ValueError("Segment is outside admitted learner histories")
        h = torch.zeros(1, M.RECURRENT_SLOTS, net.cfg.d_model, device=device)
        for previous in prefixes[segment]:
            host = D.collate_trajectories([dataset[previous]])
            net.clear_structure()
            net.prepare_structure((host["entity_rules"], host["cand_rules"]))
            _, h = advance(net, host, h, device)
        hidden.append(h)
    net.clear_structure()
    return torch.cat(hidden, 0).detach()


def segment_outputs(net, dataset, indices, prefixes, device, gradients=True):
    net.eval()
    with nullcontext() if gradients else torch.no_grad():
        h = reconstruct_hidden(net, dataset, indices, prefixes, device)
        batch = D.collate_trajectories([dataset[index] for index in indices])
        # Structure representations also need current-weight gradients; the
        # no-grad burn-in cache must never leak into the differentiable unroll.
        net.clear_structure()
        net.prepare_structure((batch["entity_rules"], batch["cand_rules"]))
        outputs, final_h = advance(net, batch, h, device)
        current, recorded, advantage = [], [], []
        values, returns = [], []
        for t, out in enumerate(outputs):
            mask = batch["actor_mask"][:, t].to(device).bool()
            lp, _ = action_logprob_and_kl(*out[1:4], *[x.detach() for x in out[1:4]], batch, t)
            current.append(lp[mask])
            recorded.append(batch["behavior_lp"][:, t].to(device)[mask])
            advantage.append(batch["advantages"][:, t].to(device)[mask])
            valid = batch["step_valid"][:, t].to(device).bool()
            values.append(out[4][valid])
            returns.append(batch["returns"][:, t].to(device)[valid])
        return dict(logprob=torch.cat(current), behavior=torch.cat(recorded),
                    advantage=torch.cat(advantage), value=torch.cat(values),
                    returns=torch.cat(returns), final_h=final_h, outputs=outputs,
                    batch=batch)
