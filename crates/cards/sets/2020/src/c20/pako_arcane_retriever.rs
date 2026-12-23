//! Pako, Arcane Retriever — {3}{R}{G} — Legendary Creature — Elemental Dog
//! Oracle: Partner with Haldan, Avid Arcanist
//! Oracle: Haste
//! Oracle: Whenever Pako attacks, exile the top card of each player's library and put a fetch counter on each of them. Put a +1/+1 counter on Pako for each noncreature card exiled this way.
//! Set: C20 #13 — Commander 2020 | Scryfall ID: 066c8f63-52e6-475e-8d27-6ee37e92fc05 | Oracle ID: 680a3e17-5144-4e97-bc59-9f5fc3ad6514
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::counters;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::index;
use baylee_core::generated::subtypes;

static HALDAN: Filter = Filter::Named("Haldan, Avid Arcanist");

card!(
    index = index::PAKO_ARCANE_RETRIEVER,
    oracle_id = "680a3e17-5144-4e97-bc59-9f5fc3ad6514",
    scryfall_id = "066c8f63-52e6-475e-8d27-6ee37e92fc05",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red]),
    commander = CommanderRule::Legendary,
    partner = PartnerKind::PartnerWith(index::HALDAN_AVID_ARCANIST),
    keywords = KeywordSet::HASTE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Pako, Arcane Retriever",
        mana_cost = mana!("{3}{R}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ELEMENTAL, subtypes::creature::DOG],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::SearchLibraryOf {
                library: PlayerRel::Chosen,
                owner_searches: true,
                filter: &HALDAN,
                mana_value: None,
                finds: &[Find::HAND],
                optional: true
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
        ),
        // Each top card is turned over where it lies, so that the exile itself can put
        // the counter on it.
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[
                Effect::CaptureAffected {
                    first: &[Effect::ForEachPlayer {
                        players: PlayerRel::EachPlayer,
                        effects: &[Effect::PeekAndReveal {
                            library: PlayerRel::EventPlayer,
                            count: Amount::Fixed(1),
                            reveal_all: true,
                            reveal_chosen: false,
                            filter: &Filter::Any,
                            min_pick: 0,
                            max_pick: 0,
                            picked: PeekPickDest::StayOnTop,
                            rest: PeekRestDest::StayInOrder,
                            if_picked: &[]
                        }]
                    }],
                    then: &[Effect::ForEachRemembered {
                        filter: &Filter::Any,
                        effects: &[Effect::ExileTargetsWithCounters {
                            target: TargetSpec::EventObject,
                            kind: counters::FETCH,
                            n: 1
                        }]
                    }]
                },
                Effect::AddCounterSource {
                    kind: CounterKind::P1P1,
                    amount: Amount::ThisWay(ThisWay::ExiledFromLibrary(&Filter::NONCREATURE))
                }
            ]
        ),
    ],
);
