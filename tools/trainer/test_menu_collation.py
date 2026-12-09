"""B17: lanes with a long menu do not widen the other lanes' candidate inputs between loader workers and the loop."""
import functools
import unittest

import numpy as np
import torch
from torch.utils.data import DataLoader

import dataset4 as D4
from training4 import long_menus

U, LIMIT, LONG = 4, 512, 20000
WIDTHS = dict(cand_feat=(6,), cand_dsl=(5,), cand_rules=(2, 2))


def lane(index, menus):
    """A lane of U frames with `menus[t]` candidates in frame t: the keys the collation reads, random values."""
    rng = np.random.default_rng(index)
    width = max(menus)
    out = dict(
        cand_feat=rng.normal(size=(U, width, 6)).astype(np.float32), cand_dsl=rng.normal(size=(U, width, 5)).astype(np.float32),
        cand_rules=rng.integers(0, 9, size=(U, width, 2, 2)), cand_entity_idx=rng.integers(-1, 5, size=(U, width)),
        cand_seat_idx=rng.integers(-1, 2, size=(U, width)), cand_mask=np.arange(width) < np.array(menus)[:, None],
        cand_target_mask=(rng.random((U, width)) < .1).astype(np.float32), cand_free_mask=np.ones((U, width), np.float32),
        pair_mask=np.ones((U, 1), bool), pair_index=np.zeros((U, 1, 2), np.int64),
        pair_target_mask=np.zeros((U, 1), np.float32), pair_free_mask=np.ones((U, 1), np.float32),
        entity_mask=np.ones((U, 3), bool), entity_feat=rng.normal(size=(U, 3, 4)).astype(np.float32),
        entity_rules=np.zeros((U, 3, 2, 2), np.int64), entity_dsl=np.zeros((U, 3, 5), np.float32),
        edge_mask=np.ones((U, 2), bool), edge_index=np.zeros((U, 2, 2), np.int64), edge_type=np.zeros((U, 2), np.int64),
        step_valid=np.ones(U, bool))
    return out


class Lanes(torch.utils.data.Dataset):
    MENUS = {2: [3, LONG, 5, 5]}

    def __len__(self):
        return 8

    def __getitem__(self, index):
        return lane(index, self.MENUS.get(index % 4, [7, 3, 9, 2]))


def nbytes(batch):
    return sum(value.numel() * value.element_size() for value in batch.values())


def unpicklable(batch):
    return lambda: batch


