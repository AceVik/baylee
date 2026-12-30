//! Chainer, Dementia Master before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EXILE_ALL1: Filter = Filter::HasSubtype(subtypes::creature::NIGHTMARE);

card!(
    index = index::CHAINER_DEMENTIA_MASTER,
    oracle_id = "cb905eb0-bb20-41c0-9695-0f5c71972561",
    scryfall_id = "186c30e6-2b84-415d-83e4-ecddaeb11ca1",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Chainer, Dementia Master",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::MINION],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::NIGHTMARE)
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        activated!(
            cost!("{B}{B}{B}", PayLife(3)),
            &[Effect::MoveAndModify {
                subject: MoveSubject::Target(TargetSpec::CardInGraveyard(
                    &Filter::CREATURE,
                    PlayerRel::EachPlayer
                )),
                expected_origin: Some(ZoneRef::Graveyard),
                blink: false,
                owner_control: false,
                tapped: false,
                face: None,
                counters: None,
                modifiers: &[
                    Modifier::AddSubtype(subtypes::creature::NIGHTMARE),
                    Modifier::SetColor(ColorSet::from_slice(&[Color::Black]))
                ],
                duration: Duration::Indefinitely,
                attach_source: false,
                when_source_leaves: None
            }],
            target = Some(TargetSpec::CardInGraveyard(
                &Filter::CREATURE,
                PlayerRel::EachPlayer
            ))
        ),
        triggered!(
            Trigger::LeavesBattlefield(&Filter::This),
            &[Effect::ExileAll {
                filter: &EXILE_ALL1,
                linked: false
            }]
        ),
    ],
);
