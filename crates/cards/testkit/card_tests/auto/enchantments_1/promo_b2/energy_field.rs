//! Energy Field (USG #73), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// Casts a Lightning Bolt of `seat` at the first player.
#[track_caller]
fn bolt_me(e: &mut Engine<RegistryLookup>, seat: PlayerId) {
    if seat == lk::P1 {
        e.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    }
    lk::float(e, seat, &[(ManaColor::Red, 1)]);
    lk::cast_at(e, seat, index::LIGHTNING_BOLT, &[], &[lk::P0]);
}

/// "Prevent all damage that would be dealt to you by sources you don't
/// control. When a card is put into your graveyard from anywhere, sacrifice
/// this enchantment." The opponent's Bolt does nothing and lies in their
/// graveyard; the own one deals its 3, and the card costs the Field.
#[test]
fn energy_field_stops_their_bolt_and_falls_to_the_own_graveyard() {
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::ENERGY_FIELD],
            &[],
            &[index::LIGHTNING_BOLT],
            &[index::LIGHTNING_BOLT],
        );
        let field = lk::obj(&e, lk::P0, index::ENERGY_FIELD);
        bolt_me(&mut e, lk::P1);
        let after_theirs = if revision > 5 { 20 } else { 17 };
        assert_eq!(lk::life(&e, lk::P0), after_theirs, "revision {revision}");
        assert_eq!(lk::zone_of(&e, field), Zone::Battlefield);

        pass_until(
            &mut e,
            |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
        );
        bolt_me(&mut e, lk::P0);
        assert_eq!(lk::life(&e, lk::P0), after_theirs - 3);
        let home = if revision > 5 {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        assert_eq!(lk::zone_of(&e, field), home, "revision {revision}");
    }
}
