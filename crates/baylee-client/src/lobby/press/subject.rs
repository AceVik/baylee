//! A row number is for the handler, never enough to recognise a button
//! after a redraw. Remember the subject as it was when drawing the row.
use super::{
    BuildPress as B, FrontPress, HeaderPress, LobbyState, Press, RoomPress as R, SettingsPress,
    SharedPress,
};
use crate::lobby::{
    decks::{DecksPress as D, organizer},
    drafting,
    menus::ShellMenu,
    play::PlayPress as P,
    replays::ReplaysPress as Replay,
    room::{aidecks, presets},
};
use baylee_client_core::deckbuilder::{Zone, transfer::ReviewRow};
use baylee_core::deckrow::PrintChoice;
use bevy::prelude::*;

#[derive(Component, Clone, PartialEq)]
pub(in crate::lobby) enum Subject {
    Id(String),
    // The pool stays mounted when the deck switches tabs.
    Card(u32),
    Row(u32, Zone, PrintChoice),
    Review(Box<ReviewRow>),
    ListEntry(baylee_cardtext::ListEntry),
    Variant(String, String, String),
    Group(organizer::Group),
    Answer(Box<baylee_client_core::recall::Entry>),
    Pair(String, Option<String>),
}

impl Subject {
    fn building(state: &LobbyState, prefs: &crate::prefs::Prefs, press: B) -> Option<Self> {
        let builder = state.lobby.builder();
        let zone = builder.zone();
        Some(match press {
            B::Board(action) => {
                let c = action.card()?;
                let row = c.entry(builder)?;
                Self::Row(builder.card(c.slot)?.index, c.zone, row.print.clone())
            }
            B::SampleBottom(i) => {
                Self::Card(builder.card(*state.build.hand_sim.hand.get(i)?)?.index)
            }
            B::SetFormat(i) | B::ListFormat(i) => {
                Self::Id(builder.format_choices().get(i)?.clone())
            }
            B::PickerGo(i) => Self::Id(builder.picker()?.visible().get(i)?.scryfall_id.clone()),
            B::PickerLang(Some(i)) => Self::Id(builder.picker()?.langs().get(i)?.clone()),
            B::PickerSet(Some(i)) => Self::Id(builder.picker()?.sets().get(i)?.0.to_owned()),
            B::PickerConfirm => Self::Id(builder.picker()?.current()?.scryfall_id.clone()),
            B::AddFromPool(i, _)
            | B::Inspect(i)
            | B::PickPrint(i)
            | B::PoolMenu(i)
            | B::ToggleCardFavDeck(i)
            | B::ToggleCardFavGlobal(i)
            | B::SetCommander(i)
            | B::RemoveCommander(i)
            | B::AddPartner(i)
            | B::AskSellTowerCard(i)
            | B::ImportRead(i, _)
            | B::ImportPick(i, _)
            | B::PickCommanderPrint(i)
            | B::InspectCommander(i)
            | B::CheckCard(i)
            | B::ListPut(i, _) => Self::Card(builder.card(i)?.index),
            B::DeckMenu(i)
            | B::RemoveAll(i)
            | B::AddRow(i)
            | B::RemoveRow(i)
            | B::MoveRow(i)
            | B::InspectRow(i)
            | B::PickRowPrint(i) => {
                let row = builder.entries(zone).get(i)?;
                Self::Row(builder.card(row.slot)?.index, zone, row.print.clone())
            }
            B::ImportRowLess(i)
            | B::ImportRowMore(i)
            | B::ImportRowRemove(i)
            | B::ImportRowTo(i, _)
            | B::ImportRowLead(i)
            | B::ImportRowGuess(i)
            | B::ImportRowReplace(i) => {
                Self::Review(Box::new(builder.import_review()?.rows().get(i)?.clone()))
            }
            B::ListChoose(Some(i)) | B::ListOpen(i) | B::ListCopyOf(i) => {
                Self::Id(builder.lists().get(i)?.id.clone())
            }
            B::ListCycle(i) | B::ListRemove(i) => {
                Self::ListEntry(builder.list_editor()?.entries().get(i)?.clone())
            }
            B::LoadFormatVariant(i) | B::DeleteFormatVariant(i) => {
                let key = builder.editing().unwrap_or("new");
                let variant = prefs.all().variants_for_deck(key).get(i)?;
                Self::Variant(key.into(), variant.format.clone(), variant.label.clone())
            }
            _ => return None,
        })
    }

    fn settings(
        state: &LobbyState,
        prefs: &crate::prefs::Prefs,
        press: SettingsPress,
    ) -> Option<Self> {
        use baylee_client_core::llmseat::panel::{Act, Spot};
        let i = match press {
            SettingsPress::ForgetAnswer(i) => {
                return Some(Self::Answer(Box::new(
                    prefs.all().recall.entries().nth(i)?.clone(),
                )));
            }
            SettingsPress::OpenProfile(i)
            | SettingsPress::Seat(
                Act::Select(i)
                | Act::Duplicate(i)
                | Act::Remove(i)
                | Act::Default(i)
                | Act::Provider(i, _)
                | Act::PickEffort(i, _)
                | Act::Answer(i, _)
                | Act::SessionApi(i, _)
                | Act::Suggest(i, _)
                | Act::Focus(Spot::Profile(i, _)),
            ) => i,
            SettingsPress::Seat(Act::PickModel(i, at)) => {
                let panel = state.seat.panel()?;
                let model = panel.offered_models(i).get(at)?.id.clone();
                return Some(Self::Pair(panel.name(i)?.to_owned(), Some(model)));
            }
            _ => return None,
        };
        Some(Self::Id(state.seat.panel()?.name(i)?.to_owned()))
    }

