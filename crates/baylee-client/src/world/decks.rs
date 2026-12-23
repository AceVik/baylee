//! Adventure supplies a collection and a destination for saves. Building,
//! filtering, previewing and editing are the normal lobby builder's job.
use super::{Destination, LobbyState, Visit};
use crate::buildui::{BuildUi, DeckTab, SaveState};
use crate::lobby::BuildPress;
use baylee_client_core::{
    Phrase,
    deckbuilder::{BuildField, DeckBuilder, PoolCard, Zone},
    lobby::Screen,
};
use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::{Character, Command as Intent, Notice, decks, decks::expedition as ex};
use bevy::prelude::*;
use std::time::Duration;
use uuid::Uuid;

pub(crate) struct Session {
    hero: Uuid,
    slot: u8,
    pending: Option<(Vec<u8>, Duration)>,
    closing: bool,
}

pub(super) fn active(state: &LobbyState) -> bool {
    state.adventure.deck.is_some()
        && matches!(state.lobby.screen(), Screen::Build)
        && state.lobby.scoped_builder()
        && state.lobby.builder().adventure()
}

fn builder(state: &LobbyState, me: &Character) -> Option<DeckBuilder> {
    let slot = usize::from(me.starter);
    let lang = state.lobby.lang();
    let title = [Phrase::WorldGreen, Phrase::WorldWhite, Phrase::WorldBlue]
        .get(slot)?
        .text(lang);
    let saved = me.decks.get(slot)?;
    let mut editor = if saved.len() == ex::CARDS.len() {
        let permit = ex::Permit::for_hero(me);
        let size = ex::size(saved)?;
        if !ex::valid(
            saved,
            me.starter,
            ex::Permit::strongest(permit.level),
            me.earned,
            me.victories,
            &me.cards,
        ) {
            return None;
        }
        let leader = ex::CARDS[usize::from(ex::commander(me.starter)?)];
        let leader = baylee_cards::decks::by_name(leader)?;
        let stock = ex::playable(me, me.starter, size);
        DeckBuilder::for_expedition(
            title,
            pool(&ex::CARDS, &stock, saved)?,
            usize::from(size),
            leader,
            permit.budget(size),
        )?
    } else {
        let stock = decks::playable(me);
        let initial = decks::starter(me.starter, me.earned)?;
        let counts = if saved.is_empty() {
            &initial[..]
        } else {
            saved
        };
        DeckBuilder::for_adventure(title, pool(&decks::CARDS, &stock, counts)?, decks::SIZE)?
    };
    editor.localize_types(lang);
    Some(editor)
}

fn pool(names: &[&str], stock: &[u8], counts: &[u8]) -> Option<Vec<(PoolCard, u16, u16)>> {
    if names.len() != stock.len() || names.len() != counts.len() {
        return None;
    }
    let mut pool = Vec::new();
    for ((&name, &owned), &used) in names.iter().zip(stock).zip(counts) {
        if owned == 0 && used == 0 {
            continue;
        }
        let definition = baylee_cards::by_index(baylee_cards::decks::by_name(name)?)?;
        let card = PoolCard::from_registry(&baylee_cards::pool::row_without_partners(definition));
        pool.push((card, u16::from(owned), u16::from(used)));
    }
    Some(pool)
}

fn requested(deck: &DeckBuilder, me: &Character, slot: u8) -> Option<Vec<u8>> {
    if !deck.adventure() || !deck.saveable() {
        return None;
    }
    let expedition = deck.expedition();
    let names: &[&str] = if expedition {
        &ex::CARDS
    } else {
        &decks::CARDS
    };
    let current = me.decks.get(usize::from(slot))?;
    if expedition != (current.len() == ex::CARDS.len()) {
        return None;
    }
    let (main, side, leaders) = deck.composition();
    if !side.is_empty() || leaders.len() != usize::from(expedition) {
        return None;
    }
    let mut counts = vec![0u8; names.len()];
    for id in main.into_iter().chain(leaders) {
        let name = baylee_cards::by_index(id)?.name();
        let count = &mut counts[names.iter().position(|&s| s == name)?];
        *count = count.checked_add(1)?;
    }
    if expedition {
        return (ex::size(&counts) == ex::size(current) && expedition_valid(&counts, me, slot))
            .then_some(counts);
    }
    if !decks::valid_with_cards(&counts, me.earned, me.victories, &me.cards) {
        return None;
    }
    // A restored legacy starter keeps its authored order and future quest upgrades.
    if decks::starter(slot, me.earned)
        .is_some_and(|starter| starter.as_slice() == counts.as_slice())
    {
        counts.clear();
    }
    Some(counts)
}

fn expedition_valid(counts: &[u8], me: &Character, slot: u8) -> bool {
    ex::valid(
        counts,
        slot,
        ex::Permit::for_hero(me),
        me.earned,
        me.victories,
        &me.cards,
    )
}

fn open(state: &mut LobbyState, me: &Character) -> bool {
    if !matches!(state.lobby.screen(), Screen::Table) || state.lobby.scoped_builder() {
        return false;
    }
    let Some(editor) = builder(state, me) else {
        return false;
    };
    state.adventure.deck = Some(Session {
        hero: me.id,
        slot: me.starter,
        pending: None,
        closing: false,
    });
    state.lobby.open_scoped_builder(editor);
    state.build = BuildUi::default();
    true
}

