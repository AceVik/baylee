"""Playernet v4 trajectory dataset loader, stateful TBPTT batch sampler, and
dynamic-padded minibatch collator.

Reads datasets produced by `cargo run --release -p baylee-train --bin convert4`:
- `meta.json`: schema constants, card vocabulary (`cards`), coverage matrix.
- `card_dsl.bin`: `[len(cards), 160]` float32 front-face DSL summary table.
- `card_dsl_back.bin`: `[len(cards), 160]` float32 back-face DSL summary table.
- `token_dsl.bin`: `[token_count + 1, 160]` float32 token DSL summary table.
- `train/steps-*.jsonl.gz` and `val/steps-*.jsonl.gz`: `Step4` records.

Sequence and encoding contracts:
- P0-2: Front/back face + token DSL parity with Rust `entity_dsl_summary`;
  versioned caps with dynamic per-batch trimming;
  pair target/free mask remapping; no silent relabeling of out-of-range targets.
- P0-3: Exports `cand_free_mask`, `pair_free_mask`, `temperature`, `source_kind`,
  and `has_logprob` for exact conditional log-probabilities.
- P0-4: `StatefulBatchSampler4` streams consecutive segments of each `(game_id, seat)`
  trajectory in persistent batch lanes (`is_new_traj`) for true TBPTT.
- P0-5: Exports `is_terminal` per step for reverse-time GAE(lambda).
- P1-9: Exports `aux_target` (`[4]`) and `loss_weight` per step.
"""

from __future__ import annotations

import gzip
import json
from pathlib import Path
from typing import Any

import numpy as np
import torch
from torch.utils.data import Dataset

from sampler4 import StatefulBatchSampler4

import model4 as M
from trajectory_store4 import BST4_HDR, BST4_MAGIC, TrajectoryStore4
from structure_data4 import StructureData
import orjson

#: BST4 flag of an explored decision: the header's reserved word holds ln μ
#: of the rule-proposal behaviour mixture (`baylee_train_ops::exploration`).
MIXTURE_FLAG = 1 << 3
#: Beside ``MIXTURE_FLAG``: the executed action carries no behaviour
#: probability (a blocker answer the attackers' counts moved), so neither π nor
#: ln μ exists; the reserved word stays zero and the log-probability bit clear.
NO_PROBABILITY_FLAG = 1 << 16

SOURCE_KIND_MAP = {
    "Net": 0,
    "House": 1,
    "Forced": 2,
    "Search": 3,
    "External": 4,
}


def frame_mixture(flags: int, reserved: int, behavior_logprob: float) -> tuple[bool, float]:
    """A BST4 frame's rule-proposal behaviour mixture (`baylee_train_ops::exploration::frame`).

    An explored decision sets ``MIXTURE_FLAG`` and holds ln μ as f32 bits in
    the header's reserved word; any other frame keeps the word zero, and its
    behaviour is the net's own, μ = π. An explored decision without a
    behaviour probability (``NO_PROBABILITY_FLAG``) carries no ln μ: it reads
    as a frame without one, and having no π it is never an actor frame.
    """
    if not flags & MIXTURE_FLAG:
        if reserved or flags & NO_PROBABILITY_FLAG:
            raise ValueError("BST4 reserved word set without the mixture flag")
        return False, behavior_logprob
    if flags & NO_PROBABILITY_FLAG:
        if reserved or flags & 4:
            raise ValueError("BST4 frame without a behaviour probability carries one")
        return False, behavior_logprob
    return True, float(np.array(reserved, dtype=np.uint32).view(np.float32))


def padded_stack(arrays: list[np.ndarray]) -> np.ndarray:
    shape = tuple(max(a.shape[i] for a in arrays) for i in range(arrays[0].ndim))
    out = np.zeros((len(arrays), *shape), dtype=arrays[0].dtype)
    for i, arr in enumerate(arrays):
        out[(i, *(slice(0, n) for n in arr.shape))] = arr
    return out


def parse_source_kind(raw: Any) -> int:
    if isinstance(raw, int):
        return raw
    if isinstance(raw, str):
        return SOURCE_KIND_MAP.get(raw, 1)
    return 1


