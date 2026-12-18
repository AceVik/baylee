"""One-off: adopt an old full-PPO checkpoint (no `dataset_identity` in its contract, e.g. G1's update 125 written by
503c56ac0a) into a run on a reconverted collection of the same content (G1b), so `--resume` accepts it.

Nothing is guessed. The new contract is the one the new run itself wrote (`--reference`: any checkpoint, or a contract
JSON, of that run). The old contract may differ from it in exactly: `dataset_fingerprint`, the missing
`dataset_identity`, and the admission's `dataset_fingerprint`, `collection_manifest_sha256` and the `meta.json` entry of
`dataset_files` (convert4 writes meta.json differently on each run), and the manifest's path. Any other difference refuses: base net, critic,
pilot class, lambda, unroll, lanes, seed, encoder, thinking steps, torch, device, catalogs, the admitted histories.
It also refuses unless
  - the `rl_cache_compare.py` report passes (exact masks, returns and probabilities by row id, nothing uncovered, nothing
    missing from the selection, advantages within 1e-6, the pass complete),
  - the admission file given is the one the new contract carries (and, with --dataset, the dataset recomputes the new
    fingerprint and identity),
  - the old updates replay on the new run's groups (`episode_groups` over the new selection.json order and the seed):
    every recorded step has the same history and decision counts, so a resume continues on the same histories.
The adoption (source file and sha256, report sha256, time, old and new fingerprints) is written into the checkpoint
(`adoption` and `full_ppo_progress['adoption']`, which every later checkpoint carries) and printed.

    python rl_adopt_checkpoint.py --old last.pt --reference G1B_LAST.pt --admission admission.json \\
        --report compare.json --g1b-targets DIR/targets --out NEW_DIR      # writes NEW_DIR/last.pt and last.json
"""
from __future__ import annotations

import argparse
import copy
import hashlib
import json
import sys
import time
import types
from pathlib import Path

ADOPT_VERSION = 1
ADVANTAGE_LIMIT = 1e-6
ADMISSION_MAY_DIFFER = ('dataset_fingerprint', 'collection_manifest_sha256', 'collection_manifest')   # the last: a path
CONTRACT_MAY_DIFFER = ('dataset_fingerprint', 'dataset_identity', 'admission')
FILES_MAY_DIFFER = ('meta.json',)


class Refused(ValueError):
    """The checkpoint is not adopted; the message says why."""


def sha256_file(path) -> str:
    digest = hashlib.sha256()
    with open(path, 'rb') as stream:
        for block in iter(lambda: stream.read(1 << 22), b''):
            digest.update(block)
    return digest.hexdigest()


def check_report(report: dict) -> None:
    """The `rl_cache_compare.py` report of the complete passes must show the same content."""
    bad = []
    if not report.get('done') or report.get('advantage_source_of_g1b') != 'final':
        bad.append('the G1b pass is not complete (no done.json/final chunk)')
    if report.get('rows_identical_by_id') is not True:
        bad.append('rows are not identical by id')
    for name in ('actor_mask', 'returns', 'behavior_lp'):
        if (report.get(name) or {}).get('exact_equal_fraction') != 1.0:
            bad.append(f'{name} is not exactly equal')
    if report.get('g1_uncovered_rows_with_decisions') != 0:
        bad.append(f"{report.get('g1_uncovered_rows_with_decisions')} G1 rows with decisions are uncovered")
    if report.get('g1_masked_rows_missing_from_selection') != 0:
        bad.append(f"{report.get('g1_masked_rows_missing_from_selection')} masked rows are missing from the selection")
    error = (report.get('advantages') or {}).get('max_abs_error')
    if error is None or not error <= ADVANTAGE_LIMIT:
        bad.append(f'advantage error {error} is not within {ADVANTAGE_LIMIT}')
    if bad:
        raise Refused('compare report does not pass: ' + '; '.join(bad))


def diff_keys(left: dict, right: dict) -> list:
    return sorted(k for k in set(left) | set(right) if left.get(k, _MISSING) != right.get(k, _MISSING))


_MISSING = object()


