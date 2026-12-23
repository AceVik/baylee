//! The Night of the Doctor — {4}{W}{W} — Enchantment — Saga
//! Everyone falls, and a legend gets up again changed.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a9c1fa95-34a8-42ef-af2f-1394df23cad8")
}

/// "Destroy all creatures.", then "Return target legendary creature card from
/// your graveyard to the battlefield. Put your choice of a first strike,
/// vigilance, or lifelink counter on it."
#[test]
fn the_legend_returns_with_the_counter_you_name() {
    let (hound, bears) = (index::ISAMARU_HOUND_OF_KONDA, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[hound, bears], &[bears], &[card()], &[]);
    let (legend, plain, foe) = (
        kit::obj(&e, P0, hound),
        kit::obj(&e, P0, bears),
        kit::obj(&e, P1, bears),
    );
    let saga = in_hand(&e, P0, card()).unwrap();
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::White, 2), (ManaColor::Colorless, 4)],
    );
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    for id in [legend, plain, foe] {
        assert_eq!(kit::zone_of(&e, id), Zone::Graveyard);
    }
    let mut asked = 0;
    drive(
        &mut e,
        |e| kit::zone_of(e, saga) == Zone::Graveyard,
        |_, pending| match pending {
            Pending::ChooseTargets { options, .. } => {
                assert_eq!(options.as_slice(), [legend], "legendary, and yours");
                Some(PlayerAction::ChooseTargets {
                    objects: vec![legend],
                    players: vec![],
                })
            }
            Pending::ChooseCounterKind { player, choices } => {
                assert_eq!((*player, choices.len()), (P0, 3));
                asked += 1;
                Some(PlayerAction::ChooseCounterKind(CounterKind::Vigilance))
            }
            _ => None,
        },
    );
    assert_eq!(asked, 1);
    assert_eq!(kit::zone_of(&e, legend), Zone::Battlefield);
    assert_eq!(counters_on(&e, legend, CounterKind::Vigilance), 1);
    assert_eq!(counters_on(&e, legend, CounterKind::Lifelink), 0);
    assert!(keywords(&e, legend).contains(KeywordSet::VIGILANCE));
}
