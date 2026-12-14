//! Resolve only the actions and text the server's current projection allows.
//! Coordinates themselves are never a reason to rebuild the view.

use baylee_client_core::{Lang, i18n::Phrase};
use baylee_world_protocol::{
    Item, Notice, Npc, NpcRole, People, Quest, Slot, Snapshot, Words, Zone,
};

pub(crate) const SLOTS: [Slot; 5] = [
    Slot::Head,
    Slot::Neck,
    Slot::Feet,
    Slot::Shoulders,
    Slot::Ring,
];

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
        Zone::Dungeon => Phrase::WorldDungeon,
    }
}

pub(crate) fn item_name(item: Item) -> Phrase {
    match item {
        Item::Band => Phrase::WorldBand,
        Item::Charm => Phrase::WorldCharm,
        Item::Boots => Phrase::WorldBoots,
        Item::Mantle => Phrase::WorldMantle,
        Item::Pauldrons => Phrase::WorldPauldrons,
        Item::Crown => Phrase::WorldCrown,
        Item::Hood => Phrase::WorldHood,
    }
}

pub(crate) fn slot_name(slot: Slot) -> Phrase {
    match slot {
        Slot::Ring => Phrase::WorldSlotRing,
        Slot::Neck => Phrase::WorldSlotNeck,
        Slot::Feet => Phrase::WorldSlotFeet,
        Slot::Head => Phrase::WorldSlotHead,
        Slot::Shoulders => Phrase::WorldSlotShoulders,
    }
}

pub(crate) fn ancestry(people: People) -> Phrase {
    match people {
        People::Human => Phrase::WorldHuman,
        People::Catfolk => Phrase::WorldCatfolk,
        People::Elf => Phrase::WorldElf,
        People::Dwarf => Phrase::WorldDwarf,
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
        Notice::ChatInvalid => Phrase::WorldChatInvalid,
        Notice::ChatLimited => Phrase::WorldChatLimited,
    }
}

pub(crate) fn npc(view: &Snapshot, id: u16) -> Option<&Npc> {
    view.npcs.iter().find(|npc| npc.id == id)
}

/// Prices can differ within one zone. A hint in an empty pack cell
/// names the lowest current offer and never creates a purchase intent.
pub(crate) fn local_offer(view: &Snapshot, item: Item) -> Option<(&Npc, u16)> {
    view.npcs
        .iter()
        .flat_map(|npc| npc.offers.iter().map(move |offer| (npc, offer)))
        .filter(|(_, offer)| offer.item == item)
        .map(|(npc, offer)| (npc, offer.price))
        .min_by_key(|(npc, price)| (*price, npc.id))
}

pub(crate) fn leader(view: &Snapshot) -> bool {
    view.party
        .first()
        .is_none_or(|first| first.id == view.me.id)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Goal {
    Accept(u16),
    Win(Option<u16>),
    Complete(u16),
    Travel(Zone),
}

impl Goal {
    pub(crate) fn for_quest(view: &Snapshot, quest: &Quest) -> Self {
        // Prefer a crossing straight to the goal. In a connected realm of
        // three regions the only alternative is through the third region.
        if let Some(target) = view.quest_zone
            && target != view.me.zone
            && let Some(exit) = view.exits.iter().min_by_key(|exit| exit.to != target)
        {
            return Self::Travel(exit.to);
        }
        if view.me.active != Some(quest.id) {
            Self::Accept(quest.from)
        } else if quest.win && !view.me.won {
            Self::Win(quest.enemy)
        } else {
            Self::Complete(quest.to)
        }
    }

    pub(crate) fn targets(self, npc: &Npc) -> bool {
        match self {
            Self::Accept(id) | Self::Complete(id) => npc.id == id,
            Self::Win(id) => npc.role == NpcRole::Enemy && id.is_none_or(|id| id == npc.id),
            Self::Travel(_) => false,
        }
    }

    pub(crate) fn instruction(self, view: &Snapshot, lang: Lang) -> String {
        let target = || view.npcs.iter().find(|npc| self.targets(npc));
        match self {
            Self::Travel(to) => travel(to, lang),
            Self::Accept(_) | Self::Complete(_) => target().map_or_else(
                || Phrase::WorldObjective.text(lang).into(),
                |npc| Phrase::WorldSpeak.fill(lang, &[words(&npc.name, lang)]),
            ),
            Self::Win(id) => match (id, target()) {
                (_, None) => Phrase::WorldEnemyReturns.text(lang).into(),
                (Some(_), Some(npc)) => {
                    Phrase::WorldDefeatEnemy.fill(lang, &[words(&npc.name, lang)])
                }
                (None, Some(_)) => Phrase::WorldDefeat.text(lang).into(),
            },
        }
    }
}

pub(crate) fn travel(to: Zone, lang: Lang) -> String {
    Phrase::WorldTravel.fill(lang, &[zone_name(to).text(lang)])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Prompt {
    Talk(u16),
    Travel(Zone),
}

impl Prompt {
    pub(crate) fn nearby(view: &Snapshot) -> Option<Self> {
        if view.paused || view.battling || view.proposal.is_some() {
            return None;
        }
        let here = view.me.at;
        let gates = view
            .exits
            .iter()
            .filter(|exit| view.can_reach(exit.at))
            .map(|exit| (here.distance_squared(exit.at), 0, Self::Travel(exit.to)));
        let locals = view
            .npcs
            .iter()
            .filter(|target| view.can_reach(target.at))
            .map(|npc| (here.distance_squared(npc.at), npc.id, Self::Talk(npc.id)));
        // A guide can stand inside a gate's interaction radius. Walking
        // right up to either one must offer the corresponding action.
        gates
            .chain(locals)
            .min_by_key(|&(distance, id, _)| (distance, id))
            .map(|(_, _, prompt)| prompt)
    }
}
