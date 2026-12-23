//! Plasma Caster — {1}{R} — Artifact — Equipment
//! Oracle: Equipped creature gets +1/+1.
//! Oracle: Whenever equipped creature attacks, you get {E}{E} (two energy counters).
//! Oracle: Pay {E}{E}: Choose target creature that's blocking equipped creature. Flip a coin. If you win the flip, exile the chosen creature. Otherwise, this Equipment deals 1 damage to it.
//! Oracle: Equip {2}
//! Set: PIP #64 — Fallout | Scryfall ID: c1654256-25ea-4467-812d-25f32fe65cdd | Oracle ID: 1c50c637-750c-4e31-a69c-915430fc3194
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BLOCKS_THE_WEARER: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Is(Trait::BlockingAttachedOfSource),
]);

card!(
    index = index::PLASMA_CASTER,
    oracle_id = "1c50c637-750c-4e31-a69c-915430fc3194",
    scryfall_id = "c1654256-25ea-4467-812d-25f32fe65cdd",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Plasma Caster",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        equip!(cost!("{2}")),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(1, 1)
        ),
        triggered!(
            Trigger::Attacks(&Filter::AttachedToBySource),
            &[Effect::Energy {
                who: PlayerRel::You,
                amount: Amount::Fixed(2)
            }]
        ),
        activated!(
            cost!(PayEnergy(2)),
            &[Effect::FlipCoin {
                won: &[Effect::exile(TargetSpec::Object(&BLOCKS_THE_WEARER))],
                lost: &[Effect::DealDamage {
                    amount: Amount::Fixed(1),
                    target: TargetSpec::Object(&BLOCKS_THE_WEARER)
                }]
            }],
            target = Some(TargetSpec::Object(&BLOCKS_THE_WEARER))
        ),
    ],
);
