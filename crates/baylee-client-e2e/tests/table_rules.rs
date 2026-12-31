//! Table settings through virtual input, rendered geometry and text.
use baylee_client_e2e::prelude::*;

fn assistant_handover(client: &mut Client) -> Result<()> {
    client.devctl().post(
        "shell",
        &serde_json::json!({"hosted_room":"true","deck_sample":"pool"}),
    )?;
    client.steady_control("Room(Preset(Host))")?;
    client.click(press("Room(Preset(Host))"))?;
    client.steady_control("Room(Assist(Example(2)))")?;
    let assistant = client.settled()?;
    assistant.expect_layout_ok()?;
    assistant.expect_shows("Sag, was sich am Tisch ändern soll")?;
    assistant.expect_shows("Tischassistent")?;
    client.click(press("Room(Assist(Example(2)))"))?;
    client.wait_until("the shorter game proposal", |s| {
        s.shows("Beginnt mit 30 Leben") && s.control("Room(Assist(Refuse))").is_some()
    })?;
    client.click(press("Room(Assist(Refuse))"))?;
    client.click(press("Room(Assist(Example(0)))"))?;
    let teams = client.settled()?;
    teams.expect_layout_ok()?;
    teams.expect_shows("Bilde zwei Teams, abwechselnd gesetzt")?;
    for (seat, team) in [
        ("Laurel", 1),
        ("Mistral", 2),
        ("Platz 3", 1),
        ("Platz 4", 2),
    ] {
        ensure!(
            teams
                .texts()
                .any(|line| line.contains(seat) && line.contains(&format!("→ Team {team}"))),
            "missing team {team} for {seat}"
        );
    }
    teams.expect_shows("4 Änderungen annehmen")?;
    client.screenshot("room-assistant")?;
    client
        .devctl()
        .post("shell", &serde_json::json!({"hosted_room":"guest"}))?;
    let guest = client.settled()?;
    guest.expect_layout_ok()?;
    for word in [
        "Sag, was sich am Tisch ändern soll",
        "Tischassistent",
        "KI fragen",
        "Beginnt mit 30 Leben",
        "Bilde zwei Teams",
        "Änderungen annehmen",
    ] {
        guest.expect_not_shown(word)?;
    }
    for key in [
        "Room(Preset(Host))",
        "Room(Preset(Open(None)))",
        "Shared(Focus(RoomAssist))",
        "Room(Preset(Send))",
        "Room(Assist(Accept))",
        "Room(Assist(Example(0)))",
    ] {
        anyhow::ensure!(guest.control(key).is_none(), "guest retains {key}");
    }
    client.screenshot("room-guest")?;
    Ok(())
}

#[test]
#[ignore = "opens a client window: cargo dev e2e room_team_drag"]
fn room_team_drag_creates_moves_and_dissolves_sides() {
    e2e::run_with(
        Launch::new().lang("de").viewport(Viewport::LAPTOP),
        |client| {
            client.play_offline()?;
            client.click(press("Play(CreateTable)"))?;
            client.click(press("Play(Open)"))?;
            client.wait_until("offline room", |s| s.control("Room(Inspect(0))").is_some())?;
            for (seat, target, label) in [
                (0, 1, "Team 1   P1"),
                (1, 1, "Team 1   P1 · P2"),
                (0, 2, "Team 2   P1"),
                (1, 2, "Team 2   P1 · P2"),
                (1, 0, "Team 2   P1"),
                (0, 0, "Zum Team hinzufügen"),
            ] {
                client.settled()?;
                client.drag(
                    press(format!("Room(Inspect({seat}))")),
                    press(format!("Room(TeamTarget({target}))")),
                )?;
                let room = client.settled()?;
                room.expect_shows(label)?;
                anyhow::ensure!(
                    room.control("Room(CloseDetail)").is_none(),
                    "drag opened the tap overlay"
                );
            }
            let room = client.settled()?;
            anyhow::ensure!(
                room.control("Room(TeamTarget(0))").is_none(),
                "last team should have dissolved"
            );
            Ok(())
        },
    );
}

