"""The critic's two outputs: who wins (cross-entropy over the seats) and what a move adds (advantage head).

Position. `PlayerNet4.seat_values` gives win logits over the active seats, softmaxed; the side's
value is the allies' sum. Training a seat distribution against the outcome is cross-entropy:

- the allies' total mass is fitted to the frame's own outcome `o` (a side utility: draws and shares
  are soft targets) and the others' to `1 - o`;
- inside a group the target is a distribution too: the others' by their outcomes where the frame's
  siblings (the other seats' histories of the game) are known (`other_outcome`, a share each), else
  the model's own conditional (a constant, no gradient), and the allies' by the model's own, since
  allies share one utility. With nothing but the side outcome the loss is the binary cross-entropy
  of the side value; with the siblings it also teaches who among the others is the likely winner.
- a pilot-class offset `delta` is added to the allies' logits, which moves the side logit by exactly
  `delta` and leaves every conditional untouched.

Move. `q_logit(s, a) = v_logit(s).detach() + adv(s, a) [+ offset]` with `adv` an MLP over the state
embedding and the candidate token, its last layer zero at the start so that Q = V. It is trained at
the played candidate of covered decisions only (a single choice among two or more: priority,
targets, other single menus; the subset and pair heads of attackers and blockers have none) with the
binary cross-entropy against the outcome, and, where search advantages exist, by the pairwise
regression `(q_i - q_own) -> A_i` weighted `1 / (SE_i^2 + tau^2)` (`training4/advantage.py`).
"""
import torch
import torch.nn.functional as F

import model4 as M

NEG = -1e9
HEAD0 = 0   # `head` of a single choice
TAU = .02


class AdvantageHead(torch.nn.Module):
    """`adv(state, candidate)` over `cat[candidate token, state embedding]`, zero at the start."""

    def __init__(self, width, hidden=None):
        super().__init__()
        hidden = hidden or width
        self.body = torch.nn.Sequential(torch.nn.Linear(2 * width, hidden), torch.nn.GELU(),
                                        torch.nn.Linear(hidden, 1))
        torch.nn.init.zeros_(self.body[2].weight)
        torch.nn.init.zeros_(self.body[2].bias)

    def forward(self, tokens, state):
        """Logit advantage `[..., C]` of candidate tokens `[..., C, d]` in states `[..., d]`."""
        joined = torch.cat([tokens, state.unsqueeze(-2).expand_as(tokens)], dim=-1)
        return self.body(joined.float()).squeeze(-1)


def seat_masks(seat_feat):
    """`(active, allied)` `[..., 8]` exactly as `PlayerNet4.seat_values` reads them."""
    seat0 = torch.arange(M.MAX_SEATS, device=seat_feat.device) == 0
    present = seat_feat[..., M.SEAT_FEAT_PRESENT] > .5
    lost = seat_feat[..., M.SEAT_FEAT_LOST] > .5
    active = present & ~lost
    none = active.to(seat_feat.dtype).sum(-1, keepdim=True) <= .5
    active = active | (none & seat0)
    allied = (seat_feat[..., M.SEAT_FEAT_SELF] > .5) | (seat_feat[..., M.SEAT_FEAT_TEAMMATE] > .5) | seat0
    return active, allied


def side_logit(seat_logits, seat_feat):
    """`(logit, usable)`: the side's win logit `log sum_allies exp - log sum_others exp` over the
    active seats, and whether both groups are non-empty (else it is undefined)."""
    active, allied = seat_masks(seat_feat)
    ally, other = active & allied, active & ~allied
    logits = seat_logits.float()
    up = torch.logsumexp(logits.masked_fill(~ally, NEG), -1)
    down = torch.logsumexp(logits.masked_fill(~other, NEG), -1)
    return up - down, ally.any(-1) & other.any(-1)


def conditional(logits, group):
    """`log softmax` of `logits` inside `group` (zero outside; each row needs a member)."""
    return torch.log_softmax(logits.masked_fill(~group, NEG), -1).masked_fill(~group, 0.)


