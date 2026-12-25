//! Share a snapshot, never a URL, a file or a credential. Only the player
//! who opens the chooser can send anything, and only to the reviewed target.

use super::{ChatUi, SocialHost};
use crate::lobby::{LobbyState, replays};
use baylee_client_core::deckbuilder::{DeckBuilder, Zone};
use baylee_client_core::i18n::Lang;
use baylee_client_core::lobby::Screen;
use baylee_client_core::replay::library::{Entry, EntrySource};
use baylee_client_core::social::{Attachment, Body, ChatPhrase, ConvId, Intent, Social};
use baylee_core::ids::CardIndex;
use baylee_protocol::social::Conv;
use std::fmt::Write as _;

/// A selection made on this device. The send button must still validate it.
#[derive(Debug)]
pub(super) struct Selection {
    destination: ConvId,
    sender: String,
    origin: u64,
    choices: Vec<Body>,
    index: usize,
}

impl Selection {
    pub(super) fn open(machine: &Social, lobby: &LobbyState) -> Option<Self> {
        if machine.me().guest {
            return None;
        }
        let destination = machine.target_conv(machine.composer().target())?;
        let mut choices: Vec<_> = deck(lobby.lobby.builder()).into_iter().collect();
        if let Some(tag) = destination.partner(&machine.me().tag) {
            let partner = machine.person(tag);
            choices.extend(
                lobby
                    .replays
                    .library
                    .entries()
                    .iter()
                    .filter(|entry| {
                        eligible(lobby, entry)
                            && entry.players.iter().any(|other| {
                                !other.you
                                    && !other.former
                                    && !other.model
                                    && other.name == partner.handle
                            })
                    })
                    .filter_map(replay)
                    .take(100),
            );
        }
        Some(Self {
            destination,
            sender: machine.me().tag.clone(),
            origin: super::window::key_of(&(
                &machine.me().handle,
                &machine.me().gateway,
                &lobby.gateway,
            )),
            choices,
            index: 0,
        })
    }

    pub(super) fn destination(&self) -> &ConvId {
        &self.destination
    }

    pub(super) fn current(&self) -> Option<&Body> {
        self.choices.get(self.index)
    }

    pub(super) fn position(&self) -> (usize, usize) {
        (self.index + 1, self.choices.len())
    }

    pub(super) fn step(&mut self, forward: bool) {
        let count = self.choices.len().max(1);
        self.index = (self.index + if forward { 1 } else { count - 1 }) % count;
    }

    pub(super) fn confirm(self, host: &mut SocialHost, lobby: &LobbyState, ui: &mut ChatUi) {
        let Some(body) = self.current().cloned() else {
            return;
        };
        // Re-check the account, target, card list and the local replay lookup
        // in case the machine changed while this popup was on screen.
        if host
            .machine()
            .and_then(|m| Self::open(m, lobby))
            .is_some_and(|now| {
                now.sender == self.sender
                    && now.origin == self.origin
                    && now.destination == self.destination
                    && now.choices.contains(&body)
            })
        {
            host.act(Intent::Share(self.destination, body));
            ui.follow = true;
        } else {
            ui.hint = Some((ChatPhrase::SendStale, 4.));
        }
    }
}

fn deck(builder: &DeckBuilder) -> Option<Body> {
    if builder.entries(Zone::Main).is_empty() || !builder.missing().is_empty() {
        return None;
    }
    let rows = |zone| {
        builder
            .entries(zone)
            .iter()
            .map(|row| Some((builder.card(row.slot)?.index, row.count)))
            .collect::<Option<Vec<_>>>()
    };
    let commanders = builder
        .commanders()
        .iter()
        .map(|slot| Some(builder.card(*slot)?.index))
        .collect::<Option<Vec<_>>>()?;
    let main = rows(Zone::Main)?;
    let side = rows(Zone::Side)?;
    let size = |zone: &[(u32, u16)]| zone.iter().map(|(_, n)| u32::from(*n)).sum::<u32>();
    let name: String = builder
        .name()
        .chars()
        .filter(|c| !c.is_control())
        .take(60)
        .collect();
    // A commander is said beside the rest, as everywhere a deck is counted;
    // the attachment carries the deck as it is stored.
    let led = builder.led();
    let count = if led.leaders > 0 {
        led.with_side(Lang::En, size(&side))
    } else {
        format!("{} + {}", size(&main), size(&side))
    };
    let text = format!("Deck · {name}  ({count})");
    let attachment = Attachment::Deck {
        main,
        side,
        commanders,
    };
    // Export is all-or-nothing. Refuse unknown registry entries rather
    // than silently dropping a card the receiving device cannot recover.
    decklist(&attachment)?;
    Some(Body {
        text,
        attachment: Some(attachment),
        ..Body::default()
    })
}

