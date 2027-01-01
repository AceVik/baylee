//! Label only a voluntary basic-land tap whose entire deposit demonstrably
//! expires. The rejected line is a witness, never an input to the policy.
use super::SEAT;
use baylee_cards_dsl::{AbilityDef, Effect, mana_ability};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};
use baylee_core::mana::{ManaColor, ManaPool};
use baylee_core::types::TypeSet;
use baylee_engine::casting::intrinsic_mana;
use baylee_engine::choice::{LegalActions, Pending, PlayerAction};
use baylee_engine::event::{Cause, GameEvent, JournalEntry};
use baylee_gamehost::{RegistryLookup, Session};
use baylee_view::PlayerView;

// nothing_but_passing deliberately excludes direct taps and payment plans.
// In particular a spell payable *after* tapping must disqualify the label.
fn no_sink(legal: &LegalActions) -> bool {
    legal.can_pass
        && legal.nothing_but_passing()
        && legal.payable.is_empty()
        && legal.cast_ways.is_empty()
        && legal.unpaid_abilities.is_empty()
        && legal.unpaid_suspend.is_empty()
        && legal.unpaid_foretell.is_empty()
        && legal.activation_increases.is_empty()
}

fn basic(game: &Session, view: &PlayerView, id: ObjectId, tapped: bool) -> Option<ManaColor> {
    let land = view.battlefield.iter().find(|obj| obj.id == id)?;
    let card = land.card?;
    if land.controller != SEAT
        || land.status.is_tapped() != tapped
        || land.types != TypeSet::LAND
        || !baylee_cards::formats::is_basic_land(card.index)
        || land.rules != Some(card.into())
        || !land.ability_sources.is_empty()
        || land.granted_mana.is_some()
        || game.state().object(id)?.own_abilities.is_some()
    {
        return None;
    }
    intrinsic_mana(game.state(), id)
}

// An indexed activation can pay a different cost or have an additional effect.
// Check the offered index and the entire definition before consuming the witness.
// The activation event alone does not carry the ability index.
fn indexed_basic(game: &Session, source: ObjectId, index: u32) -> bool {
    const TAP: AbilityDef = mana_ability!(&[Effect::intrinsic_mana()]);
    let Pending::Priority {
        player: SEAT,
        legal,
    } = game.pending()
    else {
        return false;
    };
    let mut offers = legal.abilities.iter().filter(|(id, _)| *id == source);
    if offers.next() != Some(&(source, index))
        || offers.next().is_some()
        || baylee_engine::choice::granted_slot(index).is_some()
        || baylee_engine::effects::granted_activated(game.state(), source)
            .next()
            .is_some()
    {
        return false;
    }
    let (Some(object), Ok(slot)) = (game.state().object(source), usize::try_from(index)) else {
        return false;
    };
    object.abilities(&RegistryLookup).get(slot) == Some(&TAP)
}

fn priority(game: &Session, source: ObjectId, tapped: bool) -> Option<ManaColor> {
    let (Pending::Priority { player, mut legal }, view) =
        game.view_for_with_payment_context(SEAT)?
    else {
        return None;
    };
    // A basic may also list the same intrinsic tap under its ability index.
    // Exempt only that precise alias before checking for non-mana options.
    for (id, index) in legal.abilities.drain(..) {
        let abilities = game.state().object(id)?.abilities(&RegistryLookup);
        let entry = abilities.get(usize::try_from(index).ok()?)?;
        if !legal.mana_abilities.contains(&id) || !entry.is_intrinsic_mana_ability() {
            return None;
        }
    }
    if game.needs_pump()
        || player != SEAT
        || view.active != SEAT
        || view.casting.is_some()
        || view.announced_cast.is_some()
        || view.owed.is_some()
        || !view.stack.is_empty()
        || !no_sink(&legal)
        || legal.mana_abilities.contains(&source) == tapped
        || view.seat(SEAT)?.mana_pool.total() != u64::from(tapped)
    {
        return None;
    }
    // Other untapped basics are fine. Do not infer the result of a granted
    // ability, another activation, a colour choice, or a more complex board.
    for &other in &legal.mana_abilities {
        if other != source {
            basic(game, &view, other, false)?;
        }
    }
    basic(game, &view, source, tapped)
}

