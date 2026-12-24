//! Delver of Secrets: it turns when an instant or sorcery is shown.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const DELVER: CardIndex = index::DELVER_OF_SECRETS;
const BOLT: CardIndex = index::LIGHTNING_BOLT;

/// The Delver's size after an upkeep with `top` on the library, shown if
/// `reveal`, and where the card is then.
fn after_upkeep(top: CardIndex, reveal: bool) -> ((i16, i16), Zone) {
    // The first upkeep comes before the board is ours: nothing is shown there.
    let now = baylee_core::preset::RULES_REVISION;
    let mut e = kit::game_at_with(now, SEED, &[DELVER], &[], &[top], &[], |e| {
        kit::choose(e, &[]);
    });
    let delver = kit::obj(&e, P0, DELVER);
    kit::next_main(&mut e, P1);
    let card = kit::put_on_top(&mut e, P0, top);
    pass_until(&mut e, |e| {
        e.state().turn.active == P0
            && (matches!(e.pending(), Pending::ChooseCards { .. })
                || e.state().turn.phase == Phase::FirstMain)
    });
    if let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    {
        assert_eq!(player, P0);
        let objects = if reveal && options.contains(&card) {
            vec![card]
        } else {
            vec![]
        };
        e.apply(P0, PlayerAction::ChooseObjects { objects })
            .unwrap();
        kit::settle(&mut e);
        assert_eq!(kit::top_of(&e, P0, 1), [card], "it stays on top");
    }
    pass_until(&mut e, |e| e.state().turn.phase == Phase::FirstMain);
    (pt(&e, delver), kit::zone_of(&e, card))
}

/// "Look at the top card of your library. You may reveal that card. If an
/// instant or sorcery card is revealed this way, transform this creature."
#[test]
fn a_shown_instant_turns_it_over() {
    assert_eq!(after_upkeep(BOLT, true), ((3, 2), Zone::Hand));
    assert_eq!(after_upkeep(BOLT, false), ((1, 1), Zone::Hand));
    assert_eq!(
        after_upkeep(index::GRIZZLY_BEARS, true),
        ((1, 1), Zone::Hand)
    );
}
