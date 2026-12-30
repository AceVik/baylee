//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn battlefield_scavenger_exerts_as_it_attacks() {
    exert_as_attacker(card_index("f88b0634-144a-4a33-a369-62df8edf05fe"));
}