class TrajectoryDataset4(Dataset):
    """Dataset of unrolled `(game_id, seat)` trajectory segments of length `unroll_len`."""

    def __init__(
        self,
        data_dir: Path,
        split: str = "train",
        unroll_len: int = 16,
        max_entities: int = M.MAX_ENTITIES,
        max_edges: int = M.MAX_EDGES,
        max_cands: int = M.MAX_CANDIDATES,
        max_pairs: int = M.MAX_PAIRS,
        decisions_only: bool = False,
        max_shards: int = 0,
        encoder_version: int = M.ENCODER_VERSION,
    ):
        super().__init__()
        self.data_dir = Path(data_dir).expanduser()
        self.meta = json.loads((self.data_dir / "meta.json").read_text())
        # Exploration records (`eval4 --explore-rules`) add ln μ to every frame.
        self.behavior_mixture = self.meta.get("behavior_mixture") is not None
        from encoder_contract import validate_encoder
        validate_encoder(encoder_version, global_feat_width=self.meta.get('global_feat_width',80))
        if self.meta.get("encoder_version") != encoder_version:
            raise ValueError(f"Expected encoder_version={encoder_version}, got {self.meta.get('encoder_version')}")
        self.encoder_version = encoder_version
        # Encoder 11 widens the entity and candidate rows; every other encoder
        # writes the Encoder 7 widths, whatever the metadata of an old shard says.
        widths = ((M.ENTITY_FEAT_WIDTH11, M.CAND_FEAT_WIDTH11) if encoder_version == 11
                  else (M.ENTITY_FEAT_WIDTH, M.CAND_FEAT_WIDTH))
        declared = (self.meta.get("entity_feat_width", widths[0]), self.meta.get("cand_feat_width", widths[1]))
        if declared != widths:
            raise ValueError(f"Encoder {encoder_version} rows are {widths} wide, the dataset declares {declared}")
        self.entity_width, self.cand_width = widths
        if self.meta.get("trajectory_version") != M.TRAJECTORY_VERSION:
            raise ValueError("Reconvert records with the current complete-observation converter")
        self.structure = StructureData(self.data_dir / "card_structure.json", self.meta["structure_sha256"])
        self.unroll_len = unroll_len
        self.max_entities = max_entities
        self.max_edges = max_edges
        self.max_cands = max_cands
        self.max_pairs = max_pairs

        # Map card_id -> row index in card_dsl.bin / card_dsl_back.bin
        cards = self.meta["cards"]
        self.card_to_row: dict[int, int] = {int(cid): i for i, cid in enumerate(cards)}
        max_cid = max((k for k in self.card_to_row if k != M.UNKNOWN_CARD), default=0)
        self.cid_to_row_arr = np.full(max_cid + 1, -1, dtype=np.int32)
        for cid, row_idx in self.card_to_row.items():
            if 0 <= cid <= max_cid and cid != M.UNKNOWN_CARD:
                self.cid_to_row_arr[cid] = row_idx
        dsl_raw = np.fromfile(self.data_dir / "card_dsl.bin", dtype=np.float32)
        self.card_dsl_table = dsl_raw.reshape(len(cards), M.CARD_DSL_WIDTH)

        back_path = self.data_dir / "card_dsl_back.bin"
        if back_path.exists():
            back_raw = np.fromfile(back_path, dtype=np.float32)
            self.card_dsl_back_table = back_raw.reshape(len(cards), M.CARD_DSL_WIDTH)
        else:
            self.card_dsl_back_table = self.card_dsl_table

        tok_path = self.data_dir / "token_dsl.bin"
        if tok_path.exists():
            tok_raw = np.fromfile(tok_path, dtype=np.float32)
            self.token_dsl_table: np.ndarray | None = tok_raw.reshape(-1, M.CARD_DSL_WIDTH)
        else:
            self.token_dsl_table = None

        shard_names = self.meta["train_shards" if split == "train" else "val_shards"]
        if max_shards > 0:
            shard_names = shard_names[:max_shards]
        if decisions_only:
            raise ValueError("Recurrent training requires the complete observation stream")
        self.store = TrajectoryStore4(self.data_dir, split, shard_names)
        self.fingerprint = self.store.fingerprint
        index = self.store.index
        order = np.lexsort((index["cursor"], index["seat"], index["game"]))
        self.segments: list[np.ndarray] = []
        self.segment_is_new_traj: list[bool] = []
        self.trajectories: list[list[int]] = []
        if len(order):
            games, seats = index["game"][order], index["seat"][order]
            cuts = np.flatnonzero((games[1:] != games[:-1]) | (seats[1:] != seats[:-1])) + 1
            for rows in np.split(order, cuts):
                cursors = index["cursor"][rows]
                if not np.array_equal(cursors, np.arange(len(rows))):
                    raise ValueError("Incomplete or duplicated trajectory cursors")
                terminals = (index["flags"][rows] & 2) != 0
                if not terminals[-1] or terminals[:-1].any():
                    # A record cut at a replay divergence (`convert4 --value-only`, marker `value_prefix`)
                    # ends on its last exact frame with no terminal: its game was not played out here.
                    if terminals.any() or int(index["game"][rows[0]]) not in self._cut_games():
                        raise ValueError("A trajectory must have exactly one terminal, at its true end")
                traj_indices = []
                for start in range(0, len(rows), unroll_len):
                    traj_indices.append(len(self.segments))
                    self.segments.append(rows[start:start + unroll_len])
                    self.segment_is_new_traj.append(start == 0)
                self.trajectories.append(traj_indices)

    def _cut_games(self) -> set[int]:
        """Games whose ready marker says the record was cut at a replay divergence (`value_prefix`)."""
        if not hasattr(self, "_cut"):
            entries = self.meta.get("package_sources")
            if entries is None:
                entries = [json.loads(path.read_text()) for path in sorted((self.data_dir / "ready").glob("game-*.json"))]
            self._cut = {int(entry["game_id"]) for entry in entries if entry.get("value_prefix") is not None}
        return self._cut

    def __len__(self) -> int:
        return len(self.segments)

    def lookup_entity_dsl(self, cid: int, fid: int, tslot: int) -> np.ndarray:
        if cid != M.UNKNOWN_CARD:
            row_idx = self.card_to_row[cid]  # Missing registry entries are corruption.
            if fid == 1:
                return self.card_dsl_back_table[row_idx]
            return self.card_dsl_table[row_idx]
        if (
            tslot > 0
            and self.token_dsl_table is not None
            and tslot < len(self.token_dsl_table)
        ):
            return self.token_dsl_table[tslot]
        return np.zeros(M.CARD_DSL_WIDTH, dtype=np.float32)

    def _fill_entity_dsl(
        self,
        ent_dsl: np.ndarray,
        cids: np.ndarray,
        fids: np.ndarray,
        tids: np.ndarray,
    ) -> None:
        n = len(cids)
        if n == 0:
            return
        known = cids != M.UNKNOWN_CARD
        if known.any():
            known_cids = cids[known]
            if (known_cids < 0).any() or (known_cids >= len(self.cid_to_row_arr)).any():
                for cid in known_cids.tolist():
                    _ = self.card_to_row[int(cid)]
            rows = self.cid_to_row_arr[known_cids]
            if (rows < 0).any():
                for cid in known_cids.tolist():
                    _ = self.card_to_row[int(cid)]
            known_idx = np.flatnonzero(known)
            back_mask = fids[known] == 1
            if back_mask.any():
                ent_dsl[known_idx[back_mask]] = self.card_dsl_back_table[rows[back_mask]]
            front_mask = ~back_mask
            if front_mask.any():
                ent_dsl[known_idx[front_mask]] = self.card_dsl_table[rows[front_mask]]
        if self.token_dsl_table is not None:
            tok_mask = (~known) & (tids > 0) & (tids < len(self.token_dsl_table))
            if tok_mask.any():
                ent_dsl[tok_mask] = self.token_dsl_table[tids[tok_mask]]

    def _fill_cand_dsl(
        self,
        cand_dsl: np.ndarray,
        ent_dsl: np.ndarray,
        n_ent: int,
        ce: np.ndarray,
        ccid: np.ndarray,
        cface: np.ndarray,
    ) -> None:
        n = len(ce)
        if n == 0:
            return
        named_face = cface != 255
        from_ent = (~named_face) & (ce >= 0) & (ce < n_ent)
        from_card = (~named_face) & (~from_ent) & (ccid != M.UNKNOWN_CARD)
        if from_ent.any():
            cand_dsl[from_ent] = ent_dsl[ce[from_ent]]
        lookup_mask = (named_face & (ccid != M.UNKNOWN_CARD)) | from_card
        if lookup_mask.any():
            l_cids = ccid[lookup_mask]
            if (l_cids < 0).any() or (l_cids >= len(self.cid_to_row_arr)).any():
                for cid in l_cids.tolist():
                    _ = self.card_to_row[int(cid)]
            rows = self.cid_to_row_arr[l_cids]
            if (rows < 0).any():
                for cid in l_cids.tolist():
                    _ = self.card_to_row[int(cid)]
            l_idx = np.flatnonzero(lookup_mask)
            back = named_face[lookup_mask] & (cface[lookup_mask] == 1)
            if back.any():
                cand_dsl[l_idx[back]] = self.card_dsl_back_table[rows[back]]
            front = ~back
            if front.any():
                cand_dsl[l_idx[front]] = self.card_dsl_table[rows[front]]

    def _encode_bst4(self, buf: bytes) -> dict[str, np.ndarray]:
        (
            _magic, _ver, _game_id, _seat, _step_cursor, _turn, flags, head,
            _pending_kind, src_kind, reserved, thinking_steps, raw_single_idx,
            loss_weight, scalar_norm, outcome, aux0, aux1, aux2, aux3,
            behavior_logprob, temp_val, n_ent_raw, ent_width, ent_rule_cols,
            seat_width, global_width, n_edg_raw, n_cand_raw, cand_width,
            cand_rule_cols, n_pair_raw, n_mm, n_fm,
        ) = BST4_HDR.unpack_from(buf, 0)
        offset = BST4_HDR.size

        E_max = max(1, min(n_ent_raw, self.max_entities))
        M_max = max(1, min(n_edg_raw, self.max_edges))
        C_max = max(1, min(n_cand_raw, self.max_cands))
        P_max = max(1, min(n_pair_raw, self.max_pairs))
        if n_ent_raw > E_max or n_cand_raw > C_max:
            raise ValueError("Semantic references would be truncated")

        raw_ef = np.frombuffer(buf, dtype="<f4", count=n_ent_raw * ent_width, offset=offset).reshape(n_ent_raw, ent_width)
        offset += n_ent_raw * ent_width * 4
        raw_cids = np.frombuffer(buf, dtype="<u4", count=n_ent_raw, offset=offset)
        offset += n_ent_raw * 4
        raw_fids = np.frombuffer(buf, dtype="<u1", count=n_ent_raw, offset=offset)
        offset += n_ent_raw
        raw_tids = np.frombuffer(buf, dtype="<u2", count=n_ent_raw, offset=offset)
        offset += n_ent_raw * 2
        raw_erules = np.frombuffer(buf, dtype="<u4", count=n_ent_raw * ent_rule_cols * 2, offset=offset).reshape(n_ent_raw, ent_rule_cols, 2)
        offset += n_ent_raw * ent_rule_cols * 8

        seat_feat = np.frombuffer(buf, dtype="<f4", count=8 * seat_width, offset=offset).reshape(8, seat_width).copy()
        offset += 8 * seat_width * 4
        global_feat = np.frombuffer(buf, dtype="<f4", count=global_width, offset=offset).copy()
        offset += global_width * 4

        raw_edges = np.frombuffer(buf, dtype="<i4", count=n_edg_raw * 3, offset=offset).reshape(n_edg_raw, 3)
        offset += n_edg_raw * 12

        raw_cf = np.frombuffer(buf, dtype="<f4", count=n_cand_raw * cand_width, offset=offset).reshape(n_cand_raw, cand_width)
        offset += n_cand_raw * cand_width * 4
        raw_ce = np.frombuffer(buf, dtype="<i2", count=n_cand_raw, offset=offset)
        offset += n_cand_raw * 2
        raw_cs = np.frombuffer(buf, dtype="<i1", count=n_cand_raw, offset=offset)
        offset += n_cand_raw
        raw_ccid = np.frombuffer(buf, dtype="<u4", count=n_cand_raw, offset=offset)
        offset += n_cand_raw * 4
        raw_cface = np.frombuffer(buf, dtype="<u1", count=n_cand_raw, offset=offset)
        offset += n_cand_raw
        raw_crules = np.frombuffer(buf, dtype="<u4", count=n_cand_raw * cand_rule_cols * 2, offset=offset).reshape(n_cand_raw, cand_rule_cols, 2)
        offset += n_cand_raw * cand_rule_cols * 8

        raw_pairs = np.frombuffer(buf, dtype="<i2", count=n_pair_raw * 2, offset=offset).reshape(n_pair_raw, 2)
        offset += n_pair_raw * 4
        raw_mm = np.frombuffer(buf, dtype="<u1", count=n_mm, offset=offset)
        offset += n_mm
        raw_fm = np.frombuffer(buf, dtype="<u1", count=n_fm, offset=offset)

        ent_feat = np.zeros((E_max, self.entity_width), dtype=np.float32)
        ent_dsl = np.zeros((E_max, M.CARD_DSL_WIDTH), dtype=np.float32)
        ent_mask = np.zeros((E_max,), dtype=bool)
        entity_rules = np.zeros((E_max, ent_rule_cols, 2), dtype=np.int64)
        n_ent = min(n_ent_raw, E_max)
        if n_ent > 0:
            ent_feat[:n_ent] = raw_ef[:n_ent]
            self._fill_entity_dsl(ent_dsl[:n_ent], raw_cids[:n_ent], raw_fids[:n_ent], raw_tids[:n_ent])
            entity_rules[:n_ent] = raw_erules[:n_ent]
            ent_mask[:n_ent] = True

        edge_index = np.zeros((M_max, 2), dtype=np.int64)
        edge_type = np.zeros((M_max,), dtype=np.int64)
        edge_mask = np.zeros((M_max,), dtype=bool)
        if n_edg_raw > 0:
            max_tok = M.RECURRENT_SLOTS + E_max
            valid_e = (raw_edges[:, 0] >= 0) & (raw_edges[:, 0] < max_tok) & (raw_edges[:, 1] >= 0) & (raw_edges[:, 1] < max_tok)
            kept = raw_edges[valid_e][:M_max]
            n_edg = len(kept)
            if n_edg > 0:
                edge_index[:n_edg] = kept[:, :2]
                edge_type[:n_edg] = kept[:, 2]
                edge_mask[:n_edg] = True

        cand_feat = np.zeros((C_max, self.cand_width), dtype=np.float32)
        cand_dsl = np.zeros((C_max, M.CARD_DSL_WIDTH), dtype=np.float32)
        cand_ent = np.full((C_max,), -1, dtype=np.int64)
        cand_seat = np.full((C_max,), -1, dtype=np.int64)
        cand_mask = np.zeros((C_max,), dtype=bool)
        cand_rules = np.zeros((C_max, cand_rule_cols, 2), dtype=np.int64)
        n_cand = min(n_cand_raw, C_max)
        if n_cand > 0:
            cand_feat[:n_cand] = raw_cf[:n_cand]
            ce = raw_ce[:n_cand].astype(np.int64)
            cand_ent[:n_cand] = np.where(ce < E_max, ce, -1)
            cand_seat[:n_cand] = raw_cs[:n_cand]
            self._fill_cand_dsl(cand_dsl[:n_cand], ent_dsl, n_ent, ce, raw_ccid[:n_cand], raw_cface[:n_cand])
            cand_rules[:n_cand] = raw_crules[:n_cand]
            cand_mask[:n_cand] = True
        else:
            cand_mask[0] = True

        is_decision = bool(flags & 1)
        is_terminal = bool(flags & 2)
        has_lp = bool(flags & 4)
        has_mixture, mixture_logprob = frame_mixture(flags, reserved, behavior_logprob)
        if is_decision and head == 0 and not 0 <= raw_single_idx < n_cand:
            raise ValueError("Decision target is outside the represented candidate set")
        single_idx = min(max(raw_single_idx, 0), max(n_cand - 1, 0))

        cand_target_mask = np.zeros((C_max,), dtype=np.float32)
        cand_free_mask = np.zeros((C_max,), dtype=np.float32)
        if head == 1:
            k = min(n_mm, n_cand)
            if k > 0:
                cand_target_mask[:k] = raw_mm[:k]
                if n_fm >= k:
                    cand_free_mask[:k] = raw_fm[:k]
                else:
                    cand_free_mask[:k] = 1.0

        pair_index = np.zeros((P_max, 2), dtype=np.int64)
        pair_mask = np.zeros((P_max,), dtype=bool)
        pair_target_mask = np.zeros((P_max,), dtype=np.float32)
        pair_free_mask = np.zeros((P_max,), dtype=np.float32)
        n_pair = 0
        if n_pair_raw > 0:
            valid_p = (raw_pairs[:, 0] >= 0) & (raw_pairs[:, 0] < E_max) & (raw_pairs[:, 1] >= 0) & (raw_pairs[:, 1] < E_max)
            orig_idx = np.flatnonzero(valid_p)[:P_max]
            n_pair = len(orig_idx)
            if n_pair > 0:
                pair_index[:n_pair] = raw_pairs[orig_idx]
                pair_mask[:n_pair] = True
                if head == 2:
                    in_mm = orig_idx < n_mm
                    if in_mm.any():
                        pair_target_mask[:n_pair][in_mm] = raw_mm[orig_idx[in_mm]]
                    in_fm = orig_idx < n_fm
                    pair_free_mask[:n_pair] = 1.0
                    if in_fm.any():
                        pair_free_mask[:n_pair][in_fm] = raw_fm[orig_idx[in_fm]]
        if n_pair == 0:
            pair_mask[0] = True

        return self._with_mixture(self._with_distillation({
            "entity_feat": ent_feat,
            "entity_dsl": ent_dsl,
            "entity_rules": entity_rules,
            "cand_rules": cand_rules,
            "entity_mask": ent_mask,
            "seat_feat": seat_feat,
            "global_feat": global_feat,
            "edge_index": edge_index,
            "edge_type": edge_type,
            "edge_mask": edge_mask,
            "cand_feat": cand_feat,
            "cand_dsl": cand_dsl,
            "cand_entity_idx": cand_ent,
            "cand_seat_idx": cand_seat,
            "cand_mask": cand_mask,
            "pair_index": pair_index,
            "pair_mask": pair_mask,
            "is_decision": np.array(is_decision, dtype=bool),
            "loss_weight": np.array(loss_weight, dtype=np.float32),
            "is_terminal": np.array(is_terminal, dtype=bool),
            "head": np.array(head, dtype=np.int64),
            "single_idx": np.array(single_idx, dtype=np.int64),
            "cand_target_mask": cand_target_mask,
            "cand_free_mask": cand_free_mask,
            "pair_target_mask": pair_target_mask,
            "pair_free_mask": pair_free_mask,
            "scalar_target": np.array(scalar_norm, dtype=np.float32),
            "outcome": np.array(outcome, dtype=np.float32),
            "aux_target": np.array([aux0, aux1, aux2, aux3], dtype=np.float32),
            "behavior_logprob": np.array(behavior_logprob, dtype=np.float32),
            "has_logprob": np.array(has_lp, dtype=bool),
            "source_kind": np.array(src_kind, dtype=np.int64),
            "temperature": np.array(temp_val, dtype=np.float32),
            "thinking_steps": np.array(thinking_steps, dtype=np.int64),
        }, flags, _pending_kind, -1, extension=buf[offset + n_fm:]), has_mixture, mixture_logprob)

    def _with_mixture(self, frame, has_mixture, mixture_logprob):
        """Opt-in (a dataset of exploration records, ``meta['behavior_mixture']``,
        `eval4 --explore-rules`): the frame's ln μ (π where it carries none) and
        whether it carries one. Frames of every other dataset are unchanged; a
        mixture in a dataset that declares none is refused."""
        if not getattr(self, "behavior_mixture", False):
            if has_mixture:
                raise ValueError("A behaviour mixture in a dataset that declares none")
            return frame
        frame["behavior_mixture_logprob"] = np.array(mixture_logprob, dtype=np.float32)
        frame["has_behavior_mixture"] = np.array(has_mixture, dtype=bool)
        return frame

    def _with_distillation(self, frame, flags, pending_kind, net_single, extension=b"", subtype=None, fired=()):
        """Opt-in (`distillation`, set by --distill-bundle): pending kind, N != R
        (`bundle_distillation_v1`, header flag bit 7), N's single-choice index
        (JSON steps only; -1 when absent), the decision's subtype code (-1 when
        unknown) and the bitmask of rule groups that fired. Subtype and groups
        index the dataset's `bundle_distillation.subtypes`/`.groups` lists; a BST4
        frame carries them in an optional trailing block `BDX1`, u8 subtype
        (255 = none), three reserved bytes, u64 group mask. Default frames are unchanged.

        A search-advantage twin (the payable menu of a searched root, in the
        `search-advantage-menus` split) ends in a `BSA1` block instead: kind u8 (1 =
        twin), three zero bytes, the root's cursor u32, four zero bytes; it gives the
        frame `twin_root_cursor` and is refused when malformed."""
        if extension[:4] == b"BSA1":
            if (len(extension) != 16 or extension[4] != 1 or any(extension[5:8]) or any(extension[12:16])):
                raise ValueError("Malformed BSA1 search-advantage twin block")
            frame["twin_root_cursor"] = np.array(int.from_bytes(extension[8:12], "little"), dtype=np.int64)
        if getattr(self, "distillation", False):
            frame["pending_kind"] = np.array(int(pending_kind), dtype=np.int64)
            frame["n_ne_r"] = np.array(bool(flags & 128), dtype=bool)
            frame["n_single_idx"] = np.array(-1 if net_single is None else int(net_single), dtype=np.int64)
            code, mask = -1, 0
            if extension[:4] == b"BDX1" and len(extension) >= 16:
                code = -1 if extension[4] == 255 else int(extension[4])
                mask = int.from_bytes(extension[8:16], "little")
            elif subtype is not None or fired:
                subtypes = getattr(self, "distill_subtypes", None) or []
                groups = getattr(self, "distill_groups", None) or []
                code = subtypes.index(subtype) if subtype in subtypes else -1
                mask = sum(1 << groups.index(g) for g in set(fired) if g in groups)
            frame["distill_subtype"] = np.array(code, dtype=np.int64)
            frame["fired_mask"] = np.array(mask, dtype=np.int64)
        return frame

    def encode_single_step(self, step_or_row: dict[str, Any] | int) -> dict[str, np.ndarray]:
        frame = self._encode_step(step_or_row)
        # Opt-in (`--distill-coarse`): a stored row's coarse answer classes, joined
        # by (game, seat, cursor) from the dataset's sidecar (training4.coarse).
        # Likewise the probe sidecar's R and N worth (training4.distill_probe), where loaded.
        sidecars = [s for s in (getattr(self, "coarse", None), getattr(self, "probes", None)) if s is not None]
        if sidecars and not isinstance(step_or_row, dict):
            index = self.store.index[int(step_or_row)]
            for sidecar in sidecars:
                sidecar.annotate(frame, int(index["game"]), int(index["seat"]), int(index["cursor"]))
        return frame

    def _encode_step(self, step_or_row: dict[str, Any] | int) -> dict[str, np.ndarray]:
        if not isinstance(step_or_row, dict):
            buf = self.store.read_raw(int(step_or_row))
            if buf[:4] == BST4_MAGIC:
                return self._encode_bst4(buf)
            st = orjson.loads(buf)
        elif "_bst4" in step_or_row:
            return self._encode_bst4(step_or_row["_bst4"])
        else:
            st = step_or_row
        state = st["state"]
        # Allocate actual lengths, then pad only this minibatch. In particular,
        # naming any card/subtype must not require a 65k-row padded tensor at
        # every ordinary priority or observation frame.
        E_max = max(1, min(len(state["entity_feat"]), self.max_entities))
        M_max = max(1, min(len(state["edges"]), self.max_edges))
        C_max = max(1, min(len(st["cand_feat"]), self.max_cands))
        P_max = max(1, min(len(st["pairs"]), self.max_pairs))

        ent_feat = np.zeros((E_max, self.entity_width), dtype=np.float32)
        ent_dsl = np.zeros((E_max, M.CARD_DSL_WIDTH), dtype=np.float32)
        ent_mask = np.zeros((E_max,), dtype=bool)

        raw_ef = state["entity_feat"]
        raw_cids = state["entity_card_ids"]
        raw_fids = state.get("entity_face_ids")
        raw_tids = state.get("entity_token_ids")
        n_ent = min(len(raw_ef), E_max)
        if n_ent > 0:
            ent_feat[:n_ent] = np.asarray(raw_ef[:n_ent], dtype=np.float32)
            cids_arr = np.asarray(raw_cids[:n_ent], dtype=np.int64)
            fids_arr = (np.asarray(raw_fids[:n_ent], dtype=np.uint8)
                        if raw_fids is not None and len(raw_fids) >= n_ent
                        else np.zeros(n_ent, dtype=np.uint8))
            if raw_fids is not None and 0 < len(raw_fids) < n_ent:
                fids_arr[:len(raw_fids)] = np.asarray(raw_fids, dtype=np.uint8)
            tids_arr = (np.asarray(raw_tids[:n_ent], dtype=np.uint16)
                        if raw_tids is not None and len(raw_tids) >= n_ent
                        else np.zeros(n_ent, dtype=np.uint16))
            if raw_tids is not None and 0 < len(raw_tids) < n_ent:
                tids_arr[:len(raw_tids)] = np.asarray(raw_tids, dtype=np.uint16)
            self._fill_entity_dsl(ent_dsl[:n_ent], cids_arr, fids_arr, tids_arr)
            ent_mask[:n_ent] = True

        seat_feat = np.asarray(state["seat_feat"], dtype=np.float32)
        global_feat = np.asarray(state["global_feat"], dtype=np.float32)

        edge_index = np.zeros((M_max, 2), dtype=np.int64)
        edge_type = np.zeros((M_max,), dtype=np.int64)
        edge_mask = np.zeros((M_max,), dtype=bool)
        raw_edges = state["edges"]
        if len(raw_edges) > 0:
            max_tok = M.RECURRENT_SLOTS + E_max
            edges_arr = np.asarray(raw_edges, dtype=np.int64)
            valid_e = (edges_arr[:, 0] >= 0) & (edges_arr[:, 0] < max_tok) & (edges_arr[:, 1] >= 0) & (edges_arr[:, 1] < max_tok)
            kept = edges_arr[valid_e][:M_max]
            n_edg = len(kept)
            if n_edg > 0:
                edge_index[:n_edg] = kept[:, :2]
                edge_type[:n_edg] = kept[:, 2]
                edge_mask[:n_edg] = True

        cand_feat = np.zeros((C_max, self.cand_width), dtype=np.float32)
        cand_dsl = np.zeros((C_max, M.CARD_DSL_WIDTH), dtype=np.float32)
        cand_ent = np.full((C_max,), -1, dtype=np.int64)
        cand_seat = np.full((C_max,), -1, dtype=np.int64)
        cand_mask = np.zeros((C_max,), dtype=bool)

        raw_cf = st["cand_feat"]
        raw_ce = st["cand_entity_idx"]
        raw_cs = st["cand_rel_seat_idx"]
        n_cand = min(len(raw_cf), C_max)
        if n_cand > 0:
            cand_feat[:n_cand] = np.asarray(raw_cf[:n_cand], dtype=np.float32)
            ce_arr = np.asarray(raw_ce[:n_cand], dtype=np.int64)
            cand_ent[:n_cand] = np.where(ce_arr < E_max, ce_arr, -1)
            cand_seat[:n_cand] = np.asarray(raw_cs[:n_cand], dtype=np.int64)
            raw_ccid = st.get("cand_card_id")
            ccid_arr = (np.asarray(raw_ccid[:n_cand], dtype=np.int64)
                        if raw_ccid is not None and len(raw_ccid) >= n_cand
                        else np.full(n_cand, M.UNKNOWN_CARD, dtype=np.int64))
            raw_cface = st.get("cand_face_id")
            cface_arr = (np.asarray(raw_cface[:n_cand], dtype=np.uint8)
                         if raw_cface is not None and len(raw_cface) >= n_cand
                         else np.full(n_cand, 255, dtype=np.uint8))
            self._fill_cand_dsl(cand_dsl[:n_cand], ent_dsl, n_ent, ce_arr, ccid_arr, cface_arr)
            cand_mask[:n_cand] = True
        else:
            cand_mask[0] = True

        if len(state["entity_rule_refs"]) != len(raw_ef) or len(st["cand_rule_refs"]) != len(raw_cf):
            raise ValueError("Missing entity/action rule references; reconvert the observation stream")
        entity_rules = self.structure.pack(state["entity_rule_refs"], E_max)
        cand_rules = self.structure.pack(st["cand_rule_refs"], C_max)

        tgt = st["target"]
        raw_mm = tgt.get("multi_mask", [])
        raw_fm = tgt.get("free_mask", [])
        head = int(st["head"])
        is_decision = bool(st.get("is_decision", True))
        loss_weight = float(st.get("loss_weight", 1.0 if is_decision else 0.0))

        # Never silently relabel an out-of-range SingleChoice target to 0 (P0-2)
        raw_single_idx = int(tgt.get("single_idx", 0))
        if is_decision and head == 0 and not 0 <= raw_single_idx < n_cand:
            raise ValueError("Decision target is outside the represented candidate set")
        else:
            single_idx = min(max(raw_single_idx, 0), max(n_cand - 1, 0))

        cand_target_mask = np.zeros((C_max,), dtype=np.float32)
        cand_free_mask = np.zeros((C_max,), dtype=np.float32)
        if head == 1:  # SubsetPick
            k = min(len(raw_mm), n_cand)
            if k > 0:
                cand_target_mask[:k] = np.asarray(raw_mm[:k], dtype=np.float32)
            if len(raw_fm) >= k and k > 0:
                cand_free_mask[:k] = np.asarray(raw_fm[:k], dtype=np.float32)
            elif k > 0:
                cand_free_mask[:k] = 1.0

        pair_index = np.zeros((P_max, 2), dtype=np.int64)
        pair_mask = np.zeros((P_max,), dtype=bool)
        pair_target_mask = np.zeros((P_max,), dtype=np.float32)
        pair_free_mask = np.zeros((P_max,), dtype=np.float32)
        raw_pairs = st["pairs"]
        n_pair = 0
        for orig_i, (b_idx, a_idx) in enumerate(raw_pairs):
            if n_pair >= P_max:
                break
            if 0 <= b_idx < E_max and 0 <= a_idx < E_max:
                pair_index[n_pair, 0] = b_idx
                pair_index[n_pair, 1] = a_idx
                pair_mask[n_pair] = True
                if head == 2:
                    if orig_i < len(raw_mm):
                        pair_target_mask[n_pair] = float(raw_mm[orig_i])
                    if len(raw_fm) > orig_i:
                        pair_free_mask[n_pair] = float(raw_fm[orig_i])
                    else:
                        pair_free_mask[n_pair] = 1.0
                n_pair += 1
        if n_pair == 0:
            pair_mask[0] = True

        aux = st.get("aux", {})
        aux_vec = np.array(
            [
                float(aux.get("turns_remaining_norm", 0.0)),
                float(aux.get("my_final_life_norm", 0.0)),
                float(aux.get("opp_min_final_life_norm", 0.0)),
                float(aux.get("next_life_delta_norm", 0.0)),
            ],
            dtype=np.float32,
        )

        prov = st.get("provenance", {})
        src_kind = parse_source_kind(prov.get("source", "House"))
        has_lp = bool(prov.get("has_logprob", False))
        temp_val = float(prov.get("temperature", 0.0))
        behavior_logprob = float(prov.get("behavior_logprob", 0.0))
        # ln μ of an explored decision; `null` where it has no behaviour
        # probability, which reads as a frame without one.
        mixture_logprob = (st.get("behavior_mixture") or {}).get("mixture_logprob")
        if mixture_logprob is None and st.get("behavior_mixture") is not None and has_lp:
            raise ValueError("An explored decision without ln μ carries a behaviour probability")

        return self._with_mixture(self._with_distillation({
            "entity_feat": ent_feat,
            "entity_dsl": ent_dsl,
            "entity_rules": entity_rules,
            "cand_rules": cand_rules,
            "entity_mask": ent_mask,
            "seat_feat": seat_feat,
            "global_feat": global_feat,
            "edge_index": edge_index,
            "edge_type": edge_type,
            "edge_mask": edge_mask,
            "cand_feat": cand_feat,
            "cand_dsl": cand_dsl,
            "cand_entity_idx": cand_ent,
            "cand_seat_idx": cand_seat,
            "cand_mask": cand_mask,
            "pair_index": pair_index,
            "pair_mask": pair_mask,
            "is_decision": np.array(is_decision, dtype=bool),
            "loss_weight": np.array(loss_weight, dtype=np.float32),
            "is_terminal": np.array(bool(st.get("is_terminal", False)), dtype=bool),
            "head": np.array(head, dtype=np.int64),
            "single_idx": np.array(single_idx, dtype=np.int64),
            "cand_target_mask": cand_target_mask,
            "cand_free_mask": cand_free_mask,
            "pair_target_mask": pair_target_mask,
            "pair_free_mask": pair_free_mask,
            "scalar_target": np.array(float(tgt["scalar_norm"]), dtype=np.float32),
            "outcome": np.array(float(st["outcome"]), dtype=np.float32),
            "aux_target": aux_vec,
            "behavior_logprob": np.array(behavior_logprob, dtype=np.float32),
            "has_logprob": np.array(has_lp, dtype=bool),
            "source_kind": np.array(src_kind, dtype=np.int64),
            "temperature": np.array(temp_val, dtype=np.float32),
            "thinking_steps": np.array(
                int(prov.get("thinking_steps", 0)), dtype=np.int64
            ),
        }, 128 if st.get("n_ne_r", False) else 0, st.get("pending_kind", 0),
            (st.get("net_answer") or {}).get("single_idx"),
            subtype=st.get("distill_subtype"), fired=st.get("fired") or ()),
            mixture_logprob is not None,
            behavior_logprob if mixture_logprob is None else float(mixture_logprob))

    def __getitem__(self, idx: int) -> dict[str, np.ndarray]:
        if idx == -1:
            # An exhausted persistent batch lane. Never shift another game's
            # state into this lane and never drop the surviving lanes' tails.
            out = {k: np.zeros_like(v) for k, v in self[0].items()}
            out["cand_mask"][:, 0] = True
            out["pair_mask"][:, 0] = True
            out["is_new_traj"] = np.array(True, dtype=bool)
            out["segment_index"] = np.array(-1, dtype=np.int64)
            return out
        seg = self.segments[idx]
        U = self.unroll_len
        encoded = [self.encode_single_step(s) for s in seg]
        pad_count = U - len(encoded)
        if pad_count > 0:
            dummy = {k: np.zeros_like(v) for k, v in encoded[-1].items()}
            dummy["is_decision"] = np.array(False, dtype=bool)
            dummy["loss_weight"] = np.array(0.0, dtype=np.float32)
            dummy["is_terminal"] = np.array(False, dtype=bool)
            dummy["has_logprob"] = np.array(False, dtype=bool)
            if "has_behavior_mixture" in dummy:
                dummy["has_behavior_mixture"] = np.array(False, dtype=bool)
            dummy["cand_mask"][0] = True
            dummy["pair_mask"][0] = True
            encoded.extend([dummy] * pad_count)

        out: dict[str, np.ndarray] = {}
        for k in encoded[0].keys():
            out[k] = padded_stack([e[k] for e in encoded])
        out["step_valid"] = np.array(
            [i < len(seg) for i in range(U)], dtype=bool
        )
        out["is_new_traj"] = np.array(self.segment_is_new_traj[idx], dtype=bool)
        out["segment_index"] = np.array(idx, dtype=np.int64)
        if hasattr(self, "ppo_cache"):
            out.update({name: array[idx] for name, array in self.ppo_cache.items()})
        cut = getattr(self, "aux_cut_rows", None)
        if cut is not None:
            # Records cut at a replay divergence: no final life or turns left (`value_prefix` markers).
            out["aux_valid"] = np.concatenate([~cut[np.asarray(seg, dtype=np.int64)], np.ones(U - len(seg), dtype=bool)])
        rating = getattr(self, "advantage_row_weights", None)
        if rating is not None:
            # `--bc-advantage-weights`: each frame's policy weight scaled by its critic-rated advantage.
            out["loss_weight"] = out["loss_weight"] * np.concatenate(
                [rating[np.asarray(seg, dtype=np.int64)], np.ones(U - len(seg), dtype=np.float32)])
        pilots = getattr(self, "pilot_segments", None)
        if pilots is not None:
            # H2: the trajectory's pilot class on every frame and its game's policy-weight scale (`h2_pilots`).
            scale, pilot = pilots
            out["loss_weight"] = out["loss_weight"] * np.float32(scale[idx])
            out["pilot_class"] = np.full(U, pilot[idx], dtype=np.int64)
        return out



