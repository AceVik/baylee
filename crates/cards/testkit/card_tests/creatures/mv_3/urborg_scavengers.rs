//! Urborg Scavengers: wears the keywords of what it ate.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d27f3338-4900-49eb-9d8b-994afd524abe")
}

/// "Whenever this creature enters or attacks, exile target card from a
/// graveyard. Put a +1/+1 counter on this creature. This creature has flying
/// as long as a card exiled with it has flying. The same is true for …
/// deathtouch, … lifelink, … and vigilance."
#[test]
fn it_learns_from_every_card_it_exiles() {
    let (angel, hawk) = (index::SERRA_ANGEL, index::VAMPIRE_NIGHTHAWK);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), angel], &[hawk]);
    let first = kit::into_graveyard(&mut e, P0, angel);
    let second = kit::into_graveyard(&mut e, P1, hawk);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[first], &[]);
    kit::settle(&mut e);
    let spirit = kit::obj(&e, P0, card());
    assert_eq!(kit::zone_of(&e, first), Zone::Exile);
    assert_eq!(pt(&e, spirit), (3, 3));
    let angelic = KeywordSet::FLYING.union(KeywordSet::VIGILANCE);
    assert_eq!(keywords(&e, spirit), angelic);
    kit::next_main(&mut e, P0);
    kit::attackers_offered(&mut e);
    let attackers = vec![(spirit, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    kit::aim(&mut e, &[second], &[]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, spirit), (4, 4));
    let vampiric = KeywordSet::DEATHTOUCH.union(KeywordSet::LIFELINK);
    assert_eq!(keywords(&e, spirit), angelic.union(vampiric));
}
