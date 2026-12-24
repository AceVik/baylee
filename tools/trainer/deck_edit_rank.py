"""Offline CPU diagnostic for two edits against the same remaining deck."""

import torch
from torch import nn


class DeckEditRankProjection(nn.Module):
    """Two signed responses to direct printed subtype bonuses, with no ranking decision."""

    axes = ("outgoing", "incoming")
    columns = ("gained", "lost", "unchanged")

    def __init__(self):
        super().__init__()
        self.weight = nn.Parameter(torch.zeros(2, 3, device="cpu"))

    @staticmethod
    def masked_counts(counts: torch.Tensor, known: torch.Tensor) -> torch.Tensor:
        """Retain gains and losses separately, including simultaneous gains and losses."""
        if counts.ndim != 3 or counts.shape[1:] != (2, 3) or not counts.is_floating_point():
            raise ValueError("expected floating counts [B,2,3]")
        if known.shape != counts.shape[:2] or known.dtype != torch.bool:
            raise ValueError("expected a boolean known mask [B,2]")
        if counts.device.type != "cpu" or known.device.type != "cpu":
            raise ValueError("this diagnostic requires CPU inputs")
        clean = counts.masked_fill(~known.unsqueeze(-1), 0)
        if not torch.isfinite(clean).all() or (clean < 0).any():
            raise ValueError("known counts must be finite and nonnegative")
        return clean

    def forward(self, counts: torch.Tensor, known: torch.Tensor) -> torch.Tensor:
        """Return [B,2]. Reversing the options negates each response independently."""
        clean = self.masked_counts(counts, known).to(self.weight.dtype)
        gained, lost, unchanged = clean.unbind(-1)
        # Only the difference changes sign. Both context counts are symmetric
        # under reversal and can modulate the response without breaking ties.
        difference = gained - lost
        basis = torch.stack((difference, difference * (gained + lost),
                             difference * unchanged), dim=-1)
        if not torch.isfinite(basis).all():
            raise ValueError("counts overflow the projection dtype")
        # Canonicalize signed zero without detaching the zero-start gradients.
        return (basis * self.weight).sum(-1) + 0.0
