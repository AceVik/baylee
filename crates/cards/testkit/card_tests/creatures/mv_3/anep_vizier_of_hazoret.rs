//! Choose whether to exert this attacker before anyone can respond.
use super::{card_index, exert_as_attacker};

#[test]
fn anep_vizier_of_hazoret_exerts_as_it_attacks() {
    exert_as_attacker(card_index("0a73289f-0f0b-4316-be21-8edcbb08bd7c"));
}
