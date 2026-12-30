//! Three creatures get different numbers of +1/+1 counters.
use super::{CounterKind, ManaColor, card_index, three_distinct_creatures};

#[test]
fn incremental_growth_needs_three_distinct_creatures() {
    three_distinct_creatures(
        card_index("802ff367-e52e-4f79-aa0f-96c45fe477a0"),
        ManaColor::Green,
        CounterKind::P1P1,
    );
}
