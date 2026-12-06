"""The gate report a critic must carry before PPO may bootstrap its values (`--gae-lambda` below 1).

`train_critic5 --report` writes it: `checkpoint_sha256` binds it to the critic checkpoint file and
`gates.drift` is the drift gate of Fable plan 6 (|mean V(t+1) - V(t)| per frame, by format and
phase). GAE with lambda below 1 reads the critic's value as the next state's worth, so a value that
drifts along a history would add a bias to every advantage.
"""
import hashlib
import json
from pathlib import Path


def read_gate_report(path, critic_sha256):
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
    return dict(path=str(path), sha256=hashlib.sha256(raw).hexdigest(),
                drift_max=drift.get('max_abs_mean_step'), drift_threshold=drift.get('threshold'))
