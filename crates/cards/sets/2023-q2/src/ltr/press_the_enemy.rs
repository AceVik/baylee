//! Press the Enemy — {2}{U}{U} — Instant
//! Oracle: Return target spell or nonland permanent an opponent controls to its owner's hand. You may cast an instant or sorcery spell with equal or lesser mana value from your hand without paying its mana cost.
//! Set: LTR #65 — The Lord of the Rings: Tales of Middle-earth | Scryfall ID: dfa5380a-480c-4c61-ac52-5debc49c5df9 | Oracle ID: 347a3622-4425-4ba4-821d-ef3d00beb058
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static ENEMY: Filter = Filter::And(&[Filter::NONLAND, Filter::ControlledByOpponent]);

static LESSER_SPELL: Filter = Filter::And(&[
    Filter::INSTANT_OR_SORCERY,
    Filter::CmcAtMostAmount(&Amount::TargetCmc),
]);

card!(
    index = index::PRESS_THE_ENEMY,
    oracle_id = "347a3622-4425-4ba4-821d-ef3d00beb058",
    scryfall_id = "dfa5380a-480c-4c61-ac52-5debc49c5df9",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Press the Enemy",
        mana_cost = mana!("{2}{U}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::bounce(TargetSpec::StackOrBattlefield(&ENEMY)),
            Effect::Play {
                source: PlaySource::Zone {
                    zone: ZoneRef::Hand,
                    owner: PlayerRel::You
                },
                filter: &LESSER_SPELL,
                controller: PlayerRel::You,
                count: PlayCount::One,
                cost: PlayCostMode::WithoutPayingManaCost,
                cast_only: true,
                copy: false,
                exile_instead_of_graveyard: false,
                optional: true
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::StackOrBattlefield(&ENEMY)))
    ),],
);
