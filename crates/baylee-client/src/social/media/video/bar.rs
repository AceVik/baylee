//! The bar under a video that is watched: play, the place in it, its sound.
//! Over the picture it goes away while nobody moves.
use super::{Act, Video};
use crate::{
    hud::{UiFonts, glyph, tf},
    shellkit::{pointer::Clickable, tokens},
    social::{
        fade, hint_bundle,
        media::{
            ChatUi, Files, Lang, P, Press, Sheet, SocialHost,
            draw::{Tone, tool},
            voice::duration,
        },
        zoom::{fpx, z, zpx},
    },
};
use bevy::{
    picking::{
        events::{PointerDrag, PointerDragEnd, PointerPress, PointerRelease},
        pointer::PointerButton,
    },
    prelude::*,
    ui::UiGlobalTransform,
    window::{CursorMoved, PrimaryWindow},
};
use std::time::Duration;

/// As long it stays once the pointer rests.
const REST: Duration = Duration::from_millis(2500);

/// What lies over a video that plays.
#[derive(Component, Default)]
pub(in crate::social::media) struct Aside {
    hidden: bool,
}

/// It is pressed and pulled to go elsewhere.
#[derive(Component)]
pub(in crate::social::media) struct Track;

/// What follows the time.
#[derive(Component, Clone, Copy)]
pub(in crate::social::media) enum Moves {
    Fill,
    Knob,
    Clock,
}

fn share(video: &Video) -> Val {
    percent(100. * video.at() as f32 / video.ms.max(1) as f32)
}

/// Play or hold, in the sign that says what a press does.
pub(in crate::social::media) fn toggle(
    c: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    running: bool,
    tone: Tone,
) -> Entity {
    let (mark, word) = if running {
        (glyph::PAUSE, P::VideoPause)
    } else {
        (glyph::PLAY, P::VoicePlay)
    };
    let press = Press::Act(Act::Toggle);
    tool(c, fonts, mark, word.text(lang), press, tone)
}

