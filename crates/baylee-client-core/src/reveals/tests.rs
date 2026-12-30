//! Which reveals stand up for this seat, and when they go: a reveal another
//! seat makes on a live socket, never one a telling from line 0 repeats,
//! never this seat's own, never a card the line did not name `Known`, and
//! never a card this seat's own question is already showing it.

use super::*;
use crate::test_support::{ViewBuilder, printed};
use baylee_core::ids::{CardIndex, PrintRef};

fn oid(slot: u32) -> ObjectId {
    ObjectId::new(slot, 0)
}

fn me() -> PlayerId {
    PlayerId::new(0)
}

fn them() -> PlayerId {
    PlayerId::new(1)
}

/// A card the line names to this seat, Mystical Tutor's find.
fn known(slot: u32, print: u16) -> LogObject {
    LogObject::Known {
        id: oid(slot),
        card: Some(CardIdentity {
            index: CardIndex::new(u32::from(print)),
            print: PrintRef::new(print),
            face: 0,
        }),
        token: None,
        name: "Lightning Bolt".to_string(),
    }
}

fn entry(event: LogEvent) -> LogEntry {
    LogEntry {
        step: None,
        turn: 3,
        repeat: 1,
        at: 0,
        event,
        phase: None,
    }
}

fn revealed(player: PlayerId, cards: Vec<LogObject>) -> LogEntry {
    entry(LogEvent::Revealed {
        player,
        cards,
        reveal_context: baylee_view::LogReveal::default(),
    })
}

fn quiet() -> LogEntry {
    entry(LogEvent::Shuffled { player: them() })
}

fn view(seq: u64) -> PlayerView {
    let mut view = ViewBuilder::new(3).build();
    view.seq = seq;
    view
}

fn tail(from: u32, entries: Vec<LogEntry>) -> LogTail {
    LogTail { from, entries }
}

/// A seat that has been told the first two lines, as every live socket is
/// before anything can be revealed.
fn attached() -> (LogBook, Reveals) {
    let mut book = LogBook::new();
    let mut reveals = Reveals::new();
    reveals.take(&mut book, &tail(0, vec![quiet(), quiet()]), &view(1));
    assert!(reveals.current().is_none());
    (book, reveals)
}

#[test]
fn another_seats_reveal_on_a_live_socket_stands_up_with_the_card_the_line_named() {
    let (mut book, mut reveals) = attached();
    reveals.take(
        &mut book,
        &tail(2, vec![revealed(them(), vec![known(40, 7)])]),
        &view(2),
    );
    let shown = reveals.current().expect("the reveal stands up");
    assert_eq!(shown.player, them());
    assert_eq!(shown.cards.len(), 1);
    assert_eq!(shown.cards[0].id, oid(40));
    assert_eq!(
        shown.cards[0].card.map(|c| c.print),
        Some(PrintRef::new(7)),
        "the printing the line named, not one looked up again"
    );
}

#[test]
fn a_reveal_told_from_line_zero_is_history_on_attach_and_on_reconnect() {
    // A fresh client attaching mid-game: the whole log, from 0.
    let mut book = LogBook::new();
    let mut reveals = Reveals::new();
    reveals.take(
        &mut book,
        &tail(0, vec![quiet(), revealed(them(), vec![known(40, 7)])]),
        &view(9),
    );
    assert!(
        reveals.current().is_none(),
        "a reveal from before this socket attached is in the log, not in front of the player"
    );

    // A long telling comes in chunks that repeat the view's seq; the chunks
    // after the first start past 0 and are history all the same.
    reveals.take(
        &mut book,
        &tail(2, vec![revealed(them(), vec![known(41, 8)])]),
        &view(9),
    );
    assert!(
        reveals.current().is_none(),
        "the second chunk of a telling from 0 is the same telling"
    );

    // Live again: the next frame is news.
    reveals.take(
        &mut book,
        &tail(3, vec![revealed(them(), vec![known(42, 9)])]),
        &view(10),
    );
    assert_eq!(reveals.current().map(|r| r.cards[0].id), Some(oid(42)));
    assert!(reveals.dismiss());

    // A reconnect: the host tells the same log again from 0, with a line the
    // socket missed while it was down. Neither stands up.
    reveals.take(
        &mut book,
        &tail(
            0,
            vec![
                quiet(),
                revealed(them(), vec![known(40, 7)]),
                revealed(them(), vec![known(41, 8)]),
                revealed(them(), vec![known(42, 9)]),
                revealed(them(), vec![known(43, 10)]),
            ],
        ),
        &view(14),
    );
    assert!(
        reveals.current().is_none(),
        "a reconnect's telling stands nothing up again"
    );
}

