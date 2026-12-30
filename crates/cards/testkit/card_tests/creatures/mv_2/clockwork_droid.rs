//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn clockwork_droid_exerts_as_it_attacks() {
    exert_as_attacker(card_index("0aa875dc-89ae-4e7a-b10d-aadde8e2b95c"));
}
