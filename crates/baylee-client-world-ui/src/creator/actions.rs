//! Selection previews the stored outfit locally. Only entering confirms a slot.
use baylee_client_core::Phrase;
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{Appearance, Command as Intent, Gender, HERO_LIMIT, valid_name};
use std::hash::{BuildHasher, RandomState};
use uuid::Uuid;

use crate::input::{Action, Dye};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Pick {
    Hero(Uuid),
    New,
    Roster,
    Name,
    Randomize,
    Reset,
    ToggleGender,
    Face(bool),
    Sculpt,
    SculptPage(bool),
    SculptReset,
    SculptBack,
    Beard(bool),
    Build(bool),
}

fn cycle(current: u8, forward: bool, count: u8) -> u8 {
    if forward {
        (current % count + 1) % count
    } else {
        (current % count + count - 1) % count
    }
}

/// Every adventurer needs a name, using the same comparison as the realm.
pub(super) fn name_error(client: &WorldClient) -> Option<Phrase> {
    let name = client.name.trim();
    // Keep the 2–20 character hint steady while typing the first letter.
    if name.chars().count() < 2 {
        return Some(Phrase::WorldHeroRequired);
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
    client.send(Intent::CreateNamed {
        name: client.name.trim().to_owned(),
        appearance: client.appearance,
        starter: client.starter,
    });
}

fn preview(client: &mut WorldClient, id: Uuid) {
    client.close_face_editor();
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
        Action::Zoom => {
            client.preview_zoom = if client.preview_zoom > 3. {
                1.0
            } else if client.preview_zoom > 1.5 {
                4.0
            } else {
                2.0
            }
        }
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
    if let Action::Creator(pick) = action
        && super::sculpt::edit(client, pick)
    {
        return;
    }
    let avatar = &mut client.appearance;
    match action {
        Action::Creator(pick @ (Pick::Randomize | Pick::Reset)) if client.face_editor.is_none() => {
            *avatar = if pick == Pick::Randomize {
                variation(*avatar)
            } else {
                Appearance {
                    people: avatar.people,
                    gender: avatar.gender,
                    ..Appearance::default()
                }
            };
            // Deliberately remount the slider thumbs as well as the portrait.
            client.revision = client.revision.wrapping_add(1);
        }
        Action::Creator(Pick::ToggleGender) => {
            avatar.gender = match avatar.gender {
                Gender::Masculine | Gender::Legacy => Gender::Feminine,
                Gender::Feminine => Gender::Masculine,
            };
        }
        Action::Creator(Pick::Face(next)) => {
            avatar.face = cycle(avatar.face, next, Appearance::FACES);
        }
        Action::Creator(Pick::Beard(next)) if avatar.supports_beard() => {
            avatar.beard = cycle(avatar.beard, next, Appearance::BEARDS);
        }
        Action::Creator(Pick::Build(next)) => avatar.physique = cycle(avatar.physique, next, 3),
        Action::People(people) => avatar.people = people,
        Action::Dye(dye, index) => match dye {
            Dye::Skin => avatar.skin = index,
            Dye::Hair => avatar.hair = index,
            Dye::Eyes => avatar.eyes = index,
            Dye::Cloak => avatar.cloak = index,
        },
        Action::Haircut(next) => avatar.style = cycle(avatar.style, next, Appearance::STYLES),
        Action::Starter(next) => client.starter = cycle(client.starter, next, 3),
        _ => {}
    }
    if !avatar.supports_beard() {
        avatar.beard = 0;
    }
}

/// Local cosmetic suggestions only. Keep ancestry, gender and deck intact
/// and stay near the artist's default landmark proportions.
fn variation(base: Appearance) -> Appearance {
    let seed = RandomState::new();
    let mut draw = 0;
    let mut pick = |count: u8| {
        draw += 1;
        seed.hash_one(draw).to_le_bytes()[0] % count
    };
    Appearance {
        people: base.people,
        gender: base.gender,
        skin: pick(6),
        hair: pick(6),
        eyes: pick(6),
        cloak: pick(6),
        style: pick(Appearance::STYLES),
        face: pick(Appearance::FACES),
        beard: if base.supports_beard() {
            pick(Appearance::BEARDS)
        } else {
            0
        },
        physique: pick(3),
        age: Appearance::MIN_AGE + pick(Appearance::MAX_AGE - Appearance::MIN_AGE + 1),
        height: i8::try_from(pick(21)).unwrap_or_default() - 10,
        fullness: i8::try_from(pick(41)).unwrap_or_default() - 20,
        sculpt: std::array::from_fn(|_| i8::try_from(pick(41)).unwrap_or_default() - 20),
    }
}
