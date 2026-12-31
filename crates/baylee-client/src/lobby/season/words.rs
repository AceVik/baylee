//! The countdown to the new year, in the frame that hangs in the room.

use super::{Holidays, TOP, calm, layer, within};
use crate::hud::{UiFonts, tf_bold, tf_serif};
use crate::lobby::home::{Heat, Home};
use crate::lobby::scenery::Scenery;
use crate::lobby::shell::LobbyScreen;
use crate::quality::InUse;
use crate::settings::ClientSettings;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::home::{Area, View};
use baylee_client_core::season::Countdown;
use baylee_client_core::season::place::Room;
use baylee_client_kit::motion::ReduceMotion;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

/// The frame: a brass ring with fir at its foot, open in the middle.
pub(super) const FRAME: &str = "scenes/lobby/holiday/countdown.webp";

/// Its opening, as shares of the picture.
const OPENING: Area = Area::of(0.236, 0.249, 0.764, 0.777);

/// The least size of the line under the number; a smaller one is left out.
const LEAST_LINE: f32 = 11.0;

/// The warm white of the numbers.
const WARM: Color = Color::srgb(1.0, 0.945, 0.81);
const INK: Color = Color::srgba(0.04, 0.02, 0.01, 0.9);

/// The shadow of the digits when this much of them is there. It goes sooner
/// than they do, or they would turn black while they fade.
fn shade(here: f32) -> Color {
    INK.with_alpha(0.9 * here * here)
}

/// The countdown's frame, and how large and in which language it was laid out.
#[derive(Component)]
pub(super) struct Hangs {
    side: f32,
    lang: Lang,
}

#[derive(Component)]
pub(super) struct Number;

#[derive(Component)]
pub(super) struct Under;

pub(super) fn install(app: &mut App) {
    // In the very frame the painting is lifted over a page: a frame later the
    // countdown was gone under it and there again.
    app.add_systems(Update, count.after(crate::lobby::home::light::feel));
}

/// What stands in the frame: how long it still is, and after that the year
/// that has come.
pub(super) fn says(countdown: Option<Countdown>, year: i32, lang: Lang) -> String {
    let Some(countdown) = countdown else {
        return year.to_string();
    };
    match countdown {
        Countdown::Hours(hours, minutes) => format!("{hours}:{minutes:02}"),
        Countdown::Minutes(minutes) => Phrase::SeasonMinutes.fill(lang, &[&minutes.to_string()]),
        Countdown::Seconds(seconds) => seconds.to_string(),
    }
}

/// How high the number stands in a frame of this side.
fn number(countdown: Option<Countdown>, side: f32) -> f32 {
    side * match countdown {
        Some(Countdown::Hours(..)) => 0.175,
        Some(Countdown::Minutes(_)) => 0.135,
        Some(Countdown::Seconds(_)) => 0.27,
        None => 0.20,
    }
}

/// How much larger a second is as it begins, and how fast that goes.
const BEAT: (f32, f32) = (0.10, 6.0);

/// The face for words this large: the serif has no Cyrillic letters.
pub(super) fn face(fonts: &UiFonts, lang: Lang, size: f32) -> TextFont {
    if lang == Lang::Ru {
        tf_bold(fonts, size)
    } else {
        tf_serif(fonts, size, 700)
    }
}

/// The window as the season sees it.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Around<'w, 's> {
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    scale: Option<Res<'w, UiScale>>,
    home: Option<Res<'w, Home>>,
    heat: Option<Res<'w, Heat>>,
    pub(super) scenery: Option<Res<'w, Scenery>>,
    settings: Option<Res<'w, ClientSettings>>,
    pub(super) fonts: Option<Res<'w, UiFonts>>,
    reduce: Option<Res<'w, ReduceMotion>>,
    in_use: Option<Res<'w, InUse>>,
}

