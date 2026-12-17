"""Content-addressed cache of the two full-collection passes before the first PPO update: the
policy-targets pre-pass (`policy_training4.targets.prepare_policy_targets`) and the frozen source's
readouts (`optimization.source_readouts`). On G1 they took 2.35 h and 85 min; with the cache a
recreated VM loads them in minutes, and a pass that was stopped resumes at its last written batch.

`<cache dir>/<key>/` holds, per pass (`targets/`, `source/`), journal chunks
`c-<first>-<end>.npz.zst` (the rows of batches [first, end) and the pass's carry after batch end-1:
the lanes' memory and the running totals) each with its `.json` (sha256, size, carry scalars), then
`done.json` once the pass is complete (its report; written last). `targets/selection.json` keeps the
learner-history scan. Chunks are written to temporary names and renamed: a stopped writer leaves
whole chunks or none, and a chunk counts only with its `.json` and a matching sha256. Compression is
the `zstd` tool's (the trainer venv has no zstd module). `key.json` names the key's inputs.

The key (`cache_key`) is a sha256 over the collection's file digests (collection.json, which the Rust
admission verifies every run) and its admitted histories, the source and critic checkpoints' sha256,
the digest of the trainer code the passes run (`CODE`), torch and the device, and every flag that
changes what the passes compute. A loaded or resumed pass is checked by `verify_targets` and
`verify_source`: a random sample of whole histories is replayed and compared within tolerance; a
mismatch or a corrupt chunk discards the cache and the passes are computed again, never trained on.
"""
from __future__ import annotations

import hashlib
import io
import json
import os
import random
import shutil
import subprocess
import time
from pathlib import Path

import numpy as np
import torch

CACHE_VERSION = 1
#: The trainer sources whose code the two passes run (relative to tools/trainer; directories whole).
CODE = ('dataset4.py', 'sampler4.py', 'model4', 'model5', 'policy_math4.py', 'checkpoint4.py', 'encoder_contract.py',
        'trajectory_store4', 'training4/execution.py', 'value_calibration4/model_identity.py', 'train_rl4.py',
        'policy_training4/targets.py', 'policy_training4/drift.py', 'recurrent_ppo4/forward.py',
        'recurrent_ppo4/collection.py', 'recurrent_ppo4/optimization.py', 'recurrent_ppo4/checkpoint.py',
        'recurrent_ppo4/passcache.py')
#: Raw advantages and values: a replay in other lanes differs in the last bits only.
ADVANTAGE_TOLERANCE = 2e-4
READOUT_TOLERANCE = 2e-4


class CacheMismatch(ValueError):
    """A loaded or resumed pass does not replay as cached: discard it and compute again."""


def trainer_root() -> Path:
    return Path(__file__).resolve().parents[1]


def code_digest() -> str:
    from torch_io4 import source_digest
    return source_digest(trainer_root(), CODE)


def sha256_file(path) -> str:
    digest = hashlib.sha256()
    with open(path, 'rb') as stream:
        for block in iter(lambda: stream.read(1 << 22), b''):
            digest.update(block)
    return digest.hexdigest()


#: meta.json fields convert4 writes differently on each run of the same input.
VOLATILE_META = ('elapsed_secs',)


def dataset_identity(dataset) -> dict:
    """The collection by content: the file digests of its collection.json (bound to the data by the
    Rust admission) where it has one, else the store's fingerprint (sizes and times of its shards).
    meta.json counts without its volatile fields, so a second convert of the same records (a recreated
    VM without the prep artifact) keeps the key."""
    root = Path(dataset.data_dir)
    manifest = root / 'collection.json'
    if manifest.is_file():
        files = json.loads(manifest.read_text()).get('dataset_files')
        if files:
            files = dict(files)
            if 'meta.json' in files and (root / 'meta.json').is_file():
                meta = {k: v for k, v in json.loads((root / 'meta.json').read_text()).items() if k not in VOLATILE_META}
                files['meta.json'] = hashlib.sha256(json.dumps(meta, sort_keys=True).encode()).hexdigest()
            return dict(files=hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest())
    return dict(fingerprint=dataset.fingerprint)


