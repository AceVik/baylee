//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn glory_bound_initiate_exerts_as_it_attacks() {
    exert_as_attacker(card_index("b5582be1-6c2f-4052-80da-bf8f1913567b"));
}
