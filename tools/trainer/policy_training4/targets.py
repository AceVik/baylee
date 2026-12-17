"""Complete learner histories, frozen FP32 behavior audit and Monte Carlo targets."""
from __future__ import annotations
import tempfile
import mmap
import zlib
import orjson
from pathlib import Path
import numpy as np
import torch
import dataset4 as D
import model4 as M
from trajectory_store4 import BST4_HDR, BST4_MAGIC, bst4_payload_end
from train_rl4 import action_logprob_and_kl
from training4.execution import encode_boards

#: Single choices whose whole menu maps one to one onto actions, and nothing else.
CATEGORICAL_CONTRACT = 'injective_categorical_menu_v1'
#: The categorical contract, and attackers' subsets and blockers' assignments every draw
#: of which is its own legal answer: the product of the sampler's Bernoulli terms over the
#: draw's free entries is the answer's probability (`baylee_train_ops::admission`).
COMBAT_CONTRACT = 'injective_categorical_menu_exact_combat_v2'
#: The combat contract, and single choices whose one alias is a land's intrinsic mana beside its
#: own indexed activation: the recorded probability is the drawn menu index's, which the
#: converter binds to the recorded answer; two indices may share one effect. The trainer
#: replays it exactly as any categorical menu's, over the menu's entries.
MANA_CONTRACT = 'injective_categorical_menu_exact_combat_mana_v3'
#: The contracts that certify attackers' subsets and blockers' assignments.
COMBAT_CONTRACTS = (COMBAT_CONTRACT, MANA_CONTRACT)
ACTION_PROBABILITY_CONTRACTS = (CATEGORICAL_CONTRACT, COMBAT_CONTRACT, MANA_CONTRACT)
#: What research data, archived callers and every default here read.
ACTION_PROBABILITY_CONTRACT = CATEGORICAL_CONTRACT
#: `PendingKind4` of the combat questions whose draws the combat contract certifies.
COMBAT_PENDING_KINDS = {1: 5, 2: 6}   # head: DeclareAttackers, DeclareBlockers


def probability_contract(meta):
    """The action probability contract a PPO dataset was converted under; refuses any other."""
    contract = meta.get('action_probability_contract')
    if contract not in ACTION_PROBABILITY_CONTRACTS:
        raise ValueError('PPO requires reconversion to certify categorical action probabilities')
    return contract


def actor_mask(batch, contract=CATEGORICAL_CONTRACT):
    """Recorded stochastic choices from converter-certified menus under `contract`: categorical
    menus of two or more entries, and under the combat contract attackers' subsets and blockers'
    assignments with a free entry (heads 1 and 2; the converter and Rust admission certify the
    question, `_combat_choice` the frame)."""
    if contract == CATEGORICAL_CONTRACT:
        return (batch['step_valid'] & batch['is_decision'] & (batch['source_kind'] == 0)
                & batch['has_logprob'] & (batch['temperature'] > 0.35)
                & (batch['head'] == 0) & (batch['cand_mask'].sum(-1) > 1))
    if contract not in COMBAT_CONTRACTS:
        raise ValueError(f'Unknown action probability contract {contract!r}')
    head = batch['head']
    single = (head == 0) & (batch['cand_mask'].sum(-1) > 1)
    subset = (head == 1) & ((batch['cand_free_mask'] > 0) & batch['cand_mask'].bool()).any(-1)
    pair = (head == 2) & ((batch['pair_free_mask'] > 0) & batch['pair_mask'].bool()).any(-1)
    return (batch['step_valid'] & batch['is_decision'] & (batch['source_kind'] == 0)
            & batch['has_logprob'] & (batch['temperature'] > 0.35) & (single | subset | pair))


def _combat_choice(head, pending_kind, width, multi_mask, free_mask, pairs=None, entities=0):
    """A sampled attackers' subset or blockers' assignment under the combat contract, as the
    trainer will replay it: the question the head answers, the draw's masks as wide as its
    menu, and (pairs) every pair on represented entities, so no free entry is dropped from
    the replayed probability. Anything else is refused: Rust admission refuses it first."""
    if pending_kind != COMBAT_PENDING_KINDS[head]:
        raise ValueError('Combat draw probability on a question the combat contract does not certify')
    masks = (np.asarray(multi_mask), np.asarray(free_mask))
    if any(len(mask) != width or not np.isin(mask, (0, 1)).all() for mask in masks):
        raise ValueError('Combat draw masks are not as wide as their menu')
    if not width or not masks[1].any():
        raise ValueError('Combat draw probability without a free entry')
    if pairs is not None:
        pairs = np.asarray(pairs).reshape(-1, 2)
        if len(pairs) != width or ((pairs < 0) | (pairs >= entities)).any():
            raise ValueError('Combat draw pair outside the represented entities')
    return True


