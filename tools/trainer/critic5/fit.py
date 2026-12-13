"""The critic's forward, exactly as `prepare_policy_targets(critic=...)` reads it, and its training.

A lane plays whole histories one after another (`lane_schedule`); the memory starts at zero with
each history and crosses each unroll boundary as a value, not a graph (truncated BPTT). A step's
loss (`head`, `pilots`): the seat-distribution cross-entropy of the value, weighted by set, over its
frames, plus the played move's binary cross-entropy at covered decisions. Pilot-class offsets and
the per-dataset domain intercept shift the logits in training only.
"""
from dataclasses import dataclass, field

import numpy as np
import torch

import dataset4 as D
import model4 as M
from recurrent_ppo4.episodes import lane_schedule

from . import condition as Cond
from . import head as H
from .data import DECISION
from .feed import Inputs, staged
from .pilots import HOUSE

EPS = 1e-6
FP32, BF16, TF32 = 'fp32', 'bf16', 'tf32'
#: Lanes of a step's histories with a very long menu (`step_parts`).
LONG_MENU_LANES = 2
PRECISIONS = (FP32, BF16, TF32)


def critic_mode(precision):
    """What a net's `critic_precision` is for a `--precision`: tf32 is the float32 forward (no autocast) with TF32 matrix products."""
    return FP32 if precision == TF32 else precision


def uses_tf32(precision):
    """Whether float32 matrix products may use TF32 under `--precision` (bf16 allows it for what stays float32 beside the autocast)."""
    return precision in (BF16, TF32)


def frame_k(batch, t, device):
    """`prepare_policy_targets`' thinking depth: a decision the net answered with a recorded depth
    thinks that long, any other decision once, any other frame not at all."""
    decision = batch['is_decision'][:, t].to(device)
    recorded = batch['thinking_steps'][:, t].to(device)
    source = batch['source_kind'][:, t].to(device) == 0
    return torch.where(decision, torch.where(source & (recorded > 0), recorded, 1), 0)


@dataclass
class Outputs:
    """One lane batch's readings: values `[B, U]`, seat win logits `[B, U, 8]` and, with an advantage
    head, its logit per candidate at each step (`[B, c_len]`, the menu trimmed as the net trims it;
    None at a step where no lane has a covered decision)."""
    values: torch.Tensor
    seat_logits: torch.Tensor
    advantage: list = field(default_factory=list)
    #: With an endgame head: its logit per frame `[B, U]`.
    endgame: object = None


def critic_outputs(net, batch, memory, device, adv_head=None, force=None, inputs=None, condition=None, endgame=None):
    """`(Outputs, memory after)` of one lane batch from `memory`. Without `adv_head` the policy heads
    stay off: only the memory and the value are read. With it the candidate tokens are read too
    (the pointer head's logits are computed and dropped) at the steps with a covered decision and
    at those `force` (a `[B, U]` bool array) marks. `inputs` are the batch's `feed.Inputs` where a
    stream made them ahead. A net marked `critic_board_rows = N` has its trunk read up to N frames
    at a time, several of every lane (`Inputs.boards`); the memory and the thinking still go frame by frame. A net
    marked `critic_precision = 'bf16'` runs its forward (and the advantage head's) under bfloat16
    autocast; the memory carried on, the readings and so every loss stay float32, as the weights do.
    `condition` (`condition.Condition.vector`'s `[B, d]`) is added to the seats' summaries entering the
    value readout; `endgame` (a module over the state embedding) reads one logit per frame."""
    bf16 = getattr(net, 'critic_precision', FP32) == BF16
    kind = torch.device(device).type
    rows = getattr(net, 'critic_board_rows', 0)
    net.clear_structure()
    net.prepare_structure((batch.frame_refs('entity_rules'), batch.frame_refs('cand_rules')))
    inputs = Inputs(batch, device) if inputs is None else inputs
    values, seats, advantage, ends = [], [], [], []
    heads = (False,) * 4 if adv_head is None else (True, False, False, False)
    injection = None
    if condition is not None:
        injection = Cond.install(net)
        injection.vector = condition
    with torch.autocast(kind, dtype=torch.bfloat16, enabled=bf16):
        boards = inputs.boards(net, rows)
    for t in range(batch['step_valid'].shape[1]):
        frame, k, valid = inputs.step(t)
        # The candidate path runs only at steps where some lane has a covered decision.
        wanted = adv_head is not None and (inputs.covered[t] or (force is not None and bool(force[:, t].any())))
        readouts = {} if (wanted or endgame is not None) else None
        with torch.autocast(kind, dtype=torch.bfloat16, enabled=bf16):
            output = net.forward_with_seat_logits(*frame, memory, k, execution_hint=inputs.hints[t],
                                                  encoded_board=None if boards is None else boards[t],
                                                  policy_heads=heads if wanted else (False,) * 4, readouts=readouts)
            read = adv_head(readouts['candidate_hidden'], readouts['g_ref']).float() if wanted else None
            if endgame is not None:
                ends.append(endgame(readouts['g_ref']).float().squeeze(-1))
        memory = torch.where(valid[:, None, None], output[0].float(), memory)
        values.append(output[4].float())
        seats.append(output[5].float())
        if adv_head is not None:
            advantage.append(read)
    if injection is not None:
        injection.vector = None
    return Outputs(torch.stack(values, 1), torch.stack(seats, 1), advantage,
                   torch.stack(ends, 1) if endgame is not None else None), memory