fn pure_deposit(events: &[JournalEntry], id: DamageSourceRef, expected: ManaColor) -> bool {
    let [tap, activation, deposit] = events else {
        return false;
    };
    matches!(tap.event, GameEvent::ObjectTapped { object, cause: Cause::Cost } if object == id.object)
        && tap
            .tap_observation
            .is_some_and(|o| o.controller == SEAT && o.version == id.version)
        && matches!(activation.event, GameEvent::AbilityActivated {
            ability: None, source, player: SEAT, tap_cost: true, mana_ability: true, loyalty: false,
        } if source == id)
        && matches!(deposit.event, GameEvent::ManaProduced {
            source: Some(source), player: SEAT, color, amount: 1,
        } if source == id.object && color == expected)
}

// Consume the recorded pass. No other solver action, opponent response,
// stack resolution, simultaneous production or turn change may intervene.
fn expires_on_pass(game: &mut Session) -> Option<()> {
    let before = game.state().turn;
    let cursor = game.state().journal.len();
    let seq = game.seq();
    game.act_slice(SEAT, PlayerAction::PassPriority, 0).ok()?;
    if Some(game.seq()) != seq.checked_add(1) {
        return None;
    }
    if game.needs_pump() {
        let Pending::Priority { player, legal } = game.pending() else {
            return None;
        };
        if *player != PlayerId::new(1) || !no_sink(legal) || !legal.mana_abilities.is_empty() {
            return None;
        }
        let _ = game.pump_at_most(1);
        if Some(game.seq()) != seq.checked_add(2) {
            return None;
        }
    }
    let state = game.state();
    let [boundary] = state.journal.entries().get(cursor..)? else {
        return None;
    };
    let after = state.turn;
    (before != after
        && before.number == after.number
        && before.active == SEAT
        && after.active == SEAT
        && matches!(boundary.event,
            GameEvent::StepChanged { active: SEAT, phase, step }
            if phase == after.phase && step == after.step)
        && state.players.first()?.mana_pool == ManaPool::new())
    .then_some(())
}

/// Caller verified the winning pass and the losing line at this exact
/// divergence. Consume the session after capture, up to the first boundary.
/// The caller must discard it even if the deposit proves ambiguous.
pub(super) fn expired(game: &mut Session, tail: &[PlayerAction]) -> Option<(u32, u32)> {
    let [tap, PlayerAction::PassPriority, ..] = tail else {
        return None;
    };
    let source = match tap {
        PlayerAction::ActivateManaAbility { source } => source,
        PlayerAction::ActivateAbility {
            source,
            ability_index,
        } if indexed_basic(game, *source, *ability_index) => source,
        _ => return None,
    };
    let turn = game.state().turn;
    let id = game.state().source_identity(*source)?;
    let color = priority(game, *source, false)?;
    if game.state().players.first()?.mana_pool != ManaPool::new() {
        return None;
    }
    let cursor = game.state().journal.len();
    let seq = game.seq();
    game.act_slice(SEAT, tap.clone(), 0).ok()?;
    let state = game.state();
    let pool = &state.players.first()?.mana_pool;
    if Some(game.seq()) != seq.checked_add(1)
        || state.turn != turn
        || state.source_identity(*source)? != id
        || priority(game, *source, true)? != color
        || !pure_deposit(state.journal.entries().get(cursor..)?, id, color)
        || pool.total() != 1
        || pool.available(color) != 1
        || !pool.restricted().is_empty()
    {
        return None;
    }
    expires_on_pass(game)?;
    Some((turn.number, 1))
}

#[cfg(test)]
mod indexed_tests;

#[cfg(test)]
mod tests {
    use super::{ObjectId, PlayerAction, SEAT, Session, expired};
    use anyhow::{Context as _, Result};

    // Synthetic prefix only. No play to a result, model, or puzzle corpus.
    fn fixture(hand: &[&str]) -> Result<Session> {
        position(&["Forest", "Plains", "Grizzly Bears"], hand)
    }

