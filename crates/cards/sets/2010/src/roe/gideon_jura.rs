//! Gideon Jura — {3}{W}{W} — Legendary Planeswalker — Gideon
//! Oracle: +2: During target opponent's next turn, creatures that player controls attack Gideon Jura if able.
//! Oracle: −2: Destroy target tapped creature.
//! Oracle: 0: Until end of turn, Gideon Jura becomes a 6/6 Human Soldier creature that's still a planeswalker. Prevent all damage that would be dealt to him this turn.
//! Set: CMM #822 — Commander Masters | Scryfall ID: d608df31-bcc6-4fec-89f1-5cefe5c2ec99 | Oracle ID: 7340dbcb-4b26-4038-be8c-a89e76294221
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;
use baylee_core::ids::Defender;

static THEIR_CREATURES: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByActivePlayer]);
static TAPPED: Filter = Filter::And(&[Filter::CREATURE, Filter::Tapped]);

card!(
    index = index::GIDEON_JURA,
    oracle_id = "7340dbcb-4b26-4038-be8c-a89e76294221",
    scryfall_id = "d608df31-bcc6-4fec-89f1-5cefe5c2ec99",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Gideon Jura",
        mana_cost = mana!("{3}{W}{W}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::GIDEON],
        loyalty = Some(6),
    ),],
    abilities = &[
        loyalty!(
            2,
            &[Effect::continuous(
                &THEIR_CREATURES,
                Modifier::Rule(StaticRule::AttacksItsSource { version: 0 }),
                Duration::DuringNextTurnOf(PlayerRel::Chosen)
            )],
            targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
        ),
        loyalty!(
            -2,
            &[Effect::destroy(TargetSpec::Object(&TAPPED))],
            targets = Some(TargetReq::one(TargetSpec::Object(&TAPPED)))
        ),
        loyalty!(
            0,
            &[
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddType(TypeSet::CREATURE),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddSubtype(subtypes::creature::HUMAN),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddSubtype(subtypes::creature::SOLDIER),
                    Duration::UntilEndOfTurn
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::SetPT(6, 6),
                    Duration::UntilEndOfTurn
                ),
                Effect::ModifySource {
                    modifier: Modifier::PreventDamageFrom(&Filter::Any),
                    duration: Duration::UntilEndOfTurn
                },
            ]
        ),
    ],
);
