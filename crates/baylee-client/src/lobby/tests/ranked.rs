//! Regression coverage for retained public standings and validated result notifications.
mod picker;

use super::{headless, press, presses, settle, sized};
use crate::shellkit::focus::Stop;
use crate::{
    lobby::ranked_profile::OpenProfile,
    lobby::{Hub, LobbyState, Press, ranked::Action},
};
use baylee_account::ranked as api;
use bevy::prelude::*;

fn rank(league: api::League) -> api::Rank {
    api::Rank {
        league,
        division: None,
        champion_place: None,
    }
}

fn standings() -> api::Response {
    let entries = (1..=30u8)
        .map(|n| api::Row {
            account: [n; 16],
            name: Some(format!("Player {n:02}")),
            tag: Some(u32::from(n)),
            standing: api::Standing {
                format: api::Format::Standard,
                track: api::Track::Player,
                deck: None,
                elo: 1370 + i32::from(n),
                games: 5,
                wins: 3,
                losses: 2,
                draws: 0,
                placement_games: 5,
                career: api::Record {
                    games: 5,
                    wins: 3,
                    losses: 2,
                    draws: 0,
                },
                rank: rank(api::League::Unranked),
            },
            ai: None,
        })
        .collect();
    api::Response::Board {
        season: api::Season {
            id: [7; 16],
            name: "Solstice".into(),
            starts: 1,
            ends: None,
        },
        entries,
        next: None,
    }
}

#[test]
fn public_rows_keep_entities_and_scroll_region_on_a_same_page_refresh() {
    let mut app = headless();
    sized(&mut app, 1440.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.hub = Hub::Ranked;
        state.ranked_net.board = Some(standings());
    }
    settle(&mut app);
    let controls = presses(&mut app);
    assert!(controls.contains(&Press::Ranked(Action::Back)));
    assert!(!controls.contains(&Press::Ranked(Action::Join)));
    let row_entities = |app: &mut App| {
        let mut query = app
            .world_mut()
            .query_filtered::<Entity, With<OpenProfile>>();
        let mut rows: Vec<_> = query.iter(app.world()).collect();
        rows.sort();
        rows
    };
    let before = row_entities(&mut app);
    assert_eq!(before.len(), 30);
    let list = |app: &mut App| {
        let mut query = app
            .world_mut()
            .query::<(Entity, &crate::lobby::Scrollable)>();
        query
            .iter(app.world())
            .find(|(_, s)| s.0 == crate::lobby::List::Ranked)
            .unwrap()
            .0
    };
    let scroller = list(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let work = &mut state.bypass_change_detection().ranked_net;
        work.board_busy = true;
        work.revision += 1;
    }
    app.update();
    assert_eq!(row_entities(&mut app), before);
    assert_eq!(list(&mut app), scroller);
    // The home lobby still receives feed/status changes during ranked play.
    // Its shell may rebuild; the actual board, focusable rows and bar stay put.
    app.world_mut().resource_mut::<LobbyState>().set_changed();
    app.update();
    assert_eq!(row_entities(&mut app), before);
    assert_eq!(list(&mut app), scroller);
}

/// The Play screen's ranked tile unfolds nothing in the lobby: it opens the
/// Ranked page, where the desk stands beside the public ladder, and Back
/// returns to Play.
#[test]
fn the_ranked_tile_opens_a_page_with_the_desk_beside_the_public_ladder() {
    use super::{press_target, stocked, tap_control};
    use crate::lobby::{orders, play::PlayPress};

    let mut app = headless();
    sized(&mut app, 1440.0);
    stocked(&mut app);
    settle(&mut app);
    let open = Press::Ranked(Action::Open);
    let create = Press::Play(PlayPress::CreateTable);
    let tile = press_target(&mut app, open);
    assert_eq!(
        app.world().get::<Stop>(tile),
        Some(&Stop::new(orders::PLAY.name, "ranked"))
    );
    let lobby = presses(&mut app);
    assert!(lobby.contains(&create));
    assert!(
        !lobby.iter().any(|p| matches!(
            p,
            Press::Ranked(Action::Format(_) | Action::Join | Action::ToggleDecks)
        )),
        "the queue stands on the Ranked page, not in the tile: {lobby:?}"
    );
    let mut artwork = app.world_mut().query::<&crate::challenge_art::Scene>();
    assert!(
        artwork
            .iter(app.world())
            .any(|scene| matches!(scene, crate::challenge_art::Scene::Ranked))
    );
    tap_control(&mut app, "open the Ranked page", |p| *p == open);
    assert_eq!(app.world().resource::<LobbyState>().hub, Hub::Ranked);
    let actions = presses(&mut app);
    // A gateway-only account reads the ladder; the search needs Central.
    assert!(!actions.contains(&Press::Ranked(Action::Join)));
    assert!(actions.contains(&Press::Ranked(Action::Refresh)));
    tap_control(&mut app, "return to Play", |p| {
        *p == Press::Ranked(Action::Back)
    });
    assert_eq!(app.world().resource::<LobbyState>().hub, Hub::Play);
    let tile = press_target(&mut app, open);
    assert_eq!(
        app.world().get::<Stop>(tile).map(|stop| stop.id),
        Some("ranked")
    );
}