#[test]
fn an_empty_tail_from_zero_marks_nothing_as_history() {
    let (mut book, mut reveals) = attached();
    // A question asked again: `{from: 0, entries: []}` beside the same view.
    reveals.take(&mut book, &tail(0, vec![]), &view(2));
    reveals.take(
        &mut book,
        &tail(2, vec![revealed(them(), vec![known(40, 7)])]),
        &view(2),
    );
    assert!(
        reveals.current().is_some(),
        "an empty tail tells nothing and must not make the next frame history"
    );
}

#[test]
fn my_own_reveal_is_not_held_up_to_me() {
    let (mut book, mut reveals) = attached();
    reveals.take(
        &mut book,
        &tail(2, vec![revealed(me(), vec![known(40, 7)])]),
        &view(2),
    );
    assert!(
        reveals.current().is_none(),
        "the seat chose the card and saw it; an echo would stand over its next question"
    );
}

#[test]
fn only_a_card_the_line_named_known_is_shown() {
    let (mut book, mut reveals) = attached();
    reveals.take(
        &mut book,
        &tail(
            2,
            vec![revealed(
                them(),
                vec![LogObject::Hidden, LogObject::FaceDown { id: oid(50) }],
            )],
        ),
        &view(2),
    );
    assert!(
        reveals.current().is_none(),
        "a line that names nothing this seat may see shows nothing, not an empty sheet"
    );

    reveals.take(
        &mut book,
        &tail(
            3,
            vec![revealed(
                them(),
                vec![
                    LogObject::Hidden,
                    known(40, 7),
                    LogObject::FaceDown { id: oid(50) },
                ],
            )],
        ),
        &view(3),
    );
    let shown = reveals.current().expect("the one known card stands up");
    assert_eq!(
        shown.cards.iter().map(|c| c.id).collect::<Vec<_>>(),
        vec![oid(40)],
        "the hidden and the face-down card are not among them"
    );
}

#[test]
fn a_card_my_own_question_shows_me_is_not_shown_twice() {
    let (mut book, mut reveals) = attached();
    // Another seat reveals its hand and this seat is choosing from it: the
    // sheet the question opened already draws the card.
    let mut asked = view(2);
    asked.looking_at = vec![printed(40, 1, "Lightning Bolt", 7)];
    reveals.take(
        &mut book,
        &tail(2, vec![revealed(them(), vec![known(40, 7), known(41, 8)])]),
        &asked,
    );
    assert_eq!(
        reveals
            .current()
            .map(|r| r.cards.iter().map(|c| c.id).collect::<Vec<_>>()),
        Some(vec![oid(41)])
    );
}

#[test]
fn one_frame_s_reveals_merge_per_seat_and_queue_across_seats() {
    let (mut book, mut reveals) = attached();
    reveals.take(
        &mut book,
        &tail(
            2,
            vec![
                revealed(them(), vec![known(40, 7)]),
                revealed(PlayerId::new(2), vec![known(60, 9)]),
                revealed(them(), vec![known(41, 8), known(40, 7)]),
            ],
        ),
        &view(2),
    );
    let first = reveals.current().expect("a reveal stands");
    assert_eq!(first.player, them());
    assert_eq!(
        first.cards.iter().map(|c| c.id).collect::<Vec<_>>(),
        vec![oid(40), oid(41)],
        "one seat's reveals in one frame are one picture, each card once"
    );
    assert_eq!(reveals.waiting(), 1);
    let number = first.number;
    assert!(reveals.dismiss());
    let second = reveals.current().expect("the other seat's waits behind");
    assert_eq!(second.player, PlayerId::new(2));
    assert!(second.number > number);
}

