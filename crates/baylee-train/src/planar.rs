//! The net never learnt the die. Force the house's roll or its next
//! payment step and leave every other decision to the net.
use baylee_core::{ids::GrantedActionId, preset::AIProfile};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_view::PlayerView;

/// The model catalog is built from ordinary cards. The plane and its
/// triggers still have rows, but those rows have no learned rule nodes.
pub(crate) fn plane_rule(key: &str) -> bool {
    use std::{collections::BTreeSet, sync::LazyLock};
    static RULES: LazyLock<BTreeSet<String>> = LazyLock::new(|| {
        let mut keys = BTreeSet::new();
        for plane in baylee_cards::planes() {
            let id = plane.index.get();
            keys.insert(format!("c/{id}/0"));
            keys.insert(format!("i/{id}/0"));
            for ability in 0..plane.abilities_for_face(0).len() {
                keys.insert(format!("a/{id}/0/{ability}"));
            }
        }
        keys
    });
    RULES.contains(key)
}

pub(crate) fn roll(
    view: &PlayerView,
    pending: &Pending,
    teams: &[Option<u8>],
) -> Option<PlayerAction> {
    let Pending::Priority { legal, .. } = pending else {
        return None;
    };
    if !legal
        .granted_actions
        .iter()
        .any(|g| g.id == GrantedActionId::PLANAR_ROLL)
    {
        return None;
    }
    let action = baylee_ai::HeuristicAgent::new(AIProfile::SHARP)
        .with_teams(teams.to_vec())
        .planar_roll(view, legal);
    if action.is_some() {
        return action;
    }
    // Declining the roll can leave only a pass. That was the house's
    // decision too, even though the masked net sees a single candidate.
    let mut remaining = legal.clone();
    remaining
        .granted_actions
        .retain(|g| g.id != GrantedActionId::PLANAR_ROLL);
    remaining
        .nothing_but_passing()
        .then_some(PlayerAction::PassPriority)
}

/// A strict seat can prove a house answer here by recomputing the
/// decision from exactly the view it was offered.
pub(crate) fn verified(
    view: &PlayerView,
    pending: &Pending,
    teams: &[Option<u8>],
    action: &PlayerAction,
    source: crate::features4::SourceKind4,
) -> bool {
    source == crate::features4::SourceKind4::House
        && roll(view, pending, teams).as_ref() == Some(action)
        && pending.answer_fault(action).is_none()
}

pub(crate) fn mask(candidates: &mut crate::features4::EncodedCandidates4) {
    candidates.candidates.retain(|c| {
        !matches!(c.action,
        Some(PlayerAction::TakeGrantedAction { id }) if id == GrantedActionId::PLANAR_ROLL)
    });
}
