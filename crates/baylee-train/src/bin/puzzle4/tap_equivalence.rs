//! Verify two encodings of one opening tap. All comparisons stay inside
//! the verifier. Neither the engine hashes nor the other seat's view are
//! policy inputs. The caller verifies the complete outcome separately.

use anyhow::{Context as _, Result, bail, ensure};
use baylee_cards_dsl::{AbilityDef, Effect, mana_ability};
use baylee_core::{
    ids::{DamageSourceRef, ObjectId, PlayerId},
    mana::{ManaColor, ManaPool},
    preset::GamePreset,
    types::TypeSet,
};
use baylee_engine::{
    casting::intrinsic_mana,
    choice::{Pending, PlayerAction, granted_slot},
    effects::granted_activated,
    event::{Cause, GameEvent, JournalEntry},
};
use baylee_gamehost::{RegistryLookup, Session};

const SEAT: PlayerId = PlayerId::new(0);
const OPPONENT: PlayerId = PlayerId::new(1);
const STEP_LIMIT: usize = 4096;

fn launch(preset: &GamePreset) -> Result<Session> {
    let mut game = Session::new(preset).context("invalid tap preset")?;
    ensure!(
        game.is_challenge() && !game.needs_pump(),
        "unexpected opening"
    );
    game.discard_frames();
    Ok(game)
}

fn basic(game: &Session, source: ObjectId, slot: u32) -> Result<ManaColor> {
    const TAP: AbilityDef = mana_ability!(&[Effect::intrinsic_mana()]);
    let state = game.state();
    let object = state.object(source).context("missing tap source")?;
    let view = game.observe_view_with_context(SEAT);
    let land = view
        .battlefield
        .iter()
        .find(|o| o.id == source)
        .context("missing land")?;
    let card = land.card.context("missing land identity")?;
    ensure!(
        land.controller == SEAT
            && land.owner == SEAT
            && land.types == TypeSet::LAND
            && baylee_cards::formats::is_basic_land(card.index)
            && land.rules == Some(card.into())
            && land.ability_sources.is_empty()
            && land.granted_mana.is_none()
            && object.own_abilities.is_none()
            && granted_slot(slot).is_none()
            && granted_activated(state, source).next().is_none()
            && object
                .abilities(&RegistryLookup)
                .get(usize::try_from(slot)?)
                == Some(&TAP),
        "expected the unmodified intrinsic tap of a basic land"
    );
    intrinsic_mana(state, source).context("ambiguous basic mana")
}

fn opening(game: &Session, source: ObjectId, slot: u32) -> Result<()> {
    let Pending::Priority {
        player: SEAT,
        legal,
    } = game.pending()
    else {
        bail!("missing opening priority");
    };
    ensure!(
        legal.can_pass
            && legal.abilities == [(source, slot)]
            && legal.mana_abilities == [source]
            && legal.granted_actions.is_empty()
            && legal.lands.is_empty()
            && legal.castable.is_empty()
            && legal.payable.is_empty()
            && legal.suspendable.is_empty()
            && legal.foretellable.is_empty()
            && legal
                .unpaid_abilities
                .iter()
                .all(|&(source, ability_index, _)| {
                    game.pending()
                        .answer_fault(&PlayerAction::ActivateAbility {
                            source,
                            ability_index,
                        })
                        .is_some()
                }),
        "expected only pass and the two tap commands"
    );
    let state = game.state();
    ensure!(
        state.turn.number == 1
            && state.turn.active == SEAT
            && state.players[0].mana_pool == ManaPool::new()
            && state.per_turn.tapped_for_ability.is_empty()
            && !state.per_turn.activated_abilities_this_turn.tracked,
        "unexpected opening history or resources"
    );
    Ok(())
}

fn priority(game: &Session, source: ObjectId, tapped: bool) -> Result<()> {
    let (pending, view) = game
        .view_for_with_payment_context(SEAT)
        .context("no tap priority")?;
    ensure!(
        !game.needs_pump()
            && matches!(pending, Pending::Priority { player: SEAT, .. })
            && view.active == SEAT
            && view.stack.is_empty()
            && view.casting.is_none()
            && view.announced_cast.is_none()
            && view.owed.is_none()
            && view
                .battlefield
                .iter()
                .any(|o| o.id == source && o.status.is_tapped() == tapped)
            && view
                .seat(SEAT)
                .is_some_and(|s| s.mana_pool.total() == u64::from(tapped)),
        "unexpected priority or payment context"
    );
    Ok(())
}