fn team_tiles(client: &mut Client) -> Result<()> {
    let room = client.settled()?;
    room.expect_layout_ok()?;
    room.expect_shows("Zum Team hinzufügen")?;
    let map = |i| room.locate(&press(format!("Room(Places(Inspect({i})))")));
    let first = map(0)?;
    let opposite = map(7)?;
    anyhow::ensure!(opposite.y > first.y + first.h, "two distinct seat rows");
    for column in 0..4 {
        let upper = map(column)?;
        let lower = map(7 - column)?;
        anyhow::ensure!(
            (upper.y - first.y).abs() <= 1.
                && (lower.y - opposite.y).abs() <= 1.
                && (upper.x - lower.x).abs() <= 1.
                && (column == 0 || map(column - 1)?.right() < upper.x),
            "seat column {column} must be aligned with the opposite clockwise seat"
        );
    }
    client.screenshot("room-teams")?;
    client.resize(Viewport::FULL_HD)?;
    let ranked = client.wait_until("the ranked player tiles", |s| {
        s.shows("Champion #1") && s.shows("Diamant II") && s.shows("Bronze III")
    })?;
    for honour in ["Champion #2", "Champion #3", "Gold IV", "Platin I"] {
        ranked.expect_shows(honour)?;
    }
    // The local deck is Diamond I, independently of its Champion owner.
    ranked.expect_shows("Diamant I · 2101 Elo")?;
    client.settled()?.expect_layout_ok()?;
    client.screenshot("room-ranks")?;
    client.resize(Viewport::LAPTOP)?;
    client.click(press("Room(Inspect(0))"))?;
    client.settled()?.expect_shows("TEAM AUSWÄHLEN")?;
    client.press(Key::named("Escape"))?;
    client.devctl().post(
        "shell",
        &serde_json::json!({"hosted_room":"eight_teams","input":"touch"}),
    )?;
    client.resize(Viewport::DESKTOP_FLOOR)?;
    let full = client.settled()?;
    full.expect_layout_ok()?;
    for i in 1..=8 {
        let team = full.locate(&press(format!("Room(TeamTarget({i}))")))?;
        anyhow::ensure!(
            team.x >= 0. && team.x + team.w <= 1280. && team.y + team.h <= 720.,
            "team {i} must fit"
        );
    }
    let bottom = full.locate(&press("Room(Inspect(5))"))?;
    anyhow::ensure!(bottom.y + bottom.h < 720., "second arc must be reachable");
    client.screenshot("eight-teams")?;
    client.click(press("Room(TeamTarget(8))"))?;
    client.settled()?.expect_shows("Team 8")?;
    client.press(Key::named("Escape"))?;
    client.resize(Viewport::LAPTOP)?;
    client.devctl().post(
        "shell",
        &serde_json::json!({"hosted_room":"eight","input":"pointer"}),
    )?;
    Ok(())
}

fn enter_local_lobby(client: &mut Client) -> Result<()> {
    client
        .devctl()
        .post("shell", &serde_json::json!({"ranked_lobby":true}))?;
    client.wait_until("local lobby", |s| {
        s.at_rest() && !s.flag("/account/entrance_active") && !s.flag("/account/journey_active")
    })?;
    client.open_the_tables()?;
    Ok(())
}

