"""Offline deck experiment, separate from the deployed checkpoint and input ABI."""

import torch
from torch import nn
from torch.nn import functional as F

from model4.config import RECURRENT_SLOTS


class DeckPlanProjection(nn.Module):
    """Condition an encoded board before thinking and candidate scoring.

    The caller must align the owning player's visible spells to *encoded*
    entities. Raw view positions may be reordered or grouped by the encoder.
    Never infer that alignment from card names or from shuffle positions.
    """

    axes = ("mean_learned", "mean_role", "mean_mechanical", "package_loss_one_copy")

    def __init__(self, d_model: int):
        super().__init__()
        # A separate column for a known spell distinguishes a real zero vector
        # from a missing entry. The zero start consumes no initialization RNG.
        self.weight = nn.Parameter(torch.zeros(d_model, len(self.axes) + 1))

    def forward(
        self,
        encoded_board: tuple[torch.Tensor, torch.Tensor],
        features: torch.Tensor,
        known: torch.Tensor,
    ) -> tuple[torch.Tensor, torch.Tensor]:
        board, padding = encoded_board
        if (board.ndim != 3 or board.shape[1] < RECURRENT_SLOTS
                or board.shape[2] != self.weight.shape[0]
                or padding.shape != board.shape[:2] or padding.dtype != torch.bool):
            raise ValueError("invalid encoded board or padding")
        entities = board[:, RECURRENT_SLOTS:]
        if (features.shape != (*entities.shape[:2], len(self.axes))
                or not features.is_floating_point()
                or known.shape != entities.shape[:2] or known.dtype != torch.bool):
            raise ValueError("expected per-entity deck features [B,E,4] and mask [B,E]")
        visible = (known & ~padding[:, RECURRENT_SLOTS:]).unsqueeze(-1)
        # Mask before the matmul so masked NaNs cannot reach weight gradients.
        clean = features.masked_fill(~visible, 0)
        inputs = torch.cat((clean, visible.to(clean.dtype)), dim=-1)
        delta = F.linear(inputs.to(self.weight.dtype), self.weight).to(board.dtype)
        return torch.cat((board[:, :RECURRENT_SLOTS], entities + delta), dim=1), padding
