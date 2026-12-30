//! A book always opens by the public address the control already has.
use super::super::{Page, valid_handle};
use super::{Preview, face};
use crate::shellkit::{avatar::PersonLink, header::HeaderTrigger};
use crate::social::rows::ChatName;
use crate::ui_button::{Clicks, TouchHelp};
use baylee_client_core::{interaction::Pick, prefs::Action};
use baylee_core::ids::PlayerId;
use bevy::picking::events::PointerClick;
use bevy::prelude::*;

pub(in crate::lobby::ranked_profile) fn links(
    mut commands: Commands,
    names: Query<(Entity, &ChatName), Changed<ChatName>>,
    people: Query<(Entity, &PersonLink, Option<&HeaderTrigger>), Changed<PersonLink>>,
) {
    for (entity, name) in &names {
        commands
            .entity(entity)
            .insert(Preview::person(name.handle.clone(), name.guest));
    }
    for (entity, link, header) in &people {
        if header != Some(&HeaderTrigger::Account) {
            commands
                .entity(entity)
                .insert(Preview::person(link.handle.clone(), link.guest));
        }
    }
}

fn address(duel: &crate::Duel, seat: PlayerId) -> Option<&str> {
    let s = duel
        .display_statics()?
        .seats
        .iter()
        .find(|s| s.player == seat)?;
    (!s.guest && valid_handle(&s.display_name)).then_some(s.display_name.as_str())
}

fn selected(duel: &crate::Duel) -> Option<&str> {
    let aimed = duel.interaction.as_ref().and_then(|i| match i.aim() {
        Some(Pick::Seat(player)) => Some(player),
        _ => None,
    });
    address(duel, aimed.or(duel.visiting)?)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(in crate::lobby::ranked_profile) fn open(
    mut page: ResMut<Page>,
    mut buttons: Clicks<face::BookLink>,
    mut clicks: MessageReader<PointerClick>,
    parents: Query<&ChildOf>,
    names: Query<&Preview>,
    seats: Query<&crate::hud::HintSeat>,
    shown: Query<&face::BookLink>,
    help: Option<Res<TouchHelp>>,
    duel: Option<Res<crate::Duel>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    pad: Option<Res<crate::pad::PadAsks>>,
    outer: Option<Res<crate::outside::OuterKeys>>,
) {
    use bevy::picking::pointer::PointerButton;
    if page.visible() {
        clicks.clear();
        return;
    }
    for b in buttons.read() {
        page.open(&b.0);
    }
    for click in clicks.read() {
        let right = click.button == PointerButton::Secondary;
        if !(right
            || click.pointer.id.is_touch() && crate::ui_button::held_long(click, help.as_deref()))
        {
            continue;
        }
        for e in std::iter::once(click.entity).chain(parents.iter_ancestors(click.entity)) {
            if let Some(key) = names.get(e).ok().and_then(|p| p.key.as_deref()) {
                page.open(key);
                break;
            }
            if right
                && let Some(key) = seats
                    .get(e)
                    .ok()
                    .and_then(|s| address(duel.as_deref()?, s.0))
            {
                page.open(key);
                break;
            }
        }
    }
    if outer.is_some_and(|o| o.hold_the_table() || o.account) {
        return;
    }
    if let Some((keys, prefs)) = keys.zip(prefs)
        && crate::keys::Fired::of(&keys, prefs.keymap())
            .with_pad(pad.as_deref())
            .has(Action::PlayerBook)
        && let Some(key) = shown
            .single()
            .ok()
            .map(|b| b.0.as_str())
            .or_else(|| selected(duel.as_deref()?))
    {
        page.open(key);
    }
}

pub(in crate::lobby::ranked_profile) fn shortcut(
    hand: crate::pad::InHand,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut labels: Query<(&mut Text, &mut Node), With<face::Shortcut>>,
) {
    if labels.is_empty() {
        return;
    }
    let label = hand.marks().of(prefs.as_deref(), Action::PlayerBook);
    for (mut text, mut node) in &mut labels {
        if let Some(value) = &label
            && text.0 != *value
        {
            value.clone_into(&mut text.0);
        }
        let display = if label.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::{
        padmap::{self, AtTable, Door},
        prefs::Keymap,
        test_support::statics,
    };
    #[test]
    fn both_cursors_read_the_same_address() {
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::F4);
        assert!(crate::keys::Fired::of(&keys, &Keymap::standard()).has(Action::PlayerBook));
        assert_eq!(
            padmap::at_table(Door::View, true, AtTable::default()),
            Some(Action::PlayerBook)
        );
        let mut s = statics(0);
        s.seats[0].display_name = "Juniper#abc2".into();
        s.seats[0].guest = false;
        let mut duel = crate::Duel {
            statics: Some(s),
            visiting: Some(PlayerId::new(0)),
            ..default()
        };
        assert_eq!(selected(&duel), Some("Juniper#abc2"));
        duel.statics.as_mut().unwrap().seats[0].guest = true;
        assert_eq!(selected(&duel), None);
    }
}
