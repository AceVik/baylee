//! Pinned openings only. Two distinct tap commands stay distinct in the
//! policy, even when replay proves their effects identical.
use super::{Contrast, EncodedCandidates4, Pending, PlayerAction, Puzzle, SEAT, TEAMS, exact_tap};
use anyhow::{Context as _, Result, bail, ensure};
use baylee_train::features4::{
    PendingKind4, decode_action4, encode_executed_action4, supports_single_probability4,
};
use baylee_train::features7::{encode_candidates7, encode_state7};
use baylee_train::features11::{encode_candidates11, encode_state11};
use baylee_train_ops::admission::ProbabilityContract;
use baylee_view::PlayerView;

fn commands(pending: &Pending) -> Result<[PlayerAction; 3]> {
    let Pending::Priority {
        player: SEAT,
        legal,
    } = pending
    else {
        bail!("expected opening priority");
    };
    let &[(source, ability_index)] = legal.abilities.as_slice() else {
        bail!("expected a single indexed ability");
    };
    ensure!(
        legal.can_pass && legal.mana_abilities == [source],
        "expected the same source for both tap commands"
    );
    Ok([
        PlayerAction::PassPriority,
        PlayerAction::ActivateManaAbility { source },
        PlayerAction::ActivateAbility {
            source,
            ability_index,
        },
    ])
}

fn indices(
    menu: &EncodedCandidates4,
    view: &PlayerView,
    pending: &Pending,
    commands: &[PlayerAction; 3],
) -> Result<[usize; 3]> {
    ensure!(
        menu.pending_kind == PendingKind4::Priority
            && menu.candidates.len() == 3
            && (menu.min_choices, menu.max_choices) == (1, 1)
            && menu.pairs.is_empty()
            && menu.pair_objects.is_empty()
            && menu
                .candidates
                .iter()
                .all(|c| c.group_object_ids.is_empty())
            && supports_single_probability4(ProbabilityContract::CombatMana, menu, view, pending),
        "expected three ungrouped, certified commands"
    );
    let mut alias = [0; 3];
    for (slot, action) in alias.iter_mut().zip(commands) {
        let target = encode_executed_action4(menu, pending, action).context("missing command")?;
        ensure!(
            decode_action4(menu, view, pending, &target).as_ref() == Some(action),
            "tap menu command did not round trip"
        );
        *slot = usize::from(target.single_idx);
    }
    let [pass, direct, indexed] = alias;
    ensure!(
        pass != direct
            && pass != indexed
            && direct != indexed
            && exact_tap(menu, direct, &commands[1])
            && exact_tap(menu, indexed, &commands[2])
            && menu.candidates[direct].entity_idx == menu.candidates[indexed].entity_idx,
        "tap menu did not identify one exact ability"
    );
    Ok(alias)
}

fn submitted_tail<'a>(
    comparison: &Contrast<'a>,
    labels: (usize, usize),
    commands: &[PlayerAction; 3],
    alias: [usize; 3],
) -> Result<&'a [PlayerAction]> {
    let [pass, direct, indexed] = alias;
    let (tap, line, other) = match labels {
        (a, b) if a == pass => (b, comparison.rejected_line, comparison.preferred_line),
        (a, b) if b == pass => (a, comparison.preferred_line, comparison.rejected_line),
        _ => bail!("expected pass versus tap"),
    };
    let (first, tail) = line.split_first().context("missing tap line")?;
    ensure!(
        comparison.prefix.is_empty()
            && !tail.is_empty()
            && other.first() == Some(&commands[0])
            && ((tap == direct && first == &commands[1])
                || (tap == indexed && first == &commands[2])),
        "expected a witnessed opening tap and its continuation"
    );
    Ok(tail)
}

pub(super) fn certify(
    puzzle: &Puzzle,
    comparison: &Contrast<'_>,
    menu: &EncodedCandidates4,
    view: &PlayerView,
    pending: &Pending,
    labels: (usize, usize),
) -> Result<[usize; 3]> {
    let Puzzle::Position { preset, .. } = puzzle else {
        bail!("expected a pinned position");
    };
    let actions = commands(pending)?;
    let alias = indices(menu, view, pending, &actions)?;
    // Cross-check the raw encoders before trusting the policy menu. In
    // particular, ungrouped Encoder 7 also includes unpaid spell offers.
    let state11 = encode_state11(view, Some(pending), None, &TEAMS);
    let raw11 = encode_candidates11(&state11, view, pending);
    let state7 = encode_state7(view, Some(pending), None, &TEAMS);
    let raw7 = encode_candidates7(&state7, view, pending)?;
    ensure!(
        indices(&raw11, view, pending, &actions)? == alias
            && indices(&raw7, view, pending, &actions)? == alias,
        "raw and policy tap menus disagree"
    );
    let tail = submitted_tail(comparison, labels, &actions, alias)?;
    crate::tap_equivalence::prove(preset, &actions[1], &actions[2], tail)?;
    Ok(alias)
}

#[cfg(test)]
mod tests;
