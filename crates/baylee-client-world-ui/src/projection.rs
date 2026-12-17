//! Resolve only the actions and text the server's current projection allows.
//! Coordinates themselves are never a reason to rebuild the view.

use baylee_client_core::{Lang, i18n::Phrase};
use baylee_world_client_core::AtlasTrip;
use baylee_world_protocol::{
    Item, Notice, Npc, NpcRole, People, Quest, Rarity, Slot, Snapshot, Words, Zone,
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
        Zone::Meadow => Phrase::WorldMeadow,
        Zone::Fen => Phrase::WorldFen,
        Zone::Ridge => Phrase::WorldRidge,
        Zone::Capital => Phrase::WorldCapital,
        Zone::Harbor => Phrase::WorldHarbor,
        Zone::Frost => Phrase::WorldFrost,
        Zone::Gorge => Phrase::WorldGorge,
        Zone::Bloom => Phrase::WorldBloom,
        Zone::Summit => Phrase::WorldSummit,
    }
}

/// Short district names for the portrait, map pins and illustrated cards.
pub(crate) fn district(zone: Zone) -> Phrase {
    match zone {
        Zone::Capital => Phrase::WorldHighTown,
        Zone::Harbor => Phrase::WorldDocks,
        other => zone_name(other),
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
        Item::FrostSignet => Phrase::WorldFrostSignet,
        Item::BriarBand => Phrase::WorldBriarBand,
        Item::SunSeal => Phrase::WorldSunSeal,
        Item::Eclipse => Phrase::WorldEclipse,
        Item::BoneTorc => Phrase::WorldBoneTorc,
        Item::Tideglass => Phrase::WorldTideglass,
        Item::EmberHeart => Phrase::WorldEmberHeart,
        Item::OracleEye => Phrase::WorldOracleEye,
        Item::Swiftsteps => Phrase::WorldSwiftsteps,
        Item::Irontreads => Phrase::WorldIrontreads,
        Item::Firewalkers => Phrase::WorldFirewalkers,
        Item::Voidsteps => Phrase::WorldVoidsteps,
        Item::BoarCap => Phrase::WorldBoarCap,
        Item::StarCirclet => Phrase::WorldStarCirclet,
        Item::SunMask => Phrase::WorldSunMask,
        Item::ThornDiadem => Phrase::WorldThornDiadem,
        Item::MossCape => Phrase::WorldMossCape,
        Item::StormGuard => Phrase::WorldStormGuard,
        Item::GriffinGuard => Phrase::WorldGriffinGuard,
        Item::PhoenixCloak => Phrase::WorldPhoenixCloak,
        Item::Nightveil => Phrase::WorldNightveil,
        Item::Beeswax => Phrase::WorldBeeswax,
        Item::MoonPetal => Phrase::WorldMoonPetal,
        Item::Shard => Phrase::WorldShard,
        Item::Amber => Phrase::WorldAmber,
        Item::FirePlume => Phrase::WorldFirePlume,
        Item::Emberstone => Phrase::WorldEmberstone,
        Item::Pearl => Phrase::WorldPearl,
        Item::TreetopVillage => Phrase::WorldTreetopVillage,
        Item::HeroicIntervention => Phrase::WorldHeroicIntervention,
        Item::Hexdrinker => Phrase::WorldHexdrinker,
        Item::FaerieConclave => Phrase::WorldFaerieConclave,
    }
}

pub(crate) fn rarity_name(rarity: Rarity) -> Phrase {
    match rarity {
        Rarity::Normal => Phrase::WorldRarityNormal,
        Rarity::Magic => Phrase::WorldRarityMagic,
        Rarity::Rare => Phrase::WorldRarityRare,
        Rarity::Legendary => Phrase::WorldRarityLegendary,
        Rarity::Mythic => Phrase::WorldRarityMythic,
    }
}

pub(crate) fn rarity_color(rarity: Rarity) -> bevy::prelude::Color {
    let [red, green, blue] = rarity.rgb();
    bevy::prelude::Color::srgb_u8(red, green, blue)
}

pub(crate) fn slot_name(slot: Slot) -> Phrase {
    match slot {
        Slot::Ring => Phrase::WorldSlotRing,
        Slot::Neck => Phrase::WorldSlotNeck,
        Slot::Feet => Phrase::WorldSlotFeet,
        Slot::Head => Phrase::WorldSlotHead,
        Slot::Shoulders => Phrase::WorldSlotShoulders,
        Slot::Cargo => Phrase::WorldSlotCargo,
    }
}

