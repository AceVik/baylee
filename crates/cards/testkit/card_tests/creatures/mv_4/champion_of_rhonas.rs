//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn champion_of_rhonas_exerts_as_it_attacks() {
    exert_as_attacker(card_index("517502e4-4588-4327-b2c0-451f4531fecc"));
}
