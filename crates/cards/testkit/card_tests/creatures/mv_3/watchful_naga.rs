//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn watchful_naga_exerts_as_it_attacks() {
    exert_as_attacker(card_index("21932be9-cdfb-48d9-87c7-3d62eca98150"));
}