#[test]
fn ranked_desk_scrolls_and_wears_an_only_when_needed_scrollbar() {
    use crate::lobby::{List, Scrollable, Scrolled, scrollbars::OnlyWhenNeeded};
    use crate::shellkit::surfaces::SheetScroller;
    use bevy::input::mouse::MouseScrollUnit;
    use bevy::picking::pointer::{Location, PointerId};
    use bevy::ui_widgets::Scrollbar;

    let mut app = headless();
    sized(&mut app, 1280.0);
    app.world_mut().resource_mut::<LobbyState>().hub = Hub::Ranked;
    settle(&mut app);

    let (desk_scroller, node, has_sheet_scroller, has_scroll_pos) = app
        .world_mut()
        .query::<(
            Entity,
            &Scrollable,
            &Node,
            Has<SheetScroller>,
            Has<ScrollPosition>,
        )>()
        .iter(app.world())
        .find(|(_, s, ..)| s.0 == List::RankedDesk)
        .map(|(e, _, n, sheet, pos)| (e, n.clone(), sheet, pos))
        .expect("wide Ranked desk owns a Scrollable(List::RankedDesk) viewport");
    assert_eq!(node.overflow.y, OverflowAxis::Scroll);
    assert!(
        has_sheet_scroller,
        "desk viewport accepts sheet scroll events"
    );
    assert!(has_scroll_pos, "desk viewport carries ScrollPosition");

    let (track_entity, is_only_when_needed) = app
        .world_mut()
        .query::<(Entity, &Scrollbar, Has<OnlyWhenNeeded>)>()
        .iter(app.world())
        .find(|(_, bar, _)| bar.target == desk_scroller)
        .map(|(e, _, own)| (e, own))
        .expect("Ranked desk has a scrollbar targeting its scroller");
    assert!(is_only_when_needed);

    // Simulate 1280x720 overflow (506 px viewport, 720 px content): scrollbar
    // appears and mouse-wheel scrolling moves the desk and persists in Scrolled.
    app.world_mut()
        .entity_mut(desk_scroller)
        .insert(ComputedNode {
            size: Vec2::new(360.0, 506.0),
            content_size: Vec2::new(360.0, 720.0),
            inverse_scale_factor: 1.0,
            ..default()
        });
    app.update();
    assert_eq!(
        app.world().get::<Node>(track_entity).unwrap().display,
        Display::Flex,
        "overflowing Ranked desk reveals its scrollbar"
    );

    let pointer = bevy::picking::events::Pointer::new(
        PointerId::Mouse,
        Location {
            target: bevy::camera::NormalizedRenderTarget::Window(
                bevy::window::WindowRef::Primary
                    .normalize(Some(Entity::PLACEHOLDER))
                    .expect("window ref"),
            ),
            position: Vec2::new(220.0, 400.0),
        },
    );
    app.world_mut().write_message(PointerScroll {
        entity: desk_scroller,
        pointer,
        unit: MouseScrollUnit::Line,
        x: 0.0,
        y: -5.0,
        hit: bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
        phase: bevy::input::touch::TouchPhase::Moved,
    });
    app.update();
    let offset = app.world().get::<ScrollPosition>(desk_scroller).unwrap().y;
    assert!(
        offset > 0.0,
        "wheel scroll moves the Ranked desk ({offset})"
    );
    assert!(
        (app.world().resource::<Scrolled>().get(List::RankedDesk) - offset).abs() < 0.01,
        "Ranked desk scroll offset persists across rebuilds"
    );
}

#[test]
fn direct_league_icon_buttons_are_visible_and_escape_returns_to_previous_hub() {
    use super::front_keys::press_key;
    use super::{stocked, tap_control};
    use bevy::input::keyboard::Key;

    let mut app = headless();
    sized(&mut app, 1440.0);
    stocked(&mut app);
    settle(&mut app);

    tap_control(&mut app, "open Ranked", |p| {
        *p == Press::Ranked(Action::Open)
    });
    assert_eq!(app.world().resource::<LobbyState>().hub, Hub::Ranked);

    // Every league is directly selectable as an icon button with no dropdown toggle.
    let controls = presses(&mut app);
    assert!(
        controls.contains(&Press::Ranked(Action::League(api::League::Bronze))),
        "direct league icon buttons are visible immediately without a dropdown"
    );
    assert!(
        controls.contains(&Press::Ranked(Action::League(api::League::Gold))),
        "Gold league icon button is visible immediately"
    );

    tap_control(&mut app, "select Bronze directly", |p| {
        *p == Press::Ranked(Action::League(api::League::Bronze))
    });
    assert_eq!(app.world().resource::<LobbyState>().hub, Hub::Ranked);

    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    assert_eq!(
        app.world().resource::<LobbyState>().hub,
        Hub::Play,
        "Escape leaves Ranked back to Play like Back"
    );
}

