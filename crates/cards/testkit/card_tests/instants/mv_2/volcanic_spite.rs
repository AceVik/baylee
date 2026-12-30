//! Volcanic Spite deals three and offers a private exchange.
use super::{card_index, private_bottom_and_draw};

#[test]
fn volcanic_spite_keeps_the_bottom_card_private() {
    private_bottom_and_draw(
        card_index("10426070-2e6f-47a5-bc8d-16dcfb058b26"),
        baylee_core::generated::index::HILL_GIANT,
    );
}
