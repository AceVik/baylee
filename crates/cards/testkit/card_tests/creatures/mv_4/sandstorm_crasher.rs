//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn sandstorm_crasher_exerts_as_it_attacks() {
    exert_as_attacker(card_index("d1597137-5609-4012-93bb-19c49c9cf2c3"));
}
