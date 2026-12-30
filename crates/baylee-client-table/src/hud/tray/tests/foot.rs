//! The foot: which answers it offers, what it says of an answer that is not
//! complete, and which keys it names.

use super::*;
use baylee_client_core::Interaction;
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_engine::choice::{
    ArrangePile, ArrangePlace, ArrangePrompt, CardTotal, ChoicePrompt, Measure, Pending,
};

fn cards(ids: impl IntoIterator<Item = u32>) -> Vec<ObjectId> {
    ids.into_iter().map(|n| ObjectId::new(n, 0)).collect()
}

fn choose(options: Vec<ObjectId>, min: u8, max: u8, prompt: ChoicePrompt) -> Pending {
    Pending::ChooseCards {
        player: PlayerId::new(0),
        options,
        min,
        max,
        prompt,
        total: None,
    }
}

fn asked(pending: Pending, picks: &[u32]) -> Interaction {
    let mut it = Interaction::new(pending, PlayerId::new(0));
    for id in picks {
        it.toggle(ObjectId::new(*id, 0));
    }
    it
}

fn search(min: u8, max: u8, picks: &[u32]) -> Interaction {
    asked(
        choose(cards(1..4), min, max, ChoicePrompt::SearchLibrary),
        picks,
    )
}

/// Up to three cards of mana value 2, 4 and 1 as evidence for at least 4
/// (CR 701.59a).
fn evidence(picks: &[u32]) -> Interaction {
    let pending = Pending::ChooseCards {
        player: PlayerId::new(0),
        options: cards(1..4),
        min: 0,
        max: 3,
        prompt: ChoicePrompt::Generic,
        total: Some(CardTotal {
            of: Measure::ManaValue,
            weights: vec![2, 4, 1],
            at_least: Some(4),
            at_most: None,
        }),
    };
    asked(pending, picks)
}

fn dialog(it: &Interaction) -> App {
    asked_dialog(it, standing(), &SaidKeys::default())
}

/// The button that sends, whether it can be pressed or not: the last thing
/// in the foot.
fn send(app: &mut App) -> (Entity, bool) {
    let world = app.world_mut();
    let lit = world
        .query::<(Entity, &PromptButton)>()
        .iter(world)
        .find(|(_, button)| button.action == PromptAction::Confirm)
        .map(|(at, _)| at);
    if let Some(at) = lit {
        return (at, true);
    }
    let held = world
        .query_filtered::<(Entity, &Node), (With<crate::hud::Hint>, Without<UiButton>)>()
        .iter(world)
        .find(|(_, node)| node.min_width == px(190))
        .map(|(at, _)| at);
    (held.expect("a button that is held back"), false)
}

/// `(it can be sent, taking nothing has a button)`.
fn answers(it: &Interaction) -> (bool, bool) {
    let mut app = dialog(it);
    (send(&mut app).1, the_one::<TrayNone>(&mut app).is_some())
}

/// The answer can be sent only when it is complete, and taking nothing has a
/// button only where nothing is an answer.
#[test]
fn the_foot_offers_only_what_the_question_allows() {
    let face_down = |options, picks: &[u32]| {
        let prompt = ChoicePrompt::CastFaceDown {
            x: 2,
            paid: [0, 2, 0, 0, 0, 0],
            fixed_cost: baylee_core::mana::ManaCost::default(),
        };
        asked(choose(options, 0, 1, prompt), picks)
    };
    let looked_at = asked(choose(cards(1..2), 0, 0, ChoicePrompt::LookAtHand), &[]);
    for (it, offers, why) in [
        (search(1, 3, &[]), (false, false), "nothing taken yet"),
        (search(1, 3, &[1]), (true, false), "one of at least one"),
        (
            search(0, 3, &[]),
            (false, true),
            "nothing has its own button",
        ),
        (
            search(0, 3, &[1]),
            (true, true),
            "a card, or none after all",
        ),
        (
            face_down(cards(1..2), &[]),
            (false, true),
            "decline to cast",
        ),
        (
            face_down(cards(1..2), &[1]),
            (true, true),
            "cast it, or not",
        ),
        (face_down(vec![], &[]), (true, false), "nothing to cast"),
        (looked_at, (true, false), "only looked at"),
        // Evidence has to add up, so none of it is no way out.
        (evidence(&[]), (false, false), "no evidence"),
        (evidence(&[1]), (false, false), "too little"),
        (evidence(&[2]), (true, false), "enough"),
    ] {
        assert_eq!(answers(&it), offers, "{why}");
    }
}

/// A button held back is no button: it says what is missing, and why on
/// hover.
#[test]
fn an_answer_held_back_says_what_is_missing() {
    let said = |it: &Interaction| {
        let mut app = dialog(it);
        let (button, lit) = send(&mut app);
        assert_eq!(app.world().get::<UiButton>(button).is_some(), lit);
        if !lit {
            let why = app.world().get::<crate::hud::Hint>(button).unwrap();
            assert!(!why.0.is_empty());
        }
        assert_eq!(words_under(&app, button), "Confirm");
        all_words(&mut app)
    };
    let missing = |n: &str| Phrase::BrowseStillMissing.fill(Lang::En, &[n]);
    assert!(said(&search(2, 3, &[])).contains(&missing("2")));
    assert!(said(&search(2, 3, &[1])).contains(&missing("1")));
    said(&search(2, 3, &[1, 2]));
    said(&search(0, 3, &[]));
    // Of a sum it is the sum that is missing, not a number of cards.
    assert!(said(&evidence(&[1])).contains(&"2 more needed".to_owned()));
    said(&evidence(&[2]));
}

