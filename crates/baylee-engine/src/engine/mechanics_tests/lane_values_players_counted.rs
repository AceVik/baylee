//! "For each player who controlled a permanent destroyed this way": each such
//! player counts once, and a player who lost nothing does not.

use super::*;
use baylee_cards_dsl::{Amount, Filter, ThisWay};

const TOOL: u32 = 99_975;
const TRINKET: u32 = 99_976;

/// "Destroy all artifacts. You gain 1 life for each player who controlled a
/// permanent destroyed this way."
static TOOLS: &[AbilityDef] = &[free(
    &[
        Effect::destroy_all(&Filter::ARTIFACT),
        Effect::GainLife {
            amount: Amount::PlayersThisWay(ThisWay::Destroyed(&Filter::Any)),
        },
    ],
    None,
)];

#[test]
fn players_are_counted_by_what_they_lost() {
    for (mine, theirs, players) in [
        (&[TOOL, TRINKET, TRINKET][..], &[TRINKET][..], 2),
        (&[TOOL], &[TRINKET, TRINKET, TRINKET], 1),
        (&[TOOL], &[], 0),
    ] {
        let none = KeywordSet::EMPTY;
        let cards = vec![
            card(TOOL, face("Tool", "{0}", TypeSet::ENCHANTMENT), none, TOOLS),
            card(
                TRINKET,
                face("Trinket", "{0}", TypeSet::ARTIFACT),
                none,
                &[],
            ),
        ];
        let mut engine = bench(975, cards, [Seat::with(mine), Seat::with(theirs)]);
        to_main(&mut engine, me());
        let tool = the(&engine, ZoneLocation::Battlefield, TOOL);
        activate(&mut engine, me(), tool, 0);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), 20 + players, "{mine:?} {theirs:?}");
    }
}
