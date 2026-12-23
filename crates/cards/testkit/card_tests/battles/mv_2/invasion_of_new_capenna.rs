//! Invasion of New Capenna: a sacrifice pays for the exile.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("530dc119-e266-4525-abe9-7fab599e9de2")
}

/// "You may sacrifice an artifact or creature. When you do, exile target
/// artifact or creature an opponent controls."
#[test]
fn a_goblin_given_up_takes_their_giant() {
    let (goblins, giant) = (index::MONS_S_GOBLIN_RAIDERS, index::HILL_GIANT);
    for sacrificed in [true, false] {
        let mut e = kit::game_now(SEED, &[goblins], &[giant], &[card()], &[]);
        let (own, theirs) = (kit::obj(&e, P0, goblins), kit::obj(&e, P1, giant));
        cast_with_floating(&mut e, P0, card());
        if sacrificed {
            kit::resolve_with(&mut e, &[own, theirs]);
        } else {
            pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
            kit::yes_no(&mut e, false);
            kit::settle(&mut e);
        }
        assert_eq!(kit::zone_of(&e, own) == Zone::Graveyard, sacrificed);
        assert_eq!(kit::zone_of(&e, theirs) == Zone::Exile, sacrificed);
    }
}
