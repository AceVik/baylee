//! Guild Summit as rules revision 5 holds it: of the permanents chosen to be
//! tapped only the first is. Fixed in revision 6 (`COMPAT(rules_revision 6)`).
//! A verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TAP_CHOICE1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::land::GATE),
    Filter::ControlledByYou,
    Filter::Untapped,
]);

static TRIGGER2: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::land::GATE),
    Filter::ControlledByYou,
]);

card!(
    index = index::GUILD_SUMMIT,
    oracle_id = "38a3e144-93ad-497b-9b29-7040b6f337e1",
    scryfall_id = "d952259f-9e0a-49af-9dfb-3cad1a1bb3a8",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Guild Summit",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::CaptureAffected {
                first: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Battlefield,
                    filter: &TAP_CHOICE1,
                    min: 0,
                    max: Amount::Fixed(255),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[Effect::TapEventObject],
                    for_unchosen: &[]
                }],
                then: &[Effect::DrawCards {
                    amount: Amount::RememberedCount
                }]
            }]
        ),
        triggered!(Trigger::EntersBattlefield(&TRIGGER2), &[Effect::draw(1)]),
    ],
);
