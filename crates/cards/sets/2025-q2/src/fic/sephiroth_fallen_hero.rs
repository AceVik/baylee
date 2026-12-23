//! Sephiroth, Fallen Hero — {3}{R}{W} — Legendary Creature — Human Avatar Soldier
//! Oracle: Jenova Cells — Whenever Sephiroth attacks, you may put a cell counter on target creature. Until end of turn, each modified creature you control has base power and toughness 7/5. (Equipment, Auras you control, and counters are modifications.)
//! Oracle: The Reunion — {3}, Sacrifice a modified creature: Return this card from your graveyard to the battlefield tapped.
//! Set: FIC #92 — Final Fantasy Commander | Scryfall ID: df919eb8-9eff-4777-9c46-94c795cda918 | Oracle ID: ca9ab230-51e2-4ef2-a7b9-4e325d9f9657
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static MODIFIED_CREATURE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::Modified, Filter::ControlledByYou]);

card!(
    index = index::SEPHIROTH_FALLEN_HERO,
    oracle_id = "ca9ab230-51e2-4ef2-a7b9-4e325d9f9657",
    scryfall_id = "df919eb8-9eff-4777-9c46-94c795cda918",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sephiroth, Fallen Hero",
        mana_cost = mana!("{3}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::AVATAR,
            subtypes::creature::SOLDIER
        ],
        power = Some(7),
        toughness = Some(5)
    )],
    abilities = &[
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[
                Effect::MayDo {
                    effects: &[Effect::AddCounter {
                        kind: counters::CELL,
                        amount: Amount::Fixed(1)
                    }]
                },
                Effect::continuous(
                    &MODIFIED_CREATURE,
                    Modifier::SetPT(7, 5),
                    Duration::UntilEndOfTurn
                )
            ],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        activated!(
            cost!("{3}", Sacrifice(&MODIFIED_CREATURE)),
            &[Effect::ReturnSourceFromGraveyard {
                face: None,
                tapped: true,
                owner_control: false,
                counters: None
            }],
            zone = ActivationZone::Graveyard
        )
    ],
);
