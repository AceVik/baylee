use super::*;

fn answer(n: u64, source: SourceKind4) -> (u64, StepProvenance4) {
    (
        n,
        StepProvenance4 {
            source,
            ..StepProvenance4::default()
        },
    )
}

#[test]
fn raw_answers_follow_only_the_network_inputs_in_global_order() -> Result<()> {
    let positions = [0, 3, 5];
    let a = answer(0, SourceKind4::Net);
    let b = answer(3, SourceKind4::Forced);
    let c = answer(5, SourceKind4::Net);
    assert_eq!(check_answers(&positions, &[a, b, c])?, 2);
    assert_eq!(check_answers(&[3], &[b])?, 0);
    assert!(check_answers(&positions, &[a, c]).is_err());
    assert!(check_answers(&positions, &[a, b, c, c]).is_err());
    for wrong in [
        [a, a, c],
        [b, a, c],
        [a, answer(1, SourceKind4::Forced), c],
        [a, b, answer(6, SourceKind4::Net)],
    ] {
        assert!(check_answers(&positions, &wrong).is_err());
    }
    Ok(())
}

#[test]
fn raw_answers_exclude_fallbacks_and_other_policies() {
    for source in [
        SourceKind4::House,
        SourceKind4::Search,
        SourceKind4::External,
    ] {
        assert!(check_answers(&[1], &[answer(1, source)]).is_err());
    }
}
