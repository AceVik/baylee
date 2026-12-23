//! Dragon's Disciple — {1}{W} — Creature — Human Monk
//! Oracle: As this creature enters, you may reveal a Dragon card from your hand. If you do or if you control a Dragon, this creature enters with a +1/+1 counter on it.
//! Oracle: Dragons you control have ward {1}. (Whenever a Dragon you control becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
//! Set: AFR #13 — Adventures in the Forgotten Realms | Scryfall ID: 9e5e6b78-3e99-49f5-9eaf-bbb2e9789fbe | Oracle ID: 3e5d3574-cc92-434a-a210-fcda906391c8
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

const A_DRAGON: Filter = Filter::HasSubtype(subtypes::creature::DRAGON);
static YOUR_DRAGON: Filter = Filter::And(&[Filter::ControlledByYou, A_DRAGON]);
static A_DRAGON_SHOWN: EntryCards = EntryCards {
    from: EntryFrom::Hand,
    filter: &A_DRAGON,
    count: EntryCount::UpTo(1),
    deed: EntryDeed::Reveal,
    reward: EntryReward::Counters {
        kind: CounterKind::P1P1,
        amount: 1,
        or_if: Some(&Condition::ControlCount(&A_DRAGON, 1)),
    },
};

card!(
    index = index::DRAGON_S_DISCIPLE,
    oracle_id = "3e5d3574-cc92-434a-a210-fcda906391c8",
    scryfall_id = "9e5e6b78-3e99-49f5-9eaf-bbb2e9789fbe",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dragon's Disciple",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::MONK],
        power = Some(1),
        toughness = Some(3),
    ),],
    abilities = &[static_ability!(
        YOUR_DRAGON,
        Modifier::GrantTriggered {
            trigger: Trigger::Ward,
            effects: &[Effect::PlayerMayPayOr {
                player: PlayerRel::ControllerOfTarget,
                mana: Amount::Fixed(1),
                effect: &Effect::CounterTargetSpellOrAbility
            }],
            target: None
        }
    ),],
);
