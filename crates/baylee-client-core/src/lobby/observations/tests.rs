use super::{Card, Game, Lobby, Session, Style, observe};
use baylee_core::generated::index::{COUNTERSPELL, FOREST, ISLAND};
use baylee_core::ids::{ObjectId, PlayerId, PrintRef};
use baylee_view::{CardIdentity, LogEntry, LogEvent, LogFrom, LogObject, LogZone};

const ME: PlayerId = PlayerId::new(0);
const THEM: PlayerId = PlayerId::new(1);

fn played(player: PlayerId, owner: PlayerId, turn: u32, repeat: u32) -> LogEntry {
    LogEntry {
        turn,
        repeat,
        at: 0,
        phase: None,
        step: None,
        event: LogEvent::Cast {
            player,
            spell: LogObject::Known {
                id: ObjectId::new(1, 0),
                card: Some(CardIdentity {
                    index: COUNTERSPELL,
                    print: PrintRef::new(0),
                    face: 0,
                }),
                token: None,
                name: "Counterspell".into(),
            },
            from: Some(LogFrom {
                owner,
                zone: LogZone::Hand,
            }),
        },
    }
}

#[test]
fn own_cards_require_an_owned_play_and_final_hand_counts_copies() {
    let log = [
        played(ME, ME, 3, 2),
        played(ME, ME, 9, 1),
        played(ME, THEM, 7, 4),
        played(THEM, ME, 8, 1),
        played(THEM, THEM, 10, 24),
    ];
    let (cards, strategy) = observe(&log, ME, Some(THEM), [FOREST, FOREST].into_iter()).unwrap();
    assert_eq!(
        cards[&COUNTERSPELL],
        Card {
            plays: 3,
            turns: 15,
            left: 0
        }
    );
    assert_eq!(
        cards[&FOREST],
        Card {
            plays: 0,
            turns: 0,
            left: 2
        }
    );
    assert_eq!(cards.len(), 2);
    assert_eq!(
        strategy,
        Some(Style::Unclear),
        "one repeated card is no archetype"
    );
    let (cards, strategy) = observe(&log[2..], ME, None, std::iter::empty()).unwrap();
    assert_eq!(strategy, None, "no matchup attribution in multiplayer");
    assert!(cards.is_empty());
}

fn game(id: &str, deck: &str, won: Option<bool>) -> Game {
    Game {
        game: id.into(),
        deck: deck.into(),
        cards: [(
            ISLAND,
            Card {
                plays: 1,
                turns: 2,
                left: 0,
            },
        )]
        .into(),
        duel: Some((Style::Aggro, won)),
    }
}

#[test]
fn aggregate_is_scoped_deduplicated_and_cleared_on_logout() {
    let mut lobby = Lobby::default();
    let mut session = Session::default();
    session.keep(game("1", "a", Some(false)));
    session.keep(game("1", "a", Some(true)));
    session.keep(game("2", "a", None));
    session.keep(game("3", "b", Some(false)));
    lobby.observations = session;
    let summary = lobby.observed_plays("a");
    assert_eq!(summary.games, 2);
    assert_eq!(summary.matchups[0].outcomes, [1, 0, 1]);
    assert_eq!(summary.cards[&ISLAND].plays, 2);
    assert_eq!(lobby.observed_plays("b").games, 1);
    lobby.forget_the_session();
    assert_eq!(lobby.observed_plays("a").games, 0);
}
