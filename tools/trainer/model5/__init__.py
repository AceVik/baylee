"""BayleeAI v5: gated relational processing over the provisional Encoder7 ABI."""
from dataclasses import dataclass
import torch
from torch import nn
from model4.activation_checkpoint import checkpoint_activation
import model4 as V4
from model4.config import *

MODEL_VERSION = 5
ARCHITECTURE = "baylee_ai_v5_relational_v1"
CANDIDATE_ARCHITECTURE = "baylee_ai_v5_relational_v2_candidate_v2"
DECODER_ARCHITECTURE = "baylee_ai_v5_relational_v2_candidate_v3"
ARCHITECTURES = {1: ARCHITECTURE, 2: "baylee_ai_v5_relational_v2"}
CANDIDATE_ARCHITECTURES = {2: CANDIDATE_ARCHITECTURE, 3: DECODER_ARCHITECTURE}


THINKING_FIELDS = ("thinking_revision", "scratchpad_steps", "deliberation_steps", "deliberation_width",
                   "deliberation_heads", "deliberation_candidates", "deliberation_feedback")


def architecture_for_config(cfg):
    # The label names the relational and candidate revisions the loaders bind
    # to. Thinking revision 2 lives inside the graph behind the same tensors,
    # so it is declared in the configuration, not in the label.

    if cfg.candidate_context_revision in CANDIDATE_ARCHITECTURES:
        return CANDIDATE_ARCHITECTURES[cfg.candidate_context_revision]
    return ARCHITECTURES[cfg.relational_revision]


@dataclass
class Config5(V4.Config4):
    candidate_context_revision: int = 1
    relational_revision: int = 1
    relational_steps: int = 2
    relational_width: int = 160
    # Revision 3 only: attention layers from each candidate into the board.
    candidate_decoder_layers: int = 2
    # Thinking revision 2: deliberation over the answers (`model5.deliberation`).
    # The runtime depth K then counts deliberation steps; the scratchpad keeps
    # the depth its trunk was trained with.
    thinking_revision: int = 1
    scratchpad_steps: int = 2
    deliberation_steps: int = 4
    deliberation_width: int = 256
    deliberation_heads: int = 8
    deliberation_candidates: int = 16
    deliberation_feedback: bool = True

    def __post_init__(self):
        super().__post_init__()
        if self.global_feat_width == 82 and self.relational_revision != 2:
            raise ValueError('Encoder9 width82 requires relational revision2')
        if type(self.candidate_context_revision) is not int or self.candidate_context_revision not in (1, 2, 3):
            raise ValueError("Unsupported candidate context revision")
        if self.candidate_context_revision >= 2 and self.relational_revision != 2:
            raise ValueError("Candidate context revision2+ requires relational revision2")
        if self.candidate_context_revision == 3 and self.global_feat_width != 80:
            raise ValueError("Candidate decoder revision3 is an Encoder7/8 contract")
        if type(self.candidate_decoder_layers) is not int or not 1 <= self.candidate_decoder_layers <= 4:
            raise ValueError("candidate_decoder_layers must be between one and four")
        if self.relational_revision not in ARCHITECTURES:
            raise ValueError("Unsupported relational revision")
        if self.relational_steps not in (0, 1, 2, 3, 4):
            raise ValueError("relational_steps must be between zero and four")
        if self.relational_width < 1:
            raise ValueError("relational_width must be positive")
        if type(self.thinking_revision) is not int or self.thinking_revision not in (1, 2):
            raise ValueError("Unsupported thinking revision")
        if self.thinking_revision == 2:
            if self.relational_revision != 2:
                raise ValueError("Thinking revision2 requires relational revision2")
            if not 0 <= self.scratchpad_steps <= self.max_thinking_steps:
                raise ValueError("scratchpad_steps must lie within the thinking steps")
            if not 1 <= self.deliberation_steps <= self.max_thinking_steps:
                raise ValueError("deliberation_steps must lie within the thinking steps")

    def to_dict(self) -> dict:
        """Archived configurations stay as they were written: the thinking
        fields appear only where revision 2 is declared."""
        values = super().to_dict()
        if self.thinking_revision == 1:
            for key in THINKING_FIELDS:
                del values[key]
        return values


