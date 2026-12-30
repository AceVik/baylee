//! Only creatures that dealt damage return to hand.
use super::{ManaColor, Zone, card_index, dealt_damage, legends_kit as lk};

#[test]
fn restore_the_peace_returns_the_dealer() {
    dealt_damage::play(
        card_index("aeca0661-8b71-4085-81e9-bb0884fc9831"),
        false,
        &[(ManaColor::White, 2), (ManaColor::Blue, 1)],
        |e, affected, _| {
            assert_eq!(lk::zone_of(e, affected), Zone::Hand);
        },
    );
}