fn deposit(entries: &[JournalEntry], id: DamageSourceRef, expected: ManaColor) -> bool {
    let [tap, activation, mana] = entries else {
        return false;
    };
    matches!(tap.event, GameEvent::ObjectTapped { object, cause: Cause::Cost } if object == id.object)
        && tap
            .tap_observation
            .is_some_and(|o| o.controller == SEAT && o.version == id.version)
        && matches!(activation.event, GameEvent::AbilityActivated {
            source, ability: None, player: SEAT, tap_cost: true, mana_ability: true, loyalty: false
        } if source == id)
        && matches!(mana.event, GameEvent::ManaProduced {
            source: Some(source), player: SEAT, color, amount: 1
        } if source == id.object && color == expected)
}

fn observations(a: &Session, b: &Session) -> Result<()> {
    ensure!(
        a.seq() == b.seq()
            && a.needs_pump() == b.needs_pump()
            && a.state().turn == b.state().turn
            && a.state().journal.entries() == b.state().journal.entries()
            && serde_json::to_vec(a.pending())? == serde_json::to_vec(b.pending())?
            && [SEAT, OPPONENT].into_iter().all(|seat| {
                a.observe_view_with_announcement_context(seat)
                    == b.observe_view_with_announcement_context(seat)
            }),
        "tap observations differ"
    );
    Ok(())
}

// Engine::snapshot_hash_over XORs the state hash with the continuation
// fingerprint. Compare the latter separately so normalizing the one extra
// history entry cannot hide a change to the suspended rules machine.
fn converged(a: &Session, b: &Session, id: DamageSourceRef) -> Result<bool> {
    observations(a, b)?;
    let first = a.state().snapshot_hash();
    let second = b.state().snapshot_hash();
    ensure!(
        (a.snapshot_hash() ^ first) == (b.snapshot_hash() ^ second),
        "tap continuations differ"
    );
    let direct = &a.state().per_turn.tapped_for_ability;
    let indexed = &b.state().per_turn.tapped_for_ability;
    if direct == indexed {
        ensure!(
            first == second && a.snapshot_hash() == b.snapshot_hash(),
            "tap states differ"
        );
        return Ok(true);
    }

    // CostPart::TapSelf records (source, source) only on the indexed path.
    // TappedToPayForSourceThisTurn can read this, so retain it in the live
    // games. Later payments append after this entry. At the next turn the
    // real histories must agree without any adjustment.
    ensure!(
        a.state().turn.number == 1
            && indexed.first() == Some(&(id, id))
            && &indexed[1..] == direct.as_slice(),
        "unexpected tap history"
    );
    let mut copy = b.state().clone();
    copy.per_turn.tapped_for_ability.remove(0);
    ensure!(
        copy.snapshot_hash() == first,
        "another tap state difference"
    );
    Ok(false)
}

fn answer(game: &mut Session, action: &PlayerAction) -> Result<()> {
    ensure!(
        game.pending().asked() == Some(SEAT) && game.act_slice(SEAT, action.clone(), 0).is_ok(),
        "tap witness answer refused"
    );
    Ok(())
}

/// An empty tail checks the opening alone. A submitted continuation must
/// reach exact convergence before it runs out of answers or ends the game.
pub(super) fn prove(
    preset: &GamePreset,
    direct: &PlayerAction,
    indexed: &PlayerAction,
    tail: &[PlayerAction],
) -> Result<()> {
    let (
        PlayerAction::ActivateManaAbility { source },
        PlayerAction::ActivateAbility {
            source: other,
            ability_index,
        },
    ) = (direct, indexed)
    else {
        bail!("expected direct and indexed taps");
    };
    ensure!(
        source == other && preset.seats.len() == 2,
        "invalid tap pair"
    );
    let (source, slot) = (*source, *ability_index);
    let mut a = launch(preset)?;
    let mut b = launch(preset)?;
    let id = a
        .state()
        .source_identity(source)
        .context("missing tap identity")?;
    ensure!(converged(&a, &b, id)?, "different opening states");
    let color = basic(&a, source, slot)?;
    let turn = a.state().turn;
    let cursor = a.state().journal.len();
    let seq = a.seq();
    for (game, action) in [(&mut a, direct), (&mut b, indexed)] {
        opening(game, source, slot)?;
        priority(game, source, false)?;
        ensure!(basic(game, source, slot)? == color, "different tap colors");
        answer(game, action)?;
        let state = game.state();
        let pool = &state.players[0].mana_pool;
        ensure!(
            Some(game.seq()) == seq.checked_add(1)
                && state.turn == turn
                && state.source_identity(source) == Some(id)
                && basic(game, source, slot)? == color
                && pool.total() == 1
                && pool.available(color) == 1
                && pool.restricted().is_empty()
                && state
                    .journal
                    .entries()
                    .get(cursor..)
                    .is_some_and(|e| deposit(e, id, color)),
            "expected one isolated tap and deposit"
        );
        priority(game, source, true)?;
    }
    if converged(&a, &b, id)? || tail.is_empty() {
        return Ok(());
    }

    let mut answers = tail.iter();
    for _ in 0..STEP_LIMIT {
        ensure!(
            !matches!(a.pending(), Pending::GameOver(_)),
            "terminal before convergence"
        );
        let seq = a.seq();
        if a.needs_pump() {
            let _ = a.pump_at_most(1);
            let _ = b.pump_at_most(1);
        } else {
            let action = answers
                .next()
                .context("tap witness ended before convergence")?;
            answer(&mut a, action)?;
            answer(&mut b, action)?;
        }
        ensure!(
            Some(a.seq()) == seq.checked_add(1),
            "unexpected tap witness step"
        );
        if converged(&a, &b, id)? {
            return Ok(());
        }
    }
    bail!("tap convergence step limit")
}