/// Declining asks back with the way back where the press was, and what sends
/// it elsewhere.
#[test]
fn taking_nothing_is_asked_back_beside_where_it_was_pressed() {
    let it = search(0, 1, &[]);
    let foot = |none_asked| {
        let keys = SaidKeys {
            hint: None,
            none_asked,
        };
        let mut app = asked_dialog(&it, standing(), &keys);
        let none = the_one::<TrayNone>(&mut app).expect("a search may find nothing");
        let named = it.nothing_answer().expect("a search may find nothing");
        assert_eq!(words_under(&app, none), named.text(Lang::En));
        let foot = app.world().get::<ChildOf>(none).unwrap().parent();
        let kids: Vec<Entity> = app.world().get::<Children>(foot).unwrap().iter().collect();
        let from_the_end = kids.iter().rev().position(|kid| *kid == none).unwrap();
        let back = the_one::<TrayNoneBack>(&mut app);
        assert_eq!(back.is_some(), none_asked);
        let asks = all_words(&mut app).contains(&Phrase::GuardNoneSure.text(Lang::En).to_owned());
        assert_eq!(asks, none_asked);
        from_the_end
    };
    assert_eq!(foot(false), 1);
    assert_eq!(foot(true), 0);
}

/// The two answers never share the foot's width: what changes the choice
/// stands at the left, taking nothing and sending at the right, each at least
/// as wide as its words need and with the legend between.
#[test]
fn the_answers_stand_at_the_right_and_changes_at_the_left() {
    let mut app = dialog(&search(0, 3, &[1]));
    let undo = the_one::<TrayUndo>(&mut app).expect("a card can be put back");
    let none = the_one::<TrayNone>(&mut app).unwrap();
    let (send, _) = send(&mut app);
    let foot = app.world().get::<ChildOf>(send).unwrap().parent();
    let kids: Vec<Entity> = app.world().get::<Children>(foot).unwrap().iter().collect();
    let at = |of| kids.iter().position(|kid| *kid == of).expect("in the foot");
    assert_eq!(at(undo), 0);
    assert_eq!(at(none) + 1, at(send));
    assert_eq!(at(send) + 1, kids.len());
    for answer in [none, send] {
        let node = app.world().get::<Node>(answer).unwrap();
        assert!(node.flex_grow.abs() < f32::EPSILON && node.flex_shrink.abs() < f32::EPSILON);
    }
}

/// The foot names the keys that take, show and send. An order's `Enter` takes
/// a card up instead, so there it does not.
#[test]
fn the_foot_names_the_dialog_s_keys() {
    let keys = SaidKeys {
        hint: Some(keys_hint(Lang::En)),
        none_asked: false,
    };
    let hint = keys_hint(Lang::En);
    assert!(hint.contains("Enter takes") && hint.contains("Space shows it large"));
    let mut app = asked_dialog(&search(0, 1, &[]), standing(), &keys);
    let legend = the_one::<super::super::footer::FooterKeys>(&mut app).expect("it says its keys");
    assert_eq!(words_under(&app, legend), hint);

    let order = asked(
        Pending::Arrange {
            player: PlayerId::new(0),
            cards: cards(5..7),
            piles: vec![ArrangePile::all_of(ArrangePlace::Stack, 2)],
            prompt: ArrangePrompt::Order,
        },
        &[],
    );
    assert!(order.is_ordering());
    let mut app = asked_dialog(&order, standing(), &keys);
    assert_eq!(the_one::<super::super::footer::FooterKeys>(&mut app), None);
}

/// The sending button carries the identity of a versioned question: one with
/// none was dropped as stale by the very question it was drawn for.
#[test]
fn a_versioned_question_s_answer_carries_its_identity() {
    let it = a_retarget_question();
    assert!(it.decision_id().is_some() && it.can_confirm());
    let mut app = App::new();
    let view = ViewBuilder::new(2).build();
    app.add_plugins(AssetPlugin::default());
    let mut duel = crate::Duel {
        statics: Some(statics()),
        view: Some(view.clone()),
        interaction: Some(it.clone()),
        ..Default::default()
    };
    duel.browser.follow(&view, Some(&it));
    app.insert_resource(duel);
    spawn_as(&mut app, &view, standing(), &SaidKeys::default(), None);
    let mut buttons = app.world_mut().query::<&PromptButton>();
    let sends: Vec<_> = buttons
        .iter(app.world())
        .filter(|button| button.action == PromptAction::Confirm)
        .collect();
    assert_eq!(sends.len(), 1);
    assert!(sends[0].matches_decision_id(it.decision_id()));
    let stale = PromptButton {
        decision_id: None,
        action: PromptAction::Confirm,
    };
    assert!(!stale.matches_decision_id(it.decision_id()));
}