#: The candidate-axis inputs of the net: the bulk of a lane's bytes (`cand_mask` and the two target masks stay wide).
MENU_INPUTS = ("cand_feat", "cand_dsl", "cand_rules", "cand_entity_idx", "cand_seat_idx")
#: Candidate-axis entries a dataset's sidecar adds (`--distill-coarse`: one class per candidate); they travel
#: like `MENU_INPUTS` where the batch has them.
MENU_EXTRAS = ("coarse_class",)


def menu_keys(keys):
    """The entries of `keys` with a candidate axis that a long lane must not pad batch-wide."""
    return [key for key in (*MENU_INPUTS, *MENU_EXTRAS) if key in keys]


#: Prefix of the long-menu lanes' own `MENU_INPUTS` in a batch collated with a `menu_limit`.
LONG_PREFIX = "long_"


def collate_trajectories(batch: list[dict[str, np.ndarray]], menu_limit: int = 0) -> dict[str, torch.Tensor]:
    """The lanes of `batch` stacked, padded to the batch's widest of everything.

    With a `menu_limit`, the lanes whose longest menu has more candidates than it do not widen
    `MENU_INPUTS` (one name-a-card frame offers over 16,000 candidates and would pad every frame of
    every lane to them, B17): those inputs are padded to the other lanes' menus, and the long lanes' own
    arrive unpadded in `long_*` entries (`long_lane` their lane numbers, `long_width` their menus,
    each `long_<input>` the lanes' `[U, menu, ...]` side by side along the menu axis).
    `expand_menus` puts a batch back to the one every lane's width gives."""
    sizes = [int(b["cand_mask"].sum(-1).max()) for b in batch]
    long = [i for i, size in enumerate(sizes) if menu_limit > 0 and size > menu_limit]
    out: dict[str, torch.Tensor] = {}
    menu = menu_keys(batch[0])
    for k in batch[0].keys():
        if long and k in menu:
            arrays = [np.zeros_like(b[k][:, :1]) if i in long else b[k] for i, b in enumerate(batch)]
            # The long lanes' own entries differ in their trailing extents too (rules per candidate): zero-padded
            # to the widest of them, as `padded_stack` pads the whole batch.
            own = [batch[i][k] for i in long]
            rest = [max(a.shape[axis] for a in own) for axis in range(2, own[0].ndim)]
            own = [np.pad(a, [(0, 0), (0, 0)] + [(0, r - a.shape[2 + j]) for j, r in enumerate(rest)]) for a in own]
            out[LONG_PREFIX + k] = torch.from_numpy(np.concatenate(own, axis=1))
        else:
            arrays = [b[k] for b in batch]
        out[k] = torch.from_numpy(padded_stack(arrays))
    if long:
        out[LONG_PREFIX + "lane"] = torch.tensor(long, dtype=torch.long)
        out[LONG_PREFIX + "width"] = torch.tensor([sizes[i] for i in long], dtype=torch.long)
    return trim_padding(out)