/// Baylee import syntax. Resolve names from this client, never from chat
/// text, to keep incoming data out of headings and metadata directives.
pub(super) fn decklist(attachment: &Attachment) -> Option<String> {
    let Attachment::Deck {
        main,
        side,
        commanders,
    } = attachment
    else {
        return None;
    };
    let mut remaining = commanders.clone();
    let mut text = String::new();
    for (rows, prefix) in [(main, ""), (side, "SB: ")] {
        for &(id, mut n) in rows {
            let name = baylee_cards::by_index(CardIndex::new(id))?.name();
            if prefix.is_empty()
                && let Some(i) = remaining.iter().position(|c| *c == id)
            {
                remaining.remove(i);
                writeln!(text, "CMD: 1 {name}").ok()?;
                n = n.checked_sub(1)?;
            }
            if n > 0 {
                writeln!(text, "{prefix}{n} {name}").ok()?;
            }
        }
    }
    (remaining.is_empty() && !text.is_empty()).then_some(text)
}

fn eligible(lobby: &LobbyState, entry: &Entry) -> bool {
    replays::SHOWN
        && lobby.can_use_server_replays()
        && entry.ended.is_some()
        && !entry.archived
        && entry.players.iter().any(|p| p.you && p.seat == entry.seat)
        && matches!(&entry.source, EntrySource::Hosted {gateway,game}
            if gateway == &lobby.gateway && baylee_protocol::social::valid_uuid(game))
}

fn replay(entry: &Entry) -> Option<Body> {
    let EntrySource::Hosted { game, .. } = &entry.source else {
        return None;
    };
    let date = time::OffsetDateTime::from_unix_timestamp(i64::try_from(entry.started / 1000).ok()?)
        .ok()?;
    Some(Body {
        text: format!("Replay · {} · {}", date.date(), game),
        attachment: Some(Attachment::Replay { game: game.clone() }),
        ..Body::default()
    })
}

/// Only resolve against the active account's authenticated library. Never
/// dispatch a raw game ID from an incoming message to the network.
pub(super) fn playable(lobby: &LobbyState, conv: &ConvId, game: &str) -> Option<usize> {
    if !matches!(conv, Conv::Dm { .. })
        || !matches!(lobby.lobby.screen(), Screen::Table)
        || lobby.lobby.awaiting().is_some()
    {
        return None;
    }
    lobby.replays.library.entries().iter().position(|entry| {
        eligible(lobby, entry)
            && matches!(&entry.source,EntrySource::Hosted { game:id,.. } if id==game)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commanders_are_not_duplicated_and_sideboard_survives() {
        let card = baylee_cards::all().next().expect("registry");
        let id = card.index.get();
        let name = card.name();
        let share = Attachment::Deck {
            main: vec![(id, 2)],
            side: vec![(id, 1)],
            commanders: vec![id],
        };
        assert_eq!(
            decklist(&share).unwrap(),
            format!("CMD: 1 {name}\n1 {name}\nSB: 1 {name}\n")
        );
    }

    /// The line says the commander beside the rest; the deck it carries is
    /// the stored one, the commander among its rows.
    #[test]
    fn the_line_counts_a_commander_beside_the_rest() {
        let pool = baylee_cards::all()
            .take(2)
            .map(|def| baylee_client_core::PoolCard {
                index: def.index.get(),
                name: def.name().to_owned(),
                english_name: def.name().to_owned(),
                commander: true,
                basic_land: true,
                ..Default::default()
            })
            .collect();
        let mut builder = DeckBuilder::new();
        builder.set_pool(pool, true);
        builder.set_name("Roots");
        for _ in 0..99 {
            assert!(builder.add(1, Zone::Main));
        }
        assert!(builder.add(1, Zone::Side));
        assert_eq!(deck(&builder).unwrap().text, "Deck · Roots  (99 + 1)");
        assert!(builder.remove(1, Zone::Side));
        assert!(builder.set_commander(0));
        let body = deck(&builder).unwrap();
        assert_eq!(body.text, "Deck · Roots  (99 + 1 commander)");
        let Some(Attachment::Deck { main, .. }) = body.attachment else {
            panic!("a deck is attached");
        };
        assert_eq!(main.iter().map(|(_, n)| *n).sum::<u16>(), 100);
    }
}
