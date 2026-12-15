//! Declaring an attack, and the key that must not decline one.
//!
//! The two combat windows are the only place on the table where the confirm
//! key sends something a player cannot take back and did not ask for. It was
//! found by playing rather than by reading: three presses of `Space` to walk
//! from a main phase into combat walked *through* the attack step, declared no
//! attackers, and left a 2/1 untapped against an open opponent — no
//! confirmation, no refusal line, and nothing on the wire to undo. Every
//! `Interaction` test stayed green, because declaring nothing is a legal
//! answer and [`Interaction::confirm`] was right to build it.
//!
//! So nothing here is hand-built between the key and the action. Each test
//! presses a `KeyCode` at the real [`keyboard`] system and reads
//! [`crate::Duel::outbox`], which is the only place the difference between
//! "refused" and "sent an empty declaration" is visible.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;

use baylee_core::ids::Defender;
use baylee_engine::choice::BlockOption;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;

/// A declare-attackers question offering `attackers` as candidates.
fn attackers(candidates: Vec<ObjectId>) -> Pending {
    Pending::ChooseAttackers {
        alone: Vec::new(),
        minimum_required: None,
        player: PlayerId::new(0),
        attackers: candidates,
        defenders: vec![Defender::Player(PlayerId::new(1))],
        required: Vec::new(),
        limits: Vec::new(),
    }
}

/// A declare-blockers question offering `blocker` against one attacker.
fn blockers(candidates: Vec<BlockOption>) -> Pending {
    Pending::ChooseBlockers {
        demands: Vec::new(),
        player: PlayerId::new(0),
        attacker: PlayerId::new(1),
        blockers: candidates,
        capacity: Vec::new(),
        obeying: Vec::new(),
        bounds: Vec::new(),
    }
}

fn asking(pending: Pending) -> crate::Duel {
    crate::Duel {
        interaction: Some(baylee_client_core::interaction::Interaction::new(
            pending,
            PlayerId::new(0),
        )),
        ..Default::default()
    }
}

/// Presses `key` at the real keyboard system and hands back what was sent.
fn press(duel: crate::Duel, key: KeyCode) -> Vec<PlayerAction> {
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<crate::table::CameraRig>()
        .init_resource::<crate::settings::ClientSettings>()
        .add_message::<KeyboardInput>()
        .insert_resource(duel)
        .add_systems(Update, keyboard);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    app.world().resource::<crate::Duel>().outbox().to_vec()
}

#[test]
fn undo_uses_the_layouts_z_but_never_takes_it_from_a_search_field() {
    use bevy::input::keyboard::Key;
    for typing in [true, false] {
        let id = ObjectId::new(1, 0);
        let mut duel = asking(attackers(vec![id]));
        duel.interaction.as_mut().expect("attack").toggle(id);
        if typing {
            duel.browser.open();
            duel.browser.start_typing();
            assert!(duel.browser.is_typing());
        }
        let mut physical = ButtonInput::default();
        physical.press(if cfg!(target_os = "macos") {
            KeyCode::SuperLeft
        } else {
            KeyCode::ControlLeft
        });
        // QWERTZ: Z is the position labelled Y on a US keyboard.
        physical.press(KeyCode::KeyY);
        let mut logical = ButtonInput::default();
        logical.press(Key::Character("z".into()));
        let mut app = App::new();
        app.insert_resource(physical)
            .insert_resource(logical)
            .init_resource::<crate::prefs::Prefs>()
            .init_resource::<crate::table::CameraRig>()
            .init_resource::<crate::settings::ClientSettings>()
            .add_message::<KeyboardInput>()
            .insert_resource(duel)
            .add_systems(Update, keyboard);
        app.update();
        let after = app.world().resource::<crate::Duel>();
        assert_eq!(
            after
                .interaction
                .as_ref()
                .expect("still editing")
                .declared(),
            usize::from(typing)
        );
        assert!(after.outbox().is_empty());
    }
}

/// The precondition every test below rests on, asserted once: the standard
/// keymap is the one where `Space` confirms and `O` declares nothing.
///
/// Without it a test that pressed the wrong key would pass by sending
/// nothing, which is the outcome three of these four are written to see.
#[test]
fn space_confirms_and_o_declines_in_the_standard_map() {
    use baylee_client_core::prefs::Action;

    let prefs = crate::prefs::Prefs::default();
    for (key, action) in [
        (KeyCode::Space, Action::Confirm),
        (KeyCode::KeyO, Action::CombatNone),
    ] {
        let mut probe = ButtonInput::<KeyCode>::default();
        probe.press(key);
        assert!(
            crate::keys::Fired::of(&probe, prefs.keymap()).has(action),
            "{key:?} is {action:?} in the standard map"
        );
    }
}