pub(in crate::social::media) fn build(
    c: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    files: &Files,
    height: f32,
) -> Option<Entity> {
    let video = files.page.video.as_ref()?;
    let play = toggle(c, fonts, lang, video.running, Tone::Plain);
    let clock = |c: &mut Commands, ms: u32| {
        c.spawn((
            Text::new(duration(ms)),
            tf(fonts, z(12.)),
            TextColor(tokens::INK),
            TextLayout::no_wrap(),
            Node {
                min_width: zpx(30.),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
    };
    let now = clock(c, video.at());
    c.entity(now).insert(Moves::Clock);
    let all = clock(c, video.ms);
    let track = track(c, lang, video);
    let (mark, word) = if files.muted {
        (glyph::SILENCED, P::VideoUnmute)
    } else {
        (glyph::SPEAKER, P::VideoMute)
    };
    let press = Press::Act(Act::Mute);
    let mute = tool(c, fonts, mark, word.text(lang), press, Tone::Plain);
    let bar = c
        .spawn((
            Aside::default(),
            Node {
                position_type: PositionType::Absolute,
                bottom: px(0),
                width: percent(100),
                height: Val::Px(height),
                align_items: AlignItems::Center,
                column_gap: zpx(10.),
                padding: UiRect::horizontal(zpx(14.)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.03, 0.03, 0.04, 0.78)),
            Pickable::default(),
        ))
        .add_children(&[play, now, track, all, mute])
        .id();
    Some(bar)
}

/// A thin line in a strip that is high enough for a finger.
fn track(c: &mut Commands, lang: Lang, video: &Video) -> Entity {
    let line = |width: Val, ink: Color| {
        (
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                width,
                height: zpx(4.),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(ink),
            Pickable::IGNORE,
        )
    };
    let at = share(video);
    c.spawn((
        Track,
        Clickable,
        Node {
            flex_grow: 1.,
            min_width: zpx(60.),
            height: fpx(34.),
            align_items: AlignItems::Center,
            ..default()
        },
        Pickable::default(),
        hint_bundle(P::VideoSeek.text(lang)),
        children![
            line(percent(100), tokens::INK.with_alpha(0.24)),
            (Moves::Fill, line(at, tokens::ACCENT)),
            (
                Moves::Knob,
                Node {
                    position_type: PositionType::Absolute,
                    left: at,
                    width: zpx(13.),
                    height: zpx(13.),
                    margin: UiRect::left(zpx(-6.5)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(tokens::INK),
                Pickable::IGNORE,
            ),
        ],
    ))
    .id()
}

/// The place and the time, without drawing the sheet again.
pub(in crate::social::media) fn lay(
    host: Res<SocialHost>,
    mut parts: Query<(&Moves, &mut Node, Option<&mut Text>)>,
) {
    let Some(video) = &host.files.page.video else {
        return;
    };
    let at = share(video);
    for (part, mut node, text) in &mut parts {
        match part {
            Moves::Fill if node.width != at => node.width = at,
            Moves::Knob if node.left != at => node.left = at,
            Moves::Clock => {
                let now = duration(video.at());
                if let Some(mut text) = text
                    && text.0 != now
                {
                    text.0 = now;
                }
            }
            _ => (),
        }
    }
}

/// What the hand does with the line.
#[derive(bevy::ecs::system::SystemParam)]
pub(in crate::social::media) struct Hand<'w, 's> {
    presses: Option<MessageReader<'w, 's, PointerPress>>,
    drags: Option<MessageReader<'w, 's, PointerDrag>>,
    ends: Option<MessageReader<'w, 's, PointerDragEnd>>,
    releases: Option<MessageReader<'w, 's, PointerRelease>>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
}

pub(in crate::social::media) fn hold(
    mut hand: Hand,
    tracks: Query<(&ComputedNode, &UiGlobalTransform), With<Track>>,
    mut host: ResMut<SocialHost>,
) {
    let Some(video) = &mut host.bypass_change_detection().files.page.video else {
        return;
    };
    let scale = hand.windows.iter().next().map_or(1., Window::scale_factor);
    let place = |entity: Entity, at: Vec2| {
        let (node, pos) = tracks.get(entity).ok()?;
        let share = (at.x * scale - pos.translation.x) / node.size().x.max(1.) + 0.5;
        Some(share.clamp(0., 1.))
    };
    let mut to = None;
    for press in hand.presses.iter_mut().flat_map(MessageReader::read) {
        if press.button == PointerButton::Primary
            && let Some(at) = place(press.entity, press.pointer.position)
        {
            video.held = true;
            to = Some(at);
        }
    }
    for drag in hand.drags.iter_mut().flat_map(MessageReader::read) {
        if video.held
            && let Some(at) = place(drag.entity, drag.pointer.position)
        {
            to = Some(at);
        }
    }
    if let Some(at) = to {
        video.go((at * video.ms as f32) as u32);
    }
    let ends = hand.ends.iter_mut().flat_map(MessageReader::read);
    let releases = hand.releases.iter_mut().flat_map(MessageReader::read);
    let over = ends.map(|e| e.entity).chain(releases.map(|r| r.entity));
    if over.filter(|entity| tracks.contains(*entity)).count() > 0 {
        video.held = false;
    }
}

/// What lies over the picture goes while it plays and nobody moves.
pub(in crate::social::media) fn rest(
    mut c: Commands,
    moved: Option<MessageReader<CursorMoved>>,
    touches: Option<Res<Touches>>,
    ui: Res<ChatUi>,
    mut host: ResMut<SocialHost>,
    mut over: Query<(Entity, &mut Aside)>,
) {
    let moved = moved.is_some_and(|mut moved| moved.read().count() > 0);
    let stirs = moved || touches.is_some_and(|t| t.iter().next().is_some());
    let Some(video) = &mut host.bypass_change_detection().files.page.video else {
        return;
    };
    if stirs {
        video.stir();
    }
    let hidden = ui.sheet == Some(Sheet::Media)
        && video.running
        && !video.held
        && video.stirred.elapsed() > REST;
    for (entity, mut aside) in &mut over {
        if aside.hidden != hidden {
            aside.hidden = hidden;
            fade::reveal(&mut c, entity, !hidden);
        }
    }
}
