//! The hidden cards of a game an administrator follows unseen
//! (`docs/protocol/watching.md` §"What the administrator sees").
//!
//! They come on the followed table's own socket in an envelope of their own,
//! and only a host made by [`NetworkHost::followed`](super::NetworkHost::followed)
//! reads it: the reader every other table shares passes it over
//! (`baylee_local_link::host_message`).

use baylee_client_core::administrator::{Told, Withheld};
use baylee_protocol::v1;
use baylee_view::{AdministratorLost, AdministratorReader};
use std::sync::Arc;

/// What a followed table's host keeps of that stream.
pub(super) struct Follows {
    /// Whether the gateway said this game's engine shows an administrator
    /// everything. The socket is asked for it only then.
    everything: bool,
    reader: AdministratorReader,
    /// How many printings were handed on, which only ever grow.
    prints: usize,
    told: Option<Told>,
}

impl Follows {
    pub(super) fn new(withheld: Option<Withheld>) -> Self {
        Self {
            everything: withheld.is_none(),
            reader: AdministratorReader::default(),
            prints: 0,
            told: withheld.map(Told::Unavailable),
        }
    }

    pub(super) const fn everything(&self) -> bool {
        self.everything
    }

    /// A socket of the game begins the stream anew. What was shown stands
    /// until it does, as the table itself does.
    pub(super) fn dialled(&mut self) {
        self.reader.forget();
        self.prints = 0;
    }

    /// The socket is over for good, or its right is.
    pub(super) fn over(&mut self) {
        self.dialled();
        self.told = Some(Told::Over);
    }

    /// Reads one frame. `false`: one before it is missing, and only a new
    /// socket begins the stream again.
    pub(super) fn read(&mut self, table: &v1::AdministratorTable) -> bool {
        if !self.everything {
            return true;
        }
        match self.reader.read(table.layout, &table.frame) {
            Ok(Some(view)) => {
                let view = Arc::new(view.clone());
                let known = self.reader.prints();
                // Printings not taken yet stay with the newer cards.
                let waiting = matches!(
                    self.told,
                    Some(Told::Cards {
                        prints: Some(_),
                        ..
                    })
                );
                let prints = (waiting || known.len() != self.prints).then(|| known.clone());
                self.prints = known.len();
                self.told = Some(Told::Cards { view, prints });
                true
            }
            Ok(None) => true,
            Err(AdministratorLost::Gap) => {
                bevy::log::warn!("a frame of the hidden cards is missing");
                false
            }
            // What this client cannot read now it cannot read from a new
            // socket either.
            Err(why) => {
                bevy::log::warn!("the hidden cards cannot be read: {why}");
                self.dialled();
                self.everything = false;
                self.told = Some(Told::Unavailable(Withheld::OtherVersion));
                true
            }
        }
    }

