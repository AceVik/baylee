//! `cards/instants/promo_w2b/wild_ricochet.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn wild_ricochet() -> CardIndex {
    card_index("8c35fd11-be45-4984-bd83-6e4f3fbc47a9")
}

#[test]
fn wild_ricochet_redirects_original_spell_and_copies_with_new_target() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[grizzly_bears()],
        &[wild_ricochet()],
        &[lightning_bolt()],
    );
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());
    reach_their_main_phase(&mut engine, lk::P1);

    lk::float(&mut engine, lk::P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, lk::P1, lightning_bolt());
    lk::aim(&mut engine, &[], &[lk::P0]);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    let bolt_spell = on_stack(&engine, lightning_bolt()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut engine, lk::P0, wild_ricochet());
    lk::aim(&mut engine, &[bolt_spell], &[]);

    let mut target_step = 0u8;
    loop {
        pass_until(&mut engine, |e| {
            !matches!(e.pending(), Pending::Priority { .. }) || stack_is_empty(e)
        });
        match engine.pending().clone() {
            Pending::YesNo { .. } => lk::yes_no(&mut engine, true),
            Pending::ChooseTargets { .. } => {
                if target_step == 0 {
                    // Redirect original Lightning Bolt from P0 onto P1's Grizzly Bears.
                    lk::aim(&mut engine, &[bears], &[]);
                } else {
                    // Choose P1 as target for the Wild Ricochet copy.
                    lk::aim(&mut engine, &[], &[lk::P1]);
                }
                target_step += 1;
            }
            _ => break,
        }
    }

    assert_eq!(lk::life(&engine, lk::P0), 20);
    assert_eq!(lk::life(&engine, lk::P1), 17);
    assert!(in_graveyard(&engine, lk::P1, grizzly_bears()).is_some());
}
