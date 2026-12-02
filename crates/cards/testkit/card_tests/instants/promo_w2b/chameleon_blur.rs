//! `cards/instants/promo_w2b/chameleon_blur.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn chameleon_blur() -> CardIndex {
    card_index("6ac8ac31-02ce-48e0-98b9-1c5858e1f593")
}

#[test]
fn chameleon_blur_prevents_creature_damage_to_players_only() {
    let mut engine = lk::game(
        SEED,
        &[
            index::CRAW_WURM,
            grizzly_bears(),
            index::PRODIGAL_SORCERER,
        ],
        &[grizzly_bears()],
        &[chameleon_blur(), shock()],
        &[],
    );
    let wurm = lk::obj(&engine, lk::P0, index::CRAW_WURM);
    let my_bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let prodigal = lk::obj(&engine, lk::P0, index::PRODIGAL_SORCERER);
    let their_bears = lk::obj(&engine, lk::P1, grizzly_bears());

    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut engine, lk::P0, chameleon_blur());
    lk::settle(&mut engine);

    // Prodigal Sorcerer's noncombat creature damage to P1 is prevented.
    let sorc_ab = kit::offered(&engine, prodigal)[0];
    kit::activate_object(&mut engine, lk::P0, prodigal, sorc_ab);
    lk::aim(&mut engine, &[], &[lk::P1]);
    lk::settle(&mut engine);
    assert_eq!(lk::life(&engine, lk::P1), 20);

    // Noncreature spell (Shock) still deals damage to P1.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, lk::P0, shock(), &[], &[lk::P1]);
    assert_eq!(lk::life(&engine, lk::P1), 18);

    // Combat damage: Craw Wurm to P1 is prevented, while creature-to-creature damage still kills both Bears.
    let _ = lk::attack(&mut engine, &[wurm, my_bears]);
    lk::block(&mut engine, &[(their_bears, my_bears)]);
    lk::through_combat(&mut engine);

    assert_eq!(lk::life(&engine, lk::P1), 18);
    assert!(in_graveyard(&engine, lk::P0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, lk::P1, grizzly_bears()).is_some());
}
