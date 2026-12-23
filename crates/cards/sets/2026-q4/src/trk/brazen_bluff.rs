//! Brazen Bluff — {R}{R} — Instant
//! Oracle: Choose target noncreature spell an opponent controls. That player may exile it. If they don't, you may cast a noncreature spell from your hand without paying its mana cost.
//! Set: TRK #140 — Star Trek | Scryfall ID: 5b306901-1bba-488b-866e-83aa162dab5a | Oracle ID: 9ac20f38-adc4-40a9-95c9-bbdc689b928b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static ENEMY_SPELL: Filter = Filter::And(&[Filter::NONCREATURE, Filter::ControlledByOpponent]);

static NONCREATURE_CARD: Filter = Filter::And(&[Filter::NONCREATURE, Filter::NONLAND]);

card!(
    index = index::BRAZEN_BLUFF,
    oracle_id = "9ac20f38-adc4-40a9-95c9-bbdc689b928b",
    scryfall_id = "5b306901-1bba-488b-866e-83aa162dab5a",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Brazen Bluff",
        mana_cost = mana!("{R}{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::MayDoFor {
                player: PlayerRel::ControllerOfTarget,
                effects: &[Effect::exile(TargetSpec::Spell(&ENEMY_SPELL))]
            },
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::ThisWay(ThisWay::Exiled(&Filter::Any)),
                    1
                ),
                then: &[],
                otherwise: &[Effect::Play {
                    source: PlaySource::Zone {
                        zone: ZoneRef::Hand,
                        owner: PlayerRel::You
                    },
                    filter: &NONCREATURE_CARD,
                    controller: PlayerRel::You,
                    count: PlayCount::One,
                    cost: PlayCostMode::WithoutPayingManaCost,
                    cast_only: true,
                    copy: false,
                    exile_instead_of_graveyard: false,
                    optional: true
                }]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Spell(&ENEMY_SPELL)))
    ),],
);
