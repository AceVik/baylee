//! Neerdiv, Devious Diver — {2}{U} — Legendary Creature — Merfolk Rogue
//! Oracle: Whenever Neerdiv becomes tapped, target player mills cards equal to its power.
//! Oracle: Whenever you cast a spell from your graveyard or activate an ability of a card in your graveyard, draw a card and put a +1/+1 counter on Neerdiv.
//! Set: J25 #36 — Foundations Jumpstart | Scryfall ID: 070e0081-b0fe-4417-b943-d0496e3b8cd7 | Oracle ID: b015ec84-95b9-4010-afef-d9d0cacb98dd
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_SPELL_FROM_YOUR_GRAVEYARD: Filter = Filter::And(&[
    Filter::CastFromZone(ZoneRef::Graveyard),
    Filter::OwnedByYou,
    Filter::ControlledByYou,
]);

static CARD_IN_YOUR_GRAVEYARD: Filter =
    Filter::And(&[Filter::InZone(ZoneRef::Graveyard), Filter::OwnedByYou]);

const DRAW_AND_GROW: &[Effect] = &[
    Effect::draw(1),
    Effect::AddCounterFilter {
        filter: &Filter::This,
        kind: CounterKind::P1P1,
        amount: Amount::Fixed(1),
    },
];

// The second sentence is written as two triggers: no one event is both a
// cast and an activation, so either half triggers once where the text does.
card!(
    index = index::NEERDIV_DEVIOUS_DIVER,
    oracle_id = "b015ec84-95b9-4010-afef-d9d0cacb98dd",
    scryfall_id = "070e0081-b0fe-4417-b943-d0496e3b8cd7",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Neerdiv, Devious Diver",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::MERFOLK, subtypes::creature::ROGUE],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::BecomesTapped(&Filter::This),
            &[Effect::Mill {
                amount: Amount::SourcePower,
                target: PlayerRel::Chosen
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
        ),
        triggered!(
            Trigger::SpellCast(&YOUR_SPELL_FROM_YOUR_GRAVEYARD),
            DRAW_AND_GROW
        ),
        triggered!(
            Trigger::AbilityActivated {
                filter: &CARD_IN_YOUR_GRAVEYARD,
                who: PlayerRel::You,
                tap_cost: None,
                mana_ability: None
            },
            DRAW_AND_GROW
        ),
    ],
);
