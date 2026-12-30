//! Three creatures get different numbers of -1/-1 counters.
use super::{CounterKind, ManaColor, card_index, three_distinct_creatures};

#[test]
fn incremental_blight_needs_three_distinct_creatures() {
    three_distinct_creatures(
        card_index("159cd205-6afc-4d8c-a4b9-501911a9c345"),
        ManaColor::Black,
        CounterKind::M1M1,
    );
}
