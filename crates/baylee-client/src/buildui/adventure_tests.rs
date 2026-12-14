//! Exercise the actual builder controls with a scoped Adventure inventory.
use super::*;
use crate::shellkit::{ShellMetrics, TextSize, Viewport};
use baylee_client_core::deckbuilder::PoolCard;

#[test]
fn adventure_shows_owned_copies_and_only_its_supported_controls() {
    let mut world = World::new();
    let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
    let card = |index, name: &str| PoolCard {
        index,
        name: name.into(),
        english_name: name.into(),
        coverage: Coverage::Implemented,
        basic_land: true,
        ..PoolCard::default()
    };
    let deck = DeckBuilder::for_adventure(
        "Campaign",
        [(card(0, "One"), 60, 60), (card(1, "Two"), 24, 0)],
        60..=80,
    )
    .unwrap();
    state.lobby.open_scoped_builder(deck);
    let kit = Kit {
        fonts: &UiFonts::default(),
        m: ShellMetrics::of(Viewport::desktop(1600.0, 900.0), TextSize::M),
        language: Lang::En,
    };
    let env = Env {
        kit,
        state: &state,
        prefs: &baylee_client_core::prefs::Preferences::default(),
        scrolled: &Scrolled::default(),
        layout: Layout::Columns,
        save_keys: None,
    };
    let mut commands = world.commands();
    let root = commands.spawn(Node::default()).id();
    header::draw(&mut commands, root, &env);
    pool::toolbar(&mut commands, root, &env);
    deck::head(&mut commands, root, &env);
    deck::foot(&mut commands, root, &env);
    for slot in 0..2 {
        rows::pool_row_at(&mut commands, kit, &state, None, slot, slot, 0.0, 72.0).unwrap();
    }
    world.flush();
    let ids: Vec<_> = world.query::<&Stop>().iter(&world).map(|s| s.id).collect();
    for id in ["back", "save", "search", "gear", "tabs", "check"] {
        assert!(ids.contains(&id), "missing {id}");
    }
    for id in [
        "commander",
        "hide-side",
        "assist",
        "import",
        "export",
        "history",
        "title",
        "appearance",
        "delete",
    ] {
        assert!(!ids.contains(&id), "unexpected {id}");
    }
    for text in ["60/60", "0/24", "60 / 60–80"] {
        assert!(
            world.query::<&Text>().iter(&world).any(|t| t.0 == text),
            "{text}"
        );
    }
    let mut actions = world.query::<(&Press, Has<controls::Disabled>)>();
    for (action, disabled) in actions.iter(&world) {
        match action {
            Press::Build(BuildPress::AddFromPool(slot, false)) => {
                assert_eq!(disabled, *slot == 0);
            }
            Press::Build(BuildPress::SetTab(DeckTab::Side)) => panic!("unexpected sideboard"),
            Press::Build(BuildPress::SaveDeck) => assert!(!disabled),
            _ => {}
        }
    }
}
