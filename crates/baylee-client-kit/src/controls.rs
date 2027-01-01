//! The shell's controls (the shell design, §2.4): buttons, the hit area,
//! pills, chips, tabs, segmented controls, toggles, steppers, sliders, the
//! search field's look and key caps.
//!
//! Every maker takes the action as a bundle (`impl Bundle`): the screen puts
//! its own `Press` on the control, the gallery puts nothing. The action
//! always lands on the **hit wrapper**, never on the visual inside it: under
//! Touch the wrapper is 44 × 44 at the least, whatever the visual measures
//! (a chip 40, a pip 36, a checkbox 28; S4-2), and it is the wrapper the
//! 44-px acceptance measures (`Role::Hit`).

use super::look::Look;
use super::metrics::{ShellMetrics, px_fixed};
use super::role::Role;
use super::tokens::{self, RADIUS_CONTROL, RADIUS_PILL};
use crate::fonts::{UiFonts, icon_tf, tf, tf_bold};
use crate::hint::HoverHint;
use crate::prompt;
use baylee_client_core::padmap::Door;
use bevy::picking::hover::PickingInteraction;
use bevy::prelude::*;
use bevy::ui::{BackgroundGradient, ColorStop, InterpolationColorSpace, LinearGradient};

mod compact;
pub use compact::{
    attach_tooltip, button_compact, button_compact_squared, button_compact_wide,
    button_compact_with, segmented_compact, segmented_icons_compact, tooltip, tooltip_sheet,
};

/// Fonts, sizing and the active interface language.
#[derive(Clone, Copy)]
pub struct Kit<'a> {
    /// The interface's faces.
    pub fonts: &'a UiFonts,
    /// The sizes.
    pub m: ShellMetrics,
    /// Locale used to resolve labels, hints and actions together.
    pub language: baylee_client_core::Lang,
}

impl Kit<'_> {
    /// The language the labels are in.
    #[must_use]
    pub const fn lang(self) -> baylee_client_core::i18n::Lang {
        self.language
    }

    /// The family of colours it draws in.
    #[must_use]
    pub fn look(self) -> &'static crate::look::Look {
        self.m.hour.look()
    }
}

/// A button's weight (§2.4): the blue face for the one primary action, gold
/// only for Return to your game.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weight {
    /// The screen's one primary action: the blue face.
    Primary,
    /// Return to your game, and nothing else.
    Gold,
    /// Every other action.
    Secondary,
    /// Text only, for the least of actions.
    Ghost,
    /// Delete, and Leave while hosting.
    Danger,
    /// What a question follows that is asked in [`Weight::Danger`]: its
    /// outline and words are of that colour, its face is quiet.
    DangerOutline,
}

impl Weight {
    fn ground(self, look: &Look) -> Color {
        match self {
            Self::Primary => look.primary,
            Self::Gold => tokens::GOLD,
            Self::Secondary | Self::DangerOutline => look.control,
            Self::Ghost => Color::NONE,
            Self::Danger => tokens::DANGER,
        }
    }

    fn rim(self, look: &Look) -> Color {
        match self {
            Self::Primary => look.primary_rim,
            Self::Gold => Color::srgba(0.98, 0.84, 0.44, 0.92),
            Self::Danger | Self::DangerOutline => Color::srgba(0.96, 0.46, 0.48, 0.88),
            Self::Secondary => look.control_rim,
            Self::Ghost => look.ghost_rim,
        }
    }

    fn ink(self, look: &Look) -> Color {
        match self {
            // Dark ink on the two light faces.
            Self::Gold | Self::Danger => tokens::INK_ON_LIGHT,
            Self::Primary | Self::Secondary | Self::Ghost => look.ink,
            Self::DangerOutline => crate::feel::lighter(tokens::DANGER, 0.3),
        }
    }
}

/// Whether a control works, and if not, why not (§2.4: a disabled control
/// always says why — a reason line under Touch, a tooltip under a pointer).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Live<'a> {
    /// It works.
    Yes,
    /// It does not, for this reason.
    No(&'a str),
}

/// A control that is drawn but off: it takes focus and shows its reason,
/// and nothing acts on it. This is Bevy's state itself, so inserting or
/// removing it updates the native widgets too, with no second sticky marker.
pub use bevy::ui::InteractionDisabled as Disabled;

/// Floating root-level tooltip attached to a control (typically disabled).
/// Replacing or removing this component, or despawning its owner, automatically
/// despawns the floating tooltip entity.
#[derive(Component)]
#[component(on_discard = cleanup_tooltip)]
pub struct Tooltip(pub Entity);

/// Rich previews are also available from keyboard focus while the action is enabled.
#[derive(Component)]
pub struct FocusTooltip;

/// What the player ordered for one tooltip. It outranks the pointer, the
/// focus and the finger until the owner takes it off again.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TooltipHold {
    /// It stays, also with the pointer and the focus elsewhere.
    Open,
    /// It is put away, although one of them still rests on its owner.
    Shut,
}

/// What a [`FocusTooltip`] lines up with sideways where its owner is only a
/// small part of it: the seat a warning belongs to. Up and down the tooltip
/// keeps clear of the owner itself.
#[derive(Component, Clone, Copy, Debug)]
pub struct TooltipFrame(pub Entity);

fn cleanup_tooltip(
    mut world: bevy::ecs::world::DeferredWorld,
    context: bevy::ecs::lifecycle::HookContext,
) {
    if let Some(tip) = world.get::<Tooltip>(context.entity).map(|t| t.0) {
        world.commands().entity(tip).try_despawn();
    }
}

/// Marker on the root-level floating tooltip box spawned by [`attach_tooltip`].
#[derive(Component)]
pub struct FloatingTooltip;

/// Touch-mode authorisation for one attached help panel, including the
/// reading interval after the finger lifts. The client owns gesture timing.
#[derive(Resource, Default, PartialEq, Eq)]
pub struct TouchTooltip {
    /// Hide incidental hover and stale pointer focus between contacts.
    pub active: bool,
    /// The one control inspected by touch.
    pub owner: Option<Entity>,
}

/// Wraps `visual` in a hit area at least [`ShellMetrics::hit`] square, and
/// puts the action on the wrapper.
pub fn hit(commands: &mut Commands, kit: Kit, visual: Entity, action: impl Bundle) -> Entity {
    let wrapper = commands
        .spawn((
            Role::Hit,
            PickingInteraction::default(),
            Pickable::default(),
            Node {
                min_width: px_fixed(kit.m.hit),
                min_height: px_fixed(kit.m.hit),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                ..default()
            },
            crate::look::Kept(kit.m.hour),
            action,
        ))
        .id();
    commands.entity(visual).insert(Pickable::IGNORE);
    commands.entity(wrapper).add_child(visual);
    wrapper
}

