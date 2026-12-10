"""The pairwise regression on search advantages (`--search-advantage`), where a sidecar exists.

A dataset converted with search advantages carries `search-advantage/` (`training4.advantage`): for
each searched root, the advantage `A_i` of every item of its menu over the bundle's own answer, with
its standard error. A frame of the history that IS that root (same game, seat and root cursor) and
whose menu has as many candidates as the root's items takes the loss `sum_i w_i ((q_i - q_own) - A_i)^2`,
`w_i = 1 / (SE_i^2 + tau^2)`. Roots whose menus differ in length are skipped and counted.
"""
from pathlib import Path

import numpy as np
import torch

from . import head as H


class SearchLabels:
    def __init__(self, sidecars):
        """`sidecars`: a `SearchAdvantage` (or None) per part, in the mixture's order."""
        self.sidecars = sidecars
        self.lookup = []
        for sidecar in sidecars:
            index = None if sidecar is None else sidecar.index
            self.lookup.append({} if index is None else {
                (int(game), int(seat), int(cursor)): row for row, (game, seat, cursor) in enumerate(
                    zip(index['game'], index['seat'], index['root_cursor']))})
        self.joined = self.skipped = 0

    @classmethod
    def load(cls, parts):
        from training4.advantage import SearchAdvantage
        sidecars = []
        for part in parts:
            directory = Path(part.dataset.data_dir) / 'search-advantage'
            sidecars.append(SearchAdvantage.load(directory) if directory.is_dir() else None)
        if not any(sidecar is not None for sidecar in sidecars):
            raise ValueError('--search-advantage: none of the datasets has a search-advantage/ sidecar')
        return cls(sidecars)

    def loss(self, mixture, indices, t, q_logit, menu, usable, device):
        """The summed pairwise loss of step `t` over the lanes that sit at a searched root."""
        total = q_logit.new_zeros(())
        for lane, segment in enumerate(indices):
            if segment < 0 or not bool(usable[lane]):
                continue
            number = mixture.part_of(segment)
            if not self.lookup[number]:
                continue
            frames = mixture.parts[number].dataset.segments[segment - mixture.offsets[number]]
            if t >= len(frames):
                continue
            record = mixture.parts[number].dataset.store.index[int(frames[t])]
            row = self.lookup[number].get((int(record['game']), int(record['seat']), int(record['cursor'])))
            if row is None:
                continue
            fields, labels = self.sidecars[number].labels(np.array([row]))
            count = int(fields['n'][0])
            if count != int(menu[lane].sum()):
                self.skipped += 1
                continue
            as_tensor = lambda name, dtype: torch.from_numpy(labels[name][:count][None]).to(device=device, dtype=dtype)
            total = total + H.pairwise_loss(
                q_logit[lane:lane + 1, :count], torch.tensor([int(fields['own'][0])], device=device),
                as_tensor('A', torch.float32), as_tensor('SE', torch.float32).nan_to_num(posinf=1e3),
                as_tensor('searched', torch.bool)).sum()
            self.joined += 1
        return total
