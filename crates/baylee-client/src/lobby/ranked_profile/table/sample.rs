//! The dev-control catalogue over the offline table. No account is consulted.
use super::{Preview, Rating, Record, show};
use crate::hud::{UiFonts, hint::seat};
use baylee_account::ranked::{League, PreviewSource, Rank};
use baylee_client_core::i18n::Lang;
use bevy::prelude::*;
use seat::face;

#[derive(Component)]
pub(in crate::lobby::ranked_profile) struct Sample;

#[derive(serde::Deserialize)]
struct Request {
    player_card: String,
    #[serde(default)]
    edge: u8,
}

fn commander(view: &mut baylee_view::PlayerView) {
    let targets = ["Tymna", "Teysa", "Gargos"];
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
        let case = request.player_card.as_str();
        let (chat, contacts) = surfaces(world, case);
        if matches!(case, "close" | "live-contacts") {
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
        let mut card = sample(case);
        if case == "commander"
            && let Some(view) = &mut duel.view
        {
            commander(view);
        }
        let social = chat || contacts || matches!(case, "room" | "leaderboard" | "notice");
        if social {
            visitor(&mut card, case);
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
        let size = Vec2::new(card.width(), card.foot() + 44.);
        if let Some(mut duel) = world.get_resource_mut::<crate::Duel>() {
            duel.chat_panel = chat;
        }
        let Some((scale, fit, pos)) =
            placement(case, request.edge, canvas, size, phone, social, contacts)
        else {
            return;
        };
        let mut queue = bevy::ecs::world::CommandQueue::default();
        let mut cmd = Commands::new(&mut queue, world);
        let fonts = world.resource::<UiFonts>();
        let root = show(&mut cmd, fonts, &card, lang, None, scale, phone);
        if !social {
            seat::example(&mut cmd, root, fonts, &duel, lang, scale, phone);
        }
        if case == "leaderboard" {
            board(&mut cmd, fonts);
        }
        cmd.entity(root)
            .insert((Sample, UiTransform::from_scale(Vec2::splat(fit))))
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.left = px(pos.x);
                node.top = px(pos.y);
            });
        queue.apply(world);
        if matches!(case, "moving" | "still") {
            use crate::rank_art::table::{SampleGlint, SeatFrame};
            let frames = world
                .query_filtered::<(Entity, &ChildOf), With<SeatFrame>>()
                .iter(world)
                .filter_map(|(e, p)| (p.parent() == root).then_some(e))
                .collect::<Vec<_>>();
            for e in frames {
                world.entity_mut(e).insert(SampleGlint(case == "moving"));
            }
        }
    });
}

fn visitor(card: &mut Preview, case: &str) {
    card.social = true;
    card.name = "Mira#1000".into();
    card.key = Some(card.name.clone());
    card.presence = (case != "leaderboard").then(|| {
        if case == "table-chat" {
            "Am Tisch"
        } else {
            "In der Lobby"
        }
        .into()
    });
    card.friend = true;
    if matches!(case, "room" | "contacts" | "chat" | "notice") {
        card.actions.push(crate::social::card::Action(
            crate::hud::glyph::PLUS,
            baylee_client_core::social::ChatPhrase::InviteToTable,
            crate::social::drawer::DrawerPress::InviteToTable("1000".into()),
        ));
    }
    card.actions.push(crate::social::card::Action(
        crate::hud::glyph::CHAT,
        baylee_client_core::social::ChatPhrase::WhisperButton,
        crate::social::drawer::DrawerPress::Whisper("1000".into()),
    ));
}

fn surfaces(world: &mut World, case: &str) -> (bool, bool) {
    let chat = matches!(case, "chat" | "table-chat");
    let contacts = matches!(case, "contacts" | "contact-private" | "live-contacts");
    if (chat || contacts)
        && let Some(mut host) = world.get_resource_mut::<crate::social::SocialHost>()
    {
        host.act(baylee_client_core::social::Intent::NoticeSeen);
    }
    if let Some(mut ui) = world.get_resource_mut::<crate::social::ChatUi>() {
        ui.sheet = None;
        ui.open = chat;
        ui.drawer = contacts;
        ui.minimised = false;
        if chat {
            ui.view = baylee_client_core::social::ChatView::Fixed(
                baylee_client_core::social::ChatTab::Global,
            );
        }
    }
    (chat, contacts)
}

// The offline table localises its house names each frame. Keep the fixture in
// the display only, so the game and recording still identify the real seats.
pub(in crate::lobby::ranked_profile) fn roster(
    shown: Query<(), With<Sample>>,
    mut words: Query<&mut Text>,
    mut spans: Query<&mut TextSpan>,
) {
    if shown.is_empty() {
        return;
    }
    let mut names = ["Mira", "Jonas", "Juni", "Falk", "Salbei", "Maris", "Jaro"].into_iter();
    let mut label = |text: &str| match text.trim() {
        "Solide" => names.next(),
        "Solide 1" => Some("Mira"),
        "Solide 2" => Some("Juni"),
        "Solide 3" => Some("Jonas"),
        "Solide 4" => Some("Maris"),
        "Solide 5" => Some("Jaro"),
        "Solide 6" => Some("Linde"),
        "Solide 7" => Some("Falk"),
        _ => None,
    };
    for mut text in &mut words {
        if let Some(name) = label(&text.0) {
            name.clone_into(&mut text.0);
        }
    }
    for mut span in &mut spans {
        if let Some(name) = label(&span.0) {
            name.clone_into(&mut span.0);
        }
    }
}

