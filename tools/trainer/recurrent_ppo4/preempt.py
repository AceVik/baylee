"""A stop request (SIGTERM: a GCP preemption, a shutdown, the kernel) turned into `Preempted` at a
safe point, so the trainer saves what it finished and exits with `EXIT_PREEMPTED`.

Outside a `critical()` section the handler raises at once: the work in flight (a step's forward and
backward, a pass's batch) is lost, never half applied. Inside one (an optimizer step and its
bookkeeping, a checkpoint or journal write) it only records the request; the section raises when it
closes. `Preempted` is a `BaseException`, so `except Exception` never swallows it.
"""
from __future__ import annotations

import signal
from contextlib import contextmanager

#: The trainer's exit code after a stop request it saved for (sysexits EX_TEMPFAIL).
EXIT_PREEMPTED = 75


class Preempted(BaseException):
    """A stop request reached a safe point."""


_state = dict(requested=False, depth=0, installed=False)


def _handler(signum, _frame):
    # once: a second signal (the guest's shutdown after a forwarded preemption notice) must not cut the save short
    first = not _state['requested']
    _state['requested'] = True
    if first and _state['depth'] == 0:
        raise Preempted(f'signal {signum}')


def install(signals=(signal.SIGTERM,)) -> None:
    """Route `signals` to `Preempted` (main thread only); a request of an earlier run is forgotten."""
    reset()
    for number in signals:
        signal.signal(number, _handler)
    _state['installed'] = True


def requested() -> bool:
    return _state['requested']


def reset() -> None:
    """Forget a request (tests)."""
    _state.update(requested=False, depth=0)


def request() -> None:
    """As the signal would (tests): raise unless inside a critical section."""
    _handler(signal.SIGTERM, None)


def check() -> None:
    """Raise a recorded request outside a critical section."""
    if _state['requested'] and _state['depth'] == 0:
        raise Preempted('stop requested')


@contextmanager
def critical():
    """A section a stop request does not interrupt; a request made inside it is raised as it closes
    (unless another exception already leaves it)."""
    _state['depth'] += 1
    try:
        yield
    except BaseException:
        _state['depth'] -= 1
        raise
    _state['depth'] -= 1
    check()
