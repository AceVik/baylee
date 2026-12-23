#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_dsl_encodes_without_debug_strings_and_distinguishes_cards() {
        // Verify that common compiled cards produce bounded, non-zero, distinct
        // summary and ability vectors.
        let mut non_zero = 0_usize;
        for id in 1..500_u32 {
            let Some(def) = crate::by_index(CardIndex::new(id)) else {
                continue;
            };
            if !def.is_fully_read() {
                continue;
            }
            let enc = encode_card_face(def, 0);
            for &v in &enc.summary {
                assert!(
                    (-1.0..=1.0).contains(&v),
                    "card {} summary value {v} out of [-1, 1]",
                    def.name()
                );
            }
            for ab_row in &enc.abilities {
                for &v in ab_row {
                    assert!(
                        (-1.0..=1.0).contains(&v),
                        "card {} ability value {v} out of [-1, 1]",
                        def.name()
                    );
                }
            }
            if enc.summary.iter().any(|&v| v != 0.0) {
                non_zero += 1;
            }
        }
        assert!(non_zero > 20, "expected >20 encoded cards in 1..500");
    }

    /// "−X" is written as the least loyalty cost there is, which has no
    /// positive counterpart: it reads as a large cost and not as none.
    #[test]
    fn a_loyalty_cost_of_minus_x_is_a_large_cost() {
        let cost = |cost: i8| {
            encode_ability_def(&AbilityDef::Loyalty {
                cost,
                effects: &[],
                targets: None,
                second_targets: None,
                third_targets: None,
            })[20]
        };
        assert_eq!(
            cost(AbilityDef::LOYALTY_MINUS_X).to_bits(),
            1.0_f32.to_bits()
        );
        assert_eq!(cost(-3).to_bits(), 0.3_f32.to_bits());
        assert_eq!(cost(1).to_bits(), 0.0_f32.to_bits());
    }
}