    pub(super) const fn take(&mut self) -> Option<Told> {
        self.told.take()
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use baylee_core::color::ColorSet;
    use baylee_core::ids::{CardIndex, ObjectId, PrintRef};
    use baylee_core::types::TypeSet;
    use baylee_view::{
        ADMINISTRATOR_VERSION, AdministratorSender, AdministratorView, CardIdentity, Finish,
        HiddenCard, HiddenSeat, PrintEntry,
    };

    const NAME: &str = "Hidden Name";

    fn hands(cards: u32) -> AdministratorView {
        AdministratorView {
            seats: vec![HiddenSeat {
                role: None,
                player: PlayerId::new(0),
                hand: (0..cards)
                    .map(|n| HiddenCard {
                        id: ObjectId::new(n, 0),
                        card: Some(CardIdentity {
                            index: CardIndex::new(1),
                            print: PrintRef::new(n as u16),
                            face: 0,
                        }),
                        token: None,
                        name: NAME.into(),
                        mana_value: 1,
                        colors: ColorSet::default(),
                        types: TypeSet::INSTANT,
                        commander: false,
                    })
                    .collect(),
                library: Vec::new(),
                sideboard: Vec::new(),
            }],
            ..AdministratorView::default()
        }
    }

    fn frame(sender: &mut AdministratorSender, cards: u32, layout: u32) -> Envelope {
        let frame = sender
            .next(hands(cards), Vec::new(), |print| {
                Some(PrintEntry {
                    scryfall_id: format!("p{}", print.get()),
                    lang: "EN".into(),
                    finish: Finish::Normal,
                })
            })
            .expect("something new");
        Envelope {
            msg: Some(v1::envelope::Msg::AdministratorTable(
                v1::AdministratorTable { layout, frame },
            )),
        }
    }

    fn follower(withheld: Option<Withheld>) -> NetworkHost {
        let ticket = SeatTicket {
            gateway: "http://127.0.0.1:9".into(),
            game_id: "g1".into(),
            seat: PlayerId::new(0),
            seat_token: String::new(),
            watch: false,
        };
        let never: Tickets = Arc::new(|| PendingTicket::promised().0);
        NetworkHost::followed(ticket, never, withheld)
    }

    fn hears(host: &mut NetworkHost, envelope: Envelope) {
        let mut out = Vec::new();
        assert!(host.receive(envelope, &mut out));
        assert!(out.is_empty(), "the table is told nothing of it: {out:?}");
    }

    fn held(told: Option<Told>) -> (usize, usize) {
        let Some(Told::Cards { view, prints }) = told else {
            panic!("no cards: {told:?}");
        };
        let named = view.cards().filter(|card| &*card.name == NAME).count();
        (named, prints.map_or(0, |prints| prints.len()))
    }

    /// Several frames of one poll are told once, with every printing among
    /// them, and what was taken is not told again.
    #[test]
    fn a_followed_table_hears_the_hidden_cards() {
        let (mut host, mut sender) = (follower(None), AdministratorSender::default());
        assert!(host.take_hidden_cards().is_none());
        hears(&mut host, frame(&mut sender, 2, ADMINISTRATOR_VERSION));
        hears(&mut host, frame(&mut sender, 3, ADMINISTRATOR_VERSION));
        assert_eq!(held(host.take_hidden_cards()), (3, 3));
        assert!(host.take_hidden_cards().is_none());
        hears(&mut host, frame(&mut sender, 1, ADMINISTRATOR_VERSION));
        assert_eq!(held(host.take_hidden_cards()), (1, 0));
    }

    /// A seat's host and a spectator's pass the frame over: nothing reaches
    /// the table, and nothing is kept.
    #[test]
    fn no_other_table_reads_them() {
        for watch in [false, true] {
            let ticket = SeatTicket {
                gateway: "http://127.0.0.1:9".into(),
                game_id: "g1".into(),
                seat: PlayerId::new(0),
                seat_token: String::new(),
                watch,
            };
            let mut host = NetworkHost::new(ticket, None);
            let mut sender = AdministratorSender::default();
            hears(&mut host, frame(&mut sender, 2, ADMINISTRATOR_VERSION));
            assert!(host.take_hidden_cards().is_none());
            assert!(!host.connection.dialling);
        }
    }

    /// A missing frame is made good by a new socket, which begins the stream
    /// again; what comes of the old one meanwhile is passed over.
    #[test]
    fn a_missing_frame_dials_again() {
        let (mut host, mut sender) = (follower(None), AdministratorSender::default());
        hears(&mut host, frame(&mut sender, 1, ADMINISTRATOR_VERSION));
        assert_eq!(held(host.take_hidden_cards()).0, 1);
        let _lost = frame(&mut sender, 2, ADMINISTRATOR_VERSION);
        host.connection.dialling = false;
        hears(&mut host, frame(&mut sender, 3, ADMINISTRATOR_VERSION));
        assert!(host.connection.dialling, "it dials for the whole again");
        hears(&mut host, frame(&mut sender, 4, ADMINISTRATOR_VERSION));
        assert!(host.take_hidden_cards().is_none());
        hears(
            &mut host,
            frame(
                &mut AdministratorSender::default(),
                5,
                ADMINISTRATOR_VERSION,
            ),
        );
        assert_eq!(held(host.take_hidden_cards()), (5, 5));
    }

    /// A game that sends none, and one that sends what this client cannot
    /// read, are watched as a spectator does, and the client is told so once.
    #[test]
    fn an_older_or_newer_game_says_so_and_is_followed_all_the_same() {
        let why = |host: &mut NetworkHost| match host.take_hidden_cards() {
            Some(Told::Unavailable(why)) => Some(why),
            Some(other) => panic!("{other:?}"),
            None => None,
        };
        for withheld in [Withheld::SwitchedOff, Withheld::OtherVersion] {
            let mut kept = follower(Some(withheld));
            assert_eq!(why(&mut kept), Some(withheld));
            assert_eq!(why(&mut kept), None, "once");
        }
        let mut newer = follower(None);
        let mut sender = AdministratorSender::default();
        hears(&mut newer, frame(&mut sender, 1, ADMINISTRATOR_VERSION + 1));
        assert_eq!(why(&mut newer), Some(Withheld::OtherVersion));
        hears(&mut newer, frame(&mut sender, 2, ADMINISTRATOR_VERSION + 1));
        assert_eq!(why(&mut newer), None);
    }

    /// Only the socket of a game that shows everything is asked for it, and
    /// never a spectator's.
    #[test]
    fn the_socket_is_asked_for_everything_only_where_it_is_offered() {
        assert!(
            follower(None)
                .dial_url("t1")
                .contains("&everything=true&game_types=Star,Traitor,HiddenTeams,Emperor,Archenemy")
        );
        for url in [
            follower(Some(Withheld::SwitchedOff)).dial_url("t1"),
            follower(Some(Withheld::OtherVersion)).dial_url("t1"),
            follower(None).ticket.socket_url("t1"),
        ] {
            assert!(!url.contains("everything"), "{url}");
        }
    }

    /// The right that ended takes the cards off the table.
    #[test]
    fn a_right_that_ended_takes_the_cards_along() {
        let ended: [fn(&mut NetworkHost); 2] = [
            |host| host.perform(Step::Unauthorized),
            |host| host.close(baylee_client_core::Phrase::LinkGaveUp),
        ];
        for end in ended {
            let (mut host, mut sender) = (follower(None), AdministratorSender::default());
            hears(&mut host, frame(&mut sender, 1, ADMINISTRATOR_VERSION));
            end(&mut host);
            assert!(matches!(host.take_hidden_cards(), Some(Told::Over)));
        }
    }
}
