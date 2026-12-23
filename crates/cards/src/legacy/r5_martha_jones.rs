//! Martha Jones as rules revision 5 holds it: its target, count or token takes
//! in what the card leaves out, or it does unasked what it may do. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::HasSubtype(subtypes::artifact::CLUE);

card!(
    index = index::MARTHA_JONES,
    oracle_id = "5b7ccdd2-40aa-4619-a147-0792dc02b2e5",
    scryfall_id = "2a9f97c9-825b-43dc-96a5-807d1a15fdce",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    partner = PartnerKind::DoctorsCompanion,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Martha Jones",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CLERIC],
        power = Some(3),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::CreateToken {
                token: &generated_tokens::CLUE
            }]
        ),
        triggered!(
            Trigger::Sacrificed {
                who: PlayerRel::You,
                filter: &TRIGGER1
            },
            &[
                Effect::ModifySource {
                    modifier: Modifier::AddKeyword(KeywordSet::UNBLOCKABLE),
                    duration: Duration::UntilEndOfTurn
                },
                Effect::ModifyTargets {
                    modifier: Modifier::AddKeyword(KeywordSet::UNBLOCKABLE),
                    duration: Duration::UntilEndOfTurn
                }
            ],
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE)))
        ),
    ],
);
