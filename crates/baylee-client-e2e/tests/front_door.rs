//! The front door: what a player sees before signing in or playing, at
//! every size and in both languages.
use baylee_client_e2e::prelude::*;

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn login_cover_flows_into_the_ready_form() {
    e2e::run(|client| {
        client.settled()?;
        let stage = |client: &Client, spec: &str| -> Result<()> {
            let reply = client
                .devctl()
                .post("seed", &serde_json::json!({"arrival_preview":spec}))?;
            ensure!(reply["ok"] != false, "cannot stage {spec}");
            Ok(())
        };
        stage(client, "login:3")?;
        client.wait_until("the held login cover", |s| {
            s.at("/loading/destination") == "login"
                && s.at("/loading/milestone").as_u64() == Some(3)
                && s.at("/loading/progress").as_f64() == Some(0.)
        })?;
        client.screenshot("loading")?;
        let clip = std::env::var_os("BAYLEE_E2E_VIDEO")
            .map(|_| client.start_clip(3100))
            .transpose()?;
        stage(client, "login:reveal")?;
        client.wait_until("an intermediate frame of the login handoff", |s| {
            s.at("/loading/destination") == "login"
                && s.at("/loading/progress")
                    .as_f64()
                    .is_some_and(|p| p > 0.51 && p < 1.)
        })?;
        client.screenshot("handoff")?;
        let form = client.wait_until("the uncovered login form", |s| {
            s.at_rest() && s.control("Front(PlayOffline)").is_some()
        })?;
        form.expect_layout_ok()?;
        client.screenshot("login")?;
        if let Some(id) = clip {
            client.finish_clip(&id, "login-handoff", || Ok(()))?;
        }
        Ok(())
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn scenery_toggles_on_login_gateways_and_lobby() {
    e2e::run(|client| {
        let gateways = "Front(WithoutAccount)";
        let back = "Front(BackToCentral)";
        scenery_round_trip(client, "login", gateways)?;
        client.click(press(gateways))?;
        client.wait_until("the gateway picker", |s| s.control(back).is_some())?;
        scenery_round_trip(client, "gateways", back)?;
        client.click(press(back))?;
        client.wait_until("the sign-in form", |s| s.control(gateways).is_some())?;
        client.settled()?;
        client.play_offline()?;
        scenery_round_trip(client, "lobby", "Play(ChangeDeck)")
    });
}

fn scenery_round_trip(client: &mut Client, name: &str, action: &str) -> Result<()> {
    let toggle = Key::named("KeyH").ctrl().shift();
    client.hover(at(4.0, 4.0))?;
    client.settled()?.locate(&press(action))?;
    client.screenshot(&format!("{name}-before"))?;
    client.press(toggle.clone())?;
    client.wait_until("the unobstructed background", |s| {
        s.at("/presentation/scenery").as_f64() == Some(1.0)
    })?;
    client.screenshot(&format!("{name}-scenery"))?;
    // Click through the cover at the retained control's coordinates.
    // The very same control must still be there when the cover lifts.
    client.click(press(action))?;
    client.type_text("ignored")?;
    client.press("Tab")?;
    client.hover(at(4.0, 4.0))?;
    ensure!(client.settled()?.at("/presentation/scenery").as_f64() == Some(1.0));
    client.press(toggle)?;
    client.wait_until("the restored interface", |s| {
        s.at("/presentation/scenery").as_f64() == Some(0.0)
    })?;
    client.settled()?.locate(&press(action))?;
    client.screenshot(&format!("{name}-restored"))?;
    Ok(())
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn the_front_door_fits_every_viewport() {
    e2e::run(|client| {
        client.across(Viewport::ALL, |client, _| {
            let screen = client.settled()?;
            screen.expect_shows("Play offline")?;
            screen.expect_layout_ok()
        })
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn the_largest_text_step_still_fits_the_small_windows() {
    e2e::run_with(Launch::new().text_step(TextStep::Xl), |client| {
        client.across(Viewport::SMALL, |client, _| {
            client.settled()?.expect_layout_ok()
        })
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn a_german_client_opens_in_german() {
    e2e::run_with(Launch::new().lang("de"), |client| {
        let screen = client.settled()?;
        screen.expect_shows("Offline spielen")?;
        screen.expect_shows("Ohne Konto weiter")?;
        screen.expect_not_shown("Play offline")
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn picking_a_language_rewrites_the_interface_in_place() {
    e2e::run(|client| {
        client.click(press("Front(FrontMenu)"))?;
        client.click(press("Shared(PickLang(De))"))?;
        client.wait_until("German", |s| s.shows("Offline spielen"))?;
        client.click(press("Front(FrontMenu)"))?;
        client.click(press("Shared(PickLang(En))"))?;
        client
            .wait_until("English again", |s| s.shows("Play offline"))?
            .expect_not_shown("Offline spielen")
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn going_on_without_an_account_reaches_the_gateways_and_comes_back() {
    e2e::run(|client| {
        client.across(Viewport::ALL, |client, _| {
            client
                .settled()?
                .expect_shows("Continue without an account")?;
            client.click(press("Front(WithoutAccount)"))?;
            client.wait_until("the device's gateways", |s| {
                s.control("Front(BackToCentral)").is_some()
            })?;
            let list = client.settled()?;
            list.expect_shows("Choose your gateway")?;
            list.expect_shows("Sign in with an account")?;
            list.expect_layout_ok()?;
            client.click(press("Front(BackToCentral)"))?;
            client.wait_until("the sign-in", |s| {
                s.control("Front(WithoutAccount)").is_some()
            })?;
            client.settled()?.expect_layout_ok()
        })
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn playing_offline_offers_the_house_and_a_deck() {
    e2e::run(|client| {
        // `play_offline` waited for the offline account; the header no longer
        // writes "Offline · local decks", its pill says "Connection".
        let lobby = client.play_offline()?;
        lobby.locate(&label("Play the house"))?;
        lobby.locate(&press("Play(ChangeDeck)"))?;
        lobby.expect_layout_ok()
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn deck_mana_filters_keep_their_positions_and_do_not_leak_into_the_library() {
    e2e::run_with(Launch::new().lang("de"), |client| {
        client.play_offline()?;
        client.click(press("Play(ChangeDeck)"))?;
        let key = |n| press(format!("DeckPicker(ToggleColor({n}))"));
        let first = client.settled()?;
        let white = first.locate(&key(1))?;
        // The offline library and the copyable templates use separate grids.
        // Selection and the different numbers of mana symbols must not push
        // one of the two decks out of line in either grid.
        for action in ["Play(PickDeck", "Decks(AddAndUse"] {
            let a = first.locate(&press(format!("{action}(0))")))?;
            let b = first.locate(&press(format!("{action}(1))")))?;
            ensure!(
                !a.is_empty()
                    && a.overlap(&b).is_empty()
                    && (a.y - b.y).abs() <= 1.
                    && (a.w - b.w).abs() <= 1.
                    && (a.h - b.h).abs() <= 1.,
                "offline deck choices {action} must form an even row: {a}, {b}"
            );
        }
        client.screenshot("picker-offline")?;
        for bit in [1, 2, 32] {
            client.click(key(bit))?;
            let selected = client.settled()?;
            let now = selected.locate(&key(1))?;
            ensure!((now.x - white.x).abs() <= 1. && (now.y - white.y).abs() <= 1.);
            selected.locate(&press("DeckPicker(ClearFilters)"))?;
            if bit == 2 {
                client.screenshot("picker-pair")?;
            }
        }
        client.press("Escape")?;
        client.wait_until("the selector closed", |s| {
            s.control("DeckPicker(ToggleColor(1))").is_none()
        })?;
        // The pages under Play have the way up where the lobby's pages stand:
        // from the house's page to Play's step, and from there home.
        client.click(press("Play(Step)"))?;
        client.wait_until("Play's step", |s| s.control("Play(House)").is_some())?;
        client.click(press("Header(Nav(0))"))?;
        client.wait_until("the home", |s| s.control("Header(Nav(1))").is_some())?;
        client.click(press("Header(Nav(1))"))?;
        client.wait_until("the book's decks", |s| {
            s.control("Decks(NewDeck)").is_some()
        })?;
        let library = client.settled()?;
        library.locate(&press("Decks(ToggleColor(32))"))?;
        ensure!(library.control("Decks(ClearFilters)").is_none());
        client.screenshot("library-mana")?;
        Ok(())
    });
}

/// A stand-in for Baylee Central on a loopback port: it takes a pairing's
/// claim and then says "not approved yet" for as long as it is asked, so
/// the pairing's panel stands with its code. Anything else is a `503`.
/// Nothing reaches the real Central.
fn a_central_that_never_approves() -> Result<String> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let origin = format!("http://{}", listener.local_addr()?);
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = answer_a_pairing(stream);
        }
    });
    Ok(origin)
}

fn read_post(stream: &mut std::net::TcpStream, limit: usize) -> std::io::Result<Vec<u8>> {
    use std::io::Read as _;
    stream.set_read_timeout(Some(std::time::Duration::from_secs(5)))?;
    let mut head = Vec::new();
    let mut byte = [0];
    while !head.ends_with(b"\r\n\r\n") && head.len() < 16_384 {
        stream.read_exact(&mut byte)?;
        head.push(byte[0]);
    }
    let head = String::from_utf8_lossy(&head).to_ascii_lowercase();
    let length = head
        .lines()
        .find_map(|line| line.strip_prefix("content-length:"))
        .and_then(|n| n.trim().parse::<usize>().ok())
        .unwrap_or(0)
        .min(limit);
    let mut body = vec![0; length];
    stream.read_exact(&mut body)?;
    Ok(body)
}

fn answer_a_pairing(mut stream: std::net::TcpStream) -> std::io::Result<()> {
    let body = read_post(&mut stream, 65_536)?;
    let body = String::from_utf8_lossy(&body);
    let (status, reply) = if body.contains(r#""operation":"pair_claim""#) {
        (
            "200 OK",
            r#"{"result":"pair_accepted","expires_at":4102444800}"#,
        )
    } else if body.contains(r#""operation":"pair_poll""#) {
        ("200 OK", r#"{"result":"pending"}"#)
    } else {
        ("503 Service Unavailable", "")
    };
    respond(&mut stream, status, reply)
}

fn respond(stream: &mut std::net::TcpStream, status: &str, reply: &str) -> std::io::Result<()> {
    use std::io::Write as _;
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
        reply.len()
    )
}

/// A private, one-use feedback service. The test only acknowledges a
/// submission after the client has shown its waiting state.
#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn report_review_wait_and_receipt() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let launch = Launch::new().lang("de").setting("report_url", url.into());
    e2e::run_with(launch, |client| {
        let draft = "Beim Öffnen der Karte verschiebt sich die Ansicht.";
        client.press("F8")?;
        client.wait_until("report sheet", |s| s.control("Attachments").is_some())?;
        client.type_text(draft)?;
        client.wait_until("report draft", |s| s.state()["report"]["text"] == draft)?;
        // The review button keeps its position while attachments are
        // prepared. A stable hit target alone does not mean it is enabled.
        client.wait_until("attachments prepared", |s| {
            s.shows("Prüfen") && !s.shows("Anhänge werden vorbereitet")
        })?;
        client.steady_control("Send")?;
        client.screenshot("bericht")?;
        client.click(press("Send"))?;
        let review = client.steady_control("ConfirmSend")?;
        ensure!(
            review.nodes().iter().any(|node| {
                !node.hidden
                    && node
                        .text
                        .as_deref()
                        .is_some_and(|s| s.starts_with("Dein Text ("))
                    && node.lines == 1
            }),
            "the report checklist must use the width of the sheet"
        );
        client.screenshot("pruefen")?;
        client.press("Escape")?;
        client.wait_until("draft retained", |s| {
            s.control("Send").is_some() && s.state()["report"]["text"] == draft
        })?;
        client.click(press("Send"))?;
        client.steady_control("ConfirmSend")?;
        client.click(press("ConfirmSend"))?;
        client.wait_until("delivery in progress", |s| s.shows("Wird gesendet"))?;
        client.screenshot("versand")?;
        listener.set_nonblocking(true)?;
        let (mut stream, _) = listener.accept()?;
        stream.set_nonblocking(false)?;
        let body = read_post(&mut stream, 2 * 1024 * 1024)?;
        let sent: serde_json::Value = serde_json::from_slice(&body)?;
        ensure!(sent["text"] == draft, "review and submission differ");
        respond(&mut stream, "201 Created", r#"{"report_id":"test-4831"}"#)?;
        let receipt = client.steady_control("CopyId")?;
        ensure!(
            receipt.state()["report"]["text"] == "",
            "receipt did not clear the text"
        );
        client.screenshot("bestaetigung")?;
        client.press("Escape")?;
        client.wait_until("closed sheet", |s| s.control("CopyId").is_none())?;
        Ok(())
    });
}

/// Whether `words` is a comparison code: `XXX-XXX` in Crockford's base32.
fn is_a_code(words: &str) -> bool {
    let bytes = words.as_bytes();
    bytes.len() == 7
        && bytes[3] == b'-'
        && bytes.iter().enumerate().all(|(i, b)| {
            i == 3 || ((b.is_ascii_digit() || b.is_ascii_uppercase()) && !b"ILOU".contains(b))
        })
}

/// A `baylee://pair` link at a cold start opens Central's sign-in and the
/// sign-in from baylee.app over it: the panel shows the code the page shows
/// beside its Approve, fits every window, and `Esc` cancels it and says so.
#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn a_pairing_link_shows_its_code_and_esc_cancels_it() {
    let central = a_central_that_never_approves().expect("a loopback port");
    // 32 zero bytes, as 43 characters of URL-safe base64.
    let zeros = "A".repeat(43);
    let link = format!("baylee://pair?h={zeros}&s={zeros}");
    let launch = Launch::new()
        .arg(&link)
        .env("BAYLEE_CENTRAL_DEV_ENDPOINT", &central);
    e2e::run_with(launch, |client| {
        let waiting =
            client.wait_until("the pairing's code", |s| s.shows("Continue on baylee.app"))?;
        ensure!(
            waiting.texts().filter(|words| is_a_code(words)).count() == 1,
            "the panel shows one code"
        );
        ensure!(
            waiting.control("Shared(PairSignIn)").is_none(),
            "nothing to say yes to before the page approved"
        );
        client.across(Viewport::ALL, |client, _| {
            client.settled()?.expect_layout_ok()
        })?;
        client.press(Key::named("Escape"))?;
        client
            .wait_until("the pairing cancelled", |s| {
                s.shows("The sign-in from baylee.app was cancelled.")
            })?
            .expect_not_shown("Continue on baylee.app")
    });
}

/// A stand-in for Baylee Central that answers a sign-in with the status the
/// test hands it, and holds the sign-in open until it does.
fn a_central_that_waits() -> Result<(String, std::sync::mpsc::Sender<&'static str>)> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let origin = format!("http://{}", listener.local_addr()?);
    let (answer, answers) = std::sync::mpsc::channel();
    let answers = std::sync::Arc::new(std::sync::Mutex::new(answers));
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let answers = answers.clone();
            std::thread::spawn(move || {
                let asked = read_post(&mut stream, 65_536).unwrap_or_default();
                let sign_in = String::from_utf8_lossy(&asked).contains(r#""operation":"discover""#);
                let status = sign_in
                    .then(|| answers.lock().ok()?.recv().ok())
                    .flatten()
                    .unwrap_or("503 Service Unavailable");
                let _ = respond(&mut stream, status, "");
            });
        }
    });
    Ok((origin, answer))
}

/// Baylee's own sign-in says how far it is while Central is asked, and then
/// what stopped it at account discovery, including a client too old.
#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn the_sign_in_says_how_far_it_is_and_what_stopped_it() {
    let (central, answer) = a_central_that_waits().expect("a loopback port");
    let launch = Launch::new()
        .viewport(Viewport::FULL_HD)
        .env("BAYLEE_CENTRAL_DEV_ENDPOINT", &central);
    e2e::run_with(launch, |client| {
        for viewport in [Viewport::FULL_HD, Viewport::PHONE] {
            client.resize(viewport)?.expect_layout_ok()?;
            client.screenshot(&format!("{}-sign-in", viewport.name))?;
            for (status, why, name) in [
                (
                    "401 Unauthorized",
                    "Couldn’t reach Baylee Central to look up your account.",
                    "refused",
                ),
                ("426 Upgrade Required", "Update required", "too-old"),
            ] {
                for (field, words) in [("Username", "synthetic"), ("Password", "not a real one")] {
                    client.click(press(format!("Shared(Focus({field}))")))?;
                    client.type_text(words)?;
                }
                client.click(press("Front(Submit)"))?;
                client.wait_until("the sign-in under way", |s| s.shows("Signing in"))?;
                client.screenshot(&format!("{}-{name}-asked", viewport.name))?;
                answer.send(status)?;
                client.wait_until(name, |s| s.shows(why) && s.at_rest())?;
                client.settled()?.expect_layout_ok()?;
                client.screenshot(&format!("{}-{name}", viewport.name))?;
            }
        }
        Ok(())
    });
}
