//! Social surfaces supply the shared player card with an address and the
//! actions that are available for this person right now.
use super::{SocialHost, call::entry, drawer::DrawerPress, friend_table::Visit};
use crate::{
    hud::{UiFonts, glyph, hint::seat::face, icon_tf},
    lobby::ranked_profile::table::Preview,
    shellkit::tokens,
};
use baylee_client_core::{
    i18n::Lang,
    social::{ChatPhrase, card::Relation},
};
use baylee_protocol::social::Shown;
use bevy::prelude::*;

mod account;

pub(crate) fn link(commands: &mut Commands, entity: Entity, handle: &str, guest: bool) {
    let mut card = Preview::person(handle.to_owned(), guest);
    card.social = true;
    attach(commands, entity, card);
}

/// One opening route, including controls that already know the deck or standing.
pub(crate) fn attach(commands: &mut Commands, entity: Entity, card: Preview) {
    commands.entity(entity).insert((card, Pickable::default()));
}

pub(crate) fn presence_ink(shown: Shown) -> Color {
    match shown {
        Shown::Online => Color::srgb(0.420, 0.816, 0.541),
        Shown::Away => crate::hud::palette::CANDLE,
        Shown::Dnd => crate::hud::palette::DANGER,
        Shown::Offline => tokens::MUTED,
    }
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Action(
    pub(crate) char,
    pub(crate) ChatPhrase,
    pub(crate) DrawerPress,
);

pub(crate) fn fill(
    card: &mut Preview,
    prefs: Option<&crate::prefs::Prefs>,
    host: Option<&SocialHost>,
    lobby: Option<&crate::lobby::LobbyState>,
    calls: Option<&super::call::state::Calls>,
    at_table: bool,
    lang: Lang,
) {
    let Some(machine) = host.and_then(SocialHost::machine) else {
        return;
    };
    let Some(key) = card.key.as_deref() else {
        return;
    };
    let who = machine.person_card(key, false);
    card.presence = who
        .presence
        .as_ref()
        .map(|p| super::drawer::place_words(p.status, p.place.as_ref(), lang));
    if who.relation == Relation::Me
        && let Some(prefs) = prefs
    {
        card.local_record = Some(account::record(prefs, lang));
    }
    let Some(tag) = who.tag else { return };
    if matches!(who.relation, Relation::Me | Relation::Blocked) || machine.me().guest {
        return;
    }
    card.actions.push(Action(
        glyph::CHAT,
        ChatPhrase::WhisperButton,
        DrawerPress::Whisper(tag.clone()),
    ));
    if let Some(offer) = entry::offered(calls, machine, &tag) {
        for film in [false, true] {
            let (mark, words) = offer.button(film);
            let tag = tag.clone();
            card.actions
                .push(Action(mark, words, DrawerPress::Ring { tag, film }));
        }
    }
    if let Some(visit) = Visit::offered(machine, &tag, lobby, at_table) {
        card.actions.push(Action(
            visit.icon(),
            visit.label(),
            DrawerPress::Visit(visit),
        ));
    }
    if who.presence.is_some_and(|p| p.status != Shown::Offline) && machine.has_a_chair_to_offer() {
        card.actions.push(Action(
            glyph::PLUS,
            ChatPhrase::InviteToTable,
            DrawerPress::InviteToTable(tag),
        ));
    }
    if who.relation == Relation::Stranger {
        card.actions.push(Action(
            glyph::FRIENDS,
            ChatPhrase::AddFriendButton,
            DrawerPress::AddRecent(key.to_owned()),
        ));
    }
}

pub(crate) fn actions(
    commands: &mut Commands,
    root: Entity,
    fonts: &UiFonts,
    card: &Preview,
    lang: Lang,
    scale: f32,
) {
    let side = if scale > 1. { 40. } else { 32. };
    let mut x = card.width() - face::LEFT - side;
    let y = card.foot() - side * 0.5;
    let button = |at| Node {
        border: UiRect::all(px(1.)),
        border_radius: BorderRadius::all(px(7. * scale)),
        justify_content: JustifyContent::Center,
        ..face::area(at, y, side, side, scale)
    };
    if let Some(key) = &card.key {
        let b = face::book(commands, root, fonts, key.clone(), lang, scale, false);
        commands.entity(b).insert((
            button(x),
            super::hint_bundle(baylee_client_core::i18n::Phrase::BookProfileOf.fill(lang, &[key])),
        ));
    }
    for Action(mark, label, action) in &card.actions {
        let hint = match action {
            DrawerPress::Visit(visit) => visit.words(lang),
            _ => label.text(lang).to_owned(),
        };
        x -= side + 6.;
        let id = commands
            .spawn((
                action.clone(),
                crate::ui_button::UiButton,
                crate::shellkit::pointer::Clickable,
                button(x),
                BackgroundColor(tokens::GOLD.with_alpha(0.10)),
                BorderColor::all(tokens::GOLD.with_alpha(0.42)),
                super::hint_bundle(&hint),
                ChildOf(root),
            ))
            .id();
        let off = *label == ChatPhrase::CallDuring;
        if off {
            commands.entity(id).insert(bevy::ui::InteractionDisabled);
        }
        commands.spawn((
            Text::new(mark.to_string()),
            icon_tf(fonts, 12. * scale),
            TextColor(if off { tokens::DISABLED } else { tokens::GOLD }),
            Pickable::IGNORE,
            ChildOf(id),
        ));
    }
}
#[cfg(test)]
mod tests;