/// The defect: the confirm key does not spend an attack step.
///
/// Fails against the old code with `[DeclareAttackers { attackers: [] }]`,
/// which is exactly the frame the report describes — the step answered, the
/// creature still untapped, the player none the wiser.
#[test]
fn the_confirm_key_does_not_declare_an_empty_attack() {
    assert_eq!(
        press(asking(attackers(vec![obj(3)])), KeyCode::Space),
        Vec::<PlayerAction>::new(),
        "a creature that could attack must not be skipped by the pass key"
    );
}

/// The same defect on the other side of combat, where it costs a block.
#[test]
fn the_confirm_key_does_not_declare_an_empty_block() {
    let option = BlockOption {
        blocker: obj(3),
        attackers: vec![obj(9)],
    };
    assert_eq!(
        press(asking(blockers(vec![option])), KeyCode::Space),
        Vec::<PlayerAction>::new(),
        "a creature that could block must not be skipped by the pass key"
    );
}

/// The half that would be lost by over-refusing: once something is declared,
/// the confirm key is what sends it.
///
/// This is the test that stops the guard from being written as "the confirm
/// key never commits combat", which would take the answer away from the
/// button the prompt bar draws.
#[test]
fn the_confirm_key_sends_a_declaration_that_stands() {
    let mut duel = asking(attackers(vec![obj(3)]));
    assert!(
        duel.interaction
            .as_mut()
            .is_some_and(|i| i.declare_attacker(obj(3), Defender::Player(PlayerId::new(1)))),
        "the candidate the question offered is declarable"
    );
    assert_eq!(
        press(duel, KeyCode::Space),
        vec![PlayerAction::DeclareAttackers {
            attackers: vec![(obj(3), Defender::Player(PlayerId::new(1)))],
        }],
        "the declaration standing is what the confirm key sends"
    );
}

/// Declining is still a real answer, and `O` is still how it is given.
///
/// `declare_nothing` reaches [`Interaction::confirm`] directly rather than
/// through the guard, and this is what says so: the empty declaration the
/// confirm key is refused is the very action this key exists to send.
#[test]
fn the_decline_key_still_declares_no_attackers() {
    assert_eq!(
        press(asking(attackers(vec![obj(3)])), KeyCode::KeyO),
        vec![PlayerAction::DeclareAttackers { attackers: vec![] }],
        "`O` is the answer the confirm key gave up"
    );
}

/// With nothing to declare, the confirm key walks through as it always did.
///
/// The guard is conditional on there being something to lose, and this is the
/// condition. A `ChooseAttackers` with no legal attacker is a question with
/// one possible answer — the engine asks it anyway — and refusing the key
/// there would stop a player's rhythm at a step that could never have held an
/// attack. Written down because the predicate reads more simply without this
/// clause, and simplifying it would cost exactly this.
#[test]
fn a_combat_step_with_no_candidate_still_answers_to_the_confirm_key() {
    assert_eq!(
        press(asking(attackers(vec![])), KeyCode::Space),
        vec![PlayerAction::DeclareAttackers { attackers: vec![] }],
        "nothing could attack, so nothing is lost by saying so"
    );
}

/// Five seats, this one first: three creatures of its own and a
/// planeswalker on the fourth seat's board, its attack question standing
/// as `receive_view` and `receive_choice` install it.
fn five_seats_attacking() -> crate::Duel {
    use baylee_client_core::test_support::{ViewBuilder, token};
    use baylee_core::types::TypeSet;

    let mut walker = token(350, 3, "Walker", 0, 0);
    walker.types = TypeSet::PLANESWALKER;
    let own = [(10, "Bear"), (11, "Giant"), (12, "Wolf")];
    let view = ViewBuilder::new(5)
        .with_battlefield(0, own.map(|(id, name)| token(id, 0, name, 2, 2)).to_vec())
        .with_battlefield(3, vec![walker])
        .build();
    let mut duel = crate::Duel::default();
    duel.receive_view(view);
    crate::rebuild_board(&mut duel);
    let mut defenders: Vec<Defender> = (1..=4)
        .map(|p| Defender::Player(PlayerId::new(p)))
        .collect();
    defenders.push(Defender::Planeswalker(obj(350)));
    duel.receive_choice(Pending::ChooseAttackers {
        alone: Vec::new(),
        minimum_required: None,
        player: PlayerId::new(0),
        attackers: vec![obj(10), obj(11), obj(12)],
        defenders,
        required: Vec::new(),
        limits: Vec::new(),
    });
    duel
}