def expand_menus(host: dict[str, torch.Tensor], lanes: list[int] | None = None) -> dict[str, torch.Tensor]:
    """`host` as `collate_trajectories` gives it without a menu limit, or just its `lanes` of it, their
    candidate padding trimmed to them. A batch without long lanes is returned as it is."""
    if lanes is None and LONG_PREFIX + "lane" not in host:
        return host
    size = host["step_valid"].shape[0]
    rows = torch.arange(size) if lanes is None else torch.as_tensor(lanes, dtype=torch.long)
    out = {}
    for key, value in host.items():
        if key.startswith(LONG_PREFIX):
            continue
        if not torch.is_tensor(value) or value.ndim < 1 or value.shape[0] != size:
            raise ValueError(f"Batch entry {key!r} has no lane axis to split")
        out[key] = value if lanes is None else value.index_select(0, rows)
    if LONG_PREFIX + "lane" not in host:
        return out
    present = out["cand_mask"].any(dim=(0, 1))
    width = max(1, int(present.nonzero()[-1].item()) + 1) if present.any() else 1
    for key in ("cand_mask", "cand_target_mask", "cand_free_mask"):
        out[key] = out[key][:, :, :width]
    long = host[LONG_PREFIX + "lane"].tolist()
    widths = host[LONG_PREFIX + "width"].tolist()
    starts = {lane: sum(widths[:i]) for i, lane in enumerate(long)}
    for key in menu_keys(out):
        short = out[key]
        full = torch.zeros((short.shape[0], short.shape[1], width, *short.shape[3:]), dtype=short.dtype)
        used = min(width, short.shape[2])
        full[:, :, :used] = short[:, :, :used]
        for row, lane in enumerate(rows.tolist()):
            if lane in starts:
                n = min(width, widths[long.index(lane)])
                full[row] = 0
                own = host[LONG_PREFIX + key][:, starts[lane]:starts[lane] + n]
                full[(row, slice(None), slice(0, n)) + tuple(slice(0, d) for d in own.shape[2:])] = own
        out[key] = full
    return out


