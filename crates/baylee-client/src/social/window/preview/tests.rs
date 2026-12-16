use super::*;

#[test]
fn adventure_names_only_promote_public_card_definitions() {
    let mut app = App::new();
    app.init_resource::<Duel>()
        .init_resource::<ChatUi>()
        .init_resource::<ChatHover>()
        .add_message::<bevy::picking::events::PointerOver>()
        .add_message::<bevy::picking::events::PointerOut>()
        .add_systems(Update, (adventure_links, hover).chain());
    let known = baylee_world_protocol::decks::expedition::CARDS.map(|name| {
        let entity = app
            .world_mut()
            .spawn((AdventureCardLink, TextSpan::new(format!("[{name}]"))))
            .id();
        (name, entity)
    });
    let unknown = app
        .world_mut()
        .spawn((
            AdventureCardLink,
            TextSpan::new("[https://example.invalid]"),
        ))
        .id();
    let first = known[0].1;
    app.insert_resource(Pinned(Some((first, Vec2::ZERO))));
    app.update();
    assert!(!app.world().resource::<ChatUi>().at_table);
    assert_eq!(
        app.world().resource::<ChatHover>().0.as_ref().unwrap().span,
        first
    );
    for (name, entity) in known {
        let link = app
            .world()
            .get::<rows::ChatCardLink>(entity)
            .unwrap_or_else(|| panic!("missing card link for {name}"));
        assert_eq!(link.card, baylee_cards::decks::by_name(name).unwrap().get());
    }
    assert!(app.world().get::<rows::ChatCardLink>(unknown).is_none());
}

#[test]
fn touching_a_link_waits_for_a_tap_and_tapping_elsewhere_dismisses_it() {
    use crate::ui_button::testing;
    use bevy::picking::pointer::{PointerAction, PointerButton, PointerId};

    let mut app = testing::app();
    app.init_resource::<Pinned>()
        .add_systems(Update, scryfall_links);
    let span = app
        .world_mut()
        .spawn((
            rows::ChatCardLink {
                card: 7,
                face: 0,
                print: None,
            },
            TextSpan::new("Lightning Bolt"),
            TextColor::default(),
            crate::ui_button::OwnTouch,
        ))
        .id();
    let outside = app.world_mut().spawn_empty().id();
    let press = PointerAction::Press(PointerButton::Primary);
    let release = PointerAction::Release(PointerButton::Primary);
    for action in [
        press,
        PointerAction::Move {
            delta: Vec2::X * 24.,
        },
        release,
        press,
    ] {
        testing::frame(&mut app, PointerId::Touch(1), Some(span), &[action]);
        assert!(app.world().resource::<Pinned>().0.is_none());
    }
    testing::frame(&mut app, PointerId::Touch(1), Some(span), &[release]);
    assert_eq!(app.world().resource::<Pinned>().0.map(|p| p.0), Some(span));
    for action in [press, release] {
        testing::frame(&mut app, PointerId::Touch(1), Some(outside), &[action]);
    }
    assert!(app.world().resource::<Pinned>().0.is_none());
}

#[test]
fn a_removed_chat_link_dismisses_its_preview() {
    let mut app = App::new();
    app.init_resource::<Duel>()
        .init_resource::<ChatHover>()
        .add_message::<bevy::picking::events::PointerOver>()
        .add_message::<bevy::picking::events::PointerOut>()
        .add_systems(Update, hover);
    let span = app
        .world_mut()
        .spawn(rows::ChatCardLink {
            card: 7,
            face: 0,
            print: None,
        })
        .id();
    app.world_mut().resource_mut::<ChatHover>().0 = Some(Request {
        span,
        identity: CardIdentity {
            index: baylee_core::ids::CardIndex::new(7),
            print: baylee_core::ids::PrintRef::new(0),
            face: 0,
        },
        at: Vec2::ZERO,
    });
    app.update();
    assert!(app.world().resource::<ChatHover>().0.is_some());
    app.world_mut().entity_mut(span).despawn();
    app.update();
    assert!(
        app.world().resource::<ChatHover>().0.is_none(),
        "a remounted/removed chat row left its preview behind"
    );
}

#[test]
fn a_chat_link_for_a_compiled_card_not_yet_on_the_table_still_previews_its_text_face() {
    let duel = Duel::default();
    let known = rows::ChatCardLink {
        card: 0,
        face: 0,
        print: None,
    };
    assert_eq!(
        identity(&duel, None, Lang::En, &known),
        Some(CardIdentity {
            index: baylee_core::ids::CardIndex::new(0),
            print: baylee_core::ids::PrintRef::new(u16::MAX),
            face: 0,
        })
    );
    let unknown = rows::ChatCardLink {
        card: u32::MAX,
        face: 0,
        print: None,
    };
    assert_eq!(identity(&duel, None, Lang::En, &unknown), None);
}
