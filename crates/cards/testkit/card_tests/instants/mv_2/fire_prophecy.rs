//! Fire Prophecy deals three and offers a private exchange.
use super::{card_index, private_bottom_and_draw};

#[test]
fn fire_prophecy_keeps_the_bottom_card_private() {
    private_bottom_and_draw(
        card_index("b5e51171-2e36-4b09-b43d-e5d437a19305"),
        baylee_core::generated::index::HILL_GIANT,
    );
}
