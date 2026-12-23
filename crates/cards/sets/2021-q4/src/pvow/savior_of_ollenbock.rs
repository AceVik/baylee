//! Savior of Ollenbock — {1}{W}{W} — Creature — Human Soldier
//! Oracle: Training (Whenever this creature attacks with another creature with greater power, put a +1/+1 counter on this creature.)
//! Oracle: Whenever this creature trains, exile up to one other target creature from the battlefield or creature card from a graveyard.
//! Oracle: When this creature leaves the battlefield, put the exiled cards onto the battlefield under their owners' control.
//! Set: VOW #34 — Innistrad: Crimson Vow | Scryfall ID: ba77e83b-1846-4c42-bea0-2e304429fbe0 | Oracle ID: 1857dc32-8ff1-4519-b1ca-480a5c2d3b3c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static OTHER_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::Another]);

card!(
    index = index::SAVIOR_OF_OLLENBOCK,
    oracle_id = "1857dc32-8ff1-4519-b1ca-480a5c2d3b3c",
    scryfall_id = "ba77e83b-1846-4c42-bea0-2e304429fbe0",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::TRAINING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Savior of Ollenbock",
        mana_cost = mana!("{1}{W}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(1),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::Performs {
                action: KeywordAction::Train,
                who: PlayerRel::You,
                filter: &Filter::This
            },
            &[Effect::ExileTargetsWithSource],
            targets = Some(TargetReq::up_to_one(
                TargetSpec::ObjectOrCardInAnyGraveyard(&OTHER_CREATURE)
            ))
        ),
        triggered!(
            Trigger::LeavesBattlefield(&Filter::This),
            &[Effect::ReturnLinkedToBattlefield]
        ),
    ],
);