#[test]
fn ranked_leaderboard_omits_unranked_tab_and_wears_slim_scrollbar() {
    use super::stocked;
    use crate::lobby::{List, Scrollable, scrollbars};
    use bevy::ui_widgets::Scrollbar;

    let mut app = headless();
    sized(&mut app, 1440.0);
    stocked(&mut app);
    settle(&mut app);

    press(&mut app, Press::Ranked(Action::Open));
    settle(&mut app);
    let controls = presses(&mut app);
    assert!(
        !controls.contains(&Press::Ranked(Action::League(api::League::Unranked))),
        "League::Unranked must not appear as a selectable leaderboard tab"
    );
    for placed in api::League::PLACED {
        assert!(
            controls.contains(&Press::Ranked(Action::League(placed))),
            "{placed:?} league tab missing"
        );
    }

    let board_scroller = app
        .world_mut()
        .query::<(Entity, &Scrollable)>()
        .iter(app.world())
        .find(|(_, s)| s.0 == List::Ranked)
        .map(|(e, _)| e)
        .expect("Ranked board owns a Scrollable(List::Ranked) viewport");
    let bar_width = app
        .world_mut()
        .query::<(&Scrollbar, &Node)>()
        .iter(app.world())
        .find(|(bar, _)| bar.target == board_scroller)
        .map(|(_, node)| node.width)
        .expect("Ranked board has a scrollbar targeting its scroller");
    assert_eq!(bar_width, Val::Px(scrollbars::slim_width(false)));
    assert!(scrollbars::slim_width(false) < scrollbars::bar_width(false));
}

#[test]
fn ranked_leaderboard_highlights_signed_in_players_own_row_with_you_badge() {
    use crate::lobby::central;
    use crate::lobby::ranked::aura::RankedAura;
    use crate::lobby::ranked::board::SelfBoardRow;
    use baylee_client_core::i18n::{Lang, Phrase};

    let mut app = headless();
    sized(&mut app, 1440.0);
    let (mut handle, _jobs) = central::Handle::queued_for_test();
    handle.public_id = Some([12; 16]);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        central::enable(&mut state);
        if let Some(account) = state.central.as_mut() {
            account.handle = Some(handle);
            account.profile_handle = Some("Player 12#12".into());
        }
        state.lobby.set_lang(Lang::De);
        state.hub = Hub::Ranked;
        state.ranked_net.board = Some(standings());
    }
    settle(&mut app);

    let self_rows: Vec<(Entity, bool)> = app
        .world_mut()
        .query_filtered::<(Entity, Has<RankedAura>), With<SelfBoardRow>>()
        .iter(app.world())
        .collect();
    assert_eq!(
        self_rows.len(),
        1,
        "exactly one row should be marked as self"
    );
    assert!(self_rows[0].1, "self row should wear RankedAura");
    let self_entity = self_rows[0].0;

    let has_du_badge = app
        .world_mut()
        .query::<(Entity, &Text)>()
        .iter(app.world())
        .any(|(e, t)| {
            if t.0 != Phrase::You.text(Lang::De) {
                return false;
            }
            let mut cur = e;
            while let Some(parent) = app.world().get::<ChildOf>(cur) {
                if parent.parent() == self_entity {
                    return true;
                }
                cur = parent.parent();
            }
            false
        });
    assert!(has_du_badge, "self row must display the You/Du badge");
}