/// A text label, `Pickable::IGNORE` like every label inside a control.
pub fn label(commands: &mut Commands, kit: Kit, text: &str, size: f32, ink: Color) -> Entity {
    commands
        .spawn((
            Text::new(text),
            tf(kit.fonts, size),
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id()
}

/// The air between a label and the key cap after it: ten pixels at the
/// default step, never under eight (owner, 09.10.2026: a cap that touches
/// its word reads as part of the word).
#[must_use]
pub fn cap_gap(kit: Kit) -> f32 {
    kit.m.scaled(10.0).max(8.0)
}

/// A key cap, drawn only under a pointer (`docs/client/shell.md`: no key caps
/// under Touch), and the button in its place while a controller is in hand
/// ([`prompt::on_pad`] says which). `None` where neither could be shown.
pub fn key_cap(commands: &mut Commands, kit: Kit, keys: &str) -> Option<Entity> {
    prompt::prompt(commands, kit, Some(keys), prompt::on_pad(keys))
}

/// The cap alone, without the air before it. `None` under Touch.
pub(crate) fn bare_cap(commands: &mut Commands, kit: Kit, keys: &str) -> Option<Entity> {
    if kit.m.touch() {
        return None;
    }
    let text = label(commands, kit, keys, kit.m.small, kit.look().ink);
    let cap = commands
        .spawn((
            Role::KeyCap,
            Node {
                padding: UiRect::axes(kit.m.px(5.0), px_fixed(1.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(4.0)),
                ..default()
            },
            BorderColor::all(kit.look().border),
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.04)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(cap).add_child(text);
    Some(cap)
}

/// A button: label, optional key cap, a disabled state that says why.
///
/// Returns the outermost node: the hit wrapper, or under Touch a column of
/// the wrapper and its reason line when disabled.
pub fn button(
    commands: &mut Commands,
    kit: Kit,
    text: &str,
    weight: Weight,
    live: Live,
    keys: Option<&str>,
    action: impl Bundle,
) -> Entity {
    shaped(commands, kit, None, text, weight, live, keys, action, false)
}

/// A [`button`] with a leading Font Awesome icon glyph before the text.
#[allow(clippy::too_many_arguments)]
pub fn button_with_icon(
    commands: &mut Commands,
    kit: Kit,
    icon: char,
    text: &str,
    weight: Weight,
    live: Live,
    keys: Option<&str>,
    action: impl Bundle,
) -> Entity {
    shaped(
        commands,
        kit,
        Some(icon),
        text,
        weight,
        live,
        keys,
        action,
        false,
    )
}

/// A [`button`] as wide as its row: a form's submit (the front door's Sign
/// in), its face filling the hit wrapper.
pub fn wide_button(
    commands: &mut Commands,
    kit: Kit,
    text: &str,
    weight: Weight,
    live: Live,
    keys: Option<&str>,
    action: impl Bundle,
) -> Entity {
    shaped(commands, kit, None, text, weight, live, keys, action, true)
}

/// A select: the face a dropdown hangs from, as wide as its row. Its chosen
/// value stands on the left (after `icon`, where one is given) and is cut
/// where the row ends; a chevron stands on the right, turned up while its
/// menu is `open`. Off, it says why ([`Live`]).
///
/// One control for "one of many", in place of a row of chips per choice: a
/// model list of two dozen is one line here (owner, 04.12.2026).
pub fn select(
    commands: &mut Commands,
    kit: Kit,
    icon: Option<char>,
    text: &str,
    open: bool,
    live: Live,
    action: impl Bundle,
) -> Entity {
    let dead = matches!(live, Live::No(_));
    let weight = Weight::Secondary;
    let ink = if dead {
        kit.look().disabled
    } else {
        weight.ink(kit.look())
    };
    let ground = if dead {
        kit.look().control.with_alpha(0.6)
    } else {
        weight.ground(kit.look())
    };
    let face = commands
        .spawn((
            Role::Button,
            Node {
                min_height: px_fixed(kit.m.control),
                flex_grow: 1.0,
                min_width: px_fixed(0.0),
                column_gap: kit.m.px(10.0),
                padding: UiRect::axes(kit.m.px(12.0), px_fixed(0.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(if dead {
                kit.look().border.with_alpha(0.36)
            } else if open {
                kit.look().accent
            } else {
                weight.rim(kit.look())
            }),
        ))
        .id();
    let [value, chevron] = select_parts(commands, kit, icon, text, open, dead.then_some(ink));
    commands.entity(face).add_children(&[value, chevron]);
    let wrapper = if dead {
        commands
            .entity(face)
            .insert(button_surface_gradient(kit.look(), weight, true))
            .insert(super::surfaces::elevation_control_disabled());
        hit(commands, kit, face, (action, Disabled))
    } else {
        commands
            .entity(face)
            .insert(super::surfaces::elevation_control());
        attach_live_feel(commands, kit.look(), face, ground, weight);
        hit(commands, kit, face, action)
    };
    commands
        .entity(wrapper)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.width = Val::Percent(100.0);
            node.min_width = px_fixed(0.0);
            node.flex_shrink = 1.0;
        });
    if let Live::No(reason) = live {
        attach_tooltip(commands, wrapper, kit, reason);
    }
    wrapper
}

/// What stands on a [`select`]'s face: its value (after `icon`), cut where
/// the row ends, and the chevron, turned up while the menu is `open`. `off`
/// is the ink of a select that cannot be opened.
fn select_parts(
    commands: &mut Commands,
    kit: Kit,
    icon: Option<char>,
    text: &str,
    open: bool,
    off: Option<Color>,
) -> [Entity; 2] {
    let value = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                column_gap: kit.m.px(8.0),
                align_items: AlignItems::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(glyph) = icon {
        let mark = commands
            .spawn((
                Text::new(glyph.to_string()),
                crate::fonts::icon_tf(kit.fonts, kit.m.small * 0.98),
                TextColor(off.unwrap_or(kit.look().muted)),
                TextLayout::no_wrap(),
                Node {
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(value).add_child(mark);
    }
    let words = commands
        .spawn((
            Text::new(text),
            tf_bold(kit.fonts, kit.m.text),
            TextColor(off.unwrap_or_else(|| Weight::Secondary.ink(kit.look()))),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(value).add_child(words);
    let chevron = commands
        .spawn((
            Text::new(
                if open {
                    crate::glyph::CHEVRON_UP
                } else {
                    crate::glyph::CHEVRON_DOWN
                }
                .to_string(),
            ),
            crate::fonts::icon_tf(kit.fonts, kit.m.small * 0.85),
            TextColor(off.unwrap_or(kit.look().muted)),
            TextLayout::no_wrap(),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    [value, chevron]
}

/// A button's own words.
fn button_words(commands: &mut Commands, kit: Kit, text: &str, ink: Color) -> Entity {
    commands
        .spawn((
            Text::new(text),
            tf_bold(kit.fonts, kit.m.text),
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id()
}

#[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools)] // the two makers' one body
fn shaped(
    commands: &mut Commands,
    kit: Kit,
    lead_icon: Option<char>,
    text: &str,
    weight: Weight,
    live: Live,
    keys: Option<&str>,
    action: impl Bundle,
    wide: bool,
) -> Entity {
    let side = if kit.lang() == baylee_client_core::Lang::De {
        10.0
    } else {
        12.0
    };
    let look = kit.look();
    let dead = matches!(live, Live::No(_));
    let (ink, ground) = if dead {
        (look.disabled, look.control.with_alpha(0.6))
    } else {
        (weight.ink(look), weight.ground(look))
    };
    let face = commands
        .spawn((
            Role::Button,
            Node {
                min_height: px_fixed(kit.m.control),
                // The face fills its hit area: as wide as its words in a
                // wrapper of its own size, the whole width where a screen
                // stretches the wrapper (a full-width primary).
                flex_grow: 1.0,
                column_gap: kit.m.px(7.5),
                padding: UiRect::axes(kit.m.px(side), px_fixed(0.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(if dead {
                look.border.with_alpha(0.36)
            } else {
                weight.rim(look)
            }),
        ))
        .id();
    if dead {
        commands
            .entity(face)
            .insert(button_surface_gradient(look, weight, true));
    }
    if let Some(glyph) = lead_icon {
        let icon_node = commands
            .spawn((
                Text::new(glyph.to_string()),
                crate::fonts::icon_tf(kit.fonts, kit.m.small * 0.98),
                TextColor(ink),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(face).add_child(icon_node);
    }
    let words = button_words(commands, kit, text, ink);
    commands.entity(face).add_child(words);
    let answers = keys.and_then(prompt::on_pad) == Some(Door::Send.into());
    let leads = !dead && (answers || weight == Weight::Primary);
    let hint = answer_hint(commands, kit, keys.filter(|_| !dead), leads);
    if let Some(hint) = hint {
        commands.entity(face).add_child(hint);
    }
    let widen = |commands: &mut Commands, wrapper: Entity| {
        if wide {
            commands
                .entity(wrapper)
                .entry::<Node>()
                .and_modify(|mut node| node.width = Val::Percent(100.0));
        }
        wrapper
    };
    if !dead {
        if weight != Weight::Ghost {
            commands
                .entity(face)
                .insert(super::surfaces::elevation_control());
        }
        attach_live_feel(commands, look, face, ground, weight);
        let wrapper = hit(commands, kit, face, action);
        if leads {
            prompt::lead(commands, wrapper, hint, answers);
        }
        return widen(commands, wrapper);
    }
    if weight != Weight::Ghost {
        commands
            .entity(face)
            .insert(super::surfaces::elevation_control_disabled());
    }
    // A dead button keeps its action bundle, so it stays a focus stop: a
    // disabled control is focusable so its reason can be read (APG). What
    // reads an action skips a wrapper marked [`Disabled`].
    let wrapper = hit(commands, kit, face, (action, Disabled));
    let wrapper = widen(commands, wrapper);
    if let Live::No(reason) = live {
        attach_tooltip(commands, wrapper, kit, reason);
    }
    wrapper
}

/// The hint in a button. The one that may lead has the send button's too,
/// which is shown while it does ([`prompt::Leads`]).
fn answer_hint(
    commands: &mut Commands,
    kit: Kit,
    keys: Option<&str>,
    leads: bool,
) -> Option<Entity> {
    if leads {
        prompt::prompt(commands, kit, keys, Some(Door::Send.into()))
    } else {
        keys.and_then(|keys| key_cap(commands, kit, keys))
    }
}

/// Subtle top-to-bottom depth and specular sheen overlaid on button surfaces.
#[must_use]
pub fn button_surface_gradient(look: &Look, weight: Weight, dead: bool) -> BackgroundGradient {
    let stops = if dead {
        vec![
            ColorStop::percent(look.sheen_dead, 0.0),
            ColorStop::percent(Color::srgba(0.0, 0.0, 0.0, 0.14), 100.0),
        ]
    } else {
        match weight {
            Weight::Primary => lit(look.sheen[0], 42.0),
            Weight::Gold => vec![
                ColorStop::percent(Color::srgba(1.0, 0.97, 0.84, 0.24), 0.0),
                ColorStop::percent(Color::srgba(1.0, 0.90, 0.58, 0.04), 44.0),
                ColorStop::percent(Color::srgba(0.18, 0.11, 0.02, 0.20), 100.0),
            ],
            Weight::Danger => vec![
                ColorStop::percent(Color::srgba(1.0, 0.86, 0.86, 0.16), 0.0),
                ColorStop::percent(Color::srgba(0.75, 0.18, 0.22, 0.03), 44.0),
                ColorStop::percent(Color::srgba(0.14, 0.02, 0.03, 0.22), 100.0),
            ],
            Weight::Secondary | Weight::DangerOutline => lit(look.sheen[1], 45.0),
            Weight::Ghost => lit(look.sheen[2], 48.0),
        }
    };
    BackgroundGradient::from(
        LinearGradient::to_bottom(stops).in_color_space(InterpolationColorSpace::Srgba),
    )
}

/// The light on a face, head to foot, its middle at `middle` per cent.
fn lit([head, body, foot]: [Color; 3], middle: f32) -> Vec<ColorStop> {
    vec![
        ColorStop::percent(head, 0.0),
        ColorStop::percent(body, middle),
        ColorStop::percent(foot, 100.0),
    ]
}

/// Gives a control's face the pointer feel of its weight, answering through
/// its hit area.
pub fn attach_live_feel(
    commands: &mut Commands,
    look: &Look,
    face: Entity,
    ground: Color,
    weight: Weight,
) {
    // Button feedback stays within the fixed hit rectangle. Use light and
    // shadow rather than moving the control under the pointer.
    let feel = if ground.alpha() < 0.01 {
        crate::feel::Feel::tinting_to(ground, look.ghost_hot)
    } else if matches!(weight, Weight::Secondary | Weight::DangerOutline) {
        crate::feel::Feel {
            lift: 0.0,
            ..crate::feel::Feel::rising_to(ground, look.control_hot)
        }
    } else {
        crate::feel::Feel {
            lift: 0.0,
            ..crate::feel::Feel::new(ground)
        }
    };
    let rim = weight.rim(look);
    let (hot, press) = match weight {
        Weight::Secondary => (
            look.accent.with_alpha(0.78),
            look.primary_edge.with_alpha(0.85),
        ),
        Weight::Ghost => (
            look.primary_edge.with_alpha(0.72),
            look.accent.with_alpha(0.65),
        ),
        Weight::Primary => (look.primary_hot, look.primary_edge),
        Weight::Gold => (
            Color::srgb(1.0, 0.94, 0.72),
            crate::feel::lighter(tokens::GOLD, -0.15),
        ),
        Weight::Danger | Weight::DangerOutline => (
            Color::srgb(1.0, 0.76, 0.78),
            crate::feel::lighter(tokens::DANGER, -0.15),
        ),
    };
    let fb = crate::feel::FeelBorder {
        rest: rim,
        hot,
        press,
    };
    let pulse = match weight {
        Weight::Primary => crate::feel::ClickPulse::primary(look),
        Weight::Gold => crate::feel::ClickPulse::gold(),
        Weight::Danger | Weight::DangerOutline => crate::feel::ClickPulse::danger(),
        Weight::Secondary => crate::feel::ClickPulse::secondary(look),
        Weight::Ghost => crate::feel::ClickPulse::ghost(look),
    };
    commands.entity(face).insert((
        button_surface_gradient(look, weight, false),
        feel,
        fb,
        pulse,
    ));
    if weight == Weight::Ghost {
        commands.entity(face).insert(BoxShadow::default());
    } else {
        commands.entity(face).insert(crate::feel::FeelShadow);
    }
    if matches!(weight, Weight::Primary | Weight::Gold | Weight::Danger) {
        commands.entity(face).insert(super::sheen::Sheen);
    }
}

/// Whether the control a tooltip belongs to is still shown, up its parents.
pub fn tooltip_owner_visible(
    mut current: Entity,
    parents: &Query<&ChildOf>,
    visibilities: &Query<&Visibility, Without<FloatingTooltip>>,
    nodes: &Query<&Node, Without<FloatingTooltip>>,
) -> bool {
    loop {
        if matches!(visibilities.get(current), Ok(Visibility::Hidden)) {
            return false;
        }
        if nodes.get(current).is_ok_and(|n| n.display == Display::None) {
            return false;
        }
        let Ok(parent) = parents.get(current) else {
            return true;
        };
        current = parent.parent();
    }
}

/// Whether the pointer is on `target` or something inside it.
pub fn hovered_has_ancestor(
    target: Entity,
    hovers: Option<&bevy::picking::hover::HoverMap>,
    parents: &Query<&ChildOf>,
) -> bool {
    let Some(hovers) = hovers else {
        return false;
    };
    for map in hovers.values() {
        for &hit in map.keys() {
            let mut cur = Some(hit);
            while let Some(e) = cur {
                if e == target {
                    return true;
                }
                cur = parents.get(e).ok().map(ChildOf::parent);
            }
        }
    }
    false
}

fn effective_global_z(
    entity: Entity,
    parents: &Query<&ChildOf>,
    global_zs: &Query<&GlobalZIndex, Without<FloatingTooltip>>,
) -> i32 {
    let mut cur = Some(entity);
    while let Some(e) = cur {
        if let Ok(z) = global_zs.get(e) {
            return z.0;
        }
        cur = parents.get(e).ok().map(ChildOf::parent);
    }
    0
}

/// Hides a tooltip and takes it out of the layout.
fn put_away(shown: &mut Mut<Visibility>, node: &mut Mut<Node>) {
    shown.set_if_neq(Visibility::Hidden);
    if node.display != Display::None {
        node.display = Display::None;
    }
}

/// Shows a floating root-level tooltip while the pointer rests on its owner
/// (including [`Disabled`] controls via [`HoverMap`]) or while keyboard
/// [`InputFocus`] rests on a [`Disabled`] owner.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn show_tooltips(
    touch: Option<Res<TouchTooltip>>,
    owners: Query<(
        Entity,
        &Tooltip,
        Option<&PickingInteraction>,
        Has<Disabled>,
        (
            Has<FocusTooltip>,
            Option<&TooltipHold>,
            Option<&TooltipFrame>,
        ),
        Option<&ComputedNode>,
        Option<&UiGlobalTransform>,
    )>,
    frames: Query<(&ComputedNode, &UiGlobalTransform)>,
    parents: Query<&ChildOf>,
    owner_vis: Query<&Visibility, Without<FloatingTooltip>>,
    owner_nodes: Query<&Node, Without<FloatingTooltip>>,
    global_zs: Query<&GlobalZIndex, Without<FloatingTooltip>>,
    modal_scrims: Query<
        (Entity, &GlobalZIndex),
        (With<super::surfaces::ModalScrim>, Without<FloatingTooltip>),
    >,
    hovers: Option<Res<bevy::picking::hover::HoverMap>>,
    focus: Option<Res<bevy::input_focus::InputFocus>>,
    focus_visible: Option<Res<bevy::input_focus::InputFocusVisible>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    ui: Option<Res<UiScale>>,
    mut tips: Query<(&mut Visibility, &mut Node, Option<&ComputedNode>), With<FloatingTooltip>>,
) {
    let focused = focus
        .as_deref()
        .and_then(bevy::input_focus::InputFocus::get);
    let canvas = windows.single().map_or(Vec2::new(1280.0, 800.0), |w| {
        crate::scale::space(w, ui.as_deref())
    });
    let modal_floor = modal_scrims
        .iter()
        .filter(|&(scrim, _)| tooltip_owner_visible(scrim, &parents, &owner_vis, &owner_nodes))
        .map(|(_, z)| z.0)
        .max();
    for (owner, tip, interaction, is_disabled, (focus_tip, hold, frame), computed, transform) in
        &owners
    {
        let by_pick = interaction.is_some_and(|i| *i != PickingInteraction::None);
        let by_hover = !by_pick && hovered_has_ancestor(owner, hovers.as_deref(), &parents);
        let keyboard_tip = focus_tip && focus_visible.as_ref().is_none_or(|visible| visible.0);
        let by_focus = (is_disabled || keyboard_tip) && focused == Some(owner);
        let above_modal = modal_floor
            .is_none_or(|floor| effective_global_z(owner, &parents, &global_zs) >= floor);
        let requested = match (hold, touch.as_deref()) {
            (Some(hold), _) => *hold == TooltipHold::Open,
            (None, Some(t)) if t.active => t.owner == Some(owner),
            _ => by_pick || by_hover || by_focus,
        };
        let active = above_modal
            && requested
            && tooltip_owner_visible(owner, &parents, &owner_vis, &owner_nodes);
        let Ok((mut shown, mut node, tip_size)) = tips.get_mut(tip.0) else {
            continue;
        };
        if !active {
            put_away(&mut shown, &mut node);
            continue;
        }
        let Some((c, t)) = computed
            .zip(transform)
            .filter(|(c, _)| c.size().x > 0.0 && c.size().y > 0.0)
        else {
            put_away(&mut shown, &mut node);
            continue;
        };
        let inv = c.inverse_scale_factor();
        let center = t.translation * inv;
        let size = c.size() * inv;
        if focus_tip {
            let owner = Rect::from_center_size(center, size);
            let frame = frame.and_then(|frame| frames.get(frame.0).ok());
            super::tooltip::show_detail(
                shown,
                node,
                tip_size,
                super::tooltip::within(owner, frame),
                canvas,
            );
            continue;
        }
        let box_top = center.y - size.y * 0.5;
        let box_bottom = center.y + size.y * 0.5;
        let box_left = center.x - size.x * 0.5;
        let box_right = center.x + size.x * 0.5;
        let place_above = box_bottom > canvas.y - 96.0 && box_top > 64.0;
        let snap = |v: f32| (v * 2.0).round() * 0.5;
        let (want_top, want_bottom) = if place_above {
            (
                Val::Auto,
                px_fixed(snap((canvas.y - box_top + 8.0).max(8.0))),
            )
        } else {
            (px_fixed(snap((box_bottom + 8.0).max(8.0))), Val::Auto)
        };
        let max_w = 300.0_f32.min((canvas.x - 20.0).max(80.0));
        let (want_left, want_right) = if center.x > canvas.x * 0.65 {
            (Val::Auto, px_fixed(snap((canvas.x - box_right).max(10.0))))
        } else if center.x < canvas.x * 0.35 {
            (px_fixed(snap(box_left.max(10.0))), Val::Auto)
        } else {
            (
                px_fixed(snap(
                    (center.x - size.x * 0.5).clamp(10.0, (canvas.x - max_w - 10.0).max(10.0)),
                )),
                Val::Auto,
            )
        };
        if node.display != Display::Flex
            || node.left != want_left
            || node.right != want_right
            || node.top != want_top
            || node.bottom != want_bottom
        {
            node.display = Display::Flex;
            node.left = want_left;
            node.right = want_right;
            node.top = want_top;
            node.bottom = want_bottom;
        }
        shown.set_if_neq(Visibility::Visible);
    }
}

/// A header pill: a dot, a line of text, a caret (§2.4).
pub fn pill(
    commands: &mut Commands,
    kit: Kit,
    dot: Option<Color>,
    text: &str,
    caret: bool,
    action: impl Bundle,
) -> Entity {
    let rim = Weight::Secondary.rim(kit.look());
    let face = commands
        .spawn((
            Role::Pill,
            Node {
                min_height: kit.m.px(36.0),
                padding: UiRect::axes(kit.m.px(12.0), px_fixed(0.0)),
                column_gap: kit.m.px(8.0),
                align_items: AlignItems::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_PILL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(kit.look().control),
            button_surface_gradient(kit.look(), Weight::Secondary, false),
            BorderColor::all(rim),
            super::surfaces::elevation_control(),
            UiTransform::default(),
            crate::feel::Feel::rising_to(kit.look().control, kit.look().control_hot),
            crate::feel::FeelBorder {
                rest: rim,
                hot: kit.look().accent.with_alpha(0.78),
                press: kit.look().primary_edge.with_alpha(0.85),
            },
            crate::feel::FeelShadow,
            crate::feel::ClickPulse::secondary(kit.look()),
        ))
        .id();
    if let Some(colour) = dot {
        let disc = commands
            .spawn((
                Node {
                    width: kit.m.px(8.0),
                    height: kit.m.px(8.0),
                    border_radius: BorderRadius::all(px_fixed(RADIUS_PILL)),
                    ..default()
                },
                BackgroundColor(colour),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(face).add_child(disc);
    }
    let words = label(commands, kit, text, kit.m.small, kit.look().ink);
    commands.entity(face).add_child(words);
    if caret {
        let mark = commands
            .spawn((
                Text::new("\u{f078}"),
                icon_tf(kit.fonts, kit.m.small * 0.7),
                TextColor(kit.look().muted),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(face).add_child(mark);
    }
    hit(commands, kit, face, action)
}

/// Prefix glyph for a top-level header navigation item.
fn nav_glyph(text: &str) -> Option<char> {
    match text {
        "Lobby" | "Play" | "Spielen" => Some(crate::glyph::VIEW_GRID),
        "Decks" => Some(crate::glyph::LIBRARY),
        "Replays" => Some(crate::glyph::CLOCK),
        _ => None,
    }
}

/// Identifies a top navigation pill face by its index so its active state can
/// be updated in place without rebuilding the retained header.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct NavPillFace(pub usize);

/// Identifies a top navigation pill's prefix icon by its index.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct NavPillIcon(pub usize);

/// Identifies a top navigation pill's text label by its index.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct NavPillWords(pub usize);

/// A navigation pill in the header: filled when it is the screen shown, with
/// a larger prefix icon and bold label for Lobby, Decks, and Replays.
pub fn nav(
    commands: &mut Commands,
    kit: Kit,
    text: &str,
    active: bool,
    action: impl Bundle,
) -> Entity {
    nav_indexed(commands, kit, None, text, active, action)
}

/// A navigation pill in the header tagged with its optional tab index `index`.
pub fn nav_indexed(
    commands: &mut Commands,
    kit: Kit,
    index: Option<usize>,
    text: &str,
    active: bool,
    action: impl Bundle,
) -> Entity {
    let icon = nav_glyph(text);
    let pad_x = if icon.is_some() { 12.0 } else { 14.0 };
    let face = commands
        .spawn((
            Role::Nav,
            crate::feel::ClickPulse::ghost(kit.look()),
            Node {
                min_height: kit.m.px(34.0),
                padding: UiRect::axes(kit.m.px(pad_x), px_fixed(0.0)),
                column_gap: kit.m.px(7.0),
                align_items: AlignItems::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(if active {
                kit.look().selected
            } else {
                Color::NONE
            }),
            BorderColor::all(if active {
                kit.look().accent.with_alpha(0.42)
            } else {
                Color::NONE
            }),
            UiTransform::default(),
            if active {
                crate::feel::Feel {
                    lift: 0.0,
                    ..crate::feel::Feel::new(kit.look().selected)
                }
            } else {
                crate::feel::Feel::tinting_to(Color::NONE, kit.look().hover)
            },
        ))
        .id();
    if let Some(i) = index {
        commands.entity(face).insert(NavPillFace(i));
    }
    let ink = if active {
        kit.look().ink
    } else {
        kit.look().muted
    };
    if let Some(glyph) = icon {
        let mark = commands
            .spawn((
                Text::new(glyph.to_string()),
                icon_tf(kit.fonts, kit.m.text * 1.05),
                TextColor(if active { kit.look().accent } else { ink }),
                Pickable::IGNORE,
            ))
            .id();
        if let Some(i) = index {
            commands.entity(mark).insert(NavPillIcon(i));
        }
        commands.entity(face).add_child(mark);
    }
    let words = commands
        .spawn((
            Text::new(text),
            tf_bold(kit.fonts, kit.m.small * 1.05),
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    if let Some(i) = index {
        commands.entity(words).insert(NavPillWords(i));
    }
    commands.entity(face).add_child(words);
    hit(commands, kit, face, action)
}

/// A filter chip: on or off, an optional count, an optional `×`.
pub fn chip(
    commands: &mut Commands,
    kit: Kit,
    text: &str,
    on: bool,
    count: Option<u32>,
    removable: bool,
    action: impl Bundle,
) -> Entity {
    let face = chip_face(commands, kit, text, on, None, count, removable);
    hit(commands, kit, face, action)
}

/// One of several things that may be on together: a check when it is, a plus
/// when it is not.
pub fn tick_chip(
    commands: &mut Commands,
    kit: Kit,
    text: &str,
    on: bool,
    action: impl Bundle,
) -> Entity {
    let face = chip_face(commands, kit, text, on, None, None, false);
    let (sign, ink) = if on {
        (crate::glyph::CHECK, kit.look().accent)
    } else {
        (crate::glyph::PLUS, kit.look().muted)
    };
    let mark = commands
        .spawn((
            Text::new(sign.to_string()),
            icon_tf(kit.fonts, kit.m.small * 0.76),
            TextColor(ink),
            Node {
                width: px_fixed(kit.m.small * 0.8),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(face).insert_children(0, &[mark]);
    hit(commands, kit, face, action)
}

/// What a field can be filled with at a press, quieter than what is chosen.
pub fn offer_chip(commands: &mut Commands, kit: Kit, text: &str, action: impl Bundle) -> Entity {
    let rim = kit.look().border;
    let face = chip_face(commands, kit, text, false, Some(rim), None, false);
    commands
        .entity(face)
        .remove::<BackgroundGradient>()
        .insert((
            BackgroundColor(Color::NONE),
            crate::feel::Feel::rising_to(Color::NONE, kit.look().control_hot),
        ));
    hit(commands, kit, face, action)
}

/// A chip that is on and holds harder than on, rimmed in red: a step of the
/// rail that stops even while the client skips ahead (report 01a23872).
pub fn hard_chip(commands: &mut Commands, kit: Kit, text: &str, action: impl Bundle) -> Entity {
    let face = chip_face(commands, kit, text, true, Some(tokens::DANGER), None, false);
    hit(commands, kit, face, action)
}

/// A choice that keeps its category colour even when another option is
/// selected. Selection is indicated by the filled surface and typography.
pub fn category_chip(
    commands: &mut Commands,
    kit: Kit,
    text: &str,
    on: bool,
    ink: Color,
    action: impl Bundle,
) -> Entity {
    let face = chip_face(commands, kit, text, on, Some(ink), None, false);
    hit(commands, kit, face, action)
}

/// A [`chip`]'s visual, rimmed in `rim` when given and as its state says
/// otherwise.
fn chip_face(
    commands: &mut Commands,
    kit: Kit,
    text: &str,
    on: bool,
    rim: Option<Color>,
    count: Option<u32>,
    removable: bool,
) -> Entity {
    // The visual is 40 under a finger and 32 under a pointer (S4-2); the
    // wrapper is 44 either way under Touch.
    let height = if kit.m.touch() {
        40.0
    } else {
        kit.m.scaled(32.0)
    };
    let rest_rim = rim.unwrap_or(if on {
        kit.look().accent
    } else {
        Weight::Secondary.rim(kit.look())
    });
    let face = commands
        .spawn((
            Role::Chip,
            Node {
                min_height: px_fixed(height),
                padding: UiRect::axes(kit.m.px(12.0), px_fixed(0.0)),
                column_gap: kit.m.px(6.0),
                align_items: AlignItems::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_PILL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(if on {
                kit.look().selected
            } else {
                kit.look().control
            }),
            button_surface_gradient(
                kit.look(),
                if on {
                    Weight::Primary
                } else {
                    Weight::Secondary
                },
                false,
            ),
            BorderColor::all(rest_rim),
            super::surfaces::elevation_control(),
            if on {
                crate::feel::Feel::new(kit.look().selected)
            } else {
                crate::feel::Feel::rising_to(kit.look().control, kit.look().control_hot)
            },
            crate::feel::FeelBorder {
                rest: rest_rim,
                hot: kit.look().accent.with_alpha(0.88),
                press: kit.look().primary_edge,
            },
            crate::feel::FeelShadow,
            crate::feel::ClickPulse::secondary(kit.look()),
        ))
        .id();
    let words = if let Some(rest) = text.strip_prefix("\u{2605} ") {
        let star = commands
            .spawn((
                Text::new("\u{f005}"),
                icon_tf(kit.fonts, kit.m.small * 0.88),
                TextColor(if on { kit.look().accent } else { tokens::GOLD }),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(face).add_child(star);
        label(commands, kit, rest, kit.m.small, kit.look().ink)
    } else {
        label(commands, kit, text, kit.m.small, kit.look().ink)
    };
    commands.entity(face).add_child(words);
    if let Some(n) = count {
        let badge = label(commands, kit, &n.to_string(), kit.m.small, kit.look().muted);
        commands.entity(badge).insert(Role::Count);
        commands.entity(face).add_child(badge);
    }
    if removable {
        let mark = commands
            .spawn((
                Text::new("\u{f00d}"),
                icon_tf(kit.fonts, kit.m.small * 0.8),
                TextColor(kit.look().muted),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(face).add_child(mark);
    }
    face
}

/// A row of tabs with an underline under the selected one; counts after
/// the label. `action(i)` is tab `i`'s action.
pub fn tabs<B: Bundle>(
    commands: &mut Commands,
    kit: Kit,
    items: &[(&str, Option<u32>)],
    selected: usize,
    action: impl Fn(usize) -> B,
) -> Entity {
    let bar = commands
        .spawn((
            Node {
                column_gap: kit.m.px(16.0),
                border: UiRect::bottom(px_fixed(1.0)),
                ..default()
            },
            BorderColor::all(kit.look().border),
            Pickable::IGNORE,
        ))
        .id();
    for (i, (text, count)) in items.iter().enumerate() {
        let on = i == selected;
        let face = commands
            .spawn((
                Role::Tab,
                crate::feel::ClickPulse::ghost(kit.look()),
                Node {
                    min_height: px_fixed(kit.m.control),
                    column_gap: kit.m.px(6.0),
                    align_items: AlignItems::Center,
                    border: UiRect::bottom(px_fixed(2.0)),
                    ..default()
                },
                BorderColor::all(if on { kit.look().accent } else { Color::NONE }),
                BackgroundColor(Color::NONE),
                crate::feel::Feel::tinting_to(Color::NONE, kit.look().hover),
            ))
            .id();
        let words = label(
            commands,
            kit,
            text,
            kit.m.text,
            if on { kit.look().ink } else { kit.look().muted },
        );
        commands.entity(face).add_child(words);
        if let Some(n) = count {
            let badge = label(commands, kit, &n.to_string(), kit.m.small, kit.look().muted);
            commands.entity(badge).insert(Role::Count);
            commands.entity(face).add_child(badge);
        }
        let wrapper = hit(commands, kit, face, action(i));
        commands.entity(bar).add_child(wrapper);
    }
    bar
}

/// How much a segment grows under the pointer and gives under a press:
/// less than a button's, as it stands shoulder to shoulder with others.
const SEGMENT_LIFT: f32 = 0.03;

/// Visual ground, border, and pointer feel for a segment in its active or idle state.
pub fn segment_style(
    look: &Look,
    on: bool,
) -> (Color, Color, crate::feel::Feel, crate::feel::FeelBorder) {
    if on {
        let rim = look.accent.with_alpha(0.45);
        (
            look.selected,
            rim,
            crate::feel::Feel::lifting(
                look.selected,
                crate::feel::lighter(look.selected, 0.12),
                SEGMENT_LIFT,
            ),
            crate::feel::FeelBorder {
                rest: rim,
                hot: look.accent.with_alpha(0.75),
                press: look.accent.with_alpha(0.35),
            },
        )
    } else {
        (
            Color::NONE,
            Color::NONE,
            crate::feel::Feel::lifting(Color::NONE, look.hover, SEGMENT_LIFT),
            crate::feel::FeelBorder {
                rest: Color::NONE,
                hot: look.border.with_alpha(0.65),
                press: look.border.with_alpha(0.45),
            },
        )
    }
}

/// The face of one segment of a segmented control.
pub fn segment_face(
    commands: &mut Commands,
    look: &Look,
    min_height: f32,
    pad_x: Val,
    width: Option<Val>,
    outer_radius: f32,
    on: bool,
) -> Entity {
    let radius = (outer_radius - 2.0).max(4.0);
    let (ground, rim, feel, fb) = segment_style(look, on);
    let mut node = Node {
        min_height: px_fixed(min_height),
        padding: UiRect::axes(pad_x, px_fixed(0.0)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border: UiRect::all(px_fixed(1.0)),
        border_radius: BorderRadius::all(px_fixed(radius)),
        ..default()
    };
    if let Some(w) = width {
        node.width = w;
    }
    commands
        .spawn((
            Role::Segment,
            crate::feel::ClickPulse::ghost(look),
            node,
            BackgroundColor(ground),
            BorderColor::all(rim),
            feel,
            fb,
        ))
        .id()
}

/// A segmented control of two to eight options; the chosen one filled.
pub fn segmented<B: Bundle>(
    commands: &mut Commands,
    kit: Kit,
    items: &[&str],
    selected: usize,
    action: impl Fn(usize) -> B,
) -> Entity {
    let outer_h = kit.m.control.max(kit.m.hit);
    let inner_h = (outer_h - 6.0).max(20.0);
    let group = commands
        .spawn((
            Node {
                min_height: px_fixed(outer_h),
                padding: UiRect::horizontal(px_fixed(2.0)),
                column_gap: px_fixed(2.0),
                align_items: AlignItems::Center,
                // Wider than its row (four German camera choices at 640 px,
                // beta.6 QA), its segments wrap rather than leave the window.
                flex_wrap: FlexWrap::Wrap,
                row_gap: px_fixed(4.0),
                max_width: Val::Percent(100.0),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(kit.look().control),
            BorderColor::all(kit.look().border),
            super::surfaces::elevation_control(),
            Pickable::IGNORE,
        ))
        .id();
    for (i, text) in items.iter().enumerate() {
        let on = i == selected;
        let face = segment_face(
            commands,
            kit.look(),
            inner_h,
            kit.m.px(12.0),
            None,
            RADIUS_CONTROL,
            on,
        );
        commands
            .entity(face)
            .entry::<Node>()
            .and_modify(|mut node| node.flex_grow = 1.0);
        let words = label(
            commands,
            kit,
            text,
            kit.m.small,
            if on { kit.look().ink } else { kit.look().muted },
        );
        commands.entity(face).add_child(words);
        let wrapper = hit(commands, kit, face, action(i));
        commands
            .entity(wrapper)
            .entry::<Node>()
            .and_modify(|mut node| {
                // Share the track's full width when a column parent stretches
                // the control (leaving no empty hollow void), while staying
                // snug to the labels in an auto-sized row.
                node.flex_grow = 1.0;
                // Bleed the hit box 1 px into the outer frame's 1 px border so
                // the outer track matches `button` height to the pixel while
                // `Role::Hit` keeps its full `kit.m.hit` vertical span.
                node.margin = UiRect::vertical(px_fixed(-1.0));
            });
        commands.entity(group).add_child(wrapper);
    }
    group
}

/// An icon-only segmented control (e.g. view switcher: List / Grid / Compact),
/// styled as a single unified pill with distinct clickable icon segments and
/// tooltips on each segment.
pub fn segmented_icons<B: Bundle>(
    commands: &mut Commands,
    kit: Kit,
    items: &[(char, &str)],
    selected: usize,
    action: impl Fn(usize) -> B,
) -> Entity {
    let outer_h = kit.m.control.max(kit.m.hit);
    let inner_h = (outer_h - 6.0).max(20.0);
    let seg_w = (inner_h + 2.0).max(28.0);
    let group = commands
        .spawn((
            Node {
                height: px_fixed(outer_h),
                min_height: px_fixed(outer_h),
                padding: UiRect::horizontal(px_fixed(2.0)),
                column_gap: px_fixed(2.0),
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(kit.look().control),
            BorderColor::all(kit.look().border),
            super::surfaces::elevation_control(),
            Pickable::IGNORE,
        ))
        .id();
    for (i, (glyph, tip)) in items.iter().enumerate() {
        let on = i == selected;
        let face = segment_face(
            commands,
            kit.look(),
            inner_h,
            px_fixed(0.0),
            Some(px_fixed(seg_w)),
            RADIUS_CONTROL,
            on,
        );
        let icon_node = commands
            .spawn((
                Text::new(glyph.to_string()),
                crate::fonts::icon_tf(kit.fonts, kit.m.small),
                TextColor(if on { kit.look().ink } else { kit.look().muted }),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(face).add_child(icon_node);
        let wrapper = hit(
            commands,
            kit,
            face,
            (action(i), HoverHint((*tip).to_owned())),
        );
        let touch = kit.m.touch();
        commands
            .entity(wrapper)
            .entry::<Node>()
            .and_modify(move |mut node| {
                if !touch {
                    node.min_width = px_fixed(seg_w);
                }
                node.margin = UiRect::vertical(px_fixed(-1.0));
            });
        commands.entity(group).add_child(wrapper);
    }
    group
}

/// A toggle's size: the track, the knob, and the air round the knob.
const TRACK_W: f32 = 44.0;
const TRACK_H: f32 = 24.0;
const KNOB: f32 = 18.0;
const KNOB_AIR: f32 = 3.0;

/// How fast a toggle's knob crosses and its track changes colour: about
/// 180 ms to settle, eased out (owner, 09.10.2026: "a nice on/off switching
/// animation").
pub const TOGGLE_RATE: f32 = 22.0;

/// A toggle on its way between off and on.
///
/// The screen is rebuilt from the setting, so a press draws a **new**
/// toggle already standing at its end. What the toggle showed is therefore
/// kept by its focus stop ([`ToggleShown`]), and a toggle drawn again under
/// the same stop starts where the last one stood and slides on from there.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct ToggleMotion {
    /// What the setting says.
    pub on: bool,
    /// Where the knob stands, 0 (off) to 1 (on); `None` until the first frame
    /// has read the stop's memory.
    pub shown: Option<f32>,
    /// How far the pointer warms the track, -1 (pressed) to 1 (hovered).
    pub warmth: f32,
    hour: super::look::Hour,
    knob: Entity,
}

/// Where each stop's toggle last stood, so a rebuilt one carries on.
#[derive(Resource, Default, Debug)]
pub struct ToggleShown(pub std::collections::HashMap<super::focus::Stop, f32>);

/// The knob's left edge at `shown` (0 off, 1 on), inside the track's border.
fn knob_left(shown: f32) -> f32 {
    KNOB_AIR + (TRACK_W - 2.0 - KNOB - 2.0 * KNOB_AIR) * shown
}

/// Only the decorative child translates. The hit area and the layout tree
/// stay fixed when the knob reverses direction halfway through a slide.
fn knob_offset(shown: f32) -> bevy::ui::Val2 {
    bevy::ui::Val2::new(px_fixed(knob_left(shown) - knob_left(0.)), px_fixed(0.))
}

/// The track's ground at `shown`, warmed by the pointer.
fn track_ground(look: &Look, shown: f32, warmth: f32) -> Color {
    let ground = crate::feel::blend(look.track_off, look.accent, shown);
    if warmth >= 0.0 {
        crate::feel::lighter(ground, 0.14 * warmth)
    } else {
        crate::feel::lighter(ground, 0.08 * warmth)
    }
}

/// A toggle, 44 × 24 (§2.4): a knob that slides and a track whose colour
/// eases between off and on, both at once ([`animate_toggles`]).
pub fn toggle(commands: &mut Commands, kit: Kit, on: bool, action: impl Bundle) -> Entity {
    let at = f32::from(u8::from(on));
    let track = commands
        .spawn((
            Role::Toggle,
            Node {
                width: px_fixed(TRACK_W),
                height: px_fixed(TRACK_H),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(track_ground(kit.look(), at, 0.0)),
            BorderColor::all(kit.look().border),
            super::surfaces::elevation_control_disabled(),
        ))
        .id();
    let knob = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(knob_left(0.)),
                top: px_fixed(KNOB_AIR - 1.0),
                width: px_fixed(KNOB),
                height: px_fixed(KNOB),
                border_radius: BorderRadius::all(px_fixed(RADIUS_PILL)),
                ..default()
            },
            bevy::ui::UiTransform::from_translation(knob_offset(at)),
            BackgroundColor(kit.look().ink),
            BoxShadow(vec![ShadowStyle {
                color: Color::srgba(0.0, 0.0, 0.0, 0.35),
                x_offset: px_fixed(0.0),
                y_offset: px_fixed(1.0),
                spread_radius: px_fixed(0.0),
                blur_radius: px_fixed(2.0),
            }]),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(track).add_child(knob).insert(ToggleMotion {
        on,
        shown: None,
        warmth: 0.0,
        hour: kit.m.hour,
        knob,
    });
    hit(commands, kit, track, action)
}

/// Slides each toggle's knob towards its setting and eases its track's
/// colour, from where the toggle under the same stop last stood; warms the
/// track under the pointer. Writes nothing once a toggle is at rest.
///
/// A toggle a rebuild has just drawn under the pointer is as warm as the
/// one it replaces was at the last run (`held`): picking sees the new entity
/// a frame later, and until then its track would stand cold. Where the
/// screen is rebuilt before this system (the lobby's is), the new toggle
/// also starts its slide on the frame it appears, and not from its end.
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // Bevy inputs and the two moving pieces
pub fn animate_toggles(
    time: Res<Time>,
    reduce: Option<Res<crate::motion::ReduceMotion>>,
    mut kept: ResMut<ToggleShown>,
    mut toggles: Query<(&mut ToggleMotion, &mut BackgroundColor, Option<&ChildOf>)>,
    wrappers: Query<crate::feel::InteractionState>,
    focus: crate::feel::FeedbackFocus,
    mut knobs: Query<&mut bevy::ui::UiTransform>,
    mut held: Local<Option<(super::focus::Stop, f32, f32)>>,
) {
    let still = crate::motion::ReduceMotion::on(reduce.as_deref());
    let step = crate::motion::exp_step(TOGGLE_RATE, time.delta_secs(), still);
    let response = crate::feel::Response::new(time.delta_secs(), still);
    let focus = focus.entity();
    let was_held = held.take();
    for (mut motion, mut ground, parent) in &mut toggles {
        let owner = parent.map(ChildOf::parent);
        let state = owner
            .and_then(|id| wrappers.get(id).ok())
            .unwrap_or_default();
        let stop = state.4;
        let target = f32::from(u8::from(motion.on));
        let mut warm_to = crate::feel::target(state, owner.is_some() && owner == focus);
        if motion.shown.is_none()
            && !state.3
            && let Some((_, warmth, towards)) =
                was_held.filter(|(was, ..)| stop.is_some_and(|stop| stop == was))
        {
            motion.warmth = warmth;
            if warm_to == 0.0 {
                warm_to = towards;
            }
        }
        let from = motion
            .shown
            .unwrap_or_else(|| stop.and_then(|s| kept.0.get(s).copied()).unwrap_or(target));
        if motion.shown.is_some()
            && (from - target).abs() < f32::EPSILON
            && (motion.warmth - warm_to).abs() < f32::EPSILON
        {
            if warm_to != 0.0
                && let Some(stop) = stop
            {
                *held = Some((*stop, warm_to, warm_to));
            }
            continue;
        }
        let mut shown = from + (target - from) * step;
        if (shown - target).abs() < 0.002 {
            shown = target;
        }
        let warmth = if state.3 {
            0.
        } else {
            response.approach(motion.warmth, warm_to)
        };
        let moved = motion.shown != Some(shown);
        if moved {
            motion.shown = Some(shown);
        }
        if motion.warmth.to_bits() != warmth.to_bits() {
            motion.warmth = warmth;
        }
        if warm_to != 0.0
            && let Some(stop) = stop
        {
            *held = Some((*stop, warmth, warm_to));
        }
        if let Some(stop) = stop
            && kept
                .0
                .get(stop)
                .is_none_or(|was| (was - shown).abs() > f32::EPSILON)
        {
            kept.0.insert(*stop, shown);
        }
        let colour = track_ground(motion.hour.look(), shown, warmth);
        if ground.0 != colour {
            ground.0 = colour;
        }
        if moved && let Ok(mut knob) = knobs.get_mut(motion.knob) {
            let offset = knob_offset(shown);
            if knob.translation != offset {
                knob.translation = offset;
            }
        }
    }
}

/// A stepper: `− n +`. On a phone it stands in for an eight-way segmented
/// control (Players, §5).
pub fn stepper(
    commands: &mut Commands,
    kit: Kit,
    value: &str,
    less: impl Bundle,
    more: impl Bundle,
) -> Entity {
    stepper_room(commands, kit, value, value, less, more)
}

/// The width a bold value of `chars` characters takes at the body size,
/// roughly (Alegreya Sans Bold averages about half an em): what a stepper
/// keeps for its value so the `+` does not move as the value changes.
fn value_room(kit: Kit, chars: usize) -> f32 {
    #[allow(clippy::cast_precision_loss)] // a value is a few characters
    let chars = chars as f32;
    (chars * kit.m.text * crate::fonts::UI_SCALE * 0.52).max(kit.m.scaled(32.0))
}

/// A [`stepper`] that keeps room for its widest value, `widest`, whatever
/// value it shows (an arrangement's name, "Default"): the value never wraps
/// or is cut, and the `+` stands still (owner, 09.10.2026: "Defa").
pub fn stepper_room(
    commands: &mut Commands,
    kit: Kit,
    value: &str,
    widest: &str,
    less: impl Bundle,
    more: impl Bundle,
) -> Entity {
    steps(commands, kit, ["\u{2212}", "+"], value, widest, less, more)
}

/// A [`stepper_room`] for one of many answers that are turned through and are
/// no more and no less than each other: arrows stand in the signs' places.
pub fn turner(
    commands: &mut Commands,
    kit: Kit,
    value: &str,
    widest: &str,
    back: impl Bundle,
    on: impl Bundle,
) -> Entity {
    steps(
        commands,
        kit,
        ["\u{2039}", "\u{203a}"],
        value,
        widest,
        back,
        on,
    )
}

fn steps(
    commands: &mut Commands,
    kit: Kit,
    signs: [&str; 2],
    value: &str,
    widest: &str,
    less: impl Bundle,
    more: impl Bundle,
) -> Entity {
    let group = commands
        .spawn((
            Role::Stepper,
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let minus = button(
        commands,
        kit,
        signs[0],
        Weight::Secondary,
        Live::Yes,
        None,
        less,
    );
    let room = value_room(kit, widest.chars().count().max(value.chars().count()));
    // The value centred in the room kept for the widest: a box of that width
    // round words that never wrap.
    let shown = commands
        .spawn((
            Node {
                min_width: px_fixed(room),
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let words = commands
        .spawn((
            Text::new(value),
            tf_bold(kit.fonts, kit.m.text),
            TextColor(kit.look().ink),
            TextLayout::new(Justify::Center, LineBreak::NoWrap),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(shown).add_child(words);
    let plus = button(
        commands,
        kit,
        signs[1],
        Weight::Secondary,
        Live::Yes,
        None,
        more,
    );
    commands.entity(group).add_children(&[minus, shown, plus]);
    group
}

/// A slider's state: 0 to 100. A press or a drag on the track sets it;
/// the screen reads it back (`Changed<Slider>`).
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Slider {
    /// The value, 0 to 100.
    pub value: u8,
    fill: Entity,
    knob: Entity,
    readout: Entity,
}

/// Crisp two-layer contact shadow under slider and toggle thumbs.
fn knob_shadow() -> BoxShadow {
    BoxShadow(vec![
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.38),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(1.5),
            spread_radius: px_fixed(0.0),
            blur_radius: px_fixed(3.0),
        },
        ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.44),
            x_offset: px_fixed(0.0),
            y_offset: px_fixed(4.0),
            spread_radius: px_fixed(-1.0),
            blur_radius: px_fixed(9.0),
        },
    ])
}

/// A slider: 0–100, a value label, a 44-tall track and a 20-px knob (§2.4).
pub fn slider(commands: &mut Commands, kit: Kit, value: u8, action: impl Bundle) -> Entity {
    slider_with_readout(commands, kit, value, action, |v| format!("{v} %"))
}

#[derive(Component)]
struct SliderReadout(fn(u8) -> String);

impl SliderReadout {
    fn mount(self, commands: &mut Commands, kit: Kit, value: u8) -> Entity {
        let text = (self.0)(value);
        let readout = label(commands, kit, &text, kit.m.small, kit.look().ink);
        commands.entity(readout).insert((
            self,
            Node {
                min_width: kit.m.px(44.0),
                ..default()
            },
        ));
        readout
    }
}

/// A standard slider whose readout displays the caller's units. The input
/// and track still use 0–100, including at the keyboard and under UI scaling.
pub fn slider_with_readout(
    commands: &mut Commands,
    kit: Kit,
    value: u8,
    action: impl Bundle,
    format_value: fn(u8) -> String,
) -> Entity {
    let value = value.min(100);
    // On a phone it stands beside its row's words where they leave room, so
    // three rows still show in the 390-px height (§2.7, M4-6); a narrower
    // row wraps it under them, where it grows to the full width.
    let width = if kit.m.frame == super::size::Frame::Phone {
        Node {
            flex_grow: 1.0,
            flex_basis: kit.m.px(240.0),
            ..default()
        }
    } else {
        Node {
            width: Val::Percent(100.0),
            ..default()
        }
    };
    let row = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                // The knob stands half over the track's end.
                column_gap: kit.m.px(20.0),
                ..width
            },
            Pickable::IGNORE,
        ))
        .id();
    let rail = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: px_fixed(4.0),
                border_radius: BorderRadius::all(px_fixed(RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(kit.look().disabled.with_alpha(0.25)),
            Pickable::IGNORE,
        ))
        .id();
    let fill = commands
        .spawn((
            Node {
                width: Val::Percent(f32::from(value)),
                height: Val::Percent(100.0),
                border_radius: BorderRadius::all(px_fixed(RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(kit.look().accent),
            Pickable::IGNORE,
        ))
        .id();
    let knob = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(f32::from(value)),
                width: px_fixed(20.0),
                height: px_fixed(20.0),
                margin: UiRect::left(px_fixed(-10.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(kit.look().ink),
            knob_shadow(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(rail).add_child(fill);
    let readout = SliderReadout(format_value).mount(commands, kit, value);
    let track = commands
        .spawn((
            Role::Slider,
            Node {
                flex_grow: 1.0,
                min_height: px_fixed(kit.m.hit.max(tokens::HIT)),
                align_items: AlignItems::Center,
                ..default()
            },
            Slider {
                value,
                fill,
                knob,
                readout,
            },
            action,
        ))
        .id();
    commands.entity(track).add_children(&[rail, knob]);
    commands
        .entity(track)
        .observe(slide_on_press)
        .observe(slide_on_drag);
    commands.entity(row).add_children(&[track, readout]);
    row
}

/// The value a pointer at `x` (logical) means on a track spanning
/// `left..left + width`: 0 to 100, clamped.
#[must_use]
pub fn slider_value_at(x: f32, left: f32, width: f32) -> u8 {
    if width <= 0.0 {
        return 0;
    }
    let share = ((x - left) / width).clamp(0.0, 1.0);
    // In 0..=100 by the clamp above.
    (share * 100.0).round() as u8
}

fn slide_to(
    entity: Entity,
    x: f32,
    sliders: &mut Query<(&mut Slider, &ComputedNode, &UiGlobalTransform)>,
) {
    let Ok((mut slider, node, place)) = sliders.get_mut(entity) else {
        return;
    };
    let scale = node.inverse_scale_factor;
    let width = node.size().x * scale;
    let left = place.translation.x * scale - width / 2.0;
    let value = slider_value_at(x, left, width);
    if slider.value != value {
        slider.value = value;
    }
}

fn slide_on_press(
    press: On<PointerPress>,
    ui: Option<Res<UiScale>>,
    mut sliders: Query<(&mut Slider, &ComputedNode, &UiGlobalTransform)>,
) {
    slide_to(
        press.entity,
        press.pointer.position.x / ui.as_deref().map_or(1.0, |ui| ui.0),
        &mut sliders,
    );
}

fn slide_on_drag(
    drag: On<PointerDrag>,
    ui: Option<Res<UiScale>>,
    mut sliders: Query<(&mut Slider, &ComputedNode, &UiGlobalTransform)>,
) {
    slide_to(
        drag.entity,
        drag.pointer.position.x / ui.as_deref().map_or(1.0, |ui| ui.0),
        &mut sliders,
    );
}

/// Draws a slider's value where it changed: the fill, the knob, the readout.
fn draw_sliders(
    sliders: Query<&Slider, Changed<Slider>>,
    mut nodes: Query<&mut Node>,
    mut texts: Query<(&mut Text, &SliderReadout)>,
) {
    for slider in &sliders {
        let share = Val::Percent(f32::from(slider.value));
        if let Ok(mut fill) = nodes.get_mut(slider.fill) {
            fill.width = share;
        }
        if let Ok(mut knob) = nodes.get_mut(slider.knob) {
            knob.left = share;
        }
        if let Ok((mut text, readout)) = texts.get_mut(slider.readout) {
            text.0 = (readout.0)(slider.value);
        }
    }
}

/// A search field's look: the magnifier, the text or its hint, the `/` cap
/// under a pointer, a clear `×` once something is typed. The typing itself
/// is the lobby's field (`lobby::text_field`); this is the shell's face.
pub fn search(
    commands: &mut Commands,
    kit: Kit,
    text: &str,
    hint: &str,
    action: impl Bundle,
) -> Entity {
    let face = field(commands, kit, '\u{f002}', text, hint, action);
    if text.is_empty() {
        if let Some(cap) = key_cap(commands, kit, "/") {
            commands.entity(face).add_child(cap);
        }
    } else {
        let clear = commands
            .spawn((
                Text::new("\u{f00d}"),
                icon_tf(kit.fonts, kit.m.small),
                TextColor(kit.look().muted),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(face).add_child(clear);
    }
    face
}

/// A one-line field's look: `glyph` saying what goes in it, then the text,
/// or its hint while it is empty. With a [`super::focus::ShellField`] in
/// `action` the kit edits it ([`super::focus`]), and its words follow.
pub fn field(
    commands: &mut Commands,
    kit: Kit,
    glyph: char,
    text: &str,
    hint: &str,
    action: impl Bundle,
) -> Entity {
    let face = commands
        .spawn((
            Role::Field,
            Node {
                min_height: px_fixed(kit.m.field),
                width: Val::Percent(100.0),
                padding: UiRect::axes(px_fixed(kit.m.field_pad), px_fixed(0.0)),
                column_gap: px_fixed(kit.m.field_pad / 1.5),
                align_items: AlignItems::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_CONTROL)),
                overflow: Overflow::clip_x(),
                ..default()
            },
            BackgroundColor(kit.look().control),
            BorderColor::all(kit.look().border),
            super::surfaces::elevation_subcard(),
            action,
        ))
        .id();
    let mark = commands
        .spawn((
            Text::new(glyph.to_string()),
            icon_tf(kit.fonts, kit.m.small),
            TextColor(kit.look().muted),
            Pickable::IGNORE,
        ))
        .id();
    let (shown, ink) = if text.is_empty() {
        (hint, kit.look().muted)
    } else {
        (text, kit.look().ink)
    };
    let words = label(commands, kit, shown, kit.m.text, ink);
    commands.entity(words).insert((
        super::focus::FieldWords,
        Node {
            flex_grow: 1.0,
            min_width: px_fixed(0.0),
            ..default()
        },
    ));
    commands.entity(face).add_children(&[mark, words]);
    face
}

/// The controls' own systems.
pub fn install(app: &mut App) {
    if !app.is_plugin_added::<bevy::ui_widgets::ScrollbarPlugin>() {
        app.add_plugins(bevy::ui_widgets::ScrollbarPlugin);
    }
    // The wheel, and the bars that stand while a list runs over.
    crate::scroll::install(app);
    app.init_resource::<ToggleShown>()
        .add_systems(Update, (show_tooltips, draw_sliders, animate_toggles))
        .add_systems(
            PostUpdate,
            super::tooltip::place_detail_tooltips
                .after(bevy::ui::UiSystems::Layout)
                .before(bevy::ui::UiSystems::PostLayout),
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slider_reads_the_pointer_across_its_track_and_clamps() {
        assert_eq!(slider_value_at(100.0, 100.0, 200.0), 0);
        assert_eq!(slider_value_at(200.0, 100.0, 200.0), 50);
        assert_eq!(slider_value_at(300.0, 100.0, 200.0), 100);
        assert_eq!(slider_value_at(-50.0, 100.0, 200.0), 0);
        assert_eq!(slider_value_at(999.0, 100.0, 200.0), 100);
        assert_eq!(slider_value_at(5.0, 0.0, 0.0), 0);
    }

    #[test]
    fn slider_press_keeps_the_same_value_under_ui_scale_and_os_dpi() {
        use bevy::camera::{ManualTextureViewHandle, NormalizedRenderTarget};
        use bevy::picking::{
            backend::HitData,
            events::Pointer,
            pointer::{Location, PointerId},
        };
        for ui in [0.5, 0.75, 1.0, 1.75] {
            for dpi in [1.0, 2.0] {
                let mut app = App::new();
                app.insert_resource(UiScale(ui));
                let scale = ui * dpi;
                let entity = app
                    .world_mut()
                    .spawn((
                        Slider {
                            value: 0,
                            fill: Entity::PLACEHOLDER,
                            knob: Entity::PLACEHOLDER,
                            readout: Entity::PLACEHOLDER,
                        },
                        ComputedNode {
                            size: Vec2::new(200.0, 40.0) * scale,
                            inverse_scale_factor: 1.0 / scale,
                            ..default()
                        },
                        UiGlobalTransform::from_xy(200.0 * scale, 100.0 * scale),
                    ))
                    .observe(slide_on_press)
                    .id();
                app.world_mut().trigger(PointerPress {
                    entity,
                    pointer: Pointer::new(
                        PointerId::Mouse,
                        Location {
                            target: NormalizedRenderTarget::TextureView(ManualTextureViewHandle(1)),
                            position: Vec2::new(250.0, 100.0) * ui,
                        },
                    ),
                    button: PointerButton::Primary,
                    hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
                    count: 1,
                });
                assert_eq!(
                    app.world().get::<Slider>(entity).unwrap().value,
                    75,
                    "UI {ui}, DPI {dpi}"
                );
            }
        }
    }

    fn fonts() -> UiFonts {
        UiFonts {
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
        }
    }

    /// An app running what moves the kit's controls: the pointer's feel and
    /// the toggles, with motion allowed or not.
    fn moving(still: bool) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            // Sixty frames a second, whatever the machine running the test.
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_micros(16_667),
            ))
            .init_resource::<ToggleShown>()
            .init_resource::<crate::feel::Held>()
            .add_systems(Update, (crate::feel::feel, animate_toggles));
        if still {
            // What `ambience::mirror_motion` keeps equal to the setting, and
            // what `feel` reads.
            app.insert_resource(crate::motion::ReduceMotion(true));
        }
        app
    }

    /// Makes something with the kit, at the default step on a desktop.
    fn make<T>(app: &mut App, build: impl FnOnce(&mut Commands, Kit) -> T) -> T {
        let fonts = fonts();
        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(
                super::super::size::Viewport::desktop(1920.0, 1080.0),
                super::super::size::TextSize::M,
            ),
            language: baylee_client_core::Lang::En,
        };
        let made = {
            let mut commands = app.world_mut().commands();
            build(&mut commands, kit)
        };
        app.world_mut().flush();
        made
    }

    fn face_of(app: &App, wrapper: Entity) -> Entity {
        app.world().get::<Children>(wrapper).expect("a face")[0]
    }

    #[test]
    fn sliders_keep_their_own_units_when_a_drag_repaints_them() {
        let mut app = App::new();
        app.add_systems(Update, draw_sliders);
        let default_row = make(&mut app, |cmd, kit| slider(cmd, kit, 50, ()));
        let custom = make(&mut app, |cmd, kit| {
            slider_with_readout(cmd, kit, 50, (), |v| format!("{} cm", 100 + v))
        });
        for (row, initial, changed) in [(default_row, "50 %", "75 %"), (custom, "150 cm", "175 cm")]
        {
            let track = face_of(&app, row);
            let label = app.world().get::<Slider>(track).unwrap().readout;
            assert_eq!(app.world().get::<Text>(label).unwrap().0, initial);
            app.world_mut().get_mut::<Slider>(track).unwrap().value = 75;
            app.update();
            assert_eq!(app.world().get::<Text>(label).unwrap().0, changed);
        }
    }

    fn point(app: &mut App, wrapper: Entity, how: PickingInteraction) {
        app.world_mut().entity_mut(wrapper).insert(how);
    }

    fn scale(app: &App, face: Entity) -> f32 {
        app.world()
            .get::<UiTransform>(face)
            .expect("a transform")
            .scale
            .x
    }

    fn ground(app: &App, face: Entity) -> Color {
        app.world()
            .get::<BackgroundColor>(face)
            .expect("a ground")
            .0
    }

    /// Every pressable control the kit draws answers the pointer on its face
    /// though the pointer is over its hit area: it lightens under a hover,
    /// darkens under a press (a chip and a pill also give; a button stays in
    /// its hit rectangle), and gets there over frames, not at once (owner,
    /// 09.10.2026: "no hover and click animations").
    #[test]
    fn the_kit_s_controls_answer_the_pointer_over_frames() {
        type Maker = fn(&mut Commands, Kit) -> Entity;
        let makers: [(&str, Maker); 6] = [
            ("primary", |c, k| {
                button(c, k, "Go", Weight::Primary, Live::Yes, Some("Enter"), ())
            }),
            ("secondary", |c, k| {
                button(c, k, "Back", Weight::Secondary, Live::Yes, None, ())
            }),
            ("ghost", |c, k| {
                button(c, k, "Later", Weight::Ghost, Live::Yes, None, ())
            }),
            ("chip", |c, k| chip(c, k, "Red", false, None, false, ())),
            ("pill", |c, k| pill(c, k, None, "Gateway", true, ())),
            ("nav", |c, k| nav(c, k, "Play", false, ())),
        ];
        for (what, maker) in makers {
            let mut app = moving(false);
            let wrapper = make(&mut app, maker);
            let face = face_of(&app, wrapper);
            app.update();
            let rest = ground(&app, face);
            assert!((scale(&app, face) - 1.0).abs() < 1e-6, "{what} at rest");
            point(&mut app, wrapper, PickingInteraction::Hovered);
            app.update();
            app.update();
            let early_ground = ground(&app, face);
            for _ in 0..40 {
                app.update();
            }
            let lit = ground(&app, face);
            assert_ne!(lit, rest, "{what} lights under a hover");
            assert_ne!(
                early_ground, lit,
                "{what} eases into the hover, it does not jump"
            );
            assert!(
                lit.to_srgba().red > rest.to_srgba().red || lit.alpha() > rest.alpha(),
                "{what}"
            );
            let hovered = scale(&app, face);
            assert!(
                (hovered - 1.0).abs() < 1e-6,
                "{what} never enlarges on hover"
            );
            point(&mut app, wrapper, PickingInteraction::Pressed);
            for _ in 0..40 {
                app.update();
            }
            match what {
                // Retained navigation keeps its face and hit area stationary.
                "nav" => assert!((scale(&app, face) - 1.0).abs() < 1e-6),
                // A button answers a press in light and shadow, inside its
                // fixed hit rectangle (`attach_live_feel`): its face never
                // moves under the pointer that is pressing it.
                "primary" | "secondary" | "ghost" => {
                    assert!(
                        (scale(&app, face) - 1.0).abs() < 1e-6,
                        "{what} stays in its hit rectangle under a press"
                    );
                    assert_ne!(ground(&app, face), lit, "{what} darkens under a press");
                }
                _ => assert!(scale(&app, face) < 1.0, "{what} gives under a press"),
            }
            point(&mut app, wrapper, PickingInteraction::None);
            for _ in 0..60 {
                app.update();
            }
            assert!((scale(&app, face) - 1.0).abs() < 1e-3, "{what} comes back");
        }
    }

    /// The segments of a segmented control answer the pointer as buttons do.
    #[test]
    fn a_segment_lights_and_gives() {
        let mut app = moving(false);
        let group = make(&mut app, |c, k| segmented(c, k, &["One", "Two"], 0, |_| ()));
        let wrapper = app.world().get::<Children>(group).expect("segments")[1];
        let face = face_of(&app, wrapper);
        app.update();
        let rest = ground(&app, face);
        point(&mut app, wrapper, PickingInteraction::Hovered);
        for _ in 0..40 {
            app.update();
        }
        assert_ne!(ground(&app, face), rest, "an unchosen segment lights");
        assert!((scale(&app, face) - 1.0).abs() < 1e-6);
        point(&mut app, wrapper, PickingInteraction::Pressed);
        for _ in 0..40 {
            app.update();
        }
        assert!(scale(&app, face) < 1.0, "and gives under a press");
    }

    /// Under `reduce_motion` the states change at once: the first frame of a
    /// hover or press is the whole of it.
    #[test]
    fn reduce_motion_changes_the_state_at_once() {
        let mut app = moving(true);
        let wrapper = make(&mut app, |c, k| {
            button(c, k, "Go", Weight::Primary, Live::Yes, None, ())
        });
        let face = face_of(&app, wrapper);
        app.update();
        let rest = ground(&app, face);
        point(&mut app, wrapper, PickingInteraction::Hovered);
        app.update();
        let first_lit = ground(&app, face);
        app.update();
        assert_ne!(first_lit, rest);
        assert_eq!(ground(&app, face), first_lit);
        point(&mut app, wrapper, PickingInteraction::Pressed);
        app.update();
        // A button's press is a shade and no movement (`attach_live_feel`).
        let first_press = ground(&app, face);
        app.update();
        assert_ne!(first_press, first_lit);
        assert_eq!(ground(&app, face), first_press);
        assert!((scale(&app, face) - 1.0).abs() < 1e-6);
    }

    fn knob_left_of(app: &App, track: Entity) -> f32 {
        let knob = app.world().get::<Children>(track).expect("a knob")[0];
        let anchor = app.world().get::<Node>(knob).expect("a node").left;
        let offset = app
            .world()
            .get::<bevy::ui::UiTransform>(knob)
            .unwrap()
            .translation
            .x;
        match (anchor, offset) {
            (Val::Px(left), Val::Px(delta)) => left + delta,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_toggle_can_reverse_without_touching_layout_or_its_hit_area() {
        let mut app = moving(false);
        let wrapper = make(&mut app, |c, k| toggle(c, k, false, ()));
        let track = face_of(&app, wrapper);
        let knob = app.world().get::<Children>(track).unwrap()[0];
        app.update();
        let tick = app.world().read_change_tick();
        app.world_mut().get_mut::<ToggleMotion>(track).unwrap().on = true;
        app.update();
        app.update();
        let half = knob_left_of(&app, track);
        app.world_mut().get_mut::<ToggleMotion>(track).unwrap().on = false;
        app.update();
        let reverse = knob_left_of(&app, track);
        assert!(reverse > knob_left(0.) && reverse < half);
        let now = app.world().read_change_tick();
        for id in [wrapper, track, knob] {
            let entity = app.world().entity(id);
            assert!(
                !entity
                    .get_ref::<Node>()
                    .unwrap()
                    .last_changed()
                    .is_newer_than(tick, now)
            );
            if id != knob {
                assert!(
                    !entity
                        .get_ref::<bevy::ui::UiTransform>()
                        .unwrap()
                        .last_changed()
                        .is_newer_than(tick, now)
                );
            }
        }
    }

    /// A replacement toggle starts at the last visible knob position.
    #[test]
    fn a_toggle_slides_to_its_end_state_through_a_rebuild() {
        let stop = super::super::focus::Stop::new("settings", "text-face");
        let mut app = moving(false);
        let off = make(&mut app, |c, k| toggle(c, k, false, stop));
        for _ in 0..3 {
            app.update();
        }
        let track = face_of(&app, off);
        let at_off = knob_left_of(&app, track);
        // The press: the screen rebuilds with the toggle on.
        app.world_mut().entity_mut(off).despawn();
        let on = make(&mut app, |c, k| toggle(c, k, true, stop));
        let track = face_of(&app, on);
        app.update();
        let first = knob_left_of(&app, track);
        assert!(
            first < knob_left(1.0) - 1.0,
            "it starts from where it was, not at the end"
        );
        assert!(first >= at_off, "and moves on from there");
        for _ in 0..80 {
            app.update();
        }
        assert!(
            (knob_left_of(&app, track) - knob_left(1.0)).abs() < 1e-3,
            "it reaches the end"
        );
        assert_eq!(
            app.world()
                .get::<BackgroundColor>(track)
                .expect("a track")
                .0,
            track_ground(&crate::look::TAVERN, 1.0, 0.0),
            "the track is the accent"
        );
        let tick = app
            .world()
            .entity(track)
            .get_ref::<BackgroundColor>()
            .map(|r| r.last_changed());
        app.update();
        app.update();
        let again = app
            .world()
            .entity(track)
            .get_ref::<BackgroundColor>()
            .map(|r| r.last_changed());
        assert_eq!(tick, again, "a toggle at rest writes nothing");
    }

    /// A press and every answer draw a new control where the old one stood.
    /// The one under the pointer goes on as warm as that was, on the frame
    /// it appears; before, it stood at rest and warmed up again, so the
    /// button just pressed went dark at every press and at every answer
    /// (owner, 04.12.2026: the Daily page flickers). What picking says a
    /// frame later decides from then on.
    #[test]
    fn a_control_rebuilt_under_the_pointer_stays_warm() {
        use bevy::ecs::system::RunSystemOnce;
        let stop = super::super::focus::Stop::item("challenges", "boards", 1);
        let other = super::super::focus::Stop::item("challenges", "boards", 2);
        let tab = |c: &mut Commands, k: Kit, stop: super::super::focus::Stop| {
            button(
                c,
                k,
                "Fewest turns",
                Weight::Secondary,
                Live::Yes,
                None,
                stop,
            )
        };
        let mut app = moving(false);
        let old = make(&mut app, |c, k| tab(c, k, stop));
        let face = face_of(&app, old);
        app.update();
        let rest = ground(&app, face);
        point(&mut app, old, PickingInteraction::Hovered);
        for _ in 0..60 {
            app.update();
        }
        let lit = ground(&app, face);
        assert_ne!(lit, rest);

        // The rebuild, after this frame's `feel` as the lobby's is: the new
        // control is painted before the frame is drawn.
        app.world_mut().entity_mut(old).despawn();
        let new = make(&mut app, |c, k| tab(c, k, stop));
        let aside = make(&mut app, |c, k| tab(c, k, other));
        let (face, aside) = (face_of(&app, new), face_of(&app, aside));
        app.world_mut()
            .run_system_once(crate::feel::warm_the_new)
            .unwrap();
        assert_eq!(ground(&app, face), lit, "warm on the frame it appears");
        assert_eq!(ground(&app, aside), rest, "its neighbour is not");

        // Picking has not seen the new entity on the next frame either.
        app.update();
        assert_eq!(ground(&app, face), lit, "and on the frame after");
        assert_eq!(ground(&app, aside), rest);

        // The pointer is in fact on it: nothing moves.
        point(&mut app, new, PickingInteraction::Hovered);
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(ground(&app, face), lit);

        // A rebuild that stands the control up elsewhere: picking never
        // finds the pointer on it, and it cools like one the pointer left.
        app.world_mut().entity_mut(new).despawn();
        let moved = make(&mut app, |c, k| tab(c, k, stop));
        let face = face_of(&app, moved);
        app.update();
        assert_eq!(ground(&app, face), lit);
        for _ in 0..80 {
            app.update();
        }
        assert_eq!(
            ground(&app, face),
            rest,
            "it cools where the pointer is not"
        );

        // And a control that stands up long after the pointer left is cold.
        app.world_mut().entity_mut(moved).despawn();
        let late = make(&mut app, |c, k| tab(c, k, stop));
        let face = face_of(&app, late);
        app.world_mut()
            .run_system_once(crate::feel::warm_the_new)
            .unwrap();
        app.update();
        assert_eq!(ground(&app, face), rest);
    }

    /// A toggle drawn again under the pointer keeps its track as warm as
    /// the one it replaces was, and cools if the pointer is not on it.
    #[test]
    fn a_toggle_rebuilt_under_the_pointer_keeps_its_warmth() {
        let stop = super::super::focus::Stop::new("settings", "text-face");
        let warmth = |app: &App, track: Entity| {
            app.world()
                .get::<ToggleMotion>(track)
                .expect("a toggle")
                .warmth
        };
        let mut app = moving(false);
        let off = make(&mut app, |c, k| toggle(c, k, false, stop));
        point(&mut app, off, PickingInteraction::Hovered);
        for _ in 0..60 {
            app.update();
        }
        assert!((warmth(&app, face_of(&app, off)) - 1.0).abs() < 1e-3);
        // The press: the screen rebuilds with the toggle on.
        app.world_mut().entity_mut(off).despawn();
        let on = make(&mut app, |c, k| toggle(c, k, true, stop));
        let track = face_of(&app, on);
        app.update();
        assert!(
            (warmth(&app, track) - 1.0).abs() < 1e-3,
            "as warm as the one it replaces: {}",
            warmth(&app, track)
        );
        assert!(
            knob_left_of(&app, track) < knob_left(1.0) - 1.0,
            "and sliding from where that one stood"
        );
        for _ in 0..80 {
            app.update();
        }
        assert!(
            warmth(&app, track).abs() < 1e-3,
            "picking never found the pointer on it"
        );
    }

    /// Under `reduce_motion` a pressed toggle stands at its end at once.
    #[test]
    fn under_reduce_motion_a_toggle_jumps() {
        let stop = super::super::focus::Stop::new("settings", "text-face");
        let mut app = moving(true);
        let off = make(&mut app, |c, k| toggle(c, k, false, stop));
        app.update();
        app.world_mut().entity_mut(off).despawn();
        let on = make(&mut app, |c, k| toggle(c, k, true, stop));
        let track = face_of(&app, on);
        app.update();
        assert!((knob_left_of(&app, track) - knob_left(1.0)).abs() < 1e-3);
    }

    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    fn spawn_row_for_height_check(
        commands: &mut Commands,
        kit: Kit,
    ) -> (Entity, Entity, Entity, Entity) {
        let root = commands
            .spawn(Node {
                width: px_fixed(1200.0),
                height: px_fixed(400.0),
                align_items: AlignItems::Center,
                column_gap: px_fixed(8.0),
                ..default()
            })
            .id();
        let btn = button(
            commands,
            kit,
            "Filters",
            Weight::Secondary,
            Live::Yes,
            None,
            (),
        );
        let seg = segmented(commands, kit, &["List", "Grid", "Compact"], 0, |_| ());
        let icons = segmented_icons(
            commands,
            kit,
            &[
                ('\u{f03a}', "List"),
                ('\u{f009}', "Grid"),
                ('\u{f0c9}', "Compact"),
            ],
            1,
            |_| (),
        );
        commands.entity(root).add_children(&[btn, seg, icons]);
        (root, btn, seg, icons)
    }

    /// `segmented` and `segmented_icons` match `button` outer height to the
    /// exact pixel across pointer/touch and every text step, while keeping
    /// 44 × 44 touch hit areas on each segment.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    #[test]
    fn segmented_and_segmented_icons_match_button_height_to_the_pixel() {
        use super::super::size::{InputClass, Platform, TextSize, Viewport};

        let (mut app, fonts) = crate::testing::layout_app();
        let views = [
            Viewport::desktop(1440.0, 900.0),
            Viewport {
                width: 1024.0,
                height: 768.0,
                input: InputClass::Touch,
                platform: Platform::Desktop,
            },
        ];
        for view in views {
            for step in [
                TextSize::Xs,
                TextSize::S,
                TextSize::M,
                TextSize::L,
                TextSize::Xl,
            ] {
                let kit = Kit {
                    fonts: &fonts,
                    m: ShellMetrics::of(view, step),
                    language: baylee_client_core::Lang::En,
                };
                let (root, btn, seg, icons) =
                    spawn_row_for_height_check(&mut app.world_mut().commands(), kit);
                app.world_mut().flush();
                app.update();
                app.update();

                let h_of = |e: Entity| {
                    app.world()
                        .get::<ComputedNode>(e)
                        .expect("laid out")
                        .size()
                        .y
                };
                let btn_h = h_of(btn);
                let seg_h = h_of(seg);
                let icons_h = h_of(icons);
                assert!(btn_h > 0.0);
                assert!(
                    (seg_h - btn_h).abs() < f32::EPSILON,
                    "segmented height ({seg_h}) != button height ({btn_h}) at {:?} {step:?}",
                    view.input
                );
                assert!(
                    (icons_h - btn_h).abs() < f32::EPSILON,
                    "segmented_icons height ({icons_h}) != button height ({btn_h}) at {:?} {step:?}",
                    view.input
                );
                if view.input == InputClass::Touch {
                    for group in [seg, icons] {
                        for &hit_entity in app.world().get::<Children>(group).expect("segments") {
                            let size = app
                                .world()
                                .get::<ComputedNode>(hit_entity)
                                .expect("hit laid out")
                                .size();
                            assert!(
                                size.x >= 43.5 && size.y >= 43.5,
                                "touch segment hit box {size:?} below 44px at {step:?}"
                            );
                        }
                    }
                }
                app.world_mut().entity_mut(root).despawn();
                app.update();
            }
        }
    }

    /// In a column parent (`AlignItems::Stretch`), `segmented` segments share
    /// the full stretched track width with no trailing hollow void; in a row
    /// parent, the track still hugs its segments.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    #[test]
    fn segmented_fills_stretched_column_track_and_hugs_in_row() {
        use super::super::size::{TextSize, Viewport};

        let (mut app, fonts) = crate::testing::layout_app();
        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(1440.0, 900.0), TextSize::M),
            language: baylee_client_core::Lang::En,
        };
        let (col_root, col_seg, row_root, row_seg) = {
            let mut commands = app.world_mut().commands();
            let col_root = commands
                .spawn(Node {
                    width: px_fixed(600.0),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .id();
            let col_seg = segmented(
                &mut commands,
                kit,
                &["Off", "Break the loop", "Draw"],
                0,
                |_| (),
            );
            commands.entity(col_root).add_child(col_seg);

            let row_root = commands
                .spawn(Node {
                    width: px_fixed(600.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .id();
            let row_seg = segmented(
                &mut commands,
                kit,
                &["Off", "Break the loop", "Draw"],
                0,
                |_| (),
            );
            commands.entity(row_root).add_child(row_seg);
            (col_root, col_seg, row_root, row_seg)
        };
        app.world_mut().flush();
        app.update();
        app.update();

        let col_w = app
            .world()
            .get::<ComputedNode>(col_seg)
            .expect("col seg")
            .size()
            .x;
        let seg_sum: f32 = app
            .world()
            .get::<Children>(col_seg)
            .expect("col segments")
            .iter()
            .map(|e| {
                app.world()
                    .get::<ComputedNode>(e)
                    .expect("segment")
                    .size()
                    .x
            })
            .sum();
        assert!(
            (col_w - 600.0).abs() < 1.0,
            "column segmented track stretches to column width ({col_w})"
        );
        // 2 px border + 4 px horizontal track padding + 2 * 2 px column gaps = 10 px chrome.
        assert!(
            (col_w - seg_sum) <= 12.0,
            "segments fill stretched track with no trailing void (track {col_w}, segments {seg_sum})"
        );

        let row_w = app
            .world()
            .get::<ComputedNode>(row_seg)
            .expect("row seg")
            .size()
            .x;
        assert!(
            row_w < 500.0 && row_w > 0.0,
            "row segmented track stays snug to its labels ({row_w})"
        );
        app.world_mut().entity_mut(col_root).despawn();
        app.world_mut().entity_mut(row_root).despawn();
    }

    /// Disabled buttons spawn a root-level floating tooltip above sheets and
    /// dialogs (never a squashed column under the button, even under Touch),
    /// trigger on `PickingInteraction`, `HoverMap` over `Disabled` controls, and
    /// keyboard `InputFocus` on `Disabled` controls, write nothing at rest, and
    /// clean up their floating tooltip when despawned.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    #[test]
    #[allow(clippy::too_many_lines)]
    fn disabled_button_uses_unclipped_root_tooltip_on_hover_and_focus_without_squashed_label() {
        use super::super::size::{InputClass, Platform, TextSize, Viewport};
        use bevy::input_focus::{FocusCause, InputFocus};
        use bevy::picking::backend::HitData;
        use bevy::picking::hover::HoverMap;
        use bevy::picking::pointer::PointerId;

        let (mut app, fonts) = crate::testing::layout_app();
        app.init_resource::<InputFocus>();
        install(&mut app);

        for input in [InputClass::Pointer, InputClass::Touch] {
            let kit = Kit {
                fonts: &fonts,
                m: ShellMetrics::of(
                    Viewport {
                        width: 1280.0,
                        height: 800.0,
                        input,
                        platform: Platform::Desktop,
                    },
                    TextSize::M,
                ),
                language: baylee_client_core::Lang::En,
            };
            let (root, btn) = {
                let mut commands = app.world_mut().commands();
                let root = commands
                    .spawn(Node {
                        width: px_fixed(600.0),
                        height: px_fixed(200.0),
                        overflow: Overflow::clip(),
                        ..default()
                    })
                    .id();
                let btn = button(
                    &mut commands,
                    kit,
                    "Create table",
                    Weight::Primary,
                    Live::No("Choose a gateway first"),
                    None,
                    (),
                );
                commands.entity(root).add_child(btn);
                (root, btn)
            };
            app.world_mut().flush();
            // Before `PostUpdate` computes `btn`'s layout size, focusing `btn` must
            // keep the tooltip hidden rather than flashing at (8px, 8px).
            let pre_tip = app.world().get::<Tooltip>(btn).expect("tooltip attached").0;
            app.world_mut()
                .resource_mut::<InputFocus>()
                .set(btn, FocusCause::Navigated);
            bevy::ecs::system::RunSystemOnce::run_system_once(app.world_mut(), show_tooltips)
                .expect("show_tooltips pre-layout");
            assert_eq!(
                app.world().get::<Visibility>(pre_tip),
                Some(&Visibility::Hidden),
                "pre-layout tooltip must stay hidden ({input:?})"
            );
            app.world_mut().resource_mut::<InputFocus>().clear();
            app.update();
            app.update();

            assert!(app.world().get::<Disabled>(btn).is_some());
            assert_eq!(
                app.world().get::<Role>(btn),
                Some(&Role::Hit),
                "disabled button returns its hit wrapper directly ({input:?})"
            );
            assert_eq!(
                app.world().get::<Children>(btn).map(Children::len),
                Some(1),
                "no squashed under-button reason label or child tooltip ({input:?})"
            );

            let tip = app.world().get::<Tooltip>(btn).expect("tooltip attached").0;
            assert!(
                app.world().get::<ChildOf>(tip).is_none(),
                "tooltip must be root-level so parent Overflow::clip() cannot clip it ({input:?})"
            );
            assert_eq!(
                app.world().get::<GlobalZIndex>(tip).map(|z| z.0),
                Some(tokens::z::TOOLTIP)
            );
            assert_eq!(
                app.world().get::<Visibility>(tip),
                Some(&Visibility::Hidden)
            );
            assert_eq!(
                app.world().get::<Node>(tip).map(|n| n.display),
                Some(Display::None)
            );

            // Resting frame writes nothing on the tooltip.
            let rest_vis_tick = app
                .world()
                .entity(tip)
                .get_ref::<Visibility>()
                .map(|r| r.last_changed());
            app.update();
            assert_eq!(
                app.world()
                    .entity(tip)
                    .get_ref::<Visibility>()
                    .map(|r| r.last_changed()),
                rest_vis_tick,
                "hidden tooltip writes nothing at rest"
            );

            // 1. HoverMap hit on the inner face of a `Disabled` button reveals the tooltip.
            let face = face_of(&app, btn);
            {
                let mut map = app.world_mut().resource_mut::<HoverMap>();
                map.0
                    .entry(PointerId::Mouse)
                    .or_default()
                    .insert(face, HitData::new(Entity::PLACEHOLDER, 0.0, None, None));
            }
            bevy::ecs::system::RunSystemOnce::run_system_once(app.world_mut(), show_tooltips)
                .expect("show_tooltips runs");
            assert_eq!(
                app.world().get::<Visibility>(tip),
                Some(&Visibility::Visible),
                "HoverMap over Disabled control reveals floating tooltip ({input:?})"
            );
            assert_eq!(
                app.world().get::<Node>(tip).map(|n| n.display),
                Some(Display::Flex)
            );

            // Clearing HoverMap (which PreUpdate also does when no pointer hits) hides it again.
            app.world_mut().resource_mut::<HoverMap>().0.clear();
            app.update();
            assert_eq!(
                app.world().get::<Visibility>(tip),
                Some(&Visibility::Hidden)
            );

            // 2. Keyboard InputFocus on a `Disabled` button also reveals the tooltip.
            app.world_mut()
                .resource_mut::<InputFocus>()
                .set(btn, FocusCause::Navigated);
            app.update();
            assert_eq!(
                app.world().get::<Visibility>(tip),
                Some(&Visibility::Visible),
                "keyboard focus on Disabled control reveals floating tooltip ({input:?})"
            );

            app.world_mut().resource_mut::<InputFocus>().clear();
            app.update();
            assert_eq!(
                app.world().get::<Visibility>(tip),
                Some(&Visibility::Hidden)
            );

            // 3. Despawning the dialog/button cleans up the root-level tooltip entity.
            app.world_mut().entity_mut(root).despawn();
            app.world_mut().flush();
            assert!(
                app.world().get_entity(tip).is_err(),
                "on_discard hook despawns the root-level tooltip with its owner"
            );
        }
    }

    /// Every `sheet_box` dialog distributes 2 and 3 footer buttons symmetrically
    /// across 100% of the footer width, shows its `OnlyWhenNeeded` scrollbar only
    /// when body content overflows, and scrolls its body on `PointerScroll`.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    #[test]
    #[allow(clippy::too_many_lines)]
    fn sheet_box_distributes_footer_buttons_symmetrically_and_scrolls_with_on_demand_bar() {
        use super::super::size::{TextSize, Viewport};
        use super::super::surfaces::{self, SheetScroller, SheetWidth};
        use bevy::camera::{ManualTextureViewHandle, NormalizedRenderTarget};
        use bevy::input::mouse::MouseScrollUnit;
        use bevy::picking::{
            backend::HitData,
            events::{Pointer, PointerScroll},
            pointer::{Location, PointerId},
        };
        use bevy::ui_widgets::Scrollbar;

        let (mut app, fonts) = crate::testing::layout_app();
        install(&mut app);

        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(1280.0, 800.0), TextSize::M),
            language: baylee_client_core::Lang::En,
        };

        // 1. Short dialog with 2 buttons: symmetric 50%/50% split and hidden scrollbar.
        let (short_root, cancel2, create2) = {
            let mut commands = app.world_mut().commands();
            let root = commands
                .spawn(Node {
                    width: px_fixed(800.0),
                    height: px_fixed(600.0),
                    ..default()
                })
                .id();
            let line = surfaces::prose(&mut commands, kit, "Short body", false);
            let cancel = button(
                &mut commands,
                kit,
                "Cancel",
                Weight::Ghost,
                Live::Yes,
                None,
                (),
            );
            let create = button(
                &mut commands,
                kit,
                "Create table",
                Weight::Primary,
                Live::Yes,
                None,
                (),
            );
            let sheet = surfaces::sheet_box(
                &mut commands,
                kit,
                SheetWidth::Small,
                "Create table",
                &[line],
                &[cancel, create],
            );
            commands.entity(root).add_child(sheet);
            (root, cancel, create)
        };
        app.world_mut().flush();
        app.update();
        app.update();

        let w_of = |app: &App, e: Entity| {
            app.world()
                .get::<ComputedNode>(e)
                .expect("computed")
                .size()
                .x
        };
        let cancel2_w = w_of(&app, cancel2);
        let create2_w = w_of(&app, create2);
        assert!(
            cancel2_w > 150.0,
            "footer button stretches across half the dialog ({cancel2_w})"
        );
        assert!(
            (cancel2_w - create2_w).abs() <= 1.0,
            "two dialog footer buttons split symmetrically ({cancel2_w} vs {create2_w})"
        );
        assert!(
            (w_of(&app, face_of(&app, cancel2)) - cancel2_w).abs() <= 1.0,
            "inner button face stretches across its hit wrapper"
        );
        {
            // A sheet's bar lies over its body's padding and takes no room
            // (`scrollbars::band_overlaid`): hidden means not seen, never
            // out of the layout, or a rebuild would stand the body a gutter
            // wider for a frame.
            let world = app.world_mut();
            let mut bars = world
                .query_filtered::<(&Node, &Visibility), With<crate::scrollbars::OnlyWhenNeeded>>();
            for (bar_node, shown) in bars.iter(world) {
                assert_eq!(
                    *shown,
                    Visibility::Hidden,
                    "short dialog hides its OnlyWhenNeeded scrollbar"
                );
                assert_eq!(
                    bar_node.position_type,
                    PositionType::Absolute,
                    "a sheet's scrollbar takes no room beside its body"
                );
            }
        }
        app.world_mut().entity_mut(short_root).despawn();
        app.update();

        // 2. Overflowing dialog with 3 buttons: symmetric 33.3% split, visible scrollbar,
        // and wheel scrolling over a body child row.
        let (tall_root, b1, b2, b3, first_row) = {
            let mut commands = app.world_mut().commands();
            let root = commands
                .spawn(Node {
                    width: px_fixed(800.0),
                    height: px_fixed(260.0),
                    ..default()
                })
                .id();
            let mut rows = Vec::new();
            for i in 0..16 {
                rows.push(surfaces::list_row(
                    &mut commands,
                    kit,
                    &format!("Shortcut {i}"),
                    "Cmd+K",
                    &[],
                    (),
                ));
            }
            let first_row = rows[0];
            let b1 = button(
                &mut commands,
                kit,
                "Reset",
                Weight::Ghost,
                Live::Yes,
                None,
                (),
            );
            let b2 = button(
                &mut commands,
                kit,
                "Cancel",
                Weight::Secondary,
                Live::Yes,
                None,
                (),
            );
            let b3 = button(
                &mut commands,
                kit,
                "Apply",
                Weight::Primary,
                Live::Yes,
                None,
                (),
            );
            let sheet = surfaces::sheet_box(
                &mut commands,
                kit,
                SheetWidth::Medium,
                "Keyboard shortcuts",
                &rows,
                &[b1, b2, b3],
            );
            commands.entity(root).add_child(sheet);
            (root, b1, b2, b3, first_row)
        };
        app.world_mut().flush();
        app.update();
        app.update();

        let (w1, w2, w3) = (w_of(&app, b1), w_of(&app, b2), w_of(&app, b3));
        assert!(w1 > 120.0);
        assert!(
            (w1 - w2).abs() <= 1.0 && (w2 - w3).abs() <= 1.0,
            "three dialog footer buttons split evenly ({w1}, {w2}, {w3})"
        );

        let scroller = {
            let world = app.world_mut();
            let mut q = world.query_filtered::<Entity, With<SheetScroller>>();
            q.single(world).expect("sheet scroller")
        };
        {
            let world = app.world_mut();
            let mut bars = world.query_filtered::<(&Scrollbar, &Visibility), With<crate::scrollbars::OnlyWhenNeeded>>();
            let (_, shown) = bars
                .iter(world)
                .find(|(bar, _)| bar.target == scroller)
                .expect("sheet scrollbar");
            assert_eq!(
                *shown,
                Visibility::Inherited,
                "overflowing dialog shows its OnlyWhenNeeded scrollbar"
            );
        }
        // The body is as wide with its bar up as the short dialog's was
        // without one: the whole sheet less nothing for a gutter.
        {
            let world = app.world_mut();
            let mut scrollers =
                world.query_filtered::<(&ComputedNode, &ChildOf), With<SheetScroller>>();
            let (body, band) = scrollers.single(world).expect("sheet scroller");
            let band_w = world
                .get::<ComputedNode>(band.parent())
                .expect("the body's band")
                .size()
                .x;
            assert!(
                (body.size().x - band_w).abs() <= 0.5,
                "a body that runs over keeps its whole width ({} of {band_w})",
                body.size().x
            );
        }

        // Send a wheel scroll event over a row inside `sheet_box` (like `?` overlay).
        app.world_mut().write_message(PointerScroll {
            entity: first_row,
            pointer: Pointer::new(
                PointerId::Mouse,
                Location {
                    target: NormalizedRenderTarget::TextureView(ManualTextureViewHandle(1)),
                    position: Vec2::new(200.0, 100.0),
                },
            ),
            unit: MouseScrollUnit::Line,
            x: 0.0,
            y: -2.0,
            hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
            phase: bevy::input::touch::TouchPhase::Moved,
        });
        app.update();
        let scrolled_y = app
            .world()
            .get::<ScrollPosition>(scroller)
            .expect("scroll pos")
            .y;
        assert!(
            scrolled_y > 10.0,
            "wheel over sheet_box body row scrolls SheetScroller (got {scrolled_y})"
        );

        app.world_mut().entity_mut(tall_root).despawn();
        app.update();
    }

    #[test]
    #[allow(clippy::too_many_lines)] // End-to-end scrim suppression check across background and modal tooltips.
    fn modal_scrim_blocks_background_tooltips_and_allows_modal_tooltips() {
        use bevy::input_focus::{FocusCause, InputFocus, InputFocusVisible};
        let (mut app, fonts) = crate::testing::layout_app();
        app.init_resource::<InputFocus>()
            .insert_resource(InputFocusVisible(true));
        let kit = Kit {
            fonts: &fonts,
            m: crate::ShellMetrics::of(
                crate::Viewport::desktop(1280.0, 800.0),
                crate::TextSize::default(),
            ),
            language: baylee_client_core::Lang::En,
        };

        let bg_tip = app
            .world_mut()
            .spawn((
                FloatingTooltip,
                Visibility::Hidden,
                Node {
                    display: Display::None,
                    ..default()
                },
            ))
            .id();
        let bg_owner = app
            .world_mut()
            .spawn((
                Tooltip(bg_tip),
                FocusTooltip,
                Visibility::Visible,
                Node {
                    width: px_fixed(64.0),
                    height: px_fixed(64.0),
                    ..default()
                },
            ))
            .id();

        let modal_tip = app
            .world_mut()
            .spawn((
                FloatingTooltip,
                Visibility::Hidden,
                Node {
                    display: Display::None,
                    ..default()
                },
            ))
            .id();
        let modal_owner = app
            .world_mut()
            .spawn((
                Tooltip(modal_tip),
                FocusTooltip,
                Visibility::Visible,
                Node {
                    width: px_fixed(64.0),
                    height: px_fixed(64.0),
                    ..default()
                },
            ))
            .id();
        let surface = app
            .world_mut()
            .spawn((
                Node {
                    width: px_fixed(320.0),
                    height: px_fixed(240.0),
                    ..default()
                },
                Visibility::Visible,
            ))
            .add_child(modal_owner)
            .id();
        let scrim = super::super::surfaces::sheet(&mut app.world_mut().commands(), surface);
        app.update();

        assert!(
            app.world().get::<Pickable>(scrim).is_some(),
            "surfaces::sheet scrim must carry Pickable so ui_picking blocks background hover"
        );
        let _ = kit;

        app.world_mut()
            .resource_mut::<InputFocus>()
            .set(bg_owner, FocusCause::Navigated);
        bevy::ecs::system::RunSystemOnce::run_system_once(app.world_mut(), show_tooltips)
            .expect("show_tooltips with background focus under modal");
        assert_eq!(
            app.world().get::<Visibility>(bg_tip),
            Some(&Visibility::Hidden),
            "background FocusTooltip below ModalScrim must not bleed over modal sheet"
        );

        app.world_mut()
            .resource_mut::<InputFocus>()
            .set(modal_owner, FocusCause::Navigated);
        bevy::ecs::system::RunSystemOnce::run_system_once(app.world_mut(), show_tooltips)
            .expect("show_tooltips with modal focus");
        assert_eq!(
            app.world().get::<Node>(modal_tip).map(|n| n.display),
            Some(Display::Flex),
            "tooltip owned inside the modal sheet remains active"
        );
    }

    #[test]
    fn modal_sheets_and_scrims_share_header_clearing_insets_on_desktop_and_fill_phone() {
        use super::super::size::{InputClass, Platform, TextSize, Viewport};
        let (mut app, fonts) = crate::testing::layout_app();
        let desktop = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(1280.0, 720.0), TextSize::M),
            language: baylee_client_core::Lang::En,
        };
        let phone = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(
                Viewport {
                    width: 844.0,
                    height: 390.0,
                    platform: Platform::Desktop,
                    input: InputClass::Touch,
                },
                TextSize::M,
            ),
            language: baylee_client_core::Lang::En,
        };
        let (desktop_sheet_scrim, desktop_dialog_scrim, phone_sheet_scrim) = {
            let mut commands = app.world_mut().commands();
            let sheet_box = super::super::surfaces::sheet_box(
                &mut commands,
                desktop,
                super::super::surfaces::SheetWidth::Medium,
                "Modal",
                &[],
                &[],
            );
            let desktop_sheet_scrim = super::super::surfaces::sheet(&mut commands, sheet_box);
            let dialog = super::super::surfaces::dialog(
                &mut commands,
                desktop,
                desktop.m.px(600.0),
                tokens::BORDER,
                (),
            );
            let desktop_dialog_scrim =
                super::super::surfaces::scrim(&mut commands, desktop, tokens::z::SHEET, (), dialog);
            let phone_box = super::super::surfaces::sheet_box(
                &mut commands,
                phone,
                super::super::surfaces::SheetWidth::Medium,
                "Phone",
                &[],
                &[],
            );
            let phone_sheet_scrim = super::super::surfaces::sheet(&mut commands, phone_box);
            (desktop_sheet_scrim, desktop_dialog_scrim, phone_sheet_scrim)
        };
        app.update();

        let expected = super::super::surfaces::modal_insets(desktop);
        assert_eq!(
            app.world()
                .get::<Node>(desktop_sheet_scrim)
                .unwrap()
                .padding,
            expected,
            "surfaces::sheet adopts the shared desktop modal insets"
        );
        assert_eq!(
            app.world()
                .get::<Node>(desktop_dialog_scrim)
                .unwrap()
                .padding,
            expected,
            "surfaces::scrim uses the same shared desktop modal insets"
        );
        assert_eq!(
            expected.top,
            px_fixed(desktop.m.header + desktop.m.gap),
            "desktop top inset clears the shell header"
        );
        assert_eq!(
            app.world().get::<Node>(phone_sheet_scrim).unwrap().padding,
            UiRect::ZERO,
            "phone sheets keep zero outer margin and fill the viewport"
        );
    }

    #[test]
    fn fitting_sheet_box_hides_scrollbar_for_grid_body() {
        use super::super::size::{TextSize, Viewport};
        use super::super::surfaces::{self, SheetScroller, SheetWidth};
        use bevy::ui_widgets::Scrollbar;

        let (mut app, fonts) = crate::testing::layout_app();
        app.add_systems(Update, crate::scrollbars::show_when_needed);
        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(1728.0, 1052.0), TextSize::M),
            language: baylee_client_core::Lang::En,
        };
        {
            let mut commands = app.world_mut().commands();
            let root = commands
                .spawn(Node {
                    width: px_fixed(1728.0),
                    height: px_fixed(1052.0),
                    ..default()
                })
                .id();
            let grid = commands
                .spawn((
                    Node {
                        display: Display::Grid,
                        width: Val::Percent(100.0),
                        flex_shrink: 0.0,
                        grid_template_columns: vec![RepeatedGridTrack::flex(2, 1.0)],
                        column_gap: kit.m.px(8.0),
                        row_gap: kit.m.px(5.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            for i in 0..24 {
                let row = commands
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        min_height: kit.m.px(28.0),
                        padding: UiRect::axes(kit.m.px(10.0), kit.m.px(3.0)),
                        ..default()
                    })
                    .with_child((
                        Text::new(format!("Card {i}")),
                        crate::fonts::tf(kit.fonts, kit.m.small),
                    ))
                    .id();
                commands.entity(grid).add_child(row);
            }
            let close = button_compact(
                &mut commands,
                kit,
                None,
                "Close",
                Weight::Secondary,
                Live::Yes,
                (),
            );
            let surface = surfaces::sheet_box_listed(
                &mut commands,
                kit,
                SheetWidth::Large,
                "Starter deck",
                &[grid],
                &[close],
                (),
            );
            let scrim = surfaces::sheet(&mut commands, surface);
            commands.entity(root).add_child(scrim);
        }
        app.world_mut().flush();
        for _ in 0..5 {
            app.update();
        }
        let world = app.world_mut();
        let (scroller, computed) = world
            .query_filtered::<(Entity, &ComputedNode), With<SheetScroller>>()
            .single(world)
            .expect("sheet scroller");
        assert!(
            computed.content_size.y <= computed.size.y + 0.5,
            "fitting grid sheet must not overhang ({:.1} > {:.1})",
            computed.content_size.y,
            computed.size.y
        );
        let bar_shown = world
            .query_filtered::<(&Scrollbar, &Visibility), With<crate::scrollbars::OnlyWhenNeeded>>()
            .iter(world)
            .find(|(bar, _)| bar.target == scroller)
            .map(|(_, shown)| *shown)
            .expect("sheet scrollbar");
        assert_eq!(
            bar_shown,
            Visibility::Hidden,
            "fitting sheet_box_listed must keep its OnlyWhenNeeded scrollbar hidden"
        );
    }

    #[test]
    fn modern_buttons_carry_gradient_luminous_border_pulse_and_centered_icon() {
        let mut world = World::new();
        let fonts = fonts();
        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(
                super::super::size::Viewport::desktop(1440.0, 900.0),
                super::super::size::TextSize::M,
            ),
            language: baylee_client_core::Lang::En,
        };
        let mut wrappers = Vec::new();
        {
            let mut commands = world.commands();
            for weight in [Weight::Primary, Weight::Secondary, Weight::Ghost] {
                let w = button_with_icon(
                    &mut commands,
                    kit,
                    crate::glyph::PLUS,
                    "Table",
                    weight,
                    Live::Yes,
                    None,
                    (),
                );
                wrappers.push((weight, w));
            }
        }
        world.flush();
        for (weight, wrapper) in wrappers {
            let face = world.get::<Children>(wrapper).unwrap()[0];
            let node = world.get::<Node>(face).unwrap();
            assert_eq!(node.align_items, AlignItems::Center, "{weight:?}");
            assert!(
                world.get::<BackgroundGradient>(face).is_some(),
                "{weight:?} button has subtle surface gradient"
            );
            assert!(
                world.get::<crate::feel::FeelBorder>(face).is_some(),
                "{weight:?} button has FeelBorder"
            );
            assert!(
                world.get::<crate::feel::ClickPulse>(face).is_some(),
                "{weight:?} button has ClickPulse"
            );
            let feel = world.get::<crate::feel::Feel>(face).unwrap();
            assert!((feel.lift - 0.0).abs() < 1e-6, "{weight:?} keeps lift=0");
            let icon_child = world.get::<Children>(face).unwrap()[0];
            let layout = world.get::<TextLayout>(icon_child).unwrap();
            assert_eq!(layout.linebreak, bevy::text::LineBreak::NoWrap);
        }
    }
}
