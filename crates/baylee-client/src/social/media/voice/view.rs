//! Voice controls in the composer, a line and the review sheet.
use super::{Files, P, codec};
use crate::{
    hud::UiFonts,
    shellkit::tokens,
    social::{
        hint_bundle,
        media::{Lang, LineKey, Press, draw::button},
        sheet as panel,
        zoom::{self, zpx},
    },
    ui_button::UiButton,
};
use bevy::{ecs::system::SystemParam, input::touch::Touch, prelude::*, ui::UiGlobalTransform};

pub(in crate::social) fn icon(c: &mut Commands, parent: Entity, ink: Color) {
    for (x, y, w, h, solid) in [
        (-3., -9., 6., 11., true),
        (-6., -5., 12., 10., false),
        (-1., 4., 2., 4., true),
        (-4., 8., 8., 1., true),
    ] {
        let entity = c
            .spawn((
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    width: zpx(w),
                    height: zpx(h),
                    left: percent(50),
                    top: percent(50),
                    margin: UiRect {
                        left: zpx(x),
                        top: zpx(y),
                        ..default()
                    },
                    border: if solid {
                        default()
                    } else {
                        UiRect {
                            left: zpx(1.5),
                            right: zpx(1.5),
                            bottom: zpx(1.5),
                            ..default()
                        }
                    },
                    border_radius: if solid {
                        BorderRadius::MAX
                    } else {
                        BorderRadius::bottom(Val::Px(12.))
                    },
                    ..default()
                },
                BorderColor::all(ink),
                BackgroundColor(if solid { ink } else { Color::NONE }),
            ))
            .id();
        c.entity(parent).add_child(entity);
    }
}

#[derive(Component)]
pub(super) struct Track(Option<LineKey>);

#[derive(Component)]
pub(super) struct Clock;

pub(super) fn live(
    host: Res<super::SocialHost>,
    zoom: Res<zoom::Zoom>,
    mut times: Query<&mut Text, With<Clock>>,
    waves: Query<(&Track, &Children)>,
    mut bars: Query<(&mut Node, &mut BackgroundColor)>,
) {
    let files = &host.files;
    let recording = files.page.recording.is_some();
    if recording {
        let label = duration(files.page.time_ms);
        for mut text in &mut times {
            if text.0 != label {
                text.0.clone_from(&label);
            }
        }
    }
    let _scope = zoom::Scope::new(*zoom);
    for (track, kids) in &waves {
        let meter = recording && track.0.is_none();
        if !meter && !files.voice.playing(track.0.as_ref()) {
            continue;
        }
        for (i, id) in kids.iter().enumerate() {
            let Ok((mut node, mut ink)) = bars.get_mut(id) else {
                continue;
            };
            if meter {
                if let Some(level) = files.page.levels.get(i) {
                    let h = zpx(3. + f32::from(*level) / 10.);
                    if node.height != h {
                        node.height = h;
                    }
                }
            } else {
                let color = if i < usize::from(files.voice.position) {
                    tokens::ACCENT
                } else {
                    tokens::MUTED
                };
                if ink.0 != color {
                    ink.0 = color;
                }
            }
        }
    }
}

#[derive(SystemParam)]
pub(in crate::social::media) struct Locator<'w, 's> {
    tracks: Query<
        'w,
        's,
        (
            &'static Track,
            &'static ComputedNode,
            &'static UiGlobalTransform,
        ),
    >,
    windows: Query<'w, 's, &'static Window, With<bevy::window::PrimaryWindow>>,
    touches: Option<Res<'w, Touches>>,
}
impl Locator<'_, '_> {
    pub fn bar(&self, key: Option<&LineKey>) -> Option<u8> {
        let window = self.windows.iter().next()?;
        let point = self
            .touches
            .as_ref()
            .and_then(|t| t.iter_just_released().next())
            .map(Touch::position)
            .or_else(|| window.cursor_position())?
            * window.scale_factor();
        let (_, node, pos) = self
            .tracks
            .iter()
            .find(|(t, n, p)| t.0.as_ref() == key && n.contains_point(**p, point))?;
        let fraction = (point.x - pos.translation.x) / node.size().x.max(1.) + 0.5;
        (0..48u8)
            .find(|i| f32::from(*i + 1) / 48. >= fraction)
            .or(Some(47))
    }
}

