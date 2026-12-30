//! The assistant beside the list, as it is drawn.

#[allow(clippy::wildcard_imports)] // the dialog's own fixtures
use super::*;
use crate::hud::tray::TrayHelp;
use crate::hud::tray::helper::ReadyWords;
use crate::zonehelp::{Offered, ZoneHelp};
use baylee_client_core::Interaction;
use baylee_client_core::browser::helper::Door;
use baylee_core::ids::ObjectId;
use baylee_engine::choice::{ChoicePrompt, Pending};

fn search() -> Interaction {
    Interaction::new(
        Pending::ChooseCards {
            player: PlayerId::new(0),
            options: (1..9).map(|n| ObjectId::new(n, 0)).collect(),
            min: 0,
            max: 1,
            prompt: ChoicePrompt::SearchLibrary,
            total: None,
        },
        PlayerId::new(0),
    )
}

/// The dialog of a search with the assistant open at `door`, across from
/// people or from the house.
fn helped(door: Option<Door>, offered: Offered, house: bool) -> App {
    let mut app = asked_dialog(&search(), standing(), &SaidKeys::default());
    let mut duel = app.world_mut().resource_mut::<crate::Duel>();
    duel.statics.as_mut().expect("statics").seats[0].is_ai = house;
    if let Some(door) = door {
        duel.browser.toggle_helper(door);
    }
    app.insert_resource(ZoneHelp::offering(offered));
    again(&mut app);
    app
}

/// Draws the dialog once more, as it stands now.
fn again(app: &mut App) {
    let mut nodes = app.world_mut().query_filtered::<Entity, With<TrayPanel>>();
    let old: Vec<Entity> = nodes.iter(app.world()).collect();
    for node in old {
        app.world_mut().despawn(node);
    }
    let view = app.world().resource::<crate::Duel>().view.clone();
    spawn_as(
        app,
        &view.expect("a view"),
        standing(),
        &SaidKeys::default(),
        None,
    );
}

fn full() -> Offered {
    Offered {
        off: None,
        cards: true,
        via: "Via a provider, 9 of 10 left today".into(),
        ..Offered::default()
    }
}

fn says(app: &mut App, words: Phrase) -> bool {
    all_words(app).iter().any(|it| it == words.text(Lang::En))
}

fn ready(app: &mut App) -> Vec<String> {
    let mut all = app.world_mut().query::<&ReadyWords>();
    all.iter(app.world()).map(|it| it.0.clone()).collect()
}

fn buttons(app: &mut App) -> Vec<TrayHelp> {
    let mut all = app.world_mut().query::<&TrayHelp>();
    all.iter(app.world()).copied().collect()
}

/// Against the house it offers advice; where people play it does not, and
/// says so instead of leaving the question out silently.
#[test]
fn advice_is_offered_or_refused_in_words() {
    let mut app = helped(Some(Door::Cards), full(), true);
    assert!(ready(&mut app).contains(&Phrase::ZoneHelpTake.text(Lang::En).to_owned()));
    assert!(!says(&mut app, Phrase::ZoneHelpNoAdvice));
    assert!(says(&mut app, Phrase::ZoneHelpSendsBoard));

    let mut app = helped(Some(Door::Cards), full(), false);
    assert!(!ready(&mut app).contains(&Phrase::ZoneHelpTake.text(Lang::En).to_owned()));
    assert!(
        !ready(&mut app).is_empty(),
        "what is asked can be explained"
    );
    assert!(says(&mut app, Phrase::ZoneHelpNoAdvice));
    assert!(says(&mut app, Phrase::ZoneHelpSendsCards));
}

/// Where Central has only the search, only the search is there; and without
/// an account the button is drawn, off, and says why.
#[test]
fn only_what_is_offered_can_be_pressed() {
    let search = Offered {
        cards: false,
        ..full()
    };
    let mut app = helped(Some(Door::Filter), search, true);
    assert!(
        !buttons(&mut app)
            .iter()
            .any(|it| matches!(it, TrayHelp::Door(_))),
        "nothing to choose between"
    );
    assert_eq!(ready(&mut app).len(), 3);

    let mut app = helped(None, Offered::default(), true);
    assert!(buttons(&mut app).is_empty());
    let mut hints = app.world_mut().query::<&crate::hud::Hint>();
    assert!(
        hints
            .iter(app.world())
            .any(|hint| hint.0 == Phrase::AssistNeedsCentral.text(Lang::En))
    );
}

/// An empty field has nothing to send, and what is written has.
#[test]
fn nothing_written_nothing_to_send() {
    let mut app = helped(Some(Door::Cards), full(), true);
    assert!(!buttons(&mut app).contains(&TrayHelp::Send));
    let mut duel = app.world_mut().resource_mut::<crate::Duel>();
    duel.browser.edit_helper(|text| text.set("Why?", 4, None));
    again(&mut app);
    assert!(buttons(&mut app).contains(&TrayHelp::Send));
}

/// The sentence of an answer stands beside the list, its number on the card,
/// and nothing offers to take what is marked.
#[test]
fn an_answer_stands_on_its_card() {
    let mut app = helped(Some(Door::Cards), full(), true);
    let world = app.world_mut();
    world.resource_scope(|_, mut duel: Mut<crate::Duel>| {
        let duel = &mut *duel;
        let view = duel.view.as_ref().expect("a view");
        let statics = baylee_client_core::test_support::statics(40);
        let it = duel.interaction.as_ref();
        let listed: Vec<ObjectId> = (1..9).map(|n| ObjectId::new(n, 0)).collect();
        duel.browser.edit_helper(|text| text.set("Which?", 6, None));
        let ask = duel.browser.ask_helper(view, &statics, it, &listed, true);
        assert!(ask.is_some());
    });
    again(&mut app);
    assert!(buttons(&mut app).contains(&TrayHelp::Cancel));
    assert!(
        !buttons(&mut app).contains(&TrayHelp::Send),
        "one at a time"
    );

    let answer = serde_json::from_value(serde_json::json!({
        "marks": [[0, "It is the answer."]],
        "say": "A forest is a forest.",
    }));
    let mut duel = app.world_mut().resource_mut::<crate::Duel>();
    duel.browser.helper_said(&answer.expect("an answer"));
    again(&mut app);
    let words = all_words(&mut app);
    for line in ["It is the answer.", "A forest is a forest."] {
        assert!(words.iter().any(|it| it == line), "{line} in {words:?}");
    }
    assert!(says(&mut app, Phrase::ZoneHelpErrs));
    let buttons = buttons(&mut app);
    assert!(buttons.contains(&TrayHelp::Clear));
    assert!(
        buttons
            .iter()
            .any(|it| matches!(it, TrayHelp::Show { under: false, .. }))
    );
    let mut hints = app.world_mut().query::<&crate::hud::Hint>();
    assert!(
        hints
            .iter(app.world())
            .any(|hint| hint.0.contains("It is the answer.")),
        "the mark says why"
    );
    let duel = app.world().resource::<crate::Duel>();
    let it = duel.interaction.as_ref().expect("still asked");
    assert!(it.selected().next().is_none());
}
