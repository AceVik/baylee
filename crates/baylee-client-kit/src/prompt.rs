//! What to press, drawn for what is in the player's hand
//! (`docs/client/input.md`).
//!
//! One widget for every such hint. It holds both answers, the key's cap and
//! the controller's button, and [`show_prompts`] shows the one that fits
//! [`Hands`]: picking up a controller rebuilds no screen. A finger presses the
//! control itself and is shown neither.

use baylee_client_core::padmap::{Door, PadButton, Way};
use bevy::prelude::*;

use crate::controls::{self, Kit};
use crate::hands::{Hands, PadChoice, Shown};
use crate::metrics::px_fixed;
use crate::size::InputClass;

/// What of a controller answers here.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum OnPad {
    /// A button by what it is for: which one that is depends on the
    /// controller and on the player's choice.
    Door(Door),
    /// The same with the shift button held.
    Shifted(Door),
    /// One direction.
    Way(Way),
    /// The left stick or the cross, whichever way.
    Walk,
    /// The right stick.
    Read,
}

impl From<Door> for OnPad {
    fn from(door: Door) -> Self {
        Self::Door(door)
    }
}

/// A hint that is shown while its input is in hand.
#[derive(Component, Clone, Copy, Debug)]
pub struct Prompt {
    pad: Option<OnPad>,
    /// The key's cap.
    cap: Option<Entity>,
    /// The button's picture, a text of one or two signs.
    sign: Option<Entity>,
}

/// The control that a controller's send button presses while it is the only
/// one of its table: a screen's or a sheet's one answer. The kit puts it on a
/// live button whose key is the answer's ([`on_pad`]), and a screen adds it to
/// one that has no key. A primary button alone is none: a chip that is chosen
/// and a version of a deck wear that weight too.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Lead;

/// Shown only while this control is the lead one ([`LeadStop`]): a button
/// that the send button does not press names none.
#[derive(Component, Clone, Copy, Debug)]
pub struct Leads(pub Entity);

/// Ties `hint` to `control`, which is a lead action if it `answers`.
pub(crate) fn lead(commands: &mut Commands, control: Entity, hint: Option<Entity>, answers: bool) {
    if answers {
        commands.entity(control).insert(Lead);
    }
    if let Some(hint) = hint {
        commands.entity(hint).insert(Leads(control));
    }
}

/// The lead control of what is on show, if there is exactly one.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct LeadStop(pub Option<Entity>);

/// What a controller answers where the keyboard answers with the key `keys`
/// wears on its cap: the two answers of every form and sheet, and the search.
#[must_use]
pub fn on_pad(keys: &str) -> Option<OnPad> {
    match keys {
        "Enter" | "Ctrl+Enter" | "Cmd+Enter" => Some(Door::Send.into()),
        "Esc" => Some(Door::Back.into()),
        "/" => Some(Door::Third.into()),
        _ => None,
    }
}