def check_contracts(old: dict, new: dict) -> dict:
    """Refuse unless `old` differs from `new` only where a reconvert of the same content differs. Returns what differed."""
    if not isinstance(old, dict) or old.get('version') != new.get('version'):
        raise Refused('old checkpoint has no full-PPO contract of the new run\'s version')
    if 'dataset_identity' in old:
        raise Refused('the old contract already names its collection by content: nothing to adopt')
    other = [k for k in diff_keys(old, new) if k not in CONTRACT_MAY_DIFFER]
    if other:
        raise Refused('contract fields differ: ' + ', '.join(f'{k} (old {old.get(k)!r}, new {new.get(k)!r})' for k in other))
    a, b = old.get('admission'), new.get('admission')
    if not isinstance(a, dict) or not isinstance(b, dict):
        raise Refused('a contract carries no admission')
    other = [k for k in diff_keys(a, b) if k not in ADMISSION_MAY_DIFFER + ('dataset_files',)]
    if other:
        raise Refused('admission fields differ: ' + ', '.join(other))
    files = [k for k in diff_keys(a.get('dataset_files', {}), b.get('dataset_files', {})) if k not in FILES_MAY_DIFFER]
    if files:
        raise Refused(f'{len(files)} dataset files differ in content (first: {files[:3]})')
    return dict(contract=[k for k in diff_keys(old, new)],
                admission=diff_keys(a, b), files=diff_keys(a.get('dataset_files', {}), b.get('dataset_files', {})))


def check_group_order(updates, selected, games: int, seed: int, decisions_of_row) -> int:
    """The recorded steps of the old run against the groups the new run's selection order gives: same number of
    histories and decisions per step. `decisions_of_row(idx)` is the actor-mask count of a segment row."""
    from recurrent_ppo4.episodes import episode_groups
    cache, checked = {}, 0
    dataset = types.SimpleNamespace(trajectories=[list(map(int, h)) for h in selected])
    for number, entry in enumerate(updates):
        if entry.get('quarantined') or entry.get('rolled_back'):
            continue
        epoch, group = entry['epoch'], entry['group']
        if epoch not in cache:
            cache[epoch] = episode_groups(dataset, games, seed, epoch)
        histories = cache[epoch][group]
        decisions = sum(decisions_of_row(idx) for history in histories for idx in history)
        if (len(histories), decisions) != (entry['histories'], entry['decisions']):
            raise Refused(f'update {number} (epoch {epoch}, group {group}) had {entry["histories"]} histories and '
                          f'{entry["decisions"]} decisions; the new selection order gives {len(histories)} and {decisions}')
        checked += 1
    return checked


def mask_counter(targets: Path, rows: int):
    """`idx -> decisions` from the actor masks of the G1b pass chunks."""
    import rl_cache_compare as C
    arrays = C.assemble_g1b(Path(targets), rows)[0]
    counts = arrays['actor_mask'].sum(axis=1)
    return lambda idx: int(counts[idx])


def recompute_data(dataset_dir, admission_file, source_net, unroll: int):
    """The new collection's fingerprint, identity and admission as the trainer itself computes them."""
    import dataset4 as D4
    from policy_training4.admission import select_learner_histories
    from recurrent_ppo4 import checkpoint, passcache
    import torch
    path = Path(source_net)
    path = path / 'net.pt' if path.is_dir() else path
    source = torch.load(path, map_location='cpu', weights_only=False)
    dataset = D4.TrajectoryDataset4(Path(dataset_dir), split='train', encoder_version=source['encoder_version'],
                                    unroll_len=unroll, max_shards=0)
    try:
        admission = select_learner_histories(dataset, admission_file, checkpoint.native_source_digest(path))
        return dataset.fingerprint, passcache.dataset_identity(dataset), admission
    finally:
        dataset.store.close()


def load_contract(path) -> dict:
    path = Path(path)
    if path.suffix == '.json':
        return json.loads(path.read_text())
    import torch
    return torch.load(path, map_location='cpu', weights_only=False)['full_ppo_contract']


