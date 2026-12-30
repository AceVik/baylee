//! Only the creature that dealt damage can pay the additional cost.
use super::{ManaColor, Pending, Zone, card_index, dealt_damage, legends_kit as lk};

#[test]
fn treacherous_greed_sacrifices_the_dealer() {
    dealt_damage::play(
        card_index("5483f787-7aca-4efe-a39a-ea29f8c07f0d"),
        false,
        &[(ManaColor::White, 2), (ManaColor::Black, 1)],
        |e, affected, _| {
            if matches!(e.pending(), Pending::ChooseCards { .. }) {
                lk::choose(e, &[affected]);
                lk::settle(e);
            }
            assert_eq!(lk::zone_of(e, affected), Zone::Graveyard);
            assert_eq!(lk::life(e, lk::P1), 17);
        },
    );
}
