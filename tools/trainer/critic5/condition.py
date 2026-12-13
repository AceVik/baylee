"""Kritiker 2, stage 1: what the game was played against and how, as a zero-initialised embedding.

The first critic's logit offsets by pilot class (`pilots`) live in training only; the saved head
reads every opponent alike. Here the opponents' class and the play mode are two embedding tables,
zero at the start, added to the seats' summaries that enter the value readout
(`PlayerNet4.seat_value_head`, whose first `d` inputs are a seat's summary and the last `d` the
global one). Zero tables leave every output as it was (`warm_start_gap` is the check); the tables
are the checkpoint's own (`critic5_heads['condition']`), so `load_policy` still reads its state dict
strictly. A reader that knows the opponents and the mode passes them in (`vector`); one that does
not can bake one class and mode into the readout's first bias (`bake`), which is the same function
for that class and needs no input.

The classes are a fixed list, so a block of a new class joins a running fit without a table
growing. A marker field names them where convert4 writes it (`pilot_levels`: a house level per seat;
`play_mode`: `argmax` or `sample`); without it the opponents' class is read from `seated_pilots`
(`house` has no level there) and the mode is `unknown`.
"""
import torch

from . import pilots as P

OPPONENTS = ('unknown', 'net', 'house', 'house:expert', 'house:steady', 'house:sharp', 'house:novice',
             'house:casual', 'house:seher', 'llm', 'human', 'mixed')
MODES = ('unknown', 'argmax', 'sample')
KIND = 'critic5_condition_v1'
HOUSE_LEVELS = ('expert', 'steady', 'sharp', 'novice', 'casual', 'seher')


def opponent_label(opponent, level=None):
    """The table row name of a history's opponents: the pilot class `opponent` (see `pilots`), with
    the house's `level` where a marker names it."""
    if opponent == P.BAYLEE:
        return 'net'
    if opponent == P.HOUSE:
        return f'house:{level}' if level in HOUSE_LEVELS else 'house'
    if opponent.startswith('llm:'):
        return 'llm'
    return opponent if opponent in ('human', 'mixed') else 'unknown'


def mode_label(mode):
    """`argmax`, `sample`, else `unknown`."""
    return mode if mode in ('argmax', 'sample') else 'unknown'


def seat_level(levels, seat):
    """The house level the opponents of `seat` share, where a marker's `pilot_levels` (a level or
    null per seat) names one for all of them, else None."""
    if not isinstance(levels, list):
        return None
    others = {level for number, level in enumerate(levels) if number != seat and level}
    return others.pop() if len(others) == 1 else None


class Condition(torch.nn.Module):
    """Two zero-initialised tables of `width` and the vector a history's opponents and mode select."""

    def __init__(self, width):
        super().__init__()
        self.width = width
        self.opponent = torch.nn.Embedding(len(OPPONENTS), width)
        self.mode = torch.nn.Embedding(len(MODES), width)
        torch.nn.init.zeros_(self.opponent.weight)
        torch.nn.init.zeros_(self.mode.weight)

    def vector(self, opponent, mode):
        """`[B, width]` for index tensors `opponent` and `mode` `[B]`."""
        return self.opponent(opponent) + self.mode(mode)

    def state(self):
        return dict(kind=KIND, width=self.width, opponents=list(OPPONENTS), modes=list(MODES),
                    tables={name: value.detach().cpu() for name, value in self.state_dict().items()})

    def load(self, state):
        if state.get('kind') != KIND or state['opponents'] != list(OPPONENTS) or state['modes'] != list(MODES):
            raise ValueError('A condition of other classes than this trainer\'s')
        self.load_state_dict(state['tables'])


class Injection:
    """A forward pre-hook on the net's `seat_value_head`: while a lane batch's `vector` is set, it is
    added to every seat's summary half of the readout input. Without a vector the net is untouched."""

    def __init__(self, net):
        self.net, self.vector = net, None
        self.width = net.cfg.d_model
        self.handle = net.seat_value_head.register_forward_pre_hook(self._hook)

    def _hook(self, module, inputs):
        if self.vector is None:
            return None
        features = inputs[0]
        shift = self.vector.to(features.dtype)[:, None, :]
        return (torch.cat([features[..., :self.width] + shift, features[..., self.width:]], dim=-1),)

    def remove(self):
        self.handle.remove()


def install(net):
    """The injection of `net`, made once and kept on it (`net.condition_injection`)."""
    found = getattr(net, 'condition_injection', None)
    if found is None:
        found = net.condition_injection = Injection(net)
    return found


def bake(net, vector):
    """Add `vector` `[d]` into the readout's first bias: for a net read without the hook, the same
    values as the hook gives with that vector on every frame (the first layer is linear)."""
    first = net.seat_value_head[0]
    with torch.no_grad():
        first.bias.add_(first.weight[:, :net.cfg.d_model].to(vector.dtype) @ vector)


@torch.no_grad()
def bake_state(state, vector, width):
    """`state` (a state dict) with `vector` baked into `seat_value_head.0.bias`, as `bake` does a net."""
    state = dict(state)
    weight, bias = state['seat_value_head.0.weight'], state['seat_value_head.0.bias']
    state['seat_value_head.0.bias'] = bias + weight[:, :width].to(vector.dtype) @ vector.to(weight.device)
    return state


@torch.no_grad()
def warm_start_gap(run, condition, probe):
    """How far the conditioned net's outputs lie from the plain net's. `run(vector)` returns the
    outputs `[B, U]` of one lane batch with `vector` (None: no hook) on the injection; `probe` is a
    pair of index tensors `(opponent, mode)` that select a non-trivial row of each table. Returns
    `(gap with the zero tables, gap with a table made non-zero)`: the first is the warm-start check
    (it must be below 1e-5 on CPU), the second shows that the injection reaches the output (it must
    be above zero)."""
    plain = run(None)
    zero = (run(condition.vector(*probe)) - plain).abs().max().item()
    saved = {name: value.clone() for name, value in condition.state_dict().items()}
    try:
        for table in condition.parameters():
            table.add_(.5)
        moved = (run(condition.vector(*probe)) - plain).abs().max().item()
    finally:
        condition.load_state_dict(saved)
    return zero, moved
