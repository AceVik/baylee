//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn rohirrim_chargers_exerts_as_it_attacks() {
    exert_as_attacker(card_index("8e638c52-e7b9-445b-adcf-77b58e06c2ba"));
}
