//! Structural provenance checks against the reconstructed authorized menu.
use crate::{
    features4::{HeadKind4, SeatKnowledge4, SourceKind4, StepProvenance4},
    features7::encode_candidates7_grouped,
};
use anyhow::ensure;
use baylee_core::ids::PlayerId;
use baylee_engine::choice::Pending;
use baylee_gamehost::Session;

pub(super) fn observe_all(session: &Session, encoder: u32, knowledge: &mut [SeatKnowledge4]) {
    for (index, memory) in knowledge.iter_mut().enumerate() {
        let seat = PlayerId::new(u8::try_from(index).expect("validated seat roster"));
        match encoder {
            9 => memory.observe_with_announcement_context(
                &session.observe_view_with_announcement_context(seat),
            ),
            8 => memory
                .observe_with_payment_context(&session.observe_view_with_payment_context(seat)),
            _ => memory.observe(&session.observe_view_with_context(seat)),
        };
    }
}

pub(super) fn validate(
    encoder: u32,
    view: &baylee_view::PlayerView,
    pending: &Pending,
    knowledge: &SeatKnowledge4,
    teams: &[Option<u8>],
    provenance: &StepProvenance4,
) -> anyhow::Result<()> {
    let state = match encoder {
        9 => crate::features9::encode_state9(view, Some(pending), Some(knowledge), teams),
        8 => crate::features8::encode_state8(view, Some(pending), Some(knowledge), teams),
        _ => crate::features7::encode_state7(view, Some(pending), Some(knowledge), teams),
    };
    let menu = encode_candidates7_grouped(&state, view, pending);
    let forced = match menu.head {
        HeadKind4::SingleChoice => menu.candidates.len() <= 1,
        HeadKind4::SubsetPick => menu.candidates.is_empty(),
        HeadKind4::PairPick => menu.pairs.is_empty(),
        HeadKind4::ScalarValue => menu.max_choices <= menu.min_choices,
    };
    ensure!(
        (provenance.source == SourceKind4::Forced) == forced,
        "research source forcedness differs from reconstructed menu"
    );
    ensure!(
        valid_behavior(&menu, view, pending, provenance),
        "invalid research behavior provenance: {provenance:?}"
    );
    Ok(())
}

/// The research behaviour contract for an answer at `menu`.
fn valid_behavior(
    menu: &crate::features4::EncodedCandidates4,
    view: &baylee_view::PlayerView,
    pending: &Pending,
    provenance: &StepProvenance4,
) -> bool {
    match provenance.source {
        SourceKind4::Forced => !provenance.has_logprob && provenance.behavior_logprob == 0.0,
        SourceKind4::Net => {
            let scalar = menu.head == HeadKind4::ScalarValue;
            // Research conversions stay under the categorical contract: a
            // collector's subset or pair probability (the combat contract's)
            // is one more claim on a menu this contract does not certify.
            let supported = crate::features4::certifies_behavior_probability4(
                baylee_train_ops::admission::ProbabilityContract::Categorical,
                menu,
                view,
                pending,
            );
            // Historical original sidecars may claim an LP for an unsafe menu.
            // Feature replay discards it before publishing any actor target.
            let claimed_where_allowed = if provenance.has_logprob {
                !scalar
            } else {
                !supported && provenance.behavior_logprob == 0.0
            };
            claimed_where_allowed
                && provenance.behavior_logprob.is_finite()
                && provenance.behavior_logprob <= 0.0
                && provenance.thinking_steps == 2
                && (provenance.temperature - 0.7).abs() < 1e-6
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features4::EncodedCandidates4;
    use baylee_core::preset::AIProfile;
    use baylee_view::PlayerView;

    fn test_menu(head: HeadKind4) -> (PlayerView, Pending, EncodedCandidates4) {
        let deck = crate::housedeck::HouseDeck::named("victory").unwrap();
        let preset = crate::selfplay::table_for(12, &[&deck, &deck], &[AIProfile::STEADY; 2], &[]);
        let session = Session::new(&preset).unwrap();
        let view = session.observe_view(PlayerId::new(0));
        let pending = Pending::Mulligan {
            player: view.seat,
            taken: 0,
            next_is_free: false,
            can_take: true,
        };
        let state = crate::features7::encode_state7(&view, Some(&pending), None, &[]);
        let mut menu = encode_candidates7_grouped(&state, &view, &pending);
        menu.head = head;
        (view, pending, menu)
    }

    /// Under `injective_categorical_menu_v1`, only supported categorical
    /// menus require a behavior probability; other heads/unsafe menus may
    /// carry none (with zero logprob), while scalar values never claim one.
    #[test]
    fn only_supported_categorical_menus_require_behavior_probability() {
        let net = |has_logprob, behavior_logprob| StepProvenance4 {
            source: SourceKind4::Net,
            temperature: 0.7,
            thinking_steps: 2,
            behavior_logprob,
            has_logprob,
        };
        let (view, pending, single) = test_menu(HeadKind4::SingleChoice);
        assert!(valid_behavior(&single, &view, &pending, &net(true, -0.7)));
        assert!(!valid_behavior(&single, &view, &pending, &net(false, 0.0)));
        assert!(!valid_behavior(&single, &view, &pending, &net(false, -0.7)));
        for head in [HeadKind4::SubsetPick, HeadKind4::PairPick] {
            let (view, pending, menu) = test_menu(head);
            assert!(
                valid_behavior(&menu, &view, &pending, &net(true, -0.7)),
                "{head:?}"
            );
            assert!(
                valid_behavior(&menu, &view, &pending, &net(false, 0.0)),
                "{head:?}"
            );
            assert!(
                !valid_behavior(&menu, &view, &pending, &net(false, -0.7)),
                "{head:?}"
            );
        }
        let (view, pending, scalar) = test_menu(HeadKind4::ScalarValue);
        assert!(valid_behavior(&scalar, &view, &pending, &net(false, 0.0)));
        assert!(!valid_behavior(&scalar, &view, &pending, &net(true, -0.7)));
    }
}
