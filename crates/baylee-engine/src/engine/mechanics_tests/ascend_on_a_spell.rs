//! Ascend on an instant or sorcery (`Effect::Ascend`, CR 702.131a).

use super::*;
use baylee_cards_dsl::Condition;
use baylee_cards_dsl::prelude::spell;

const GIFT: u32 = 9841;
const PEBBLE: u32 = 9842;

static GIFT_AB: &[AbilityDef] = &[spell!(&[
    Effect::Ascend,
    Effect::IfCondition {
        condition: Condition::CitysBlessing,
        then: &[Effect::gain_life(7)],
        otherwise: &[Effect::gain_life(1)],
    },
])];

/// The blessing is there for the rest of the same spell, needs ten permanents
/// of one's own, and stays when they are gone.
#[test]
fn the_spell_gives_the_blessing_before_it_asks_for_it() {
    for (count, gained) in [(9, 1), (10, 7)] {
        let cards = vec![
            card(
                GIFT,
                face("Gift", "{0}", TypeSet::SORCERY),
                KeywordSet::ASCEND,
                GIFT_AB,
            ),
            card(
                PEBBLE,
                face("Pebble", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                &[],
            ),
        ];
        let mine = vec![PEBBLE; count];
        let mut engine = bench(
            9_841,
            cards,
            [
                Seat::with(&mine).holding(&[GIFT]),
                Seat::with(&[PEBBLE, PEBBLE]),
            ],
        );
        to_main(&mut engine, me());
        let start = life(&engine, me());
        let gift = the(&engine, ZoneLocation::Hand(me()), GIFT);
        engine
            .apply(me(), PlayerAction::CastSpell { card: gift })
            .expect("free");
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), start + gained, "{count} permanents");
        assert_eq!(engine.state().players[0].citys_blessing, count == 10);
        assert!(!engine.state().players[1].citys_blessing);
    }
}