def critic_values(net, batch, memory, device):
    """Values `[lanes, unroll]` of one lane batch from `memory`, and the memory after it."""
    outputs, memory = critic_outputs(net, batch, memory, device)
    return outputs.values, memory


def unrolled(net, mixture, histories, prefixes, device, lanes, adv_head=None, force=None, chunks=None, prefetch=0,
             condition=None, endgame=None):
    """`(indices, batch, outputs)` for each lane batch of `histories`, in order. The caller takes
    any gradient before the next batch: the rule cache is cleared after each. `force(indices, batch)`
    returns the `[B, U]` frames whose candidates must be read whatever they are. `chunks` are the
    histories' `(indices, batch, Inputs)` from a stream that runs on (`feed.Steps`); without them
    this pass has its own stream, `prefetch` batches ahead on the device. `condition(indices)` gives a lane
    batch's `[B, d]` condition vector (see `critic_outputs`), `endgame` the endgame head."""
    memory = previous = None
    own = chunks is None
    if own:
        chunks = staged(mixture.batches(lane_schedule(histories, lanes)), device, prefetch)
    try:
        for indices, batch, inputs in chunks:
            if memory is None:
                memory = torch.zeros(len(indices), M.RECURRENT_SLOTS, net.cfg.d_model, device=device)
                previous = [None] * len(indices)
            reset = []
            for lane, index in enumerate(indices):
                prefix = () if index < 0 else prefixes[index]
                if prefix and previous[lane] != prefix[-1]:
                    raise ValueError('Critic lane is not a contiguous history')
                reset.append(not prefix)
                previous[lane] = index if index >= 0 else None
            memory = torch.where(torch.tensor(reset, device=device)[:, None, None],
                                 torch.zeros_like(memory), memory.detach())
            outputs, memory = critic_outputs(net, batch, memory, device, adv_head,
                                              None if force is None else force(indices, batch), inputs,
                                              None if condition is None else condition(indices), endgame)
            yield indices, batch, outputs
            net.clear_structure()
    finally:
        net.clear_structure()
        if own:
            chunks.close()


@dataclass
class Heads:
    """What trains beside the net: the domain intercepts, the pilot offsets and the advantage head."""
    domain: torch.nn.Parameter
    pilots: object
    adv: object = None
    #: `condition.Condition` and the endgame head (a `Linear(d, 1)`), where the run has them.
    condition: object = None
    endgame: object = None

    def parameters(self):
        yield self.domain
        yield from self.pilots.parameters()
        if self.adv is not None:
            yield from self.adv.parameters()
        if self.condition is not None:
            yield from self.condition.parameters()
        if self.endgame is not None:
            yield from self.endgame.parameters()

    def offsets(self, domain, own, opponent):
        """`(value, move)` logit offsets `[B]` of lanes: the domain's intercept (domain 0 has none) on
        both, plus the pilot tables'."""
        pilot_value, pilot_move = self.pilots.offsets(own, opponent)
        intercept = self.domain[domain] * (domain > 0)
        return pilot_value + intercept, pilot_move + intercept


