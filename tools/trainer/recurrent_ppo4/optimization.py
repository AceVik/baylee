"""Full-model PPO transactions checked against all admitted behavior decisions."""
import copy
import math
import torch
from checkpoint4 import rng_state, restore_rng
from policy_training4.drift import Drift, SourceReadouts
from .forward import segment_outputs
from .collection import stream_collection_batches, stream_collection_probabilities


def behavior_divergence(current, behavior, weight=None):
    """The sampled divergence summed over the decisions, each times its `weight` where one is given."""
    delta = current.double() - behavior.double()
    estimate = delta.exp() - 1 - delta
    if not bool(torch.isfinite(estimate).all()):
        raise FloatingPointError("Nonfinite behavior divergence")
    return estimate.sum() if weight is None else (estimate * weight.double()).sum()


@torch.no_grad()
def source_readouts(net, dataset, prefixes, device, batch_size, journal=None):
    """The frozen source's readouts of the decisions outside the probability contract, from one
    pass over the collection before any update (and before a resume restores one).

    `journal` (`passcache.Journal`) keeps the pass on disk as `prepare_policy_targets` does: a
    complete one is loaded instead, a partial one resumed at its last written batch."""
    from . import preempt
    source = SourceReadouts()
    resume, carry = None, {}
    if journal is not None:
        from .passcache import read_chunk, readout_rows, write_json
        done = journal.done
        records = done['chunks'] if done else journal.chunks()
        for record in records:
            rows = read_chunk(journal.directory, record)
            loaded = readout_rows(rows)
            source.rows.update(loaded)
            source.order.extend(loaded)
            if 'carry_hidden' in rows:
                resume = (record['end'], torch.from_numpy(rows['carry_hidden']))
        journal.loaded = bool(records)
        if done:
            print(f'[source-readouts] loaded from {journal.directory}: {len(source.rows)} decisions', flush=True)
            return source
        if resume is not None:
            print(f'[source-readouts] resumed from {journal.directory} at batch {resume[0]}', flush=True)
    state = dict(first=0 if resume is None else resume[0], keys=[], boundary=None)

    def flush():
        boundary = state['boundary']
        if journal is None or boundary is None or boundary[0] <= state['first']:
            return
        from .passcache import readout_arrays
        with preempt.critical():
            end, hidden, keys = boundary
            arrays = readout_arrays(source.rows, keys)
            arrays['carry_hidden'] = hidden
            journal.write(state['first'], end, arrays, dict(decisions=len(keys)))
            state['first'] = end
            state['keys'] = state['keys'][len(keys):]

    try:
        for indices, batch, outputs in stream_collection_batches(net, dataset, prefixes, device, batch_size,
                                                                 resume=resume, carry=carry):
            before = len(source.order)
            for t, output in enumerate(outputs):
                source.observe(indices, batch, t, output)
            if journal is not None:
                state['keys'].extend(source.order[before:])
                state['boundary'] = (carry['next'], carry['hidden'].detach().cpu().numpy().copy(), list(state['keys']))
                if journal.due():
                    flush()
        if journal is not None:
            flush()
            write_json(journal.directory / 'done.json', dict(chunks=journal.chunks(), decisions=len(source.rows),
                                                             batches=carry.get('batches')))
        return source
    except preempt.Preempted:
        flush()
        raise
    finally:
        net.clear_structure()


@torch.no_grad()
def collection_divergence(net, dataset, prefixes, device, batch_size, drift=None):
    """The mean behavior divergence of the certified decisions. `drift` (a fresh `Drift`)
    collects, from the same pass, that of the decisions outside the contract."""
    total, count = 0.0, 0
    try:
        for current, behavior in stream_collection_probabilities(
                net, dataset, prefixes, device, batch_size,
                observe=None if drift is None else drift.observe):
            total += float(behavior_divergence(current, behavior))
            count += current.numel()
        if not count:
            raise ValueError("No admitted policy decisions")
        return total / count
    finally:
        net.clear_structure()


def ppo_loss(output, clip_eps=.2, beta_kl=.02):
    lp, old, advantage = (output[name] for name in ("logprob", "behavior", "advantage"))
    if not lp.numel():
        # Passive-only segments still train the critic and recurrence.
        policy = output["value"].sum() * 0
    else:
        ratio = (lp - old).exp()
        policy = -torch.minimum(ratio * advantage, ratio.clamp(1-clip_eps, 1+clip_eps) * advantage).mean()
    value = (output["value"] - output["returns"]).square().mean()
    regularizer = behavior_divergence(lp, old) / max(lp.numel(), 1)
    return policy + .5 * value + beta_kl * regularizer


def transactional_update(net, optimizer, dataset, indices, prefixes, device,
                         target_kl=.02, clip_eps=.2, audit_batch_size=4, beta_kl=.02, extra_loss=None,
                         source=None, drift_limit=None):
    """One update, kept only if the whole collection stays within `target_kl` of behavior. With
    the frozen source's readouts (`source_readouts`) the decisions outside the probability contract
    are measured too, and held, head by head, to `drift_limit` where there is one; they enter no loss."""
    before = {key: value.detach().cpu().clone() for key, value in net.state_dict().items()}
    optimizer_before = copy.deepcopy(optimizer.state_dict())
    random_before = rng_state()
    record = dict(accepted=False, reason="unknown", loss=None, collection_behavior_kl=None)
    try:
        optimizer.zero_grad(set_to_none=True)
        output = segment_outputs(net, dataset, indices, prefixes, device)
        record.update(decisions=output["logprob"].numel(),frames=output["value"].numel())
        loss = ppo_loss(output, clip_eps, beta_kl)
        if extra_loss is not None:
            loss = loss + extra_loss()
        if not bool(torch.isfinite(loss)):
            raise FloatingPointError("Nonfinite PPO loss")
        loss.backward()
        norm = torch.nn.utils.clip_grad_norm_(net.parameters(), 1, error_if_nonfinite=True)
        optimizer.step()
        net.clear_structure()
        drift = None if source is None else Drift(source)
        divergence = collection_divergence(net, dataset, prefixes, device, audit_batch_size, drift)
        record.update(loss=float(loss.detach()), grad_norm=float(norm),
                      collection_behavior_kl=divergence)
        drifted = []
        if drift is not None:
            drifted = drift.refused(drift_limit)
            record.update(uncertified_drift=drift.report())
        if not math.isfinite(divergence) or divergence > target_kl:
            record["reason"] = "collection_behavior_kl_rejected"
        elif drifted:
            record["reason"] = "uncertified_drift_rejected: " + ", ".join(drifted)
        else:
            record.update(accepted=True, reason="accepted")
    except FloatingPointError as error:
        record["reason"] = str(error)
    except BaseException:
        net.load_state_dict(before, strict=True)
        optimizer.load_state_dict(optimizer_before)
        restore_rng(random_before)
        net.clear_structure()
        raise
    if not record["accepted"]:
        net.load_state_dict(before, strict=True)
        optimizer.load_state_dict(optimizer_before)
        restore_rng(random_before)
        net.clear_structure()
    return record