#[test]
fn a_reveal_stands_until_the_player_puts_it_away_and_only_then_the_next_one() {
    let (mut book, mut reveals) = attached();
    reveals.take(
        &mut book,
        &tail(2, vec![revealed(them(), vec![known(40, 7)])]),
        &view(2),
    );
    // Frames that tell nothing new, and this seat's own answers, never
    // take it away: there is no clock (owner, 10.10.2026).
    for seq in 3..40 {
        reveals.take(&mut book, &tail(seq, vec![quiet()]), &view(u64::from(seq)));
    }
    reveals.take(
        &mut book,
        &tail(
            40,
            vec![revealed(
                them(),
                vec![known(41, 8), known(42, 9), known(43, 10)],
            )],
        ),
        &view(40),
    );
    assert_eq!(reveals.current().map(|r| r.cards.len()), Some(1));
    assert_eq!(reveals.waiting(), 1);
    assert!(reveals.dismiss());
    assert_eq!(
        reveals.current().map(|r| r.cards.len()),
        Some(3),
        "the second stands up as the first is put away"
    );
    assert!(reveals.dismiss());
    assert!(reveals.current().is_none());
    assert!(!reveals.dismiss(), "nothing left to put away");
}

#[test]
fn a_long_queue_lets_the_oldest_waiting_go_and_never_the_one_standing() {
    let (mut book, mut reveals) = attached();
    for i in 0..(WAITING_CAP as u32 + 4) {
        reveals.take(
            &mut book,
            &tail(2 + i, vec![revealed(them(), vec![known(100 + i, 7)])]),
            &view(u64::from(i) + 2),
        );
    }
    assert_eq!(reveals.waiting(), WAITING_CAP);
    assert_eq!(
        reveals.current().map(|r| r.cards[0].id),
        Some(oid(100)),
        "the reveal standing is the first one, whatever queued behind it"
    );
    assert!(reveals.dismiss());
    assert_eq!(
        reveals.current().map(|r| r.cards[0].id),
        Some(oid(100 + 4)),
        "the three oldest waiting were let go, the newest kept"
    );
}

#[test]
fn every_card_fits_the_room_at_one_size_in_as_few_rows_as_cost_nothing() {
    let room = (900.0, 480.0);
    let gap = 10.0;
    for n in 1..=24 {
        let (width, across) = fit(n, room, gap, 240.0);
        let rows = n.div_ceil(across);
        #[allow(clippy::cast_precision_loss)]
        let (used_w, used_h) = (
            across as f32 * width + (across as f32 - 1.0) * gap,
            rows as f32 * width * 88.0 / 63.0 + (rows as f32 - 1.0) * gap,
        );
        assert!(width > 0.0, "{n} cards draw at some size");
        assert!(width <= 240.0, "never wider than asked");
        assert!(used_w <= room.0 + 0.01, "{n} cards stay inside the width");
        assert!(used_h <= room.1 + 0.01, "{n} cards stay inside the height");
    }
    assert_eq!(
        fit(1, room, gap, 240.0),
        (240.0, 1),
        "one card at the widest it may be"
    );
    assert_eq!(
        fit(3, room, gap, 240.0).1,
        3,
        "three cards that fit side by side stand in one row"
    );
}

fn movement(owner: PlayerId, object: LogObject, from: LogZone, to: LogZone) -> LogEntry {
    entry(LogEvent::Moved {
        owner,
        object,
        from,
        to,
        place: None,
    })
}

fn hand_count(reveals: &Reveals, p: PlayerId) -> usize {
    reveals
        .notebook
        .page(p)
        .map_or(0, |page| page.hand().count())
}

fn hear(reveals: &mut Reveals, lines: Vec<LogEntry>) {
    let mut live = view(6);
    for seat in &mut live.seats {
        seat.hand_count = 5;
    }
    let tail = tail(2, lines);
    reveals.heard(&tail, &live, &tail.entries);
}

