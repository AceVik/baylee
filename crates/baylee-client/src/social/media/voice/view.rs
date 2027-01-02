//! A recording in the conversation, and the bar that stands over the box to
//! write in while one is made, heard again and sent.
use super::{Files, P, codec};
use crate::{
    hud::{UiFonts, glyph, tf},
    shellkit::tokens,
    social::{
        hint_bundle,
        media::{
            Lang, LineKey, Press,
            draw::{Tone, busy, group, tool},
        },
        sheet as panel,
        window::ComposerRow,
        zoom::{self, fpx, z, zpx},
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

/// Stands where the box to write in stands.
#[derive(Component)]
pub(super) struct Bar;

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
                    let h = height(*level);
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

/// The bar covers the box to write in, and grows upward where its words need
/// more room.
pub(super) fn follow(
    frames: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<ComposerRow>>,
    mut bars: Query<(&mut Node, &mut Visibility, &ChildOf), With<Bar>>,
    roots: Query<&ComputedNode>,
) {
    for (mut node, mut seen, root) in &mut bars {
        let Some((frame, at, _)) = frames
            .iter()
            .find(|(frame, _, seen)| seen.get() && frame.size().min_element() > 1.)
        else {
            continue;
        };
        let Ok(root) = roots.get(root.parent()) else {
            continue;
        };
        let unit = frame.inverse_scale_factor();
        let rect = Rect::from_center_size(at.translation * unit, frame.size() * unit);
        let high = root.size().y * root.inverse_scale_factor();
        let want = [rect.min.x, high - rect.max.y, rect.width(), rect.height()].map(Val::Px);
        if [node.left, node.bottom, node.width, node.min_height] != want {
            [node.left, node.bottom, node.width, node.min_height] = want;
        }
        seen.set_if_neq(Visibility::Inherited);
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

pub(in crate::social::media) fn duration(ms: u32) -> String {
    format!("{}:{:02}", ms / 60_000, (ms / 1000) % 60)
}

fn height(level: u8) -> Val {
    zpx(3. + f32::from(level) / 12.)
}

/// The levels of a recording that is only looked at.
pub(in crate::social::media) fn still(c: &mut Commands, levels: &[u8]) -> Entity {
    let track = c
        .spawn((
            Node {
                width: zpx(150.),
                flex_shrink: 1.,
                min_width: px(0),
                height: fpx(34.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    bars(c, track, levels, |_| tokens::MUTED);
    track
}

fn bars(c: &mut Commands, track: Entity, levels: &[u8], ink: impl Fn(usize) -> Color) {
    for (n, &level) in levels.iter().take(codec::BARS).enumerate() {
        let bar = c
            .spawn((
                Node {
                    height: height(level),
                    width: percent(1.3),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(ink(n)),
                Pickable::IGNORE,
            ))
            .id();
        c.entity(track).add_child(bar);
    }
}

/// The levels of a recording, filled as far as it has played.
fn wave(
    c: &mut Commands,
    lang: Lang,
    files: &Files,
    key: Option<&LineKey>,
    levels: &[u8],
    width: Option<f32>,
) -> Entity {
    let player = &files.voice;
    let active = player.playing(key);
    let recording = key.is_none() && files.page.recording.is_some();
    let track = c
        .spawn((
            Track(key.cloned()),
            Node {
                width: width.map_or(Val::Auto, zpx),
                flex_grow: if width.is_some() { 0. } else { 1. },
                flex_shrink: 1.,
                min_width: px(0),
                height: fpx(34.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                overflow: Overflow::clip(),
                ..default()
            },
        ))
        .id();
    if !recording {
        c.entity(track).insert((
            UiButton,
            Press::Seek(key.cloned()),
            hint_bundle(P::VoiceSeek.text(lang)),
        ));
    }
    bars(c, track, levels, |n| {
        if recording || (active && n < usize::from(player.position)) {
            tokens::ACCENT
        } else {
            tokens::MUTED
        }
    });
    track
}

/// Play or stop, in a round of its own.
fn play(
    c: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    files: &Files,
    key: Option<&LineKey>,
) -> Entity {
    let (mark, word) = if files.voice.playing(key) {
        (glyph::STOP, P::VoiceStop)
    } else {
        (glyph::PLAY, P::VoicePlay)
    };
    let id = tool(
        c,
        fonts,
        mark,
        word.text(lang),
        Press::Play(key.cloned()),
        Tone::Lead,
    );
    c.entity(id)
        .entry::<Node>()
        .and_modify(|mut n| n.border_radius = BorderRadius::MAX);
    id
}

fn speed(c: &mut Commands, fonts: &UiFonts, lang: Lang, files: &Files) -> Entity {
    let label = ["1×", "1.5×", "2×"][files.voice.speed];
    c.spawn((
        UiButton,
        Press::Speed,
        Node {
            min_width: fpx(38.),
            height: fpx(26.),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::MAX,
            flex_shrink: 0.,
            ..default()
        },
        BackgroundColor(tokens::INK.with_alpha(0.1)),
        crate::ambience::Feel::tinting_to(tokens::INK.with_alpha(0.1), tokens::HOVER),
        hint_bundle(P::VoiceSpeed.text(lang)),
        children![(
            Text::new(label),
            tf(fonts, z(12.)),
            TextColor(tokens::INK),
            Pickable::IGNORE
        )],
    ))
    .id()
}

fn dot(c: &mut Commands, side: f32, ink: Color) -> Entity {
    c.spawn((
        Node {
            width: zpx(side),
            height: zpx(side),
            flex_shrink: 0.,
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(ink),
        Pickable::IGNORE,
    ))
    .id()
}

pub(in crate::social::media) fn time(c: &mut Commands, fonts: &UiFonts, ms: u32) -> Entity {
    let id = panel::words(c, fonts, duration(ms), tokens::INK, 13.);
    c.entity(id).insert(Node {
        flex_shrink: 0.,
        ..default()
    });
    id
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
    let loading = files.voice.playing(Some(key)) && !files.history.contains_key(key);
    let button = if loading {
        let turning = crate::card_loading::spinner(c, z(20.));
        let side = fpx(34.);
        group(
            c,
            &[turning],
            Node {
                width: side,
                height: side,
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        )
    } else {
        play(c, fonts, lang, files, Some(key))
    };
    let wide = if zoom::layout() == crate::settings::ChatLayout::Roomy {
        190.
    } else {
        150.
    };
    let wave = wave(c, lang, files, Some(key), &description.preview, Some(wide));
    let mut kids = vec![button, wave];
    if !own && !files.voice.heard.contains(key) {
        kids.push(dot(c, 7., tokens::ACCENT));
    }
    kids.push(time(c, fonts, description.ms));
    kids.push(speed(c, fonts, lang, files));
    let row = group(
        c,
        &kids,
        Node {
            max_width: percent(100),
            align_items: AlignItems::Center,
            column_gap: zpx(9.),
            ..default()
        },
    );
    c.entity(id).add_child(row);
}

impl Files {
    /// A recording for a conversation is made, heard and sent in the place of
    /// the box to write in, not on a sheet.
    pub(in crate::social) fn bar(&self) -> bool {
        self.page.sound && self.page.line.is_none()
    }

    /// Fill `root`, which covers the window, with the bar.
    pub(in crate::social) fn draw_bar(
        &self,
        c: &mut Commands,
        fonts: &UiFonts,
        lang: Lang,
        root: Entity,
    ) {
        let p = &self.page;
        let word = |p: P| p.text(lang);
        // Without a recording there is a note to close and nothing to lose.
        let (mark, name, tone) = if p.recording.is_some() || p.samples.is_some() {
            (glyph::TRASH, P::VoiceDiscard, Tone::Danger)
        } else {
            (glyph::CLOSE, P::CancelButton, Tone::Plain)
        };
        let mut kids = vec![tool(c, fonts, mark, word(name), Press::Cancel, tone)];
        if p.recording.is_some() {
            kids.push(dot(c, 9., tokens::DANGER));
            let clock = time(c, fonts, p.time_ms);
            c.entity(clock).insert(Clock);
            kids.push(clock);
            kids.push(wave(c, lang, self, None, &p.levels, None));
            let stop = Press::Stop;
            kids.push(tool(
                c,
                fonts,
                glyph::STOP,
                word(P::VoiceStop),
                stop,
                Tone::Lead,
            ));
        } else if self.waits() {
            kids.push(busy(c, fonts, lang, self));
        } else if let Some(said) = self.said() {
            let words = panel::words(c, fonts, word(said).into(), tokens::INK, 13.);
            c.entity(words).insert(Node {
                flex_grow: 1.,
                flex_shrink: 1.,
                flex_basis: px(0),
                padding: UiRect::vertical(zpx(6.)),
                ..default()
            });
            kids.push(words);
            if let Some(label) = self.again() {
                let mark = glyph::REFRESH;
                kids.push(tool(c, fonts, mark, word(label), Press::Send, Tone::Lead));
            }
        } else {
            kids.push(play(c, fonts, lang, self, None));
            kids.push(wave(c, lang, self, None, &p.levels, None));
            kids.push(time(c, fonts, p.time_ms));
            kids.push(speed(c, fonts, lang, self));
            if let Some(label) = self.again() {
                let mark = glyph::SEND;
                kids.push(tool(c, fonts, mark, word(label), Press::Send, Tone::Lead));
            }
        }
        let bar = c
            .spawn((
                Bar,
                Node {
                    position_type: PositionType::Absolute,
                    align_items: AlignItems::Center,
                    column_gap: zpx(8.),
                    padding: UiRect::horizontal(zpx(4.)),
                    border: UiRect::all(zpx(1.)),
                    border_radius: BorderRadius::all(zpx(tokens::RADIUS_CONTROL)),
                    ..default()
                },
                BackgroundColor(tokens::CONTROL),
                BorderColor::all(tokens::ACCENT.with_alpha(0.55)),
                crate::shellkit::surfaces::elevation_popover(),
                Pickable::default(),
                // Until it knows where the box stands.
                Visibility::Hidden,
            ))
            .add_children(&kids)
            .id();
        c.entity(root).add_child(bar);
    }
}
