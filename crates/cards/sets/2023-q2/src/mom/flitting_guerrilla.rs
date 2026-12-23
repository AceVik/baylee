//! Flitting Guerrilla — {2}{B} — Creature — Faerie Rogue
//! Oracle: Flying
//! Oracle: When this creature dies, each player mills two cards. Then you may exile this card. When you do, put target creature or battle card from your graveyard on top of your library. (To mill two cards, a player puts the top two cards of their library into their graveyard.)
//! Set: MOM #105 — March of the Machine | Scryfall ID: 9184bc57-0a16-4abf-a13a-6a03a175c28a | Oracle ID: 24dbddad-998b-4755-b356-4c8aca3592b1
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CREATURE_OR_BATTLE: Filter = Filter::HasType(TypeSet::CREATURE.union(TypeSet::BATTLE));

const RALLIED: TargetSpec = TargetSpec::CardInGraveyard(&CREATURE_OR_BATTLE, PlayerRel::You);

card!(
    index = index::FLITTING_GUERRILLA,
    oracle_id = "24dbddad-998b-4755-b356-4c8aca3592b1",
    scryfall_id = "9184bc57-0a16-4abf-a13a-6a03a175c28a",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Flitting Guerrilla",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::FAERIE, subtypes::creature::ROGUE],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::Dies(&Filter::This),
        &[
            Effect::Mill {
                amount: Amount::Fixed(2),
                target: PlayerRel::EachPlayer
            },
            Effect::MayDo {
                effects: &[Effect::ExileSource]
            },
            Effect::ReflexiveTrigger {
                when: ReflexiveWhen::Event(ReflexiveEvent::ExiledThis),
                once: true,
                condition: None,
                targets: Some(TargetReq::one(RALLIED)),
                remember: TriggerRemember::None,
                effects: &[Effect::GraveyardToTop { target: RALLIED }]
            }
        ]
    ),],
);
