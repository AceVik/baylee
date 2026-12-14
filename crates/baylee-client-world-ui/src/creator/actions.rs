//! Selection previews the stored outfit locally. Only entering confirms a slot.
use baylee_client_core::Phrase;
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{Appearance, Command as Intent, Gender, HERO_LIMIT, valid_name};
use uuid::Uuid;

use crate::input::{Action, Dye};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Pick {
    Hero(Uuid),
    New,
    Roster,
    Name,
    Gender(bool),
    Face(bool),
    Build(bool),
}

fn cycle(current: u8, forward: bool, count: u8) -> u8 {
    if forward {
        (current % count + 1) % count
    } else {
        (current % count + count - 1) % count
    }
}

fn gender(current: Gender, next: bool) -> Gender {
    match (current, next) {
        (Gender::Neutral, true) | (Gender::Feminine, false) => Gender::Masculine,
        (Gender::Masculine, true) | (Gender::Neutral, false) => Gender::Feminine,
        (Gender::Feminine, true) | (Gender::Masculine, false) => Gender::Neutral,
    }
}

/// A first adventurer may take the account name. Additional slots always
/// require a unique name, using the same comparison as the realm.
pub(super) fn name_error(client: &WorldClient) -> Option<Phrase> {
    let name = client.name.trim();
    if name.is_empty() {
        return (!client.roster.is_empty()).then_some(Phrase::WorldHeroRequired);
    }
    if !valid_name(name) {
        return Some(Phrase::WorldHeroInvalid);
    }
    let folded = name.to_lowercase();
    client
        .roster
        .iter()
        .any(|hero| hero.name.to_lowercase() == folded)
        .then_some(Phrase::WorldHeroTaken)
}

fn enter(client: &mut WorldClient) {
    if let Some(id) = client.selected {
        if client.roster.iter().any(|hero| hero.id == id) {
            client.send(Intent::Select(id));
        }
        return;
    }
    if client.roster.len() >= HERO_LIMIT || name_error(client).is_some() {
        return;
    }
    let appearance = client.appearance;
    let starter = client.starter;
    let name = client.name.trim();
    let command = if name.is_empty() {
        Intent::Create {
            appearance,
            starter,
        }
    } else {
        Intent::CreateNamed {
            name: name.to_owned(),
            appearance,
            starter,
        }
    };
    client.send(command);
}

fn preview(client: &mut WorldClient, id: Uuid) {
    if let Some(hero) = client.roster.iter().find(|hero| hero.id == id) {
        client.selected = Some(hero.id);
        client.appearance = hero.appearance;
        client.starter = hero.starter;
        client.name.clear();
        // Two adventurers may have exactly the same appearance and deck.
        client.revision = client.revision.wrapping_add(1);
    }
}

pub(crate) fn edit(client: &mut WorldClient, action: Action) {
    match action {
        Action::Rotate => {
            client.preview_yaw =
                (client.preview_yaw + std::f32::consts::FRAC_PI_4) % std::f32::consts::TAU;
        }
        Action::Zoom => client.preview_zoom = if client.preview_zoom > 1.5 { 1.0 } else { 2.0 },
        Action::Enter => enter(client),
        Action::Creator(Pick::Hero(id)) if client.selected.is_some() => preview(client, id),
        Action::Creator(Pick::Roster) => {
            if let Some(id) = client.roster.first().map(|hero| hero.id) {
                preview(client, id);
            }
        }
        Action::Creator(Pick::New)
            if client.selected.is_some() && client.roster.len() < HERO_LIMIT =>
        {
            client.selected = None;
            client.name.clear();
            client.appearance = Appearance::default();
            client.starter = 0;
            client.revision = client.revision.wrapping_add(1);
        }
        _ if client.selected.is_none() => customize(client, action),
        _ => {}
    }
}

fn customize(client: &mut WorldClient, action: Action) {
    let avatar = &mut client.appearance;
    match action {
        Action::Creator(Pick::Gender(next)) => avatar.gender = gender(avatar.gender, next),
        Action::Creator(Pick::Face(next)) => avatar.face = cycle(avatar.face, next, 4),
        Action::Creator(Pick::Build(next)) => avatar.physique = cycle(avatar.physique, next, 3),
        Action::People(people) => avatar.people = people,
        Action::Dye(dye, index) => match dye {
            Dye::Skin => avatar.skin = index,
            Dye::Hair => avatar.hair = index,
            Dye::Eyes => avatar.eyes = index,
            Dye::Cloak => avatar.cloak = index,
        },
        Action::Haircut(next) => avatar.style = cycle(avatar.style, next, 4),
        Action::Starter(next) => client.starter = cycle(client.starter, next, 3),
        _ => {}
    }
}