def domain_value(value, domain, offsets):
    """The value a frame is fitted with: in domain 0 the head's own; in another, the head's logit
    moved by that domain's intercept (base rates differ by who sits opposite). Only training sees
    intercepts; the saved critic is the head alone, calibrated for domain 0."""
    if offsets is None or not bool((domain > 0).any()):
        return value
    shifted = torch.sigmoid(torch.logit(value.clamp(EPS, 1 - EPS)) + offsets[domain])
    return torch.where(domain > 0, shifted, value)


NAMED_FORMATS = ('standard', 'highlander', 'commander')
# Fable plan 6, section 2: the weight of a history by who sat its seat (times its set's weight).
PLAN_PILOT_WEIGHTS = 'baylee=1.0,llm=0.5,human=0.5,house=0.3,unknown=0.5'


def parse_pilot_weights(text):
    """`house=0.3,llm=0.5,...` (or `plan`) to a dict from a class or the `llm` family to a weight; a
    class the text does not name keeps weight 1."""
    if text == 'plan':
        text = PLAN_PILOT_WEIGHTS
    found = {}
    for item in filter(None, (part.strip() for part in text.split(','))):
        name, _, value = item.partition('=')
        name = name.strip()
        if not value or not (name in ('baylee', 'house', 'human', 'unknown', 'mixed', 'llm') or (name.startswith('llm:') and '@' in name[4:] and name[4:].partition('@')[0] and name[4:].partition('@')[2])):
            raise ValueError(f'--pilot-weight {item!r}: NAME=WEIGHT with NAME one of baylee, house, human, unknown, '
                             f'mixed, llm or llm:MODEL@EFFORT')
        found[name] = float(value)
        if not found[name] >= 0:
            raise ValueError(f'--pilot-weight {item!r}: a weight is not negative')
    return found


def pilot_weight(weights, name):
    """The weight of pilot class `name`: its own entry, else its family's (`llm`), else 1."""
    if name in weights:
        return weights[name]
    return weights.get('llm', 1.) if name.startswith('llm:') else 1.


def format_factors(sums, named=NAMED_FORMATS):
    """Factor per format that gives each named format a third of the weight total: `sums` maps a
    format to its weight sum. Formats outside `named` (custom, unknown) share what is left in
    proportion; with fewer than three named formats present and nothing else, they split it evenly.
    Empty (no change) without a named format."""
    present = [name for name in named if sums.get(name, 0.) > 0]
    total = sum(sums.values())
    if not present or total <= 0:
        return {}
    rest = [name for name, value in sums.items() if name not in named and value > 0]
    named_share = 1 / 3 if rest else 1 / len(present)
    factors = {name: named_share * total / sums[name] for name in present}
    if rest:
        left = max(0., 1 - len(present) / 3)
        other = sum(sums[name] for name in rest)
        for name in rest:
            factors[name] = (left * total / other) if left > 0 else 0.
    return factors


