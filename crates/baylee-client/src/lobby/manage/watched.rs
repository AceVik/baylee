//! Who plays the ranked game an administrator follows. The gateway knows the two
//! players by a pseudonym; Baylee Central tells its own administrators their
//! names, ratings, ranks and decks (`Ask::Seated`), and which match it is, whose
//! looks they may see. Asked once for a followed game. A game Central does not
//! know is no ranked one, and an account that is no administrator of Central's
//! sees the pseudonyms.
//!
//! Where Central's operator lets it name nobody (`switched_off`), and where it
//! refuses the question, no other followed game is asked for in the next ten
//! minutes. Nor is anything else of such a match: whose looks they are is known
//! only by the match's id, which comes with the names. Every refusal counts
//! against the address the client asks from.

use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant};

use baylee_account::Error;
use baylee_account::admin::client;
use baylee_client_core::aiplayers::{AiBadge, AiKind};
use baylee_client_core::manage::central::{Answer, Id, Seated, SeatedPlayer, handle};
use bevy::prelude::*;

use crate::Duel;
use crate::lobby::LobbyState;
use crate::lobby::central::{Handle, Whose};
use crate::participant_names::Roster;

/// How long Central is left alone after it did not answer.
const AGAIN: Duration = Duration::from_secs(10);
/// How long after it said that it names nobody, or that it does not know the
/// question.
const LATER: Duration = Duration::from_mins(10);

type Reply = Result<serde_json::Value, Error>;

/// The followed game, as far as Central told who plays it.
#[derive(Resource, Default)]
pub(crate) struct Watched {
    /// The game, and who asks.
    of: Option<(Id, Handle)>,
    seated: Option<Seated>,
    pending: Option<Mutex<mpsc::Receiver<Reply>>>,
    next: Option<Instant>,
    /// Whose Central said no, and until when it is asked for no game at all.
    quiet: Option<(Whose, Instant)>,
}

impl Watched {
    /// The ranked game, once Central named it.
    pub(in crate::lobby) const fn ranked(&self) -> Option<&Seated> {
        self.seated.as_ref()
    }

    /// Another game is followed, or none, or somebody else follows it.
    fn follow(&mut self, of: Option<(Id, Handle)>, now: Instant) {
        let quiet = self.quiet.take().filter(|(whose, until)| {
            now < *until && of.as_ref().is_none_or(|(_, owner)| whose.is(owner))
        });
        *self = Self {
            next: of
                .is_some()
                .then(|| quiet.as_ref().map_or(now, |(_, until)| *until)),
            of,
            quiet,
            ..Self::default()
        };
    }

    /// Asks once it is time to; whether it did.
    fn asks_when_due(&mut self, now: Instant) -> bool {
        let due = self.next.is_some_and(|at| at <= now);
        if due && let Some((game, owner)) = self.of.clone() {
            self.asks(&owner, game);
            return true;
        }
        false
    }

    /// What Central said; whether it named the players.
    fn told(&mut self, reply: Reply, now: Instant) -> bool {
        let Some((game, owner)) = &self.of else {
            return false;
        };
        let answer = match reply {
            Ok(answer) => Answer::read(answer).ok(),
            Err(Error::Busy | Error::Unavailable) => {
                self.next = Some(now + AGAIN);
                return false;
            }
            // No administrator of Central's, or a Central from before the question.
            Err(_) => None,
        };
        if let Some(Answer::Seated {
            games,
            switched_off: false,
        }) = answer
        {
            self.seated = games.into_iter().find(|seated| seated.game == *game);
            return true;
        }
        self.quiet = Some((owner.whose(), now + LATER));
        self.next = Some(now + LATER);
        false
    }

    fn asks(&mut self, owner: &Handle, game: Id) {
        let (send, receive) = mpsc::sync_channel(1);
        let ask = client::Ask::Seated { games: vec![game] };
        let sent = owner.submit(async move |account| {
            let _ = send.send(account.administration(ask).await);
        });
        self.pending = sent.then(|| Mutex::new(receive));
        self.next = (!sent).then(|| Instant::now() + AGAIN);
    }