def adopt(old_path, reference, admission_file, report_file, out_dir, g1b_targets=None, dataset_dir=None,
          source_net=None, now=None) -> dict:
    """Write `out_dir/last.pt` and `last.json`; raises `Refused` before anything is written."""
    import torch
    from checkpoint4 import atomic_save
    out_dir, old_path = Path(out_dir), Path(old_path)
    report = json.loads(Path(report_file).read_text())
    check_report(report)
    new = load_contract(reference)
    if not isinstance(new.get('dataset_identity'), dict):
        raise Refused('the reference contract carries no dataset_identity: it is not a run of the resilience trainer')
    if json.loads(Path(admission_file).read_text()) != new['admission']:
        raise Refused('the admission file is not the admission of the reference contract')
    saved = torch.load(old_path, map_location='cpu', weights_only=False)
    if saved.get('episode_window') is not None:
        raise Refused('the old checkpoint is mid-window: adopt a gated checkpoint')
    progress = saved['full_ppo_progress']
    if progress.get('terminal'):
        raise Refused('the old run is terminal')
    differed = check_contracts(saved['full_ppo_contract'], new)
    if dataset_dir is not None:
        fingerprint, identity, admission = recompute_data(dataset_dir, admission_file, source_net, new['unroll'])
        if (fingerprint, identity, admission) != (new['dataset_fingerprint'], new['dataset_identity'], new['admission']):
            raise Refused('the dataset does not recompute the reference contract\'s fingerprint, identity and admission')
    checked = None
    if g1b_targets is not None:
        targets = Path(g1b_targets)
        done = json.loads((targets / 'done.json').read_text())
        if done.get('report', {}).get('quarantine'):
            raise Refused('the G1b pass quarantined histories: its group order differs from the old run\'s')
        order = json.loads((targets / 'selection.json').read_text())['selected']
        unit = new.get('update_unit') or {}
        checked = check_group_order(progress['updates'], order, unit['games'], new['seed'],
                                    mask_counter(targets, report['g1_rows']))
    if (out_dir / 'last.pt').exists():
        raise Refused(f'{out_dir / "last.pt"} exists')
    record = dict(version=ADOPT_VERSION, tool='rl_adopt_checkpoint.py', source_file=str(old_path),
                  source_sha256=sha256_file(old_path), report_sha256=sha256_file(report_file),
                  utc=time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime(now)), attempts=progress['attempts'],
                  old_dataset_fingerprint=saved['full_ppo_contract'].get('dataset_fingerprint'),
                  new_dataset_fingerprint=new['dataset_fingerprint'], differed=differed,
                  group_order_steps_checked=checked, data_recomputed=dataset_dir is not None)
    payload = dict(saved, full_ppo_contract=copy.deepcopy(new), adoption=record,
                   full_ppo_progress=dict(progress, adoption=record))
    out_dir.mkdir(parents=True, exist_ok=True)
    atomic_save(payload, out_dir / 'last.pt')
    info = dict(attempts=progress.get('attempts'), epoch=progress.get('epoch'), next_batch=progress.get('next_batch'),
                accepted=progress.get('accepted'), terminal=progress.get('terminal'), pending=0, gate_due=False,
                bytes=(out_dir / 'last.pt').stat().st_size, sha256=sha256_file(out_dir / 'last.pt'),
                utc=record['utc'], adopted=True)
    (out_dir / 'last.json').write_text(json.dumps(info, sort_keys=True))
    print('[adopt] ' + json.dumps(dict(record, out=str(out_dir), sha256=info['sha256']), sort_keys=True), flush=True)
    return info


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--old', required=True, help='the old checkpoint (last.pt)')
    ap.add_argument('--reference', required=True, help='a checkpoint (.pt) or contract (.json) of the new run: the contract to adopt')
    ap.add_argument('--admission', required=True, help='the new run\'s admission.json')
    ap.add_argument('--report', required=True, help='the JSON of a passing rl_cache_compare.py run')
    ap.add_argument('--g1b-targets', required=True, help='the new pass cache\'s targets/ directory (selection.json, chunks, done.json)')
    ap.add_argument('--out', required=True, help='directory for the new last.pt and last.json')
    ap.add_argument('--dataset', help='the new converted dataset: recompute its fingerprint and identity (heavy)')
    ap.add_argument('--source-net', help='the base net.pt (needed with --dataset)')
    args = ap.parse_args()
    if args.dataset and not args.source_net:
        ap.error('--dataset needs --source-net')
    try:
        adopt(args.old, args.reference, args.admission, args.report, args.out, args.g1b_targets, args.dataset, args.source_net)
    except Refused as why:
        sys.exit(f'REFUSED: {why}')


if __name__ == '__main__':
    main()