class LaneWeights:
    """Each global segment's set weight, domain, pilot classes, seat, siblings' outcomes and
    decision count. `pilot_weights` (`parse_pilot_weights`) scales a history by its seat's class, and
    `balance_formats` makes each named format a third of the total training weight (by decisions)."""

    def __init__(self, mixture, vocabulary, pilot_weights=None, balance_formats=False):
        n = len(mixture)
        self.vocabulary = vocabulary
        self.weight = np.zeros(n, dtype=np.float32)
        self.domain = np.zeros(n, dtype=np.int64)
        self.own = np.zeros(n, dtype=np.int64)
        self.opponent = np.zeros(n, dtype=np.int64)
        self.seat = np.zeros(n, dtype=np.int64)
        self.siblings = np.full((n, M.MAX_SEATS), np.nan, dtype=np.float32)
        self.decisions = np.zeros(n, dtype=np.int64)
        # The condition table rows (`condition`) of each segment, and the turn its game ended on (NaN
        # where unknown: `read_end_turns` fills it, a game cut at a replay divergence stays NaN).
        self.opp_cond = np.zeros(n, dtype=np.int64)
        self.mode_cond = np.zeros(n, dtype=np.int64)
        self.end_turn = np.full(n, np.nan, dtype=np.float32)
        self.cut_first = set()
        for number, part in enumerate(mixture.parts):
            start, end = mixture.offsets[number], mixture.offsets[number + 1]
            self.weight[start:end] = part.spec.weight
            self.domain[start:end] = part.spec.domain
            flags = np.asarray(part.dataset.store.index['flags'])
            conditions = part.conditions or [('unknown', 'unknown')] * len(part.histories)
            cut = part.cut or [False] * len(part.histories)
            for history, game, seat, (own, opponent), (opp_label, mode), is_cut in zip(
                    mixture.histories(number), part.games, part.seats, part.classes, conditions, cut):
                known = part.outcomes.get(game, {})
                if is_cut:
                    self.cut_first.add(history[0])
                for segment in history:
                    self.opp_cond[segment] = Cond.OPPONENTS.index(opp_label)
                    self.mode_cond[segment] = Cond.MODES.index(mode)
                    self.own[segment], self.opponent[segment] = vocabulary.index(own), vocabulary.index(opponent)
                    self.seat[segment] = seat
                    for other, outcome in known.items():
                        self.siblings[segment, other] = outcome
                    rows = part.dataset.segments[segment - start]
                    self.decisions[segment] = int(((flags[rows] & DECISION) != 0).sum())
                    if pilot_weights:
                        self.weight[segment] *= pilot_weight(pilot_weights, own)
        self.format_factor = {}
        if balance_formats:
            from .data import TRAIN
            sums = {}
            for number, part in enumerate(mixture.parts):
                for history, game, split in zip(mixture.histories(number), part.games, part.splits):
                    if split == TRAIN:
                        name = part.formats.get(game, 'unknown')
                        sums[name] = sums.get(name, 0.) + self.history_decisions(history)
            self.format_factor = format_factors(sums)
            for number, part in enumerate(mixture.parts):
                for history, game in zip(mixture.histories(number), part.games):
                    factor = self.format_factor.get(part.formats.get(game, 'unknown'), 1.)
                    for segment in history:
                        self.weight[segment] *= factor

    def lanes(self, indices, device):
        """The weight, domain, own and opponent class, seat and siblings' outcomes of each lane."""
        index = np.asarray(indices)
        real = index >= 0
        at = np.where(real, index, 0)
        take = lambda array, empty=0: torch.from_numpy(np.where(real.reshape((-1,) + (1,) * (array.ndim - 1)),
                                                                 array[at], empty)).to(device)
        return dict(weight=take(self.weight), domain=take(self.domain), own=take(self.own),
                    opponent=take(self.opponent), seat=take(self.seat), siblings=take(self.siblings, np.nan),
                    end_turn=take(self.end_turn, np.nan))

    def ensure_end_turns(self, mixture, histories):
        """The turn each of `histories`' games ended on, from the last frame's header (the BST4 header's
        turn), where it is not yet read; a history of a game cut at a replay divergence has none."""
        for history in histories:
            if not np.isnan(self.end_turn[history[0]]) or history[0] in self.cut_first:
                continue
            part = mixture.part_of(history[-1])
            dataset = mixture.parts[part].dataset
            row = int(dataset.segments[history[-1] - mixture.offsets[part]][-1])
            turn = D.BST4_HDR.unpack_from(dataset.store.read_raw(row))[5]
            for segment in history:
                self.end_turn[segment] = turn

    def condition_vector(self, heads, indices, device):
        """The `[B, d]` condition vector of a lane batch's histories (an exhausted lane: the first row)."""
        index = np.maximum(np.asarray(indices), 0)
        opponent = torch.from_numpy(self.opp_cond[index]).to(device)
        mode = torch.from_numpy(self.mode_cond[index]).to(device)
        return heads.condition.vector(opponent, mode)

    def history(self, history):
        return float(self.weight[history[0]])

    def history_decisions(self, history):
        return float(self.weight[history[0]]) * int(sum(self.decisions[segment] for segment in history))


