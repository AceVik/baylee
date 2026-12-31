//! Bishop of the Bloodstained before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNT1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::VAMPIRE),
    Filter::ControlledByYou,
]);

card!(
    index = index::BISHOP_OF_THE_BLOODSTAINED,
    oracle_id = "e9398f3b-c457-4fff-9b09-377c612b6a48",
    scryfall_id = "373131be-bd66-49f5-80fa-836ced03fedf",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Bishop of the Bloodstained",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::VAMPIRE, subtypes::creature::CLERIC],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::LoseLife {
            amount: Amount::CountOf {
                filter: &COUNT1,
                zone: ZoneSel::Battlefield
            },
            target: PlayerRel::Chosen
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);
