"""What an unroll reads, made ready ahead of the net.

`Inputs` holds one lane batch's net inputs on the device (one page-locked copy per tensor, not one
pageable copy per frame and tensor) and, from the host masks, what the net would otherwise ask the
device for at every frame: the candidate and pair extents and the deepest thinking depth.

`staged` prepares the lane batches of a stream a few ahead on a thread, so the device never waits
for a copy, and `Steps` runs one stream (one set of loader workers) through all the optimizer steps
of an epoch: the workers collate the next step's batches while this one trains. The batches and
their order are those of `Mixture.batches` over each step's own lane schedule.
"""
import queue
import threading
import time
from itertools import islice

import torch

import model4 as M
from recurrent_ppo4.episodes import lane_schedule
from recurrent_ppo4.forward import FRAME_INPUTS, WHOLE_UNROLL_BYTES, to_device
from trajectory_store4.collation import padded, padded_frame

from . import head as H

#: Where `encode_board`'s arguments stand among a frame's inputs.
BOARD_INPUTS = (*range(8), FRAME_INPUTS.index('entity_rules'))
#: Device bytes the batches waiting ahead may hold together; a stream of larger batches waits fewer deep.
STAGED_BYTES = 2 << 30


def unroll_k(batch):
    """`prepare_policy_targets`' thinking depth of every frame `[B, U]`: a decision the net answered
    with a recorded depth thinks that long, any other decision once, any other frame not at all."""
    decision, recorded = batch['is_decision'], batch['thinking_steps']
    return torch.where(decision, torch.where((batch['source_kind'] == 0) & (recorded > 0), recorded, 1), 0)


def input_bytes(batch):
    """Bytes of a lane batch's net inputs as the net reads them, padded."""
    return sum(batch.padded_bytes(name) for name in FRAME_INPUTS)


