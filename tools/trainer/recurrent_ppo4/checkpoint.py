"""Strict full-policy loading and exact optimizer/RNG continuation."""
import json
import os
import time
from pathlib import Path

import torch
import model4 as M
from checkpoint4 import atomic_save, rng_state, restore_rng, move_optimizer
from encoder_contract import validate_encoder
from value_calibration4.model_identity import source_model, source_identity

FULL_PPO_CONTRACT_VERSION = 2
BEHAVIOR_PROBABILITY_REFERENCE = 'recorded_executed_action'
#: The reference each `--behavior-denominator` binds into the resume contract:
#: a continuation never switches between π and the exploration mixture μ.
BEHAVIOR_PROBABILITY_REFERENCES = {'executed_policy': BEHAVIOR_PROBABILITY_REFERENCE,
                                   'behavior_mixture': 'recorded_behavior_mixture'}


def validate_resume_probability(saved):
    """Reject ambiguous legacy optimizer continuations before any restoration."""
    contract = saved.get('full_ppo_contract')
    if (not isinstance(contract, dict)
            or contract.get('version') != FULL_PPO_CONTRACT_VERSION
            or contract.get('behavior_probability_reference') not in BEHAVIOR_PROBABILITY_REFERENCES.values()):
        raise ValueError('Full PPO resume probability reference differs; use --init for weights-only initialization')


#: The names a run may give the class a game is played as (as `export_onnx4.PILOT_ALIASES`).
PILOT_ALIASES = {'terra-low': 'llm:gpt-6.1-terra@low'}


def bake_pilot_class(net, name):
    """The export's rule for a net with a pilot table: the class a game is played as is one fixed row of the
    table, added to the viewing seat's token as a constant (`pilot_constant`, not trained). An eval4 collection
    of the exported net acts that way, so the replay and the update must too. A net without a table takes none."""
    if net.pilot_table is None:
        if name:
            raise ValueError('--pilot-class needs a net with a pilot table')
        return None
    if not name:
        raise ValueError('A net with a pilot table needs --pilot-class: it is replayed as the class it was collected as')
    classes = list(net.cfg.pilot_classes)
    wanted = PILOT_ALIASES.get(name.lower(), name)
    if wanted not in classes:
        raise ValueError(f"Pilot class {name!r} is not one of the checkpoint's classes")
    net.pilot_constant = net.pilot_table.weight[classes.index(wanted)].detach().clone()
    return wanted


def load_policy(saved, device, pilot_class=''):
    if saved.get('trajectory_version') != M.TRAJECTORY_VERSION or saved.get('sampling_version') != M.SAMPLING_VERSION:
        raise ValueError('Incompatible recurrent policy trajectory/sampler contract')
    net = source_model(saved)
    validate_encoder(saved.get('encoder_version'),model_version=saved.get('model_version'),
                     relational_revision=getattr(net.cfg,'relational_revision',None),
                     candidate_context_revision=getattr(net.cfg,'candidate_context_revision',1),
                     global_feat_width=net.cfg.global_feat_width)
    net.attach_structure(saved['structure'])
    if saved.get('structure_sha256',net.rules.digest) != net.rules.digest:
        raise ValueError('Source rule catalog digest differs')
    net.load_state_dict(saved['state_dict'],strict=True)
    if not all(bool(torch.isfinite(p).all()) for p in net.parameters()):
        raise ValueError('Nonfinite source policy parameters')
    net.cfg.activation_checkpointing=True
    net.checkpoint_during_eval=True
    net = net.to(device).eval().requires_grad_(True)
    if net.pilot_table is not None or pilot_class:
        bake_pilot_class(net, pilot_class)
        net.pilot_constant = net.pilot_constant.to(device)   # a plain attribute: `.to(device)` did not move it
        net.pilot_table.weight.requires_grad_(False)         # the constant is a detached copy; nothing reaches the table
    return net


def training_payload(net, optimizer, source, contract, progress):
    identity=source_identity(source)
    for key in ('encoder_warmstart','candidate_context_warmstart'):
        if key in source:identity[key]=source[key]
    return {**identity, 'structure': source['structure'],
            'state_dict': net.state_dict(), 'optimizer': optimizer.state_dict(),
            'rng': rng_state(), 'full_ppo_contract': contract,
            'full_ppo_progress': progress,
            'memory_reconstruction': 'current_policy_complete_episode_prefix_detached_at_unroll_boundary'}


