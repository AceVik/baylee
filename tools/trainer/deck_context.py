"""Offline CPU projection for one masked-slot menu on a shared residual deck."""

import torch
from torch import nn


class DeckContextProjection(nn.Module):
    """Share two directional weights across all options, without a bias."""

    axes = ("outgoing", "incoming")

    def __init__(self):
        super().__init__()
        self.weight = nn.Parameter(torch.zeros(2, dtype=torch.float64, device="cpu"))

    def forward(self, hits: torch.Tensor, known: torch.Tensor) -> torch.Tensor:
        """Return one logit per option. A zero denominator masks the whole axis."""
        if hits.ndim != 2 or hits.shape[0] < 2 or hits.shape[1] != 2:
            raise ValueError("expected hits [options, 2] with at least two options")
        if known.shape != (2,) or known.dtype != torch.int64 or known.requires_grad:
            raise ValueError("expected two integer partner counts")
        if hits.dtype != torch.float64 or self.weight.dtype != torch.float64:
            raise ValueError("expected float64 hits and weights")
        if any(t.device.type != "cpu" for t in (hits, known, self.weight)):
            raise ValueError("this diagnostic requires CPU tensors")
        if (known < 0).any() or not torch.isfinite(self.weight).all():
            raise ValueError("invalid denominator or weight")
        # Mask before division so even a NaN placeholder has zero derivative.
        clean = hits.masked_fill(known == 0, 0)
        if (not torch.isfinite(clean).all() or (clean < 0).any()
                or (clean > known).any() or (clean != clean.trunc()).any()):
            raise ValueError("invalid hit count on a known axis")
        rows = clean / known.clamp_min(1)
        logits = (rows * self.weight).sum(dim=1)
        if not torch.isfinite(logits).all():
            raise ValueError("logit overflow")
        return logits