def cache_inputs(args, dataset, source_hash, critic_hash, audit_lanes) -> dict:
    histories = hashlib.sha256(json.dumps([list(map(int, h)) for h in dataset.trajectories]).encode()).hexdigest()
    return dict(version=CACHE_VERSION, dataset=dataset_identity(dataset), histories=histories,
                encoder_version=dataset.encoder_version, source_sha256=source_hash, critic_sha256=critic_hash,
                code=code_digest(), torch=str(torch.__version__).split('+')[0], device=str(args.device),
                audit_lanes=audit_lanes, unroll=args.unroll, thinking_steps=args.thinking_steps,
                behavior_denominator=args.behavior_denominator, gae_lambda=args.gae_lambda,
                pilot_class=args.pilot_class, behavior_memory=False)


def cache_key(inputs) -> str:
    return hashlib.sha256(json.dumps(inputs, sort_keys=True).encode()).hexdigest()[:40]


def cacheable(args):
    """None, or why this run's passes are not cached (they depend on more than the key)."""
    if args.critic_prefit_steps:
        return 'a critic pre-fit changes the baseline'
    if args.advantage_breakdown:
        return 'an advantage breakdown observes the pass'
    return None


# ---- chunk files -------------------------------------------------------------------------------------------------------------------------
def _zstd(arguments, data=None):
    result = subprocess.run(['zstd', '-q', *arguments], input=data, capture_output=True)
    if result.returncode:
        raise OSError('zstd: ' + result.stderr.decode(errors='replace').strip())
    return result.stdout


def write_chunk(directory: Path, name: str, arrays: dict, meta: dict) -> dict:
    """`arrays` as `name.npz.zst` and `meta` with its sha256 as `name.json`, each renamed in whole."""
    stream = io.BytesIO()
    np.savez(stream, **arrays)
    target = directory / f'{name}.npz.zst'
    staging = directory / f'.{name}.npz.zst.tmp'
    staging.write_bytes(_zstd(['-3', '-T0', '-c'], stream.getvalue()))
    os.replace(staging, target)
    record = dict(meta, file=target.name, bytes=target.stat().st_size, raw_bytes=stream.tell(),
                  sha256=sha256_file(target))
    info = directory / f'.{name}.json.tmp'
    info.write_text(json.dumps(record, sort_keys=True))
    os.replace(info, directory / f'{name}.json')
    return record


def read_chunk(directory: Path, record: dict) -> dict:
    path = directory / record['file']
    if sha256_file(path) != record['sha256']:
        raise CacheMismatch(f'{path}: sha256 differs from its record')
    with np.load(io.BytesIO(_zstd(['-d', '-c', str(path)])), allow_pickle=False) as data:
        return {name: data[name] for name in data.files}


def write_json(path: Path, value) -> None:
    staging = path.with_name('.' + path.name + '.tmp')
    staging.write_text(json.dumps(value, sort_keys=True, default=_plain))
    os.replace(staging, path)


def _plain(value):
    if isinstance(value, (np.integer,)):
        return int(value)
    if isinstance(value, (np.floating,)):
        return float(value)
    if isinstance(value, np.ndarray):
        return value.tolist()
    return str(value)