def trim_padding(out: dict[str, torch.Tensor]) -> dict[str, torch.Tensor]:
    """Dynamic per-batch trimming along E, M, C, P: the padding columns no lane of the batch uses."""
    ent_any = out["entity_mask"].any(dim=(0, 1))
    e_trim = max(1, int(ent_any.nonzero()[-1].item()) + 1) if ent_any.any() else 1
    out["entity_feat"] = out["entity_feat"][:, :, :e_trim]
    out["entity_rules"] = out["entity_rules"][:, :, :e_trim]
    out["entity_dsl"] = out["entity_dsl"][:, :, :e_trim]
    out["entity_mask"] = out["entity_mask"][:, :, :e_trim]

    edg_any = out["edge_mask"].any(dim=(0, 1))
    m_trim = max(1, int(edg_any.nonzero()[-1].item()) + 1) if edg_any.any() else 1
    out["edge_index"] = out["edge_index"][:, :, :m_trim]
    out["edge_type"] = out["edge_type"][:, :, :m_trim]
    out["edge_mask"] = out["edge_mask"][:, :, :m_trim]

    cnd_any = out["cand_mask"].any(dim=(0, 1))
    c_trim = max(1, int(cnd_any.nonzero()[-1].item()) + 1) if cnd_any.any() else 1
    out["cand_feat"] = out["cand_feat"][:, :, :c_trim]
    out["cand_rules"] = out["cand_rules"][:, :, :c_trim]
    out["cand_dsl"] = out["cand_dsl"][:, :, :c_trim]
    out["cand_entity_idx"] = out["cand_entity_idx"][:, :, :c_trim]
    out["cand_seat_idx"] = out["cand_seat_idx"][:, :, :c_trim]
    out["cand_mask"] = out["cand_mask"][:, :, :c_trim]
    out["cand_target_mask"] = out["cand_target_mask"][:, :, :c_trim]
    out["cand_free_mask"] = out["cand_free_mask"][:, :, :c_trim]

    par_any = out["pair_mask"].any(dim=(0, 1))
    p_trim = max(1, int(par_any.nonzero()[-1].item()) + 1) if par_any.any() else 1
    out["pair_index"] = out["pair_index"][:, :, :p_trim]
    out["pair_mask"] = out["pair_mask"][:, :, :p_trim]
    out["pair_target_mask"] = out["pair_target_mask"][:, :, :p_trim]
    out["pair_free_mask"] = out["pair_free_mask"][:, :, :p_trim]

    return out


