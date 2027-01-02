//! Taigam, Ojutai Master as rules revision 9 holds it: a card cast from another
//! player's hand counts as cast from "your hand". Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SPELL1: Filter = Filter::Or(&[
    Filter::HasType(TypeSet::INSTANT),
    Filter::HasType(TypeSet::SORCERY),
    Filter::HasSubtype(subtypes::creature::DRAGON),
]);

static TRIGGER2: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::HasType(TypeSet::INSTANT),
        Filter::CastFromHand,
        Filter::ControlledByYou,
    ]),
    Filter::And(&[
        Filter::HasType(TypeSet::SORCERY),
        Filter::CastFromHand,
        Filter::ControlledByYou,
    ]),
]);

static CHECK3: Filter = Filter::And(&[
    Filter::InZone(ZoneRef::Battlefield),
    Filter::This,
    Filter::AttackedThisTurn,
]);

card!(
    index = index::TAIGAM_OJUTAI_MASTER,
    oracle_id = "e4cf3710-8600-4f95-abb2-faefdc25693d",
    scryfall_id = "b47e2781-544f-442c-98d0-43b9d91bab03",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Taigam, Ojutai Master",
        mana_cost = mana!("{2}{W}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::MONK],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[
        static_ability!(
            Filter::Any,
            Modifier::SpellsCantBeCountered {
                who: PlayerRel::You,
                filter: &SPELL1
            }
        ),
        triggered!(
            Trigger::SpellCast(&TRIGGER2),
            &[Effect::ModifyEvent {
                modifier: Modifier::AddKeyword(KeywordSet::REBOUND),
                duration: Duration::UntilEndOfTurn
            }],
            condition = Some(Condition::TriggerOnly(&Condition::SourceMatches(&CHECK3)))
        ),
    ],
);