class Journal:
    """The chunks of one pass in `directory`: `chunks()` the contiguous whole ones from batch 0,
    `write(first, end, arrays, carry)` the next, `done`/`finish` the completed pass."""

    def __init__(self, directory: Path, flush_seconds: float = 300.):
        self.directory = Path(directory)
        self.directory.mkdir(parents=True, exist_ok=True)
        self.flush_seconds = flush_seconds
        self.last_flush = time.monotonic()
        self.loaded = False   # rows came from disk, not this process: verify them

    @property
    def done(self):
        path = self.directory / 'done.json'
        return json.loads(path.read_text()) if path.is_file() else None

    def chunks(self):
        """The records of the chunks from batch 0 on, contiguous; a gap or a broken record ends them."""
        records = []
        for path in sorted(self.directory.glob('c-*.json')):
            try:
                records.append(json.loads(path.read_text()))
            except ValueError:
                break
        out, end = [], 0
        for record in sorted(records, key=lambda r: r['first']):
            if record['first'] != end or not (self.directory / record['file']).is_file():
                break
            out.append(record)
            end = record['end']
        return out

    def due(self):
        return time.monotonic() - self.last_flush >= self.flush_seconds

    def write(self, first, end, arrays, carry):
        record = write_chunk(self.directory, f'c-{first:08d}-{end:08d}', arrays, dict(first=first, end=end, carry=carry))
        self.last_flush = time.monotonic()
        print('[cache] ' + json.dumps(dict(pass_=self.directory.name, chunk=[first, end], bytes=record['bytes']),
                                      sort_keys=True), flush=True)
        return record

    def finish(self, report):
        write_json(self.directory / 'done.json', dict(report, chunks=self.chunks()))

    def discard(self):
        shutil.rmtree(self.directory, ignore_errors=True)
        self.directory.mkdir(parents=True, exist_ok=True)
        self.loaded = False


class PassCache:
    """`<root>/<key>/` of one run: its key's inputs and a journal per pass."""

    def __init__(self, root, inputs, flush_seconds=300.):
        self.key = cache_key(inputs)
        self.inputs = inputs
        self.directory = Path(root).expanduser() / self.key
        self.directory.mkdir(parents=True, exist_ok=True)
        known = self.directory / 'key.json'
        if known.is_file() and json.loads(known.read_text()) != inputs:
            raise CacheMismatch(f'{known}: other inputs under the same key')
        write_json(known, inputs)
        self.targets = Journal(self.directory / 'targets', flush_seconds)
        self.source = Journal(self.directory / 'source', flush_seconds)

    def reject(self, why):
        """Move the cache aside (kept for a post-mortem) and start an empty one under the key."""
        aside = self.directory.with_name(f'{self.key}.rejected-{int(time.time())}')
        os.replace(self.directory, aside)
        print('[cache] ' + json.dumps(dict(rejected=str(aside), why=str(why)[:400]), sort_keys=True), flush=True)
        self.directory.mkdir(parents=True)
        write_json(self.directory / 'key.json', self.inputs)
        self.targets.discard()
        self.source.discard()


# ---- the source readouts ------------------------------------------------------------------------------------------------------------------
def readout_arrays(rows: dict, keys) -> dict:
    """`SourceReadouts.rows` of `keys` as flat arrays."""
    keys = sorted(keys)
    values = [rows[key] for key in keys]
    return dict(keys=np.asarray(keys, dtype=np.int64).reshape(-1, 2),
                widths=np.asarray([len(v) for v in values], dtype=np.int64),
                values=(torch.cat(values).numpy() if values else np.zeros(0, dtype=np.float32)).astype(np.float32))


def readout_rows(arrays: dict) -> dict:
    rows, at = {}, 0
    for (segment, t), width in zip(arrays['keys'].tolist(), arrays['widths'].tolist()):
        rows[(segment, t)] = torch.from_numpy(arrays['values'][at:at + width].copy())
        at += width
    return rows


# ---- verification -------------------------------------------------------------------------------------------------------------------------
def sample_histories(dataset, count, seed=None):
    rng = random.Random(seed if seed is not None else int.from_bytes(os.urandom(8), 'little'))
    histories = [list(history) for history in dataset.trajectories]
    return [histories[i] for i in sorted(rng.sample(range(len(histories)), min(count, len(histories))))]


def sub_dataset(dataset, histories):
    """`dataset` restricted to `histories`, without its target cache: the same store and collation."""
    import copy
    sub = copy.copy(dataset)
    for name in ('ppo_cache', '_policy_targets_directory'):
        sub.__dict__.pop(name, None)
    sub.trajectories = [list(h) for h in histories]
    return sub