#[test]
fn copies_move_one_at_a_time_even_under_a_new_handle() {
    use LogZone::*;
    let mut r = Reveals::default();
    let p = them();
    hear(
        &mut r,
        vec![
            revealed(p, vec![known(1, 7), known(2, 7)]),
            movement(p, known(1, 7), Library, Hand),
            movement(p, known(2, 7), Library, Hand),
        ],
    );
    assert_eq!(hand_count(&r, p), 2);
    assert!(
        r.notebook
            .page(p)
            .unwrap()
            .hand()
            .all(|n| n.certain && n.turn == 3)
    );
    hear(
        &mut r,
        vec![entry(LogEvent::Discarded {
            player: p,
            card: known(19, 7),
        })],
    );
    assert_eq!(hand_count(&r, p), 1);
    assert_eq!(r.notebook.page(p).unwrap().cards.len(), 2);
}

#[test]
fn unseen_departures_weaken_only_that_seats_page_and_empty_hands_strike_it() {
    use LogZone::*;
    for hidden in [LogObject::Hidden, LogObject::FaceDown { id: oid(5) }] {
        let mut r = Reveals::default();
        let other = PlayerId::new(2);
        hear(
            &mut r,
            vec![
                movement(them(), known(1, 7), Library, Hand),
                movement(other, known(2, 7), Library, Hand),
                movement(them(), hidden, Hand, Exile),
            ],
        );
        assert!(
            !r.notebook
                .page(them())
                .unwrap()
                .hand()
                .next()
                .unwrap()
                .certain
        );
        assert!(
            r.notebook
                .page(other)
                .unwrap()
                .hand()
                .next()
                .unwrap()
                .certain
        );
        assert_eq!(r.notebook.page(them()).unwrap().known_hand().count(), 0);
        assert_eq!(r.notebook.page(other).unwrap().known_hand().count(), 1);
        let mut empty = view(9);
        empty.seats[1].hand_count = 0;
        r.heard(&tail(0, vec![]), &empty, &[]);
        assert_eq!(hand_count(&r, them()), 0);
    }
}

#[test]
fn a_private_draw_in_my_log_names_nothing_on_either_page() {
    for (p, object) in [
        (me(), known(5, 9)),
        (them(), LogObject::Hidden),
        (them(), LogObject::FaceDown { id: oid(9) }),
    ] {
        let mut r = Reveals::default();
        hear(
            &mut r,
            vec![entry(LogEvent::Drew {
                player: p,
                cards: vec![object],
            })],
        );
        assert!(r.notebook.page(p).unwrap().cards.is_empty());
    }
}

#[test]
fn public_route_is_kept_also_for_my_hand_and_does_not_raise_my_card() {
    let mut r = Reveals::default();
    hear(
        &mut r,
        vec![
            revealed(me(), vec![known(3, 8)]),
            movement(me(), known(3, 8), LogZone::Library, LogZone::Hand),
        ],
    );
    assert!(r.current().is_none());
    assert_eq!(hand_count(&r, me()), 1);
}

#[test]
fn retelling_from_zero_and_jump_back_replace_the_notes_without_news() {
    let mut r = Reveals::default();
    let mut book = LogBook::new();
    let lines = vec![quiet(), revealed(them(), vec![known(1, 8)])];
    for seq in 1..=2 {
        r.take(&mut book, &tail(0, lines.clone()), &view(seq));
        assert_eq!(r.notebook.page(them()).unwrap().cards.len(), 1);
        assert!(r.current().is_none());
    }
    r.take(&mut book, &tail(0, vec![quiet()]), &view(1));
    assert!(r.notebook.page(them()).unwrap().cards.is_empty());
}

#[test]
fn teammate_preferences_do_not_hide_notes_and_a_small_sheet_still_waits() {
    let mut r = Reveals::default();
    r.teammates.push(them());
    r.preferences.teammates = Display::Book;
    r.preferences.others = Display::Small;
    hear(
        &mut r,
        vec![
            revealed(them(), vec![known(1, 7)]),
            revealed(PlayerId::new(2), vec![known(2, 8)]),
        ],
    );
    assert_eq!(r.notebook.page(them()).unwrap().cards.len(), 1);
    assert!(r.current().unwrap().small);
    assert_eq!(r.waiting(), 0);
    assert_eq!(Display::default().next().next().next(), Display::Large);
}