def seat_cross_entropy(seat_logits, seat_feat, outcome, delta=None, other_outcome=None):
    """`(loss [...], usable [...])`: the cross-entropy of the seat distribution (offset by `delta`, a
    logit shift of the allies) against the targets above. `other_outcome` `[..., 8]` holds each
    seat's own side utility in relative order, NaN where unknown; it is read only where every other
    active seat is known and their sum is positive."""
    active, allied = seat_masks(seat_feat)
    logits = seat_logits.float()
    usable = (active & allied).any(-1) & (active & ~allied).any(-1)
    ally, other = active & allied, active & ~allied
    if delta is not None:
        logits = logits + delta.float().unsqueeze(-1) * allied.float()
    log_probability = torch.log_softmax(logits.masked_fill(~active, NEG), -1)
    # Conditionals inside each group, fixed numbers (the offset leaves them as they are).
    fixed = seat_logits.detach().float()
    cond_ally, cond_other = conditional(fixed, ally).exp(), conditional(fixed, other).exp()
    if other_outcome is not None:
        known = torch.isfinite(other_outcome) | ~other
        share = torch.where(other, other_outcome.nan_to_num(0.).clamp_min(0.), torch.zeros_like(fixed))
        total = share.sum(-1, keepdim=True)
        informed = known.all(-1, keepdim=True) & (total > 0)
        cond_other = torch.where(informed, share / total.clamp_min(1e-12), cond_other)
    outcome = outcome.float().clamp(0., 1.).unsqueeze(-1)
    target = outcome * cond_ally * ally + (1 - outcome) * cond_other * other
    loss = -(target * log_probability.masked_fill(~active, 0.)).sum(-1)
    return torch.where(usable, loss, torch.zeros_like(loss)), usable


def move_logits(base_logit, advantage, offset=None):
    """`q_logit` `[..., C]` of every candidate: the value's logit (a constant) plus the head's."""
    shifted = base_logit.detach().unsqueeze(-1) + advantage
    return shifted if offset is None else shifted + offset.unsqueeze(-1)


def covered(batch_head, is_decision, cand_mask, single_idx):
    """The decisions the move head covers: a single choice among two or more candidates whose
    answer is on the menu. Everything else (passive frames, forced choices, subset and pair
    decisions) is not."""
    cand_mask = cand_mask.bool()
    n = cand_mask.sum(-1)
    inside = (single_idx >= 0) & (single_idx < cand_mask.shape[-1])
    played = cand_mask.gather(-1, single_idx.clamp(0, cand_mask.shape[-1] - 1).unsqueeze(-1)).squeeze(-1)
    return is_decision & (batch_head == HEAD0) & (n > 1) & inside & played


def forced(batch_head, is_decision, cand_mask):
    """A single choice with nothing to choose: one candidate. A subset or pair decision is never
    called forced here, whatever its candidate rows (a lone free candidate is still a choice, and a
    decision without rows is given a dummy one by the encoder); the loss's own free masks drop the
    entries that are forced."""
    return is_decision & (batch_head == HEAD0) & (cand_mask.bool().sum(-1) <= 1)


def played_move_loss(q_logit, single_idx, outcome):
    """Binary cross-entropy `[...]` of the played candidate's `q_logit` against the outcome."""
    chosen = q_logit.gather(-1, single_idx.clamp(0, q_logit.shape[-1] - 1).unsqueeze(-1)).squeeze(-1)
    return F.binary_cross_entropy_with_logits(chosen, outcome.float().clamp(0., 1.), reduction='none')


def pairwise_loss(q_logit, own, advantage, error, searched, tau=TAU):
    """Per-root pairwise regression of `(q_i - q_own)` (win probabilities) on the search advantage
    `A_i`: `sum_i w_i ((q_i - q_own) - A_i)^2`, `w_i = 1 / (SE_i^2 + tau^2)` over the searched
    candidates. `q_logit`, `advantage`, `error`, `searched` are `[R, C]`, `own` `[R]` (the bundle's
    own answer, with `A = 0`). Returns `[R]`."""
    q = torch.sigmoid(q_logit.float())
    own_q = q.gather(-1, own.unsqueeze(-1))
    weight = torch.where(searched, 1 / (error.float().square() + tau ** 2), torch.zeros_like(q))
    return (weight * ((q - own_q) - advantage.float()).square()).sum(-1)
