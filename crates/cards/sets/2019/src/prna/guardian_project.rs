//! Guardian Project — {3}{G} — Enchantment
//! Oracle: Whenever a nontoken creature you control enters, if it doesn't have the same name as another creature you control or a creature card in your graveyard, draw a card.
//! Set: RVR #146 — Ravnica Remastered | Scryfall ID: 2c523ef7-d6c4-4887-9a4e-0c2bc6f63676 | Oracle ID: 4f9e07ae-6341-4b46-9f77-f17ab659d266
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static NEWCOMER: Filter = Filter::And(&[Filter::YOUR_CREATURE, Filter::Not(&Filter::IsToken)]);
/// "If it doesn't have the same name as another creature you control or a
/// creature card in your graveyard."
const A_NEW_NAME: Condition = Condition::ObjectMatches {
    what: &TargetSpec::EventObject,
    filter: &Filter::Not(&Filter::Or(&[
        Filter::Shares(
            Shared::Name,
            SharedWith::AnotherPermanent(&Filter::YOUR_CREATURE),
        ),
        Filter::Shares(
            Shared::Name,
            SharedWith::CardInYourGraveyard(&Filter::CREATURE),
        ),
    ])),
};

card!(
    index = index::GUARDIAN_PROJECT,
    oracle_id = "4f9e07ae-6341-4b46-9f77-f17ab659d266",
    scryfall_id = "2c523ef7-d6c4-4887-9a4e-0c2bc6f63676",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Guardian Project",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&NEWCOMER),
        &[Effect::draw(1)],
        condition = Some(A_NEW_NAME)
    ),],
);
