//! Keep listener setup and credential-store access off the renderer. The room
//! owns the result and closing it cancels an unclaimed pairing.
use super::{Offline, SeatKind};
use baylee_client_mcp::seat::{Edit, Table};
use baylee_core::mcp::{Chair as PublicChair, Controller, Mode, Table as Rules};
use std::sync::{Arc, Mutex, mpsc};

#[derive(Clone)]
pub(super) struct Opening {
    pub(super) seat: u8,
    result: Arc<Mutex<mpsc::Receiver<Invitation>>>,
}

struct Invitation {
    seat: u8,
    issued: Option<(Table, String)>,
}

impl Drop for Invitation {
    fn drop(&mut self) {
        if let Some((table, id)) = self.issued.take() {
            table.revoke_pairing(self.seat, &id);
        }
    }
}

/// The formats the host named, by key.
fn admitted_keys(room: &super::Room) -> Vec<String> {
    let formats = room.rules.formats.iter();
    formats.map(|one| one.format.clone()).collect()
}

impl Offline {
    /// The API driver takes the same deck document as a companion. Never
    /// include private deck notes or cosmetics in that document.
    pub(in crate::lobby) fn api_deck(
        &self,
        id: &str,
    ) -> Option<baylee_client_core::deckbuilder::transfer::VersionRows> {
        use crate::lobby::central::decks::{play_commanders, play_rows};
        let deck = self.deck(id)?;
        Some(baylee_client_core::deckbuilder::transfer::VersionRows {
            name: deck.name.clone(),
            cards: play_rows(&deck.cards).ok()?,
            sideboard: play_rows(&deck.sideboard).ok()?,
            commanders: play_commanders(&deck.commanders).ok()?,
        })
    }

