//! `cards/2006/src/dis/bound.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "df39fbee-6ddc-4733-a32e-cdaf369ecccf"
fn bound() -> CardIndex {
    card_index("df39fbee-6ddc-4733-a32e-cdaf369ecccf")
}

/// Bound ({3}{B}{G}): sacrifices a two-color creature, returns up to two cards
/// from your graveyard to your hand, and exiles itself.
#[test]
fn bound_sacrifices_multicolor_creature_returns_cards_and_exiles_self() {
    let mut engine = lk::game(
        SEED,
        &[index::LOTLETH_TROLL],
        &[],
        &[bound(), index::OPT, index::SHOCK, index::ISLAND],
        &[],
    );
    let troll = lk::obj(&engine, P0, index::LOTLETH_TROLL);
    let spell = in_hand(&engine, P0, bound()).expect("Bound in hand");
    let gy_opt = hand_to_graveyard(&mut engine, P0, index::OPT);
    let gy_shock = hand_to_graveyard(&mut engine, P0, index::SHOCK);
    let gy_island = hand_to_graveyard(&mut engine, P0, index::ISLAND);

    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::Black, 1),
            (ManaColor::Green, 1),
            (ManaColor::Colorless, 3),
        ],
    );
    cast_split_face(&mut engine, P0, bound(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    // Sacrifice Lotleth Troll (black and green = 2 distinct colors).
    choose_objects(&mut engine, &[troll]);

    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected graveyard return choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(
        (min, max),
        (0, 2),
        "2 colors -> up to 2 cards from graveyard"
    );
    assert!(options.contains(&gy_opt) && options.contains(&gy_shock));
    assert!(options.contains(&gy_island) && options.contains(&troll));
    choose_objects(&mut engine, &[gy_opt, gy_shock]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, gy_opt), Zone::Hand);
    assert_eq!(lk::zone_of(&engine, gy_shock), Zone::Hand);
    assert_eq!(lk::zone_of(&engine, gy_island), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, troll), Zone::Graveyard);
    assert!(
        is_exiled(&engine, spell),
        "Bound exiles itself on resolution"
    );
}

/// Determined ({G}{U}): draws a card and prevents your other spells from being
/// countered for the rest of the turn.
#[test]
fn determined_draws_and_makes_other_spells_uncounterable() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[bound(), index::GRIZZLY_BEARS],
        &[index::COUNTERSPELL],
    );
    let hand_before = hand_count(&engine, P0);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Blue, 1)],
    );
    cast_split_face(&mut engine, P0, bound(), 1);
    lk::settle(&mut engine);

    assert_eq!(
        hand_count(&engine, P0),
        hand_before,
        "spent Determined (-1) and drew a card (+1)"
    );

    // P0 casts Grizzly Bears; P1 responds with Counterspell, which fails to counter it.
    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut engine, P0, index::GRIZZLY_BEARS);
    let bears = on_stack(&engine, index::GRIZZLY_BEARS).expect("Bears on stack");
    engine.apply(P0, PlayerAction::PassPriority).unwrap();

    lk::float(&mut engine, P1, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, P1, index::COUNTERSPELL);
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);

    assert_eq!(
        lk::zone_of(&engine, bears),
        Zone::Battlefield,
        "Determined keeps Grizzly Bears from being countered"
    );
}