#[test]
fn ranked_smart_init_resolves_self_or_highest_populated_and_respects_manual_pick() {
    use crate::lobby::central;
    use crate::lobby::ranked_profile::{Book, Profile};

    // Case 1: Signed-in Ranked player (async book load: initially unloaded -> highest probe,
    // then Book loads Gold II -> FindSelf + ResolvedBoard lands on Gold II + SelfBoardRow).
    let mut app = headless();
    sized(&mut app, 1440.0);
    super::stocked(&mut app);
    let (mut handle, _jobs) = central::Handle::queued_for_test();
    let self_id = [42; 16];
    handle.public_id = Some(self_id);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        central::enable(&mut state);
        if let Some(account) = state.central.as_mut() {
            account.handle = Some(handle);
            account.profile_handle = Some("Hero#0042".into());
        }
    }
    settle(&mut app);
    press(&mut app, Press::Ranked(Action::Open));
    app.update();
    assert_eq!(
        app.world().resource::<LobbyState>().ranked.league,
        api::League::Champion,
        "before Book resolves, Ranked initializes cleanly on Champion while probing top populated"
    );

    // Populate Book asynchronously with Gold II standing.
    let season = api::Season {
        id: [7; 16],
        name: "Solstice".into(),
        starts: 1,
        ends: None,
    };
    let own_standing = api::Standing {
        format: api::Format::Standard,
        track: api::Track::Player,
        deck: None,
        elo: 1620,
        games: 12,
        wins: 8,
        losses: 4,
        draws: 0,
        placement_games: 10,
        career: api::Record::default(),
        rank: api::Rank {
            league: api::League::Gold,
            division: Some(2),
            champion_place: None,
        },
    };
    app.world_mut().resource_mut::<Book>().seed_own_for_test(
        "Hero#0042",
        Profile {
            account: self_id,
            season: season.clone(),
            formats: vec![own_standing],
            awards: Vec::new(),
            ai: None,
        },
    );
    app.update();
    {
        let state = app.world().resource::<LobbyState>();
        assert_eq!(state.ranked.league, api::League::Gold);
        assert_eq!(state.ranked.division, Some(2));
    }

    // Manual league selection overrides any late ResolvedBoard landing.
    press(&mut app, Press::Ranked(Action::League(api::League::Bronze)));
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.ranked_net.board_resolved =
            Some(crate::lobby::ranked::native::public::ResolvedBoard {
                season: None,
                format: api::Format::Standard,
                track: api::Track::Player,
                players: api::ai::BoardPlayers::Everyone,
                league: api::League::Gold,
                division: Some(2),
                pages: Vec::new(),
                found_self: true,
                explicit_jump: false,
                response_season: Some(season),
            });
    }
    app.update();
    assert_eq!(
        app.world().resource::<LobbyState>().ranked.league,
        api::League::Bronze,
        "manual tab click must never be clobbered by late smart resolution"
    );
}

#[test]
fn ranked_follows_a_corrected_cached_standing_until_the_player_picks_a_league() {
    use crate::lobby::central;
    use crate::lobby::ranked_profile::{Book, Profile};

    let mut app = headless();
    sized(&mut app, 1440.0);
    super::stocked(&mut app);
    let (mut handle, _jobs) = central::Handle::queued_for_test();
    let account = [42; 16];
    handle.public_id = Some(account);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        central::enable(&mut state);
        let central = state.central.as_mut().unwrap();
        central.handle = Some(handle);
        central.profile_handle = Some("Hero#0042".into());
    }
    settle(&mut app);

    let api::Response::Board {
        season, entries, ..
    } = standings()
    else {
        unreachable!();
    };
    let update = |app: &mut App, league, division| {
        let mut standing = entries[0].standing.clone();
        standing.rank = api::Rank {
            division: Some(division),
            ..rank(league)
        };
        let profile = Profile {
            account,
            season: season.clone(),
            formats: vec![standing],
            awards: Vec::new(),
            ai: None,
        };
        app.world_mut()
            .resource_mut::<Book>()
            .seed_own_for_test("Hero#0042", profile);
    };
    let selection = |app: &App| {
        let ui = &app.world().resource::<LobbyState>().ranked;
        (ui.league, ui.division)
    };

    // The previous profile remains available while Central settles a game.
    update(&mut app, api::League::Gold, 2);
    press(&mut app, Press::Ranked(Action::Open));
    app.update();
    assert_eq!(selection(&app), (api::League::Gold, Some(2)));
    update(&mut app, api::League::Silver, 1);
    app.update();
    assert_eq!(selection(&app), (api::League::Silver, Some(1)));
    update(&mut app, api::League::Silver, 2);
    app.update();
    assert_eq!(selection(&app), (api::League::Silver, Some(2)));

    press(&mut app, Press::Ranked(Action::League(api::League::Bronze)));
    update(&mut app, api::League::Gold, 3);
    app.update();
    assert_eq!(selection(&app), (api::League::Bronze, None));
}

