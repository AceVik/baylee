//! Whole game projections through the visitor route.
use super::*;
use baylee_cards::decks::{DevZone, apply_room_setup, deal_named, from_lines, preset_for_all};
use baylee_core::preset::{
    ArchenemySettings, GamePreset, HiddenTeamsSettings, RoomSetup, SeatController, SpecialGameType,
    TraitorSettings,
};
use baylee_db::records::{self, Opening, Seat, SeatFacts, Seated};
use baylee_engine::choice::ArrangePrompt;
use baylee_gamehost::Session;
use std::io::Write as _;

const SECRET: &str = "Grizzly Bears";

fn setup(n: usize, game_type: Option<SpecialGameType>) -> GamePreset {
    let deck = from_lines("private", &[format!("60 {SECRET}")], &[], &[]).unwrap();
    let mut preset = preset_for_all(11, &vec![&deck; n]);
    apply_room_setup(
        &mut preset,
        &RoomSetup {
            game_type,
            ..RoomSetup::default()
        },
    )
    .unwrap();
    for seat in &mut preset.seats {
        seat.controller = SeatController::Open;
    }
    preset
}

async fn store(gw: &Gateway, stub: &Stub, key: u8, game: &mut Session, n: usize) -> String {
    let db = sea_orm::Database::connect(gw.database_url()).await.unwrap();
    let id = Uuid::now_v7().to_string();
    let account = gw.text(&format!(
        "SELECT account_id::text FROM central_account_link WHERE central_id='{}'",
        stub.account(key)
    ));
    let opening = Opening {
        build: Some(baylee_build::short().to_owned()),
        checked: true,
        allow_spectators: Some(true),
        kind: Some("room"),
        format: Some("freeform".into()),
        public: Some(records::public::Table {
            game_type: "FreeForAll".into(),
            modes: Vec::new(),
        }),
    };
    let mut seats = vec![
        (
            Seat::default(),
            SeatFacts {
                seated: Seated::House,
                ..SeatFacts::default()
            }
        );
        n
    ];
    seats[0] = (
        Seat::played_by(account.parse().unwrap()),
        SeatFacts {
            seated: Seated::Person,
            ..SeatFacts::default()
        },
    );
    records::open_with(&db, &id, &opening, &seats)
        .await
        .unwrap();
    let Pending::GameOver(result) = *game.pending() else {
        panic!("unfinished game")
    };
    let winners: Vec<_> = game
        .winning_seats(result)
        .into_iter()
        .map(PlayerId::get)
        .collect();
    let mut writer = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    writer.write_all(&game.take_record()).unwrap();
    assert!(
        records::append(&db, &id, 0, writer.finish().unwrap(), true)
            .await
            .unwrap()
    );
    records::finish(&db, &id, &winners, Some(1), "Conceded")
        .await
        .unwrap();
    id
}

fn concede_until_over(preset: &GamePreset, game: &mut Session) {
    for seat in 0..preset.seats.len() {
        if matches!(game.pending(), Pending::GameOver(_)) {
            break;
        }
        game.act(
            PlayerId::new(u8::try_from(seat).unwrap()),
            PlayerAction::Concede,
        )
        .unwrap();
    }
}

pub(crate) async fn role_game(
    gw: &Gateway,
    stub: &Stub,
    player: u8,
    seats: usize,
    kind: SpecialGameType,
) -> String {
    let preset = setup(seats, Some(kind));
    let mut game = Session::new_recorded(&preset, baylee_build::short()).unwrap();
    while let Pending::Mulligan { player, .. } = *game.pending() {
        game.act(player, PlayerAction::MulliganKeep).unwrap();
    }
    concede_until_over(&preset, &mut game);
    store(gw, stub, player, &mut game, seats).await
}