def _raw_choice(step, contract=CATEGORICAL_CONTRACT):
    p = step.get('provenance', {})
    head = step['head']
    combat = contract in COMBAT_CONTRACTS and head in COMBAT_PENDING_KINDS
    if not (step.get('is_decision') and p.get('source') in ('Net', 0)
            and p.get('has_logprob') and (head == 0 or combat)):
        return False
    temperature = float(p.get('temperature', float('nan')))
    logprob = float(p.get('behavior_logprob', float('nan')))
    if not np.isfinite(temperature) or temperature <= 0.35 or not np.isfinite(logprob) or logprob > 1e-6:
        raise ValueError('Malformed stochastic neural provenance: temperature/logprob')
    if combat:
        target, pairs = step['target'], step.get('pairs', [])
        return _combat_choice(head, step.get('pending_kind'),
                              len(step['cand_feat']) if head == 1 else len(pairs),
                              target.get('multi_mask', []), target.get('free_mask', []),
                              pairs if head == 2 else None, len(step['state']['entity_feat']))
    size = len(step['cand_feat'])
    if not 0 <= step['target']['single_idx'] < size:
        raise ValueError('Categorical target outside menu')
    return size > 1


def _bst4_choice(blob: bytes, contract=CATEGORICAL_CONTRACT) -> bool:
    header = BST4_HDR.unpack_from(blob, 0)
    (
        _magic, _ver, _game_id, _seat, _step_cursor, _turn, flags, head, pending_kind,
        src_kind, _pad0, _k, single_idx, _loss_weight, _scalar_norm, _outcome,
        _aux0, _aux1, _aux2, _aux3, logprob, temperature,
        n_ent, _ent_width, _ent_rule_cols, _seat_width, _global_width, _n_edg,
        n_cand, _cand_width, _cand_rule_cols, n_pair, n_mm, n_fm,
    ) = header
    is_decision = bool(flags & 1)
    has_logprob = bool(flags & 4)
    combat = contract in COMBAT_CONTRACTS and head in COMBAT_PENDING_KINDS
    if not (is_decision and src_kind == 0 and has_logprob and (head == 0 or combat)):
        return False
    if not np.isfinite(temperature) or temperature <= 0.35 or not np.isfinite(logprob) or logprob > 1e-6:
        raise ValueError('Malformed stochastic neural provenance: temperature/logprob')
    if combat:
        # The payload ends in the pairs, the draw's mask and its free entries.
        end = bst4_payload_end(header)
        masks = end - n_mm - n_fm
        pairs = np.frombuffer(blob, dtype='<i2', count=n_pair * 2, offset=masks - n_pair * 4)
        return _combat_choice(head, pending_kind, n_cand if head == 1 else n_pair,
                              np.frombuffer(blob, dtype='<u1', count=n_mm, offset=masks),
                              np.frombuffer(blob, dtype='<u1', count=n_fm, offset=masks + n_mm),
                              pairs if head == 2 else None, n_ent)
    if not 0 <= single_idx < n_cand:
        raise ValueError('Categorical target outside menu')
    return n_cand > 1


