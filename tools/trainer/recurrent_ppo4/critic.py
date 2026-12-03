"""Critic pre-fit (`--critic-prefit-steps`): the advantages' value baseline, fitted to this
collection before `prepare_policy_targets` computes them.

Only `seat_value_head` learns. `PlayerNet4.forward_with_seat_logits` reads that MLP in
`seat_values` alone, which yields the value and nothing else: the memory `h_out` and the
candidate, pair and scalar outputs never pass through it. Everything it reads (`z_out`: trunk,
recurrent cell, thinking block, `h_norm`) feeds the policy as well and stays frozen. So no
policy output can move. The pre-fit still checks it: every other tensor bitwise, and every
policy output of a probe batch bitwise, or it refuses.

With the trunk frozen, one no-grad pass over the admitted histories records the head's inputs,
and the fit never runs the trunk again. It records every `stride`-th frame of a history, on the
CPU (about 25 kB a frame at d_model 640). The loss is PPO's value term, `.5·mean((V - outcome)²)`
over frames. Games whose id is 7 modulo 8 are held out of the fit and only measured.

A baseline fitted on the games whose advantages it then supplies has seen their outcomes and
pulls those advantages toward zero. So the head is fitted on an older collection (`fit_data`,
its net-played histories as in `value_head6 --seats net`), and the whole collection being
trained on is the on-policy hold-out it never saw. Fitting on that collection itself is an
explicit choice (`fit_data=None`); its own games 7 modulo 8 are then the hold-out. Either way
the report gives the relative gap between the fit loss and that hold-out's loss: Fable plan 3
asks for at most 2 %, else fewer steps.
"""
import numpy as np
import torch

import dataset4 as D
import model4 as M
from policy_training4.targets import actor_mask, advantage_spread, probability_contract
from .collection import stream_collection_batches
from .forward import advance, episode_prefixes

TRAINED = 'seat_value_head.'
KIND = 'seat_value_head_only_v1'
HOLD_OUT_EVERY = 8


def net_histories(dataset):
    """Keep the histories the net played (`value_head6.positions` `--seats net`): a decision it
    answered, and no house answer before the first of those."""
    from value_head6.positions import DECISION, HOUSE, NET
    flags = np.asarray(dataset.store.index['flags'])
    kept = []
    for history in dataset.trajectories:
        rows = np.concatenate([dataset.segments[segment] for segment in history])
        for row in rows[(flags[rows] & DECISION) != 0]:
            source = D.BST4_HDR.unpack_from(dataset.store.read_raw(int(row)))[9]
            if source in (NET, HOUSE):
                if source == NET:
                    kept.append(history)
                break
    dataset.trajectories = kept
    return len(kept)


def held_out(dataset, history):
    game = int(dataset.store.index[int(dataset.segments[history[0]][0])]['game'])
    return game % HOLD_OUT_EVERY == HOLD_OUT_EVERY - 1


def policy_probe(net, dataset, device, lanes):
    """Reads the policy outputs (memory, candidate, pair, scalar) of up to `lanes` segments with a
    decision from zero memory, on every call the same batch."""
    chosen = []
    for segment in (segment for history in dataset.trajectories for segment in history):
        if len(chosen) == lanes:
            break
        row = dataset[segment]
        if (row['is_decision'] & row['step_valid']).any():
            chosen.append(segment)
    batch = D.collate_trajectories([dataset[segment] for segment in chosen or [dataset.trajectories[0][0]]])

    @torch.no_grad()
    def read():
        net.eval()
        net.clear_structure()
        try:
            net.prepare_structure((batch['entity_rules'], batch['cand_rules']))
            h = torch.zeros(len(batch['step_valid']), M.RECURRENT_SLOTS, net.cfg.d_model, device=device)
            return [tuple(output[:4]) for output in advance(net, batch, h, device)[0]]
        finally:
            net.clear_structure()
    return read


@torch.no_grad()
def head_inputs(net, dataset, device, lanes, stride):
    """One pass: the value head's inputs at every `stride`-th frame of each history, with their
    outcome, hold-out flag and source value, and the source baseline's advantages."""
    prefixes, contract, d = episode_prefixes(dataset), probability_contract(dataset.meta), net.cfg.d_model
    held = {segment: held_out(dataset, history) for history in dataset.trajectories for segment in history}
    captured, rows = [], {name: [] for name in ('s', 'g', 'seat', 'target', 'held', 'value')}
    total = squares = count = 0
    handle = net.seat_value_head.register_forward_pre_hook(lambda _module, inputs: captured.append(inputs[0]))
    try:
        for indices, batch, outputs in stream_collection_batches(net, dataset, prefixes, device, lanes):
            if len(captured) != len(outputs):
                raise ValueError('The value head did not run once a frame')
            features = torch.stack(captured, 1).cpu()
            captured.clear()
            value = torch.stack([output[4] for output in outputs], 1).float().cpu()
            truth = batch['outcome'].float()
            start = torch.tensor([len(prefixes[i]) * dataset.unroll_len if i >= 0 else 0 for i in indices])
            keep = batch['step_valid'] & ((start[:, None] + torch.arange(len(outputs))) % stride == 0)
            rows['s'].append(features[..., :d][keep])
            rows['g'].append(features[:, :, 0, d:][keep])
            rows['seat'].append(batch['seat_feat'].float()[keep])
            rows['target'].append(truth[keep])
            rows['held'].append(torch.tensor([held.get(i, False) for i in indices])[:, None].expand_as(keep)[keep])
            rows['value'].append(value[keep])
            chosen = (truth - value)[actor_mask(batch, contract)].double()
            total, squares, count = total + float(chosen.sum()), squares + float(chosen.square().sum()), count + len(chosen)
    finally:
        handle.remove()
        net.clear_structure()
    mean, std = advantage_spread(total, squares, count) if count else (None, None)
    return ({name: torch.cat(parts) for name, parts in rows.items()},
            dict(decisions=count, advantage_mean_before_normalization_source=mean,
                 advantage_std_before_normalization={'source': std}))


