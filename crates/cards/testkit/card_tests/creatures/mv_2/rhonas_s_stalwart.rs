//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn rhonas_s_stalwart_exerts_as_it_attacks() {
    exert_as_attacker(card_index("8c95230b-7a4a-4293-ab5f-2070d951082b"));
}
