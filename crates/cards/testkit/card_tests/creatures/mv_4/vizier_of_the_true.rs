//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn vizier_of_the_true_exerts_as_it_attacks() {
    exert_as_attacker(card_index("0e31d70e-2b5e-4c32-81cf-aed2a13e8aa5"));
}
