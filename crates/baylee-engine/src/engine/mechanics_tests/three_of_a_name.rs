//! "If you control three or more lands with the same name" (CR 201.2),
//! played by a card nobody printed: three of one name, not three lands; an
//! opponent's do not count.

use super::*;
use baylee_cards_dsl::{Condition, Filter};

const ATLAS: u32 = 7600;
const DELL: u32 = 7601;
const FELL: u32 = 7602;

static ATLAS_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::IfCondition {
        condition: Condition::ControlSameName(&Filter::LAND, 3),
        then: &[Effect::gain_life(5)],
        otherwise: &[],
    }],
    None,
)];

fn life_after(mine: &[u32], theirs: &[u32]) -> i32 {
    let plain = |index, name, kind, abilities| {
        card(index, face(name, "{0}", kind), KeywordSet::EMPTY, abilities)
    };
    let mut board = vec![ATLAS];
    board.extend(mine);
    let mut engine = bench_now(
        7_600,
        vec![
            plain(ATLAS, "Atlas", TypeSet::ARTIFACT, ATLAS_ABILITIES),
            plain(DELL, "Dell", TypeSet::LAND, &[]),
            plain(FELL, "Fell", TypeSet::LAND, &[]),
        ],
        [Seat::with(&board).at(20), Seat::with(theirs).at(20)],
    );
    to_main(&mut engine, me());
    let atlas = the(&engine, ZoneLocation::Battlefield, ATLAS);
    activate(&mut engine, me(), atlas, 0);
    settle(&mut engine, me());
    life(&engine, me())
}

#[test]
fn three_lands_have_one_name() {
    assert_eq!(life_after(&[DELL, DELL, DELL], &[]), 25);
    assert_eq!(life_after(&[DELL, FELL, DELL, FELL], &[]), 20);
    assert_eq!(life_after(&[DELL, DELL], &[DELL]), 20);
}