def relative_outcomes(siblings, seat, seat_feat):
    """Each seat's side utility `[B, U, 8]` in the frame's relative seat order, NaN where unknown.
    `siblings` `[B, 8]` is absolute (the game's other histories); relative seat `k` of a viewer in
    seat `s` among `n` present seats is absolute `(s + k) mod n`."""
    present = (seat_feat[..., M.SEAT_FEAT_PRESENT] > .5)
    n = present.sum(-1).clamp_min(1)                                       # [B, U]
    relative = torch.arange(M.MAX_SEATS, device=seat_feat.device)
    absolute = (seat[:, None, None] + relative[None, None]) % n[..., None]  # [B, U, 8]
    taken = torch.gather(siblings[:, None].expand(-1, seat_feat.shape[1], -1), 2, absolute)
    return torch.where(present, taken, torch.full_like(taken, float('nan')))


@dataclass
class Settings:
    move_weight: float = 1.
    search: object = None
    search_weight: float = 1.
    #: Weight of the endgame head's loss (0: no such head trains) and the last step's readings of it.
    endgame_weight: float = 0.
    last: dict = field(default_factory=dict)


def lane_losses(outputs, batch, info, heads, device, settings, mixture=None, indices=None):
    """The sums of one lane batch: `(value cross-entropy, move cross-entropy, pairwise, usable frames,
    covered frames)`, each a weighted sum over its valid frames (set weight times frame)."""
    valid = batch['step_valid'].to(device)
    outcome = batch['outcome'].to(device).float()
    seat_feat = batch['seat_feat'].to(device).float()
    weight = info['weight'][:, None]
    shift_value, shift_move = heads.offsets(info['domain'], info['own'], info['opponent'])
    other = relative_outcomes(info['siblings'], info['seat'], seat_feat)
    ce, usable = H.seat_cross_entropy(outputs.seat_logits, seat_feat, outcome, shift_value[:, None].expand_as(outcome),
                                      other)
    value = (weight * ce * (valid & usable)).sum()
    move = pairwise = zero = value.new_zeros(())
    covered = zero
    if heads.adv is not None:
        house = info['own'] == heads.pilots.vocabulary.find(HOUSE)
        for t, advantage in enumerate(outputs.advantage):
            if advantage is None:
                continue
            c_len = advantage.shape[1]
            menu = batch['cand_mask'][:, t, :c_len].to(device)
            single = batch['single_idx'][:, t].to(device)
            choice = H.covered(batch['head'][:, t].to(device), batch['is_decision'][:, t].to(device), menu, single)
            usable_t = H.side_logit(outputs.seat_logits[:, t], seat_feat[:, t])[1]
            choice = choice & valid[:, t] & usable_t & ~house
            base = H.side_logit(outputs.seat_logits[:, t], seat_feat[:, t])[0]
            q = H.move_logits(base, advantage, shift_move)
            move = move + (info['weight'] * H.played_move_loss(q, single, outcome[:, t]) * choice).sum()
            covered = covered + (info['weight'] * choice).sum()
            if settings.search is not None:
                pairwise = pairwise + settings.search.loss(mixture, indices, t, q, menu, valid[:, t] & ~house, device)
    return value, move, pairwise, (weight * (valid & usable)).sum(), covered


#: The endgame label: the game ends within this many turn cycles (one turn of each present seat).
ENDGAME_CYCLES = 2
#: `global_feat[..., 0]`'s unit: one game turn is `TURN_UNIT` of it (the encoder gives turn / 20; measured on
#: pack a100e: frames of one game step by 0.05, the header's end turn is 22 where the feature stops at 1.1).
TURN_UNIT = .05


def endgame_labels(batch, info, device):
    """`(label, usable)` `[B, U]` of the endgame head: a frame's label is 1 where its game ends within
    `ENDGAME_CYCLES` cycles of turns (that many turns of each present seat) and 0 otherwise; a frame of a
    game without a known end (`info['end_turn']` NaN: cut at a replay divergence, or unread) is not usable."""
    turn = batch['global_feat'][..., 0].to(device).float()
    present = (batch['seat_feat'].to(device).float()[..., M.SEAT_FEAT_PRESENT] > .5).sum(-1).clamp_min(1)
    left = info['end_turn'][:, None] - turn / TURN_UNIT
    return (left <= ENDGAME_CYCLES * present).float(), torch.isfinite(left)


