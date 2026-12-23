//! Tablet of the Guilds: a life for each chosen color of your spell.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("71ce7034-1400-4e7c-9ef3-37baed669faf")
}

/// Green and white: the Bears are worth 1, Armadillo Cloak 2, the Giant
/// nothing, and a spell of another player's nothing either.
#[test]
fn a_life_for_each_color() {
    let (bears, giant, both) = (
        index::GRIZZLY_BEARS,
        index::HILL_GIANT,
        index::ARMADILLO_CLOAK,
    );
    let hand = [card(), bears, giant, both];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[bears]);
    cast_with_floating(&mut e, P0, card());
    for color in [ManaColor::Green, ManaColor::White] {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseColor { .. })
        });
        e.apply(P0, PlayerAction::ChooseColor(color)).unwrap();
    }
    let mut life = kit::life(&e, P0);
    for (spell, gained) in [(bears, 1), (giant, 0), (both, 2)] {
        cast_with_floating(&mut e, P0, spell);
        if matches!(e.pending(), Pending::ChooseTargets { .. }) {
            let bear = kit::obj(&e, P0, bears);
            kit::aim(&mut e, &[bear], &[]);
        }
        kit::settle(&mut e);
        life += gained;
        assert_eq!(kit::life(&e, P0), life, "{spell:?}");
    }
    kit::next_main(&mut e, P1);
    kit::cast_at(&mut e, P1, bears, &[], &[]);
    assert_eq!(kit::life(&e, P0), life);
}
