//! Compact result column. All values come from the reader's last public
//! snapshot. The final life total never decides who won.
use super::{
    FinishSheet, Hint, Lang, Phrase, Scrolls, Settling, UiFonts, glyph, icon_tf, palette, tf,
    tf_bold,
};
use crate::challenge_art::Scene;
use baylee_client_core::aiplayers::AiKind;
use baylee_client_core::interaction::outcome;
use baylee_engine::win::GameResult;
use baylee_view::SeatIdentity;
use bevy::prelude::*;
use bevy::ui::ScrollPosition;

#[derive(Clone, Copy)]
pub(super) struct Style {
    pub(super) ink: Color,
    symbol: char,
    scene: Option<Scene>,
}

impl Style {
    pub(super) fn for_game(duel: &crate::Duel, result: GameResult) -> Self {
        if duel.closed.is_some() {
            return Self {
                ink: palette::LOG_SOFT,
                symbol: glyph::INFO,
                scene: None,
            };
        }
        let won = duel.display_statics().and_then(|s| {
            let local = duel.result_for(s.your_seat, result);
            outcome(&local, s.your_seat, duel.my_team()).won()
        });
        match won {
            None => Self {
                ink: Color::srgb(0.61, 0.84, 0.98),
                symbol: glyph::INFINITY,
                scene: Some(Scene::Night),
            },
            Some(_) if duel.watching => Self {
                ink: palette::CANDLE,
                symbol: glyph::EYE,
                scene: Some(Scene::Ranked),
            },
            Some(true) => Self {
                ink: Color::srgb(1.0, 0.81, 0.44),
                symbol: glyph::TROPHY,
                scene: Some(Scene::Victory),
            },
            Some(false) => Self {
                ink: Color::srgb(1.0, 0.62, 0.55),
                symbol: glyph::SHIELD,
                scene: Some(Scene::Defeat),
            },
        }
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Pane {
    Body,
    Summary,
    Log,
}

impl Pane {
    fn layout(self, narrow: bool) -> Node {
        let mut node = Node {
            flex_direction: FlexDirection::Column,
            min_width: px(0),
            min_height: px(0),
            ..default()
        };
        match self {
            Self::Body => {
                node.width = percent(100);
                node.height = px(570);
                node.flex_direction = if narrow {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                };
                node.column_gap = px(16);
                node.row_gap = px(8);
            }
            Self::Summary => {
                node.width = if narrow { percent(100) } else { percent(36) };
                node.height = if narrow { percent(36) } else { percent(100) };
                node.flex_shrink = 0.0;
                node.align_items = AlignItems::Center;
                node.overflow = Overflow::scroll_y();
                node.padding = UiRect::new(px(12), px(12), px(0), px(12));
                node.border = UiRect::all(px(1));
                node.border_radius = BorderRadius::all(px(14));
            }
            Self::Log => {
                node.flex_grow = 1.0;
                node.flex_basis = px(0);
            }
        }
        node
    }
}

#[derive(Component)]
struct Crest;

#[derive(Component)]
struct Panorama;

#[derive(Component)]
struct Shade;

// Exact same opaque endpoint as the base below the landscape. A translucent
// warm wash here would pick up both the table and the verdict's tint.
const BASE: Color = Color::srgb(0.052, 0.063, 0.083);

fn gradient(lit: f32) -> BackgroundGradient {
    LinearGradient::new(
        LinearGradient::TO_BOTTOM,
        [0.035, 0.11, 0.28, 0.60, 0.83, 0.93, 0.985, 1.0]
            .map(|a| ColorStop::auto(BASE.with_alpha(lit * a)))
            .to_vec(),
    )
    .into()
}

pub(super) struct Columns {
    pub(super) summary: Entity,
    pub(super) log: Option<Entity>,
}

pub(super) fn columns(
    commands: &mut Commands,
    sheet: Entity,
    style: Style,
    logged: bool,
) -> Columns {
    let summary = commands
        .spawn((
            Pane::Summary,
            Pane::Summary.layout(false),
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::NONE),
            Settling::panel(BASE, style.ink.with_alpha(0.13)),
            Scrolls,
            ScrollPosition::default(),
        ))
        .id();
    let log = if logged {
        let log = commands.spawn((Pane::Log, Pane::Log.layout(false))).id();
        let body = commands
            .spawn((Pane::Body, Pane::Body.layout(false)))
            .add_children(&[summary, log])
            .id();
        commands.entity(sheet).add_child(body);
        Some(log)
    } else {
        let mut node = Pane::Summary.layout(false);
        node.width = percent(100);
        node.max_width = px(570);
        node.height = Val::Auto;
        node.max_height = percent(80);
        node.flex_shrink = 1.0;
        commands.entity(summary).remove::<Pane>().insert(node);
        commands.entity(sheet).add_child(summary);
        None
    };
    Columns { summary, log }
}

pub(super) fn emblem(commands: &mut Commands, fonts: &UiFonts, summary: Entity, style: Style) {
    let Some(scene) = style.scene else { return };
    let backdrop = commands
        .spawn((
            scene,
            Panorama,
            Visibility::Hidden,
            Settling::grain(),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: px(245),
                border_radius: BorderRadius::top(px(14)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child((
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
            Shade,
            gradient(0.0),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(summary).add_child(backdrop);
    let seal = commands
        .spawn((
            Crest,
            Node {
                width: px(62),
                height: px(62),
                flex_shrink: 0.0,
                margin: UiRect::new(px(0), px(0), px(44), px(22)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::NONE),
            Settling::panel(
                palette::LOG_GLASS_BOTTOM.with_alpha(0.84),
                style.ink.with_alpha(0.8),
            ),
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(style.symbol.to_string()),
            icon_tf(fonts, 27.0),
            TextColor(Color::NONE),
            Settling::ink(style.ink),
            Pickable::IGNORE,
        ))
        .id();
    let row = commands
        .spawn((
            Node {
                width: percent(88),
                column_gap: px(12),
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for before in [true, false] {
        commands.entity(row).with_child((
            Node {
                flex_grow: 1.0,
                height: px(1),
                ..default()
            },
            BackgroundColor(Color::NONE),
            Settling::fill(style.ink.with_alpha(0.32)),
            Pickable::IGNORE,
        ));
        if before {
            commands.entity(row).add_child(seal);
        }
    }
    commands.entity(summary).add_child(row);
}

pub(super) fn roster(
    commands: &mut Commands,
    fonts: &UiFonts,
    summary: Entity,
    duel: &crate::Duel,
    result: GameResult,
    lang: Lang,
) {
    let (Some(view), Some(statics)) = (&duel.view, duel.display_statics()) else {
        return;
    };
    if duel.closed.is_some() || statics.seats.is_empty() {
        return;
    }
    let heading = commands
        .spawn((
            Node {
                width: percent(100),
                margin: UiRect::new(px(0), px(0), px(30), px(5)),
                padding: UiRect::horizontal(px(4)),
                justify_content: JustifyContent::SpaceBetween,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(Phrase::SheetPlayers.text(lang)),
            tf_bold(fonts, 14.0),
            TextColor(palette::INK),
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(Phrase::ChallengeFactTurn.fill(lang, &[&view.turn.to_string()])),
            tf(fonts, 14.0),
            TextColor(palette::LOG_SOFT),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(summary).add_child(heading);
    commands.queue(move |world: &mut World| super::capture_colours(world, heading));
    for seat in &statics.seats {
        let Some(data) = view.seats.iter().find(|s| s.player == seat.player) else {
            continue;
        };
        let won = !view
            .table
            .and_then(|table| table.emperor)
            .is_some_and(|ring| ring.drawn.contains(seat.player))
            && outcome(&result, seat.player, seat.team).won() == Some(true);
        let ai = duel.ai_mark(seat.player);
        let card = player(commands, fonts, lang, seat, ai, data, won);
        commands.entity(summary).add_child(card);
        commands.queue(move |world: &mut World| super::capture_colours(world, card));
    }
}

fn player_heading(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat: &SeatIdentity,
    ai: Option<AiKind>,
    won: bool,
) -> (Entity, Entity) {
    let name = seat.display_name.as_str();
    let model = ai == Some(AiKind::Model);
    let shown = glyph::mcp_roster_profile(name).map_or_else(|| name.to_owned(), |(_, n)| n);
    let handle = (ai.is_none() && !seat.guest).then_some(name);
    #[cfg(not(target_arch = "wasm32"))]
    let handle = handle.filter(|s| crate::shellkit::avatar::valid_handle(s));
    let portrait = crate::rank_art::table::portrait_socket(
        commands,
        fonts,
        seat.player,
        handle,
        39.0,
        false,
        ai.map_or(glyph::PERSON, crate::aibadge::glyph),
    );
    commands
        .entity(portrait)
        .insert((
            BackgroundColor(Color::srgb(0.095, 0.12, 0.16)),
            BorderColor::all(Color::srgb(0.25, 0.30, 0.38)),
        ))
        .entry::<Node>()
        .and_modify(|mut node| {
            node.border_radius = BorderRadius::MAX;
            node.border = UiRect::all(px(1));
        });
    let accent = if won { palette::CANDLE } else { palette::INK };
    let label = commands
        .spawn((
            Node {
                width: percent(100),
                column_gap: px(6),
                align_items: AlignItems::Center,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Hint(shown.clone()),
        ))
        .id();
    for (enabled, icon, ink) in [
        (won, glyph::CROWN, palette::CANDLE),
        (model, glyph::AI_MODEL, Color::srgb(0.81, 0.68, 1.0)),
    ] {
        if enabled {
            commands.entity(label).with_child((
                Text::new(icon.to_string()),
                icon_tf(fonts, 12.0),
                TextColor(ink),
                Pickable::IGNORE,
            ));
        }
    }
    commands.entity(label).with_child((
        Text::new(shown),
        tf_bold(fonts, 16.0),
        TextColor(accent),
        TextLayout::linebreak(bevy::text::LineBreak::NoWrap),
        Pickable::IGNORE,
    ));
    (portrait, label)
}

fn stat_line(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    data: &baylee_view::SeatView,
) -> Entity {
    let stats = commands
        .spawn((
            Node {
                column_gap: px(4),
                row_gap: px(4),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // A player who lost has left with every card they owned (CR 800.4a), so
    // the last view counts none for them: "0 in hand" beside someone who held
    // seven would be a number about nothing.
    let shown = if data.has_lost() { 1 } else { 4 };
    for (icon, count, phrase, tint) in [
        (
            glyph::HEART,
            data.life.to_string(),
            Phrase::PlateLife,
            Color::srgb(0.95, 0.50, 0.52),
        ),
        (
            glyph::HAND,
            data.hand_count.to_string(),
            Phrase::PlateHand,
            Color::srgb(0.91, 0.78, 0.55),
        ),
        (
            glyph::LIBRARY,
            data.library_count.to_string(),
            Phrase::PlateLibrary,
            Color::srgb(0.53, 0.78, 0.95),
        ),
        (
            glyph::SKULL,
            data.graveyard_count.to_string(),
            Phrase::PlateGraveyard,
            Color::srgb(0.74, 0.66, 0.91),
        ),
    ]
    .into_iter()
    .take(shown)
    {
        let value = commands
            .spawn((
                Node {
                    column_gap: px(6),
                    flex_grow: 1.0,
                    flex_basis: px(42),
                    padding: UiRect::axes(px(4), px(4)),
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(px(5)),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Hint(phrase.fill(lang, &[&count])),
                BackgroundColor(Color::srgb(0.052, 0.067, 0.088)),
            ))
            .with_child((
                Text::new(icon.to_string()),
                icon_tf(fonts, 11.0),
                TextColor(tint),
                Pickable::IGNORE,
            ))
            .with_child((
                Text::new(count),
                tf_bold(fonts, 14.0),
                TextColor(palette::INK),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(stats).add_child(value);
    }
    stats
}

fn player(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    seat: &SeatIdentity,
    ai: Option<AiKind>,
    data: &baylee_view::SeatView,
    won: bool,
) -> Entity {
    let (portrait, label) = player_heading(commands, fonts, seat, ai, won);
    let stats = stat_line(commands, fonts, lang, data);
    let body = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[label, stats])
        .id();
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_shrink: 0.0,
                margin: UiRect::top(px(9)),
                padding: UiRect::all(px(13)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(10)),
                align_items: AlignItems::Center,
                column_gap: px(10),
                ..default()
            },
            BackgroundColor(if won {
                Color::srgb(0.117, 0.117, 0.121)
            } else {
                Color::srgb(0.083, 0.102, 0.134)
            }),
            BorderColor::all(if won {
                Color::srgb(0.40, 0.31, 0.175)
            } else {
                Color::srgb(0.14, 0.18, 0.235)
            }),
            Pickable::IGNORE,
        ))
        .add_children(&[portrait, body])
        .id()
}

/// The first frame of a scene is dressed in `PostUpdate`. Keep it hidden
/// until it has received the same alpha as the rest of the sheet.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Presentation<'w, 's> {
    windows: Query<'w, 's, &'static Window>,
    scale: Option<Res<'w, UiScale>>,
    panes: Query<'w, 's, (&'static Pane, &'static mut Node)>,
    crests: Query<'w, 's, &'static mut UiTransform, (With<Crest>, Without<FinishSheet>)>,
    landscapes: Query<'w, 's, &'static mut Visibility, (With<Panorama>, With<ImageNode>)>,
    shades: Query<'w, 's, &'static mut BackgroundGradient, With<Shade>>,
}

impl Presentation<'_, '_> {
    pub(super) fn arrange(&mut self, lit: f32) {
        if self.crests.is_empty() && self.panes.is_empty() {
            return;
        }
        let narrow = crate::hud::scale::window_space(&self.windows, self.scale.as_deref())
            .is_some_and(|size| size.x < 838.0);
        for (pane, mut node) in &mut self.panes {
            let next = pane.layout(narrow);
            if node.flex_direction != next.flex_direction
                || node.width != next.width
                || node.height != next.height
            {
                *node = next;
            }
        }
        for mut visibility in &mut self.landscapes {
            visibility.set_if_neq(Visibility::Inherited);
        }
        for mut shade in &mut self.shades {
            if let Some(Gradient::Linear(current)) = shade.0.first()
                && current
                    .stops
                    .last()
                    .is_some_and(|stop| (stop.color.alpha() - lit).abs() > f32::EPSILON)
            {
                *shade = gradient(lit);
            }
        }
        for mut pose in &mut self.crests {
            let factor = Vec2::splat(1.0 - 0.16 * (1.0 - lit).powi(3));
            if pose.scale != factor {
                pose.scale = factor;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything a player owned left the game with them, so the sheet read
    /// "0 in hand, 0 in library" beside a player beaten with seven cards.
    #[test]
    fn a_player_who_lost_is_not_counted_card_by_card() {
        use bevy::ecs::world::CommandQueue;

        let mut view = baylee_client_core::test_support::ViewBuilder::new(2).build();
        let counts = |data: &baylee_view::SeatView| {
            let mut world = World::new();
            let mut queue = CommandQueue::default();
            let row = stat_line(
                &mut Commands::new(&mut queue, &world),
                &UiFonts {
                    text: Handle::default(),
                    medium: Handle::default(),
                    bold: Handle::default(),
                    italic: Handle::default(),
                    medium_italic: Handle::default(),
                    serif: Handle::default(),
                    serif_italic: Handle::default(),
                    icons: Handle::default(),
                    mana: Handle::default(),
                    signs: Handle::default(),
                },
                Lang::En,
                data,
            );
            queue.apply(&mut world);
            world
                .get::<Children>(row)
                .map_or(0, bevy::ecs::relationship::RelationshipTarget::len)
        };
        assert_eq!(counts(&view.seats[0]), 4, "life, hand, library, graveyard");
        view.seats[0].loss = Some(baylee_view::LossCause::Life);
        assert_eq!(counts(&view.seats[0]), 1, "the life they ended on");
    }

    #[test]
    fn landscape_blends_into_the_summary_throughout_the_transition() {
        for lit in [0.0, 0.3, 0.85, 1.0] {
            let shade = gradient(lit);
            let Gradient::Linear(fade) = &shade.0[0] else {
                panic!("vertical fade")
            };
            assert_eq!(
                fade.stops.last().expect("end of fade").color,
                BASE.with_alpha(lit)
            );
            assert!(
                fade.stops
                    .windows(2)
                    .all(|pair| pair[0].color.alpha() <= pair[1].color.alpha())
            );
        }
    }
}