#[test]
fn step_back_reaches_a_dismissed_picture_and_repeats_count_once() {
    let mut r = Reveals::default();
    for x in [7, 7, 8] {
        hear(&mut r, vec![revealed(them(), vec![known(u32::from(x), x)])]);
    }
    assert_eq!(r.position(), (1, 2));
    assert_eq!(r.current().unwrap().times, 2);
    assert!(r.dismiss());
    r.step(false);
    assert_eq!(r.position(), (1, 2));
    r.step(true);
    assert_eq!(r.position(), (2, 2));
    r.dismiss_all();
    assert!(r.current().is_none());
}

#[test]
fn a_hand_reveal_alone_is_certain_without_a_move_and_pins_expire_on_a_play() {
    let p = them();
    let mut r = Reveals::default();
    let show = entry(LogEvent::Revealed {
        player: p,
        cards: vec![known(3, 5)],
        reveal_context: baylee_view::LogReveal {
            origin: Some(LogZone::Hand),
            cause: None,
        },
    });
    hear(&mut r, vec![show.clone()]);
    let card = r.notebook.page(p).unwrap().hand().next().unwrap().card;
    r.notebook.pin(p, card);
    hear(&mut r, vec![show]);
    assert_eq!(hand_count(&r, p), 1);
    assert_eq!(r.notebook.pins.len(), 1);
    hear(
        &mut r,
        vec![movement(
            p,
            known(88, 5),
            LogZone::Hand,
            LogZone::Battlefield,
        )],
    );
    assert!(r.notebook.pins.is_empty());
    assert_eq!(hand_count(&r, p), 0);
}

#[test]
fn a_rule_shows_a_hand_exactly_but_private_sharing_does_not_make_it_public() {
    let mut r = Reveals::default();
    let mut v = view(3);
    let cards = ViewBuilder::new(2)
        .with_hand(vec![("Forest", 0, 15), ("Forest", 0, 15)])
        .build()
        .hand;
    v.seats[1].hand_count = 2;
    v.shared_hands.push(baylee_view::SharedHand {
        player: them(),
        public: false,
        cards,
    });
    r.observe(&v);
    assert_eq!(hand_count(&r, them()), 0);
    v.shared_hands[0].public = true;
    r.observe(&v);
    let revision = r.notebook.revision;
    r.observe(&v);
    assert_eq!(r.notebook.revision, revision);
    assert_eq!(hand_count(&r, them()), 2);
    assert!(r.notebook.page(them()).unwrap().hand().all(|n| n.certain));
    v.shared_hands[0].cards.pop();
    v.seats[1].hand_count = 1;
    r.observe(&v);
    assert_eq!(hand_count(&r, them()), 1);
}

#[test]
fn a_rule_exposing_one_card_does_not_replace_the_rest_of_the_hand() {
    let mut r = Reveals::default();
    hear(
        &mut r,
        vec![movement(
            them(),
            known(1, 7),
            LogZone::Library,
            LogZone::Hand,
        )],
    );
    let mut v = view(7);
    v.seats[1].hand_count = 5;
    v.shared_hands.push(baylee_view::SharedHand {
        player: them(),
        public: true,
        cards: ViewBuilder::new(2)
            .with_hand(vec![("Forest", 0, 15)])
            .build()
            .hand,
    });
    r.observe(&v);
    r.observe(&v);
    assert_eq!(hand_count(&r, them()), 2);
}

#[test]
fn an_opponents_public_top_counts_once_and_my_private_look_never_counts() {
    let mut r = Reveals::default();
    let mut v = view(7);
    v.library_tops = vec![printed(1, 0, "Plains", 6), printed(2, 1, "Forest", 7)];
    r.observe(&v);
    r.observe(&v);
    assert!(r.notebook.page(me()).unwrap().cards.is_empty());
    let cards = &r.notebook.page(them()).unwrap().cards;
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].zone, Some(LogZone::Library));
}

