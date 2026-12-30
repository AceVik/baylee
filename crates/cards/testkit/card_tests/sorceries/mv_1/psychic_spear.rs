#[test]
fn psychic_spear_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0, P1};
    let card = index::PSYCHIC_SPEAR;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[], &[], &[card], &[core]);

    lk::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    cast_with_floating(&mut e, P0, card);
    lk::aim_player(&mut e, P1);
    lk::go_on(&mut e);
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        let (_, options) = lk::card_choice(&mut e);
        lk::choose(&mut e, &options);
    }
    lk::settle(&mut e);
    assert_eq!(lk::cards_in_hand(&e, P1), 0);
}
