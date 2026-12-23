"""Offline projection of Rust cast relations onto decoded candidate tokens."""

import torch
from torch import nn
from torch.nn import functional as F


class _CandidateCountsProjection(nn.Module):
    axes: tuple[str, ...]

    def __init__(self, d_model: int):
        super().__init__()
        self.weight = nn.Parameter(torch.zeros(d_model, len(self.axes)))

    def forward(
        self,
        hidden: torch.Tensor,
        counts: torch.Tensor,
        known: torch.Tensor,
        mask: torch.Tensor,
    ) -> torch.Tensor:
        if (hidden.ndim != 3 or hidden.size(-1) != self.weight.size(0)
                or not hidden.is_floating_point()):
            raise ValueError("expected candidate tokens [B,C,D]")
        shape = hidden.shape[:2]
        if counts.shape != (*shape, len(self.axes)):
            raise ValueError(f"expected relation counts [B,C,{len(self.axes)}]")
        if (known.shape != shape or mask.shape != shape
                or known.dtype != torch.bool or mask.dtype != torch.bool):
            raise ValueError("expected boolean relation and candidate masks [B,C]")
        # Clear missing inputs before multiplication to protect weight gradients.
        clean = counts.masked_fill(~(known & mask).unsqueeze(-1), 0)
        delta = F.linear(clean.to(self.weight.dtype), self.weight)
        return hidden + delta.to(hidden.dtype)


class CastRelationProjection(_CandidateCountsProjection):
    """Use the candidate_counts column order, including grouped permanents."""

    axes = ("partners", "shared_type", "entry_counter_known", "entry_counter_match")


class ManaCastProjection(_CandidateCountsProjection):
    """Use mana_cast_counts and its own mask for spells with known outcomes."""

    axes = ("mana_cast_counter_known", "mana_cast_counter_match")


class SubtypeBonusProjection(_CandidateCountsProjection):
    """Project lord_counts independently of shared types and triggered counters."""

    axes = ("subtype_bonus_known", "subtype_bonus_match")
