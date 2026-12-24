//! Synthetic checks only. The longer command windows do not change
//! the orientation, main effects or eligibility of any exchange.
use super::*;
use Observation::{Added, Original};
use Ordering::Equal;
use Relation::{CommandLoss, GainAgainstLoss, IncompleteCommand};
use baylee_core::generated::index::{
    ALENA_KESSIG_TRAPPER as ALENA, COUNTERSPELL, ESIOR_WARDWING_FAMILIAR as ESIOR,
    GLACIAN_POWERSTONE_ENGINEER as GLACIAN, ISLAND, KEDISS_EMBERCLAW_FAMILIAR as KEDISS, MOUNTAIN,
    THE_UR_DRAGON as UR, WASTES,
};

#[test]
fn earlier_scope_and_static_exclusions_keep_the_same_descriptions() -> Result<()> {
    for (command, waste) in [(&[ESIOR, KEDISS][..], 95), (&[UR][..], 96)] {
        let rest = Counts::from([(COUNTERSPELL, 1), (WASTES, waste)]);
        for rule in [Rule::Even, Rule::Pips, Rule::Frozen] {
            let old = describe(&rest, 2, command, rule)?;
            assert!(matches!(old, Proposal::Choice { .. }));
            assert_eq!(describe_extended(&rest, 2, command, rule)?, old);
        }
    }
    Ok(())
}

#[test]
fn keep_each_partner_even_when_one_gain_is_blocked_by_the_other_loss() -> Result<()> {
    let rest = Counts::from([(COUNTERSPELL, 1), (WASTES, 95)]);
    for blue in [ESIOR, GLACIAN] {
        let command = &[blue, ALENA];
        let Proposal::Choice {
            original,
            exchanges,
        } = describe_extended(&rest, 2, command, Rule::Even)?
        else {
            anyhow::bail!("missing extended exchanges")
        };
        let Proposal::Choice {
            original: prior,
            exchanges: old,
        } = describe(&rest, 2, command, Rule::Even)?
        else {
            anyhow::bail!("missing previous exchanges")
        };
        assert_eq!(original, prior);
        assert!(exchanges.keys().eq(old.keys()));
        for (key, entry) in exchanges {
            assert_eq!(entry.fill, old[&key].fill);
            assert_eq!(
                entry.description.extrema.main,
                old[&key].description.extrema.main
            );
            assert_eq!(old[&key].classes(), (IncompleteCommand, IncompleteCommand));
            assert_eq!(entry.classes(), (CommandLoss, CommandLoss));
            let sign = if key.1 == ISLAND { Greater } else { Less };
            for (id, expected) in [(blue, sign), (ALENA, sign.reverse())] {
                let Effect::Measured { draws, .. } = &entry.command[&id] else {
                    anyhow::bail!("missing partner")
                };
                for window in [draws.earlier, draws.later] {
                    let delta = match window {
                        Original(d) if id == ESIOR => d,
                        Added(d) if id != ESIOR => d,
                        _ => anyhow::bail!("incorrect measurement origin"),
                    };
                    assert_eq!(delta.direction, expected);
                }
            }
            if blue == ESIOR {
                assert_eq!(entry.command[&blue], old[&key].command[&blue]);
            }
        }
    }
    Ok(())
}

#[test]
fn ties_and_smaller_gains_survive_the_common_description_path() -> Result<()> {
    // Keep an actual proposal's identity and inject exact small fractions
    // to exercise a tie without choosing a deck from observed data.
    let rest = Counts::from([(COUNTERSPELL, 1), (WASTES, 95)]);
    let command = &[ESIOR, ALENA];
    let mut batch = extended_batch(&rest, 2, command, Rule::Even)?;
    let Batch::Choice { rows, .. } = &mut batch else {
        anyhow::bail!("missing exchanges")
    };
    let (_, row) = rows
        .iter_mut()
        .find(|(swap, _)| swap.added == MOUNTAIN)
        .unwrap();
    let delta = |direction, changed_hits, possible| Delta {
        direction,
        changed_hits,
        possible,
    };
    let measured = |earlier, later| Effect::Measured {
        reserve: Equal,
        draws: Changes { earlier, later },
    };
    let small = delta(Greater, 1, 5);
    let flat = delta(Equal, 0, 7);
    row.command.insert(ESIOR, measured(small, flat));
    row.command
        .insert(ALENA, measured(delta(Greater, 1, 3), delta(Greater, 1, 4)));
    row.main
        .insert(COUNTERSPELL, measured(delta(Less, 2, 6), delta(Less, 1, 3)));
    let Proposal::Choice { exchanges, .. } = describe_batch(batch, command)? else {
        anyhow::bail!("missing descriptions")
    };
    let entry = &exchanges[&(ISLAND, MOUNTAIN)];
    assert_eq!(
        entry.classes(),
        (GainAgainstLoss(Equal), GainAgainstLoss(Less))
    );
    assert_eq!(
        entry.command[&ESIOR],
        Effect::Measured {
            reserve: Equal,
            draws: Windows {
                earlier: Original(small),
                later: Original(flat)
            }
        }
    );
    Ok(())
}