def _adopt_forked_store(_worker_id: int) -> None:
    from torch.utils.data import get_worker_info
    get_worker_info().dataset.store.adopt_forked()


#: Batches the native service writes ahead of the one the caller works on.
NATIVE_BATCHES_AHEAD = 1
#: The methods whose frames native collation reproduces; a dataset that overrides one encodes its own.
NATIVE_ENCODER = ("__getitem__", "encode_single_step", "_encode_step", "_encode_bst4", "_with_mixture",
                  "_with_distillation")


def native_collation_refusal(dataset) -> str | None:
    """Why native collation cannot reproduce `dataset`'s batches, or None where it can."""
    if not isinstance(dataset, TrajectoryDataset4) or any(
            getattr(type(dataset), name) is not getattr(TrajectoryDataset4, name) for name in NATIVE_ENCODER):
        return "a dataset that encodes its own frames"
    if getattr(dataset, "distillation", False):
        return "distillation fields"
    if getattr(dataset, "advantage_row_weights", None) is not None:
        return "advantage-weighted frames"
    if getattr(dataset, "aux_cut_rows", None) is not None:
        return "auxiliary masks of cut records"
    if any(getattr(dataset, name, None) is not None for name in ("coarse", "probes")):
        return "sidecar annotations"
    return None


def native_collation_config(dataset) -> dict:
    """The encoder's constants the native service reads (`collate::Config`), and where segment 0's
    frames lie: an exhausted lane is padded like it."""
    from trajectory_store4.collation import frame_locations
    return dict(unroll=dataset.unroll_len, mixture=bool(getattr(dataset, "behavior_mixture", False)),
                max_entities=dataset.max_entities, max_edges=dataset.max_edges, max_cands=dataset.max_cands,
                max_pairs=dataset.max_pairs, recurrent_slots=M.RECURRENT_SLOTS,
                entity_width=dataset.entity_width, cand_width=dataset.cand_width, dsl_width=M.CARD_DSL_WIDTH,
                unknown_card=M.UNKNOWN_CARD,
                segment0=frame_locations(dataset.store.index, dataset.segments[0]) if dataset.segments else [])


