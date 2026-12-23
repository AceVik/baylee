//! Moonstone Harbinger, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Whenever you gain or lose life during your turn, …. This ability triggers
/// only once each turn": one ability, so a loss and a gain in one turn are one
/// +1/+0. Below rules revision 6 each event had a limit of its own.
#[test]
fn a_loss_and_a_gain_in_one_turn_share_the_limit() {
    for (revision, power) in [(5, 3), (baylee_core::preset::RULES_REVISION, 2)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::MOONSTONE_HARBINGER],
            &[],
            &[index::NIGHT_S_WHISPER, index::ANGEL_S_MERCY],
            &[],
        );
        let bat = lk::obj(&e, lk::P0, index::MOONSTONE_HARBINGER);
        assert_eq!(pt(&e, bat), (1, 3));
        lk::float(&mut e, lk::P0, &[(ManaColor::Black, 2)]);
        lk::cast_at(&mut e, lk::P0, index::NIGHT_S_WHISPER, &[], &[]);
        assert_eq!(lk::life(&e, lk::P0), 18);
        assert_eq!(pt(&e, bat), (2, 3), "the loss is heard");
        lk::float(&mut e, lk::P0, &[(ManaColor::White, 4)]);
        lk::cast_at(&mut e, lk::P0, index::ANGEL_S_MERCY, &[], &[]);
        assert_eq!(lk::life(&e, lk::P0), 25);
        assert_eq!(pt(&e, bat), (power, 3), "revision {revision}");
    }
}