#[cfg(test)]
mod tests {
    use super::{GamePreset, Pending, PlayerAction, launch, prove};
    use anyhow::{Context as _, Result, bail};
    use baylee_cards::decks::{DeckCard, LoadedDeck, by_name, preset_for};
    use baylee_core::preset::{
        AIProfile, HouseRules, LoopPolicy, RULES_REVISION, ScenarioSetup, ScenarioStartStep,
        SeatController,
    };

    fn fixture() -> Result<(GamePreset, PlayerAction, PlayerAction)> {
        let deck = LoadedDeck {
            name: "One land".into(),
            main: vec![DeckCard::plain(by_name("Forest").context("missing basic")?); 21],
            sideboard: Vec::new(),
            commanders: Vec::new(),
        };
        let mut preset = preset_for(1, &deck, &deck);
        for seat in &mut preset.seats {
            seat.starting_hand = Some(Vec::new());
        }
        let own = &mut preset.seats[0];
        own.starting_battlefield = own.deck.split_off(20);
        own.controller = SeatController::Human { user_id: 1 };
        preset.seats[1].controller = SeatController::Ai(AIProfile {
            temperature_milli: 0,
            foresight: 0,
            ..AIProfile::EXPERT
        });
        preset.house_rules = HouseRules {
            rules_revision: RULES_REVISION,
            starting_player: Some(0),
            challenge_policy_seed: Some(2),
            decision_timeout_secs: 0,
            reconnect_window_secs: 0,
            time_extension_votes: false,
            loop_policy: LoopPolicy::CompRulesDraw,
            scenario: Some(ScenarioSetup {
                ordered_libraries: true,
                skip_mulligans: true,
                start_step: Some(ScenarioStartStep::FirstMain),
                max_turns: Some(2),
                ..ScenarioSetup::default()
            }),
            ..HouseRules::default()
        };
        let game = launch(&preset)?;
        let Pending::Priority { legal, .. } = game.pending() else {
            bail!("expected opening priority");
        };
        let &[(source, ability_index)] = legal.abilities.as_slice() else {
            bail!("expected one indexed activation");
        };
        Ok((
            preset,
            PlayerAction::ActivateManaAbility { source },
            PlayerAction::ActivateAbility {
                source,
                ability_index,
            },
        ))
    }

    #[test]
    fn opening_is_preliminary_until_turn_history_clears() -> Result<()> {
        use PlayerAction::{DeclareAttackers, PassPriority};

        let (preset, direct, indexed) = fixture()?;
        prove(&preset, &direct, &indexed, &[])?;
        assert!(prove(&preset, &direct, &indexed, &[PlayerAction::PassPriority]).is_err());
        assert!(prove(&preset, &direct, &indexed, std::slice::from_ref(&direct)).is_err());
        prove(
            &preset,
            &direct,
            &indexed,
            &[
                PassPriority, // first main
                PassPriority, // beginning of combat
                DeclareAttackers { attackers: vec![] },
                PassPriority, // declare attackers
                PassPriority, // end of combat
                PassPriority, // second main
                PassPriority, // end step
            ],
        )
    }

    #[test]
    fn rejects_a_wrong_slot_action_or_source() -> Result<()> {
        let (preset, direct, indexed) = fixture()?;
        assert!(prove(&preset, &indexed, &direct, &[]).is_err());
        let mut wrong = indexed.clone();
        if let PlayerAction::ActivateAbility { ability_index, .. } = &mut wrong {
            *ability_index = u32::MAX;
        }
        assert!(prove(&preset, &direct, &wrong, &[]).is_err());
        let other = PlayerAction::ActivateManaAbility {
            source: super::ObjectId::new(0, 1),
        };
        assert!(prove(&preset, &other, &indexed, &[]).is_err());
        Ok(())
    }
}
