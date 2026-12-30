//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn themberchaud_exerts_as_it_attacks() {
    exert_as_attacker(card_index("a422a5b0-1aff-4d07-bcc5-edfbda09dc44"));
}