#[test]
fn ranked_header_and_single_row_league_division_bar_omit_text_reload_and_league_label() {
    use super::{stocked, tap_control};
    use crate::hud::glyph;
    use crate::lobby::hint::HoverHint;
    use crate::lobby::ranked::draw::RefreshIcon;
    use baylee_client_core::i18n::{Lang, Phrase};

    let mut app = headless();
    sized(&mut app, 1440.0);
    stocked(&mut app);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .set_lang(Lang::De);
    settle(&mut app);

    press(&mut app, Press::Ranked(Action::Open));
    settle(&mut app);
    tap_control(&mut app, "select Gold league", |p| {
        *p == Press::Ranked(Action::League(api::League::Gold))
    });

    // 1. Icon-only Refresh button: wears RefreshIcon + HoverHint, has NO "Neu laden" text child.
    let refresh_btn = app
        .world_mut()
        .query::<(Entity, &Press, Option<&HoverHint>)>()
        .iter(app.world())
        .find(|(_, p, _)| **p == Press::Ranked(Action::Refresh))
        .map(|(e, _, hint)| (e, hint.map(|h| h.0.clone())))
        .expect("icon-only Refresh button exists");
    assert_eq!(
        refresh_btn.1.as_deref(),
        Some(Phrase::Refresh.text(Lang::De)),
        "icon-only Refresh button must provide a HoverHint tooltip"
    );
    let has_refresh_icon = app
        .world_mut()
        .query_filtered::<&Text, With<RefreshIcon>>()
        .iter(app.world())
        .any(|t| t.0 == glyph::REFRESH.to_string());
    assert!(
        has_refresh_icon,
        "Refresh button must render glyph::REFRESH with RefreshIcon"
    );

    let all_texts: Vec<String> = app
        .world_mut()
        .query::<&Text>()
        .iter(app.world())
        .map(|t| t.0.clone())
        .collect();
    assert!(
        !all_texts
            .iter()
            .any(|t| t == Phrase::Refresh.text(Lang::De)),
        "Refresh button must be icon-only without visible 'Neu laden' text"
    );
    assert!(
        !all_texts.iter().any(|t| t.starts_with("Liga:")),
        "'Liga: Gold' text label must be removed completely"
    );
    assert!(
        !all_texts
            .iter()
            .any(|t| t == Phrase::RankedAllDivisions.text(Lang::De)),
        "All Divisions control must be icon-only with tooltip, not wide text"
    );

    // 2. Divisions IV..=I + icon-only All Divisions button (glyph::VIEW_GRID + HoverHint).
    let controls = presses(&mut app);
    for div in 1..=4 {
        assert!(
            controls.contains(&Press::Ranked(Action::Division(Some(div)))),
            "Gold division {div} pill must be visible"
        );
    }
    let all_div_hint = app
        .world_mut()
        .query::<(&Press, Option<&HoverHint>)>()
        .iter(app.world())
        .find(|(p, _)| **p == Press::Ranked(Action::Division(None)))
        .and_then(|(_, h)| h.map(|hint| hint.0.clone()));
    assert_eq!(
        all_div_hint.as_deref(),
        Some(Phrase::RankedAllDivisions.text(Lang::De)),
        "icon-only All Divisions button carries HoverHint tooltip"
    );
    assert!(
        all_texts.iter().any(|t| t == &glyph::VIEW_GRID.to_string()),
        "All Divisions button renders glyph::VIEW_GRID"
    );

    // Clicking Refresh bumps refresh_spin for crisp spin animation.
    let before_spin = app.world().resource::<LobbyState>().ranked.refresh_spin;
    press(&mut app, Press::Ranked(Action::Refresh));
    assert_eq!(
        app.world().resource::<LobbyState>().ranked.refresh_spin,
        before_spin + 1
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn ranked_scroll_edges_fade_cleanly_for_top_middle_bottom_and_fitting_lists() {
    use crate::lobby::ranked::draw::ScrollEdge;
    use crate::lobby::{List, Scrollable};

    let mut app = headless();
    sized(&mut app, 1440.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.hub = Hub::Ranked;
        state.ranked_net.board = Some(standings());
    }
    settle(&mut app);

    let list_entity = app
        .world_mut()
        .query::<(Entity, &Scrollable)>()
        .iter(app.world())
        .find(|(_, s)| s.0 == List::Ranked)
        .map(|(e, _)| e)
        .expect("Ranked scroll list exists");

    let edge_pickables: Vec<(bool, Pickable)> = app
        .world_mut()
        .query::<(&ScrollEdge, &Pickable)>()
        .iter(app.world())
        .map(|(edge, pick)| (edge.top, *pick))
        .collect();
    assert_eq!(
        edge_pickables.len(),
        2,
        "top and bottom ScrollEdge overlays exist"
    );
    for (_, pick) in edge_pickables {
        assert_eq!(
            pick,
            Pickable::IGNORE,
            "scroll edge overlays must never block input"
        );
    }

    let read_edges = |app: &mut App| {
        let mut top = (Visibility::Hidden, 0.0_f32);
        let mut bottom = (Visibility::Hidden, 0.0_f32);
        for (edge, vis) in app
            .world_mut()
            .query::<(&ScrollEdge, &Visibility)>()
            .iter(app.world())
        {
            if edge.top {
                top = (*vis, edge.opacity());
            } else {
                bottom = (*vis, edge.opacity());
            }
        }
        (top, bottom)
    };

    // Case 1: Fitting list (no overflow) -> both hidden.
    app.world_mut().entity_mut(list_entity).insert((
        ComputedNode {
            size: Vec2::new(720.0, 500.0),
            content_size: Vec2::new(720.0, 420.0),
            inverse_scale_factor: 1.0,
            ..default()
        },
        ScrollPosition(Vec2::ZERO),
    ));
    app.update();
    let (top, bottom) = read_edges(&mut app);
    assert_eq!(top.0, Visibility::Hidden);
    assert_eq!(bottom.0, Visibility::Hidden);

    // Case 2: Overflowing list at scroll.y = 0 -> smooth ease reveals bottom while top stays hidden.
    // The ease advances by the frame's time, so the frame is given one: a
    // real clock's frame can be a fraction of a millisecond on a fast
    // machine, which left the bottom under 0.05 (CI, 04.12.2026).
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(50),
    ));
    app.world_mut().entity_mut(list_entity).insert((
        ComputedNode {
            size: Vec2::new(720.0, 400.0),
            content_size: Vec2::new(720.0, 900.0),
            inverse_scale_factor: 1.0,
            ..default()
        },
        ScrollPosition(Vec2::ZERO),
    ));
    app.update();
    let (top, bottom) = read_edges(&mut app);
    assert_eq!(top.0, Visibility::Hidden);
    assert_eq!(bottom.0, Visibility::Inherited);
    assert!(
        bottom.1 > 0.05 && bottom.1 < 0.9,
        "bottom indicator fades in, eased, when rows extend below: {}",
        bottom.1
    );

    // Enable reduce_motion so subsequent positions settle deterministically in one tick.
    app.world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .reduce_motion = true;
    app.update();
    let (top, bottom) = read_edges(&mut app);
    assert_eq!(top.0, Visibility::Hidden);
    assert_eq!(bottom.0, Visibility::Inherited);
    assert!(bottom.1 > 0.9);

    // Case 3: Scrolled into the middle -> both top & bottom visible.
    app.world_mut()
        .get_mut::<ScrollPosition>(list_entity)
        .unwrap()
        .y = 200.0;
    app.update();
    let (top, bottom) = read_edges(&mut app);
    assert_eq!(top.0, Visibility::Inherited);
    assert_eq!(bottom.0, Visibility::Inherited);
    assert!(top.1 > 0.9 && bottom.1 > 0.9);

    // Case 4: Scrolled to the bottom (max_y = 500) -> top visible, bottom hidden.
    app.world_mut()
        .get_mut::<ScrollPosition>(list_entity)
        .unwrap()
        .y = 500.0;
    app.update();
    let (top, bottom) = read_edges(&mut app);
    assert_eq!(top.0, Visibility::Inherited);
    assert_eq!(bottom.0, Visibility::Hidden);
}

