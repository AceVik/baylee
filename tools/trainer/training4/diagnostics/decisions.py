"""Per-decision rows (JSON Lines) for diagnose_policy4 --decisions-out; analysis lives in Rust (policy_flips4).

Stable decision key = (game, seat, cursor): `diag_game`, `diag_seat`, `diag_cursor` come from the BST4 header
(`game_id`, `seat`, `step_cursor`), i.e. the dataset's own identity of a frame, independent of batching, model
and device. Two runs over the same data/split produce identical key sets.

Candidate feature layout relied on (Rust `crates/baylee-train/src/features4/candidates.rs`; width 48 for encoder 7,
53 for encoder 11 whose 5 extra columns are `features11/mod.rs:105-124`, READ/SIDE/OWN/TEAMMATE/OPPONENT):
  slots 0..15 are kind flags, written `c.feat[k] = 1.0` (candidates.rs:29 pass, :38 cancel cast, :52 play land,
  :66 cast spell, :96 activate mana ability, :110 activate ability, :130 take granted action). Slots >=6 are
  reused by other pending kinds (e.g. :314 ChooseCards/Discard, :341 YesNo, :356 ChooseColor, :369 ChoosePlayer,
  :381 ChoosePile), so the kind name is (pending kind, first set slot among 0..15).
  feat[16..] are per-kind parameters, e.g. :111 ActivateAbility ability index/8, :166 ChooseManaAbility option idx/16.
The source card id is NOT in cand_feat (Candidate4.card_id is only used to build cand_dsl), so identity is given by
`entity_idx` (index into the frame's entity table; equal only within one frame, which is what a target-vs-predicted
comparison needs) and `card_sig` = crc32 of (cand_dsl row, cand_rules row), equal for the same card face in any frame
(different cards with an identical structure summary may collide; all-empty rows give null).
"""
import json
import zlib
import numpy as np
import torch
from .data import PENDING_NAMES

KIND_SLOTS = 16
PRIORITY_SLOT_NAMES = {0:'PassPriority',1:'CancelCast',2:'PlayLand',3:'CastSpell',4:'ActivateAbility',
                       5:'ActivateManaAbility',8:'TakeGrantedAction'}
HEADS = {0:'single',1:'subset',2:'pair'}


def pending_name(pending):
    return PENDING_NAMES[pending] if 0 <= pending < len(PENDING_NAMES) else ('GameOver' if pending == 27 else f'Unknown{pending}')


def candidate_kind(feat, pending):
    """Name '<Pending>/<ActionKind or slotN>' from the first kind flag set among feat[0..16]."""
    flags = np.nonzero(np.asarray(feat[:KIND_SLOTS]) > .5)[0]
    if not len(flags):
        return f'{pending_name(pending)}/none'
    slot = int(flags[0])
    name = PRIORITY_SLOT_NAMES.get(slot, f'slot{slot}') if pending == 0 else f'slot{slot}'
    return f'{pending_name(pending)}/{name}'


def _sig(batch, b, t, index):
    dsl, rules = batch['cand_dsl'][b, t, index], batch['cand_rules'][b, t, index]
    if not bool(dsl.any()) and not bool(rules.any()):
        return None
    return format(zlib.crc32(rules.numpy().tobytes(), zlib.crc32(dsl.numpy().tobytes())), '08x')


def _candidate(batch, b, t, index, pending):
    feat = batch['cand_feat'][b, t, index].float().numpy()
    return dict(index=index, kind=candidate_kind(feat, pending), entity_idx=int(batch['cand_entity_idx'][b, t, index]),
                card_sig=_sig(batch, b, t, index), feat=[round(float(v), 6) for v in feat])