class Inputs:
    """One lane batch's net inputs, thinking depths and `step_valid`, on the device.

    `step(t)` gives frame t's; `hints[t]` is its `execution_hint` (candidate extent, pair extent,
    deepest K: what the net's own device branch computes, here from the host masks); `covered[t]`
    says whether any lane has a decision the move head covers. The batch is compact
    (`trajectory_store4.collation.Batch`): its wide arrays cross to the device as their rows and are
    padded there. A batch whose padded inputs exceed `WHOLE_UNROLL_BYTES` is padded frame by frame
    instead.
    """

    def __init__(self, batch, device):
        k = unroll_k(batch)
        self.batch, self.device = batch, device
        self.shape = tuple(k.shape)
        self.whole = (input_bytes(batch) + k.numel() * k.element_size() + batch['step_valid'].numel()
                      <= WHOLE_UNROLL_BYTES)
        self.cache = {}
        self.k, self.valid = self._move(k), self._move(batch['step_valid'])
        # The padded inputs `[lanes, unroll, ...]` on the device, where they fit whole.
        self.tensors = ([padded(batch, name, self._move, self.cache) for name in FRAME_INPUTS]
                        if self.whole else None)
        if self.whole:
            self.cache.clear()
        candidates, pairs = batch['cand_mask'].any(dim=0), batch['pair_mask'].any(dim=0)
        self.hints = []
        for t in range(k.shape[1]):
            c, p = torch.nonzero(candidates[t]), torch.nonzero(pairs[t])
            self.hints.append((int(c[-1, 0]) + 1 if c.numel() else 1, int(p[-1, 0]) + 1 if p.numel() else 1,
                               int(k[:, t].max())))
        decision = batch['is_decision'] & batch['step_valid']
        self.covered = [bool(H.covered(batch['head'][:, t], decision[:, t], batch['cand_mask'][:, t],
                                       batch['single_idx'][:, t]).any()) for t in range(k.shape[1])]

    def boards(self, net, rows):
        """Each frame's `(board, pad mask)`, the trunk run over up to `rows` frames at a time: as many
        frames of every lane as fit (`training4.execution.encode_boards`, from the tensors already on
        the device). Frames do not attend to each other, so only the batch axis is merged. None (the
        net encodes each frame itself) where fewer than two frames of every lane fit, or with a
        batch copied frame by frame."""
        lanes, unroll = self.shape
        chunk = rows // lanes
        if chunk < 2 or not self.whole:
            return None
        budget = getattr(net, 'board_token_budget', 0)
        if budget:
            chunk = max(1, min(chunk, budget // (lanes * (M.RECURRENT_SLOTS + self.tensors[0].shape[2]))))
        result = []
        for start in range(0, unroll, chunk):
            end = min(start + chunk, unroll)
            merged = [self.tensors[index][:, start:end] for index in BOARD_INPUTS]
            board, mask = net.encode_board(*(tensor.reshape(lanes * (end - start), *tensor.shape[2:])
                                             for tensor in merged))
            board = board.reshape(lanes, end - start, *board.shape[1:])
            mask = mask.reshape(lanes, end - start, *mask.shape[1:])
            result.extend((board[:, t], mask[:, t]) for t in range(end - start))
        return result

    def _move(self, tensor):
        return to_device(tensor, self.device)

    def step(self, t):
        """Frame t's net inputs, its K and its `step_valid`."""
        if self.whole:
            values = [tensor[:, t].contiguous() for tensor in self.tensors]
        else:
            values = [padded_frame(self.batch, name, t, self._move, self.cache) for name in FRAME_INPUTS]
        return values, self.k[:, t].contiguous(), self.valid[:, t].contiguous()


class Ahead:
    """`make(item)` for each item of `source`, in order, up to `depth` made before they are asked for.

    The first item is taken on the calling thread (a loader forks its workers there); a thread
    takes and makes the rest, and closes `source` itself before the end or its error is handed
    over, so nothing of the stream is alive once the last item is out or `close` returns.
    """

    def __init__(self, source, make, depth):
        self.source, self.make = iter(source), make
        self.queue = queue.Queue(max(1, depth))
        self.stopped = threading.Event()
        self.finished = False
        #: Seconds the reader has waited for a batch not yet made (`--bench-steps` reports it).
        self.waited = 0.
        try:
            first = (next(self.source),)
        except StopIteration:
            first = ()
        self.thread = threading.Thread(target=self._run, args=(first,), name='critic5-ahead', daemon=True)
        self.thread.start()

    def _put(self, entry):
        while not self.stopped.is_set():
            try:
                self.queue.put(entry, timeout=.05)
                return True
            except queue.Full:
                pass
        return False

    def _run(self, first):
        outcome = ('end', None)
        try:
            if first and self._put(('item', self.make(first[0]))):
                for item in self.source:
                    if not self._put(('item', self.make(item))):
                        break
        except BaseException as error:  # handed to the reader
            outcome = ('error', error)
        finally:
            try:
                close = getattr(self.source, 'close', None)
                if close is not None:
                    close()
            except BaseException as error:
                if outcome[0] == 'end':
                    outcome = ('error', error)
            self._put(outcome)

    def __iter__(self):
        return self

    def __next__(self):
        if self.finished:
            raise StopIteration
        began = time.monotonic()
        kind, value = self.queue.get()
        self.waited += time.monotonic() - began
        if kind == 'item':
            return value
        self.finished = True
        self.thread.join()
        if kind == 'error':
            raise value
        raise StopIteration

    def close(self):
        self.finished = True
        self.stopped.set()
        self.thread.join()
        while True:
            try:
                self.queue.get_nowait()
            except queue.Empty:
                return


class _Plain:
    """`staged` without a thread: each batch's inputs are made when it is asked for."""

    def __init__(self, batches, device):
        self.batches, self.device = iter(batches), device

    def __iter__(self):
        return self

    def __next__(self):
        indices, batch = next(self.batches)
        return indices, batch, Inputs(batch, self.device)

    def close(self):
        close = getattr(self.batches, 'close', None)
        if close is not None:
            close()


def staged(batches, device, depth=0):
    """`(indices, batch, Inputs)` for each `(indices, batch)` of `batches`, in order; with `depth` > 0
    up to that many are on the device before the reader asks (fewer where they would hold more than
    `STAGED_BYTES`). The result is closed (`close()`) by whoever stops reading early."""
    if depth < 1:
        return _Plain(batches, device)
    limit = [None]

    def make(item):
        indices, batch = item
        return indices, batch, Inputs(batch, device)

    def bounded(source):
        # The first batch sizes the queue: batches of one stream differ only by their trimmed padding.
        for item in source:
            if limit[0] is None:
                limit[0] = max(1, min(depth, STAGED_BYTES // max(1, input_bytes(item[1]))))
            yield item

    source = bounded(batches)
    first = next(source, None)
    if first is None:
        return _Plain(iter(()), device)

    def chain():
        try:
            yield first
            yield from source
        finally:
            source.close()
            close = getattr(batches, 'close', None)
            if close is not None:
                close()

    return Ahead(chain(), make, limit[0])


class Steps:
    """The lane batches of the optimizer steps `groups`, from one stream. A group is its parts, each
    `(whole histories, lanes)` (`fit.step_parts`); `next_step()` gives the next group's
    `(indices, batch, Inputs)` part by part, the same batches in the same order as
    `mixture.batches(lane_schedule(histories, lanes))` gives each part alone."""

    def __init__(self, mixture, groups, device, depth):
        self.schedules = [[lane_schedule(histories, lanes) for histories, lanes in group] for group in groups]
        self.stream = staged(mixture.batches([batch for group in self.schedules for schedule in group
                                              for batch in schedule]), device, depth)
        self.step = 0

    def next_step(self):
        """The next group's parts, to be read in order."""
        counts = [len(schedule) for schedule in self.schedules[self.step]]
        self.step += 1
        return [islice(self.stream, count) for count in counts]

    def close(self):
        self.stream.close()