#[test]
fn the_deck_counts_a_public_card_once_across_views_and_zone_changes() {
    let mut r = Reveals::default();
    let mut initial = view(1);
    initial.turn = 1;
    initial.seats[1].hand_count = 7;
    initial.seats[1].library_count = 92;
    r.observe(&initial);
    let mut board = ViewBuilder::new(2)
        .with_battlefield(1, [printed(1, 1, "Forest", 6)])
        .build();
    board.turn = 3;
    r.observe(&board);
    board.turn = 4;
    r.observe(&board);
    let p = r.notebook.page(them()).unwrap();
    assert_eq!(p.deck_size, Some(99));
    assert_eq!(p.cards.len(), 1);
    assert_eq!(p.cards[0].turn, 3);
    let mut grave = ViewBuilder::new(2)
        .with_graveyard(1, vec![printed(12, 1, "Forest", 6)])
        .build();
    grave.graveyards[1][0].card = board.battlefield[0].card;
    r.observe(&grave);
    let p = r.notebook.page(them()).unwrap();
    assert_eq!(p.cards.len(), 1);
    assert_eq!(p.cards[0].zone, Some(LogZone::Graveyard));
}

#[test]
fn a_reconnect_across_chunks_keeps_history_silent_and_does_not_duplicate_a_move() {
    let mut r = Reveals::default();
    let mut v = view(5);
    v.seats[1].hand_count = 2;
    let first = tail(0, vec![revealed(them(), vec![known(1, 7)])]);
    let second = tail(
        1,
        vec![movement(
            them(),
            known(1, 7),
            LogZone::Library,
            LogZone::Hand,
        )],
    );
    for seq in 5..=6 {
        v.seq = seq;
        r.heard(&first, &v, &first.entries);
        r.heard(&second, &v, &second.entries);
        assert_eq!(hand_count(&r, them()), 1);
        assert!(r.current().is_none());
    }
}

#[test]
fn my_public_move_can_cross_a_chunk_but_a_later_private_move_cannot() {
    let mut r = Reveals::default();
    let mut v = view(2);
    v.seats[0].hand_count = 2;
    for (seq, after, count) in [(2, 0, 1), (3, 900, 0)] {
        v.seq = seq;
        let first = tail(0, vec![revealed(me(), vec![known(1, 7)])]);
        let mut next = movement(me(), known(1, 7), LogZone::Library, LogZone::Hand);
        next.at = after;
        let second = tail(1, vec![next]);
        r.heard(&first, &v, &first.entries);
        r.heard(&second, &v, &second.entries);
        assert_eq!(hand_count(&r, me()), count);
        assert!(r.current().is_none());
    }
}

#[test]
fn casting_without_an_origin_strikes_a_matching_hand_copy() {
    let mut r = Reveals::default();
    hear(
        &mut r,
        vec![
            movement(them(), known(1, 7), LogZone::Library, LogZone::Hand),
            entry(LogEvent::Cast {
                player: them(),
                spell: known(42, 7),
                from: None,
            }),
        ],
    );
    assert_eq!(hand_count(&r, them()), 0);
    assert_eq!(r.notebook.page(them()).unwrap().cards.len(), 1);
}

#[test]
fn the_cause_and_turn_separate_reveals_while_handles_do_not() {
    let mut r = Reveals::default();
    for (slot, source, turn) in [(1, 4, 3), (2, 4, 3), (3, 5, 3), (4, 5, 4)] {
        let LogObject::Known { card, .. } = known(0, source) else {
            unreachable!()
        };
        let mut line = revealed(them(), vec![known(slot, 7)]);
        line.turn = turn;
        if let LogEvent::Revealed { reveal_context, .. } = &mut line.event {
            reveal_context.cause = card;
        }
        let t = tail(1, vec![line]);
        r.heard(&t, &view(2), &t.entries);
    }
    assert_eq!(r.position(), (1, 3));
    assert_eq!(r.current().unwrap().times, 2);
    r.act(Action::Page(true));
    assert_eq!(r.current().unwrap().cards[0].previous, Some(3));
    r.act(Action::Finish);
    assert!(r.current().is_none());
}

#[test]
fn four_pins_and_two_preferences_are_independent() {
    let mut r = Reveals::default();
    for print in 1..=5 {
        let LogObject::Known {
            card: Some(card), ..
        } = known(0, print)
        else {
            unreachable!()
        };
        r.act(Action::Pin(them(), card));
    }
    assert_eq!(r.notebook.pins.len(), 4);
    r.act(Action::Pin(them(), r.notebook.pins[1].1));
    assert_eq!(r.notebook.pins.len(), 3);
    r.act(Action::Cycle(true));
    r.act(Action::Cycle(true));
    assert_eq!(r.preferences.others, Display::Large);
    assert_eq!(r.preferences.teammates, Display::Book);
    assert!(r.changed_preferences);
}

