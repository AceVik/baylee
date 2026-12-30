//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn oketra_s_avenger_exerts_as_it_attacks() {
    exert_as_attacker(card_index("8f064160-3afe-408a-85b4-b335eae8571c"));
}
