//! Not Dead After All as rules revision 2 holds it: the definition the reader
//! wrote from the Card-Forge script before upstream respelled it. From revision
//! 3 the reader no longer reads the card, and it is a stub until it does. Fixed
//! in revision 3 (`COMPAT(rules_revision 3)`). A verbatim copy of the
//! definition from before the fix, so a record from before it replays with the
//! hashes it holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

static GRANTED_TRIGGER_1: AbilityDef = triggered!(
    Trigger::Dies(&Filter::This),
    &[
        Effect::GraveyardToBattlefieldModified {
            target: TargetSpec::EventObject,
            owner_control: true,
            tapped: true,
            counters: None,
            modifiers: &[]
        },
        Effect::CreateTokenAttached {
            token: &generated_tokens::WICKED_ENCHANT_CREATURE_AAA10B008,
            amount: Amount::Fixed(1),
            host: AttachHost::Spec(TargetSpec::EventObject)
        }
    ]
);

card!(
    index = index::NOT_DEAD_AFTER_ALL,
    oracle_id = "380c367f-73ea-485f-a37b-5af0ba160893",
    scryfall_id = "d01a2b68-efe6-4027-846d-db7b19d9eef6",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Not Dead After All",
        mana_cost = mana!("{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::continuous(
            &Filter::This,
            Modifier::GrantTriggeredDefinition(&GRANTED_TRIGGER_1),
            Duration::UntilEndOfTurn
        )],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
    ),],
);