from .relational_v1 import RelationalProcessor
from .relational_v2 import RelationalProcessorV2
from .candidate_decoder import CandidateDecoderLayer
from .deliberation import Deliberation, warmstart_thinking


class PlayerNet5(V4.PlayerNet4):
    def __init__(self, cfg: Config5):
        cfg.__post_init__()
        super().__init__(cfg)
        with torch.random.fork_rng(devices=[]):
            processor = RelationalProcessor if cfg.relational_revision == 1 else RelationalProcessorV2
            self.relational = processor(cfg)
            if cfg.candidate_context_revision >= 2:
                self.cand_context_gate = nn.Linear(2 * cfg.d_model, cfg.d_model)
                nn.init.zeros_(self.cand_context_gate.weight)
                nn.init.zeros_(self.cand_context_gate.bias)
            if cfg.candidate_context_revision == 3:
                self.cand_decoder = nn.ModuleList(
                    CandidateDecoderLayer(cfg.d_model, cfg.n_heads, 2 * cfg.d_model)
                    for _ in range(cfg.candidate_decoder_layers))
            if cfg.thinking_revision == 2:
                self.deliberation = Deliberation(
                    cfg.d_model, cfg.deliberation_width, cfg.deliberation_heads, cfg.deliberation_steps,
                    cfg.deliberation_candidates, cfg.deliberation_feedback)

    def scratchpad_limit(self, steps):
        if self.cfg.thinking_revision == 1:
            return steps
        return self.cfg.scratchpad_steps if steps > 0 else 0

    def scratchpad_depth(self, thinking_steps):
        if self.cfg.thinking_revision == 1:
            return thinking_steps
        return thinking_steps.clamp(max=1) * self.cfg.scratchpad_steps

    def thinking_keys(self, z_out, board, pad_mask):
        """Thinking revision 2: the thought-through summary slots, then every entity."""
        if self.cfg.thinking_revision != 2:
            return None
        return torch.cat([z_out.to(board.dtype), board[..., RECURRENT_SLOTS:, :]], dim=-2), pad_mask

    def candidate_decoder_keys(self, z_out, board, pad_mask):
        """Revision 3: the thought-through summary slots, then every entity."""
        if self.cfg.candidate_context_revision != 3:
            return None
        return torch.cat([z_out.to(board.dtype), board[..., RECURRENT_SLOTS:, :]], dim=-2), pad_mask

    def decode_candidates(self, hidden, keys):
        if keys is None:
            return hidden
        tokens, pad = keys
        # Candidates never attend to one another, so a huge menu (naming a
        # card offers thousands) is decoded exactly in bounded slices. Each
        # slice is its own checkpoint: its attention is recomputed alone in
        # backward instead of staying alive until the unroll's backward.
        parts = [hidden] if torch.jit.is_tracing() else hidden.split(512, dim=-2)
        if self.cfg.activation_checkpointing and (self.training or getattr(self, "checkpoint_during_eval", False)) and torch.is_grad_enabled():
            decoded = [checkpoint_activation(self._decode_candidates, part, tokens, pad,
                                             offload_inputs=getattr(self, "offload_checkpoint_inputs", False))
                       for part in parts]
        else:
            decoded = [self._decode_candidates(part, tokens, pad) for part in parts]
        return decoded[0] if len(decoded) == 1 else torch.cat(decoded, dim=-2)

    def _decode_candidates(self, hidden, tokens, pad):
        for layer in self.cand_decoder:
            hidden = layer(hidden, tokens, pad)
        return hidden

    def relational_tokens(self, tokens, edge_index, edge_type, edge_mask, present, entity_feat):
        if self.cfg.relational_steps == 0:
            return tokens
        # Encoder7 f122 already encodes public grouped-object multiplicity.
        raw_count = entity_feat[..., 122].clamp(min=0)
        count = (torch.cat((torch.zeros_like(tokens[:, :RECURRENT_SLOTS, 0]), torch.log1p(raw_count)), 1)
                 if self.cfg.relational_revision == 1 else
                 torch.cat((torch.ones_like(tokens[:, :RECURRENT_SLOTS, 0]), raw_count), 1))
        arguments = (tokens, edge_index, edge_type, edge_mask, present, count)
        if self.cfg.activation_checkpointing and (self.training or getattr(self, "checkpoint_during_eval", False)) and torch.is_grad_enabled():
            return checkpoint_activation(
                self.relational, *arguments,
                offload_inputs=getattr(self, "offload_checkpoint_inputs", False),
            )
        return self.relational(*arguments)


