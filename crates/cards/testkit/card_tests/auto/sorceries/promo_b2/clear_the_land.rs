//! Clear the Land (MMQ #235), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

#[test]
fn vesuva_cannot_copy_the_other_players_new_land() {
    use baylee_core::preset::RULES_REVISION;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::SWAMP],
            &[],
            &[index::CLEAR_THE_LAND, index::ISLAND],
            &[index::VESUVA],
        );
        let swamp = lk::obj(&e, lk::P0, index::SWAMP);
        let island = lk::put_on_top(&mut e, lk::P0, index::ISLAND);
        let vesuva = lk::put_on_top(&mut e, lk::P1, index::VESUVA);
        lk::float(&mut e, lk::P0, &[(ManaColor::Green, 3)]);
        lk::cast_until_asked(&mut e, lk::P0, index::CLEAR_THE_LAND);
        let Pending::ChooseTargets { options, .. } = e.pending() else {
            panic!("expected a land choice, got {:?}", e.pending())
        };
        assert!(options.contains(&swamp));
        assert_eq!(options.contains(&island), revision < 9);
        lk::aim(&mut e, &[swamp], &[]);
        lk::settle(&mut e);
        assert!(lk::tapped(&e, vesuva));
    }
}

/// "Each player reveals the top five cards of their library, puts all land
/// cards revealed this way onto the battlefield tapped, and exiles the rest."
#[test]
fn clear_the_land_puts_in_the_lands_and_exiles_the_rest() {
    let mut e = lk::game_now(
        SEED,
        &[],
        &[],
        &[index::CLEAR_THE_LAND, index::GRIZZLY_BEARS],
        &[],
    );
    let bears = lk::put_on_top(&mut e, lk::P0, index::GRIZZLY_BEARS);
    let libraries = [lk::P0, lk::P1].map(|seat| library_size(&e, seat));
    let revealed = [lk::P0, lk::P1].map(|seat| lk::top_of(&e, seat, 5));
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 3)]);
    lk::cast_at(&mut e, lk::P0, index::CLEAR_THE_LAND, &[], &[]);
    for (at, seat) in [lk::P0, lk::P1].into_iter().enumerate() {
        assert_eq!(library_size(&e, seat), libraries[at] - 5);
        for &card in &revealed[at] {
            if card == bears {
                assert_eq!(lk::zone_of(&e, card), Zone::Exile);
            } else {
                assert_eq!(lk::zone_of(&e, card), Zone::Battlefield);
                assert!(lk::tapped(&e, card));
            }
        }
        assert_eq!(lands_of(&e, seat).len(), if at == 0 { 4 } else { 5 });
    }
}
