//! Rise and Shine — {1}{U} — Sorcery
//! Oracle: Target noncreature artifact you control becomes a 0/0 artifact creature. Put four +1/+1 counters on each artifact that became a creature this way.
//! Oracle: Overload {4}{U}{U} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
//! Set: MOC #233 — March of the Machine Commander | Scryfall ID: 816716d6-4234-4570-9a64-cb3bef388095 | Oracle ID: 59925461-99f5-4217-8343-49c9b1ce24c1
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static NONCREATURE_ARTIFACT: Filter = Filter::And(&[
    Filter::ARTIFACT,
    Filter::NONCREATURE,
    Filter::ControlledByYou,
]);

card!(
    index = index::RISE_AND_SHINE,
    oracle_id = "59925461-99f5-4217-8343-49c9b1ce24c1",
    scryfall_id = "816716d6-4234-4570-9a64-cb3bef388095",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rise and Shine",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount::ONE,
        modes: &[
            mode!(
                &[
                    Effect::ModifyTargets {
                        modifier: Modifier::AddType(TypeSet::CREATURE),
                        duration: Duration::Indefinitely
                    },
                    Effect::ModifyTargets {
                        modifier: Modifier::SetPT(0, 0),
                        duration: Duration::Indefinitely
                    },
                    Effect::AddCounter {
                        kind: CounterKind::P1P1,
                        amount: Amount::Fixed(4)
                    },
                ],
                targets = Some(TargetReq::one(TargetSpec::Object(&NONCREATURE_ARTIFACT)))
            ),
            // Overload {4}{U}{U}: each instead of target.
            mode!(
                &[Effect::CaptureMatching {
                    filter: &NONCREATURE_ARTIFACT,
                    then: &[
                        Effect::ModifyFilter {
                            filter: &Filter::IsRemembered,
                            controlled_by: None,
                            modifier: Modifier::AddType(TypeSet::CREATURE),
                            duration: Duration::Indefinitely
                        },
                        Effect::ModifyFilter {
                            filter: &Filter::IsRemembered,
                            controlled_by: None,
                            modifier: Modifier::SetPT(0, 0),
                            duration: Duration::Indefinitely
                        },
                        Effect::AddCounterFilter {
                            filter: &Filter::IsRemembered,
                            kind: CounterKind::P1P1,
                            amount: Amount::Fixed(4)
                        },
                    ]
                }],
                cost_override = Some(mana!("{4}{U}{U}"))
            ),
        ],
    }],
);
