//! Check the engine's first offer before trusting either candidate encoder.

use crate::features4::{
    EncodedCandidates4, PendingKind4, SeatKnowledge4, decode_action4, encode_executed_action4,
    pack_object_id, supports_behavior_probability4,
};
use crate::features7::{encode_candidates7, encode_state7};
use crate::features11::{encode_candidates11, encode_state11};
use anyhow::{Context as _, Result, bail, ensure};
use baylee_core::ids::ObjectId;
use baylee_engine::choice::{LegalActions, Pending, PlayerAction};
use baylee_view::PlayerView;

const TEAMS: [Option<u8>; 2] = [None, None];

fn raw_alternative(legal: &LegalActions) -> Result<(PlayerAction, ObjectId)> {
    // Keep this exhaustive so adding an engine offer requires deciding whether
    // it is a separate command. A payable spell can be announced immediately.
    // The unpaid ability, foretell and suspend fields are only planning hints.
    let LegalActions {
        can_pass,
        lands,
        castable,
        payable,
        mana_abilities,
        abilities,
        granted_actions,
        suspendable,
        foretellable,
        cast_ways: _,
        spell_increases: _,
        spell_reductions: _,
        buyback_less: _,
        activation_increases: _,
        unpaid_abilities: _,
        unpaid_foretell: _,
        unpaid_suspend: _,
        restricted_taps: _,
        restricted_floating: _,
        spell_spending: _,
    } = legal;
    ensure!(*can_pass, "opening does not offer a pass");
    let mut actions = lands
        .iter()
        .map(|&card| (PlayerAction::PlayLand { card }, card))
        .chain(
            castable
                .iter()
                .chain(payable)
                .map(|&card| (PlayerAction::CastSpell { card }, card)),
        )
        .chain(
            mana_abilities
                .iter()
                .map(|&source| (PlayerAction::ActivateManaAbility { source }, source)),
        )
        .chain(abilities.iter().map(|&(source, ability_index)| {
            (
                PlayerAction::ActivateAbility {
                    source,
                    ability_index,
                },
                source,
            )
        }))
        .chain(granted_actions.iter().map(|grant| {
            (
                PlayerAction::TakeGrantedAction { id: grant.id },
                grant.source.object,
            )
        }))
        .chain(
            suspendable
                .iter()
                .map(|&card| (PlayerAction::Suspend { card }, card)),
        )
        .chain(
            foretellable
                .iter()
                .map(|&card| (PlayerAction::Foretell { card }, card)),
        );
    let action = actions.next().context("only passing is offered")?;
    ensure!(actions.next().is_none(), "multiple actions beside passing");
    Ok(action)
}

// An action may round-trip even when the encoder truncated its source.
fn check_source(entities: &[u64], index: i16, source: ObjectId) -> Result<()> {
    let id = pack_object_id(source);
    ensure!(
        id != u64::MAX && entities.get(usize::try_from(index)?) == Some(&id),
        "opening source missing or changed in encoded state"
    );
    Ok(())
}

fn check(
    menu: &EncodedCandidates4,
    entities: &[u64],
    view: &PlayerView,
    pending: &Pending,
    (other, source): &(PlayerAction, ObjectId),
) -> Result<()> {
    ensure!(
        menu.pending_kind == PendingKind4::Priority
            && menu.candidates.len() == 2
            && (menu.min_choices, menu.max_choices) == (1, 1)
            && menu.pairs.is_empty()
            && menu.pair_objects.is_empty()
            && supports_behavior_probability4(menu, view, pending),
        "expected a supported two-command opening"
    );
    check_source(entities, menu.candidates[1].entity_idx, *source)?;
    for (index, action) in [&PlayerAction::PassPriority, other].into_iter().enumerate() {
        let candidate = &menu.candidates[index];
        let target = encode_executed_action4(menu, pending, action).context("missing command")?;
        ensure!(
            candidate.group_object_ids.is_empty()
                && candidate.action.as_ref() == Some(action)
                && usize::from(target.single_idx) == index
                && decode_action4(menu, view, pending, &target).as_ref() == Some(action),
            "opening command {index} is grouped or does not round trip"
        );
    }
    Ok(())
}

pub(super) fn alternative(
    view: &PlayerView,
    pending: &Pending,
    knowledge: &SeatKnowledge4,
) -> Result<PlayerAction> {
    let Pending::Priority { player, legal } = pending else {
        bail!("missing opening priority");
    };
    ensure!(
        *player == view.seat && view.casting.is_none() && view.owed.is_none(),
        "expected ordinary solver priority"
    );
    let other = raw_alternative(legal)?;
    let raw = encode_state7(view, Some(pending), Some(knowledge), &TEAMS);
    check(
        &encode_candidates7(&raw, view, pending)?,
        &raw.entity_object_ids,
        view,
        pending,
        &other,
    )
    .context("ungrouped Encoder 7 opening")?;
    let policy = encode_state11(view, Some(pending), Some(knowledge), &TEAMS);
    check(
        &encode_candidates11(&policy, view, pending),
        &policy.entity_object_ids,
        view,
        pending,
        &other,
    )
    .context("Encoder 11 opening")?;
    Ok(other.0)
}

#[cfg(test)]
mod tests {
    use super::{
        LegalActions, PlayerAction, Result, check_source, pack_object_id, raw_alternative,
    };
    use baylee_core::ids::ObjectId;

    #[test]
    fn counts_announcements_but_not_planning_hints() -> Result<()> {
        let source = ObjectId::new(1, 0);
        let card = ObjectId::new(2, 0);
        let mut legal = LegalActions {
            can_pass: true,
            mana_abilities: vec![source],
            unpaid_foretell: vec![card],
            ..LegalActions::default()
        };
        assert_eq!(
            raw_alternative(&legal)?,
            (PlayerAction::ActivateManaAbility { source }, source)
        );
        legal.payable.push(card);
        assert!(raw_alternative(&legal).is_err());
        legal.payable.clear();
        legal.abilities.push((source, 0));
        assert!(raw_alternative(&legal).is_err());
        Ok(())
    }

    #[test]
    fn command_must_resolve_to_its_own_visible_source() {
        let id = ObjectId::new(1, 0);
        let entities = [pack_object_id(id)];
        assert!(check_source(&entities, 0, id).is_ok());
        assert!(check_source(&entities, -1, id).is_err());
        assert!(check_source(&entities, 1, id).is_err());
        assert!(check_source(&entities, 0, ObjectId::new(2, 0)).is_err());
    }

    #[test]
    fn requires_pass_and_exactly_one_physical_command() {
        let card = ObjectId::new(3, 0);
        let mut legal = LegalActions {
            can_pass: true,
            ..LegalActions::default()
        };
        assert!(raw_alternative(&legal).is_err());
        legal.lands.extend([card, ObjectId::new(4, 0)]);
        assert!(raw_alternative(&legal).is_err());
        legal.lands.truncate(1);
        legal.can_pass = false;
        assert!(raw_alternative(&legal).is_err());
    }
}