fn placement(
    case: &str,
    edge: u8,
    canvas: Vec2,
    size: Vec2,
    phone: bool,
    social: bool,
    contacts: bool,
) -> Option<(f32, f32, Vec2)> {
    if phone {
        let size = Vec2::new(1000., 692.);
        let (point, fit) = seat::sheet(size, Rect::from_corners(Vec2::ZERO, canvas))?;
        return Some((2., fit, point - size * 0.5));
    }
    if social {
        let pos = if case == "notice" {
            Vec2::new(614., 575.)
        } else if contacts {
            Vec2::new(canvas.x - size.x - 350., 257.)
        } else if case == "table-chat" {
            Vec2::new(353., 367.)
        } else if case == "leaderboard" {
            Vec2::new(843., 310.)
        } else if case == "room" {
            Vec2::new(720., 299.)
        } else {
            Vec2::new(585., 606.)
        };
        return Some((1., 1., pos));
    }
    let safe = Rect::from_corners(Vec2::ZERO, canvas - Vec2::Y * crate::hud::HAND_ZONE_H);
    let middle = safe.center();
    let at = match edge {
        1 => Vec2::new(72., 50.),
        2 => Vec2::new(canvas.x - 72., 50.),
        3 => Vec2::new(middle.x, 50.),
        4 => Vec2::new(middle.x, safe.max.y - 24.),
        _ => Vec2::new(middle.x, (canvas.y - size.y) * 0.37 - 46.),
    };
    let anchor = Rect::from_center_size(at, Vec2::new(144., 60.));
    let (point, k) = seat::beside(anchor, size, safe, None)?;
    Some((
        k,
        1.,
        if edge == 0 {
            canvas * 0.5 - size * k * 0.5
        } else {
            point - size * k * 0.5
        },
    ))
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
            record: Some([87, 52, 8]),
        }
    };
    let i = case
        .parse::<usize>()
        .unwrap_or(if case == "leaderboard" { 7 } else { 5 })
        .min(10);
    let known = !matches!(case, "private" | "loading" | "none" | "contact-private");
    let name = match case {
        "de" => "WolkenwanderinAmSilbersee#2abc",
        "ru" => "ХранительСеверногоСияния#2abc",
        "ja" => "夜明けの旅人#2abc",
        "ai" => "Mistral#2abc",
        _ => "Mira#1000",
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
        if case == "leaderboard" {
            card.place = Some(14);
            card.total = Some(212);
        }
        card.friend = case == "3";
        card.medals = facts.person.awards.map_or_else(Vec::new, |a| a.medals);
    }
    deck(&mut card, case, i);
    card
}

fn deck(card: &mut Preview, case: &str, i: usize) {
    card.format = "commander".into();
    let (name, title, identity, id) = match if i == 10 { 0 } else { i % 3 } {
        0 => (
            "Maelstrom Wanderer",
            "Sturmflut",
            "URG",
            "5685b28a-b943-4143-b9ed-4796c1ffbf9c",
        ),
        1 => (
            "Gargos, Vicious Watcher",
            "Hydrenhain",
            "G",
            "4e446e90-6e31-43ed-bcb1-a01422b503c0",
        ),
        _ => (
            "Teysa Karlov",
            "Nachtwind",
            "WB",
            "cd14f1ce-7fcd-485c-b7ca-01c5b45fdc01",
        ),
    };
    card.identity = identity.into();
    if case == "contact-private" {
        card.deck.clear();
        card.identity.clear();
        card.format.clear();
        card.against = Some([3, 2]);
    } else if matches!(
        case,
        "one" | "three" | "five" | "bright" | "private" | "loading"
    ) {
        card.identity = match case {
            "one" => "U",
            "five" => "WUBRG",
            _ => "URG",
        }
        .into();
    } else {
        card.deck = title.into();
        card.printings = vec![id.into()];
        card.commanders = vec![name.into()];
    }
    if case == "bright" {
        card.printings.push("white".into());
    }
    if case == "commander" {
        card.printings
            .insert(0, "bc7cbe9b-324e-42b8-94e2-36e91cb32163".into());
        card.commanders.insert(0, "Tymna the Weaver".into());
    }
}

fn board(cmd: &mut Commands, fonts: &UiFonts) {
    use baylee_account::ranked::{self, Format, Track};
    let kit = crate::shellkit::controls::Kit {
        fonts,
        language: Lang::De,
        m: crate::lobby::header::kit_metrics(1440., 900., default(), default()),
    };
    let parent = cmd
        .spawn((
            Sample,
            Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(20.)),
                align_items: AlignItems::Stretch,
                ..face::area(63., 145., 760., 595., 1.)
            },
            BackgroundColor(face::GROUND),
            GlobalZIndex(920),
        ))
        .id();
    for (i, name) in (0_u8..).zip([
        "Linde", "Jonas", "Juni", "Mira", "Jaro", "Salbei", "Maris", "Falk", "Amalia",
    ]) {
        let row = ranked::Row {
            account: [i; 16],
            name: Some(name.into()),
            tag: Some(if name == "Mira" {
                0x1000
            } else {
                0x1010 + u32::from(i)
            }),
            ai: None,
            standing: ranked::Standing {
                format: Format::Standard,
                track: Track::Player,
                elo: 1894 - i32::from(i) * 10,
                rank: Rank {
                    league: League::Diamond,
                    division: Some(2),
                    champion_place: None,
                },
                deck: None,
                games: 147,
                wins: 87,
                losses: 52,
                draws: 8,
                placement_games: 10,
                career: ranked::Record::default(),
            },
        };
        crate::lobby::ranked::board::board_row(
            cmd,
            parent,
            kit,
            &row,
            (11 + usize::from(i), Some(212)),
            usize::from(i),
            false,
        );
    }
}
