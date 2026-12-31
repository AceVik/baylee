//! The first Bevy frame continues the launch window's composition. Reuse
//! the resident front-door logo and the real readiness milestones. Nothing
//! here starts a timer or delays the hand-off to the login form.

use super::again::{self, Again};
use super::{Destination, Journey, UiButton, UiFonts, ready_word_font};
use baylee_client_core::i18n::{Lang, Phrase};
use bevy::{prelude::*, window::PrimaryWindow};

pub(super) const INK: Color = Color::srgb_u8(7, 13, 28);
const GOLD: Color = Color::srgb_u8(233, 198, 129);
const ASPECT: f32 = 1942.0 / 809.0;
const START: Vec2 = Vec2::new(0.5, 0.41);

/// One centre in screen UVs for the image and the engraved orbit. The
/// shader consumes this frame's pose before Bevy lays out the image.
#[derive(Component, PartialEq)]
pub(super) struct Origin(pub(super) Vec2);

/// Fractions of the canvas height. Match the launch window's emblem, but
/// keep the rings and the rail inside the safe area in portrait too.
pub(super) fn geometry(canvas: Vec2, failed: bool) -> Vec4 {
    let h = canvas.y.max(1.0);
    // The mark and engraved orbit are at 71% and 224/512 of the artwork's
    // diameter, respectively (standalone/opening/mac.rs, orbit.svg).
    let diameter = (0.53 * h).min(510.0).min(canvas.x * 0.85);
    let logo = diameter * 0.71 / ASPECT;
    let rail = (h * 0.40).clamp(182.0, 340.0).min(canvas.x * 0.7);
    Vec4::new(
        logo / h,
        rail / h,
        f32::from(failed),
        diameter * (224.0 / 512.0) / h,
    )
}

#[derive(Component)]
pub(super) enum Layer {
    Table,
    Login,
    Emblem,
    Tip,
    Key,
    Again,
}

#[derive(Component, Clone, Copy)]
pub(super) enum Caption {
    Status,
    Backdrop,
    Control,
    Shift,
    H,
    Plus,
    Again,
}

fn centered(y: f32) -> (Node, UiTransform, Pickable) {
    (
        Node {
            position_type: PositionType::Absolute,
            left: percent(50),
            top: percent(y),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            width: percent(90),
            column_gap: px(7),
            ..default()
        },
        UiTransform::from_translation(Val2::percent(-50.0, -50.0)),
        Pickable::IGNORE,
    )
}

fn caption(kind: Caption) -> impl Bundle {
    (
        kind,
        Text::new(""),
        TextLayout::justify(Justify::Center),
        TextColor(Color::NONE),
        Pickable::IGNORE,
    )
}

pub(super) fn mount(root: &mut ChildSpawnerCommands, logo: Handle<Image>) {
    root.spawn((
        Layer::Login,
        Node {
            position_type: PositionType::Absolute,
            top: px(0),
            left: px(0),
            width: percent(100),
            height: percent(100),
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
    ))
    .with_children(|scene| {
        scene.spawn((
            Layer::Emblem,
            Origin(START),
            centered(START.y * 100.),
            ImageNode::new(logo),
        ));
        scene
            .spawn(centered(76.6))
            .with_child(caption(Caption::Status));
        scene
            .spawn((Layer::Tip, centered(89.0)))
            .with_children(|tip| {
                for key in [Caption::Control, Caption::Shift, Caption::H] {
                    if !matches!(key, Caption::Control) {
                        tip.spawn(caption(Caption::Plus));
                    }
                    tip.spawn((
                        Layer::Key,
                        Node {
                            min_width: px(28),
                            padding: UiRect::axes(px(8), px(4)),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(6)),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BorderColor::all(Color::NONE),
                        BackgroundColor(Color::NONE),
                        Pickable::IGNORE,
                    ))
                    .with_child(caption(key));
                }
                tip.spawn((
                    caption(Caption::Backdrop),
                    Node {
                        margin: UiRect::left(px(5)),
                        ..default()
                    },
                ));
            });
        // In the tip's place, which is not there then.
        scene
            .spawn((Layer::Again, centered(89.0)))
            .with_children(|place| {
                place
                    .spawn((
                        Again,
                        UiButton,
                        Node {
                            min_height: px(crate::shellkit::tokens::HIT),
                            padding: UiRect::axes(px(22), px(9)),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(6)),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BorderColor::all(GOLD.with_alpha(0.44)),
                        BackgroundColor(Color::srgba(0.09, 0.14, 0.20, 0.86)),
                    ))
                    .with_child(caption(Caption::Again));
            });
    });
}

type Layers<'a> = (
    &'a Layer,
    &'a mut Node,
    &'a mut Visibility,
    Option<&'a mut ImageNode>,
    Option<&'a mut BackgroundColor>,
    Option<&'a mut BorderColor>,
    Option<&'a mut UiTransform>,
);

