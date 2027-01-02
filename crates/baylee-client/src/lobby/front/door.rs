//! The front door's frame around the card (`DESIGN-v5` §3, §2.7): the
//! logo, the tagline, the text row, the colophon and the About sheet — and
//! where each stands in each size class.
//!
//! Principle 8: the notices travel with the door. Every face at every size
//! class carries a colophon on a mist plate: on Wide and Vast the full text
//! (the build, the Fan Content Policy's notice word for word, Scryfall's
//! credit, the source link) and the QR code; on the smaller classes the
//! one-line colophon, whose notice opens the About sheet with the full
//! text one press away (`docs/history/2026-10-01-legal.md` §"The front
//! door's notices (WP1, 2026-10-07)"). No text stands on the painting
//! without a mist plate (§2.2).

#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::super::*;
use super::keys;
use super::{FAN_CONTENT_NOTICE, FrontPress, source_address};
use crate::lobby::season::snow::Glass;
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::focus::Stop;
use crate::shellkit::look::{self, Hour};
use crate::shellkit::metrics::px_fixed;
use crate::shellkit::role::Role;
use crate::shellkit::{surfaces, tokens};
use baylee_client_core::padmap::Door;

/// Whether the full colophon (and the QR) stands under the card: on Wide
/// and Vast, where the window is tall enough to hold it beside the card
/// and the text row (an 820-px tablet takes the one-line colophon and
/// About, as the smaller classes do).
pub(super) fn full_colophon(kit: Kit, height: f32) -> bool {
    matches!(kit.m.frame, Frame::Wide | Frame::Vast) && height >= FULL_COLOPHON_HEIGHT
}

/// The least window height (logical px) the full colophon stands in.
pub(in crate::lobby) const FULL_COLOPHON_HEIGHT: f32 = 900.0;

/// Bottom inset (logical px) shared by the bottom-left version pill, the
/// bottom-center colophon box, and the bottom-right info pill so all three
/// bottom edges sit flush on one horizontal line.
pub(crate) const FOOTER_BOTTOM: f32 = 10.0;

/// Fixed height of the bottom-left version pill and bottom-right info pill.
pub(crate) const FOOTER_PILL_H: f32 = 28.0;

/// Leading release-tag glyph (`fa-tag`, `U+F02B`) inside the bottom-left version badge.
pub(crate) const VERSION_TAG_GLYPH: char = '\u{f02b}';

/// Airy 3-stop smoked cut-glass gradient for bottom colophon and tagline mist plates.
///
/// Paired with `BackgroundColor(Color::NONE)` so Bevy 0.20 draws a single airy
/// glass quad over the animated world vista.
pub(crate) fn glass_mist_gradient(look: &look::Look) -> BackgroundGradient {
    use bevy::ui::{ColorStop, InterpolationColorSpace, LinearGradient};
    let [head, middle, foot] = look.plate.pane;
    BackgroundGradient::from(
        LinearGradient::to_bottom(vec![
            ColorStop::percent(head, 0.0),
            ColorStop::percent(middle, 50.0),
            ColorStop::percent(foot, 100.0),
        ])
        .in_color_space(InterpolationColorSpace::Srgba),
    )
}

/// Subtle directional specular glass border for mist and colophon plates.
pub(crate) const fn glass_mist_border(look: &look::Look) -> BorderColor {
    let [top, side, bottom] = look.plate.pane_rim;
    BorderColor {
        top,
        right: side,
        bottom,
        left: side,
    }
}

/// A mist plate holding a row of things that would stand on the painting.
fn plate(commands: &mut Commands, kit: Kit) -> Entity {
    commands
        .spawn((
            Role::Mist,
            Node {
                padding: UiRect::axes(kit.m.px(10.0), kit.m.px(2.0)),
                column_gap: kit.m.px(2.0),
                row_gap: kit.m.px(2.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_wrap: FlexWrap::Wrap,
                max_width: Val::Percent(100.0),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            glass_mist_gradient(kit.look()),
            glass_mist_border(kit.look()),
            surfaces::elevation_control(),
            Pickable::IGNORE,
        ))
        .id()
}

/// Retains the front-door emblem's smooth warmth (`-1.0` pressed .. `0.0`
/// resting .. `+1.0` hovered/focused) across UI rebuilds without layout shift.
#[derive(Resource, Default, Clone, Copy, Debug)]
pub(crate) struct FrontLogoMemory {
    warmth: f32,
}

#[derive(Component)]
pub(crate) struct FrontLogoButton(Option<f32>);

#[derive(Component)]
pub(crate) struct FrontLogoFace;

#[derive(Component)]
pub(crate) struct FrontLogoAura;

fn logo_aura_gradient(hot: f32) -> BackgroundGradient {
    use bevy::ui::{
        ColorStop, InterpolationColorSpace, RadialGradient, RadialGradientShape, UiPosition,
    };
    let a = hot.clamp(0.0, 1.0);
    BackgroundGradient::from(
        RadialGradient::new(
            UiPosition::CENTER.at_y(Val::Percent(2.0)),
            RadialGradientShape::Ellipse(Val::Percent(46.0), Val::Percent(43.0)),
            vec![
                ColorStop::percent(Color::srgba(1.0, 0.85, 0.48, 0.34 * a), 0.0),
                ColorStop::percent(Color::srgba(0.96, 0.72, 0.32, 0.14 * a), 52.0),
                ColorStop::percent(Color::srgba(0.96, 0.72, 0.32, 0.0), 100.0),
            ],
        )
        .in_color_space(InterpolationColorSpace::Srgba),
    )
}

pub(crate) fn logo_face_color(warmth: f32) -> Color {
    let w = warmth.clamp(-1.0, 1.0);
    if w >= 0.0 {
        Color::LinearRgba(LinearRgba::new(
            1.0 + 0.28 * w,
            1.0 + 0.18 * w,
            1.0 + 0.02 * w,
            1.0,
        ))
    } else {
        let sink = -w;
        Color::LinearRgba(LinearRgba::new(
            1.0 - 0.10 * sink,
            1.0 - 0.12 * sink,
            1.0 - 0.16 * sink,
            1.0,
        ))
    }
}

fn spawn_logo_layers(commands: &mut Commands, logo: Handle<Image>) -> [Entity; 5] {
    use bevy::ui::{
        ColorStop, InterpolationColorSpace, RadialGradient, RadialGradientShape, UiPosition,
    };
    let veil = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(-10.0),
                right: Val::Percent(-10.0),
                top: Val::Percent(-8.0),
                bottom: Val::Percent(-14.0),
                ..default()
            },
            BackgroundGradient::from(
                RadialGradient::new(
                    UiPosition::CENTER.at_y(Val::Percent(4.0)),
                    RadialGradientShape::Ellipse(Val::Percent(47.0), Val::Percent(45.0)),
                    vec![
                        ColorStop::percent(Color::srgba(0.01, 0.02, 0.05, 0.48), 0.0),
                        ColorStop::percent(Color::srgba(0.01, 0.02, 0.05, 0.24), 52.0),
                        ColorStop::percent(Color::srgba(0.01, 0.02, 0.05, 0.0), 100.0),
                    ],
                )
                .in_color_space(InterpolationColorSpace::Srgba),
            ),
            Pickable::IGNORE,
        ))
        .id();
    let silhouette = |commands: &mut Commands, y_px: f32, color: Color, img: Handle<Image>| {
        commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px_fixed(0.0),
                    top: px_fixed(y_px),
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                ImageNode {
                    image: img,
                    color,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id()
    };
    let deep = silhouette(
        commands,
        11.0,
        Color::srgba(0.01, 0.01, 0.02, 0.36),
        logo.clone(),
    );
    let contact = silhouette(
        commands,
        5.0,
        Color::srgba(0.02, 0.02, 0.04, 0.68),
        logo.clone(),
    );
    let aura = commands
        .spawn((
            FrontLogoAura,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(-8.0),
                right: Val::Percent(-8.0),
                top: Val::Percent(-10.0),
                bottom: Val::Percent(-10.0),
                ..default()
            },
            logo_aura_gradient(0.0),
            Pickable::IGNORE,
        ))
        .id();
    let crisp = commands
        .spawn((
            FrontLogoFace,
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(0.0),
                top: px_fixed(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            ImageNode::new(logo),
            Pickable::IGNORE,
        ))
        .id();
    [veil, deep, contact, aura, crisp]
}

