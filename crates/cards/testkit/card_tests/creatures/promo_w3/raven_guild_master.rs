//! `cards/creatures/promo_w3/raven_guild_master.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn raven_guild_master() -> CardIndex {
    card_index("1dfaa773-7cd5-4489-9790-661cef4ed6f3")
}

/// Raven Guild Master ({1}{U}{U} 1/1 Human Wizard Mutant):
/// "Whenever this creature deals combat damage to a player, that player exiles
/// the top ten cards of their library."
/// "Morph {2}{U}{U}"
#[test]
fn raven_guild_master_exiles_top_ten_cards_on_combat_damage_to_player() {
    let mut e = lk::game(SEED, &[raven_guild_master()], &[], &[], &[]);
    let master = lk::obj(&e, lk::P0, raven_guild_master());
    assert_eq!(pt(&e, master), (1, 1));
    let opp_lib_before = library_size(&e, lk::P1);

    let _offer = lk::attack(&mut e, &[master]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 19);
    assert_eq!(library_size(&e, lk::P1), opp_lib_before - 10);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Exile(lk::P1)).len(),
        10,
        "top ten cards of damaged player's library were exiled"
    );
}

#[test]
fn raven_guild_master_casts_face_down_and_turns_face_up_for_morph() {
    let mut e = lk::game(SEED, &[], &[], &[raven_guild_master()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, raven_guild_master());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let master = lk::obj(&e, lk::P0, raven_guild_master());
    assert!(
        e.state()
            .object(master)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, master), (2, 2));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::Blue, 2)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: master,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {2}{U}{U} turns Raven Guild Master face up");
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(
        !e.state()
            .object(master)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, master), (1, 1));
}
