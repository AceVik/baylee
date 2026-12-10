"""A learning rate of its own for the input columns Encoder 11 added.

The warm start (`model5.warmstart_encoder11`) zero-initialises the appended
columns of `entity_proj.0.weight` and `cand_proj.0.weight`. At the run's
learning rate they barely move in a short run. They are slices of a larger
parameter, so the optimizer cannot take them as a group by itself: this keeps
a carrier parameter per slice in an AdamW group of its own. Around each
`optimizer.step()` a hook copies the slice and its gradient into the carrier
and writes the updated carrier back, so the slice learns at `--new-columns-lr`
with its own Adam moments while the rest of the weight, and every other
parameter, is untouched. The carriers hold nothing between steps (they are
refilled from the weight), so a rolled-back weight and optimizer stay
consistent.
"""
import math

import torch

import model4 as V4

# Parameter name -> first appended column (the Encoder 10 width).
NEW_COLUMNS = {'entity_proj.0.weight': V4.ENTITY_FEAT_WIDTH, 'cand_proj.0.weight': V4.CAND_FEAT_WIDTH}


def new_column_slices(source):
    """`{name: tensor view}` of exactly the v11-added input weights.

    `source` is a network or a state dict."""
    state = dict(source.named_parameters()) if hasattr(source, 'named_parameters') else source
    if set(NEW_COLUMNS) - set(state):
        raise ValueError('--new-columns-lr needs the entity and candidate input projections')
    slices = {}
    for name, start in NEW_COLUMNS.items():
        weight = state[name]
        if weight.dim() != 2 or weight.shape[1] <= start:
            raise ValueError(f'--new-columns-lr needs Encoder 11 widths; {name} has {tuple(weight.shape)}')
        slices[name] = weight[:, start:]
    return slices


def new_columns_l2(source):
    """L2 norm of all v11-added input weights together."""
    squares = [float(s.detach().double().pow(2).sum()) for s in new_column_slices(source).values()]
    return math.sqrt(sum(squares))


def log_new_columns(tag, source, when):
    print(f'[{tag}] new-columns l2 {when}={new_columns_l2(source):.8g}', flush=True)


class NewColumnsGroup:
    """The carriers and the hooks of one optimizer; see the module text."""

    def __init__(self, net, lr, weight_decay):
        if not math.isfinite(lr) or lr <= 0:
            raise ValueError('--new-columns-lr must be finite and positive')
        params = dict(net.named_parameters())
        new_column_slices(params)  # validates
        self.weights = {name: params[name] for name in NEW_COLUMNS}
        self.carriers = {name: torch.nn.Parameter(w[:, NEW_COLUMNS[name]:].detach().clone())
                         for name, w in self.weights.items()}
        self.group = dict(params=list(self.carriers.values()), name='new_columns', lr=lr,
                          weight_decay=weight_decay)

    def attach(self, optimizer):
        optimizer.register_step_pre_hook(self._before)
        optimizer.register_step_post_hook(self._after)

    @torch.no_grad()
    def _before(self, optimizer, args, kwargs):
        for name, weight in self.weights.items():
            start = NEW_COLUMNS[name]
            carrier = self.carriers[name]
            carrier.copy_(weight[:, start:])
            if weight.grad is None:
                carrier.grad = None
                continue
            carrier.grad = weight.grad[:, start:].clone()
            # The main group sees no gradient there: no moment is fed from them.
            weight.grad[:, start:].zero_()

    @torch.no_grad()
    def _after(self, optimizer, args, kwargs):
        # Whatever the main group did to the slice (its decay) is replaced by the carrier's.
        for name, weight in self.weights.items():
            weight[:, NEW_COLUMNS[name]:].copy_(self.carriers[name])


def with_new_columns(net, optimizer_groups, lr, weight_decay):
    """`(groups, attach)`: the groups plus the new-columns group, or the groups as given when `lr` is None.

    Call `attach(optimizer)` after building the optimizer from the groups."""
    if lr is None:
        return optimizer_groups, lambda optimizer: None
    handle = NewColumnsGroup(net, lr, weight_decay)
    return [*optimizer_groups, handle.group], handle.attach