def verify_targets(net, critic, dataset, audit, device, lanes, histories, **targets_kwargs):
    """Replay `histories` (a sample of `dataset.trajectories`) through a fresh pre-pass and compare
    with `dataset.ppo_cache`: masks, returns and recorded probabilities exactly, raw advantages
    within `ADVANTAGE_TOLERANCE`. An imported cache (`audit['normalized_only']`) has no mean and
    spread: they are fitted from the sample and the residuals must stay within the tolerance.
    Returns (sub, report); raises `CacheMismatch`."""
    from policy_training4.targets import prepare_policy_targets
    sub = sub_dataset(dataset, histories)
    replay = prepare_policy_targets(net, sub, device, batch_size=max(1, min(lanes, len(histories))), board_chunk=0,
                                    critic=critic, thinking_steps=2, behavior_memory=False, **targets_kwargs)
    segments = np.asarray(sorted(s for h in histories for s in h), dtype=np.int64)
    cache, fresh = dataset.ppo_cache, sub.ppo_cache
    for name in ('actor_mask', 'returns', 'behavior_lp'):
        if not np.array_equal(np.asarray(cache[name][segments]), np.asarray(fresh[name][segments])):
            raise CacheMismatch(f'cached {name} of the sampled histories differs from their replay')
    mask = np.asarray(cache['actor_mask'][segments])
    mine = np.asarray(cache['advantages'][segments])[mask].astype(np.float64)
    theirs = (np.asarray(fresh['advantages'][segments])[mask].astype(np.float64)
              * replay['advantage_std_before_normalization'] + replay['advantage_mean_before_normalization'])
    if audit.get('normalized_only'):
        if len(mine) < 2:
            raise CacheMismatch('too few sampled decisions to check an imported cache')
        scale, offset = np.polyfit(mine, theirs, 1)
        cached = mine * scale + offset
        fitted = dict(mean=float(offset), std=float(scale))
    else:
        cached = mine * audit['advantage_std_before_normalization'] + audit['advantage_mean_before_normalization']
        fitted = None
    error = float(np.abs(cached - theirs).max()) if len(mine) else 0.
    if not np.isfinite(error) or error > ADVANTAGE_TOLERANCE:
        raise CacheMismatch(f'cached advantages of the sampled histories differ from their replay by {error:.3g}')
    return sub, dict(histories=len(histories), decisions=int(mask.sum()), max_advantage_error=error,
                     fitted_normalization=fitted)


def verify_source(net, sub, rows, device, lanes):
    """The source readouts of the sampled histories (`sub`, as `verify_targets` left it) against `rows`."""
    from .forward import episode_prefixes
    from .optimization import source_readouts
    fresh = source_readouts(net, sub, episode_prefixes(sub), device, max(1, min(lanes, len(sub.trajectories))))
    segments = {s for h in sub.trajectories for s in h}
    mine = {key: value for key, value in rows.items() if key[0] in segments}
    if set(mine) != set(fresh.rows):
        raise CacheMismatch(f'cached source readouts name {len(mine)} decisions of the sample, its replay {len(fresh.rows)}')
    error = max((float((mine[k] - fresh.rows[k]).abs().max()) for k in mine if len(mine[k])), default=0.)
    if not np.isfinite(error) or error > READOUT_TOLERANCE:
        raise CacheMismatch(f'cached source readouts differ from their replay by {error:.3g}')
    return dict(decisions=len(mine), max_readout_error=error)


def timing(cache, name, seconds=None):
    """The seconds a pass took where it was computed (`timing-<name>.json`): written once, then read."""
    path = cache.directory / f'timing-{name}.json'
    if seconds is not None and not path.is_file():
        write_json(path, dict(seconds=round(seconds, 1)))
    return json.loads(path.read_text())['seconds'] if path.is_file() else None