fn ease(at: f32, from: f32, to: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0., 1.);
    t * t * t * (10. + t * (6. * t - 15.))
}

/// Travel to the already laid out front-door emblem, including UI and
/// monitor scale. The logo changes pose, never the surrounding layout.
fn handoff(
    size: Vec2,
    canvas: Vec2,
    target: Option<(Vec2, f32)>,
    progress: f32,
) -> (UiTransform, f32, Vec2) {
    let mut pose = UiTransform::from_translation(Val2::percent(-50., -50.));
    let Some((center, width)) = target.filter(|(center, width)| {
        center.is_finite()
            && center.cmpgt(Vec2::ZERO).all()
            && center.cmplt(canvas).all()
            && *width > 0.
            && *width <= canvas.x
            && size.x > 0.
    }) else {
        return (pose, 1. - ease(progress, 0.05, 0.34), START);
    };
    // Arrive just before the aperture opens. Avoid showing two logos
    // sliding past one another, even at a very low rendering rate.
    let travel = ease(progress, 0.02, 0.37);
    let origin = START.lerp(center / canvas, travel);
    let offset = (origin - START) * canvas - size * 0.5;
    pose.translation = Val2::px(offset.x, offset.y);
    pose.scale = Vec2::splat(1. + (width / size.x - 1.) * travel);
    (pose, 1. - ease(progress, 0.54, 0.68), origin)
}