#[test]
#[ignore = "opens a client window: cargo dev e2e room_deck_warnings"]
fn room_deck_warnings_name_the_hosts_cards_to_a_guest() {
    let launch = Launch::new()
        .viewport(Viewport::FULL_HD)
        .lang("de")
        .env("BAYLEE_E2E_RANKED_FIXTURE", "1");
    e2e::run_with(launch, |client| {
        enter_local_lobby(client)?;
        client
            .devctl()
            .post("shell", &serde_json::json!({"hosted_room":"deck_warnings"}))?;
        let room = client.settled()?;
        room.expect_layout_ok()?;
        room.expect_shows("Deckwarnungen")?;
        client.click(press("Room(DeckReasons(1))"))?;
        let room = client.wait_until("the host's deck report", |s| {
            s.shows("Dornengarten · Commander")
                && s.shows("Ein Deck, das gegen die Regeln verstößt")
        })?;
        room.expect_shows("Black Lotus ist in Commander gebannt.")?;
        room.expect_shows("Sol Ring: 2 Kopien, höchstens 1 erlaubt.")?;
        client.screenshot("room-deck-warnings")?;
        Ok(())
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e room_position"]
fn room_position_preview_is_scoped_and_reversible() {
    let launch = Launch::new()
        .viewport(Viewport::LAPTOP)
        .lang("de")
        .env("BAYLEE_E2E_RANKED_FIXTURE", "1");
    e2e::run_with(launch, |client| {
        enter_local_lobby(client)?;
        assistant_handover(client)?;
        client
            .devctl()
            .post("shell", &serde_json::json!({"hosted_room":"incoming"}))?;
        let offer = client.settled()?;
        offer.expect_shows("Tauschanfrage")?;
        offer.expect_shows("Annehmen")?;
        offer.expect_shows("Ablehnen")?;
        offer.expect_not_shown("Am Platz lassen")?;
        client
            .devctl()
            .post("shell", &serde_json::json!({"hosted_room":"swap"}))?;
        let decision = client.settled()?;
        decision.expect_shows("Am Platz lassen")?;
        decision.expect_shows("Mitnehmen")?;
        decision.expect_shows("P1 → P2")?;
        decision.expect_shows("P2 → P1")?;
        decision.expect_shows("charge ×2")?;
        decision.expect_layout_ok()?;
        client.screenshot("room-exchange")?;
        client.devctl().post(
            "shell",
            &serde_json::json!({"hosted_room":"eight","deck_sample":"pool"}),
        )?;
        client.wait_until("hosted room", |s| s.control("Room(SetTeams)").is_some())?;
        team_tiles(client)?;
        client.click(press("Room(Places(Inspect(0)))"))?;
        let destination = press("Room(Places(Destination(1)))");
        let original = client.settled()?.locate(&destination)?;
        for seat in [1, 2, 1] {
            client.click(press(format!("Room(Places(Destination({seat})))")))?;
            // Sample the rebuild too: a first-frame gutter shift is invisible
            // once the list and its scrollbar have settled.
            let first = client.screen()?;
            let second = client.screen()?;
            let current = client.settled()?;
            current.expect_shows("Tausch anfragen")?;
            for sample in [&first, &second, &current] {
                let next = sample.locate(&destination)?;
                anyhow::ensure!(
                    (original.x - next.x).abs() <= 1.
                        && (original.y - next.y).abs() <= 1.
                        && (original.w - next.w).abs() <= 1.
                        && (original.h - next.h).abs() <= 1.,
                    "changing a target must not move its hit box: {original:?} to {next:?}"
                );
            }
        }
        client.screenshot("room-seating")?;
        client.press(Key::named("Escape"))?;
        client.click(press("Room(SetTeams)"))?;
        client.settled()?.expect_shows("4 vs 4")?;
        client.click(press("Room(Preset(Open(None)))"))?;
        client.click(press("Room(Preset(Team(2)))"))?;
        client.click(press("Room(Preset(Lands))"))?;
        let review = client.settled()?;
        review.expect_shows("P2 + P4 + P6 + P8")?;
        review.expect_shows("Forest")?;
        review.expect_not_shown("Änderungen speichern")?;
        client.screenshot("room-position")?;
        client.click(press("Room(Preset(Take))"))?;
        client.settled()?.expect_shows("Änderungen speichern")?;
        client.click(press("Room(Preset(Undo))"))?;
        client.settled()?.expect_not_shown("Änderungen speichern")?;
        client.click(press("Room(Preset(Mode(Cards)))"))?;
        client.click(press("Shared(Focus(RoomAssist))"))?;
        client.type_text("2 Forest, 1 Sol Ring")?;
        client.press(Key::named("Enter"))?;
        let local = client.settled()?;
        local.expect_shows("Sol Ring")?;
        local.expect_shows("In den Entwurf")?;
        local.expect_not_shown("Änderungen speichern")?;
        Ok(())
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e table_value_editors"]
fn table_value_editors_align_and_confirm_without_opening_a_room() {
    let launch = Launch::new()
        .viewport(Viewport::LAPTOP)
        .lang("de")
        .env("BAYLEE_E2E_RANKED_FIXTURE", "1");
    e2e::run_with(launch, |client| {
        client
            .devctl()
            .post("shell", &serde_json::json!({"ranked_lobby": true}))?;
        client.wait_until("local lobby ready for input", |s| {
            s.at_rest() && !s.flag("/account/entrance_active") && !s.flag("/account/journey_active")
        })?;
        client.open_the_tables()?;
        client.click(press("Play(CreateTable)"))?;
        client.click(press("Play(Details)"))?;
        client.wait_until("table settings", |s| {
            s.control("Shared(Focus(TableLife))").is_some()
        })?;
        let screen = client.settled()?;
        let life = press("Shared(Focus(TableLife))");
        let clock = press("Shared(Focus(TableTime))");
        let a = screen.locate(&life)?;
        let b = screen.locate(&press("Play(MulliganPreset(6))"))?;
        let c = screen.locate(&clock)?;
        anyhow::ensure!(
            (c.x - a.x).abs() <= 1. && (c.w - a.w).abs() <= 1.,
            "number fields should share a column: {a:?}, {c:?}"
        );
        // The German mulligan caption takes two lines. Measure the gaps
        // between the complete rows, including their captions.
        let mulligans = screen.locate(&text("Freie Mulligans"))?;
        let first = b.y - a.bottom();
        let second = c.y - b.bottom().max(mulligans.bottom());
        anyhow::ensure!(
            first > 0. && second > 0. && (first - second).abs() <= 1.,
            "number rows should be evenly spaced: {a:?}, {b:?}, {c:?}"
        );
        for (field, entry) in [(clock, "77"), (life.clone(), "1000")] {
            client.click(field)?;
            client.type_text(entry)?;
            client.press(Key::named("Enter"))?;
        }
        let invalid = client.settled()?;
        invalid.expect_shows("Gib 1 bis 999")?;
        client.click(life)?;
        client.type_text("37")?;
        client.press(Key::named("Enter"))?;
        client.click(press("Play(MulliganPreset(6))"))?;
        let valid = client.settled()?;
        valid.expect_not_shown("Gib 1 bis 999")?;
        valid.expect_shows("37")?;
        valid.expect_shows("1:17")?;
        valid.expect_not_shown("Gib 10 Sekunden")?;
        valid.expect_layout_ok()?;
        client.screenshot("table-values")?;
        client.click(press("Play(StepClock(true))"))?;
        client.settled()?.expect_shows("1:30")?;
        for (entry, expected) in [("0:09", "Gib 10 Sekunden"), ("1 min 17 s", "1:17")] {
            client.click(press("Shared(Focus(TableTime))"))?;
            client.type_text(entry)?;
            client.press(Key::named("Enter"))?;
            client.settled()?.expect_shows(expected)?;
        }
        client.click(press("Play(StepClock(false))"))?;
        let shorter = client.settled()?;
        shorter.expect_not_shown("Gib 10 Sekunden")?;
        shorter.expect_shows("1:00")?;
        Ok(())
    });
}

fn picker(language: &str, title: &str, off: &str, draw: &str, interrupted: &str) {
    e2e::run_with(
        Launch::new()
            .lang(language)
            .preference("reduce_motion", true.into()),
        |client| {
            client.play_offline()?;
            client.click(press("Play(CreateTable)"))?;
            client.click(press("Play(Details)"))?;
            client.scroll(press("Play(LifePreset(40))"), 12.0)?;
            client.settled()?.expect_shows(title)?;
            client.settled()?.expect_shows(off)?;
            client.click(press("Play(LoopPolicy(CompRulesDraw))"))?;
            client.wait_until("draw rule explanation", |screen| screen.shows(draw))?;
            client.click(press("Play(LoopPolicy(RunOnceThenBreak))"))?;
            client.wait_until("house rule explanation", |screen| screen.shows(interrupted))?;
            client.click(press("Play(LoopPolicy(Off))"))?;
            client.wait_until("detection disabled", |screen| screen.shows(off))?;
            client.across(
                &[Viewport::DESKTOP_FLOOR, Viewport::LAPTOP],
                |client, viewport| {
                    // A shorter viewport has more scrollable content than the
                    // original window. The loop rule is the dialog's last
                    // section: scroll to its end to bring the full
                    // explanation into view.
                    client.scroll(press("Play(LifePreset(40))"), 12.0)?;
                    let screen = client.settled()?;
                    screen.expect_layout_ok()?;
                    for words in [title, off] {
                        let (index, node) = screen
                            .nodes()
                            .iter()
                            .enumerate()
                            .find(|(_, node)| node.text.as_deref() == Some(words))
                            .expect("the selected rule and its explanation are drawn");
                        assert!(!node.hidden && screen.clipped_by(index).is_none());
                    }
                    client.keep(&format!("{language}-{}", viewport.name), &screen);
                    client.screenshot(&format!("{language}-{}", viewport.name))?;
                    Ok(())
                },
            )
        },
    );
}

#[test]
#[ignore = "opens a client window: cargo dev e2e loop_rule_picker"]
fn english_loop_rule_picker_defaults_off_and_explains_every_option() {
    picker(
        "en",
        "Loops",
        "No automatic loop detection. You can still agree to a draw.",
        "A detected mandatory endless loop ends the game in a draw.",
        "House rule: a detected endless loop runs once, then is interrupted.",
    );
}

#[test]
#[ignore = "opens a client window: cargo dev e2e loop_rule_picker"]
fn german_loop_rule_picker_defaults_off_and_explains_every_option() {
    picker(
        "de",
        "Schleifen",
        "Keine automatische Schleifenerkennung. Ihr könnt weiterhin ein Unentschieden vereinbaren.",
        "Eine erkannte zwingende Endlosschleife beendet die Partie unentschieden.",
        "Hausregel: Eine erkannte Endlosschleife wird einmal ausgeführt und dann unterbrochen.",
    );
}