pub(crate) fn ancestry(people: People) -> Phrase {
    match people {
        People::Human => Phrase::WorldHuman,
        People::Catfolk => Phrase::WorldCatfolk,
        People::Elf => Phrase::WorldElf,
        People::Dwarf => Phrase::WorldDwarf,
        People::Foxfolk => Phrase::WorldFoxfolk,
        People::Riverfolk => Phrase::WorldRiverfolk,
        People::Stoneborn => Phrase::WorldStoneborn,
        People::Vampire => Phrase::WorldVampire,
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
        Notice::Sold => Phrase::EchoesSold,
        Notice::BagFull => Phrase::WorldBagFull,
        Notice::PickedUp => Phrase::AdventClaimed,
        Notice::Completed => Phrase::WorldCompleted,
        Notice::Invited => Phrase::WorldInvited,
        Notice::Exchanged => Phrase::WorldExchanged,
        Notice::ChatInvalid => Phrase::WorldChatInvalid,
        Notice::ChatLimited => Phrase::WorldChatLimited,
        Notice::DeckConflict => Phrase::ExpeditionConflict,
        Notice::DuelSent => Phrase::WorldDuelSent,
        Notice::DuelDeclined => Phrase::WorldDuelDeclined,
        Notice::DuelWon => Phrase::WorldDuelWon,
        Notice::DuelLost => Phrase::WorldDuelLost,
        Notice::DuelDraw => Phrase::WorldDuelDraw,
        Notice::WatchUnavailable => Phrase::WorldWatchUnavailable,
        Notice::RallyUnavailable => Phrase::WorldRallyUnavailable,
    }
}

pub(crate) fn npc(view: &Snapshot, id: u16) -> Option<&Npc> {
    view.npcs.iter().find(|npc| npc.id == id)
}

/// Reserved opponents stay visible at the Duel Seal. The public participant
/// identifies the table even when the targeted creature is a reinforcement.
pub(crate) fn opponent_table(view: &Snapshot, id: u16) -> Option<uuid::Uuid> {
    view.arenas
        .iter()
        .find(|arena| arena.enemy == Some(id) || arena.reinforcements.contains(&id))?
        .players
        .first()
        .copied()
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
        // The realm's public graph also describes remote forks. A quest in
        // the vault can be several crossings away, in either direction.
        if let Some(target) = view.quest_zone
            && let Some(next) = view.routes.next(view.me.zone, target)
            && view.exits.iter().any(|exit| exit.to == next)
        {
            return Self::Travel(next);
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

/// A shortcut used from across town first approaches the private gate.
/// The return itself carries no coordinates and requires a second press.
pub(crate) fn portal_action(view: &Snapshot) -> Option<baylee_world_protocol::Command> {
    use baylee_world_protocol::Command;
    if view.me.zone != Zone::Town {
        return Some(Command::TownPortal);
    }
    let place = view.me.portal?;
    Some(if view.can_reach_portal(place.town) {
        Command::TownPortal
    } else {
        Command::Move(place.town)
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Prompt {
    Talk(u16),
    Challenge(u16),
    Watch(uuid::Uuid),
    Travel(Zone),
    Trail(AtlasTrip),
    Portal(Zone),
    Waypoint,
}

impl Prompt {
    pub(crate) fn nearby(view: &Snapshot) -> Option<Self> {
        if view.paused || view.battling || view.committed() {
            return None;
        }
        let here = view.me.at;
        let waypoint = view.waypoint();
        let public = view
            .can_reach_portal(waypoint)
            .then(|| (here.distance_squared(waypoint), 0, Self::Waypoint));
        let gates = view.exits.iter().filter_map(|exit| {
            let end = exit.trail_end();
            // A signpost in the middle of an extended trail only starts
            // the walk. The realm moves the hero across at the far border.
            if end == exit.at {
                return view
                    .can_reach(end)
                    .then(|| (here.distance_squared(end), 0, Self::Travel(exit.to)));
            }
            let walk = Self::Trail(AtlasTrip::Exit(view.me.zone, exit.to));
            [exit.at, end]
                .into_iter()
                .filter(|&at| view.can_reach(at))
                .map(|at| here.distance_squared(at))
                .min()
                .map(|distance| (distance, 0, walk))
        });
        let locals = view
            .npcs
            .iter()
            .filter(|target| view.can_reach(target.at))
            .map(|npc| {
                let action = if npc.role == NpcRole::Enemy {
                    opponent_table(view, npc.id).map_or(Self::Challenge(npc.id), Self::Watch)
                } else {
                    Self::Talk(npc.id)
                };
                (here.distance_squared(npc.at), npc.id, action)
            });
        let portal = view
            .me
            .portal
            .filter(|place| view.can_reach_portal(place.town))
            .map(|place| {
                (
                    here.distance_squared(place.town),
                    0,
                    Self::Portal(place.origin),
                )
            });
        // A guide can stand inside a gate's interaction radius. Walking
        // right up to either one must offer the corresponding action.
        gates
            .chain(portal)
            .chain(public)
            .chain(locals)
            .min_by_key(|&(distance, id, _)| (distance, id))
            .map(|(_, _, prompt)| prompt)
    }
}
