use super::*;

#[test]
fn strict_settings_refuse_clamping_and_unsupported_encoders() {
    for encoder in [10, 11] {
        for depth in 1..=8 {
            assert!(check_settings(encoder, depth).is_ok());
        }
        for depth in [0, 9, u8::MAX] {
            assert!(check_settings(encoder, depth).is_err());
        }
    }
    for encoder in [0, 7, 8, 9, 12] {
        assert!(check_settings(encoder, 2).is_err());
    }
}

#[test]
fn strict_origin_requires_greedy_fixed_depth_without_a_sampling_probability() {
    let net = StepProvenance4 {
        source: SourceKind4::Net,
        thinking_steps: 3,
        ..StepProvenance4::default()
    };
    assert!(check_origin(&net, 3).is_ok());
    assert!(check_origin(&net, 4).is_err());
    for invalid in [
        StepProvenance4 {
            temperature: 0.1,
            ..net
        },
        StepProvenance4 {
            temperature: f32::NAN,
            ..net
        },
        StepProvenance4 {
            has_logprob: true,
            ..net
        },
        StepProvenance4 {
            behavior_logprob: -0.5,
            ..net
        },
        StepProvenance4 {
            source: SourceKind4::House,
            ..net
        },
        StepProvenance4 {
            source: SourceKind4::Forced,
            ..net
        },
    ] {
        assert!(check_origin(&invalid, 3).is_err());
    }
    for thinking_steps in [0, 1] {
        let forced = StepProvenance4 {
            source: SourceKind4::Forced,
            thinking_steps,
            ..net
        };
        assert!(check_origin(&forced, 3).is_ok());
    }
}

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