pub(super) fn abandon(state: &mut LobbyState) {
    if state.adventure.deck.take().is_some() {
        if state.lobby.scoped_builder() && state.lobby.builder().adventure() {
            state.lobby.close_scoped_builder();
        }
        state.build = BuildUi::default();
        state.confirm_leave = false;
    }
}

/// Keep navigation and storage within the character. Card edits, search,
/// keyboard navigation and the normal inspector fall through unchanged.
pub(crate) fn press(state: &mut LobbyState, action: BuildPress) -> bool {
    use BuildPress as P;
    if !active(state) {
        return false;
    }
    let saving = state.build.save == SaveState::Saving;
    match action {
        P::SaveDeck => {
            if !saving && state.lobby.builder().saveable() {
                state.build.save = SaveState::Saving;
            }
        }
        P::CloseBuilder | P::DiscardAndLeave => {
            if !saving {
                if action == P::CloseBuilder && state.lobby.builder().dirty() {
                    state.confirm_leave = true;
                } else if let Some(session) = state.adventure.deck.as_mut() {
                    session.closing = true;
                }
            }
        }
        P::KeepEditing => state.confirm_leave = false,
        P::FocusBuild(BuildField::Name)
        | P::SetTab(DeckTab::Side)
        | P::AddFromPool(_, true)
        | P::WindowAdd(Zone::Side)
        | P::WindowStep(Zone::Side, _)
        | P::MoveRow(_)
        | P::SetCommander(_)
        | P::ChooseCommander(_)
        | P::RemoveCommander(_)
        | P::AddPartner(_)
        | P::PickPrint(_)
        | P::PickRowPrint(_)
        | P::PickCommanderPrint(_)
        | P::AskSellTowerCard(_)
        | P::ConfirmSellTowerCard
        | P::CancelSellTowerCard
        | P::OpenImport
        | P::OpenExport
        | P::ImportTake
        | P::ImportGo
        | P::ImportPaste
        | P::ImportChoose
        | P::Rename
        | P::FinishRename
        | P::DeleteBuildDeck
        | P::ToggleHeaderMenu
        | P::SaveFormatVariant
        | P::LoadFormatVariant(_)
        | P::DeleteFormatVariant(_)
        | P::ToggleCardFavDeck(_)
        | P::SetFormat(_)
        | P::ListChoose(_)
        | P::ListNew
        | P::ListOpen(_)
        | P::ListCopyOf(_)
        | P::ListSave
        | P::ListDelete => {}
        _ => return false,
    }
    true
}

fn save(state: &mut LobbyState, client: &mut WorldClient, now: Duration) {
    let Some(session) = &mut state.adventure.deck else {
        return;
    };
    let Some(view) = &client.view else { return };
    let me = &view.me;
    let slot = session.slot;
    let current = &me.decks[usize::from(slot)];
    let deck = state.lobby.builder();
    if let Some((sent, deadline)) = &session.pending {
        // An older confirmation cannot clear edits made while saving.
        if current == sent && me.starter == slot {
            let unchanged = requested(deck, me, slot).is_some_and(|counts| counts == *sent);
            session.pending = None;
            if unchanged {
                state.lobby.builder_mut().saved(None);
                state.build.save = SaveState::Saved {
                    minutes: 0,
                    at: now.as_secs_f64(),
                };
                state.lobby.tell(Phrase::DeckSaved, &[]);
            } else {
                state.build.save = SaveState::default();
            }
            return;
        }
        if now < *deadline
            && !matches!(
                client.notice,
                Some(Notice::Busy | Notice::Unavailable | Notice::Interrupted)
            )
        {
            return;
        }
    } else if !view.paused
        && view.proposal.is_none()
        && let Some(counts) = requested(deck, me, slot)
    {
        session.pending = Some((counts.clone(), now + Duration::from_secs(10)));
        client.notice = None;
        client.send(Intent::SaveDeck { slot, counts });
        return;
    }
    session.pending = None;
    state.build.save = SaveState::Failed;
    state.lobby.tell_refusal(Phrase::BuildSaveFailed, &[]);
}

/// Run after this frame's input, before the existing world socket drains.
pub(super) fn synchronize(
    time: Res<Time<Real>>,
    mut state: ResMut<LobbyState>,
    mut client: ResMut<WorldClient>,
    visit: Res<Visit>,
    mut destination: ResMut<NextState<Destination>>,
) {
    if !client.deck_builder && state.adventure.deck.is_none() {
        return;
    }
    // A worker pause or party ready check must not discard an unsaved
    // edit. Keep the builder open but defer new visits and reject saves.
    let ready = client.phase == Phase::Exploring
        && !client.exit
        && visit.current(&state)
        && client.view.as_ref().is_some_and(|v| !v.battling);
    if let Some(session) = &state.adventure.deck {
        if ready
            && active(&state)
            && !session.closing
            && client
                .view
                .as_ref()
                .is_some_and(|v| v.me.id == session.hero && v.me.starter == session.slot)
        {
            if session.pending.is_some() || state.build.save == SaveState::Saving {
                save(&mut state, &mut client, time.elapsed());
            }
            return;
        }
        abandon(&mut state);
        destination.set(Destination::Adventure);
    } else if ready
        && let Some(view) = &client.view
        && !view.paused
        && view.proposal.is_none()
    {
        if open(&mut state, &view.me) {
            destination.set(Destination::AdventureDeck);
            return;
        }
        client.apply(baylee_world_protocol::Event::Notice(Notice::Unavailable));
    }
    client.deck_builder = false;
    client.revision = client.revision.wrapping_add(1);
}