#[test]
#[allow(clippy::too_many_lines)]
fn ranked_pagination_omits_season_dropdown_and_offers_qol_page_jumps_and_jump_to_self() {
    use crate::lobby::central;
    use crate::lobby::ranked_profile::{Book, Profile};
    use baylee_client_core::i18n::{Lang, Phrase};

    let mut app = headless();
    sized(&mut app, 1440.0);
    let (mut handle, _jobs) = central::Handle::queued_for_test();
    let self_id = [99; 16];
    handle.public_id = Some(self_id);
    let cursor2 = api::Cursor {
        elo: 1500,
        account: [20; 16],
        deck: None,
    };
    let season = api::Season {
        id: [7; 16],
        name: "Solstice".into(),
        starts: 1,
        ends: None,
    };
    let own_standing = api::Standing {
        format: api::Format::Standard,
        track: api::Track::Player,
        deck: None,
        elo: 1620,
        games: 10,
        wins: 6,
        losses: 4,
        draws: 0,
        placement_games: 10,
        career: api::Record::default(),
        rank: api::Rank {
            league: api::League::Gold,
            division: Some(2),
            champion_place: None,
        },
    };
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        central::enable(&mut state);
        if let Some(account) = state.central.as_mut() {
            account.handle = Some(handle);
            account.profile_handle = Some("Hero#0099".into());
        }
        state.lobby.set_lang(Lang::De);
        state.hub = Hub::Ranked;
        state.ranked.league = api::League::Bronze;
        let api::Response::Board { entries, .. } = standings() else {
            unreachable!()
        };
        state.ranked_net.board = Some(api::Response::Board {
            season: season.clone(),
            entries,
            next: Some(cursor2),
        });
        state.ranked_net.revision += 1;
    }
    settle(&mut app);
    app.world_mut().resource_mut::<Book>().seed_own_for_test(
        "Hero#0099",
        Profile {
            account: self_id,
            season,
            formats: vec![own_standing],
            awards: Vec::new(),
            ai: None,
        },
    );
    settle(&mut app);

    let controls = presses(&mut app);
    assert!(
        !controls.contains(&Press::Ranked(Action::Seasons)),
        "Season dropdown UI button must be removed"
    );
    assert!(
        controls.contains(&Press::Ranked(Action::JumpPage(1))),
        "First / Page 1 button exists"
    );
    assert!(
        controls.contains(&Press::Ranked(Action::JumpPage(2))),
        "Direct numbered Page 2 button exists when next cursor is known"
    );
    let prev_disabled = app
        .world_mut()
        .query::<(&Press, Has<crate::shellkit::controls::Disabled>)>()
        .iter(app.world())
        .find(|(p, _)| **p == Press::Ranked(Action::Page(false)))
        .map(|(_, disabled)| disabled);
    assert_eq!(
        prev_disabled,
        Some(true),
        "Previous page button exists and is cleanly disabled on page 1"
    );
    assert!(
        controls.contains(&Press::Ranked(Action::Page(true))),
        "Next page button exists"
    );
    assert!(
        controls.contains(&Press::Ranked(Action::LastPage)),
        "Last page button exists"
    );
    assert!(
        controls.contains(&Press::Ranked(Action::JumpToSelf)),
        "'Zu mir' quick-jump button must appear when signed-in player is ranked"
    );

    let texts: Vec<String> = app
        .world_mut()
        .query::<&Text>()
        .iter(app.world())
        .map(|t| t.0.clone())
        .collect();
    assert!(
        texts.iter().any(|t| t == "Seite 1 / 2+"),
        "compact 'Seite 1 / 2+' status label should render: {texts:?}"
    );
    assert!(
        texts
            .iter()
            .any(|t| t == Phrase::RankedJumpToSelf.text(Lang::De)),
        "'Zu mir' label should render on quick-jump button"
    );

    // Jumping directly to page 2 uses the discovered cursor trail.
    press(&mut app, Press::Ranked(Action::JumpPage(2)));
    assert_eq!(app.world().resource::<LobbyState>().ranked.pages.len(), 1);
    {
        let mut st = app.world_mut().resource_mut::<LobbyState>();
        st.ranked_net.board_busy = false;
        st.ranked_net.revision = st.ranked_net.revision.wrapping_add(1);
    }
    // Repaint the pager for page 2 so First («) and Page 1 are both enabled.
    settle(&mut app);

    // Jumping back to page 1 clears active page trail while retaining known_cursors.
    press(&mut app, Press::Ranked(Action::JumpPage(1)));
    assert_eq!(app.world().resource::<LobbyState>().ranked.pages.len(), 0);
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .ranked
            .known_cursors
            .len(),
        1
    );
    {
        let mut st = app.world_mut().resource_mut::<LobbyState>();
        st.ranked_net.board_busy = false;
        st.ranked_net.revision = st.ranked_net.revision.wrapping_add(1);
    }
    settle(&mut app);

    // Clicking "Zu mir" navigates directly back to Gold II.
    press(&mut app, Press::Ranked(Action::JumpToSelf));
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.ranked.league, api::League::Gold);
    assert_eq!(state.ranked.division, Some(2));
}