async fn whole(
    gw: &Gateway,
    stub: &Stub,
    tokens: &[String; 3],
    preset: &GamePreset,
    game: &mut Session,
) -> Vec<PlayerView> {
    concede_until_over(preset, game);
    let last = game.spectator_view().table;
    let id = store(gw, stub, 1, game, preset.seats.len()).await;
    let [a, _, reader] = tokens;
    let row = &page(gw, reader, "?limit=1").games[0];
    assert_eq!(row.game, id);
    assert_eq!(row.seats[1].who, ReplayParticipant::House);
    let public = watch(gw, reader, &id);
    set_shared(gw.port, a, &id, false);
    assert_eq!(watch(gw, reader, &id).raw, public.raw);
    assert!(!public.raw.contains(SECRET));
    let slot = usize::from(preset.seats[0].deck[0].print.get());
    assert!(
        !public
            .raw
            .contains(&preset.prints[slot].scryfall_id.to_string())
    );
    assert!(public.statics.iter().all(|s| s.prints[slot].is_none()));
    let views = public.spectator_views();
    assert_eq!(views.last().unwrap().table, last);
    views
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_private_role_or_team_before_the_public_reveal() {
    let (gw, stub, _settings, tokens) = fixture("public_teams");
    let _agent = attach_agent(&gw).await;
    for (n, kind) in [
        (5, SpecialGameType::Traitor(TraitorSettings::default())),
        (
            6,
            SpecialGameType::HiddenTeams(HiddenTeamsSettings {
                sizes: vec![2, 2, 2],
                top_cards: 10,
            }),
        ),
        (4, SpecialGameType::Archenemy(ArchenemySettings::default())),
    ] {
        let preset = setup(n, Some(kind));
        let mut game = Session::new_recorded(&preset, baylee_build::short()).unwrap();
        while let Pending::Mulligan { player, .. } = *game.pending() {
            game.act(player, PlayerAction::MulliganKeep).unwrap();
        }
        let views = whole(&gw, &stub, &tokens, &preset, &mut game).await;
        let (last, before) = views.split_last().unwrap();
        assert!(!before.is_empty());
        for view in before {
            let facts = view.table.unwrap();
            assert!(facts.final_traitor.is_none());
            if n == 6 {
                assert!(facts.division.unwrap().revealed.iter().all(Option::is_none));
            }
            if n == 5 {
                assert!(facts.roles.unwrap().revealed.is_none());
            }
            if n == 4 {
                assert_eq!(
                    facts.archenemy.unwrap().boss,
                    last.table.unwrap().archenemy.unwrap().boss
                );
            }
        }
    }
}

fn play_spell(game: &mut Session, spell: &str) {
    let mut cast = false;
    let mut seen = false;
    for _ in 0..150 {
        let player = game.pending().asked().unwrap();
        let view = game.observe_view(player);
        let action = match game.pending() {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { legal, .. } => {
                if seen
                    || (cast
                        && game
                            .spectator_view()
                            .battlefield
                            .iter()
                            .any(|o| o.name.as_str() == "Face-down"))
                {
                    return;
                }
                if let Some(card) = view
                    .hand
                    .iter()
                    .find(|c| c.name == spell && legal.castable.contains(&c.id))
                {
                    cast = true;
                    PlayerAction::CastSpell { card: card.id }
                } else if let Some(&source) = legal.mana_abilities.first()
                    && view
                        .hand
                        .iter()
                        .any(|c| c.name == spell && legal.payable.contains(&c.id))
                {
                    PlayerAction::ActivateManaAbility { source }
                } else {
                    PlayerAction::PassPriority
                }
            }
            other => {
                if cast
                    && matches!(
                        (spell, other),
                        ("Demonic Tutor", Pending::ChooseCards { .. })
                            | (
                                "Preordain",
                                Pending::Arrange {
                                    prompt: ArrangePrompt::Scry,
                                    ..
                                }
                            )
                    )
                {
                    assert!(!view.looking_at.is_empty());
                    seen = true;
                }
                game.house_action(player).unwrap()
            }
        };
        game.act(player, action).unwrap();
    }
    panic!("{spell} did not resolve (cast = {cast}, seen = {seen})");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn manifest_search_and_scry_never_name_the_hidden_print() {
    let (gw, stub, _settings, tokens) = fixture("public_cards");
    let _agent = attach_agent(&gw).await;
    for spell in ["Soul Summons", "Demonic Tutor", "Preordain"] {
        let mut preset = setup(2, None);
        deal_named(&mut preset, "Plains; Island; Swamp", DevZone::Battlefield).unwrap();
        deal_named(&mut preset, spell, DevZone::Hand).unwrap();
        let mut game = Session::new_recorded(&preset, baylee_build::short()).unwrap();
        play_spell(&mut game, spell);
        let views = whole(&gw, &stub, &tokens, &preset, &mut game).await;
        if spell == "Soul Summons" {
            let face = views
                .iter()
                .flat_map(|v| &v.battlefield)
                .find(|o| o.name.as_str() == "Face-down")
                .unwrap();
            assert!(face.card.is_none() && face.rules.is_none() && face.ability_sources.is_empty());
        }
    }
}
