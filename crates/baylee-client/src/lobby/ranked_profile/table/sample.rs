//! The dev-control catalogue over the offline table. No account is consulted.
use super::{Preview, Rating, Record, show};
use crate::hud::{UiFonts, hint::seat};
use baylee_account::ranked::{League, PreviewSource, Rank};
use baylee_client_core::i18n::Lang;
use bevy::prelude::*;

#[derive(Component)]
struct Sample;

#[derive(serde::Deserialize)]
struct Request {
    player_card: String,
    #[serde(default)]
    edge: u8,
}

fn commander(view: &mut baylee_view::PlayerView) {
    let targets = ["Ardenn", "Rograkh", "Tana"];
    for (i, name) in (0_u8..).zip(targets) {
        let object = baylee_core::ids::ObjectId::new(700 + u32::from(i), 0);
        let owner = usize::from(i == 2);
        view.seats[owner]
            .commanders
            .push(baylee_view::CommanderView {
                object,
                card: None,
                name: name.into(),
                casts: 1,
            });
        view.seats[0]
            .commander_damage
            .push(baylee_view::CommanderDamage {
                source: object,
                amount: 7 + u16::from(i),
            });
    }
    view.seats[0].poison = 3;
    view.seats[0].energy = 5;
    view.seats[0].mana_pool.green = 3;
}

pub(crate) fn seed(body: &str, commands: &mut Commands) {
    let Ok(request) = serde_json::from_str::<Request>(body) else {
        return;
    };
    commands.queue(move |world: &mut World| {
        for old in world
            .query_filtered::<Entity, With<Sample>>()
            .iter(world)
            .collect::<Vec<_>>()
        {
            world.despawn(old);
        }
        if request.player_card == "close" {
            return;
        }
        let ui = world.get_resource::<UiScale>().map_or(1., |s| s.0);
        let Ok(window) = world.query::<&Window>().single(world) else {
            return;
        };
        let canvas = window.size() / ui;
        let phone = window.height() < 500.;
        let mut duel = crate::Duel {
            view: world
                .get_resource::<crate::Duel>()
                .and_then(|d| d.view.clone()),
            ..default()
        };
        let Some(view) = &mut duel.view else { return };
        let case = request.player_card.as_str();
        let card = sample(case);
        if case == "commander" {
            commander(view);
        }
        let lang = match case {
            "ru" => Lang::Ru,
            "ja" => Lang::Ja,
            _ => Lang::De,
        };
        let mut settings = world.resource_mut::<crate::settings::ClientSettings>();
        if settings.lang != lang.code() {
            lang.code().clone_into(&mut settings.lang);
        }
        let size = Vec2::new(460., 264.);
        let (scale, fit, pos) = if phone {
            let size = Vec2::new(920., 652.);
            let Some((point, fit)) = seat::sheet(size, Rect::from_corners(Vec2::ZERO, canvas))
            else {
                return;
            };
            (2., fit, point - size * 0.5)
        } else {
            let safe = Rect::from_corners(Vec2::ZERO, canvas - Vec2::Y * crate::hud::HAND_ZONE_H);
            let middle = safe.center();
            let at = match request.edge {
                1 => Vec2::new(72., 50.),
                2 => Vec2::new(canvas.x - 72., 50.),
                3 => Vec2::new(middle.x, 311.),
                4 => Vec2::new(middle.x, safe.max.y + 46.),
                _ => Vec2::new(middle.x, (canvas.y - size.y) * 0.37 - 46.),
            };
            let anchor = if request.edge == 3 {
                Rect::new(at.x - 72., 294., at.x + 72., safe.max.y)
            } else {
                Rect::from_center_size(at, Vec2::new(144., 60.))
            };
            let Some((point, k)) = seat::beside(anchor, size, safe, None) else {
                return;
            };
            (k, 1., point - size * k * 0.5)
        };
        let mut queue = bevy::ecs::world::CommandQueue::default();
        let mut cmd = Commands::new(&mut queue, world);
        let fonts = world.resource::<UiFonts>();
        let root = show(&mut cmd, fonts, &card, lang, None, scale, phone);
        seat::example(&mut cmd, root, fonts, &duel, lang, scale, phone);
        cmd.entity(root)
            .insert((Sample, UiTransform::from_scale(Vec2::splat(fit))))
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.left = px(pos.x);
                node.top = px(pos.y);
            });
        queue.apply(world);
    });
}

fn sample(case: &str) -> Preview {
    use League::{
        Bronze, Champion, Diamond, Gold, Grandmaster, Iron, Master, Paper, Platinum, Silver, Wood,
    };
    let leagues = [
        Paper,
        Wood,
        Iron,
        Bronze,
        Silver,
        Gold,
        Platinum,
        Diamond,
        Master,
        Grandmaster,
        Champion,
    ];
    let rating = |i: usize, elo| {
        let league = leagues[i];
        Rating {
            rank: Rank {
                league,
                division: (i > 0 && i < 8).then_some(2),
                champion_place: None,
            },
            elo,
            placements: Some(10),
            record: Some([147, 87]),
        }
    };
    let i = case.parse::<usize>().unwrap_or(6).min(10);
    let known = !matches!(case, "private" | "loading" | "none");
    let name = match case {
        "de" => "WolkenwanderinAmSilbersee#2abc",
        "ru" => "ХранительСеверногоСияния#2abc",
        "ja" => "夜明けの旅人#2abc",
        "ai" => "Mistral#2abc",
        _ => "Juniper#2abc",
    };
    let facts = crate::lobby::profilebook::samples::own();
    let mut card = Preview {
        name: name.into(),
        key: Some(name.into()),
        deck: if matches!(case, "private" | "loading") {
            String::new()
        } else {
            "Nachtwind".into()
        },
        format: if case == "commander" {
            "commander"
        } else {
            "standard"
        }
        .into(),
        identity: if matches!(case, "none" | "commander") {
            "RG".into()
        } else {
            String::new()
        },
        detail: (case == "ai").then(|| "Mistral · Expert".into()),
        ..default()
    };
    if known {
        card.record = Some(Record {
            player: Some(rating(i, 1864)),
            deck: Some(rating((i + 4) % 11, 1732)),
            season: Some([28, 12, 2]),
            source: Some(PreviewSource::Recorded),
            ..default()
        });
        card.against = Some([3, 2]);
        card.streak = Some(4);
        card.friend = case == "3";
        card.medals = facts.person.awards.map_or_else(Vec::new, |a| a.medals);
    }
    if case == "commander" {
        card.commanders = vec!["Ardenn".into(), "Rograkh".into()];
    }
    card
}
