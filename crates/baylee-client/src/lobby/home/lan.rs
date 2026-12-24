//! The way to a LAN party from Play's step: a small paper on the close table
//! while the client plays offline, where nobody else's tables lie.

use super::Home;
use super::paper::Papers;
use super::words::{Face, INK, font_of};
use crate::ambience::Feel;
use crate::hud::UiFonts;
use crate::lobby::{LobbyScreen, LobbyState, Press, lan, orders};
use crate::shellkit::focus::Stop;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::home::{Area, Fit};
use bevy::prelude::*;

/// Where the paper lies on the painting: left, top, right and bottom.
const PLACE: (f32, f32, f32, f32) = (36.0, 56.0, 64.0, 70.0);
/// Under the pointer.
const TOUCHED: Color = Color::srgba(0.36, 0.22, 0.06, 0.14);

/// The paper, and what it was written from.
#[derive(Component, Clone, PartialEq, Debug)]
pub(super) struct Way {
    fit: Fit,
    lang: Lang,
}

/// Lays the paper on the table, and takes it away with the step.
pub(super) fn write(
    mut commands: Commands,
    home: Res<Home>,
    state: Res<LobbyState>,
    fonts: Option<Res<UiFonts>>,
    papers: Option<Res<Papers>>,
    standing: Query<(Entity, &Way)>,
) {
    if !(home.is_changed() || state.is_changed()) {
        return;
    }
    let place = home.fit.filter(|_| home.step && lan::offered(&state));
    let next = place.map(|fit| Way {
        fit,
        lang: state.lobby.lang(),
    });
    let old = standing.iter().next();
    if old.map(|(_, way)| way) == next.as_ref() {
        return;
    }
    for (old, _) in &standing {
        commands.entity(old).try_despawn();
    }
    let (Some(fonts), Some(way)) = (fonts, next) else {
        return;
    };
    let (x0, y0, x1, y1) = PLACE;
    let area = way.fit.area(Area::of(x0, y0, x1, y1));
    let size = way.fit.size(15.0, 12.5);
    let paper = commands
        .spawn((
            LobbyScreen,
            Node {
                position_type: PositionType::Absolute,
                left: px(area.x0),
                top: px(area.y0),
                width: px(area.width()),
                min_height: px(area.y1 - area.y0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                row_gap: px(size * 0.4),
                padding: UiRect::axes(px(size * 1.4), px(size)),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(2.0)),
                ..default()
            },
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.62),
                px(0),
                px(5.0 * way.fit.u),
                px(0),
                px(16.0 * way.fit.u),
            ),
            super::scene::OVER_THE_PAINTING,
            Press::Lan(lan::Act::Show),
            Stop::new(orders::STEP.name, "all"),
            BackgroundColor(Color::NONE),
            Feel::tinting_to(Color::NONE, TOUCHED),
            Pickable::default(),
        ))
        .id();
    if let Some(papers) = papers {
        commands.spawn((ChildOf(paper), papers.ground(1.0)));
        commands.spawn((ChildOf(paper), papers.grain()));
    }
    let mut ways = format!("{} \u{203a}", Phrase::LanJoinCaption.text(way.lang));
    if lan::hosts() {
        ways = format!("{}  \u{b7}  {ways}", Phrase::LanOpenCaption.text(way.lang));
    }
    let lines = [
        (Face::Name, Phrase::LanTitle.text(way.lang), 1.3),
        (Face::Slant, Phrase::LanLead.text(way.lang), 1.0),
        (Face::Slant, ways.as_str(), 1.0),
    ];
    for (face, text, scale) in lines {
        commands.spawn((
            ChildOf(paper),
            Text::new(text),
            font_of(&fonts, face, text, size * scale),
            TextColor(INK),
            Pickable::IGNORE,
        ));
    }
    commands.entity(paper).insert(way);
}
