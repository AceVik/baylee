"""Who sat each seat: pilot classes, their vocabulary, and the per-history logit offsets they get.

A critic fitted on games Baylee, the house, language models and humans played reads one position
differently by who sits where: in a game Terra plays against Baylee, Terra's view needs a plus and
Baylee's a minus. `seated_pilots` of convert4's ready markers names each seat's class: `baylee`,
`house`, `llm:<model>@<effort>`, `human` or `unknown`. Each history gets its own seat's class and
its opponents' (`mixed` where they differ); a logit offset per class, for the value and for the move
value, is learned in training only. Domain 0, Baylee's seat against anything, never gets one: the
saved heads are calibrated for it without.
"""
import json

import torch

BAYLEE, HOUSE, HUMAN, UNKNOWN, MIXED = 'baylee', 'house', 'human', 'unknown', 'mixed'
FIXED = (BAYLEE, HOUSE, HUMAN, UNKNOWN, MIXED)
KIND = 'critic5_pilot_offsets_v1'


def normalize(text):
    """A marker's pilot class, or `unknown` for anything it does not name."""
    if not isinstance(text, str):
        return UNKNOWN
    text = text.strip()
    if text in (BAYLEE, HOUSE, HUMAN, UNKNOWN):
        return text
    model, _, effort = text[len('llm:'):].partition('@')
    if text.startswith('llm:') and model and effort:
        return text
    return UNKNOWN


def seat_classes(seated, seat):
    """`(own, opponents)` of seat `seat` in a game whose marker listed `seated` (a class per seat):
    the seat's class and its opponents' (`mixed` where they differ, `unknown` without any)."""
    classes = [normalize(entry) for entry in seated]
    if not 0 <= seat < len(classes):
        return UNKNOWN, UNKNOWN
    others = {entry for number, entry in enumerate(classes) if number != seat}
    return classes[seat], (others.pop() if len(others) == 1 else MIXED if others else UNKNOWN)


class Vocabulary:
    """The classes the data names, `baylee` first (the class that never gets an offset); built from
    the data and saved in the checkpoint."""

    def __init__(self, classes):
        extra = sorted(set(classes) - {BAYLEE})
        self.classes = [BAYLEE] + extra

    @classmethod
    def from_list(cls, classes):
        vocabulary = cls([])
        if not classes or classes[0] != BAYLEE or len(set(classes)) != len(classes):
            raise ValueError('A pilot vocabulary starts with baylee and names each class once')
        vocabulary.classes = list(classes)
        return vocabulary

    def find(self, name):
        """The class's index, -1 where the vocabulary has not met it."""
        return self.classes.index(name) if name in self.classes else -1

    def index(self, name):
        """The class's index; a class the vocabulary has not met reads as `unknown` (or `baylee`,
        which takes no offset, where even that is absent)."""
        found = self.find(name)
        return found if found >= 0 else max(self.find(UNKNOWN), 0)

    def __len__(self):
        return len(self.classes)


class PilotOffsets(torch.nn.Module):
    """Four learnable tables over the vocabulary: the value's offset for a history's own seat class and
    for its opponents' class, and the move value's two. A history whose own class is `baylee` takes
    none of them (domain 0), whatever its opponents were; the offsets are zero at the start."""

    def __init__(self, vocabulary):
        super().__init__()
        self.vocabulary = vocabulary
        self.table = torch.nn.ParameterDict({name: torch.nn.Parameter(torch.zeros(len(vocabulary)))
                                             for name in ('own_value', 'opp_value', 'own_move', 'opp_move')})

    def offsets(self, own, opponent):
        """`(value, move)` logit offsets `[...]` for class indices `own` and `opponent` (long tensors)."""
        free = (own != 0).to(self.table['own_value'].dtype)
        value = free * (self.table['own_value'][own] + self.table['opp_value'][opponent])
        move = free * (self.table['own_move'][own] + self.table['opp_move'][opponent])
        return value, move

    def extended(self, vocabulary):
        """The same tables over `vocabulary` (a superset of this one's classes, `baylee` first): the
        classes this one knows keep their numbers, new ones start at zero."""
        other = PilotOffsets(vocabulary)
        with torch.no_grad():
            for name, table in self.table.items():
                for index, label in enumerate(self.vocabulary.classes):
                    other.table[name][vocabulary.classes.index(label)] = table[index]
        return other

    def report(self):
        return {name: dict(zip(self.vocabulary.classes, table.detach().cpu().tolist()))
                for name, table in self.table.items()}

    def state(self):
        return dict(kind=KIND, classes=list(self.vocabulary.classes),
                    tables={name: table.detach().cpu() for name, table in self.table.items()})

    def load(self, state):
        if state.get('kind') != KIND or list(state['classes']) != self.vocabulary.classes:
            raise ValueError('Pilot offsets of another vocabulary')
        with torch.no_grad():
            for name, table in self.table.items():
                table.copy_(state['tables'][name])


def vocabulary_json(vocabulary):
    return json.dumps(vocabulary.classes)
