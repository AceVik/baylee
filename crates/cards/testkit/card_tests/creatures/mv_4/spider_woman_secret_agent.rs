//! Spider-Woman: whom she taps stays tapped while she is around.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const SPIDER_WOMAN: CardIndex = index::SPIDER_WOMAN_SECRET_AGENT;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const ALCHEMIST: CardIndex = index::APHETTO_ALCHEMIST;

/// Spider-Woman enters and her trigger waits for its target.
fn she_enters(hand: &[CardIndex]) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let mut e = kit::game_now(SEED, &[], &[BEARS, ALCHEMIST], hand, &[]);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Colorless, 3), (ManaColor::Blue, 1)],
    );
    cast_with_floating(&mut e, P0, SPIDER_WOMAN);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let [spider, bears] =
        [(P0, SPIDER_WOMAN), (P1, BEARS)].map(|(seat, card)| kit::obj(&e, seat, card));
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&bears) && !options.contains(&spider));
    kit::aim(&mut e, &[bears], &[]);
    (e, spider, bears)
}

/// "That creature can't become untapped for as long as you control
/// Spider-Woman": neither in its untap step nor by an ability that untaps it.
#[test]
fn it_stays_tapped_while_she_is_there() {
    let (mut e, spider, bears) = she_enters(&[SPIDER_WOMAN, index::UNSUMMON]);
    kit::settle(&mut e);
    assert!(kit::tapped(&e, bears));
    kit::next_main(&mut e, P1);
    assert!(kit::tapped(&e, bears), "the untap step passed it by");
    kit::use_ability(&mut e, P1, ALCHEMIST, 0, &[bears], &[]);
    assert!(kit::tapped(&e, bears), "nor does an ability untap it");
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    kit::cast_at(&mut e, P0, index::UNSUMMON, &[spider], &[]);
    assert!(kit::tapped(&e, bears));
    kit::next_main(&mut e, P1);
    assert!(!kit::tapped(&e, bears), "she is gone");
}

/// She is gone before her trigger resolves: the creature is tapped, and what
/// would have lasted "for as long as you control" her never begins (CR 611.2b).
#[test]
fn gone_in_response_she_only_taps() {
    let (mut e, spider, bears) = she_enters(&[SPIDER_WOMAN, index::UNSUMMON]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    kit::cast_at(&mut e, P0, index::UNSUMMON, &[spider], &[]);
    assert!(kit::tapped(&e, bears));
    kit::next_main(&mut e, P1);
    assert!(!kit::tapped(&e, bears));
}