#[allow(clippy::too_many_arguments)] // The login cover's own components, current viewport and locale.
pub(super) fn update(
    journey: Res<Journey>,
    time: Res<Time<Real>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    fonts: Option<Res<UiFonts>>,
    assets: Res<AssetServer>,
    windows: Query<&Window, With<PrimaryWindow>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    faces: Query<
        (&ComputedNode, &UiGlobalTransform, &InheritedVisibility),
        With<crate::lobby::front::door::FrontLogoFace>,
    >,
    scale: Option<Res<UiScale>>,
    mut layers: Query<Layers>,
    mut orbit: Query<&mut Origin>,
    mut captions: Query<(&Caption, &mut Text, &mut TextFont, &mut TextColor)>,
) {
    if !journey.active() {
        return;
    }
    let login = journey.destination == Destination::Login;
    let now = time.elapsed_secs_f64();
    let progress = journey.progress(now);
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    let fade = 1. - ease(progress, 0., 0.3);
    let target = faces.single().ok().and_then(|(face, at, visible)| {
        let inv = face.inverse_scale_factor();
        (!still && visible.get()).then_some((at.translation * inv, face.size().x * inv))
    });
    let canvas = windows.single().map_or(Vec2::new(1280.0, 720.0), |w| {
        crate::hud::scale::space(w, scale.as_deref())
    });
    let lang = settings.map_or(Lang::En, |s| Lang::of(&s.lang));
    let failed = journey.error.is_some();
    // PLATFORM(mobile): the tip names keys, and a phone has none.
    let tip = !cfg!(any(target_os = "android", target_os = "ios"))
        && canvas.x >= 410.0
        && canvas.y >= 410.0
        && !failed
        && fonts
            .as_ref()
            .is_some_and(|f| assets.is_loaded_with_dependencies(f.text.id()));
    for (layer, mut node, mut visibility, image, fill, border, transform) in &mut layers {
        let show = match layer {
            Layer::Table => !login,
            Layer::Login => login,
            _ if !login => continue,
            Layer::Tip => tip,
            Layer::Again => again::offered(&journey),
            Layer::Emblem => {
                let height = geometry(canvas, failed).x * canvas.y;
                if node.height != px(height) {
                    node.height = px(height);
                    node.width = px(height * ASPECT);
                }
                let size = Vec2::new(height * ASPECT, height);
                let (pose, opacity, center) = handoff(size, canvas, target, progress);
                if let Ok(mut origin) = orbit.single_mut() {
                    origin.set_if_neq(Origin(center));
                }
                if let Some(mut transform) = transform {
                    transform.set_if_neq(pose);
                }
                if let Some(mut logo) = image {
                    let tint = Color::WHITE.with_alpha(opacity);
                    if logo.color != tint {
                        logo.color = tint;
                    }
                }
                true
            }
            Layer::Key => {
                if let Some(mut fill) = fill {
                    fill.set_if_neq(BackgroundColor(Color::srgba(0.09, 0.14, 0.20, fade * 0.86)));
                }
                if let Some(mut border) = border {
                    border.set_if_neq(BorderColor::all(GOLD.with_alpha(fade * 0.44)));
                }
                true
            }
        };
        visibility.set_if_neq(if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    if !login {
        return;
    }
    let status = if journey.departure.is_some() && !failed {
        Phrase::ArrivalReady.text(lang).to_owned()
    } else {
        super::status(&journey, now, lang)
    };
    let title_size = (canvas.y * 0.031)
        .clamp(16.0, 26.0)
        .min(canvas.x * 0.052)
        .round();
    write_captions(
        &mut captions,
        &assets,
        fonts.as_deref(),
        lang,
        &status,
        failed,
        (title_size, fade),
    );
}

fn write_captions(
    captions: &mut Query<(&Caption, &mut Text, &mut TextFont, &mut TextColor)>,
    assets: &AssetServer,
    fonts: Option<&UiFonts>,
    lang: Lang,
    status: &str,
    failed: bool,
    (title_size, fade): (f32, f32),
) {
    for (label, mut text, mut font, mut color) in captions {
        let (value, size, tint, face) = match label {
            Caption::Status if failed => (status, 16.0, Color::srgb(1.0, 0.80, 0.68), 1),
            Caption::Status => (status, title_size, Color::srgb(0.97, 0.91, 0.80), 0),
            Caption::Backdrop => (
                Phrase::RowBackdrop.text(lang),
                15.0,
                Color::srgb(0.75, 0.81, 0.86),
                1,
            ),
            Caption::Control => (
                if lang == Lang::De { "Strg" } else { "Ctrl" },
                14.0,
                GOLD,
                1,
            ),
            Caption::Shift => ("Shift", 14.0, GOLD, 1),
            Caption::H => ("H", 14.0, GOLD, 1),
            Caption::Again => (Phrase::UpdateTryAgain.text(lang), 16.0, GOLD, 1),
            Caption::Plus => ("+", 13.0, Color::srgb(0.57, 0.63, 0.70), 1),
        };
        let Some(handle) =
            ready_word_font(face, fonts, |id| assets.is_loaded_with_dependencies(id))
        else {
            color.set_if_neq(TextColor(Color::NONE));
            continue;
        };
        if text.0 != value {
            value.clone_into(&mut text.0);
        }
        let wanted = handle.into();
        if font.font != wanted {
            font.font = wanted;
        }
        if font.font_size != size.into() {
            font.font_size = size.into();
        }
        color.set_if_neq(TextColor(tint.with_alpha(fade)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logo_meets_the_real_front_door_before_fading_out() {
        let screen = Vec2::new(1920., 1080.);
        let size = Vec2::new(360., 150.);
        let target = Some((Vec2::new(960., 300.), 504.));
        let (pose, opacity, origin) = handoff(size, screen, target, 0.37);
        assert!(origin.abs_diff_eq(Vec2::new(0.5, 300. / 1080.), 0.0001));
        let (Val::Px(x), Val::Px(y)) = (pose.translation.x, pose.translation.y) else {
            unreachable!()
        };
        assert!((x + 180.).abs() < 0.01 && (y + 217.8).abs() < 0.01);
        assert!((pose.scale.x - 1.4).abs() < 0.001 && opacity > 0.999);
        assert!(handoff(size, screen, target, 1.).1 < 0.001);
        // The reduced-motion shader starts uncovering the form at 0.35.
        let (quiet, alpha, origin) = handoff(size, screen, None, 0.34);
        assert_eq!(origin, START);
        assert_eq!(quiet.scale, Vec2::ONE);
        assert!(alpha < 0.001);
    }

    #[test]
    fn logo_and_phases_fit_the_smallest_and_largest_views() {
        for (w, h) in [(320., 640.), (720., 320.), (1280., 720.), (3840., 2160.)] {
            let frame = geometry(Vec2::new(w, h), false);
            assert!(frame.x * h <= 160.01);
            assert!(frame.x * h * ASPECT <= w * 0.73);
            assert!(frame.y * h <= w * 0.71);
            assert!(frame.x > 0.0 && frame.y > 0.0);
        }
    }
}