    pub(in crate::lobby) fn of(
        state: &LobbyState,
        prefs: &crate::prefs::Prefs,
        press: Press,
    ) -> Option<Self> {
        let lobby = &state.lobby;
        let game = |i: usize| lobby.games().get(i).map(|g| g.id.clone());
        let deck = |i: usize| lobby.decks().get(i).map(|d| d.id.clone());
        let list = |i: usize| lobby.builder().lists().get(i).map(|l| l.id.clone());
        Some(match press {
            Press::Build(action) => return Self::building(state, prefs, action),
            Press::Front(FrontPress::SelectGateway(i) | FrontPress::OfGateway(_, i))
            | Press::Header(HeaderPress::ToGateway(i))
            | Press::Shared(SharedPress::OpenMenu(ShellMenu::Gateway(i))) => {
                Self::Id(state.displayed_gateways().get(i)?.clone())
            }
            Press::Settings(action) => return Self::settings(state, prefs, action),
            Press::Room(R::Preset(presets::Action::Find(i))) => {
                Self::Id(state.starts.found_name(i)?.to_owned())
            }
            Press::Room(R::RoomCardAdd(_, i, _)) => Self::Card(lobby.builder().card(i)?.index),
            Press::Room(
                R::RoomCardRemove(s, i)
                | R::RoomCardPrint(s, i)
                | R::RoomCardEdit(s, i)
                | R::RoomCounterAdd(s, i)
                | R::RoomCounterStep(s, i, _, _),
            ) => {
                let seat = lobby.room_draft()?.setup.seats.get(usize::from(s))?;
                let kind = if let Press::Room(R::RoomCounterStep(_, _, c, _)) = press {
                    Some(seat.counters.get(i)?.get(c)?.kind.clone())
                } else {
                    None
                };
                Self::Pair(seat.permanents.get(i)?.clone(), kind)
            }
            Press::Decks(D::Filing(organizer::Action::Group(i))) => {
                Self::Group(organizer::groups(state, prefs.all()).into_iter().nth(i)?.0)
            }
            Press::Decks(
                D::Edit(i)
                | D::Rename(i)
                | D::Duplicate(i)
                | D::History(i)
                | D::Favourite(i)
                | D::Delete(i)
                | D::Filing(organizer::Action::File(i)),
            )
            | Press::Room(R::AiDecks(aidecks::Press::Pick(aidecks::Shelf::Mine, i)))
            | Press::Draft(drafting::Action::Deck(i))
            | Press::Play(P::PickDeck(i)) => Self::Id(deck(i)?),
            Press::Decks(D::Preview(i) | D::Add(i) | D::AddAndUse(i))
            | Press::Room(R::AiDecks(aidecks::Press::Pick(aidecks::Shelf::Shared, i))) => {
                Self::Id(lobby.library().house.get(i)?.id.clone())
            }
            Press::Replays(
                Replay::Watch(i)
                | Replay::WatchFrom(i, _)
                | Replay::Archive(i)
                | Replay::Unarchive(i)
                | Replay::Share(i, _),
            ) => Self::Id(crate::lobby::profilebook::facts::kept_as(
                state.replays.library.entries().get(i)?,
            )),
            Press::Play(P::Rematch(i) | P::EditAndRematch(i)) => {
                Self::Id(lobby.recent().get(i)?.game_id.clone())
            }
            Press::Play(P::Join(i) | P::Watch(i) | P::PlayAgain(i))
            | Press::Room(
                R::Chair(i, _)
                | R::LeaveTable(i)
                | R::Ready(i, _)
                | R::StartRoom(i)
                | R::HandOver(i, _)
                | R::RemovePlayer(i, _)
                | R::SeatKind(i, ..)
                | R::SeatTeam(i, ..)
                | R::CopyInvite(i)
                | R::SeatAiOpen(i, ..)
                | R::OpenChair(i, _)
                | R::OpenAdapter(i, ..)
                | R::HostedOpen(i, _)
                | R::HostedCancel(i, _),
            ) => Self::Id(game(i)?),
            Press::Room(R::RoomDeck(i, _, d)) => Self::Pair(game(i)?, deck(d)),
            Press::Room(R::ChooseList(i, l)) => Self::Pair(game(i)?, l.and_then(list)),
            Press::Room(R::ReadList(i, l)) => {
                let rules = lobby.games().get(i)?.rules.all();
                Self::Pair(
                    game(i)?,
                    l.and_then(|n| rules.formats.get(n).map(|f| f.format.clone())),
                )
            }
            Press::Room(R::HostedOrder(i, _, n)) => {
                let offer = lobby.hosted_offer(crate::lobby::parts::local_offset());
                Self::Pair(game(i)?, Some(offer.get(n)?.id.clone()))
            }
            _ => return None,
        })
    }
}

pub(in crate::lobby) fn remember(
    mut commands: Commands,
    state: Res<LobbyState>,
    prefs: Res<crate::prefs::Prefs>,
    fresh: Query<(Entity, &Press), Changed<Press>>,
) {
    for (entity, &press) in &fresh {
        if let Some(subject) = Subject::of(&state, &prefs, press) {
            commands.entity(entity).try_insert(subject);
        } else {
            commands.entity(entity).try_remove::<Subject>();
        }
    }
}