#[test]
#[allow(clippy::too_many_lines)]
fn ranked_desk_renders_single_human_only_switch_and_league_adaptive_cta_shader() {
    use crate::lobby::central;
    use crate::lobby::ranked::aidesk::HumanOnlySwitch;
    use crate::lobby::ranked::aura::{AuraMode, LeagueTheme, RankedAura};
    use crate::lobby::ranked::queue::QueueCtaFace;
    use crate::lobby::ranked_profile::{Book, Profile};
    use baylee_client_core::aiplayers::Opponents;
    use baylee_client_core::i18n::{Lang, Phrase};
    use baylee_client_core::lobby::{DeckSummary, LobbyEvent};
    use uuid::Uuid;

    let mut app = headless();
    sized(&mut app, 1440.0);
    super::stocked(&mut app);
    let (mut handle, _jobs) = central::Handle::queued_for_test();
    let self_id = [77; 16];
    handle.public_id = Some(self_id);
    let deck_id = Uuid::now_v7();
    let season = api::Season {
        id: [7; 16],
        name: "Solstice".into(),
        starts: 1,
        ends: None,
    };
    let make_profile = |league: api::League, division: Option<u8>| Profile {
        account: self_id,
        season: season.clone(),
        formats: vec![api::Standing {
            format: api::Format::Standard,
            track: api::Track::Player,
            deck: None,
            elo: 1850,
            games: 18,
            wins: 12,
            losses: 5,
            draws: 1,
            placement_games: 10,
            career: api::Record {
                games: 40,
                wins: 24,
                losses: 14,
                draws: 2,
            },
            rank: api::Rank {
                league,
                division,
                champion_place: None,
            },
        }],
        awards: Vec::new(),
        ai: None,
    };
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        central::enable(&mut state);
        if let Some(account) = state.central.as_mut() {
            account.handle = Some(handle);
            account.profile_handle = Some("Hero#0077".into());
        }
        state.lobby.set_lang(Lang::De);
        state.lobby.apply(LobbyEvent::Decks(vec![DeckSummary {
            id: deck_id.to_string(),
            name: "Gilded Tempo".into(),
            format: api::Format::Standard.as_str().into(),
            ..Default::default()
        }]));
        state.hub = Hub::Ranked;
    }
    settle(&mut app);
    app.world_mut()
        .resource_mut::<Book>()
        .seed_own_for_test("Hero#0077", make_profile(api::League::Gold, Some(2)));
    settle(&mut app);

    // 1. Single Human-only switch replaces the old two-button segmented control.
    let switches: Vec<(bool, Press)> = app
        .world_mut()
        .query::<(&HumanOnlySwitch, &Press)>()
        .iter(app.world())
        .map(|(sw, p)| (sw.on, *p))
        .collect();
    assert_eq!(
        switches.len(),
        1,
        "exactly one compact Human-only switch exists"
    );
    assert!(switches[0].0, "defaults cleanly to humans only (ON)");
    assert_eq!(
        switches[0].1,
        Press::Ranked(Action::Opponents(Opponents::Any)),
        "toggling an ON switch dispatches Opponents::Any"
    );
    let texts: Vec<String> = app
        .world_mut()
        .query::<&Text>()
        .iter(app.world())
        .map(|t| t.0.clone())
        .collect();
    assert!(
        texts
            .iter()
            .any(|t| t == Phrase::RankedHumanOnly.text(Lang::De)),
        "switch displays 'Nur gegen menschliche Spieler'"
    );
    assert!(
        !texts
            .iter()
            .any(|t| t == Opponents::Any.title().text(Lang::De)),
        "legacy two-button 'Gegen Menschen und alle KIs' segment must be gone"
    );

    // Clicking the switch flips it OFF -> next press will flip back to People.
    press(&mut app, switches[0].1);
    settle(&mut app);
    let after_toggle: Vec<(bool, Press)> = app
        .world_mut()
        .query::<(&HumanOnlySwitch, &Press)>()
        .iter(app.world())
        .map(|(sw, p)| (sw.on, *p))
        .collect();
    assert!(!after_toggle[0].0, "switch flips OFF cleanly");
    assert_eq!(
        after_toggle[0].1,
        Press::Ranked(Action::Opponents(Opponents::People))
    );
    // QA 06.12.2026, #3: what the off switch lets in is said under it,
    // without a hover: AIs, language models, and a provider that receives
    // the moves.
    let said: Vec<String> = app
        .world_mut()
        .query_filtered::<&Text, With<crate::lobby::ranked::aidesk::HumanOnlyConsequence>>()
        .iter(app.world())
        .map(|t| t.0.clone())
        .collect();
    assert_eq!(
        said,
        [Opponents::Any.meaning().text(Lang::De).to_string()],
        "the consequence stands visibly under the switch"
    );

    // 2. Queue CTA button wears RankedAura adapted dynamically to the player's League.
    let read_cta = |app: &mut App| {
        app.world_mut()
            .query::<(&QueueCtaFace, &RankedAura)>()
            .iter(app.world())
            .next()
            .map(|(face, aura)| (*face, *aura))
            .expect("QueueCtaFace with RankedAura bound exists")
    };
    let (gold_face, gold_aura) = read_cta(&mut app);
    assert_eq!(gold_face.league, api::League::Gold);
    assert!(gold_face.live);
    assert_eq!(gold_aura.mode, AuraMode::QueueCta);
    assert_eq!(
        gold_aura.accent,
        LeagueTheme::for_league(api::League::Gold).aura_accent
    );

    // Updating standing to Diamond dynamically re-themes CTA & shader colors.
    app.world_mut()
        .resource_mut::<Book>()
        .seed_own_for_test("Hero#0077", make_profile(api::League::Diamond, Some(1)));
    settle(&mut app);
    let (diamond_face, diamond_aura) = read_cta(&mut app);
    assert_eq!(diamond_face.league, api::League::Diamond);
    assert_eq!(diamond_aura.mode, AuraMode::QueueCta);
    assert_eq!(
        diamond_aura.accent,
        LeagueTheme::for_league(api::League::Diamond).aura_accent
    );
    assert_ne!(gold_aura.accent, diamond_aura.accent);

    // Recover mode transitions Queue CTA shader to subdued calm Disabled mode.
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.ranked_net.needs_deck = true;
        state.ranked_net.revision += 1;
    }
    settle(&mut app);
    let (recover_face, recover_aura) = read_cta(&mut app);
    assert!(recover_face.recover);
    assert_eq!(recover_aura.mode, AuraMode::Disabled);

    // Active Waiting search binds AuraMode::Search tinted to Diamond.
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.ranked_net.needs_deck = false;
        state.ranked_net.queue = api::QueueState::Waiting {
            key: [5; 16],
            format: api::Format::Standard,
            queued_at: 100,
            ai_fill_in_at: None,
        };
        state.ranked_net.revision += 1;
    }
    settle(&mut app);
    let search_aura = app
        .world_mut()
        .query::<&RankedAura>()
        .iter(app.world())
        .find(|a| a.mode == AuraMode::Search)
        .copied()
        .expect("Waiting search card wears AuraMode::Search");
    assert_eq!(
        search_aura.accent,
        LeagueTheme::for_league(api::League::Diamond).aura_accent
    );
}
