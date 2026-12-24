//! Separate synthetic commander probe. Unsupported higher costs keep
//! the old static observation, never synthetic zero-hit windows.
use super::super::super::draws::extended::command_zone;
use super::{BTreeMap, CardIndex, FirstCast, Result, evaluate};

pub(in super::super::super::super) fn leaders_extended(
    rest: &BTreeMap<CardIndex, u32>,
    fill: [u32; 5],
    command: &[CardIndex],
) -> Result<BTreeMap<CardIndex, FirstCast>> {
    evaluate(rest, fill, command, command_zone)
}

#[cfg(test)]
mod tests {
    use super::super::{Coverage, leaders};
    use super::*;
    use baylee_core::generated::index::{
        AKROMA_ANGEL_OF_WRATH as AKROMA, BLIGHTSTEEL_COLOSSUS, ELESH_NORN_GRAND_CENOBITE as ELESH,
        ESIOR_WARDWING_FAMILIAR as ESIOR, GENERAL_KUDRO_OF_DRANNITH as KUDRO,
        ISAMARU_HOUND_OF_KONDA as WHITE, KARN_SILVER_GOLEM as KARN, KHALNI_HYDRA,
        KRENKO_MOB_BOSS as KRENKO, NIV_MIZZET_PARUN as NIV, ORNITHOPTER, PLAINS,
        RHYS_THE_REDEEMED as HYBRID, WASTES,
    };

    #[test]
    fn exact_parity_for_earlier_costs_and_both_partner_orders() -> Result<()> {
        let rest = BTreeMap::from([(WASTES, 90)]);
        for fill in [[1, 2, 1, 2, 2], [0, 0, 0, 0, 8]] {
            for ids in [[WHITE, ESIOR], [KUDRO, KRENKO], [HYBRID, ORNITHOPTER]] {
                let expected = leaders(&rest, fill, &ids)?;
                assert_eq!(leaders_extended(&rest, fill, &ids)?, expected);
                assert_eq!(leaders_extended(&rest, fill, &[ids[1], ids[0]])?, expected);
            }
        }
        Ok(())
    }

    #[test]
    fn fifteen_physical_cards_and_known_required_subsets() -> Result<()> {
        // All five lands must be included among 11 or 12 draws.
        // Choose six or seven additional cards out of ten nonlands.
        let rest = BTreeMap::from([(WASTES, 5), (ORNITHOPTER, 10)]);
        let rows = leaders_extended(&rest, [0; 5], &[KARN, NIV])?;
        assert_eq!(
            rows[&KARN],
            FirstCast::Fixed {
                value: 5,
                capacity: Coverage::Reserve(0),
                counts: [(210, 1365), (120, 455)]
            }
        );
        assert_eq!(
            rows[&NIV],
            FirstCast::Fixed {
                value: 6,
                capacity: Coverage::Unknown,
                counts: [(0, 455), (0, 105)]
            }
        );
        // With exactly three Islands and three Mountains, Niv needs
        // those six cards plus six or seven of the nine remaining cards.
        let rest = BTreeMap::from([(WASTES, 9)]);
        let fill = [0, 3, 0, 3, 0];
        let rows = leaders_extended(&rest, fill, &[NIV, KARN])?;
        assert_eq!(rows, leaders_extended(&rest, fill, &[KARN, NIV])?);
        assert_eq!(
            rows[&NIV],
            FirstCast::Fixed {
                value: 6,
                capacity: Coverage::Reserve(0),
                counts: [(84, 455), (36, 105)]
            }
        );
        assert!(matches!(
            leaders(&rest, fill, &[NIV])?[&NIV],
            FirstCast::AboveFour { .. }
        ));
        // Exactly two Plains. To leave out two or one cards while
        // retaining both Plains, choose omissions from the other 13.
        let rest = BTreeMap::from([(WASTES, 13)]);
        let rows = leaders_extended(&rest, [2, 0, 0, 0, 0], &[ELESH])?;
        assert_eq!(
            rows[&ELESH],
            FirstCast::Fixed {
                value: 7,
                capacity: Coverage::Reserve(0),
                counts: [(78, 105), (13, 15)]
            }
        );
        let rest = BTreeMap::from([(WASTES, 12)]);
        let rows = leaders_extended(&rest, [3, 0, 0, 0, 0], &[AKROMA])?;
        assert_eq!(
            rows[&AKROMA],
            FirstCast::Fixed {
                value: 8,
                capacity: Coverage::Reserve(0),
                counts: [(12, 15), (1, 1)]
            }
        );
        Ok(())
    }

    #[test]
    fn unsupported_costs_and_invalid_inputs_are_not_zero_observations() -> Result<()> {
        let rest = BTreeMap::from([(WASTES, 7)]);
        let fill = [0, 0, 0, 0, 8];
        let rows = leaders_extended(&rest, fill, &[KHALNI_HYDRA, BLIGHTSTEEL_COLOSSUS])?;
        assert_eq!(
            rows[&KHALNI_HYDRA],
            FirstCast::AboveFour {
                value: 8,
                capacity: Coverage::Reserve(0)
            }
        );
        assert_eq!(
            rows[&BLIGHTSTEEL_COLOSSUS],
            FirstCast::AboveFour {
                value: 12,
                capacity: Coverage::Reserve(3)
            }
        );
        for ids in [
            &[][..],
            &[NIV, NIV],
            &[PLAINS],
            &[WASTES],
            &[KARN, NIV, ELESH],
        ] {
            assert!(leaders_extended(&rest, fill, ids).is_err());
        }
        // Enough cards for the earlier draw only is not a valid pair.
        assert!(leaders_extended(&rest, [0, 0, 0, 0, 7], &[KARN, AKROMA]).is_err());
        assert!(leaders_extended(&rest, [u32::MAX; 5], &[KARN]).is_err());
        Ok(())
    }
}