def native_lane(dataset, segment, part=0) -> dict:
    """One lane of a native request: `dataset`'s segment, of the service's dataset `part`."""
    from trajectory_store4.collation import frame_locations
    return {"part": part, "index": int(segment), "new": bool(dataset.segment_is_new_traj[segment]),
            "frames": frame_locations(dataset.store.index, dataset.segments[segment])}


def _target_rows(cache, indices) -> dict[str, torch.Tensor]:
    """The policy-target cache's rows of a batch, zeros in an exhausted lane, as `__getitem__`
    adds them and `collate_trajectories` stacks them."""
    ids = np.asarray(indices, dtype=np.int64)
    live = ids >= 0
    rows = {}
    for name, array in cache.items():
        stacked = np.zeros((len(ids), *array.shape[1:]), dtype=array.dtype)
        stacked[live] = array[ids[live]]
        rows[name] = torch.from_numpy(stacked)
    return rows


class BatchFailure:
    """A batch `collated_batches(..., tolerant=True)` could not build: `reason` says why. The
    caller quarantines what the batch held and reads on."""

    def __init__(self, reason):
        self.reason = str(reason)

    def __repr__(self):
        return f"BatchFailure({self.reason!r})"


#: Consecutive restarts of a native service that ended, in a tolerant stream, before it gives up.
NATIVE_RESTARTS = 3


