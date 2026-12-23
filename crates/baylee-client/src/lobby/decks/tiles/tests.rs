use super::*;
use crate::lobby::deck_picker::LeagueMark;
use crate::rank_art::{RankArt, table::SeatFrame};
use crate::shellkit::{ShellMetrics, TextSize, Viewport};
use baylee_account::ranked::{DeckPreview, Format, League, PreviewSource, Rank};

fn test_deck(format: Format, source: PreviewSource) -> TileLook<'static> {
    let preview = DeckPreview {
        format,
        source,
        elo: 1463,
        edit_loss: 0,
        rank: Rank {
            league: League::Gold,
            division: Some(2),
            champion_place: None,
        },
        placement_games: 10,
        changed_copies: 0,
        compared_copies: 100,
    };
    TileLook {
        name: "Verdant Horizon",
        format: format.as_str(),
        subtitle: Some(
            "A very long commander name, followed by an even longer partner name".into(),
        ),
        crowned: format == Format::Commander,
        identity: "WUBRG",
        art: Some(shelf::DeckArt {
            artist: "Example Artist".into(),
            url: "test/portrait".into(),
        }),
        banner: None,
        style: None,
        meta: "100 · SB 10".into(),
        badges: vec![
            (
                shelf::format_label(Lang::De, format.as_str()),
                tokens::ACCENT,
            ),
            ("Nicht legal".into(), tokens::GOLD),
        ],
        star: true,
        star_action: Some(Press::Decks(DecksPress::Favourite(0))),
        blurb: None,
        league: LeagueMark::from_preview(preview, Lang::De),
        rank_tier: 4,
        rank_badge: Some((
            "Stufe 4/11 · Silber".into(),
            rank_tier_ink(4),
            "Local tier".into(),
        )),
        stats_line: Some(("8 S / 12 Sp. (67%)".into(), tokens::INK)),
    }
}

fn bounds(world: &World, id: Entity) -> Rect {
    Rect::from_center_size(
        world
            .get::<bevy::ui::UiGlobalTransform>(id)
            .unwrap()
            .translation,
        world.get::<ComputedNode>(id).unwrap().size(),
    )
}

#[test]
fn shelf_keeps_the_earned_league_distinct_from_the_local_trophy_in_all_views() {
    for (view, width) in [
        (DecksView::Gallery, TILE_WIDTH),
        (DecksView::Compact, 256.0),
        (DecksView::List, 1100.0),
    ] {
        let (mut app, fonts) = crate::face::testing::layout_app();
        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(1440.0, 900.0), TextSize::M),
            language: Lang::De,
        };
        let mut commands = app.world_mut().commands();
        let buttons = [0, 1, 2, 3].map(|i| {
            parts::icon_button(
                &mut commands,
                kit,
                CUP,
                Press::Decks(DecksPress::Duplicate(i)),
            )
        });
        let more = spawn_vertical_more(
            &mut commands,
            kit,
            Lang::De,
            Press::Decks(DecksPress::Edit(0)),
        );
        let look = test_deck(Format::Commander, PreviewSource::Recorded);
        let card = tile(
            &mut commands,
            kit,
            Lang::De,
            view,
            &look,
            &buttons,
            more,
            None,
        );
        commands
            .spawn(Node {
                width: px_fixed(width),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .add_child(card);
        app.world_mut().flush();
        for _ in 0..4 {
            app.update();
        }
        let world = app.world_mut();
        let frame = world.query::<&SeatFrame>().single(world).unwrap();
        let art = RankArt::badge("gold", Some(2), true, None).unwrap();
        assert!(*frame == SeatFrame::deck(Some(art)));
        let (medal, badge) = world.query::<(Entity, &RankArt)>().single(world).unwrap();
        assert_eq!(*badge, art);
        let tile = bounds(world, card);
        let first = bounds(world, buttons[0]);
        let last = bounds(world, buttons[3]);
        assert!((first.center().y - last.center().y).abs() < 1.0, "{view:?}");
        assert!(
            tile.contains(first.min) && tile.contains(last.max),
            "{view:?}"
        );
        for expected in [
            "Gold II · 1463 Elo",
            "Stufe 4/11 · Silber",
            "Example Artist",
            "Nicht legal",
        ] {
            let id = world
                .query::<(Entity, &Text)>()
                .iter(world)
                .find_map(|(id, text)| (text.0 == expected).then_some(id))
                .expect(expected);
            let area = bounds(world, id);
            assert!(
                area.width() > 0.0 && tile.contains(area.center()),
                "{view:?} {expected}"
            );
            assert!(
                area.intersect(bounds(world, medal)).is_empty(),
                "{view:?} {expected}"
            );
            assert!(area.intersect(first).is_empty(), "{view:?} {expected}");
        }
    }
}

#[test]
fn a_late_highlander_rating_keeps_the_local_milestone_and_toolbar_in_place() {
    let (mut app, fonts) = crate::face::testing::layout_app();
    let kit = Kit {
        fonts: &fonts,
        m: ShellMetrics::of(Viewport::desktop(1440.0, 900.0), TextSize::M),
        language: Lang::De,
    };
    let mut c = app.world_mut().commands();
    let cards = [
        PreviewSource::New,
        PreviewSource::Inherited,
        PreviewSource::Recorded,
    ]
    .map(|source| {
        let mut look = test_deck(Format::Highlander, source);
        if source != PreviewSource::Recorded {
            look.art = None;
            assert!(look.league.is_none());
        }
        let action = parts::icon_button(&mut c, kit, CUP, Press::Decks(DecksPress::Duplicate(0)));
        let more = spawn_vertical_more(&mut c, kit, Lang::De, Press::Decks(DecksPress::Edit(0)));
        let card = tile_gallery(&mut c, kit, Lang::De, &look, &[action], more, None);
        c.spawn(Node {
            width: px_fixed(TILE_WIDTH),
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .add_child(card);
        (card, action)
    });
    app.world_mut().flush();
    for _ in 0..4 {
        app.update();
    }
    let world = app.world_mut();
    assert_eq!(world.query::<&RankArt>().iter(world).count(), 1);
    assert_eq!(world.query::<&SeatFrame>().iter(world).count(), 1);
    let first = bounds(world, cards[0].1);
    for (card, action) in cards {
        let panel = bounds(world, card);
        let toolbar = bounds(world, action);
        assert!(
            (first.center().y - toolbar.center().y).abs() <= 1.0,
            "{toolbar:?} {first:?}"
        );
        let label = world
            .query::<&Children>()
            .query(world)
            .iter_descendants(card)
            .find(|id| {
                world
                    .get::<Text>(*id)
                    .is_some_and(|t| t.0 == "European Highlander")
            })
            .unwrap();
        let area = bounds(world, label);
        assert!(
            panel.contains(area.min) && panel.contains(area.max),
            "{panel:?} {area:?}"
        );
        assert!(world.get::<crate::buildui::ElideText>(label).is_none());
    }
    let tiers: Vec<_> = world
        .query::<(Entity, &Text)>()
        .iter(world)
        .filter(|(_, t)| t.0 == "Stufe 4/11 · Silber")
        .map(|(id, _)| bounds(world, id))
        .collect();
    assert_eq!(tiers.len(), 3);
    assert!(
        tiers
            .iter()
            .all(|tier| (tier.min.y - tiers[0].min.y).abs() <= 1.0)
    );
}