impl Around<'_, '_> {
    pub(super) fn room(&self) -> Option<Room> {
        let window = self.windows.single().ok()?;
        let scale = self.scale.as_ref().map_or(1.0, |scale| scale.0).max(1e-3);
        let fit = self.home.as_ref().and_then(|home| home.fit);
        let room = Room {
            window: (window.width() / scale, window.height() / scale),
            fit,
            view: self.heat.as_ref().map_or(View::Home, |heat| heat.drawn()),
            top: fit.map_or(TOP, |fit| fit.beam),
        };
        (room.window.0 > 1.0 && room.window.1 > 1.0).then_some(room)
    }

    /// How much of what hangs in the room is there while the room's painting
    /// lies over a page that comes up: it leaves with the painting.
    fn left(&self) -> Option<f32> {
        self.heat.as_ref()?.over_the_page()
    }

    pub(super) fn still(&self) -> bool {
        calm(self.reduce.as_deref(), self.in_use.as_deref())
    }

    pub(super) fn lang(&self) -> Lang {
        self.settings
            .as_ref()
            .map_or_else(Lang::default, |settings| Lang::of(&settings.lang))
    }
}

/// Each of the last seconds comes a little larger than it stays.
fn beat(countdown: Option<Countdown>, next: f64, still: bool) -> UiTransform {
    UiTransform::from_scale(Vec2::splat(match countdown {
        Some(Countdown::Seconds(_)) if !still => {
            #[allow(clippy::cast_possible_truncation)] // under a minute
            let left = next as f32;
            1.0 + BEAT.0 * (-(left.ceil() - left) * BEAT.1).exp()
        }
        _ => 1.0,
    }))
}

/// Hangs the countdown up, moves it, and says how long it still is.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
// a Bevy system: every one is an injection
fn count(
    mut commands: Commands,
    time: Res<Time>,
    server: Option<Res<AssetServer>>,
    holidays: Option<Res<Holidays>>,
    around: Around,
    mut hangs: Query<(
        Entity,
        &Hangs,
        &mut Node,
        &mut UiTransform,
        (&mut GlobalZIndex, &mut ZIndex),
        &mut ImageNode,
    )>,
    mut numbers: Query<
        (
            &mut Text,
            &mut TextFont,
            &mut TextColor,
            &mut TextShadow,
            &mut UiTransform,
        ),
        (With<Number>, Without<Under>, Without<Hangs>),
    >,
    mut lines: Query<&mut TextColor, (With<Under>, Without<Number>)>,
) {
    let there = holidays
        .as_ref()
        .filter(|holidays| holidays.seen && holidays.counting.here() > 0.0);
    // Its pages lie where it would hang.
    let room = around.room().filter(|room| room.view != View::Book);
    let (Some(holidays), Some(room), Some(fonts)) = (there, room, &around.fonts) else {
        for (entity, ..) in &hangs {
            commands.entity(entity).try_despawn();
        }
        return;
    };
    let season = &holidays.season;
    let countdown = season.countdown();
    let lang = around.lang();
    let large = holidays.counting.large();
    // It is laid out as it will stand, and drawn from where it comes.
    let goal = if holidays.counting.grows() {
        room.large()
    } else {
        room.small()
    };
    let here = holidays.counting.here();
    let clock = (!around.still()).then(|| time.elapsed_secs_wrapped());
    let at = swung(goal, room.between(large), here, clock);
    let left = around.left();
    let here = here * left.unwrap_or(1.0);
    let beat = beat(countdown, season.next.0, around.still());
    let over = if left.is_some() {
        crate::lobby::home::OVER_THE_RAISED
    } else {
        layer(around.scenery.as_deref())
    };
    let order = within(around.heat.as_deref(), i32::from(left.is_some()));
    let ink = WARM.with_alpha(here);
    let word = says(countdown, season.year, lang);
    let size = number(countdown, goal.width());
    if let Some((_, laid, mut node, mut place, (mut z, mut among), mut image)) =
        hangs.iter_mut().next()
        && (laid.side - goal.width()).abs() < 0.5
        && laid.lang == lang
    {
        let (left, top) = (px(goal.x0), px(goal.y0));
        if (node.left, node.top) != (left, top) {
            (node.left, node.top) = (left, top);
        }
        place.set_if_neq(at);
        z.set_if_neq(over);
        among.set_if_neq(order);
        let white = Color::WHITE.with_alpha(here);
        if image.color != white {
            image.color = white;
        }
        for (mut text, mut font, mut colour, mut shadow, mut place) in &mut numbers {
            place.set_if_neq(beat);
            if text.0 != word {
                let wanted = face(fonts, lang, size);
                if font.font_size != wanted.font_size {
                    *font = wanted;
                }
                text.0.clone_from(&word);
            }
            colour.set_if_neq(TextColor(ink));
            if shadow.color != shade(here) {
                shadow.color = shade(here);
            }
        }
        // The year needs no words under it.
        let under = if countdown.is_some() {
            here * 0.86
        } else {
            0.0
        };
        for mut colour in &mut lines {
            colour.set_if_neq(TextColor(ink.with_alpha(under)));
        }
        return;
    }
    for (entity, ..) in &hangs {
        commands.entity(entity).try_despawn();
    }
    let Some(server) = server else {
        return;
    };
    // The year needs no words under it.
    let under = countdown
        .is_some()
        .then(|| Phrase::SeasonUntil.fill(lang, &[&season.year.to_string()]));
    let frame = (
        ImageNode::new(server.load(FRAME)).with_color(Color::WHITE.with_alpha(here)),
        at,
        over,
        order,
    );
    hang(
        &mut commands,
        fonts,
        lang,
        goal,
        frame,
        ink,
        (word, size),
        under,
    );
}

