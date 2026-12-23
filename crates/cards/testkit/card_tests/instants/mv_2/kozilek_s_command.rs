//! Kozilek's Command: two of four modes, each measured by X.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::choice::CastModeKind;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("2f2c549d-0293-4b9d-b9a8-ff392800f3a5")
}

/// "Target player creates X 0/1 colorless Eldrazi Spawn creature tokens" and
/// "Exile target creature with mana value X or less", with X = 2.
#[test]
fn x_counts_the_tokens_and_bounds_the_target() {
    let (bears, angel) = (index::GRIZZLY_BEARS, index::SERRA_ANGEL);
    let mut e = kit::game_now(SEED, &[], &[bears, angel], &[card()], &[]);
    let (small, big) = (kit::obj(&e, P1, bears), kit::obj(&e, P1, angel));
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 4)]);
    cast_with_floating(&mut e, P0, card());
    loop {
        match e.pending().clone() {
            Pending::ChooseCastMode { .. } => {
                let both = choose_cast_kind(&e, CastModeKind::Modes(0b0101));
                e.apply(P0, PlayerAction::ChooseMode(both)).unwrap();
            }
            Pending::ChooseNumber { .. } => {
                e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
            }
            Pending::ChooseTargets { options, .. } if options.is_empty() => {
                kit::aim(&mut e, &[], &[P0]);
            }
            Pending::ChooseTargets { options, .. } => {
                assert!(options.contains(&small) && !options.contains(&big));
                kit::aim(&mut e, &[small], &[]);
            }
            _ => break,
        }
    }
    kit::settle(&mut e);
    assert_eq!(tokens_of(&e, P0).len(), 2);
    assert_eq!(kit::zone_of(&e, small), Zone::Exile);
}