    /// The answer to it, once.
    fn heard(&mut self) -> Option<Reply> {
        let pending = self.pending.as_mut()?;
        let pending = pending
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let reply = match pending.try_recv() {
            Ok(reply) => reply,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => Err(Error::Unavailable),
        };
        self.pending = None;
        Some(reply)
    }
}

/// What the table writes at the two seats.
fn roster(game: &str, seated: &Seated) -> Option<Roster> {
    let [a, b] = &seated.players[..] else {
        return None;
    };
    let name = |player: &SeatedPlayer| handle(player.display_name.as_deref(), player.tag);
    let badge = |player: &SeatedPlayer| {
        player.ai.as_ref().map(|ai| AiBadge {
            kind: serde_json::from_value(ai.kind.as_str().into()).unwrap_or(AiKind::Other),
            label: ai.label.clone(),
        })
    };
    Some(Roster {
        game: game.to_owned(),
        handles: [name(a), name(b)],
        ai: [badge(a), badge(b)],
    })
}

/// Asks who plays the followed game, and names them at its table.
pub(super) fn learn(
    mut watched: ResMut<Watched>,
    lobby: Option<Res<LobbyState>>,
    mut duel: Option<ResMut<Duel>>,
) {
    let Some(duel) = duel.as_mut() else {
        return;
    };
    let of = lobby.as_deref().and_then(|lobby| {
        let followed = lobby.unseen.as_ref()?;
        let table = duel.statics.as_ref()?;
        let game = uuid::Uuid::parse_str(&followed.game).ok()?;
        (duel.administrator.is_some() && table.game_id == followed.game)
            .then(|| lobby.central_handle().filter(Handle::is_active))
            .flatten()
            .map(|owner| (game.into_bytes(), owner))
    });
    let same = match (&watched.of, &of) {
        (None, None) => true,
        (Some((game, owner)), Some((now, whose))) => game == now && owner.same_session(whose),
        _ => false,
    };
    if !same {
        if watched.seated.is_some() {
            duel.participant_labels(None);
        }
        watched.follow(of, Instant::now());
    }
    // Looked at every frame, and changed only when something comes.
    let state = watched.bypass_change_detection();
    let now = Instant::now();
    if state.asks_when_due(now) {
        return;
    }
    let Some(reply) = state.heard() else { return };
    if state.told(reply, now) {
        let roster = state.seated.as_ref().and_then(|seated| {
            let name = uuid::Uuid::from_bytes(seated.game).to_string();
            roster(&name, seated)
        });
        if roster.is_some() {
            duel.participant_labels(roster);
        }
        watched.set_changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::manage::made_up::central::SEATED;

    fn games() -> Vec<Seated> {
        match serde_json::from_str(SEATED) {
            Ok(Answer::Seated { games, .. }) => games,
            _ => panic!("who sits in a ranked game"),
        }
    }

    /// A Central that names nobody, or refuses to say, is asked for no followed
    /// game within the next ten minutes, and no match is known whose looks could be
    /// asked for. Another account asks for itself.
    #[test]
    fn a_central_that_names_nobody_is_left_alone_for_a_while() {
        let start = Instant::now();
        let at = |secs| start + Duration::from_secs(secs);
        let kept_back = serde_json::json!({
            "answer": "seated", "games": [], "switched_off": true,
        });
        assert!(matches!(
            Answer::read(kept_back.clone()),
            Ok(Answer::Seated {
                switched_off: true,
                ..
            })
        ));
        for no in [Ok(kept_back), Err(Error::Rejected), Err(Error::Conflict)] {
            let (owner, jobs) = Handle::queued_for_test();
            let (other, others) = Handle::queued_for_test();
            let mut watched = Watched::default();
            watched.follow(Some(([1; 16], owner.clone())), at(0));
            assert!(watched.asks_when_due(at(0)));
            assert!(!watched.told(no, at(1)));
            assert!(watched.ranked().is_none(), "no match, so no looks of one");
            assert!(!watched.asks_when_due(at(600)));
            for game in 2..9 {
                watched.follow(None, at(60));
                watched.follow(Some(([game; 16], owner.clone())), at(60));
                assert!(!watched.asks_when_due(at(600)), "game {game}");
            }
            assert_eq!(jobs.try_iter().count(), 1, "asked once for all of them");
            assert!(watched.asks_when_due(at(601)));
            assert_eq!(jobs.try_iter().count(), 1);

            watched.told(Err(Error::Rejected), at(602));
            watched.follow(Some(([1; 16], other)), at(603));
            assert!(watched.asks_when_due(at(603)));
            assert_eq!((jobs.try_iter().count(), others.try_iter().count()), (0, 1));
        }
        // One that names them is asked for the next game at once.
        let (owner, _jobs) = Handle::queued_for_test();
        let mut watched = Watched::default();
        let game = games()[0].game;
        watched.follow(Some((game, owner.clone())), at(0));
        assert!(watched.told(Ok(serde_json::from_str(SEATED).expect("json")), at(1)));
        assert!(watched.ranked().is_some());
        watched.follow(Some(([1; 16], owner)), at(2));
        assert!(watched.ranked().is_none() && watched.asks_when_due(at(2)));
    }

    /// The table of a followed ranked game: both ratings, both decks and the
    /// match's backdrop, and nothing of it at the table as a spectator sees it.
    #[test]
    fn a_followed_ranked_table_wears_its_ranks_until_it_is_seen_as_a_spectator() {
        use crate::feltmat::{ActiveTableTheme, TableTheme};
        use crate::lobby::outside::{ranked_table_standings, ranked_table_theme};
        use crate::lobby::ranked_profile::{Book, table::Records};
        use crate::rank_art::table::Standings;
        use baylee_client_core::administrator::{Administrator, Told, Withheld};
        use baylee_core::ids::PlayerId;

        let mut table = baylee_client_core::test_support::statics(0);
        let mut away = table.seats[0].clone();
        away.player = PlayerId::new(1);
        table.seats.push(away);
        let mut administrator = Administrator::default();
        administrator.hear(Told::Unavailable(Withheld::SwitchedOff), 0.0);
        let mut app = App::new();
        app.insert_resource(Watched {
            seated: games().into_iter().next(),
            ..Watched::default()
        })
        .init_resource::<Duel>()
        .init_resource::<LobbyState>()
        .init_resource::<Book>()
        .init_resource::<Standings>()
        .init_resource::<Records>()
        .init_resource::<ActiveTableTheme>()
        .add_systems(Update, (ranked_table_standings, ranked_table_theme));
        let mut duel = app.world_mut().resource_mut::<Duel>();
        duel.statics = Some(table);
        duel.watching = true;
        duel.administrator = Some(administrator);
        app.update();
        let worn = &app.world().resource::<Standings>().0;
        assert!(worn[0].player.is_some() && worn[0].deck.is_some());
        let records = app.world().resource::<Records>();
        assert_eq!(records.1[0], ("Burn".to_owned(), "standard".to_owned()));
        let theme = app.world().resource::<ActiveTableTheme>().0;
        assert!(matches!(theme, TableTheme::Ranked { .. }), "{theme:?}");

        let mut duel = app.world_mut().resource_mut::<Duel>();
        duel.administrator.as_mut().unwrap().switch();
        app.update();
        let worn = &app.world().resource::<Standings>().0;
        assert!(worn[0].player.is_none() && worn[0].deck.is_none());
        let records = app.world().resource::<Records>();
        assert!(records.1[0].0.is_empty());
        let theme = app.world().resource::<ActiveTableTheme>().0;
        assert_eq!(theme, TableTheme::Standard);
    }

    #[test]
    fn a_followed_ranked_game_is_told_as_its_players_see_it() {
        let games = games();
        let told = roster("g", &games[0]).expect("two players");
        assert_eq!(
            told.handles,
            [Some("Ada#1000".into()), Some("Merlin#1001".into())]
        );
        assert!(told.ai[0].is_none());
        assert_eq!(told.ai[1].as_ref().map(|ai| ai.kind), Some(AiKind::Model));
        let mut later = games[0].clone();
        later.players.pop();
        assert!(roster("g", &later).is_none());
    }
}