def _learner_histories(dataset, contract=CATEGORICAL_CONTRACT, kinds=None):
    """The trajectories with a certified stochastic choice; with `kinds` (a dict), each
    certified choice also counts there under its `PendingKind4` code."""
    # Provenance is the final JSON member in converter records, or packed in BST4_HDR.
    def counted(chosen, pending_kind):
        if chosen and kinds is not None:
            code = -1 if pending_kind is None else int(pending_kind)
            kinds[code] = kinds.get(code, 0) + 1
        return chosen
    stream = mapping = None
    try:
        if hasattr(dataset.store, 'data_path'):
            stream = dataset.store.data_path.open('rb')
            mapping = mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ)
        selected = []
        for trajectory in dataset.trajectories:
            found = False
            for segment in trajectory:
                for row in dataset.segments[segment]:
                    rec = dataset.store.index[int(row)]
                    if not int(rec['flags']) & 1:
                        continue
                    if mapping is None:
                        step = dataset.store.read(int(row))
                        if '_bst4' in step:
                            if counted(_bst4_choice(step['_bst4'], contract),
                                       BST4_HDR.unpack_from(step['_bst4'], 0)[8]):
                                found = True
                            continue
                    else:
                        start = int(rec['offset'])
                        blob = zlib.decompress(mapping[start:start+int(rec['length'])])
                        if blob[:4] == BST4_MAGIC:
                            if counted(_bst4_choice(blob, contract), BST4_HDR.unpack_from(blob, 0)[8]):
                                found = True
                            continue
                        pos = blob.rfind(b'"provenance"')
                        provenance = None
                        if pos >= 0:
                            try:
                                provenance = orjson.loads(blob[blob.index(b':',pos)+1:].rstrip()[:-1])
                            except orjson.JSONDecodeError:
                                pass
                        if provenance is not None and not (
                            provenance.get('source') in ('Net',0) and provenance.get('has_logprob')):
                            continue
                        step = orjson.loads(blob)
                    # Validate every stochastic row, including rows after the
                    # first eligible choice; Dataset4's legacy mask repair must
                    # never invent free PPO decisions.
                    if counted(_raw_choice(step, contract), step.get('pending_kind')):
                        found = True
            if found:
                selected.append(trajectory)
        return selected
    finally:
        if mapping is not None:
            mapping.close()
            stream.close()


def decisions_by_kind(kinds):
    """The certified choices per question kind (`PendingKind4` codes counted by
    `_learner_histories`), by name, most first, each with its share of all of them."""
    from training4.distill import kind_name
    total = sum(kinds.values())
    ordered = sorted(kinds.items(), key=lambda item: (-item[1], item[0]))
    return {kind_name(code): {'decisions': count, 'share': count / total if total else 0.0}
            for code, count in ordered}


#: Which recorded probability is the PPO denominator: the net's probability
#: of the executed action π (the default), or the behaviour mixture μ of
#: rule-proposal exploration (`eval4 --explore-rules`), μ = π elsewhere.
BEHAVIOR_DENOMINATORS = ('executed_policy', 'behavior_mixture')


def behavior_denominator(meta, requested=None):
    """The denominator a dataset is trained with; explicit for exploration records.

    A dataset of exploration records (``meta['behavior_mixture']``) names its
    denominator: neither choice is a silent default there. Without them the
    default stays the recorded executed-action probability.
    """
    explored = meta.get('behavior_mixture') is not None
    if requested is None:
        if explored:
            raise ValueError('Exploration records need an explicit behavior denominator: '
                             'executed_policy or behavior_mixture')
        return 'executed_policy'
    if requested not in BEHAVIOR_DENOMINATORS:
        raise ValueError(f'Unknown behavior denominator {requested!r}')
    if requested == 'behavior_mixture' and not explored:
        raise ValueError('The behavior_mixture denominator needs recorded exploration mixtures')
    return requested


def advantage_spread(total, total2, count):
    """Mean and population spread of `count` advantages from their sum and sum of squares."""
    mean = total/count
    return mean, max((max(0,total2/count-mean*mean))**.5,1e-5)


def lambda_advantages(values, final_outcome, gae_lambda):
    """GAE(gamma=1, lambda) of one complete history's frames: `delta_t = V_{t+1} - V_t`, the last
    frame's `final_outcome - V_T`, `A_t = delta_t + lambda * A_{t+1}`. At lambda 1 this is
    `final_outcome - V_t`, the Monte Carlo advantage."""
    values = np.asarray(values, dtype=np.float64)
    following = np.concatenate([values[1:], [final_outcome]])
    delta = following - values
    advantage = np.zeros_like(delta)
    running = 0.
    for t in range(len(delta) - 1, -1, -1):
        running = delta[t] + gae_lambda * running
        advantage[t] = running
    return advantage.astype(np.float32)


class PassQuarantineExceeded(RuntimeError):
    """More batches of a pass failed than the quarantine limit allows."""


def _pass_data_error(error):
    """An error of a batch's data, which quarantines its histories (not the machine's)."""
    if isinstance(error, getattr(torch, 'OutOfMemoryError', ())):
        return False
    if isinstance(error, (ValueError, FloatingPointError, KeyError, IndexError, OSError)):
        return True
    return isinstance(error, RuntimeError) and not any(
        word in str(error) for word in ('CUDA', 'CUBLAS', 'cuDNN', 'NCCL', 'out of memory'))