def decision_rows(host, cand_logits, pair_logits, provenance):
    """host: collated CPU batch [B,U,...]; cand_logits [B,U,C], pair_logits [B,U,P] (float, CPU)."""
    take = lambda key: host[key]
    valid, decision = take('step_valid'), take('is_decision')
    eligible = valid & decision & (take('loss_weight') > 0) & (take('source_kind') != 2)
    width = cand_logits.shape[-1]
    counts = take('diag_candidates')
    cmask = take('cand_mask')[..., :width] & (torch.arange(width) < counts[..., None])
    logits = cand_logits.masked_fill(~cmask, -1e9)
    logp = torch.log_softmax(logits, -1)
    top2 = logits.topk(min(2, width), -1).values
    margin = top2[..., 0] - (top2[..., 1] if width > 1 else torch.zeros_like(top2[..., 0]))
    predicted = logits.argmax(-1)
    rows = []
    pair_width = pair_logits.shape[-1]
    for b, t in eligible.nonzero().tolist():
        head, pending, game = int(take('head')[b, t]), int(take('diag_pending')[b, t]), int(take('diag_game')[b, t])
        row = dict(game=game, seat=int(take('diag_seat')[b, t]), cursor=int(take('diag_cursor')[b, t]),
                   head=HEADS.get(head), pending=pending, pending_name=pending_name(pending),
                   format=provenance.formats.get(game), source=provenance.sources.get(game),
                   source_kind=int(take('source_kind')[b, t]), weight=float(take('loss_weight')[b, t]))
        if head == 0:
            n = int(cmask[b, t].sum())
            if n <= 1:
                continue
            target = min(max(int(take('single_idx')[b, t]), 0), width - 1)
            pred = int(predicted[b, t])
            row.update(n_cand=n, target=target, pred=pred, lp_target=float(logp[b, t, target]),
                       lp_pred=float(logp[b, t, pred]), margin=float(margin[b, t]),
                       target_cand=_candidate(host, b, t, target, pending), pred_cand=_candidate(host, b, t, pred, pending))
        elif head in (1, 2):
            prefix, raw, scores = ('cand', counts, cand_logits) if head == 1 else ('pair', take('diag_pairs'), pair_logits)
            w = scores.shape[-1]
            mask = take(prefix + '_mask')[b, t, :w] & (torch.arange(w) < raw[b, t])
            free = (take(prefix + '_free_mask')[b, t, :w] > 0) & mask
            if not bool(free.any()):
                continue
            truth = take(prefix + '_target_mask')[b, t, :w] > .5
            row.update(n_free=int(free.sum()), exact=bool((((scores[b, t] > 0) == truth) | ~free).all()))
        else:
            continue
        rows.append(row)
    return rows


class DecisionWriter:
    """Collects rows over all batches; writes JSON Lines with a header line, refusing duplicate keys."""
    def __init__(self, provenance):
        self.provenance = provenance
        self.rows, self._keys, self._cand, self._pair = [], set(), [], []

    def step(self, output):
        self._cand.append(output[1].detach().float())
        self._pair.append(output[2].detach().float())

    @staticmethod
    def _stack(values):
        width = max(v.shape[-1] for v in values)
        return torch.stack([torch.nn.functional.pad(v, (0, width - v.shape[-1]), value=-1e9) for v in values], 1).cpu()

    def finish_batch(self, host):
        # Pruned/narrow heads differ in width between frames; padding is masked out, never predicted.
        cand, pair = (self._stack(values) for values in (self._cand, self._pair))
        self._cand.clear();self._pair.clear()
        for row in decision_rows(host, cand, pair, self.provenance):
            key = (row['game'], row['seat'], row['cursor'], row['head'])
            if key in self._keys:
                raise ValueError(f'Duplicate decision key {key}')
            self._keys.add(key)
            self.rows.append(row)

    def write(self, path, header):
        with open(path, 'w') as stream:
            stream.write(json.dumps(dict(kind='header', **header), allow_nan=False) + '\n')
            for row in self.rows:
                stream.write(json.dumps(dict(kind='decision', **row), allow_nan=False) + '\n')