/// Builds the Login screen's Baylee emblem button with true silhouette drop
/// shadows (two offset dark-silhouette `ImageNode` layers + soft elliptical
/// radial dark-veil backdrop) and zero rectangular button box or layout shift.
pub(super) fn front_logo(
    commands: &mut Commands,
    state: &LobbyState,
    logo: Handle<Image>,
    logo_width: f32,
) -> Entity {
    let name = Phrase::MemorialOpen.text(state.lobby.lang());
    let mut a11y = accesskit::Node::new(accesskit::Role::Button);
    a11y.set_label(name);
    let brand = commands
        .spawn((
            super::super::memorial::Cloud { front: true },
            FrontLogoButton(None),
            crate::ui_button::UiButton,
            Role::Hit,
            Name::new(name.to_owned()),
            bevy::a11y::AccessibilityNode(a11y),
            Press::Memorial(super::super::memorial::MemorialPress::Open),
            Stop::new(keys::table_of(state).name, "baylee"),
            UiTransform::default(),
            BackgroundColor(Color::NONE),
            Node {
                width: px_fixed(logo_width),
                max_width: Val::Percent(100.0),
                aspect_ratio: Some(super::LOGO_ASPECT),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                ..default()
            },
        ))
        .id();
    let layers = spawn_logo_layers(commands, logo);
    commands.entity(brand).add_children(&layers);
    brand
}

/// Smoothly animates the Login emblem's warm luminous lift and radial aura on
/// hover/focus and subtle settle on press, staying completely quiet at rest.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn animate_front_logo(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    quality: Option<Res<crate::quality::InUse>>,
    state: Res<LobbyState>,
    focus: Res<bevy::input_focus::InputFocus>,
    ring: Res<bevy::input_focus::InputFocusVisible>,
    mut memory: ResMut<FrontLogoMemory>,
    mut buttons: Query<(
        Entity,
        &mut FrontLogoButton,
        &bevy::picking::hover::Hovered,
        Has<bevy::ui::Pressed>,
        Option<&bevy::picking::hover::PickingInteraction>,
        &Children,
    )>,
    mut faces: Query<&mut ImageNode, With<FrontLogoFace>>,
    mut auras: Query<(&mut BackgroundGradient, &mut Visibility), With<FrontLogoAura>>,
) {
    if buttons.is_empty() {
        if memory.warmth.abs() > f32::EPSILON {
            memory.bypass_change_detection().warmth = 0.0;
        }
        return;
    }
    let mut target = 0.0_f32;
    if !state.memorial.open {
        for (e, _, hovered, pressed, pick, _) in &buttons {
            if pressed
                || matches!(
                    pick,
                    Some(bevy::picking::hover::PickingInteraction::Pressed)
                )
            {
                target = -1.0;
                break;
            }
            if hovered.0
                || matches!(
                    pick,
                    Some(bevy::picking::hover::PickingInteraction::Hovered)
                )
                || (ring.0 && focus.get() == Some(e))
            {
                target = 1.0;
            }
        }
    }
    let still = crate::quality::ambient_still(
        prefs.is_some_and(|p| p.all().reduce_motion),
        quality.as_deref(),
    );
    let dt = if time.delta_secs().is_finite() {
        time.delta_secs().clamp(0.0, 0.1)
    } else {
        0.0
    };
    let current = memory.warmth;
    let next = if still || (current - target).abs() < 0.001 {
        target
    } else {
        let step = 1.0 - (-12.0 * dt).exp();
        let cand = current + (target - current) * step;
        if (cand - target).abs() < 0.001 {
            target
        } else {
            cand
        }
    };
    if next.to_bits() != current.to_bits() {
        memory.bypass_change_detection().warmth = next;
    }
    for (_, mut painted, _, _, _, children) in &mut buttons {
        if painted
            .0
            .is_some_and(|last| last.to_bits() == next.to_bits())
        {
            continue;
        }
        if painted.0.is_none() && next == 0.0 {
            painted.0 = Some(0.0);
            continue;
        }
        painted.0 = Some(next);
        let want_face = logo_face_color(next);
        let hot = next.max(0.0);
        let want_vis = if hot > 0.002 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let want_aura = logo_aura_gradient(hot);
        for child in children.iter() {
            if let Ok(mut img) = faces.get_mut(child)
                && img.color != want_face
            {
                img.color = want_face;
            }
            if let Ok((mut grad, mut vis)) = auras.get_mut(child) {
                vis.set_if_neq(want_vis);
                if hot > 0.002 {
                    grad.set_if_neq(want_aura.clone());
                }
            }
        }
    }
}

/// How a [`link`] reads.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::lobby) enum Look {
    /// An address or a door to more text: underlined.
    Underlined,
}