def warmstart_from_v4(state_dict, net):
    """Explicit new-experiment transfer; never use this to repair a v5 checkpoint."""
    upgraded = V4.upgrade_state_dict_to_v7(state_dict, net)
    expected = net.state_dict()
    base = {k for k in expected if not k.startswith('relational.')}
    if set(upgraded) != base:
        raise ValueError("V4 warmstart has missing or unexpected parameters")
    return {**upgraded, **{k: v for k, v in expected.items() if k.startswith('relational.')}}

upgrade_state_dict_to_v7 = V4.upgrade_state_dict_to_v7


def warmstart_candidate_context(state_dict, net):
    """Explicit weights-only transfer after validating the source config/identity.

    The caller must start a fresh optimizer, scheduler and recurrent lanes.
    Never use this to repair or resume a checkpoint with a different identity.
    """
    if net.cfg.candidate_context_revision not in (2, 3) or net.cfg.relational_revision != 2:
        raise ValueError("Candidate context warmstart requires v5 relational2 candidate2 or 3")
    expected = net.state_dict()
    gate = {"cand_context_gate.weight", "cand_context_gate.bias"}
    decoder = {key for key in expected if key.startswith("cand_decoder.")}
    # A revision-2 source already learned its gate; a revision-1 source starts it at zero.
    added = (decoder | gate) - set(state_dict)
    if set(state_dict) != set(expected) - added or not added or not decoder <= added:
        raise ValueError("Candidate warmstart has missing or unexpected source tensors")
    for key, value in state_dict.items():
        if value.shape != expected[key].shape or value.dtype != expected[key].dtype:
            raise ValueError(f"Candidate warmstart tensor differs: {key}")
    # Fresh decoder weights keep their zero output projections: the source's
    # logits are reproduced exactly until the first update.
    return {**state_dict, **{key: torch.zeros_like(expected[key]) for key in added & gate},
            **{key: expected[key] for key in added & decoder}}


def warmstart_encoder9(state_dict, net):
    """Fresh E7/E8 transfer; new X inputs require trunk learning, not frozen head PPO.

    Zero columns preserve the old tensor function on the same first80 inputs.
    This does not promise E7-to-E9 behavioral equality: E8 context semantics differ.
    Caller must discard optimizer/scheduler/sampler/H state.
    """
    if net.cfg.global_feat_width != 82 or net.cfg.relational_revision != 2:
        raise ValueError('Encoder9 transfer requires width82 relational2')
    expected = net.state_dict()
    if set(state_dict) != set(expected):
        raise ValueError('Encoder9 transfer parameter keys differ')
    transferred = {}
    for key, target in expected.items():
        source = state_dict[key]
        if key == 'global_proj.0.weight':
            if source.shape != (target.shape[0], 80) or source.dtype != target.dtype:
                raise ValueError('Encoder9 transfer requires width80 source global projection')
            value = torch.zeros_like(target)
            value[:, :80] = source
            transferred[key] = value
        else:
            if source.shape != target.shape or source.dtype != target.dtype:
                raise ValueError(f'Encoder9 transfer tensor differs: {key}')
            transferred[key] = source
    return transferred