/// A hint for a key, a controller's button or both. `None` where there is
/// nothing it could ever show.
pub fn prompt(
    commands: &mut Commands,
    kit: Kit,
    keys: Option<&str>,
    pad: Option<OnPad>,
) -> Option<Entity> {
    let cap = keys.and_then(|keys| controls::bare_cap(commands, kit, keys));
    if cap.is_none() && pad.is_none() {
        return None;
    }
    let sign = pad.map(|_| sign(commands, kit));
    let holder = commands
        .spawn((
            Prompt { pad, cap, sign },
            Node {
                margin: UiRect::left(px_fixed(controls::cap_gap(kit))),
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                display: if cap.is_some() {
                    Display::Flex
                } else {
                    Display::None
                },
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for part in cap.into_iter().chain(sign) {
        commands.entity(holder).add_child(part);
    }
    Some(holder)
}

/// A controller's button as a letter, with nothing in it yet.
fn sign(commands: &mut Commands, kit: Kit) -> Entity {
    commands
        .spawn((
            Text::new(""),
            TextFont {
                font: bevy::text::FontSource::Handle(kit.fonts.signs.clone()),
                font_size: FontSize::Px(kit.m.small * 1.8),
                ..default()
            },
            TextColor(kit.look().ink),
            TextLayout::no_wrap(),
            Node {
                display: Display::None,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// A controller's button below a small `control` that is nothing but a picture
/// and has no room for a hint beside it.
pub fn below(commands: &mut Commands, kit: Kit, control: Entity, pad: OnPad) {
    let sign = sign(commands, kit);
    commands.entity(sign).insert((
        Node {
            display: Display::None,
            padding: UiRect::axes(px_fixed(kit.m.small * 0.4), px_fixed(1.0)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(kit.look().plate.on.with_alpha(0.94)),
    ));
    let hint = Prompt {
        pad: Some(pad),
        cap: None,
        sign: Some(sign),
    };
    let place = Node {
        position_type: PositionType::Absolute,
        left: px_fixed(0.0),
        right: px_fixed(0.0),
        bottom: px_fixed(kit.m.small * -1.1),
        justify_content: JustifyContent::Center,
        display: Display::None,
        ..default()
    };
    let hint = commands
        .spawn((hint, place, ZIndex(1), Pickable::IGNORE))
        .add_child(sign)
        .id();
    commands.entity(control).add_child(hint);
}

/// The signs of `pad`, as the controller in hand wears them.
fn signs(
    pad: OnPad,
    family: baylee_client_core::padfamily::PadFamily,
    choice: PadChoice,
) -> String {
    use crate::glyph::pad as glyph;
    let of = |door: Door| glyph::button(door.button(choice.side(family)), family);
    match pad {
        OnPad::Door(door) => of(door).to_string(),
        OnPad::Shifted(door) => [of(Door::Shift), of(door)].iter().collect(),
        OnPad::Way(way) => glyph::way(way).to_string(),
        OnPad::Walk => glyph::STICK.to_string(),
        OnPad::Read => glyph::STICK_RIGHT.to_string(),
    }
}

/// Shows of every hint what fits the hand, and nothing where nothing does.
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub fn show_prompts(
    hands: Res<Hands>,
    density: Res<InputClass>,
    choice: Res<PadChoice>,
    lead: Res<LeadStop>,
    prompts: Query<(Entity, &Prompt, Option<&Leads>)>,
    fresh: Query<(), Or<(Added<Prompt>, Added<Leads>)>>,
    mut nodes: Query<&mut Node>,
    mut texts: Query<&mut Text>,
) {
    if !hands.is_changed()
        && !density.is_changed()
        && !choice.is_changed()
        && !lead.is_changed()
        && fresh.is_empty()
    {
        return;
    }
    let shown = hands.shown(*density);
    let mut show = |entity: Entity, on: bool| {
        if let Ok(mut node) = nodes.get_mut(entity) {
            let display = if on { Display::Flex } else { Display::None };
            if node.display != display {
                node.display = display;
            }
        }
    };
    for (holder, prompt, leads) in &prompts {
        let led = leads.is_none_or(|Leads(control)| lead.0 == Some(*control));
        let button = match (shown, prompt.pad) {
            (Shown::Button(family), Some(pad)) if led => Some(signs(pad, family, *choice)),
            _ => None,
        };
        let key = shown == Shown::Key && prompt.cap.is_some();
        show(holder, key || button.is_some());
        if let Some(cap) = prompt.cap {
            show(cap, key);
        }
        if let Some(sign) = prompt.sign {
            show(sign, button.is_some());
            if let Some(button) = button
                && let Ok(mut text) = texts.get_mut(sign)
                && text.0 != button
            {
                text.0 = button;
            }
        }
    }
}

/// The picture of a button by its place, for a page that explains them.
#[must_use]
pub fn sign_of(button: PadButton, hands: Hands) -> Option<char> {
    hands
        .pad()
        .map(|family| crate::glyph::pad::button(button, family))
}

#[cfg(test)]
mod tests;
