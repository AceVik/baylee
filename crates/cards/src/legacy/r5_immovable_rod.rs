//! Immovable Rod as rules revision 5 holds it: its target, count or token takes
//! in what the card leaves out, or it does unasked what it may do. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::IMMOVABLE_ROD,
    oracle_id = "ec664e13-b7c4-4ca3-80d6-55a564d97937",
    scryfall_id = "214c87be-7ce3-48a0-b2eb-26eff75636c9",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Immovable Rod",
        mana_cost = mana!("{W}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        static_ability!(Filter::This, Modifier::MayChooseNotToUntap),
        triggered!(
            Trigger::BecomesUntapped(&Filter::This),
            &[Effect::VentureIntoTheDungeon]
        ),
        activated!(
            cost!("{3}{W}", TapSelf),
            &[
                Effect::ModifyTargets {
                    modifier: Modifier::AddKeyword(
                        KeywordSet::CANT_ATTACK.union(KeywordSet::CANT_BLOCK)
                    ),
                    duration: Duration::WhileSourceTapped {
                        control: false,
                        power_limited: false
                    }
                },
                Effect::ModifyTargets {
                    modifier: Modifier::LoseAllAbilities,
                    duration: Duration::WhileSourceTapped {
                        control: false,
                        power_limited: false
                    }
                }
            ],
            target = Some(TargetSpec::Object(&Filter::Any))
        ),
    ],
);