def warmstart_pilot_table_extend(state_dict, net, source_classes):
    """A net with a pilot table (terra12) to one whose class list continues it (terra12b): every weight and every row is kept, the rows
    of the new classes are zero. The table has a row per class and a last row for 'unknown', so that row moves to the new last place.
    With a zero row a seat of a new class computes what an 'unknown'-free source computed; the source's classes must be a prefix."""
    target_classes = list(net.cfg.pilot_classes)
    source_classes = list(source_classes)
    if net.pilot_table is None or target_classes[:len(source_classes)] != source_classes or len(target_classes) < len(source_classes):
        raise ValueError('Pilot extension needs the source classes as a prefix of the target classes')
    key = 'pilot_table.weight'
    expected = net.state_dict()
    if set(state_dict) != set(expected):
        raise ValueError('Pilot extension parameter keys differ')
    old = state_dict[key]
    if old.shape[0] != len(source_classes) + 1 or old.shape[1:] != expected[key].shape[1:]:
        raise ValueError('Pilot extension source table has the wrong shape')
    transferred = {}
    for name, target in expected.items():
        if name == key:
            table = torch.zeros_like(target)
            table[:len(source_classes)] = old[:len(source_classes)]
            table[-1] = old[-1]
            transferred[name] = table
            continue
        source = state_dict[name]
        if source.shape != target.shape or source.dtype != target.dtype:
            raise ValueError(f'Pilot extension tensor differs: {name}')
        transferred[name] = source
    return transferred


def warmstart_encoder11(state_dict, net):
    """Encoder 10 to 11: the rows widen, and the new input columns start at zero.

    Every weight of the source is kept and the weights of the appended entity
    and candidate columns are exactly zero, so on any Encoder 10 input padded
    with the new columns (whatever they hold) the network computes what the
    source computed. They learn from the first update. Caller discards the
    optimizer, scheduler, sampler and recurrent state.
    """
    cfg = net.cfg
    if (cfg.entity_feat_width, cfg.cand_feat_width) != (M_ENTITY11, M_CAND11) or cfg.global_feat_width != 80:
        raise ValueError('Encoder11 transfer requires the widened entity and candidate rows')
    expected = net.state_dict()
    if set(state_dict) != set(expected):
        raise ValueError('Encoder11 transfer parameter keys differ')
    widths = {'entity_proj.0.weight': V4.ENTITY_FEAT_WIDTH, 'cand_proj.0.weight': V4.CAND_FEAT_WIDTH}
    transferred = {}
    for key, target in expected.items():
        source = state_dict[key]
        if key in widths:
            if source.shape != (target.shape[0], widths[key]) or source.dtype != target.dtype:
                raise ValueError(f'Encoder11 transfer requires the Encoder 10 width in {key}')
            value = torch.zeros_like(target)
            value[:, :widths[key]] = source
            transferred[key] = value
        else:
            if source.shape != target.shape or source.dtype != target.dtype:
                raise ValueError(f'Encoder11 transfer tensor differs: {key}')
            transferred[key] = source
    return transferred


M_ENTITY11, M_CAND11 = V4.ENTITY_FEAT_WIDTH11, V4.CAND_FEAT_WIDTH11


def warmstart_pilot_table(state_dict, net):
    """A net without a pilot table to one with it: every weight is kept and the table is zero.

    The pilot vector is added to a seat's token, so with a zero table the network computes exactly what
    the source computed on any input. The source must have the target's configuration apart from
    `pilot_classes`. Caller discards the optimizer, scheduler, sampler and recurrent state."""
    expected = net.state_dict()
    table = {key for key in expected if key.startswith('pilot_table.')}
    if net.pilot_table is None or table != {'pilot_table.weight'}:
        raise ValueError('Pilot transfer needs a net with a pilot table')
    if set(state_dict) != set(expected) - table:
        raise ValueError('Pilot transfer parameter keys differ')
    transferred = {}
    for key, target in expected.items():
        if key in table:
            transferred[key] = torch.zeros_like(target)
            continue
        source = state_dict[key]
        if source.shape != target.shape or source.dtype != target.dtype:
            raise ValueError(f'Pilot transfer tensor differs: {key}')
        transferred[key] = source
    return transferred