/// At a table of five, every creature attacks what was pressed after it:
/// a planeswalker on another seat's board, a seat's plate on the table, a
/// seat's tab in the strip. The declaration starts aimed at the first
/// opponent in seat order, and that is no choice of the player's; until
/// 15.12.2026 each of these presses only moved the aim (the plate and the
/// tab not even that, the tab moving the camera instead), and every one of
/// these creatures attacked the first opponent.
///
/// Through the real `pointer` system and `Duel::receive_view` and
/// `receive_choice`, because the rule is in the model and the doors to it
/// are here: a plate refused, or a tab that visits, passes every model test.
#[test]
fn at_five_seats_each_creature_attacks_what_was_pressed_after_it() {
    let mut app = App::new();
    app.init_resource::<crate::prefs::Prefs>()
        .init_resource::<crate::table::CameraRig>()
        .init_resource::<crate::touch::Touched>()
        .init_resource::<crate::settings::ClientSettings>()
        .add_message::<bevy::picking::events::PointerClick>()
        .insert_resource(five_seats_attacking())
        .init_resource::<crate::input::TrayGlide>()
        .add_systems(Update, pointer);
    let mut card = |object: u32| {
        app.world_mut()
            .spawn(crate::table::CardVisual {
                object: obj(object),
                count: 1,
            })
            .id()
    };
    let (bear, giant, wolf, walker) = (card(10), card(11), card(12), card(350));
    let plate = app
        .world_mut()
        .spawn(crate::hud::PlateTab {
            player: PlayerId::new(2),
        })
        .id();
    let tab = app
        .world_mut()
        .spawn(crate::hud::PlayerTab {
            player: PlayerId::new(4),
        })
        .id();

    for pressed in [bear, walker, giant, plate, wolf, tab] {
        click(&mut app, pressed);
    }

    let duel = app.world().resource::<crate::Duel>();
    assert_eq!(
        duel.interaction
            .as_ref()
            .and_then(baylee_client_core::Interaction::confirm),
        Some(PlayerAction::DeclareAttackers {
            attackers: vec![
                (obj(10), Defender::Planeswalker(obj(350))),
                (obj(11), Defender::Player(PlayerId::new(2))),
                (obj(12), Defender::Player(PlayerId::new(4))),
            ]
        }),
        "no creature attacks the first opponent, whom nobody pressed"
    );
    assert!(
        duel.visiting.is_none(),
        "a seat's tab pressed to attack it aims there and leaves the camera home"
    );
}

/// The question re-sent with a view keeps the draft being built, the aim
/// and the creature still waiting for a defender; once the declaration is
/// sent, the same question asked again starts empty.
#[test]
fn an_attack_re_sent_keeps_its_draft_until_it_is_sent() {
    let mut duel = five_seats_attacking();
    activate_card(&mut duel, obj(10));
    activate_card(&mut duel, obj(350));
    activate_card(&mut duel, obj(11));
    let asked = duel.interaction.as_ref().unwrap().pending().clone();
    duel.receive_choice(asked.clone());
    let aimed = duel
        .interaction
        .as_mut()
        .map(|i| i.toggle_player(PlayerId::new(2)));
    assert_eq!(aimed, Some(baylee_client_core::SelectionOutcome::Added));
    let sent = duel
        .interaction
        .as_ref()
        .and_then(baylee_client_core::Interaction::confirm)
        .expect("a declaration confirms");
    assert_eq!(
        sent,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (obj(10), Defender::Planeswalker(obj(350))),
                (obj(11), Defender::Player(PlayerId::new(2))),
            ]
        },
        "the re-sent question kept both, and the second still waited for its defender"
    );
    duel.submit(sent);
    duel.receive_choice(asked);
    assert!(
        duel.interaction
            .as_ref()
            .is_some_and(|i| i.assignments().is_empty()),
        "a sent declaration is not offered again"
    );
}