def endgame_loss(outputs, batch, info, device):
    """`(sum, frames)`: the weighted binary cross-entropy of the endgame head over its usable valid frames."""
    label, usable = endgame_labels(batch, info, device)
    valid = batch['step_valid'].to(device) & usable
    ce = torch.nn.functional.binary_cross_entropy_with_logits(outputs.endgame, label, reduction='none')
    weight = info['weight'][:, None] * valid
    return (ce * weight).sum(), weight.sum()


def step_parts(group, lanes, long=frozenset()):
    """How a step's histories go through the net: `(histories, lanes)` parts, read one after another.
    The histories with a very long menu (those whose first segment is in `long`) go in
    `LONG_MENU_LANES` lanes apart from the others: a lane batch pads every frame to its longest menu,
    so with many lanes one such frame takes the device's memory. The step's loss is a sum over its
    histories either way."""
    others = [history for history in group if history[0] not in long]
    apart = [history for history in group if history[0] in long]
    return [(histories, width) for histories, width in ((others, lanes), (apart, min(lanes, LONG_MENU_LANES)))
            if histories]


def group_step(net, heads, optimizer, parameters, mixture, group, prefixes, device, lanes, weights, settings=None,
               chunks=None, parts=None):
    """One optimizer step over the complete histories of `group`. Returns the step's weighted value
    loss, move loss and pairwise loss (the means over their frames) and the gradient norm before
    clipping. `parts` (`step_parts`, default the whole group in `lanes`) say in which lane batches
    the histories go; `chunks` are each part's lane batches from a stream over several steps
    (`feed.Steps.next_step`)."""
    settings = settings or Settings()
    parts = [(group, lanes)] if parts is None else parts
    if sorted(history[0] for histories, _ in parts for history in histories) != sorted(history[0] for history in group):
        raise ValueError('A critic step\'s parts are not its histories')
    if heads.endgame is not None:
        weights.ensure_end_turns(mixture, group)
    total_weight = sum(weights.history(history) * mixture.frames(history) for history in group)
    total_decisions = sum(weights.history_decisions(history) for history in group)
    if not total_weight:
        raise ValueError('Empty critic step')
    optimizer.zero_grad(set_to_none=True)
    sums = np.zeros(3)
    ends = np.zeros(2)
    condition = None if heads.condition is None else (lambda indices: weights.condition_vector(heads, indices, device))
    for number, (histories, width) in enumerate(parts):
        for indices, batch, outputs in unrolled(net, mixture, histories, prefixes, device, width, heads.adv,
                                                chunks=None if chunks is None else chunks[number],
                                                condition=condition, endgame=heads.endgame):
            info = weights.lanes(indices, device)
            value, move, pairwise, _, _ = lane_losses(outputs, batch, info, heads, device, settings, mixture, indices)
            loss = value / total_weight
            if heads.adv is not None and total_decisions:
                loss = loss + settings.move_weight * move / total_decisions
                loss = loss + settings.search_weight * pairwise / total_decisions
            if heads.endgame is not None:
                end_sum, end_frames = endgame_loss(outputs, batch, info, device)
                loss = loss + settings.endgame_weight * end_sum / total_weight
                ends += [float(end_sum.detach()), float(end_frames.detach())]
            if not bool(torch.isfinite(loss)):
                raise FloatingPointError('Nonfinite critic loss')
            loss.backward()
            sums += [float(value.detach()), float(move.detach()), float(pairwise.detach())]
    if heads.endgame is not None:
        settings.last['endgame'] = ends[0] / max(ends[1], 1e-12)
    norm = torch.nn.utils.clip_grad_norm_(parameters, 1., error_if_nonfinite=True)
    optimizer.step()
    return (sums[0] / total_weight, sums[1] / max(total_decisions, 1e-12), sums[2] / max(total_decisions, 1e-12),
            float(norm))


