//! A card cast from outside the game (The Holodeck) lies in no zone of a view
//! until it is paid for, so its caster is shown it while they cast it.

use super::*;
use baylee_core::ids::ObjectId;

fn shown(view: &PlayerView) -> Vec<&str> {
    let mut names: Vec<_> = view.looking_at.iter().map(|it| it.name.as_ref()).collect();
    names.sort_unstable();
    names
}

/// The card `name` shown to [`OWNER`] at priority.
fn offered(session: &Session, name: &str) -> ObjectId {
    let view = session.observe_view_with_context(OWNER);
    let found = view.looking_at.iter().find(|card| card.name == name);
    found.unwrap_or_else(|| panic!("{name} is offered")).id
}

/// The views of [`OWNER`] on both ways, each showing only `card`; and nothing
/// for the other seat.
fn casts(session: &Session, card: ObjectId, name: &str) {
    for view in [
        session.observe_view_with_context(OWNER),
        socket_view(session, OWNER),
    ] {
        assert_eq!(view.casting, Some(card));
        assert_eq!(shown(&view), [name]);
    }
    for view in [
        session.observe_view_with_context(OTHER),
        socket_view(session, OTHER),
    ] {
        assert_eq!(view.casting, None);
        assert!(view.looking_at.is_empty());
    }
}

#[test]
fn the_caster_sees_the_card_they_cast_from_outside_the_game() {
    let board = ["The Holodeck", "Plains", "Plains", "Grizzly Bears"];
    let mut session = session_beside(&[], &board, &["Pacifism", "Walking Ballista"]);
    for _ in 0..64 {
        if session.observe_view(OWNER).phase == Phase::FirstMain
            && matches!(session.pending(), Pending::Priority { player, .. } if *player == OWNER)
        {
            break;
        }
        let action = match session.pending() {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            other => panic!("unexpected opening {other:?}"),
        };
        act(&mut session, action);
    }
    let both = ["Pacifism", "Walking Ballista"];
    assert_eq!(shown(&session.observe_view(OWNER)), both);

    // The number asked for X is about the card's price.
    let ballista = offered(&session, "Walking Ballista");
    act(&mut session, PlayerAction::CastSpell { card: ballista });
    assert!(matches!(session.pending(), Pending::ChooseNumber { .. }));
    casts(&session, ballista, "Walking Ballista");
    act(&mut session, PlayerAction::CancelCast);
    assert_eq!(shown(&session.observe_view_with_context(OWNER)), both);

    // The target is asked for by the card, and then it is paid for.
    let pacifism = offered(&session, "Pacifism");
    act(&mut session, PlayerAction::CastSpell { card: pacifism });
    let Pending::ChooseTargets { options, .. } = session.pending() else {
        panic!("an Aura asks for its target: {:?}", session.pending());
    };
    let bears = options[0];
    casts(&session, pacifism, "Pacifism");
    let targeting = socket_view(&session, OWNER).targeting.expect("explained");
    assert_eq!(targeting.source.name, "Pacifism");
    assert!(targeting.source.rules.is_some());
    assert!(socket_view(&session, OTHER).targeting.is_none());
    act(
        &mut session,
        PlayerAction::ChooseTargets {
            objects: vec![bears],
            players: vec![],
        },
    );
    assert!(socket_view(&session, OWNER).owed.is_some());
    casts(&session, pacifism, "Pacifism");
}

/// Every reader up to view version 116, the last one released before The
/// Holodeck, opens a sheet for whatever `looking_at` holds. It takes no table
/// that names another version than its own, so the version this host names is
/// what keeps these cards from it.
#[test]
fn no_reader_from_before_the_offer_sits_at_this_table() {
    let session = session_beside(&[], &["The Holodeck"], &["Grizzly Bears"]);
    let last_that_shows_a_sheet = 116;
    for seat in [OWNER, OTHER] {
        assert!(session.game_static(seat).view_version > last_that_shows_a_sheet);
    }
}