/// Where the frame is drawn that is laid out at `goal`: on its way there at
/// `now`, let down from above while it comes, and swinging a little by this
/// clock, if anything may move.
fn swung(goal: Area, now: Area, here: f32, clock: Option<f32>) -> UiTransform {
    let (sway, drop) = clock.map_or((0.0, 0.0), |t| {
        (
            (t * std::f32::consts::TAU / 6.0).sin() * 0.018,
            (1.0 - here) * now.width() * -0.22,
        )
    });
    // It turns about its ring at the top, and not about its middle.
    let arm = now.width() * 0.48;
    let (from, to) = (goal.centre(), now.centre());
    UiTransform {
        translation: Val2::px(
            to.0 - from.0 - arm * sway.sin(),
            to.1 - from.1 + arm * (sway.cos() - 1.0) + drop,
        ),
        scale: Vec2::splat(now.width() / goal.width()),
        rotation: Rot2::radians(sway),
    }
}

/// Hangs the countdown's frame there, with its number and the line under it.
#[allow(clippy::too_many_arguments)] // what the frame says, and how
fn hang(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    goal: Area,
    frame: impl Bundle,
    ink: Color,
    (word, size): (String, f32),
    under: Option<String>,
) {
    let side = goal.width();
    let frame = commands
        .spawn((
            Hangs { side, lang },
            LobbyScreen,
            Node {
                position_type: PositionType::Absolute,
                left: px(goal.x0),
                top: px(goal.y0),
                width: px(side),
                height: px(side),
                ..default()
            },
            frame,
            Pickable::IGNORE,
        ))
        .id();
    let middle = commands
        .spawn((
            ChildOf(frame),
            Node {
                position_type: PositionType::Absolute,
                left: percent(OPENING.x0 * 100.0),
                top: percent(OPENING.y0 * 100.0),
                width: percent(OPENING.width() * 100.0),
                height: percent(OPENING.height() * 100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.spawn((
        ChildOf(middle),
        Number,
        Text::new(word),
        face(fonts, lang, size),
        TextColor(ink),
        TextShadow {
            offset: Vec2::new(0.0, (side * 0.006).max(1.0)),
            color: shade(ink.alpha()),
        },
        TextLayout::no_wrap(),
        Pickable::IGNORE,
    ));
    let line = side * 0.066;
    if let Some(under) = under.filter(|_| line >= LEAST_LINE) {
        commands.spawn((
            ChildOf(middle),
            Under,
            Text::new(under),
            face(fonts, lang, line),
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ));
    }
}