    fn position(board: &[&str], hand: &[&str]) -> Result<Session> {
        let file = tempfile::NamedTempFile::new()?;
        serde_json::to_writer(
            &file,
            &serde_json::json!({
                "name": "priority fixture", "life": [20, 20], "hand": hand,
                "board": [board, []],
                "library": ["Forest", "Island"], "max_turns": 1,
            }),
        )?;
        let (_, preset) = super::super::authored::read(file.path())?;
        let mut game = Session::new(&preset).context("invalid priority fixture")?;
        game.discard_frames();
        Ok(game)
    }

    fn tap(slot: u32) -> PlayerAction {
        PlayerAction::ActivateManaAbility {
            source: ObjectId::new(slot, 0),
        }
    }

    #[test]
    fn encoder11_offers_the_observed_tap_separately_from_passing() -> Result<()> {
        use baylee_train::features4::encode_executed_action4;
        use baylee_train::features11::{encode_candidates11, encode_state11};
        let game = fixture(&[])?;
        let (pending, view) = game.view_for_with_context(SEAT).context("priority")?;
        let state = encode_state11(&view, Some(&pending), None, &crate::TEAMS);
        let menu = encode_candidates11(&state, &view, &pending);
        let index = |action: &PlayerAction| {
            encode_executed_action4(&menu, &pending, action)
                .map(|t| usize::from(t.single_idx))
                .context("missing action")
        };
        let rejected = index(&tap(0))?;
        assert_ne!(rejected, index(&PlayerAction::PassPriority)?);
        assert!(crate::timing::exact_tap(&menu, rejected, &tap(0)));
        Ok(())
    }

    #[test]
    fn requires_isolated_deposit_and_witnessed_expiry() -> Result<()> {
        let pass = PlayerAction::PassPriority;
        assert_eq!(
            expired(&mut fixture(&[])?, &[tap(0), pass.clone()]),
            Some((1, 1))
        );
        let mut game = fixture(&[])?;
        assert_eq!(expired(&mut game, &[tap(0)]), None);
        assert_eq!(expired(&mut game, &[tap(0), tap(1), pass.clone()]), None);
        game.act_slice(SEAT, tap(0), 0)
            .map_err(anyhow::Error::msg)?;
        assert_eq!(expired(&mut game, &[tap(1), pass]), None);
        Ok(())
    }

    #[test]
    fn passing_despite_a_payable_spell_is_not_proof() -> Result<()> {
        let mut game = fixture(&["Grizzly Bears"])?;
        assert_eq!(
            expired(&mut game, &[tap(0), PlayerAction::PassPriority]),
            None
        );
        Ok(())
    }

    #[test]
    fn unavoidable_surplus_from_one_indivisible_payment_is_free() -> Result<()> {
        let setup = || position(&["Sol Ring"], &["Bonesplitter"]);
        let mut game = setup()?;
        let (super::Pending::Priority { legal, .. }, view) =
            game.view_for_with_context(SEAT).context("priority")?
        else {
            anyhow::bail!("expected initial priority");
        };
        let source = view.battlefield[0].id;
        let produce = if legal.mana_abilities.contains(&source) {
            PlayerAction::ActivateManaAbility { source }
        } else {
            let &(_, ability_index) = legal
                .abilities
                .iter()
                .find(|(id, _)| *id == source)
                .context("Sol Ring mana ability")?;
            PlayerAction::ActivateAbility {
                source,
                ability_index,
            }
        };
        let cast = PlayerAction::CastSpell {
            card: view.hand[0].id,
        };
        let line = [
            produce,
            cast,
            PlayerAction::PassPriority, // resolve the artifact
            PlayerAction::PassPriority, // leave the main phase
        ];
        game.act_slice(SEAT, line[0].clone(), 0)
            .map_err(anyhow::Error::msg)?;
        assert_eq!(game.state().players[0].mana_pool.total(), 2);
        game.act_slice(SEAT, line[1].clone(), 0)
            .map_err(anyhow::Error::msg)?;
        assert_eq!(game.state().players[0].mana_pool.total(), 1);
        let before = game.state().turn;
        for action in &line[2..] {
            game.act(SEAT, action.clone()).map_err(anyhow::Error::msg)?;
            if game.needs_pump() {
                let _ = game.pump();
            }
        }
        assert_ne!(before.phase, game.state().turn.phase);
        assert_eq!(game.state().players[0].mana_pool.total(), 0);
        assert_eq!(expired(&mut setup()?, &line), None);
        Ok(())
    }
}
