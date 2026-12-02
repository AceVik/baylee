//! `crates/cards/sets/2005/src/rav/centaur_safeguard.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn centaur_safeguard() -> CardIndex {
    card_index("468604f2-52e6-4bb1-8a4f-ad0851288cba")
}

/// Centaur Safeguard ({2}{G/W} 3/1 Centaur Warrior):
/// "When this creature dies, you may gain 3 life."
#[test]
fn centaur_safeguard_casts_with_hybrid_and_may_gain_3_life_on_death() {
    for accept in [true, false] {
        let mut e = lk::game(
            SEED + u64::from(accept),
            &[],
            &[],
            &[centaur_safeguard(), index::LIGHTNING_BOLT],
            &[],
        );

        // Cast with {2}{W} to exercise hybrid {G/W}.
        lk::float(
            &mut e,
            lk::P0,
            &[
                (ManaColor::White, 1),
                (ManaColor::Red, 1),
                (ManaColor::Colorless, 2),
            ],
        );
        lk::cast_at(&mut e, lk::P0, centaur_safeguard(), &[], &[]);
        let safeguard = lk::obj(&e, lk::P0, centaur_safeguard());
        assert_eq!(pt(&e, safeguard), (3, 1));

        lk::announce(
            &mut e,
            lk::P0,
            index::LIGHTNING_BOLT,
            0,
            0,
            &[safeguard],
            &[],
        );
        pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
        lk::yes_no(&mut e, accept);
        lk::settle(&mut e);

        assert_eq!(
            lk::life(&e, lk::P0),
            if accept { 23 } else { 20 },
            "accepting gains 3 life; declining gains 0"
        );
    }
}