@torch.no_grad()
def precision_gap(net, mixture, histories, prefixes, device, lanes, batches, adv_head=None, allow_tf32=None):
    """How far the bfloat16 forward reads from the float32 one, over the first `batches` lane
    batches of `histories`: each precision carries its own memory through them, so the gap is the
    one a whole history builds up. Per valid frame the absolute difference of the value and of the
    seat win logits of present seats (and, with `adv_head`, of the candidates' advantage logits):
    the largest and the mean. `allow_tf32(bool)` sets what `--precision` sets beside the autocast:
    off for the float32 reading, on for the bfloat16 one."""
    was = getattr(net, 'critic_precision', FP32)
    tf32 = torch.backends.cuda.matmul.allow_tf32
    chunks = staged(mixture.batches(lane_schedule(histories, lanes)[:batches]), device)
    memories, gaps = {}, dict(value=[], seat_logit=[], advantage=[])
    frames = 0
    try:
        for indices, batch, inputs in chunks:
            reset = torch.tensor([index < 0 or not prefixes[index] for index in indices], device=device)
            read = {}
            for precision in (FP32, BF16):
                net.critic_precision = precision
                if allow_tf32 is not None:
                    allow_tf32(precision == BF16)
                memory = memories.get(precision)
                if memory is None:
                    memory = torch.zeros(len(indices), M.RECURRENT_SLOTS, net.cfg.d_model, device=device)
                memory = torch.where(reset[:, None, None], torch.zeros_like(memory), memory)
                read[precision], memories[precision] = critic_outputs(net, batch, memory, device, adv_head,
                                                                      inputs=inputs)
            valid = batch['step_valid'].to(device)
            present = batch['seat_feat'].to(device)[..., M.SEAT_FEAT_PRESENT] > .5
            frames += int(valid.sum())
            gaps['value'].append((read[BF16].values - read[FP32].values).abs()[valid])
            gaps['seat_logit'].append((read[BF16].seat_logits - read[FP32].seat_logits).abs()[valid[..., None] & present])
            for t, (half, full) in enumerate(zip(read[BF16].advantage, read[FP32].advantage)):
                if full is not None:
                    menu = batch['cand_mask'][:, t, :full.shape[1]].to(device) & valid[:, t, None]
                    gaps['advantage'].append((half - full).abs()[menu])
    finally:
        net.critic_precision = was
        if allow_tf32 is not None:
            allow_tf32(tf32)
        net.clear_structure()
        chunks.close()
    report = dict(frames=frames, lane_batches=min(batches, len(lane_schedule(histories, lanes))))
    for name, parts in gaps.items():
        merged = torch.cat(parts) if parts else torch.zeros(0)
        report[name] = dict(count=int(merged.numel()),
                            abs_max=float(merged.max()) if merged.numel() else None,
                            abs_mean=float(merged.mean()) if merged.numel() else None)
    return report


COLUMNS = ('value', 'outcome', 'segment', 'step', 'certified')