def contract_matches(saved, current):
    """Whether a checkpoint's experiment contract is the current run's. The dataset fingerprint comes from
    the store's shard sizes and times, so a reconvert of identical records changes it (and the admission,
    which names it): contracts that name the collection's content (`dataset_identity`) compare without
    them when the contents agree. One without that field compares as it always did."""
    if saved == current:
        return True
    if not isinstance(saved, dict) or not isinstance(current, dict):
        return False
    if 'dataset_identity' not in saved:
        return saved == {k: v for k, v in current.items() if k != 'dataset_identity'}
    if saved['dataset_identity'] != current.get('dataset_identity'):
        return False

    def content(contract):
        out = {k: v for k, v in contract.items() if k != 'dataset_fingerprint'}
        if isinstance(out.get('admission'), dict):
            out['admission'] = {k: v for k, v in out['admission'].items() if k != 'dataset_fingerprint'}
        return out

    return content(saved) == content(current)


def restore_training(saved, net, optimizer, contract, device):
    # Check the entire sealed experiment before touching parameters or optimizer.
    validate_resume_probability(saved)
    if saved.get('encoder_version') == 9 or net.cfg.global_feat_width == 82:
        values = saved.get('config', {})
        validate_encoder(saved.get('encoder_version'),model_version=saved.get('model_version'),
                         relational_revision=values.get('relational_revision',1),
                         candidate_context_revision=values.get('candidate_context_revision',1),
                         global_feat_width=values.get('global_feat_width',80))
        if saved.get('encoder_version') != 9 or net.cfg.global_feat_width != 82:
            raise ValueError('Encoder9 resume input contract differs')
    if not contract_matches(saved.get('full_ppo_contract'), contract):
        raise ValueError('Full PPO resume experiment contract differs')
    if saved.get('memory_reconstruction') != 'current_policy_complete_episode_prefix_detached_at_unroll_boundary':
        raise ValueError('Full PPO resume memory reconstruction differs')
    net.load_state_dict(saved['state_dict'],strict=True)
    optimizer.load_state_dict(saved['optimizer'])
    move_optimizer(optimizer,device)
    restore_rng(saved['rng'])
    return dict(saved['full_ppo_progress'])


def native_source_digest(path):
    """Thin PyTorch checkpoint-I/O adapter; hashing itself belongs to Rust."""
    from torch_io4 import file_digest
    return file_digest(path)


def native_verify_admission(data,source,admission):
    """Fail closed unless the native scanner verifies the actual sealed rows."""
    from torch_io4 import native
    native(['verify-admission','--data',data,'--source-checkpoint',source,'--admission',admission])


def write_json_atomic(path, value):
    """`value` as JSON at `path`, written to a temporary name and renamed over it."""
    path = Path(path)
    temporary = path.with_name(path.name + '.tmp')
    temporary.write_text(json.dumps(value, sort_keys=True, allow_nan=False, default=str))
    os.replace(temporary, path)


def publish_checkpoint(payload, out, keep=2):
    """`payload` as `out/last.pt`, atomically: written as last.next.pt, the earlier last.pt (and its
    last.json) kept as last.prev.pt with `keep` 2, then renamed in. A `last.pt` exists at every moment: the
    earlier one is hard-linked to last.prev.pt, never moved. `last.json` beside it says what it holds (no
    torch needed to read it), the inode of the `last.pt` it describes included (the kernel's uploader
    takes a hard link of last.pt only if it is that file); the kernel uploads the pair."""
    out = Path(out)
    started = time.monotonic()
    staged = out / 'last.next.pt'
    atomic_save(payload, staged)
    last, info = out / 'last.pt', out / 'last.json'
    inode = staged.stat().st_ino
    if keep > 1 and last.exists():
        for name, kept in ((last, out / 'last.prev.pt'), (info, out / 'last.prev.json')):
            if name.exists():
                link = kept.with_name(kept.name + '.link')
                link.unlink(missing_ok=True)
                os.link(name, link)
                os.replace(link, kept)
    os.replace(staged, last)
    progress = payload['full_ppo_progress']
    window = payload.get('episode_window')
    record = dict(attempts=progress.get('attempts'), epoch=progress.get('epoch'), next_batch=progress.get('next_batch'),
                  accepted=progress.get('accepted'), terminal=progress.get('terminal'),
                  pending=0 if window is None else len(window['pending']),
                  gate_due=bool(window and window.get('gate_due')), bytes=last.stat().st_size, inode=inode,
                  write_seconds=round(time.monotonic() - started, 3),
                  utc=time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()))
    write_json_atomic(info, record)
    print('[checkpoint] ' + json.dumps(record, sort_keys=True), flush=True)
    return record
