"""Offline CPU projection for one missing basic land in a residual deck."""

import torch
from torch import nn


class DeckLandProjection(nn.Module):
    """Share two weights across the offered lands, with no bias."""

    def __init__(self):
        super().__init__()
        self.weight = nn.Parameter(torch.zeros(2, dtype=torch.float64, device="cpu"))

    @staticmethod
    def rows(basics: torch.Tensor, demand: torch.Tensor, menu: torch.Tensor,
             use_demand: bool) -> torch.Tensor:
        """Gather WUBRG counts. The sixth demand entry is colorless."""
        if any(t.device.type != "cpu" for t in (basics, demand, menu)):
            raise ValueError("expected CPU inputs")
        if (basics.shape != (5,) or demand.shape != (6,) or not isinstance(use_demand, bool)
                or basics.dtype != torch.float64 or demand.dtype != torch.float64):
            raise ValueError("expected float64 WUBRG basics, WUBRGC demand and a boolean")
        if (menu.dtype != torch.int64 or menu.ndim != 1 or not 2 <= menu.numel() <= 5
                or (menu < 0).any() or (menu >= 5).any() or menu.unique().numel() != menu.numel()):
            raise ValueError("expected two to five distinct WUBRG indices")
        # Exclude unused counts before validation or log1p, even for NaN placeholders.
        offered = demand[menu]
        if not use_demand:
            offered = offered.masked_fill(torch.ones_like(offered, dtype=torch.bool), 0)
        counts = torch.stack((basics[menu], offered), dim=1)
        if (not torch.isfinite(counts).all() or (counts < 0).any()
                or (counts > 2**32 - 1).any() or (counts != counts.trunc()).any()):
            raise ValueError("invalid active count")
        values = torch.log1p(counts)
        # Reduce in WUBRG order, preserving the original option order in the result.
        return values - values[menu.argsort()].mean(dim=0)

    def forward(self, basics: torch.Tensor, demand: torch.Tensor, menu: torch.Tensor,
                use_demand: bool) -> torch.Tensor:
        if (self.weight.device.type != "cpu" or self.weight.dtype != torch.float64
                or not torch.isfinite(self.weight).all()):
            raise ValueError("expected finite float64 weights on CPU")
        logits = (self.rows(basics, demand, menu, use_demand) * self.weight).sum(dim=1)
        if not torch.isfinite(logits).all():
            raise ValueError("logit overflow")
        return logits