@torch.no_grad()
def collect(net, mixture, histories, prefixes, device, lanes, contract=None, heads=None, weights=None, prefetch=0):
    """Every valid frame of `histories`: the head's value (no offset), the outcome, its place in
    its history (`position`, from 0) and the history's frames (`length`), and with `contract`
    whether it is a certified decision (`actor_mask`). None without histories.

    With `heads` and `weights` (the pilot classes) each frame also carries what the move head reads,
    where it has one: `decision`, `covered`, `forced`, the candidates' count `cands`, `q` (the
    played candidate's win probability without offsets; NaN where not covered), `rank` (the played
    candidate's place by the head, 0 the best), `value_offset` and `q_offset` (with its history's
    pilot offsets), `side_logit` and the `own`/`opponent` class indices."""
    if not histories:
        return None
    start, length = {}, {}
    for history in histories:
        total = mixture.frames(history)
        frames = 0
        for segment in history:
            start[segment], length[segment] = frames, total
            frames += mixture.segment_frames(segment)
    names = list(COLUMNS)
    move = heads is not None and heads.adv is not None
    extra = heads is not None and weights is not None
    if extra:
        names += ['decision', 'covered', 'forced', 'cands', 'q', 'rank', 'value_offset', 'q_offset', 'side_logit',
                  'own', 'opponent', 'seats']
    rows = {name: [] for name in names}
    net.eval()
    condition = None
    if heads is not None and heads.condition is not None and weights is not None:
        condition = lambda indices: weights.condition_vector(heads, indices, device)
    for indices, batch, outputs in unrolled(net, mixture, histories, prefixes, device, lanes,
                                            heads.adv if move else None, prefetch=prefetch, condition=condition):
        valid = batch['step_valid'].numpy()
        index = np.broadcast_to(np.asarray(indices)[:, None], valid.shape)
        step = np.broadcast_to(np.arange(valid.shape[1])[None], valid.shape)
        if contract is None:
            certified = np.zeros(valid.shape, dtype=bool)
        else:
            from policy_training4.targets import actor_mask
            certified = actor_mask(batch, contract).numpy()
        rows['value'].append(outputs.values.cpu().numpy()[valid])
        rows['outcome'].append(batch['outcome'].float().numpy()[valid])
        rows['segment'].append(index[valid])
        rows['step'].append(step[valid])
        rows['certified'].append(certified[valid])
        if extra:
            for name, array in move_columns(outputs, batch, weights.lanes(indices, device), heads, device).items():
                rows[name].append(array[valid])
    frames = {name: np.concatenate(rows[name]) for name in names}
    frames['position'] = np.array([start[int(s)] for s in frames['segment']], dtype=np.int64) + frames['step']
    frames['length'] = np.array([length[int(s)] for s in frames['segment']], dtype=np.int64)
    return frames


def move_columns(outputs, batch, info, heads, device):
    """The move head's per-frame readings of a lane batch `[B, U]` (see `collect`)."""
    valid = batch['step_valid'].to(device)
    seat_feat = batch['seat_feat'].to(device).float()
    shift_value, shift_move = heads.offsets(info['domain'], info['own'], info['opponent'])
    shape = valid.shape
    columns = {name: torch.zeros(shape, device=device) for name in ('q', 'rank', 'cands')}
    columns['q'].fill_(float('nan'))
    columns['rank'].fill_(-1.)
    columns['covered'] = torch.zeros(shape, dtype=torch.bool, device=device)
    decision = batch['is_decision'].to(device) & valid
    columns['decision'] = decision
    menu_all = batch['cand_mask'].to(device)
    columns['forced'] = H.forced(batch['head'].to(device), decision, menu_all)
    columns['cands'] = menu_all.sum(-1).float()
    side, usable = H.side_logit(outputs.seat_logits, seat_feat)
    columns['side_logit'] = side
    columns['value_offset'] = shift_value[:, None].expand(shape).float()
    columns['q_offset'] = shift_move[:, None].expand(shape).float()
    columns['own'] = info['own'][:, None].expand(shape).float()
    columns['opponent'] = info['opponent'][:, None].expand(shape).float()
    columns['seats'] = (seat_feat[..., M.SEAT_FEAT_PRESENT] > .5).sum(-1).float()
    for t, advantage in enumerate(outputs.advantage):
        if advantage is None:
            continue
        c_len = advantage.shape[1]
        menu = menu_all[:, t, :c_len]
        single = batch['single_idx'][:, t].to(device)
        choice = H.covered(batch['head'][:, t].to(device), decision[:, t], menu, single) & usable[:, t]
        columns['covered'][:, t] = choice
        chosen = torch.sigmoid(side[:, t] + advantage.gather(-1, single.clamp(0, c_len - 1)[:, None])[:, 0])
        columns['q'][:, t] = torch.where(choice, chosen, torch.full_like(chosen, float('nan')))
        scores = advantage.masked_fill(~menu, -1e9)
        best = scores.gather(-1, single.clamp(0, c_len - 1)[:, None])
        columns['rank'][:, t] = torch.where(choice, (scores > best).sum(-1).float(), torch.full_like(best[:, 0], -1.))
    return {name: value.cpu().numpy() for name, value in columns.items()}
