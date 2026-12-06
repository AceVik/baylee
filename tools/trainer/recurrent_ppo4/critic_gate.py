"""The gate report a critic must carry before PPO may bootstrap its values (`--gae-lambda` below 1).

`train_critic5 --report` writes it: `checkpoint_sha256` binds it to the critic checkpoint file and
`gates.drift` is the drift gate of Fable plan 6 (|mean V(t+1) - V(t)| per frame, by format and
phase). GAE with lambda below 1 reads the critic's value as the next state's worth, so a value that
drifts along a history would add a bias to every advantage.
"""
import hashlib
import json
from pathlib import Path


PROBE_RATIO = 2.   # Fable plan 6, gate 2: the halves' cosine must at least double with lambda below 1


def probe_cosine(path):
    """The all-parameter policy cosine of a `recurrent_ppo4 --gradient-probe` output (its last JSON line
    that carries a `gradient_probe`)."""
    found = None
    for line in Path(path).expanduser().read_text().splitlines():
        line = line.strip()
        if line.startswith('{'):
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if isinstance(row, dict) and 'gradient_probe' in row:
                found = row['gradient_probe']
    if found is None:
        raise ValueError(f'{path} holds no gradient_probe line')
    return float(found['policy_cosine']['all'])


def merge_probe(report_path, lambda1_path, low_path, ratio=PROBE_RATIO):
    """Write gate 2's gradient probe into the critic's gate report: the probe passes if the halves'
    cosine at lambda below 1 is positive and at least `ratio` times the cosine at lambda 1 (the same
    collection, the same critic). `gate2_passed` then needs the drift gate as well. Returns the verdict."""
    path = Path(report_path).expanduser()
    report = json.loads(path.read_text())
    one, low = probe_cosine(lambda1_path), probe_cosine(low_path)
    verdict = dict(cosine_lambda1=one, cosine_lambda_low=low, ratio=ratio, passed=bool(low > 0 and low >= ratio * one),
                   reading='the halves\' policy cosine must at least double with lambda below 1, else lambda stays 1',
                   lambda1_file=str(lambda1_path), lambda_low_file=str(low_path))
    report.setdefault('gates', {})['gradient_probe'] = verdict
    drift = (report['gates'].get('drift') or {}).get('passed') is True
    report['gate2_passed'] = bool(drift and verdict['passed'])
    path.write_text(json.dumps(report, indent=1, sort_keys=True))
    return verdict


def read_gate_report(path, critic_sha256, need_probe=True):
    """The report at `path` for the critic file with digest `critic_sha256`; ValueError unless it
    names that file and its drift gate passed (`passed` is exactly True: a gate that could not be
    read is no pass). Returns the report's digest and the drift figures for the PPO contract."""
    path = Path(path).expanduser()
    raw = path.read_bytes()
    report = json.loads(raw)
    if report.get('checkpoint_sha256') != critic_sha256:
        raise ValueError(f'{path} is not the gate report of this critic checkpoint '
                         f'(it names {report.get("checkpoint_sha256")}, the checkpoint is {critic_sha256})')
    drift = (report.get('gates') or {}).get('drift')
    if not isinstance(drift, dict) or drift.get('passed') is not True:
        raise ValueError(f'{path}: the critic did not pass the drift gate; GAE lambda stays 1')
    probe = (report.get('gates') or {}).get('gradient_probe')
    if need_probe and not (isinstance(probe, dict) and probe.get('passed') is True):
        raise ValueError(f'{path}: gate 2\'s gradient probe is missing or failed (cosine must at least double with '
                         f'lambda below 1; run --gradient-probe at both lambdas, then train_critic5 --merge-probe); '
                         f'GAE lambda stays 1')
    return dict(path=str(path), sha256=hashlib.sha256(raw).hexdigest(),
                drift_max=drift.get('max_abs_mean_step'), drift_threshold=drift.get('threshold'))
