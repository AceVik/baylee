//! Klaw, Master of Sound (MSC), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, zones2_kit as kit};
use baylee_core::generated::index;

/// "Deathtouch. Whenever you play a card from exile, Klaw gains indestructible
/// until end of turn. Whenever Klaw deals combat damage to a player, look at the
/// top card of that player's library, then exile it face down. You may play it
/// for as long as it remains exiled. Mana of any type can be spent to cast a
/// spell this way."
#[test]
fn klaw_plays_what_he_takes_and_cannot_be_destroyed_meanwhile() {
    for spell in [true, false] {
        let mut e = kit::table_now(
            SEED,
            &[
                (
                    &[index::KLAW_MASTER_OF_SOUND],
                    &[index::GRIZZLY_BEARS, forest()],
                ),
                (&[], &[index::STORM_CROW]),
            ],
        );
        let klaw = lk::obj(&e, lk::P0, index::KLAW_MASTER_OF_SOUND);
        let safe =
            |e: &Engine<RegistryLookup>| keywords(e, klaw).contains(KeywordSet::INDESTRUCTIBLE);
        assert!(keywords(&e, klaw).contains(KeywordSet::DEATHTOUCH));
        lk::next_main(&mut e, lk::P0);
        let taken = if spell {
            lk::put_on_top(&mut e, lk::P1, index::STORM_CROW)
        } else {
            lk::top_of(&e, lk::P1, 1)[0]
        };
        kit::hit(&mut e, &[klaw]);
        kit::second_main(&mut e);
        assert!(kit::hidden(&e, taken));

        // From the hand it is nothing to him.
        kit::cast_rich(&mut e, lk::P0, index::GRIZZLY_BEARS);
        lk::settle(&mut e);
        assert!(!safe(&e));

        kit::only_mana(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
        assert!(kit::playable(&e, lk::P0, taken), "mana of any type");
        let play = if spell {
            PlayerAction::CastSpell { card: taken }
        } else {
            PlayerAction::PlayLand { card: taken }
        };
        e.apply(lk::P0, play).expect("the card in exile");
        lk::settle(&mut e);
        assert!(safe(&e), "spell: {spell}");
        let object = e.state().object(taken).expect("object exists");
        assert_eq!(
            (object.zone, object.controller),
            (Zone::Battlefield, lk::P0)
        );
        pass_until(&mut e, |e| e.state().turn.active == lk::P1);
        assert!(!safe(&e), "until end of turn");
    }
}

/// "For as long as it remains exiled": in a later turn as well.
#[test]
fn klaw_keeps_the_card() {
    let mut e = kit::table_now(SEED, &[(&[index::KLAW_MASTER_OF_SOUND], &[]), (&[], &[])]);
    lk::next_main(&mut e, lk::P0);
    let taken = lk::top_of(&e, lk::P1, 1)[0];
    let klaw = lk::obj(&e, lk::P0, index::KLAW_MASTER_OF_SOUND);
    kit::hit(&mut e, &[klaw]);
    lk::next_main(&mut e, lk::P1);
    assert!(!kit::playable(&e, lk::P1, taken), "it is mine to play");
    lk::next_main(&mut e, lk::P0);
    assert!(kit::playable(&e, lk::P0, taken));
}
