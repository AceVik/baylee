//! Illustrated game modes beside the selected gateway's table list.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::{challenge_art::Scene, hud::glyph};
use baylee_client_core::challenges::{Action, api};

#[cfg(test)]
mod tests;

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub(super) fn adventure(commands: &mut Commands, parent: Entity, state: &LobbyState, kit: Kit) {
    let switch;
    let mut title = Phrase::AdventureEntry.text(kit.lang());
    let mut live = Live::Yes;
    let mut icon = glyph::COMPASS;
    let (description, action) = if state.can_adventure() {
        (
            Phrase::AdventureIntro.text(kit.lang()),
            Press::Hub(HubPress::Adventure),
        )
    } else if state.checking_local_world() {
        let description = if state.can_retry_local_world() {
            title = Phrase::ShellRetry.text(kit.lang());
            icon = glyph::REFRESH;
            Phrase::AdventureUnavailable.text(kit.lang())
        } else {
            let checking = Phrase::AdventureChecking.text(kit.lang());
            live = Live::No(checking);
            checking
        };
        (description, Press::Hub(HubPress::RetryAdventure))
    } else if let Some(target) = state.adventure_switch() {
        switch = format!(
            "{} · {}",
            Phrase::ShellSwitchGateway.text(kit.lang()),
            target.trim_start_matches("http://")
        );
        (switch.as_str(), Press::Header(HeaderPress::SwitchGateway))
    } else {
        return;
    };
    // Keep the stage on the mode button, including the gateway shortcut.
    // A connection check or retry has its own status.
    let stage = (!matches!(action, Press::Hub(HubPress::RetryAdventure)))
        .then(|| adventure_stage(commands, kit));
    let panel = pair(commands, parent, kit);
    tile(
        commands,
        panel,
        kit,
        Tile {
            stop: "adventure",
            trailing: stage.as_slice(),
            title,
            description,
            scene: Scene::Adventure,
            icon,
            action,
            live,
            accent: tokens::GOLD,
        },
    );
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
fn adventure_stage(commands: &mut Commands, kit: Kit) -> Entity {
    let label = commands
        .spawn((
            Text::new(Phrase::AdventurePreAlpha.text(kit.lang())),
            crate::hud::tf_bold(kit.fonts, kit.m.small * 0.85),
            TextColor(tokens::GOLD),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .spawn((
            Node {
                padding: UiRect::axes(kit.m.px(7.), kit.m.px(2.)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(tokens::OPAQUE),
            Pickable::IGNORE,
        ))
        .add_child(label)
        .id()
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn leaderboards(commands: &mut Commands, parent: Entity, kit: Kit) {
    let link = controls::button_compact(
        commands,
        kit,
        Some(glyph::TROPHY),
        Phrase::RankedBoard.text(kit.lang()),
        Weight::Secondary,
        Live::Yes,
        Press::Ranked(super::super::ranked::Action::Open),
    );
    orders::stop(commands, link, &orders::PLAY, "ranked-board");
    commands.entity(parent).add_child(link);
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn guest_mode(commands: &mut Commands, parent: Entity, kit: Kit) {
    let panel = pair(commands, parent, kit);
    ranked(commands, panel, kit);
}

/// Booster draft and the Planechase practice: two small, equal entries under
/// the other ways to play. One that is not to be had now leaves the row
/// to the other.
pub(super) fn small(commands: &mut Commands, parent: Entity, state: &LobbyState, kit: Kit) {
    let lobby = &state.lobby;
    let draft = !lobby.offline() && lobby.token().is_some() && lobby.awaiting().is_none();
    let planes = super::super::planes::available(state);
    if !draft && !planes {
        return;
    }
    let row = pair(commands, parent, kit);
    // One beside the other where the words fit, else one under the other;
    // the buttons' own touch height is the air between them then. A phone
    // has them under each other from the start, each as wide as the pane: a
    // column that wraps would make them as wide as their words.
    let column = kit.m.frame == crate::shellkit::Frame::Phone;
    commands
        .entity(row)
        .entry::<Node>()
        .and_modify(move |mut node| {
            if !column {
                node.flex_wrap = FlexWrap::Wrap;
            }
            node.row_gap = px(0);
        });
    let entries = [
        (
            draft,
            "draft",
            glyph::LIBRARY,
            Phrase::DraftTitle,
            Press::Draft(super::super::drafting::Action::Open),
        ),
        (
            planes,
            "planes",
            glyph::GLOBE,
            Phrase::PlanePractice,
            Press::Planes(super::super::planes::Press::Open),
        ),
    ];
    for (shown, stop, icon, title, action) in entries {
        if !shown {
            continue;
        }
        let button = controls::button_compact_wide(
            commands,
            kit,
            Some(icon),
            title.text(kit.lang()),
            Weight::Secondary,
            Live::Yes,
            action,
        );
        orders::stop(commands, button, &orders::PLAY, stop);
        if !column {
            commands
                .entity(button)
                .entry::<Node>()
                .and_modify(move |mut node| {
                    node.flex_grow = 1.0;
                    node.flex_shrink = 1.0;
                    node.flex_basis = kit.m.px(210.0);
                });
        }
        commands.entity(row).add_child(button);
    }
}

/// The ranked mode's tile: it opens the Ranked page, where the queue and the
/// ladder stand, and says in its line how the queue stands meanwhile.
#[cfg(not(target_arch = "wasm32"))]
fn ranked(commands: &mut Commands, parent: Entity, kit: Kit) -> Entity {
    let (card, caption) = tile(
        commands,
        parent,
        kit,
        Tile {
            stop: "ranked",
            trailing: &[],
            title: Phrase::RankedTitle.text(kit.lang()),
            description: Phrase::RankedModeEntry.text(kit.lang()),
            scene: Scene::Ranked,
            icon: glyph::TROPHY,
            action: Press::Ranked(super::super::ranked::Action::Open),
            live: Live::Yes,
            accent: tokens::ACCENT,
        },
    );
    commands
        .entity(caption)
        .insert(super::super::ranked::TileCaption);
    card
}

/// The four modes as two rows of two equal tiles (owner, 25.11.2026: tidy and
/// symmetric): Ranked beside the Tower, the Daily beside the Weekly. A
/// season's plaque (the Advent calendar) stands over them, full width.
/// Without a Tower at this Central (`LobbyState::tower_live`, owner
/// 27.11.2026: not live for the open beta) Ranked takes its row alone, and a
/// row with nothing in it is not drawn.
pub(super) fn draw(commands: &mut Commands, parent: Entity, state: &LobbyState, kit: Kit) {
    #[cfg(not(target_arch = "wasm32"))]
    super::super::advent::entry(commands, parent, kit);
    commands
        .entity(parent)
        .entry::<Node>()
        .and_modify(move |mut node| node.row_gap = kit.m.px(12.0));
    let modes = pair(commands, parent, kit);
    let mut cards = Vec::with_capacity(4);
    #[cfg(not(target_arch = "wasm32"))]
    if !state.lobby.offline() {
        cards.push(ranked(commands, modes, kit));
    }
    if state.tower_live() {
        cards.push(tower(commands, modes, state, kit));
    }
    if cards.is_empty() {
        commands.entity(modes).despawn();
    }
    let tasks = pair(commands, parent, kit);
    cards.extend(challenges(commands, tasks, state, kit));
    // A phone's rail is one tile wide: there the rows stand their tiles
    // one under the other.
    if kit.m.frame == crate::shellkit::Frame::Phone {
        return;
    }
    for card in cards {
        commands
            .entity(card)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.width = Val::Auto;
                node.flex_grow = 1.0;
                node.flex_basis = px(0);
                node.min_width = px(0);
            });
    }
}

/// A shared glass surface per pair, with a single rim and shadow.
fn pair(commands: &mut Commands, parent: Entity, kit: Kit) -> Entity {
    let row = commands
        .spawn((
            Role::Panel,
            Node {
                width: percent(100),
                padding: UiRect::all(kit.m.px(10.)),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                flex_shrink: 0.0,
                flex_direction: if kit.m.frame == crate::shellkit::Frame::Phone {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                align_items: AlignItems::Stretch,
                column_gap: kit.m.px(12.0),
                row_gap: kit.m.px(12.0),
                ..default()
            },
            crate::shellkit::glass::pane(crate::shellkit::glass::Density::Clear),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(row);
    row
}

fn tower(commands: &mut Commands, parent: Entity, state: &LobbyState, kit: Kit) -> Entity {
    let lang = state.lobby.lang();
    let signed_in = state.can_enter_challenges();
    let (card, _) = tile(
        commands,
        parent,
        kit,
        Tile {
            stop: "tower",
            trailing: &[],
            title: Phrase::TowerRunTitle.text(lang),
            description: Phrase::TowerRunEntry.text(lang),
            scene: Scene::Tower,
            icon: glyph::CROWN,
            action: Press::Echoes(super::super::echoes::Action::Open),
            live: if signed_in {
                Live::Yes
            } else {
                Live::No(Phrase::ChallengeSignIn.text(lang))
            },
            accent: tokens::GOLD,
        },
    );
    card
}

fn challenges(
    commands: &mut Commands,
    parent: Entity,
    state: &LobbyState,
    kit: Kit,
) -> Vec<Entity> {
    let lang = state.lobby.lang();
    let signed_in = state.can_enter_challenges();
    let account_hint = Phrase::ChallengeSignIn.text(lang);
    let model = &state.challenges.model;
    let mut cards = Vec::with_capacity(2);
    for kind in [api::Kind::Daily, api::Kind::Weekly] {
        let task = model
            .catalogue
            .iter()
            .filter(|task| {
                !task.withdrawn
                    && task.description.period.kind == kind
                    && task.description.period.live_at(model.now)
            })
            .max_by_key(|task| task.description.period.starts_at);
        let title = if kind == api::Kind::Daily {
            Phrase::ChallengeDaily
        } else {
            Phrase::ChallengeWeekly
        }
        .text(lang);
        let unavailable = if !signed_in {
            account_hint
        } else if model.failed {
            Phrase::ChallengeFailed.text(lang)
        } else if !model.loaded {
            Phrase::ChallengeLoading.text(lang)
        } else {
            Phrase::ChallengeEmpty.text(lang)
        };
        let description = task.map_or(unavailable, |task| match lang {
            Lang::De => task.description.title.de.as_str(),
            _ => task.description.title.en.as_str(),
        });
        let (card, _) = tile(
            commands,
            parent,
            kit,
            Tile {
                stop: if kind == api::Kind::Daily {
                    "daily"
                } else {
                    "weekly"
                },
                trailing: &[],
                title,
                description,
                scene: if kind == api::Kind::Daily {
                    Scene::Day
                } else {
                    Scene::Night
                },
                icon: if kind == api::Kind::Daily {
                    glyph::SUN
                } else {
                    glyph::MOON
                },
                action: Press::Challenges(
                    task.map_or(Action::Refresh, |task| Action::Select(task.id)),
                ),
                live: if signed_in && task.is_some() && !model.blocking() {
                    Live::Yes
                } else {
                    Live::No(if model.blocking() {
                        Phrase::ChallengeLoading.text(lang)
                    } else {
                        unavailable
                    })
                },
                accent: if kind == api::Kind::Daily {
                    tokens::GOLD
                } else {
                    tokens::ACCENT
                },
            },
        );
        // What is left of the task, counted down under its name.
        if let Some(task) = task {
            super::super::challenges::draw::presentation::countdown(
                commands,
                card,
                kit,
                lang,
                task.description.period.ends_at,
            );
        }
        cards.push(card);
    }
    cards
}

struct Tile<'a> {
    stop: &'static str,
    trailing: &'a [Entity],
    title: &'a str,
    description: &'a str,
    scene: Scene,
    icon: char,
    action: Press,
    live: Live<'a>,
    accent: Color,
}

fn tile(commands: &mut Commands, parent: Entity, kit: Kit, tile: Tile<'_>) -> (Entity, Entity) {
    let card = commands
        .spawn((
            Role::Tile,
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: kit.m.px(4.),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let picture = commands
        .spawn((
            tile.scene,
            Node {
                width: percent(100),
                height: Val::Vh(8.),
                min_height: kit.m.px(52.0),
                max_height: kit.m.px(86.0),
                min_width: px(0),
                border_radius: BorderRadius::all(kit.m.px(9.0)),
                border: UiRect::all(px_fixed(1.)),
                overflow: Overflow::clip(),
                flex_shrink: 0.0,
                ..default()
            },
            BorderColor::all(tile.accent.with_alpha(0.42)),
            Pickable::IGNORE,
        ))
        .id();
    let copy = surfaces::prose(commands, kit, tile.description, true);
    commands
        .entity(copy)
        .insert(TextLayout::default().with_justify(Justify::Center))
        .entry::<Node>()
        .and_modify(|mut node| {
            node.flex_grow = 1.;
            node.width = percent(100);
            node.min_width = px(0);
        });
    let button = controls::button_compact_with(
        commands,
        kit,
        Some(tile.icon),
        tile.title,
        if matches!(tile.stop, "tower" | "adventure") {
            Weight::Gold
        } else {
            Weight::Secondary
        },
        tile.live,
        tile.trailing,
        tile.action,
    );
    orders::stop(commands, button, &orders::PLAY, tile.stop);
    commands.entity(card).add_children(&[picture, button, copy]);
    commands.entity(parent).add_child(card);
    (card, copy)
}
