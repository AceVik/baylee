//! Increasing Confusion — {X}{U} — Sorcery
//! Oracle: Target player mills X cards. If this spell was cast from a graveyard, that player mills twice that many cards instead.
//! Oracle: Flashback {X}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
//! Set: DKA #41 — Dark Ascension | Scryfall ID: 13f5bcdc-70bb-4d67-99e1-282f166ee4bf | Oracle ID: 11293f96-3263-45e5-89fc-850df6b25a63
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::INCREASING_CONFUSION,
    oracle_id = "11293f96-3263-45e5-89fc-850df6b25a63",
    scryfall_id = "13f5bcdc-70bb-4d67-99e1-282f166ee4bf",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Increasing Confusion",
        mana_cost = mana!("{X}{U}"),
        types = TypeSet::SORCERY,
        flashback = Some(mana!("{X}{U}"))
    )],
    abilities = &[spell!(
        &[Effect::IfCondition {
            condition: Condition::SourceCastFromZone(ZoneRef::Graveyard),
            then: &[Effect::Mill {
                amount: Amount::DoubleX,
                target: PlayerRel::Chosen
            }],
            otherwise: &[Effect::Mill {
                amount: Amount::X,
                target: PlayerRel::Chosen
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    )],
);