class MenuCollation(unittest.TestCase):
    def test_workers_hand_over_no_batch_padded_to_the_long_menu(self):
        data, batches = Lanes(), [[0, 1, 2, 3], [4, 5, 6, 7]]
        loader = DataLoader(data, batch_sampler=batches, num_workers=2, timeout=120,
                            collate_fn=functools.partial(D4.collate_trajectories, menu_limit=LIMIT))
        received = list(loader)
        self.assertEqual(len(received), 2)
        for compact, indices in zip(received, batches):
            old = D4.collate_trajectories([data[i] for i in indices])
            self.assertEqual(old["cand_dsl"].shape[2], LONG)
            # What the workers serialised: the menu inputs are 9 wide, the long lane's own 20,000.
            for key in D4.MENU_INPUTS:
                self.assertEqual(compact[key].shape[2], 9, key)
                self.assertEqual(compact[D4.LONG_PREFIX + key].shape[1], LONG, key)
            self.assertEqual(compact["long_lane"].tolist(), [2])
            heavy = sum(nbytes({k: compact[k]}) for k in compact if k in D4.MENU_INPUTS or k.startswith(D4.LONG_PREFIX))
            self.assertLess(heavy, sum(nbytes({k: old[k]}) for k in D4.MENU_INPUTS) / 3)
            self.assertLess(nbytes(compact), nbytes(old) / 2)
            # The padded batch is the one the old collation made, every entry, and so are the lanes' parts.
            expanded = D4.expand_menus(compact)
            self.assertEqual(sorted(expanded), sorted(old))
            for key in old:
                self.assertTrue(torch.equal(expanded[key], old[key]), key)
            for lanes in ([2], [0, 3], [1, 2]):
                part, whole = long_menus.take_lanes(compact, lanes), D4.trim_padding(
                    {k: v.index_select(0, torch.tensor(lanes)) for k, v in old.items()})
                for key in whole:
                    self.assertTrue(torch.equal(part[key], whole[key]), (lanes, key))

    def test_without_a_long_menu_the_batch_is_the_old_one(self):
        items = [lane(i, [7, 3, 9, 2]) for i in range(4)]
        compact, old = D4.collate_trajectories(items, LIMIT), D4.collate_trajectories(items)
        self.assertEqual(sorted(compact), sorted(old))
        self.assertTrue(all(torch.equal(compact[key], old[key]) for key in old))
        self.assertIs(D4.expand_menus(compact), compact)

    def test_a_sidecars_candidate_axis_entry_travels_like_the_menu_inputs(self):
        """`--distill-coarse` adds `coarse_class` (one class per candidate): it must not pad every lane to the long menu."""
        items = []
        for i, menus in enumerate(([7, 3, 9, 2], [3, LONG, 5, 5], [4, 4, 4, 4])):
            item = lane(i, menus)
            item["coarse_class"] = np.random.default_rng(i).integers(-1, 6, size=item["cand_mask"].shape)
            items.append(item)
        compact, old = D4.collate_trajectories(items, LIMIT), D4.collate_trajectories(items)
        self.assertEqual(compact["coarse_class"].shape[2], 9)
        self.assertEqual(compact["long_coarse_class"].shape[1], LONG)
        expanded = D4.expand_menus(compact)
        self.assertEqual(sorted(expanded), sorted(old))
        for key in old:
            self.assertTrue(torch.equal(expanded[key], old[key]), key)
        for lanes in ([1], [0, 2], [0, 1]):
            part, whole = long_menus.take_lanes(compact, lanes), D4.trim_padding(
                {k: v.index_select(0, torch.tensor(lanes)) for k, v in old.items()})
            for key in whole:
                # `trim_padding` leaves the sidecar's entry as wide as the batch was; the loss reads it up to the menu.
                expected = whole[key][:, :, :part[key].shape[2]] if key == "coarse_class" else whole[key]
                self.assertTrue(torch.equal(part[key], expected), (lanes, key))

    def test_lanes_with_different_trailing_extents_expand_to_the_old_batch(self):
        """Rules per candidate differ between lanes (real data): the long lanes' own entries must not need the
        batch's extent, nor each other's."""
        items = [lane(i, menus) for i, menus in enumerate(([7, 3, 9, 2], [3, LONG, 5, 5], [4, 4, 4, 4], [2, LONG + 3, 2, 2]))]
        for i, width in enumerate((5, 3, 4, 2)):
            item = items[i]
            rules = item["cand_rules"]
            item["cand_rules"] = np.concatenate([rules[:, :, :1], np.zeros((*rules.shape[:2], width - 1, 2), rules.dtype) + 1], axis=2) \
                if width > 1 else rules[:, :, :1]
        compact, old = D4.collate_trajectories(items, LIMIT), D4.collate_trajectories(items)
        self.assertEqual(compact["long_lane"].tolist(), [1, 3])
        expanded = D4.expand_menus(compact)
        self.assertEqual(sorted(expanded), sorted(old))
        for key in old:
            self.assertTrue(torch.equal(expanded[key], old[key]), key)

    def test_every_lane_long(self):
        items = [lane(i, [LIMIT + 1 + i, 3, 3, 3]) for i in range(2)]
        compact, old = D4.collate_trajectories(items, LIMIT), D4.collate_trajectories(items)
        expanded = D4.expand_menus(compact)
        self.assertTrue(all(torch.equal(expanded[key], old[key]) for key in old))

    def test_a_worker_that_cannot_hand_over_its_batch_ends_the_run(self):
        loader = DataLoader(Lanes(), batch_sampler=[[0, 1]], num_workers=1, timeout=5, collate_fn=unpicklable)
        with self.assertRaisesRegex(RuntimeError, "timed out"):
            list(loader)


if __name__ == "__main__":
    unittest.main()
