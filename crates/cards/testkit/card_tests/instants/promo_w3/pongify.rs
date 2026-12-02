//! `cards/instants/mv_1/pongify.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "05849bd6-8f38-4031-be2b-e2aa03beb8cc"
fn pongify() -> CardIndex {
    card_index("05849bd6-8f38-4031-be2b-e2aa03beb8cc")
}

/// Pongify (`{U}`): destroys target creature without allowing regeneration, and
/// that creature's controller creates a 3/3 green Ape creature token.
#[test]
fn pongify_destroys_through_regeneration_and_gives_controller_ape_token() {
    let mut engine = lk::game(SEED, &[], &[index::LOTLETH_TROLL], &[pongify()], &[]);
    let troll = lk::obj(&engine, P1, index::LOTLETH_TROLL);

    // P1 creates a regeneration shield on Lotleth Troll (ability 1, {B}).
    reach_their_main_phase(&mut engine, P1);
    lk::float(&mut engine, P1, &[(ManaColor::Black, 1)]);
    lk::use_ability(&mut engine, P1, index::LOTLETH_TROLL, 1, &[], &[]);
    lk::pass_once(&mut engine);

    // P0 casts Pongify targeting Lotleth Troll -> cannot regenerate!
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut engine, P0, pongify(), &[troll], &[]);

    assert_eq!(
        lk::zone_of(&engine, troll),
        Zone::Graveyard,
        "regeneration shield could not save Lotleth Troll from Pongify"
    );
    assert!(tokens_of(&engine, P0).is_empty(), "caster gets no token");
    let p1_tokens = tokens_of(&engine, P1);
    assert_eq!(
        p1_tokens.len(),
        1,
        "destroyed creature's controller gets Ape"
    );
    let ape = p1_tokens[0];
    assert_eq!(pt(&engine, ape), (3, 3));
    let ch = engine
        .state()
        .object(ape)
        .expect("ape token")
        .characteristics();
    assert_eq!(ch.colors, ColorSet::from_slice(&[Color::Green]));
    assert!(ch.subtypes.contains(subtypes::creature::APE));
}
