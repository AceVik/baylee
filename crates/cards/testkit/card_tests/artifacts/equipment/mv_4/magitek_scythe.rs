#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn accepting_the_attachment_grants_first_strike() {
    let card = index::MAGITEK_SCYTHE;
    for (revision, accept) in [(8, true), (RULES_REVISION, true), (RULES_REVISION, false)] {
        let mut e = lk::game_at(revision, SEED, &[index::GRIZZLY_BEARS], &[], &[card], &[]);
        let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::Green, 4)]);
        lk::cast_until_asked(&mut e, P0, card);
        lk::aim(&mut e, &[bear], &[]);
        lk::go_on(&mut e);
        lk::may(&mut e, P0, accept);
        lk::settle(&mut e);
        assert_eq!(power_of(&e, bear), Some(if accept { 4 } else { 2 }));
        assert_eq!(
            keywords(&e, bear).contains(baylee_cards_dsl::KeywordSet::FIRST_STRIKE),
            accept
        );
    }
}
