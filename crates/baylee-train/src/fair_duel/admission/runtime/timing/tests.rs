use super::*;

fn clock<const N: usize>(ticks: [u64; N]) -> impl FnMut() -> Instant {
    let start = Instant::now();
    let mut times = ticks.into_iter();
    move || start + Duration::from_millis(times.next().expect("unexpected clock read"))
}

const LIMIT: Duration = Duration::from_millis(10);

#[test]
fn timing_includes_initialization_and_the_entire_last_step() -> Result<()> {
    let (steps, elapsed) = play(
        LIMIT,
        clock([1, 3, 5, 6, 10]),
        || Ok(0),
        |steps| {
            *steps += 1;
            Ok(*steps == 2)
        },
    )?;
    assert_eq!(steps, 2);
    assert_eq!(elapsed, Duration::from_millis(9));
    for late in [10, 11] {
        let error = play(LIMIT, clock([0, 3, late]), || Ok(()), |()| Ok(true)).unwrap_err();
        assert_eq!(
            error.downcast_ref::<DuelCap>(),
            Some(&DuelCap::Time {
                limit: LIMIT,
                elapsed: Duration::from_millis(late),
            })
        );
    }
    Ok(())
}

#[test]
fn no_decision_after_expiry_or_failed_step() {
    let error = play(
        LIMIT,
        clock([0, 10]),
        || Ok(()),
        |()| panic!("late first step"),
    )
    .unwrap_err();
    assert!(error.is::<DuelCap>());
    let mut count = 0;
    let error = play(
        LIMIT,
        clock([0, 1, 9, 10]),
        || Ok(()),
        |()| {
            count += 1;
            Ok(false)
        },
    )
    .unwrap_err();
    assert_eq!(count, 1);
    assert!(error.is::<DuelCap>());
    let error = play(
        LIMIT,
        clock([0, 1]),
        || Ok(()),
        |()| anyhow::bail!("failed step"),
    )
    .unwrap_err();
    assert!(!error.is::<DuelCap>());
    assert_eq!(error.to_string(), "failed step");
}

#[test]
fn empty_budget_and_regressing_clock_are_invalid() {
    assert!(
        play::<()>(
            Duration::ZERO,
            clock([]),
            || panic!("begin"),
            |()| panic!("step")
        )
        .is_err()
    );
    let error = play(LIMIT, clock([0, 5, 4]), || Ok(()), |()| Ok(true)).unwrap_err();
    assert!(!error.is::<DuelCap>());
    assert!(error.to_string().contains("regressed"));
}