    /// Apply broker edits at the same room that handles Start, then publish its public rules.
    pub(in crate::lobby) fn poll_mcp_setup(&mut self, changed: bool) -> bool {
        let Some(table) = self.mcp().cloned() else {
            return false;
        };
        let mut edited = false;
        if let Some(room) = self.room.as_mut() {
            for (at, chair) in room
                .chairs
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != room.keyboard)
            {
                let seat = u8::try_from(at).expect("a room seat fits in a byte");
                let Some(request) = table.take_setup(seat) else {
                    continue;
                };
                let result =
                    if room.playing || chair.kind != SeatKind::Human || !table.owns_setup(&request)
                    {
                        Err("The seat is no longer waiting for setup.".into())
                    } else if (room.setup.modes.same_deck || chair.deck_locked)
                        && matches!(&request.edit, Edit::Deck(_))
                    {
                        // The host may have assigned a deck since the broker queued this edit.
                        Err("The host assigned this deck. Keep the assigned deck.".into())
                    } else {
                        if let Edit::Deck(deck) = &request.edit {
                            room.mcp_decks.insert(
                                at,
                                super::StoredDeck {
                                    name: deck.name.clone(),
                                    cards: deck.cards.clone(),
                                    sideboard: deck.sideboard.clone(),
                                    commanders: deck.commanders.clone(),
                                    ..super::StoredDeck::default()
                                },
                            );
                        }
                        edited = true;
                        Ok(())
                    };
                table.finish_setup(request, result);
            }
        }
        if (changed || edited)
            && let Some(room) = self.room.as_ref()
        {
            self.publish_mcp_setup(room, &table);
        }
        edited
    }

    fn publish_mcp_setup(&self, room: &super::Room, table: &Table) {
        let seats = room
            .chairs
            .iter()
            .enumerate()
            .map(|(at, chair)| PublicChair {
                seat: u8::try_from(at + 1).expect("a room seat fits in a byte"),
                team: chair.team,
                starting_life: room
                    .setup
                    .seats
                    .get(at)
                    .and_then(|setup| setup.life)
                    .unwrap_or(room.setup.starting_life),
                controller: match (at, chair.kind) {
                    (i, _) if i == room.keyboard => Controller::Player,
                    (_, SeatKind::Ai) => Controller::House,
                    _ => Controller::Mcp,
                },
            })
            .collect::<Vec<_>>();
        let rules = Rules {
            online: false,
            waiting: !room.playing,
            preset: room.setup.clone(),
            format_policy: room.setup.format,
            mode: Mode::from_seats(&seats),
            deck_format: room
                .chairs
                .get(room.keyboard)
                .and_then(|chair| self.chair_deck(room, room.keyboard, chair))
                .map(super::StoredDeck::format),
            engine_format: room.format,
            decision_secs: None,
            reconnect_secs: None,
            ban_list: None,
            admitted_formats: admitted_keys(room),
            deck_rules_strict: room.rules.strict,
            seats,
        };
        for (at, chair) in room
            .chairs
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != room.keyboard)
        {
            if chair.kind == SeatKind::Human {
                let shared = self
                    .chair_deck(room, at, chair)
                    .filter(|_| room.setup.modes.same_deck)
                    .map(|deck| {
                        baylee_core::deckrow::SharedDeck::from_rows(
                            &deck.cards,
                            &deck.sideboard,
                            &deck.commanders,
                        )
                    });
                table.publish_setup_with_lock(
                    at as u8,
                    rules.clone(),
                    Some(self.deck_line(room, at, chair)).filter(|line| !line.is_empty()),
                    false,
                    room.setup.modes.same_deck || chair.deck_locked,
                    shared,
                );
            }
        }
    }

    pub(in crate::lobby) fn mcp(&self) -> Option<&Table> {
        self.room.as_ref()?.mcp.as_ref()
    }

    pub(in crate::lobby) fn mcp_seats(&self) -> impl Iterator<Item = u8> + '_ {
        self.room
            .iter()
            .flat_map(|r| &r.chairs)
            .enumerate()
            .filter(|(at, c)| {
                self.room.as_ref().is_some_and(|r| *at != r.keyboard) && c.kind == SeatKind::Human
            })
            .filter_map(|(at, _)| u8::try_from(at).ok())
    }

    pub(in crate::lobby) fn mcp_opening(&self) -> Option<u8> {
        Some(self.room.as_ref()?.pairing.as_ref()?.seat)
    }

    pub(in crate::lobby) fn pair_mcp(&mut self, seat: u8) -> Result<(), ()> {
        self.pair_agent(seat, None)
    }

    pub(in crate::lobby) fn pair_agent(
        &mut self,
        seat: u8,
        agent: Option<baylee_client_mcp::seat::ApiAgent>,
    ) -> Result<(), ()> {
        let room = self
            .room
            .as_mut()
            .filter(|r| r.pairing.is_none() && seat != 0 && usize::from(seat) != r.keyboard)
            .ok_or(())?;
        let chair = room.chairs.get_mut(usize::from(seat)).ok_or(())?;
        if room.playing && chair.kind != SeatKind::Human
            || room.mcp.as_ref().is_some_and(|t| t.pairing(seat).is_some())
        {
            return Err(());
        }
        let (sender, receiver) = mpsc::sync_channel(1);
        let existing = room.mcp.clone();
        let directory = crate::settings::store::path("mcp-reports").ok_or(())?;
        std::thread::Builder::new()
            .name("baylee-mcp-pair".into())
            .spawn(move || {
                let result = existing
                    .map_or_else(|| Table::open(Some(directory)), Ok)
                    .and_then(|table| {
                        let pair = table.pair_with_agent(seat, true, agent)?;
                        Ok((table, pair.id))
                    });
                let _ = sender.send(Invitation {
                    seat,
                    issued: result.ok(),
                });
            })
            .map_err(|_| ())?;
        room.pairing = Some(Opening {
            seat,
            result: Arc::new(Mutex::new(receiver)),
        });
        room.places.vacate(usize::from(seat));
        chair.kind = SeatKind::Human;
        chair.ready = false;
        Ok(())
    }

    /// None while idle or working. On success the next draw can show the
    /// invitation, on failure the host can select the chair again.
    pub(in crate::lobby) fn poll_mcp_pairing(&mut self) -> Option<bool> {
        let room = self.room.as_mut()?;
        let job = room.pairing.as_ref()?;
        let result = match job.result.lock().ok()?.try_recv() {
            Ok(mut invitation) => invitation.issued.take(),
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => None,
        };
        let seat = usize::from(job.seat);
        room.pairing = None;
        if let Some((table, _public_id)) = result {
            room.mcp = Some(table);
            Some(true)
        } else {
            if !room.playing {
                room.chairs[seat].kind = SeatKind::Ai;
                room.chairs[seat].ready = true;
            }
            Some(false)
        }
    }
}
