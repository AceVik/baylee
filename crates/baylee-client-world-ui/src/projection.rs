//! Resolve only the actions and text the server's current projection allows.
//! Coordinates themselves are never a reason to rebuild the view.

use baylee_client_core::{Lang, i18n::Phrase};
use baylee_world_protocol::{Item, Notice, Npc, Quest, Snapshot, Words, Zone, near};

pub(crate) const SLOTS: [Item; 3] = [Item::Band, Item::Charm, Item::Boots];

pub(crate) fn words(value: &Words, lang: Lang) -> &str {
    if lang == Lang::De && !value.de.is_empty() {
        &value.de
    } else {
        &value.en
    }
}

pub(crate) fn zone_name(zone: Zone) -> Phrase {
    match zone {
        Zone::Town => Phrase::WorldTown,
        Zone::Forest => Phrase::WorldForest,
    }
}

pub(crate) fn destination(zone: Zone) -> Phrase {
    zone_name(match zone {
        Zone::Forest => Zone::Town,
        Zone::Town => Zone::Forest,
    })
}

pub(crate) fn item_name(item: Item) -> Phrase {
    match item {
        Item::Band => Phrase::WorldBand,
        Item::Charm => Phrase::WorldCharm,
        Item::Boots => Phrase::WorldBoots,
    }
}

pub(crate) fn notice(message: Notice) -> Phrase {
    match message {
        Notice::TooFar => Phrase::WorldTooFar,
        Notice::Unavailable => Phrase::EchoesUnavailable,
        Notice::Poor => Phrase::WorldInsufficient,
        Notice::Owned => Phrase::WorldOwned,
        Notice::Objective => Phrase::WorldObjective,
        Notice::Party => Phrase::WorldPartyError,
        Notice::Busy => Phrase::WorldBusy,
        Notice::Interrupted => Phrase::WorldInterrupted,
        Notice::Victory => Phrase::EchoesWon,
        Notice::Defeat => Phrase::EchoesLost,
        Notice::Draw => Phrase::EchoesDraw,
        Notice::Purchased => Phrase::WorldPurchased,
        Notice::Completed => Phrase::WorldCompleted,
        Notice::Invited => Phrase::WorldInvited,
        Notice::Exchanged => Phrase::WorldExchanged,
    }
}

pub(crate) fn npc(view: &Snapshot, id: u16) -> Option<&Npc> {
    view.npcs.iter().find(|npc| npc.id == id)
}

pub(crate) fn leader(view: &Snapshot) -> bool {
    view.party
        .first()
        .is_none_or(|first| first.id == view.me.id)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Goal {
    Accept(u16),
    Win,
    Complete(u16),
}

impl Goal {
    pub(crate) fn for_quest(view: &Snapshot, quest: &Quest) -> Self {
        if view.me.active != Some(quest.id) {
            Self::Accept(quest.from)
        } else if quest.win && !view.me.won {
            Self::Win
        } else {
            Self::Complete(quest.to)
        }
    }

    pub(crate) fn instruction(self, view: &Snapshot, lang: Lang) -> String {
        match self {
            Self::Accept(id) | Self::Complete(id) => {
                if let Some(target) = npc(view, id) {
                    Phrase::WorldSpeak.fill(lang, &[words(&target.name, lang)])
                } else {
                    travel(view, lang)
                }
            }
            Self::Win => Phrase::WorldDefeat.text(lang).into(),
        }
    }
}

pub(crate) fn travel(view: &Snapshot, lang: Lang) -> String {
    Phrase::WorldTravel.fill(lang, &[destination(view.me.zone).text(lang)])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Prompt {
    Talk(u16),
    Travel,
}

impl Prompt {
    pub(crate) fn nearby(view: &Snapshot) -> Option<Self> {
        if view.paused || view.battling || view.proposal.is_some() {
            return None;
        }
        let here = view.me.at;
        if near(here, view.exit) {
            return Some(Self::Travel);
        }
        view.npcs
            .iter()
            .filter(|target| near(here, target.at))
            .min_by_key(|target| (here.distance_squared(target.at), target.id))
            .map(|target| Self::Talk(target.id))
    }
}
