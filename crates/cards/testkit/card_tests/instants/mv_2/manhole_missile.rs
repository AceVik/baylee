//! Manhole Missile deals three and offers a private exchange.
use super::{card_index, private_bottom_and_draw};

#[test]
fn manhole_missile_keeps_the_bottom_card_private() {
    private_bottom_and_draw(
        card_index("c596b847-4e05-4279-8675-b4e39cb3dc91"),
        baylee_core::generated::index::HILL_GIANT,
    );
}
