//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn trueheart_twins_exerts_as_it_attacks() {
    exert_as_attacker(card_index("5d3be0d2-0940-4904-9f12-de592c990bdb"));
}
