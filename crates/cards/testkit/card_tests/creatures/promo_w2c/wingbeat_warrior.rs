//! `cards/creatures/lgn/wingbeat_warrior.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn wingbeat_warrior() -> CardIndex {
    card_index("857392fe-1ce6-4d53-b039-98339d292ebb")
}

/// Wingbeat Warrior ({2}{W} 2/1 Bird Soldier Warrior):
/// "Flying"
/// "Morph {2}{W}"
/// "When this creature is turned face up, target creature gains first strike
/// until end of turn."
#[test]
fn wingbeat_warrior_morph_grants_first_strike_until_end_of_turn() {
    let mut e = lk::game(
        SEED,
        &[grizzly_bears()],
        &[grizzly_bears()],
        &[wingbeat_warrior()],
        &[],
    );
    let p0_bears = lk::obj(&e, lk::P0, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, wingbeat_warrior());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);
    let warrior = lk::obj(&e, lk::P0, wingbeat_warrior());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 2)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: warrior,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    lk::aim(&mut e, &[p0_bears], &[]);
    lk::settle(&mut e);

    assert_eq!(pt(&e, warrior), (2, 1));
    assert!(keywords(&e, warrior).contains(KeywordSet::FLYING));
    assert!(keywords(&e, p0_bears).contains(KeywordSet::FIRST_STRIKE));

    let p1_bears = lk::obj(&e, lk::P1, grizzly_bears());
    let _ = lk::attack(&mut e, &[p0_bears]);
    lk::block(&mut e, &[(p1_bears, p0_bears)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert_eq!(lk::zone_of(&e, p0_bears), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, p0_bears), 0);

    reach_their_main_phase(&mut e, lk::P1);
    assert!(!keywords(&e, p0_bears).contains(KeywordSet::FIRST_STRIKE));
}