def _native_collated_batches(dataset, batches, threads, tolerant=False):
    """`collated_batches` by the native service (`trajectory_store4.collation`): the same
    tensors, bit for bit; the target cache's rows are added here. `dataset.native_ahead` (default
    `NATIVE_BATCHES_AHEAD`) batches are requested ahead of the one the caller works on.

    `tolerant`: a batch the service refuses is yielded as a `BatchFailure`, and a service that ended
    is restarted at the next batch (that batch and those in flight fail), at most `NATIVE_RESTARTS`
    times in a row."""
    from trajectory_store4.collation import BatchRefused, CollationService, frame_locations
    refusal = native_collation_refusal(dataset)
    if refusal is not None:
        raise ValueError(f"Native collation cannot read {refusal}; use the Python collation")
    ahead = max(1, int(getattr(dataset, "native_ahead", 0) or NATIVE_BATCHES_AHEAD))

    def lanes(indices):
        if any(segment < -1 for segment in indices):
            raise ValueError("A batch lane names no segment")
        return [None if segment == -1 else native_lane(dataset, segment) for segment in indices]

    def start():
        return CollationService([(dataset.store, dataset.data_dir)], native_collation_config(dataset), threads)

    service = start()
    sent, restarts, failed = 0, 0, {}
    try:
        for number, indices in enumerate(batches):
            while sent < len(batches) and sent <= number + ahead:
                try:
                    request = lanes(batches[sent])
                except ValueError as error:
                    if not tolerant:
                        raise
                    failed[sent] = error   # never asked for: the service answers the others in order
                    sent += 1
                    continue
                try:
                    service.request(sent, request)
                except ValueError:
                    if not tolerant:
                        raise
                    break   # the service ended: `receive` below finds it and restarts it
                sent += 1
            if number in failed:
                yield indices, BatchFailure(failed.pop(number))
                continue
            try:
                batch = service.receive()
            except BatchRefused as error:
                if not tolerant:
                    raise
                yield indices, BatchFailure(error)
                continue
            except ValueError as error:
                if not tolerant or restarts >= NATIVE_RESTARTS:
                    raise
                # The service ended: this batch and those requested after it are lost with it.
                service.close()
                restarts += 1
                service, sent = start(), number + 1
                failed = {}
                yield indices, BatchFailure(error)
                continue
            restarts = 0
            if hasattr(dataset, "ppo_cache"):
                batch.update(_target_rows(dataset.ppo_cache, indices))
            yield indices, batch
    finally:
        service.close()


def collated_batches(dataset, batches, tolerant=False):
    """`(indices, collate_trajectories(...))` for each list of segment indices, in order.

    With `dataset.native_collation` set (threads), the native service decodes, pads and writes
    each batch, one ahead of the caller (`_native_collated_batches`). Otherwise
    `dataset.collate_workers` forked DataLoader workers encode and collate them, where the
    attribute is set; else this process does. The batches are the same every way. Workers
    read through the store mapping this process verified, and each holds at most one finished
    batch in shared memory at a time.

    `tolerant` (native and in-process collation): a batch that cannot be built is yielded as a
    `BatchFailure` instead of ending the stream.
    """
    batches = [list(indices) for indices in batches]
    threads = getattr(dataset, "native_collation", 0)
    if threads and batches:
        yield from _native_collated_batches(dataset, batches, threads, tolerant)
        return
    workers = min(getattr(dataset, "collate_workers", 0), len(batches))
    if workers < 1 or tolerant:
        for indices in batches:
            try:
                batch = collate_trajectories([dataset[index] for index in indices])
            except (ValueError, KeyError, IndexError, OSError) as error:
                if not tolerant:
                    raise
                batch = BatchFailure(error)
            yield indices, batch
        return
    from torch.utils.data import DataLoader
    dataset.store.open_for_forked_workers()
    loader = DataLoader(dataset, batch_sampler=batches, collate_fn=collate_trajectories, num_workers=workers,
                        multiprocessing_context="fork", prefetch_factor=1, worker_init_fn=_adopt_forked_store)
    yield from zip(batches, loader)
