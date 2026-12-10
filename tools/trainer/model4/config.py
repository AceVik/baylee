"""V4 tensor contracts and configurable model dimensions."""
from dataclasses import asdict, dataclass, field
import torch

RECURRENT_SLOTS = 9
MAX_SEATS = 8
MAX_ENTITIES = 1024
MAX_EDGES = 8192
MAX_CANDIDATES = 65535
MAX_PAIRS = 65535
ENCODER_VERSION = 7
DSL_VERSION = 2
UNKNOWN_CARD = 2**32 - 1
TRAJECTORY_VERSION = 2
SAMPLING_VERSION = 2
MODEL_VERSION = 3
ENTITY_FEAT_WIDTH = 128
CARD_DSL_WIDTH = 160
SEAT_FEAT_WIDTH = 64
GLOBAL_FEAT_WIDTH = 80
CAND_FEAT_WIDTH = 48
# Encoder 11 appends columns to the entity rows (`features11`) and the
# candidate rows; the Encoder 7 prefix is unchanged.
ENTITY_FEAT_WIDTH11 = 169
CAND_FEAT_WIDTH11 = 53
NUM_EDGE_TYPES = 14

# Shared seat_feat column indices (must match `crates/baylee-train/src/features4.rs:encode_seats4`)
SEAT_FEAT_PRESENT = 0
SEAT_FEAT_SELF = 1
SEAT_FEAT_TEAMMATE = 2
SEAT_FEAT_OPPONENT = 3
SEAT_FEAT_LOST = 4

INPUT_NAMES = (
    "entity_feat",
    "entity_dsl",
    "entity_mask",
    "seat_feat",
    "global_feat",
    "edge_index",
    "edge_type",
    "edge_mask",
    "cand_feat",
    "cand_entity_idx",
    "cand_seat_idx",
    "cand_mask",
    "pair_index",
    "pair_mask",
    "cand_dsl",
    "entity_rules",
    "cand_rules",
    "h_in",
    "thinking_steps",
)

OUTPUT_NAMES = (
    "h_out",
    "cand_logits",
    "pair_logits",
    "scalar_pred",
    "value",
)


@dataclass
class Config4:
    global_feat_width: int = GLOBAL_FEAT_WIDTH
    # Encoder 11 widens the entity and candidate rows. Archived configurations
    # stay as they were written: the two appear only where they differ.
    entity_feat_width: int = ENTITY_FEAT_WIDTH
    cand_feat_width: int = CAND_FEAT_WIDTH
    structure_width: int = 128
    d_model: int = 512
    n_layers: int = 8
    n_heads: int = 8
    d_ff: int = 2048
    dropout: float = 0.0
    activation_checkpointing: bool = False
    default_thinking_steps: int = 2
    max_thinking_steps: int = 8
    # The pilot classes of a net with a pilot table (`pilot_table`): one row per class and a last row
    # for `unknown`. Part of the checkpoint's identity; absent where the net has no table.
    pilot_classes: list = field(default_factory=list)

    def __post_init__(self):
        if (type(self.pilot_classes) is not list or len(set(self.pilot_classes)) != len(self.pilot_classes)
                or not all(type(name) is str and name for name in self.pilot_classes)):
            raise ValueError('pilot_classes is a list of distinct class names')
        if type(self.global_feat_width) is not int or self.global_feat_width not in (80, 82):
            raise ValueError('Unsupported global feature width')
        if self.entity_feat_width not in (ENTITY_FEAT_WIDTH, ENTITY_FEAT_WIDTH11) or \
                self.cand_feat_width not in (CAND_FEAT_WIDTH, CAND_FEAT_WIDTH11) or \
                (self.entity_feat_width == ENTITY_FEAT_WIDTH11) != (self.cand_feat_width == CAND_FEAT_WIDTH11):
            raise ValueError('Unsupported entity/candidate feature widths')

    def to_dict(self) -> dict:
        values = asdict(self)
        if self.entity_feat_width == ENTITY_FEAT_WIDTH:
            del values['entity_feat_width'], values['cand_feat_width']
        if not self.pilot_classes:
            del values['pilot_classes']
        return values


def symlog(x: torch.Tensor) -> torch.Tensor:
    return torch.sign(x) * torch.log1p(torch.abs(x))
