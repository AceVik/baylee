//! Gaea's Blessing as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::GAEA_S_BLESSING,
    oracle_id = "bd5478df-3854-404b-8634-9debcef69b99",
    scryfall_id = "23cf81ed-b86c-42b8-b796-2032b0a3654a",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Partial(
        "puts up to three target cards from target player's graveyard into their library, shuffles that player's library, and draws a card; the trigger 'when this card is put into your graveyard from your library, shuffle your graveyard into your library' is missing because there is no trigger for a card put into the graveyard from the library",
    ),
    faces = &[face!(
        name = "Gaea's Blessing",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::TargetedGraveyardToTop,
            Effect::ShuffleLibrary {
                who: PlayerRel::TargetPlayerOrController,
            },
            Effect::draw(1),
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer)),
        second_targets = Some(TargetReq::up_to(
            TargetSpec::CardInFirstTargetsGraveyard(&Filter::Any),
            3,
        )),
    )],
);