#[test]
fn type_filters_follow_the_page_and_survive_a_view_switch() {
    use crate::deckbuilder::Group::{Land, Sorcery};
    let mut r = Reveals::default();
    hear(&mut r, vec![revealed(them(), vec![known(1, 7)])]);
    hear(&mut r, vec![revealed(them(), vec![known(2, 8)])]);
    r.act(Action::Kind(Sorcery));
    r.act(Action::Tiles(true));
    assert_eq!(r.kind, Some(Sorcery));
    r.act(Action::Kind(Land));
    assert_eq!(r.kind, Some(Land));
    r.act(Action::Kind(Land));
    assert_eq!(r.kind, None);
    r.act(Action::Kind(Sorcery));
    r.step(true);
    assert_eq!(r.kind, None);
    r.act(Action::Kind(Sorcery));
    r.act(Action::Book(them(), false));
    assert_eq!(r.kind, None);
    r.act(Action::Kind(Land));
    r.act(Action::Book(them(), true));
    assert_eq!(r.kind, None);
    r.act(Action::Kind(Land));
    r.dismiss();
    assert_eq!(r.kind, None);
}

#[test]
fn every_language_counts_and_fills_the_lands_and_queue() {
    use crate::i18n::{Lang, Phrase};
    for lang in Lang::ALL {
        for n in [1, 2, 5, 12, 22] {
            let words = Phrase::SeenShows.text_count(lang, n);
            assert!(
                words.contains(&n.to_string()) && !words.contains('$'),
                "{lang:?} {words}"
            );
        }
        let lands = Phrase::SeenLands.fill(lang, &["7", "3"]);
        assert!(
            ["7", "3"].iter().all(|n| lands.contains(n)) && !lands.contains('$'),
            "{lang:?} {lands}"
        );
        let count = Phrase::SeenOf.fill(lang, &["2", "5"]);
        assert!(count.contains('2') && count.contains('5') && count.chars().count() <= 12);
    }
}

#[test]
fn watching_a_seat_still_shows_its_public_reveal_and_not_its_draw() {
    let mut r = Reveals {
        watching: true,
        ..Reveals::default()
    };
    hear(
        &mut r,
        vec![
            entry(LogEvent::Drew {
                player: me(),
                cards: vec![known(1, 2)],
            }),
            revealed(me(), vec![known(8, 12)]),
        ],
    );
    assert_eq!(r.current().unwrap().player, me());
    let page = r.notebook.page(me()).unwrap();
    assert_eq!(page.cards.len(), 1);
    assert_eq!(page.cards[0].card.index, CardIndex::new(12));
}

#[test]
fn a_public_top_folded_into_an_opponents_draw_is_known_but_does_not_open_a_sheet() {
    let mut r = Reveals::default();
    hear(
        &mut r,
        vec![entry(LogEvent::Drew {
            player: them(),
            cards: vec![known(1, 2), LogObject::Hidden],
        })],
    );
    assert!(r.current().is_none());
    let mut hand = r.notebook.page(them()).unwrap().hand();
    assert!(hand.next().unwrap().certain);
    assert!(hand.next().is_none());
}

#[test]
fn a_hidden_draw_can_have_taken_a_known_library_card() {
    let mut r = Reveals::default();
    hear(
        &mut r,
        vec![entry(LogEvent::Revealed {
            player: them(),
            cards: vec![known(4, 3)],
            reveal_context: baylee_view::LogReveal {
                origin: Some(LogZone::Library),
                cause: None,
            },
        })],
    );
    hear(
        &mut r,
        vec![entry(LogEvent::Drew {
            player: them(),
            cards: vec![LogObject::Hidden],
        })],
    );
    let page = r.notebook.page(them()).unwrap();
    assert_eq!(page.cards.len(), 1);
    assert_eq!(page.cards[0].zone, None);
}
