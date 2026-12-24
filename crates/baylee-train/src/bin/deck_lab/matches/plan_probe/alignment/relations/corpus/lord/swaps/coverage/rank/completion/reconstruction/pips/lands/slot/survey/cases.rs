//! Paired inputs for the exact same option menu. The missing card and
//! its frequency never enter the two feature projections.
use super::super::frozen;
use super::super::projection::{Model, rows};
use super::{CardIndex, Class, Counts, Result, ensure, visit_labeled};

mod diagnosis;
mod learning;

#[derive(Debug, PartialEq)]
struct Case {
    remaining: Vec<[f64; 2]>,
    both: Vec<[f64; 2]>,
    target: usize,
    copies: u32,
}

fn cases(main: &Counts, leaders: &[CardIndex], format: &str) -> Result<Vec<Case>> {
    Ok(grouped(main, leaders, format)?.0)
}

fn grouped(main: &Counts, leaders: &[CardIndex], format: &str) -> Result<(Vec<Case>, [u64; 6])> {
    let mut cases = Vec::new();
    let groups = visit_labeled(main, leaders, format, |slot, target, copies| {
        let remaining = rows(slot, Model::Remaining)?;
        let both = rows(slot, Model::Both)?;
        ensure!(remaining.len() == slot.menu.len() && both.len() == slot.menu.len());
        ensure!(
            remaining
                .iter()
                .zip(&both)
                .all(|(a, b)| a[0].to_bits() == b[0].to_bits() && a[1].to_bits() == 0)
        );
        ensure!(target < both.len() && copies > 0);
        cases.push(Case {
            remaining,
            both,
            target,
            copies,
        });
        Ok(())
    })?;
    ensure!(
        cases.iter().map(|c| u64::from(c.copies)).sum::<u64>()
            == groups[Class::MixedDemand as usize]
    );
    Ok((cases, groups))
}

#[test]
fn shared_residual_hides_answer_and_original_copy_count() -> Result<()> {
    use baylee_core::generated::index::{COUNTERSPELL, ISLAND, LIGHTNING_BOLT, MOUNTAIN};
    let mut full = Counts::from([(ISLAND, 58), (COUNTERSPELL, 1), (LIGHTNING_BOLT, 1)]);
    let a = cases(&full, &[], "constructed")?;
    full.insert(ISLAND, 57);
    full.insert(MOUNTAIN, 1);
    let b = cases(&full, &[], "constructed")?;
    assert_eq!((a.len(), b.len()), (1, 2));
    assert_eq!((a[0].target, a[0].copies), (1, 58));
    assert_eq!((b[0].target, b[0].copies), (1, 57));
    assert_eq!((b[1].target, b[1].copies), (3, 1));
    assert_eq!(a[0].remaining, b[1].remaining);
    assert_eq!(a[0].both, b[1].both);
    assert_eq!(a[0].both.len(), 5);
    assert_ne!(a[0].remaining, a[0].both);
    assert_ne!(a[0].remaining, b[0].remaining);
    assert!(cases(&full, &[], "starter_limited")?.is_empty());
    full.remove(&LIGHTNING_BOLT);
    full.insert(ISLAND, 58);
    assert!(cases(&full, &[], "constructed")?.is_empty());
    Ok(())
}

#[test]
fn missing_forced_and_empty_answers_cannot_become_cases() -> Result<()> {
    use baylee_core::generated::index::{ISLAND, KRENKO_MOB_BOSS, MOUNTAIN};
    let leaders = [KRENKO_MOB_BOSS];
    for full in [
        Counts::from([(MOUNTAIN, 99)]),
        Counts::from([(MOUNTAIN, 98), (ISLAND, 1)]),
        Counts::from([(MOUNTAIN, 98)]),
    ] {
        assert!(cases(&full, &leaders, "commander")?.is_empty());
    }
    Ok(())
}