@torch.no_grad()
def prepare_policy_targets(net, dataset, device, batch_size=8, board_chunk=4, tolerance=.001,
                           denominator=None, critic=None, thinking_steps=None, breakdown=None, gae_lambda=1.,
                           journal=None, behavior_memory=True, max_quarantine_fraction=0.):
    """Audit all genuine learner choices before exposing normalized advantages.

    Original segment IDs remain stable. Sparse disk arrays bound resident cache
    memory; their TemporaryDirectory is retained by the dataset for its lifetime.
    Teacher-only trajectories are removed from the in-memory sampler list only.

    The audit always replays π. ``denominator='behavior_mixture'`` makes the
    recorded ln μ the PPO denominator (``behavior_lp``) and keeps π beside it
    as ``executed_policy_lp``; the default keeps π as before.

    ``critic``, a separately trained network of the same encoder and rules, is then the value
    baseline of the advantages instead of ``net``'s own value head. It runs beside ``net`` on
    the same frames with a memory of its own and its policy heads off; ``net`` still certifies
    every probability. The report puts the own head's advantage spread and value loss beside it.

    ``thinking_steps`` refuses any certified decision recorded at another depth. The rows are
    encoded by ``dataset.collate_workers`` loader workers where set (``D.collated_batches``).
    ``breakdown`` (``policy_training4.breakdown.AdvantageBreakdown``) sees every decision of the
    pass and adds its report as ``advantage_breakdown``; it changes nothing else.

    ``gae_lambda`` below 1 (gamma stays 1; only with a ``critic``) replaces each certified
    decision's advantage `outcome - V` by GAE(1, lambda) over its history's critic values
    (`lambda_advantages`); the returns stay the terminal outcome. At 1 nothing changes.

    ``journal`` (`recurrent_ppo4.passcache.Journal`) keeps the pass on disk: the learner-history
    scan, the rows of the finished batches with the lanes' memory and the running totals after
    them (at least every ``journal.flush_seconds``, and on a stop request), and the final
    advantages and report. A complete journal is loaded instead of the pass, bit for bit; a partial
    one is resumed at its last batch, bit for bit. ``journal.loaded`` says whether rows came from
    disk (the caller verifies them). ``behavior_memory`` False leaves out ``behavior_h`` (the memory
    at each segment's start; `recurrent_ppo4` rebuilds it under the current weights and never
    reads it): 9 x d_model floats a segment, 8.8 GB of G1's pre-pass.

    ``max_quarantine_fraction`` above 0: a batch that cannot be collated or whose frames fail a check
    (a refused frame, a probability beyond the tolerance, a non-finite value) quarantines every
    history it holds: they leave the selection, are counted in the report (``quarantine``) and the
    pass goes on; more failed batches than that share of the pass raise `PassQuarantineExceeded`.
    """
    from recurrent_ppo4 import preempt
    if not 0 < gae_lambda <= 1:
        raise ValueError('GAE lambda must be in (0, 1]')
    if gae_lambda < 1 and critic is None:
        raise ValueError('GAE lambda below 1 needs a separately trained critic: the policy\'s own value head '
                         'is not a baseline for bootstrapped advantages')
    if journal is not None and breakdown is not None:
        raise ValueError('An advantage breakdown observes the whole pass: it is not journaled')
    from trajectory_store4 import reject_shadow_policy_gradient
    reject_shadow_policy_gradient(dataset.meta)
    denominator = behavior_denominator(dataset.meta, denominator)
    mixture = denominator == 'behavior_mixture'
    if not np.isfinite(tolerance) or not 0 < tolerance <= .002:
        raise ValueError('Behavior audit tolerance must be finite and at most 0.002')
    if hasattr(dataset, 'ppo_cache'):
        raise ValueError('Refusing to reuse a dataset with existing policy targets')
    # Version 2 certifies exact sample-to-action decoding; version 1 predates
    # that gate. Numerical LP parity alone cannot certify the executed action.
    if dataset.meta.get('policy_provenance_version') != 2:
        raise ValueError('PPO requires certified raw-policy provenance version 2; archived data remains BC-only')
    if dataset.meta.get('sampling_version') != M.SAMPLING_VERSION:
        raise ValueError('Incompatible recorded sampling contract')
    contract = probability_contract(dataset.meta)
    if any(p.dtype != torch.float32 for model in (net, critic) if model is not None for p in model.parameters()):
        raise ValueError('Frozen target preparation requires FP32 parameters')
    original = dataset.trajectories
    kinds = {}
    scanned = None if journal is None else journal.directory / 'selection.json'
    if scanned is not None and scanned.is_file():
        saved = orjson.loads(scanned.read_bytes())
        selected = [list(history) for history in saved['selected']]
        kinds = {int(code): count for code, count in saved['kinds'].items()}
    else:
        selected = _learner_histories(dataset, contract, kinds)
        if scanned is not None:
            from recurrent_ppo4.passcache import write_json
            write_json(scanned, dict(selected=[list(map(int, h)) for h in selected],
                                     kinds={str(code): count for code, count in kinds.items()}))
    if not selected:
        raise ValueError('No genuine stochastic learner trajectories')
    by_kind = decisions_by_kind(kinds)
    print('[policy-targets] gradient decisions by kind: ' + ' '.join(
        f"{name}={entry['decisions']} ({entry['share']:.1%})" for name, entry in by_kind.items()), flush=True)
    dataset.trajectories = selected
    temporary = tempfile.TemporaryDirectory(prefix='baylee-policy-targets-')
    cache = {}
    n, u, width = len(dataset), dataset.unroll_len, net.cfg.d_model
    arrays = [('advantages', np.float32, (n,u)), ('returns', np.float32,(n,u)),
              ('behavior_lp', np.float32, (n,u)),
              ('actor_mask',np.bool_,(n,u))]
    if behavior_memory:
        arrays.append(('behavior_h',np.float32,(n,9,width)))
    if mixture:
        arrays.append(('executed_policy_lp', np.float32, (n,u)))
    bootstrapped = gae_lambda < 1
    frame_values = np.zeros((n,u), dtype=np.float32) if bootstrapped else None
    for name, dtype, shape in arrays:
        cache[name] = np.memmap(Path(temporary.name)/name, mode='w+', dtype=dtype, shape=shape)
    rows_of = dict(cache, **({'frame_values': frame_values} if bootstrapped else {}))
    batches = list(D.StatefulBatchSampler4(dataset,batch_size,shuffle=False))
    owner = {segment: number for number, history in enumerate(selected) for segment in history}
    tolerant = max_quarantine_fraction > 0
    h = memory = None
    own = dict(total=0., squares=0., errors=0., baseline_errors=0.)
    checked = frames = explored = 0
    denominator_column = 'behavior_mixture_logprob' if mixture else 'behavior_logprob'
    max_error = 0.
    minimum_value, maximum_value = float('inf'),float('-inf')
    quarantined, failed = set(), []
    start = 0
    done = None if journal is None else journal.done
    try:
        if journal is not None:
            from recurrent_ppo4.passcache import read_chunk
            records = done['chunks'] if done else journal.chunks()
            for record in records:
                rows = read_chunk(journal.directory, record)
                ids = rows['ids']
                for name, array in rows_of.items():
                    if name in rows:
                        array[ids] = rows[name]
                if not done:
                    carry = record['carry']
                    start = record['end']
                    h = None if 'carry_h' not in rows else torch.from_numpy(rows['carry_h']).to(device)
                    memory = None if 'carry_memory' not in rows else torch.from_numpy(rows['carry_memory']).to(device)
                    own = dict(carry['own'])
                    checked, frames, explored = carry['checked'], carry['frames'], carry['explored']
                    max_error, minimum_value, maximum_value = carry['max_error'], carry['minimum_value'], carry['maximum_value']
                    quarantined, failed = set(carry['quarantined']), list(carry['failed'])
            journal.loaded = bool(records)
            if done:
                final = read_chunk(journal.directory, done['final'])
                cache['advantages'][final['ids']] = final['advantages']
                for array in cache.values():
                    array.flush()
                dataset.trajectories = [selected[number] for number in done['kept']]
                dataset.ppo_cache = cache
                dataset._policy_targets_directory = temporary
                print(f'[policy-targets] loaded from {journal.directory}: {len(batches)} batches', flush=True)
                return dict(done['report'])
            if start:
                print(f'[policy-targets] resumed from {journal.directory} at batch {start}/{len(batches)}', flush=True)
        net.eval()
        if critic is not None:
            critic.eval()
        state = dict(first=start, ids=[], boundary=None)

        def carry_after(end):
            return dict(end=end, h=None if h is None else h.detach().cpu().numpy().copy(),
                        memory=None if memory is None else memory.detach().cpu().numpy().copy(),
                        scalars=dict(own=dict(own), checked=checked, frames=frames, explored=explored, max_error=max_error,
                                     minimum_value=minimum_value, maximum_value=maximum_value,
                                     quarantined=sorted(quarantined), failed=list(failed)),
                        ids=list(state['ids']))

        def flush(boundary):
            if journal is None or boundary is None or boundary['end'] <= state['first']:
                return
            with preempt.critical():
                ids = np.asarray(boundary['ids'], dtype=np.int64)
                rows = {name: np.ascontiguousarray(array[ids]) for name, array in rows_of.items()}
                rows['ids'] = ids
                if boundary['h'] is not None:
                    rows['carry_h'] = boundary['h']
                if boundary['memory'] is not None:
                    rows['carry_memory'] = boundary['memory']
                journal.write(state['first'], boundary['end'], rows, boundary['scalars'])
                state['first'] = boundary['end']
                state['ids'] = state['ids'][len(boundary['ids']):]

        def fail(batch_index, ids, reason):
            if preempt.requested():
                raise preempt.Preempted('stop requested')
            failed.append(dict(batch=batch_index, reason=str(reason)[:300]))
            hit = sorted({owner[idx] for idx in ids if idx >= 0} - quarantined)
            quarantined.update(hit)
            print('[policy-targets] quarantined ' + orjson.dumps(dict(batch=batch_index, histories=len(hit),
                  reason=str(reason)[:300])).decode(), flush=True)
            if len(failed) > max_quarantine_fraction * len(batches):
                raise PassQuarantineExceeded(f'{len(failed)} of {len(batches)} pre-pass batches failed, above the '
                                             f'quarantine limit {max_quarantine_fraction}: last {failed[-1]}')

        try:
            net.clear_structure()
            stream = D.collated_batches(dataset, batches[start:], tolerant=tolerant)
            for batch_index, (indices, host) in enumerate(stream, start):
                if isinstance(host, D.BatchFailure):
                    fail(batch_index, indices, host.reason)
                else:
                    ids = host['segment_index'].tolist()
                    try:
                        net.clear_structure()
                        net.prepare_structure((host['entity_rules'], host['cand_rules']))
                        b = len(ids)
                        alive = np.array([idx >= 0 and owner.get(idx) not in quarantined for idx in ids])
                        if h is None:
                            h = torch.zeros(b,9,width,device=device)
                        h = torch.where(host['is_new_traj'].to(device)[:,None,None],torch.zeros_like(h),h)
                        entry = h.cpu().numpy() if behavior_memory else None
                        boards = encode_boards(net,host,board_chunk,device)
                        if critic is not None:
                            critic.clear_structure()
                            critic.prepare_structure((host['entity_rules'], host['cand_rules']))
                            if memory is None:
                                memory = torch.zeros(b,9,critic.cfg.d_model,device=device)
                            memory = torch.where(host['is_new_traj'].to(device)[:,None,None],torch.zeros_like(memory),memory)
                            judged_boards = encode_boards(critic,host,board_chunk,device)
                        mask = actor_mask(host, contract)
                        invalid_k = ((host['thinking_steps'] < 1) | (host['thinking_steps'] > 8)) & mask
                        if bool(invalid_k.any()):
                            raise ValueError('Genuine neural decision has invalid recorded thinking depth')
                        if thinking_steps is not None and bool((host['thinking_steps'][mask] != thinking_steps).any()):
                            raise ValueError(f'Full PPO actor thinking depth differs from fixed K{thinking_steps}')
                        values, errors, owned, logprobs = [], [], [], []
                        for t in range(u):
                            decision = host['is_decision'][:,t].to(device)
                            recorded = host['thinking_steps'][:,t].to(device)
                            source = host['source_kind'][:,t].to(device) == 0
                            k = torch.where(decision,torch.where(source & (recorded > 0),recorded,1),0)
                            heads = tuple(bool((mask[:,t] & (host['head'][:,t] == kind)).any()) for kind in range(4))
                            inputs = [host[name][:,t].to(device) for name in M.INPUT_NAMES[:-2]]
                            output = net(*inputs,h,k,policy_heads=heads, encoded_board=None if boards is None else boards[t])
                            valid = host['step_valid'][:,t].to(device)
                            h = torch.where(valid[:,None,None],output[0],h)
                            if critic is not None:
                                owned.append(output[4].float())
                                judged = critic(*inputs,memory,k,policy_heads=(False,)*4,
                                                encoded_board=None if judged_boards is None else judged_boards[t])
                                memory = torch.where(valid[:,None,None],judged[0],memory)
                            lp,_ = action_logprob_and_kl(output[1].float(),output[2].float(),output[3].float(),
                                                        output[1].float(),output[2].float(),output[3].float(),host,t)
                            errors.append((lp-host['behavior_logprob'][:,t].to(device)).abs())
                            if breakdown is not None:
                                logprobs.append(lp)
                            values.append((output if critic is None else judged)[4].float())
                        value = torch.stack(values,1).cpu().numpy()
                        error = torch.stack(errors,1).cpu().numpy()
                        # A lane of a quarantined history carries no memory worth checking.
                        keep = mask.numpy() & alive[:,None]
                        observed = error[keep]
                        if len(observed):
                            if not np.isfinite(observed).all() or float(observed.max()) > tolerance:
                                raise ValueError(f'Frozen behavior probability mismatch before updates: max_error={observed.max()}')
                        valid = host['step_valid'].numpy() & alive[:,None]
                        if not np.isfinite(value[valid]).all():
                            raise ValueError('Nonfinite frozen critic value')
                    except (ValueError, RuntimeError, FloatingPointError, KeyError, IndexError, OSError) as caught:
                        if not tolerant or not _pass_data_error(caught):
                            raise
                        net.clear_structure()
                        if critic is not None:
                            critic.clear_structure()
                        fail(batch_index, ids, f'{type(caught).__name__}: {caught}')
                    else:
                        with preempt.critical():
                            if len(observed):
                                max_error = max(max_error,float(observed.max()))
                                checked += len(observed)
                            if valid.any():
                                minimum_value=min(minimum_value,float(value[valid].min()))
                                maximum_value=max(maximum_value,float(value[valid].max()))
                            truth = host['outcome'].numpy()
                            if breakdown is not None:
                                breakdown.observe(ids, host, keep, torch.stack(logprobs,1).float().cpu().numpy(), truth-value)
                            if critic is not None:
                                mine = truth - torch.stack(owned,1).cpu().numpy()
                                chosen = mine[keep].astype(np.float64)
                                own['total'] += float(chosen.sum()); own['squares'] += float((chosen*chosen).sum())
                                own['errors'] += float(np.square(mine[valid].astype(np.float64)).sum())
                                own['baseline_errors'] += float(np.square((truth-value)[valid].astype(np.float64)).sum())
                            for lane,idx in enumerate(ids):
                                if idx >= 0:
                                    if behavior_memory:
                                        cache['behavior_h'][idx] = entry[lane]
                                    cache['actor_mask'][idx] = keep[lane]
                                    # Replay certifies the behavior policy; it must not replace
                                    # the sampled policy's recorded PPO denominator/KL anchor.
                                    cache['behavior_lp'][idx] = np.where(keep[lane],host[denominator_column][lane].numpy(),0)
                                    if mixture:
                                        # π stays beside μ: the KL anchor of the sampled policy.
                                        cache['executed_policy_lp'][idx] = np.where(keep[lane],host['behavior_logprob'][lane].numpy(),0)
                                        explored += int((keep[lane] & host['has_behavior_mixture'][lane].numpy()).sum())
                                    cache['returns'][idx] = np.where(valid[lane],truth[lane],0)
                                    cache['advantages'][idx] = np.where(keep[lane],truth[lane]-value[lane],0)
                                    if bootstrapped:
                                        frame_values[idx] = np.where(valid[lane],value[lane],0)
                                    state['ids'].append(idx)
                            frames += int(valid.sum())
                if batch_index % 100 == 0:
                    print(f'[policy-targets] batches={batch_index+1}/{len(batches)} frames={frames} choices={checked}',flush=True)
                if journal is not None:
                    state['boundary'] = carry_after(batch_index + 1)
                    if journal.due():
                        flush(state['boundary'])
            flush(state['boundary'])
        except preempt.Preempted:
            flush(state['boundary'])
            raise
        # Dataset4 already validates complete contiguous terminal trajectories;
        # additionally refuse inconsistent per-frame terminal outcome labels.
        kept_numbers = [number for number in range(len(selected)) if number not in quarantined]
        kept = [selected[number] for number in kept_numbers]
        if not kept:
            raise ValueError('Every learner history was quarantined')
        if bootstrapped:
            for tr in kept:
                sizes = [len(dataset.segments[idx]) for idx in tr]
                values_tr = np.concatenate([frame_values[idx,:size] for idx, size in zip(tr, sizes)])
                outcome_tr = np.concatenate([cache['returns'][idx,:size] for idx, size in zip(tr, sizes)])
                advantage_tr = lambda_advantages(values_tr, float(outcome_tr[-1]), gae_lambda)
                start = 0
                for idx, size in zip(tr, sizes):
                    cache['advantages'][idx,:size] = np.where(cache['actor_mask'][idx,:size],
                                                              advantage_tr[start:start+size], 0)
                    start += size
        total = total2 = 0.
        count = 0
        for tr in kept:
            target = None
            for idx in tr:
                size=len(dataset.segments[idx]);ret=cache['returns'][idx,:size]
                if target is None:target=float(ret[0])
                if not 0 <= target <= 1 or not np.all(ret == target):
                    raise ValueError('Inconsistent terminal outcome within learner trajectory')
                chosen=cache['advantages'][idx][cache['actor_mask'][idx]].astype(np.float64)
                total+=float(chosen.sum());total2+=float((chosen*chosen).sum());count+=len(chosen)
        # Decisions counted for a history before a later batch of it failed leave with it.
        dropped = sum(int(cache['actor_mask'][idx].sum()) for number in quarantined for idx in selected[number])
        if count != checked - dropped or not count:
            raise ValueError('No audited genuine policy choices')
        mean,std=advantage_spread(total,total2,count)
        for tr in kept:
            for idx in tr:
                mask=cache['actor_mask'][idx]
                cache['advantages'][idx,mask]=(cache['advantages'][idx,mask]-mean)/std
        for array in cache.values():array.flush()
        dataset.trajectories=kept
        dataset.ppo_cache=cache
        dataset._policy_targets_directory=temporary
        report = dict(learner_trajectories=len(kept),excluded_teacher_trajectories=len(original)-len(selected),
                    frames=frames,decisions_checked=count,max_logprob_error=max_error,tolerance=tolerance,
                    precision='float32',returns='complete terminal side outcome; gamma=lambda=1' if not bootstrapped
                    else f'terminal side outcome as returns; advantages GAE(gamma=1, lambda={gae_lambda}) over the critic',
                    **({'gae_lambda': gae_lambda} if bootstrapped else {}),
                    advantage_mean_before_normalization=mean,advantage_std_before_normalization=std,
                    critic_value_min=minimum_value,critic_value_max=maximum_value,
                    cache_storage='sparse disk-backed arrays indexed by original segment ID',
                    behavior_denominator=denominator, decisions_by_kind=by_kind,
                    **({'explored_decisions': explored} if mixture else {}),
                    **({} if breakdown is None else {'advantage_breakdown': breakdown.report(mean, std)}),
                    **({} if critic is None else dict(
                        baseline='critic_checkpoint', critic_value_loss=.5*own['baseline_errors']/frames,
                        own_value_head=dict(zip(('advantage_mean_before_normalization','advantage_std_before_normalization'),
                                                advantage_spread(own['total'],own['squares'],count)),
                                            value_loss=.5*own['errors']/frames))))
        if quarantined or failed:
            report['quarantine'] = dict(batches=len(failed), histories=len(quarantined), decisions_dropped=dropped,
                                        failed=failed[:50])
        if journal is not None:
            from recurrent_ppo4.passcache import write_chunk, write_json
            with preempt.critical():
                ids = np.asarray(sorted(s for tr in kept for s in tr), dtype=np.int64)
                final = write_chunk(journal.directory, 'final', dict(ids=ids, advantages=np.ascontiguousarray(
                    cache['advantages'][ids])), dict(final=True))
                write_json(journal.directory / 'done.json', dict(report=report, chunks=journal.chunks(), final=final,
                                                                 kept=kept_numbers, batches=len(batches)))
        return report
    except BaseException:
        dataset.trajectories=original
        cache.clear()
        temporary.cleanup()
        raise
    finally:
        net.clear_structure()
        if critic is not None:
            critic.clear_structure()