fn duration(ms: u32) -> String {
    format!("{}:{:02}", ms / 60_000, (ms / 1000) % 60)
}

#[allow(clippy::too_many_arguments)] // A waveform and its matching controls.
fn controls(
    c: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    files: &Files,
    key: Option<&LineKey>,
    levels: &[u8],
    ms: u32,
    dot: bool,
) -> Entity {
    let player = &files.voice;
    let active = player.playing(key);
    let recording = key.is_none() && files.page.recording.is_some();
    let row = panel::line(c);
    let word = if recording || active {
        P::VoiceStop
    } else {
        P::VoicePlay
    };
    let label = format!(
        "{}{}  {}",
        if dot { "• " } else { "" },
        word.text(lang),
        if recording {
            String::new()
        } else {
            duration(ms)
        }
    );
    button(
        c,
        fonts,
        row,
        &label,
        if recording {
            Press::Stop
        } else {
            Press::Play(key.cloned())
        },
        active || recording,
    );
    let track = c
        .spawn(Node {
            width: zpx(192.),
            max_width: percent(100),
            height: zoom::fpx(36.),
            min_height: zoom::least(),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        })
        .id();
    c.entity(track).insert(Track(key.cloned()));
    if recording {
        let time = panel::words(c, fonts, duration(ms), tokens::INK, 14.);
        c.entity(time).insert(Clock);
        c.entity(row).add_child(time);
    } else {
        c.entity(track).insert((
            UiButton,
            Press::Seek(key.cloned()),
            hint_bundle(P::VoiceSeek.text(lang)),
        ));
    }
    for (n, &level) in levels.iter().take(codec::BARS).enumerate() {
        let color = if recording || (active && n < usize::from(player.position)) {
            tokens::ACCENT
        } else {
            tokens::MUTED
        };
        let bar = c
            .spawn((
                Node {
                    height: zpx(3. + f32::from(level) / 10.),
                    width: percent(1.4),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(color),
                Pickable::IGNORE,
            ))
            .id();
        c.entity(track).add_child(bar);
    }
    c.entity(row).add_child(track);
    if !recording {
        button(
            c,
            fonts,
            row,
            ["1×", "1.5×", "2×"][player.speed],
            Press::Speed,
            false,
        );
    }
    row
}

#[allow(clippy::too_many_arguments)]
pub(in crate::social::media) fn row(
    c: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    files: &Files,
    key: &LineKey,
    description: &baylee_client_core::social::media::Description,
    own: bool,
    id: Entity,
) {
    let row = controls(
        c,
        fonts,
        lang,
        files,
        Some(key),
        &description.preview,
        description.ms,
        !own && !files.voice.heard.contains(key),
    );
    if files.history.contains_key(key) {
        button(
            c,
            fonts,
            row,
            P::VoiceMessage.text(lang),
            Press::Full(key.clone()),
            false,
        );
    }
    c.entity(id).add_child(row);
}

pub(in crate::social::media) fn sheet(
    c: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    files: &Files,
    kids: &mut Vec<Entity>,
) {
    let p = &files.page;
    if p.refused {
        kids.push(panel::words(
            c,
            fonts,
            P::VoiceRefused.text(lang).into(),
            tokens::INK,
            14.,
        ));
    } else if (p.recording.is_some() || p.samples.is_some())
        && !p.report
        && !p.delete
        && files.task.is_none()
    {
        kids.push(controls(
            c,
            fonts,
            lang,
            files,
            p.line.as_ref(),
            &p.levels,
            p.time_ms,
            false,
        ));
    }
}