def head_values(net, cache, rows, device):
    return net.seat_values(*(cache[name][rows].to(device) for name in ('s', 'g', 'seat')))[0]


@torch.no_grad()
def predict(net, cache, rows, device, batch):
    return torch.cat([head_values(net, cache, rows[start:start + batch], device).cpu()
                      for start in range(0, len(rows), batch)] or [torch.zeros(0)])


def value_loss(net, cache, rows, device, batch):
    return .5 * float((predict(net, cache, rows, device, batch) - cache['target'][rows]).square().mean()) if len(rows) else None


def fit(net, cache, rows, device, steps, lr, batch, seed):
    """`steps` AdamW steps on the value head alone, in shuffled passes over `rows`; a private
    generator, so a resume fits the same head and the trainer's RNG stays untouched."""
    parameters = [parameter for name, parameter in net.named_parameters() if name.startswith(TRAINED)]
    optimizer = torch.optim.AdamW(parameters, lr=lr, weight_decay=0)
    generator = torch.Generator().manual_seed(seed)
    order = rows[:0]
    for _ in range(steps):
        if not len(order):
            order = rows[torch.randperm(len(rows), generator=generator)]
        part, order = order[:batch], order[batch:]
        loss = .5 * (head_values(net, cache, part, device) - cache['target'][part].to(device)).square().mean()
        if not bool(torch.isfinite(loss)):
            raise FloatingPointError('Nonfinite critic pre-fit loss')
        optimizer.zero_grad(set_to_none=True)
        loss.backward()
        optimizer.step()
    for parameter in parameters:
        parameter.grad = None


def recorded(net, dataset, device, lanes, stride, batch):
    """`head_inputs`, checked: the recorded inputs reproduce every deployed value."""
    cache, report = head_inputs(net, dataset, device, lanes, stride)
    # The tolerance of `value_head6.driver.check_duel_readout`, which checks the same readout.
    if bool(((predict(net, cache, torch.arange(len(cache['target'])), device, batch) - cache['value']).abs()
             > 1e-5 + 1e-4 * cache['value'].abs()).any()):
        raise ValueError('Recorded value head inputs do not reproduce the deployed value')
    return cache, report


def relative_gap(losses, unseen):
    """How far the unseen frames' loss lies from the fit loss, relative to the fit loss."""
    fitted, other = losses['fit'], losses[unseen]
    return None if not fitted or other is None else (other - fitted) / fitted


def critic_prefit(net, dataset, device, lanes, steps, lr, batch, stride, seed, fit_data=None):
    """Fits `net`'s value head on `fit_data`, an older collection, or with None on the games of the
    admitted histories outside the hold-out; refuses if any policy output moved."""
    frozen = {key: value.detach().clone() for key, value in net.state_dict().items() if not key.startswith(TRAINED)}
    probe = policy_probe(net, dataset, device, lanes)
    expected = probe()
    cache, report = recorded(net, dataset, device, lanes, stride, batch)
    source = dataset if fit_data is None else fit_data
    fitted = cache if fit_data is None else recorded(net, fit_data, device, lanes, stride, batch)[0]
    fitting, holding = (~fitted['held']).nonzero().squeeze(1), fitted['held'].nonzero().squeeze(1)
    if not len(fitting):
        raise ValueError('Critic pre-fit has no frame outside the hold-out')
    measured = dict(fit=(fitted, fitting), hold_out=(fitted, holding))
    if fit_data is not None:
        measured['collection'] = (cache, torch.arange(len(cache['target'])))
    unseen = 'hold_out' if fit_data is None else 'collection'

    def losses():
        return {name: value_loss(net, frames, rows, device, batch) for name, (frames, rows) in measured.items()}

    before = losses()
    fit(net, fitted, fitting, device, steps, lr, batch, seed)
    after = losses()
    moved = sorted(key for key, value in net.state_dict().items()
                   if not key.startswith(TRAINED) and not torch.equal(value, frozen[key]))
    current = probe()
    if moved or any(not torch.equal(a, b) for old, new in zip(expected, current) for a, b in zip(old, new)):
        raise ValueError(f'Critic pre-fit moved the policy: {moved[:4] or "probe outputs differ"}')
    histories = [held_out(source, history) for history in source.trajectories]
    gap = dict(before=relative_gap(before, unseen), after=relative_gap(after, unseen))
    return dict(report, kind=KIND, trained=TRAINED + '*', steps=steps, lr=lr, batch=batch, frame_stride=stride,
                data='same_collection' if fit_data is None else 'older_collection',
                fit_data_fingerprint=None if fit_data is None else fit_data.fingerprint,
                hold_out=f'game % {HOLD_OUT_EVERY} == {HOLD_OUT_EVERY - 1}',
                fit_histories=histories.count(False), hold_out_histories=histories.count(True),
                fit_frames=len(fitting), hold_out_frames=len(holding),
                collection_frames=len(cache['target']), probe_frames=len(expected),
                value_loss_before=before, value_loss_after=after,
                fit_gap_against=unseen, fit_gap_relative=gap,
                fit_gap_within_2_percent=gap['after'] is not None and abs(gap['after']) <= .02)