/// A word on a mist plate a press reaches: a ghost button in the kit's hit
/// area.
pub(in crate::lobby) fn link(
    commands: &mut Commands,
    kit: Kit,
    text: &str,
    look: Look,
    action: impl Bundle,
) -> Entity {
    // A link, not a button: it reads as words (an address may be long), so
    // it holds no button's label budget; its hit area is the kit's.
    let face = commands
        .spawn((
            Node {
                // Room either side of the word, so the chosen language's
                // ground does not end at its letters (owner, 09.10.2026).
                padding: UiRect::axes(kit.m.px(12.0), px_fixed(0.0)),
                min_height: px_fixed(kit.m.control * 0.8),
                flex_grow: 1.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .id();
    let mut words = commands.spawn((
        Text::new(text),
        crate::hud::tf(kit.fonts, kit.m.small),
        TextColor(kit.look().ink),
        TextLayout::no_wrap(),
        Pickable::IGNORE,
    ));
    if look == Look::Underlined {
        words.insert((Underline, UnderlineColor(kit.look().ink)));
    }
    let words = words.id();
    commands.entity(face).add_child(words);
    let wrapper = controls::hit(commands, kit, face, action);
    commands
        .entity(face)
        .insert(crate::ambience::Feel::rising_to(
            Color::NONE,
            kit.look().hover,
        ));
    wrapper
}

/// A separator dot between links.
fn sep(commands: &mut Commands, kit: Kit) -> Entity {
    controls::label(commands, kit, "\u{b7}", kit.m.small, kit.look().ink)
}

/// Compact square icon button (`30x30` px) for the utility header bar (Music,
/// Settings), matching the height and border of the Language Dropdown.
pub(in crate::lobby) fn header_icon_btn(
    commands: &mut Commands,
    kit: Kit,
    glyph: char,
    active: bool,
    hint: &str,
    action: impl Bundle,
) -> Entity {
    let h = px_fixed(kit.m.control * 0.78);
    let bg = if active {
        kit.look().plate.on
    } else {
        kit.look().plate.rest
    };
    let hot = kit.look().plate.hot;
    let border = if active {
        kit.look().accent.with_alpha(0.55)
    } else {
        kit.look().plate.rim
    };
    let face = commands
        .spawn((
            Role::Button,
            Node {
                width: h,
                min_height: h,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border),
            surfaces::elevation_control(),
            crate::ambience::Feel::tinting_to(bg, hot),
            crate::ambience::FeelBorder {
                rest: border,
                hot: kit.look().accent.with_alpha(0.70),
                press: kit.look().accent,
            },
            crate::ambience::FeelShadow,
            crate::ambience::ClickPulse::accent(kit.look(), kit.look().accent, true),
            crate::shellkit::sheen::Sheen,
            crate::shellkit::look::Kept(kit.m.hour),
            super::super::hint::HoverHint(hint.to_string()),
        ))
        .id();
    let icon = commands
        .spawn((
            Text::new(glyph.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.88),
            TextColor(if active {
                kit.look().accent
            } else {
                kit.look().ink
            }),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(face).add_child(icon);
    controls::hit(commands, kit, face, action)
}

/// Top-right utility cluster anchored to the top-right corner of the window
/// on the Login screen (`!state.central_ready()`).
pub(super) fn top_right_controls(
    commands: &mut Commands,
    state: &LobbyState,
    mut kit: Kit,
    music_on: bool,
) -> Entity {
    if kit.m.touch() && !kit.m.on_a_phones_glass() {
        // Keep the five adjacent targets separate on a tablet's scaled
        // canvas and size the language badge to match its neighbours.
        kit.m.hit = kit.m.hit.max(66.);
        kit.m.control = kit.m.control.max(74.);
        kit.m.small = kit.m.small.max(20.);
    }
    let holder = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px_fixed(14.0),
                right: px_fixed(16.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexEnd,
                ..default()
            },
            GlobalZIndex(tokens::z::PAGE + 1),
            Pickable::IGNORE,
        ))
        .id();
    let cluster = header_controls(commands, state, kit, music_on);
    // The public ladder, readable without an account, stands with the
    // corner's other tools rather than among the community's links.
    let table = keys::table_of(state).name;
    let ladder = header_icon_btn(
        commands,
        kit,
        crate::hud::glyph::TROPHY,
        false,
        Phrase::RankedBoard.text(state.lobby.lang()),
        (
            Press::Ranked(crate::lobby::ranked::Action::Open),
            Stop::new(table, "ranked"),
        ),
    );
    commands.entity(cluster).insert_children(0, &[ladder]);
    commands.entity(holder).add_child(cluster);
    holder
}

/// Top-right utility cluster: Music toggle, Language Dropdown (with flag icon
/// + animated popover), Settings and the application quit button.
pub(in crate::lobby) fn header_controls(
    commands: &mut Commands,
    state: &LobbyState,
    kit: Kit,
    music_on: bool,
) -> Entity {
    let lang = state.lobby.lang();
    let table = keys::table_of(state).name;
    let cluster = commands
        .spawn((
            super::super::hint::HeaderHintScope,
            Node {
                align_items: AlignItems::Center,
                justify_content: if kit.m.frame == Frame::Phone {
                    JustifyContent::Center
                } else {
                    JustifyContent::FlexEnd
                },
                column_gap: kit.m.px(6.0),
                row_gap: kit.m.px(4.0),
                flex_wrap: FlexWrap::Wrap,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let music_hint = if music_on {
        Phrase::MusicPlaying.text(lang)
    } else {
        Phrase::MusicSilent.text(lang)
    };
    let music = header_icon_btn(
        commands,
        kit,
        '\u{f001}',
        music_on,
        music_hint,
        (
            Press::Shared(SharedPress::ToggleMusic),
            Stop::new(table, "music"),
        ),
    );
    if let Some(mark) = crate::staging::mark(commands, kit, lang) {
        commands.entity(cluster).add_child(mark);
    }
    if let Some(test) = crate::testversion::badge(commands, kit, lang) {
        commands.entity(cluster).add_child(test);
    } else if kit.m.frame == Frame::Phone {
        // The left pane is cut to these four. Broken by a fraction of a point,
        // the way out stood behind the links of the row below.
        commands
            .entity(cluster)
            .entry::<Node>()
            .and_modify(|mut node| node.flex_wrap = FlexWrap::NoWrap);
    }
    let lang_btn = lang_dropdown(commands, state, kit, table);
    let settings = header_icon_btn(
        commands,
        kit,
        '\u{f013}',
        false,
        Phrase::Settings.text(lang),
        (
            Press::Settings(SettingsPress::OpenSettings),
            Stop::new(table, "settings"),
        ),
    );
    crate::shellkit::prompt::below(commands, kit, settings, Door::Menu.into());
    commands
        .entity(cluster)
        .add_children(&[music, lang_btn, settings]);
    // Under the button its right edge would leave a phone too little room.
    if kit.m.frame == Frame::Compact {
        let menu = crate::lobby::languages::front(commands, kit, table, lang, state.front_menu);
        commands.entity(cluster).add_child(menu);
    }
    let quit = header_icon_btn(
        commands,
        kit,
        '\u{f011}',
        false,
        Phrase::ShellQuit.text(lang),
        (
            Press::Header(crate::lobby::HeaderPress::Quit),
            Stop::new(table, "quit"),
        ),
    );
    commands.entity(cluster).add_child(quit);
    cluster
}

/// Language dropdown button and animated downward popover menu.
pub(in crate::lobby) fn lang_dropdown(
    commands: &mut Commands,
    state: &LobbyState,
    kit: Kit,
    table: &'static str,
) -> Entity {
    let lang = state.lobby.lang();
    let open = state.front_menu;
    let holder = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let trigger_bg = if open {
        kit.look().plate.on
    } else {
        kit.look().plate.rest
    };
    let trigger_hot = kit.look().plate.hot;
    let trigger_border = if open {
        kit.look().accent.with_alpha(0.70)
    } else {
        kit.look().plate.rim
    };
    let face = commands
        .spawn((
            Role::Button,
            Node {
                min_height: px_fixed(kit.m.control * 0.78),
                padding: UiRect::axes(kit.m.px(10.0), px_fixed(0.0)),
                column_gap: kit.m.px(6.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(trigger_bg),
            BorderColor::all(trigger_border),
            surfaces::elevation_control(),
            crate::ambience::Feel::tinting_to(trigger_bg, trigger_hot),
            crate::ambience::FeelBorder {
                rest: trigger_border,
                hot: kit.look().accent.with_alpha(0.70),
                press: kit.look().accent,
            },
            crate::ambience::FeelShadow,
            crate::ambience::ClickPulse::accent(kit.look(), kit.look().accent, true),
            crate::shellkit::sheen::Sheen,
            crate::shellkit::look::Kept(kit.m.hour),
            super::super::hint::HoverHint(Phrase::Language.text(lang).to_string()),
        ))
        .id();
    let code = crate::lobby::languages::badge(commands, kit, lang);
    let chevron = commands
        .spawn((
            Text::new(if open { "\u{f077}" } else { "\u{f078}" }),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.76),
            TextColor(if open {
                kit.look().accent
            } else {
                kit.look().muted
            }),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(face).add_children(&[code, chevron]);
    let trigger = controls::hit(
        commands,
        kit,
        face,
        (
            Press::Front(FrontPress::FrontMenu),
            Stop::new(table, "lang"),
        ),
    );
    commands.entity(holder).add_child(trigger);
    if kit.m.frame != Frame::Compact {
        let menu = crate::lobby::languages::front(commands, kit, table, lang, open);
        commands.entity(holder).add_child(menu);
    }
    holder
}

/// How a door under the sign-in reads: its ground at rest and under the
/// pointer, its rim, and the mark before its word.
struct DoorLook {
    rest: Color,
    hot: Color,
    rim: Color,
    glyph: char,
    glyph_size: f32,
}

/// A door under the sign-in: a whole row's width, at the height and in the
/// type of the others, told apart by its ground and its mark.
fn door(
    commands: &mut Commands,
    kit: Kit,
    text: &str,
    look: &DoorLook,
    action: impl Bundle,
) -> Entity {
    let face = commands
        .spawn((
            Role::Button,
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(kit.m.px(13.0), px_fixed(0.0)),
                min_height: px_fixed(kit.m.control * 0.88),
                column_gap: kit.m.px(7.0),
                flex_grow: 1.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(look.rest),
            BorderColor::all(look.rim),
            surfaces::elevation_control(),
            crate::ambience::Feel::tinting_to(look.rest, look.hot),
            crate::ambience::FeelBorder {
                rest: look.rim,
                hot: kit.look().accent,
                press: kit.look().primary_edge,
            },
            crate::ambience::FeelShadow,
            crate::ambience::ClickPulse::accent(kit.look(), kit.look().accent, true),
            crate::shellkit::sheen::Sheen,
            crate::shellkit::look::Kept(kit.m.hour),
        ))
        .id();
    let icon = commands
        .spawn((
            Text::new(look.glyph.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.small * look.glyph_size),
            TextColor(kit.look().accent),
            Pickable::IGNORE,
        ))
        .id();
    let words = commands
        .spawn((
            Text::new(text),
            crate::hud::tf_bold(kit.fonts, kit.m.small),
            TextColor(kit.look().ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(face).add_children(&[icon, words]);
    let wrapper = controls::hit(commands, kit, face, action);
    commands
        .entity(wrapper)
        .entry::<Node>()
        .and_modify(|mut node| node.width = Val::Percent(100.0));
    wrapper
}

/// Styled "Register" CTA button sharing the bottom row of the Login form
/// with [`offline_cta`].
pub(super) fn register_cta(
    commands: &mut Commands,
    kit: Kit,
    text: &str,
    action: impl Bundle,
) -> Entity {
    let (rest, hot) = tinted(kit, kit.look().primary_edge);
    let look = DoorLook {
        rest,
        hot,
        rim: kit.look().primary_edge.with_alpha(0.62),
        glyph: '\u{f234}',
        glyph_size: 0.88,
    };
    door(commands, kit, text, &look, action)
}

/// Prominent "Play offline" action button sharing the bottom row of the
/// Login form.
pub(super) fn offline_cta(
    commands: &mut Commands,
    kit: Kit,
    text: &str,
    action: impl Bundle,
) -> Entity {
    let (rest, hot) = tinted(kit, kit.look().accent);
    let look = DoorLook {
        rest,
        hot,
        rim: kit.look().accent.with_alpha(0.56),
        glyph: '\u{f04b}',
        glyph_size: 0.86,
    };
    door(commands, kit, text, &look, action)
}

/// The row under those two on the form with no `‹`: the quietest of the
/// three, because signing in is what this form is for.
pub(super) fn onward_cta(
    commands: &mut Commands,
    kit: Kit,
    text: &str,
    action: impl Bundle,
) -> Entity {
    let look = DoorLook {
        rest: kit.look().plate.rest,
        hot: kit.look().plate.hot,
        rim: kit.look().plate.rim,
        glyph: '\u{f061}',
        glyph_size: 0.84,
    };
    door(commands, kit, text, &look, action)
}

/// The one-line colophon (§3), on every face below Wide: the notice in the
/// policy's own short words (its full text one press away, on About),
/// Scryfall's credit, and the source (the address itself on About, with its
/// code). One line at 640 px. The build stands under the text row
/// ([`version_line`], owner 09.10.2026).
pub(super) fn one_line(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    use crate::lobby::source::ExternalLink;
    let lang = state.lobby.lang();
    let table = keys::table_of(state).name;
    let row = plate(commands, kit);
    commands
        .entity(row)
        .insert(Glass::bare(tokens::RADIUS_CONTROL));
    if kit.m.frame == Frame::Phone {
        // A phone is wide enough for the line, and the panel above it counts
        // on one row: a plate exactly as wide as its words broke them in two
        // by the last fraction of a point.
        commands
            .entity(row)
            .entry::<Node>()
            .and_modify(|mut node| node.flex_wrap = FlexWrap::NoWrap);
    }
    let notice = super::links::hyperlink(
        commands,
        kit,
        '\u{f05a}',
        Phrase::ColophonNotice.text(lang),
        true,
        (
            Press::Front(FrontPress::About(true)),
            Stop::new(table, "notice"),
        ),
    );
    let credit = super::links::hyperlink(
        commands,
        kit,
        super::links::EXTERNAL_ICON,
        Phrase::ColophonScryfall.text(lang),
        true,
        Press::Front(FrontPress::OpenExternal(ExternalLink::Scryfall)),
    );
    // The link opens the address the gateway gave only where it passed the
    // check at the door; else it opens About, which says it as text.
    let source = super::links::hyperlink(
        commands,
        kit,
        '\u{f126}',
        Phrase::ColophonSource.text(lang),
        true,
        (
            Press::Front(if state.source_code.is_some() {
                FrontPress::OpenSource
            } else {
                FrontPress::About(true)
            }),
            Stop::new(table, "source"),
        ),
    );
    let parts = [notice, credit, source];
    for (i, part) in parts.into_iter().enumerate() {
        if i > 0 {
            let s = sep(commands, kit);
            commands.entity(row).add_child(s);
        }
        commands.entity(row).add_child(part);
    }
    row
}

/// The full colophon (Wide, Vast): the Fan Content notice word for word and
/// Scryfall's credit, set as a short centred paragraph on a mist plate
/// rather than run into one long line (owner, 09.10.2026), with inline styled
/// hyperlinks on `Fan Content Policy` and `Scryfall`.
pub(super) fn full(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    use crate::lobby::source::ExternalLink;
    let lang = state.lobby.lang();
    let holder = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                padding: UiRect {
                    left: kit.m.px(8.0),
                    right: kit.m.px(8.0),
                    top: px_fixed(2.0),
                    bottom: px_fixed(FOOTER_BOTTOM),
                },
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let words = commands
        .spawn((
            Role::Mist,
            Glass::ledge(tokens::RADIUS_CONTROL),
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                // About two lines of the notice: a paragraph, not a ribbon
                // across the window. A definite width, so the notice is
                // measured wrapped and the plate holds all its lines.
                width: Val::Percent(100.0),
                max_width: kit.m.px(COLOPHON_MEASURE),
                padding: UiRect::axes(kit.m.px(16.0), kit.m.px(8.0)),
                row_gap: kit.m.px(4.0),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            glass_mist_gradient(kit.look()),
            glass_mist_border(kit.look()),
            surfaces::elevation_control(),
            Pickable {
                should_block_lower: false,
                is_hoverable: true,
            },
        ))
        .id();
    let notice = super::links::prose_with_inline_links(
        commands,
        kit,
        FAN_CONTENT_NOTICE,
        &[(
            "Fan Content Policy",
            FrontPress::OpenExternal(ExternalLink::FanContentPolicy),
        )],
        Justify::Center,
        true,
    );
    let credit = super::links::prose_with_inline_links(
        commands,
        kit,
        Phrase::ScryfallCredit.text(lang),
        &[("Scryfall", FrontPress::OpenExternal(ExternalLink::Scryfall))],
        Justify::Center,
        true,
    );
    commands.entity(words).add_children(&[notice, credit]);
    commands.entity(holder).add_child(words);
    holder
}

/// How wide the full colophon's paragraph runs at the default step: the
/// notice in two lines at 1920 px.
const COLOPHON_MEASURE: f32 = 760.0;

/// The community group's appearance and keyboard scope. Gateway probes
/// never change these.
#[derive(Component, PartialEq)]
pub(in crate::lobby) struct CommunityRow {
    metrics: crate::shellkit::ShellMetrics,
    lang: Lang,
    table: &'static str,
    full_colophon: bool,
    has_source: bool,
}

impl CommunityRow {
    pub(in crate::lobby) fn identity(state: &LobbyState, kit: Kit, height: f32) -> Self {
        Self {
            metrics: kit.m,
            lang: kit.lang(),
            table: keys::table_of(state).name,
            full_colophon: full_colophon(kit, height),
            has_source: state.source_code.is_some(),
        }
    }
}

/// Community links below the front-door card open a QR-code dialog.
pub(super) fn community_row(
    commands: &mut Commands,
    state: &LobbyState,
    kit: Kit,
    height: f32,
) -> Entity {
    use super::CommunityKind;
    let key = CommunityRow::identity(state, kit, height);
    let (lang, table, full_colophon, has_source) =
        (key.lang, key.table, key.full_colophon, key.has_source);
    let row = commands
        .spawn((
            key,
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: kit.m.px(8.0),
                row_gap: kit.m.px(6.0),
                flex_wrap: FlexWrap::Wrap,
                max_width: Val::Percent(100.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let whatsapp = community_pill(
        commands,
        kit,
        Phrase::WhatsAppCommunity.text(lang),
        "\u{f086}",
        WHATSAPP_GREEN,
        WHATSAPP_GREEN.with_alpha(0.60),
        (
            Press::Front(FrontPress::OpenCommunityDialog(CommunityKind::WhatsApp)),
            Stop::new(table, "whatsapp"),
        ),
    );
    let discord = community_pill(
        commands,
        kit,
        Phrase::DiscordCommunity.text(lang),
        "\u{f500}",
        DISCORD_ACCENT,
        DISCORD_ACCENT.with_alpha(0.60),
        (
            Press::Front(FrontPress::OpenCommunityDialog(CommunityKind::Discord)),
            Stop::new(table, "discord"),
        ),
    );
    commands
        .entity(discord)
        .insert((Beckon(kit.m.hour), BoxShadow(vec![glow(kit.m.hour, 0.0)])))
        .entry::<Node>()
        .and_modify(|mut node| {
            node.border_radius = BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL));
        });
    commands.entity(row).add_children(&[whatsapp, discord]);

    if has_source {
        let github_stop = if full_colophon { "source" } else { "github" };
        let github = community_pill(
            commands,
            kit,
            "GitHub",
            "\u{f126}",
            GITHUB_ACCENT,
            GITHUB_ACCENT.with_alpha(0.55),
            (
                Press::Front(FrontPress::OpenCommunityDialog(CommunityKind::GitHub)),
                Stop::new(table, github_stop),
            ),
        );
        commands.entity(row).add_child(github);
    }

    let website = community_pill(
        commands,
        kit,
        Phrase::CentralWebsite.text(lang),
        "\u{f0ac}",
        kit.look().accent,
        kit.look().accent.with_alpha(0.60),
        (
            Press::Front(FrontPress::OpenCommunityDialog(CommunityKind::Website)),
            Stop::new(table, "website"),
        ),
    );
    commands.entity(row).add_child(website);
    row
}

const WHATSAPP_GREEN: Color = Color::srgb(0.32, 0.82, 0.49);
const DISCORD_ACCENT: Color = Color::srgb(0.52, 0.62, 0.98);
const GITHUB_ACCENT: Color = Color::srgb(0.82, 0.88, 0.96);

/// A plate with a little of a colour of its own in it: at rest, and under the
/// pointer.
fn tinted(kit: Kit, tint: Color) -> (Color, Color) {
    let with = |ground: Color, share: f32| {
        crate::ambience::blend(ground, tint.with_alpha(ground.alpha()), share)
    };
    let plate = &kit.look().plate;
    (with(plate.rest, 0.10), with(plate.hot, 0.12))
}

fn community_pill(
    commands: &mut Commands,
    kit: Kit,
    label_text: &str,
    icon_glyph: &str,
    accent: Color,
    border: Color,
    action: impl Bundle,
) -> Entity {
    let (bg, hot) = tinted(kit, accent);
    // A phone has the width of the logo for four of them: its mark alone,
    // named by the dialog it opens and, held, by its hint.
    let mark_only = kit.m.frame == Frame::Phone;
    let (side, inset) = if mark_only {
        (px_fixed(kit.m.control), px_fixed(0.0))
    } else {
        (Val::Auto, kit.m.px(12.0))
    };
    let face = commands
        .spawn((
            Role::Pill,
            Glass::bare(tokens::RADIUS_CONTROL),
            Node {
                width: side,
                min_height: px_fixed(kit.m.control * if mark_only { 1.0 } else { 0.82 }),
                padding: UiRect::axes(inset, px_fixed(0.0)),
                column_gap: kit.m.px(7.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border),
            surfaces::elevation_control(),
            crate::ambience::Feel::tinting_to(bg, hot),
            crate::ambience::FeelBorder {
                rest: border,
                hot: accent,
                press: kit.look().primary_edge,
            },
            crate::ambience::FeelShadow,
            crate::ambience::ClickPulse::accent(kit.look(), accent, true),
            crate::shellkit::sheen::Sheen,
            crate::shellkit::look::Kept(kit.m.hour),
            UiTransform::default(),
        ))
        .id();
    if mark_only {
        let icon = commands
            .spawn((
                Text::new(icon_glyph),
                crate::hud::icon_tf(kit.fonts, kit.m.head),
                TextColor(accent),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(face).add_child(icon);
        let mut access = accesskit::Node::new(accesskit::Role::Button);
        access.set_label(label_text);
        let named = (
            super::super::hint::HoverHint(label_text.to_string()),
            bevy::a11y::AccessibilityNode(access),
        );
        return controls::hit(commands, kit, face, (action, named));
    }
    let dot = commands
        .spawn((
            Node {
                width: px_fixed(6.0),
                height: px_fixed(6.0),
                border_radius: BorderRadius::all(px_fixed(3.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(accent),
            Pickable::IGNORE,
        ))
        .id();
    let icon = commands
        .spawn((
            Text::new(icon_glyph),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.92),
            TextColor(accent),
            Pickable::IGNORE,
        ))
        .id();
    let words = commands
        .spawn((
            Text::new(label_text),
            crate::hud::tf_bold(kit.fonts, kit.m.small),
            TextColor(kit.look().ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    let qr_hint = commands
        .spawn((
            Text::new("\u{f029}"),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.78),
            TextColor(kit.look().muted.with_alpha(0.75)),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(face)
        .add_children(&[dot, icon, words, qr_hint]);
    controls::hit(commands, kit, face, action)
}

/// The address as a dialog or badge shows it: without its `https://`.
pub(crate) fn shown_address(address: &str) -> &str {
    address.strip_prefix("https://").unwrap_or(address)
}

/// The Discord pill's now-and-then glow (owner, 09.10.2026: it draws the
/// eye, and must not nag).
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct Beckon(Hour);

/// One round of the glow: a pulse, then a long rest.
pub(crate) const BECKON_PERIOD: f32 = 24.0;
/// When in a round the pulse starts: a few seconds after the door opens,
/// then once a round.
pub(crate) const BECKON_AT: f32 = 4.0;
/// How long a pulse lasts.
pub(crate) const BECKON_PULSE: f32 = 1.0;
/// The glow's strongest alpha.
const BECKON_ALPHA: f32 = 0.55;

/// How strongly the tile glows, 0 to 1, `since` seconds after the door
/// first stood: a sine's hump through the pulse, nothing between, and
/// nothing at all under `reduce_motion`.
pub(crate) fn beckon_strength(since: f32, still: bool) -> f32 {
    if still {
        return 0.0;
    }
    let into = since.rem_euclid(BECKON_PERIOD) - BECKON_AT;
    if (0.0..BECKON_PULSE).contains(&into) {
        (std::f32::consts::PI * into / BECKON_PULSE).sin()
    } else {
        0.0
    }
}

/// The glow round a tile at `strength`: the accent, spread past its edge.
fn glow(hour: Hour, strength: f32) -> ShadowStyle {
    ShadowStyle {
        color: hour.look().accent.with_alpha(BECKON_ALPHA * strength),
        x_offset: px_fixed(0.0),
        y_offset: px_fixed(0.0),
        spread_radius: px_fixed(2.0 * strength),
        blur_radius: px_fixed(16.0),
    }
}

/// Runs the Discord pill's glow.
pub(crate) fn beckon(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut tiles: Query<(&Beckon, &mut BoxShadow)>,
    mut since: Local<f32>,
) {
    if tiles.is_empty() {
        return;
    }
    *since = (*since + time.delta_secs()).rem_euclid(BECKON_PERIOD);
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    let strength = beckon_strength(*since, still);
    for (tile, mut shadow) in &mut tiles {
        let want = glow(tile.0, strength);
        if shadow.0.first() != Some(&want) {
            shadow.0 = vec![want];
        }
    }
}

/// Client version badge in the bottom-left corner of the window:
/// a leading release-tag glyph, `0.1.0-beta.9c` in bold, followed by
/// `#<number>` smaller and subtler on the exact same horizontal line
/// (`AlignItems::Center`), without `"Build"` or `"this client"`. Clicking it
/// opens the Changelog in the browser.
pub(crate) fn version_line(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    let phone = kit.m.frame == Frame::Phone;
    let lang = state.lobby.lang();
    let table = keys::table_of(state).name;
    let bg = kit.look().plate.rest;
    let border = kit.look().plate.rim;
    let hint = Phrase::FrontChangelogHint.text(lang);
    let row = commands
        .spawn((
            Role::Button,
            Glass::bare(tokens::RADIUS_CONTROL),
            Node {
                position_type: if phone {
                    PositionType::Relative
                } else {
                    PositionType::Absolute
                },
                left: if phone { Val::Auto } else { px_fixed(16.0) },
                bottom: if phone {
                    Val::Auto
                } else {
                    px_fixed(FOOTER_BOTTOM)
                },
                height: px_fixed(if phone { kit.m.control } else { FOOTER_PILL_H }),
                padding: UiRect::axes(kit.m.px(11.0), px_fixed(0.0)),
                column_gap: kit.m.px(6.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexStart,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border),
            surfaces::elevation_control(),
            crate::ambience::Feel {
                lift: 0.0,
                ..crate::ambience::Feel::tinting_to(bg, kit.look().plate.hot)
            },
            crate::ambience::FeelBorder {
                rest: border,
                hot: kit.look().accent.with_alpha(0.70),
                press: kit.look().accent,
            },
            crate::ambience::FeelShadow,
            crate::ambience::ClickPulse::accent(kit.look(), kit.look().accent, true),
            crate::shellkit::sheen::Sheen,
            crate::shellkit::look::Kept(kit.m.hour),
            bevy::picking::hover::PickingInteraction::default(),
            super::super::hint::HoverHint(hint.to_string()),
            Press::Front(FrontPress::OpenChangelog),
        ))
        .id();
    if !phone {
        commands
            .entity(row)
            .insert(GlobalZIndex(tokens::z::PAGE + 1));
    }
    if matches!(state.lobby.screen(), Screen::SignIn { .. }) || state.showing_gateway_hub() {
        commands.entity(row).insert(Stop::new(table, "changelog"));
    }
    let tag_icon = commands
        .spawn((
            Text::new(VERSION_TAG_GLYPH.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.84),
            TextColor(kit.look().accent),
            Pickable::IGNORE,
        ))
        .id();
    let ver = commands
        .spawn((
            Text::new(crate::staging::VERSION),
            crate::hud::tf_bold(kit.fonts, kit.m.small),
            TextColor(kit.look().ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(row).add_children(&[tag_icon, ver]);
    if !baylee_build::BUILD_NUMBER.is_empty() {
        let build = commands
            .spawn((
                Text::new(format!("#{}", baylee_build::BUILD_NUMBER)),
                crate::hud::tf(kit.fonts, kit.m.small * 0.86),
                // The caption's ink: these pills stand on the picture itself.
                TextColor(kit.look().field[3]),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(row).add_child(build);
    }
    row
}

/// Marks the bottom-right `Über` / `About` pill so the contacts drawer can
/// shift it smoothly to the left when open.
#[derive(Component)]
pub(crate) struct InfoPill;

/// Info (`Über Baylee` / `About`) pill button in the bottom-right corner of the
/// window, aligned on the exact same horizontal bottom line (`FOOTER_BOTTOM`)
/// as [`version_line`] and [`full`].
pub(crate) fn info_line(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    let phone = kit.m.frame == Frame::Phone;
    let lang = state.lobby.lang();
    let table = keys::table_of(state).name;
    let active = state.about_open;
    let bg = if active {
        kit.look().plate.on
    } else {
        kit.look().plate.rest
    };
    let border = if active {
        kit.look().accent.with_alpha(0.65)
    } else {
        kit.look().plate.rim
    };
    let row = commands
        .spawn((
            (InfoPill, Glass::bare(tokens::RADIUS_CONTROL)),
            Role::Button,
            Node {
                position_type: if phone {
                    PositionType::Relative
                } else {
                    PositionType::Absolute
                },
                right: if phone { Val::Auto } else { px_fixed(16.0) },
                bottom: if phone {
                    Val::Auto
                } else {
                    px_fixed(FOOTER_BOTTOM)
                },
                height: px_fixed(if phone { kit.m.control } else { FOOTER_PILL_H }),
                padding: UiRect::axes(kit.m.px(11.0), px_fixed(0.0)),
                column_gap: kit.m.px(6.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border),
            surfaces::elevation_control(),
            crate::ambience::Feel {
                lift: 0.0,
                ..crate::ambience::Feel::tinting_to(bg, kit.look().plate.hot)
            },
            crate::ambience::FeelBorder {
                rest: border,
                hot: kit.look().accent.with_alpha(0.70),
                press: kit.look().accent,
            },
            crate::ambience::FeelShadow,
            crate::ambience::ClickPulse::accent(kit.look(), kit.look().accent, true),
            crate::shellkit::sheen::Sheen,
            crate::shellkit::look::Kept(kit.m.hour),
            bevy::picking::hover::PickingInteraction::default(),
            super::super::hint::HoverHint(Phrase::FrontAbout.text(lang).to_string()),
            Press::Front(FrontPress::About(true)),
        ))
        .id();
    if !phone {
        commands
            .entity(row)
            .insert(GlobalZIndex(tokens::z::PAGE + 1));
    }
    if matches!(state.lobby.screen(), Screen::SignIn { .. }) || state.showing_gateway_hub() {
        commands.entity(row).insert(Stop::new(table, "about"));
    }
    let icon = commands
        .spawn((
            Text::new("\u{f05a}"),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.88),
            TextColor(kit.look().accent),
            Pickable::IGNORE,
        ))
        .id();
    let label = commands
        .spawn((
            Text::new(Phrase::FrontAbout.text(lang)),
            crate::hud::tf_bold(kit.fonts, kit.m.small),
            TextColor(kit.look().ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(row).add_children(&[icon, label]);
    row
}

/// Compact QR-Code modal dialog opened when clicking any of the 4 community/web
/// pills (`WhatsApp`, `Discord`, `GitHub`, `baylee.app`).
#[allow(clippy::too_many_lines)]
pub(super) fn community_dialog(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
) {
    use super::CommunityKind;
    let Some(kind) = state.community_dialog else {
        return;
    };
    let lang = state.lobby.lang();
    let central_site = super::super::source::central_website_url();
    let (title_str, detail_str, icon_glyph, accent, address, code, open_press, open_label) =
        match kind {
            CommunityKind::WhatsApp => (
                Phrase::TileWhatsApp.text(lang),
                Phrase::CommunityWhatsAppAbout.text(lang),
                '\u{f086}',
                WHATSAPP_GREEN,
                super::super::source::WHATSAPP_URL,
                state.whatsapp_code.as_ref(),
                FrontPress::OpenWhatsApp,
                Phrase::CommunityWhatsAppOpen.text(lang),
            ),
            CommunityKind::Discord => (
                Phrase::TileDiscord.text(lang),
                Phrase::CommunityDiscordAbout.text(lang),
                '\u{f500}',
                DISCORD_ACCENT,
                super::super::source::DISCORD_URL,
                state.discord_code.as_ref(),
                FrontPress::OpenDiscord,
                Phrase::CommunityDiscordOpen.text(lang),
            ),
            CommunityKind::GitHub => (
                Phrase::TileSource.text(lang),
                Phrase::CommunitySourceAbout.text(lang),
                '\u{f126}',
                GITHUB_ACCENT,
                source_address(state),
                state.source_code.as_ref(),
                FrontPress::OpenSource,
                Phrase::CommunitySourceOpen.text(lang),
            ),
            CommunityKind::Website => (
                Phrase::CentralWebsite.text(lang),
                Phrase::CommunityWebsiteAbout.text(lang),
                '\u{f0ac}',
                kit.look().accent,
                central_site.as_str(),
                state.website_code.as_ref(),
                FrontPress::OpenWebsite,
                Phrase::CommunityWebsiteOpen.text(lang),
            ),
        };

    let dialog = surfaces::dialog(
        commands,
        kit,
        kit.m.px(396.0),
        accent.with_alpha(0.55),
        Press::Shared(SharedPress::PickerNothing),
    );
    commands
        .entity(dialog)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.align_items = AlignItems::Center;
            node.padding = UiRect::all(kit.m.px(20.0));
            node.row_gap = kit.m.px(14.0);
        });
    let scrim = surfaces::scrim(
        commands,
        kit,
        tokens::z::SHEET,
        Press::Front(FrontPress::CloseCommunityDialog),
        dialog,
    );
    let modal_key = match kind {
        CommunityKind::WhatsApp => 0xC001,
        CommunityKind::Discord => 0xC002,
        CommunityKind::GitHub => 0xC003,
        CommunityKind::Website => 0xC004,
    };
    commands.entity(scrim).insert(surfaces::ModalKey(modal_key));

    let head = glass_head(
        commands,
        kit,
        icon_glyph,
        accent,
        title_str,
        Press::Front(FrontPress::CloseCommunityDialog),
    );

    let detail = commands
        .spawn((
            Text::new(detail_str),
            crate::hud::tf(kit.fonts, kit.m.small),
            TextColor(kit.look().muted),
            TextLayout::justify(Justify::Center),
            Node {
                width: Val::Percent(100.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    commands.entity(dialog).add_children(&[head, detail]);

    if let Some(code) = code {
        let qr_pic = commands
            .spawn((
                ImageNode::new(code.image.clone()),
                Node {
                    width: px_fixed(148.0),
                    height: px_fixed(148.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let qr_box = commands
            .spawn((
                Node {
                    padding: UiRect::all(px_fixed(10.0)),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(12.0)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(kit.look().plate.well),
                BorderColor::all(accent.with_alpha(0.42)),
                Pickable::IGNORE,
            ))
            .add_child(qr_pic)
            .id();
        commands.entity(dialog).add_child(qr_box);
    }

    let url_pill = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(kit.m.px(12.0), kit.m.px(6.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(kit.look().plate.well),
            BorderColor::all(kit.look().border.with_alpha(0.75)),
            Pickable::IGNORE,
        ))
        .id();
    let url_text = commands
        .spawn((
            Text::new(shown_address(address)),
            crate::hud::tf(kit.fonts, kit.m.small * 0.90),
            TextColor(accent),
            TextLayout::new(Justify::Center, LineBreak::WordOrCharacter),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(url_pill).add_child(url_text);

    let open_btn = controls::button_with_icon(
        commands,
        kit,
        '\u{f0ac}',
        open_label,
        Weight::Primary,
        Live::Yes,
        None,
        Press::Front(open_press),
    );
    commands
        .entity(open_btn)
        .entry::<Node>()
        .and_modify(|mut node| node.width = Val::Percent(100.0));

    commands.entity(dialog).add_children(&[url_pill, open_btn]);
    commands.entity(root).add_child(scrim);
}

/// A QR code in its thin dark frame (used in the About sheet), at its
/// modules' own size.
pub(super) fn qr(commands: &mut Commands, code: &super::super::source::Code) -> Entity {
    let side = px_fixed(code.side as f32 * super::super::source::MODULE_PX);
    crate::shellkit::qr::framed(commands, code.image.clone(), side)
}

/// A code drawn `side` wide whatever its module count, in its frame: the
/// donation sheet's three stand at one size, side by side.
pub(super) fn qr_sized(
    commands: &mut Commands,
    code: &super::super::source::Code,
    side: Val,
) -> Entity {
    crate::shellkit::qr::framed(commands, code.image.clone(), side)
}

/// The tagline on its airy cut-glass mist plate.
pub(super) fn tagline(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    let plate = commands
        .spawn((
            Role::Mist,
            Glass::bare(tokens::RADIUS_CONTROL),
            Node {
                padding: UiRect::axes(kit.m.px(12.0), kit.m.px(4.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            glass_mist_gradient(kit.look()),
            glass_mist_border(kit.look()),
            surfaces::elevation_control(),
            Pickable::IGNORE,
        ))
        .id();
    let words = controls::label(
        commands,
        kit,
        Phrase::WelcomeNote.text(state.lobby.lang()),
        kit.m.small,
        kit.look().ink,
    );
    commands.entity(plate).add_child(words);
    plate
}

/// The About sheet (`Über Baylee`): delegates to [`super::about::about`].
pub(crate) fn about(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
    scrolled: &Scrolled,
) {
    super::about::about(commands, root, state, kit, scrolled);
}

/// A glass dialog's head (the community and donation sheets): the glyph on
/// its tinted tile, the title, and the close cross at the far end.
pub(super) fn glass_head(
    commands: &mut Commands,
    kit: Kit,
    glyph: char,
    accent: Color,
    title: &str,
    close: Press,
) -> Entity {
    let head = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: kit.m.px(10.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let head_left = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(10.0),
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let badge = commands
        .spawn((
            Node {
                width: px_fixed(32.0),
                height: px_fixed(32.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(8.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(accent.with_alpha(0.14)),
            BorderColor::all(accent.with_alpha(0.50)),
            Pickable::IGNORE,
        ))
        .id();
    let badge_icon = commands
        .spawn((
            Text::new(glyph.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.text),
            TextColor(accent),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(badge).add_child(badge_icon);
    let title = commands
        .spawn((
            Text::new(title),
            crate::hud::tf_bold(kit.fonts, kit.m.text * 1.08),
            TextColor(kit.look().ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(head_left).add_children(&[badge, title]);
    let close_face = commands
        .spawn((
            Role::Button,
            Node {
                width: px_fixed(30.0),
                height: px_fixed(30.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(kit.look().hover.with_alpha(0.04)),
            BorderColor::all(kit.look().border),
            BoxShadow::default(),
            crate::ambience::Feel::tinting_to(kit.look().hover.with_alpha(0.04), kit.look().hover),
            crate::ambience::FeelBorder {
                rest: kit.look().border,
                hot: kit.look().accent.with_alpha(0.72),
                press: kit.look().accent,
            },
            {
                let [ground, rim, halo] = kit.look().pulse[2];
                crate::ambience::ClickPulse::subtle(ground, rim, halo)
            },
        ))
        .id();
    let close_icon = commands
        .spawn((
            Text::new("\u{f00d}"),
            crate::hud::icon_tf(kit.fonts, kit.m.small),
            TextColor(kit.look().muted),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(close_face).add_child(close_icon);
    let close_btn = controls::hit(commands, kit, close_face, close);
    commands.entity(head).add_children(&[head_left, close_btn]);
    head
}
