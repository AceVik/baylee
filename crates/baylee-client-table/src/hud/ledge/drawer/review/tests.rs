use super::*;
use baylee_client_core::test_support::{ViewBuilder, token};
use baylee_core::ids::{Defender, PlayerId};
use baylee_engine::choice::BlockOption;

fn blocking() -> Duel {
    let mut view = ViewBuilder::new(2)
        .with_battlefield(0, [token(1, 0, "Dog", 3, 2)])
        .with_battlefield(1, [token(2, 1, "Cat", 3, 2)])
        .build();
    let attacker = ObjectId::new(2, 0);
    view.combat.attackers.push(baylee_view::AttackerView {
        creature: attacker,
        defending: Defender::Player(view.seat),
        blocked: false,
    });
    let pending = Pending::ChooseBlockers {
        player: view.seat,
        attacker: PlayerId::new(1),
        blockers: vec![BlockOption {
            blocker: ObjectId::new(1, 0),
            attackers: vec![attacker],
        }],
        capacity: vec![],
        obeying: vec![],
        demands: vec![],
        bounds: vec![],
    };
    Duel {
        interaction: Some(Interaction::new(pending, view.seat)),
        view: Some(view),
        ..Duel::default()
    }
}

#[test]
fn reviewing_a_block_and_undoing_it_never_sends_or_keeps_stale_marks() {
    let mut duel = blocking();
    let texts = crate::cardtext::CardTexts::default();
    let mut cache = ForecastCache::default();
    let mut show = |d: &Duel| reading(d, Lang::En, &texts, &mut cache);
    let initial = show(&duel);
    let review = initial.review.as_ref().expect("active draft");
    assert!(!review.available);
    assert_eq!(
        review.estimate.as_ref().expect("combat").figures[0].totals,
        "40 → 37"
    );
    crate::input::pick_choice(&mut duel, 1);
    let blocked = show(&duel);
    assert_eq!(blocked.faces.iter().filter(|o| o.endangered).count(), 2);
    let review = blocked.review.as_ref().expect("block");
    assert!(review.available);
    assert_eq!(
        review.estimate.as_ref().expect("combat").figures[0].totals,
        "40 → 40"
    );
    crate::input::pick_choice(&mut duel, UNDO);
    assert_eq!(show(&duel), initial);
    assert!(duel.outbox.is_empty());
}

#[test]
fn undo_cannot_change_a_declaration_queued_for_the_host() {
    let mut duel = blocking();
    crate::input::pick_choice(&mut duel, 1);
    let answer = duel
        .interaction
        .as_ref()
        .and_then(Interaction::confirm)
        .expect("legal block");
    duel.submit(answer.clone());
    crate::input::pick_choice(&mut duel, UNDO);
    assert_eq!(
        duel.interaction.as_ref().and_then(Interaction::confirm),
        Some(answer.clone())
    );
    assert_eq!(duel.outbox, vec![answer]);
}

#[test]
fn lifelink_does_not_show_a_spurious_second_attack() {
    let mut duel = blocking();
    duel.view.as_mut().expect("view").battlefield[1].keywords =
        baylee_cards_dsl::KeywordSet::LIFELINK.bits();
    let displayed = reading(
        &duel,
        Lang::De,
        &crate::cardtext::CardTexts::default(),
        &mut ForecastCache::default(),
    );
    let estimate = displayed.review.and_then(|r| r.estimate).expect("combat");
    let gain = &estimate.figures[1];
    assert!(gain.healing && gain.hit.is_empty());
    assert_eq!(gain.totals, "+3 · 40 → 43");
}

#[test]
fn a_phone_keeps_the_undo_target_and_the_forecast_inside_the_scroll_area() {
    use crate::shellkit::header::testing::{bounds, layout_app};
    let mut duel = blocking();
    crate::input::pick_choice(&mut duel, 1);
    let mut shown = reading(
        &duel,
        Lang::De,
        &crate::cardtext::CardTexts::default(),
        &mut ForecastCache::default(),
    );
    shown.phone = true;
    shown.controls = Controls::PHONE;
    shown.room = Some(142.);
    let (mut app, fonts) = layout_app();
    let mut commands = app.world_mut().commands();
    let window = commands
        .spawn(Node {
            width: px(640),
            height: px(360),
            ..default()
        })
        .id();
    let root = commands.spawn(root_node()).id();
    commands.entity(window).add_child(root);
    let panel = spawn_panel(&mut commands, root, None);
    commands.entity(panel).insert(UiTransform::default());
    let body = cards::bounded_body(&mut commands, panel, &shown, true);
    let strip = shown
        .review
        .as_ref()
        .expect("review")
        .spawn(&mut commands, &fonts, &shown, None);
    commands.entity(body).add_child(strip);
    app.world_mut().flush();
    app.update();
    app.update();
    let world = app.world_mut();
    let sheet = bounds(world, panel);
    let strip = bounds(world, strip);
    assert!(strip.height() <= sheet.height());
    let mut buttons = world.query::<(Entity, &ChoiceButton)>();
    let (id, button) = buttons.single(world).expect("undo");
    assert_eq!(button.index, UNDO);
    let hit = bounds(world, id);
    assert!(hit.width() >= 44. && hit.height() >= 44.);
    assert!(sheet.contains(hit.min) && sheet.contains(hit.max));
}
