//! Brigid, Clachan's Heart // Brigid, Doun's Mind — {2}{W} — Legendary Creature — Kithkin Warrior // Legendary Creature — Kithkin Soldier
//! Oracle: Whenever this creature enters or transforms into Brigid, Clachan's Heart, create a 1/1 green and white Kithkin creature token.
//! Oracle: At the beginning of your first main phase, you may pay {G}. If you do, transform Brigid.
//! Oracle: {T}: Add X {G} or X {W}, where X is the number of other creatures you control.
//! Oracle: At the beginning of your first main phase, you may pay {W}. If you do, transform Brigid.
//! Set: ECL #7 — Lorwyn Eclipsed | Scryfall ID: cb7d5bbb-4f68-4e38-8bb0-a95af21b24c8 | Oracle ID: 60fc89a1-cc6f-4a32-84c3-09abf7a4a1df
//! Face: Brigid, Clachan's Heart — {2}{W} — Legendary Creature — Kithkin Warrior
//! Face: Brigid, Doun's Mind —  — Legendary Creature — Kithkin Soldier
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static KITHKIN: &[Effect] = &[Effect::CreateToken {
    token: &generated_tokens::KITHKIN_1_1_WHITE_GREEN,
}];

card!(
    index = index::BRIGID_CLACHAN_S_HEART,
    oracle_id = "60fc89a1-cc6f-4a32-84c3-09abf7a4a1df",
    scryfall_id = "cb7d5bbb-4f68-4e38-8bb0-a95af21b24c8",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Brigid, Clachan's Heart",
            mana_cost = mana!("{2}{W}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::KITHKIN, subtypes::creature::WARRIOR],
            power = Some(3),
            toughness = Some(2),
            abilities = &[
                triggered!(Trigger::ETB, KITHKIN),
                triggered!(Trigger::TransformsIntoThis, KITHKIN),
                triggered!(
                    Trigger::StepBegin {
                        step: StepKind::FirstMain,
                        whose: PlayerRel::You
                    },
                    &[Effect::PlayerMayPayManaThen {
                        player: PlayerRel::You,
                        cost: mana!("{G}"),
                        effects: &[Effect::TransformSource]
                    }]
                )
            ]
        ),
        face!(
            name = "Brigid, Doun's Mind",
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::KITHKIN, subtypes::creature::SOLDIER],
            power = Some(3),
            toughness = Some(2),
            color_indicator = ColorSet::EMPTY,
            castable_from_hand = false,
            abilities = &[
                mana_ability!(&[Effect::mana_choice_dynamic(
                    &[ManaColor::Green, ManaColor::White],
                    Amount::CountOf {
                        filter: &Filter::ANOTHER_CREATURE_YOU_CONTROL,
                        zone: ZoneSel::Battlefield
                    }
                )]),
                triggered!(
                    Trigger::StepBegin {
                        step: StepKind::FirstMain,
                        whose: PlayerRel::You
                    },
                    &[Effect::PlayerMayPayManaThen {
                        player: PlayerRel::You,
                        cost: mana!("{W}"),
                        effects: &[Effect::TransformSource]
                    }]
                )
            ]
        )
    ],
);
