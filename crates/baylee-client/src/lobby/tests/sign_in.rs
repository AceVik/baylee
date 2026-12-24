//! The front door, and the text entry it is made of: the controls the form draws, the keyboard that fills them, and the address a launch remembers from the last sign-in that actually worked. The caret is here because this form is where the client draws its own text boxes — it is a node standing between two runs rather than a measured offset, so the row it sits in is the screen — and with it the selection fill, ⇧Tab and the arrows, the password bullets, the eye that lifts them and the blink `reduce_motion` holds still. The builder's own fields are exercised beside the builder; nothing here knows about decks, tables or a seat.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;
use crate::shellkit::look::TAVERN;

use super::super::front::{CommunityKind, FrontCard, FrontShade, Panel};

#[test]
fn gateway_probe_keeps_the_community_buttons_alive() {
    let mut app = headless();
    sized(&mut app, 1440.0);
    to_gateway_face(&mut app);
    app.update();
    let discord = Press::Front(FrontPress::OpenCommunityDialog(CommunityKind::Discord));
    let button = |app: &mut App| {
        let world = app.world_mut();
        world
            .query::<(Entity, &Press)>()
            .iter(world)
            .find_map(|(entity, press)| (*press == discord).then_some(entity))
            .expect("Discord control")
    };
    let before = button(&mut app);
    let before_root = roots(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let gateway = state.gateway.clone();
        state.probes.insert(gateway, Probe::Silent);
    }
    app.update();
    assert_ne!(
        before_root,
        roots(&mut app),
        "the gateway page was repainted"
    );
    assert_eq!(before, button(&mut app));
}

#[test]
fn the_sign_in_screen_builds_with_its_controls() {
    let mut app = headless();
    // A desktop window tall enough for the full colophon (WP1).
    sized(&mut app, 1920.0);
    app.update();
    assert_eq!(roots(&mut app).len(), 1, "exactly one tree");
    let found = presses(&mut app);
    for wanted in [
        Press::Shared(SharedPress::Focus(Field::Username)),
        Press::Shared(SharedPress::Focus(Field::Password)),
        Press::Front(FrontPress::Submit),
        Press::Front(FrontPress::ToggleRegistering),
        Press::Front(FrontPress::LeaveGateway),
    ] {
        assert!(found.contains(&wanted), "{wanted:?} missing from {found:?}");
    }
    for registering in [Field::DisplayName, Field::PasswordAgain] {
        assert!(
            !found.contains(&Press::Shared(SharedPress::Focus(registering))),
            "{registering:?} is only asked for when registering"
        );
    }
    // Play offline is in the text row under every face (WP1); the address
    // is the gateway picker's alone.
    assert!(found.contains(&Press::Front(FrontPress::PlayOffline)));
    assert!(
        !found.contains(&Press::Front(FrontPress::AddGateway)),
        "the address is on the other face of the card"
    );
    let drawn = labels(&mut app);
    let said = |phrase: Phrase| {
        drawn
            .iter()
            .filter(|l| l.as_str() == phrase.text(Lang::En))
            .count()
    };
    assert_eq!(
        said(Phrase::Continue),
        0,
        "the action names sign-in directly"
    );
    assert_eq!(said(Phrase::SignIn), 1, "the submit names its action");
    assert!(
        drawn
            .iter()
            .any(|l| l == super::super::front::FAN_CONTENT_NOTICE),
        "the policy's notice stands under the form"
    );
    assert!(
        drawn
            .iter()
            .any(|l| l == Phrase::ScryfallCredit.text(Lang::En)),
        "and Scryfall's attribution (#325)"
    );
}

#[test]
fn creating_an_account_asks_for_the_password_twice_and_names_itself_once() {
    let mut app = headless();
    press(&mut app, Press::Front(FrontPress::ToggleRegistering));
    settle(&mut app);
    let found = presses(&mut app);
    for wanted in [
        Field::Username,
        Field::DisplayName,
        Field::Password,
        Field::PasswordAgain,
    ] {
        assert!(
            found.contains(&Press::Shared(SharedPress::Focus(wanted))),
            "{wanted:?} missing"
        );
    }
    let drawn = labels(&mut app);
    let said = |text: &str| drawn.iter().filter(|l| l.as_str() == text).count();
    // The face's title and its primary (WP1: `‹ Back · Create account`).
    assert_eq!(said(Phrase::CreateAccount.text(Lang::En)), 2);
    assert_eq!(said(Phrase::Continue.text(Lang::En)), 0);
    assert_eq!(said(Phrase::PasswordAgain.text(Lang::En)), 1);
}

/// A refusal the gateway sends stands on the form, where the player is: its
/// own sentence, labelled as the gateway's, and the face it refused kept.
#[test]
fn a_gateways_refusal_stands_on_the_form() {
    let mut app = headless();
    press(&mut app, Press::Front(FrontPress::ToggleRegistering));
    settle(&mut app);
    let said = gateway_error(
        Lang::En,
        &answer(403, r#"{"error":"no new accounts today"}"#),
    );
    app.world()
        .resource::<Mailbox>()
        .0
        .lock()
        .expect("mailbox")
        .push(Reply::Event(LobbyEvent::Failed(said)));
    settle(&mut app);
    let drawn = labels(&mut app);
    assert!(
        drawn.iter().any(|l| {
            l.starts_with(Phrase::RefusalOther.text(Lang::En))
                && l.contains("no new accounts today")
        }),
        "{drawn:?}"
    );
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.face(),
        baylee_client_core::lobby::Face::Create,
        "the form it refused stays up"
    );
}

#[test]
fn the_primary_action_submits_and_the_secondary_opens_the_other_form() {
    fn lit(app: &mut App) -> Vec<(String, Press)> {
        let mut tabs = app
            .world_mut()
            .query_filtered::<(&Press, &Children), With<super::super::front::AccountSubmit>>();
        tabs.iter(app.world())
            .map(|(press, children)| {
                // The kit's button: the hit wrapper holds the press, its
                // face the label.
                let mut waiting: std::collections::VecDeque<Entity> = children.iter().collect();
                let mut label = String::new();
                while let Some(node) = waiting.pop_front() {
                    if let Some(text) = app.world().get::<Text>(node) {
                        label = text.0.clone();
                        break;
                    }
                    if let Some(kids) = app.world().get::<Children>(node) {
                        waiting.extend(kids.iter());
                    }
                }
                (label, *press)
            })
            .collect()
    }
    let mut app = headless();
    assert_eq!(
        lit(&mut app),
        [(
            Phrase::SignIn.text(Lang::En).to_string(),
            Press::Front(FrontPress::Submit)
        )]
    );
    press(&mut app, Press::Front(FrontPress::ToggleRegistering));
    settle(&mut app);
    assert_eq!(
        lit(&mut app),
        [(
            Phrase::CreateAccount.text(Lang::En).to_string(),
            Press::Front(FrontPress::Submit)
        )],
        "registration is now the primary submission action"
    );
}

/// #270, AGPL §13: the front door says where the source is, under the Fan
/// Content notice and on a phone too. It is the address the gateway it
/// points at gave in `/info`, else this build's own repository.
#[test]
fn the_front_door_says_where_the_source_is() {
    let fork = "https://git.example/fork/baylee";
    let says = |drawn: &[String], _width: f32, address: &str| {
        drawn.contains(&Phrase::SourceCode.fill(Lang::En, &[address]))
    };
    let open_about = |app: &mut App, _width: f32| {
        app.world_mut().resource_mut::<LobbyState>().about_open = true;
        app.update();
    };
    for width in [1400.0, 390.0] {
        let mut app = headless();
        sized(&mut app, width);
        to_gateway_face(&mut app);
        open_about(&mut app, width);
        let drawn = labels(&mut app);
        assert!(
            says(&drawn, width, baylee_build::REPOSITORY),
            "{width} px, no gateway has answered: {drawn:?}"
        );

        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            let gateway = state.gateway.clone();
            state.probes.insert(
                gateway,
                Probe::Known(baylee_client_core::lobby::gateway_info::GatewayInfo {
                    name: None,
                    version: String::new(),
                    protocol_version: baylee_protocol::PROTOCOL_VERSION,
                    view_version: baylee_view::VIEW_VERSION,
                    source: Some(fork.to_string()),
                    terms: None,
                    impressum: None,
                    games_running: None,
                    rooms_waiting: None,
                    players_online: None,
                }),
            );
        }
        app.update();
        let drawn = labels(&mut app);
        assert!(says(&drawn, width, fork), "{width} px: {drawn:?}");
        assert!(
            !says(&drawn, width, baylee_build::REPOSITORY),
            "{width} px: the gateway's own address, not this build's"
        );
    }
}

/// #299: the source line opens the address it names and carries it as a QR
/// code, on a screen a phone could be held up to. An address that fails the
/// client's own check at the door stays text, with no link and no code,
/// whatever the gateway sent: the check on the way in is not the only one.
#[test]
fn the_source_line_is_a_link_and_a_code_only_for_a_plain_address() {
    use super::super::front::CommunityKind;
    let links = |app: &mut App| {
        presses(app)
            .into_iter()
            .filter(|press| {
                matches!(
                    *press,
                    Press::Front(
                        FrontPress::OpenSource
                            | FrontPress::OpenCommunityDialog(CommunityKind::GitHub)
                    )
                )
            })
            .count()
    };
    for width in [1400.0, 390.0] {
        let mut app = headless();
        app.init_resource::<Assets<Image>>();
        sized(&mut app, width);
        to_gateway_face(&mut app);
        app.update();
        assert!(
            links(&mut app) >= 1,
            "{width} px: the GitHub pill or the colophon's line"
        );
        let code = app.world().resource::<LobbyState>().source_code.clone();
        assert_eq!(
            code.map(|code| code.url).as_deref(),
            Some(baylee_build::REPOSITORY)
        );

        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            let gateway = state.gateway.clone();
            // Past the check on the way in, as a gateway's answer never is.
            state.probes.insert(
                gateway,
                Probe::Known(baylee_client_core::lobby::gateway_info::GatewayInfo {
                    name: None,
                    version: String::new(),
                    protocol_version: baylee_protocol::PROTOCOL_VERSION,
                    view_version: baylee_view::VIEW_VERSION,
                    source: Some("javascript:alert(1)".to_string()),
                    terms: None,
                    impressum: None,
                    games_running: None,
                    rooms_waiting: None,
                    players_online: None,
                }),
            );
        }
        app.update();
        assert_eq!(
            links(&mut app),
            0,
            "{width} px: a hostile address is a link"
        );
        assert!(
            app.world().resource::<LobbyState>().source_code.is_none(),
            "{width} px: a hostile address was drawn as a code"
        );
        let discord = presses(&mut app)
            .into_iter()
            .filter(|press| {
                *press == Press::Front(FrontPress::OpenCommunityDialog(CommunityKind::Discord))
            })
            .count();
        assert_eq!(
            discord, 1,
            "{width} px: the Discord pill stands in the community row whatever the gateway says"
        );
    }
}

/// The gateway operator's legal notice (Impressum): the About sheet offers
/// a link to it when the gateway's `/info` names one, and the press opens
/// exactly that address. Nothing opens when the gateway names none, has not
/// answered, or (planted past the check on the way in, as a gateway's
/// answer never is) names an address that would show one host and open
/// another.
#[test]
fn the_about_sheet_links_the_gateways_impressum_only_when_it_is_a_plain_https_address() {
    use super::super::source::address_of;
    let impressum_probe = |impressum: Option<&str>| {
        Probe::Known(baylee_client_core::lobby::gateway_info::GatewayInfo {
            name: None,
            version: String::new(),
            protocol_version: baylee_protocol::PROTOCOL_VERSION,
            view_version: baylee_view::VIEW_VERSION,
            source: None,
            terms: None,
            impressum: impressum.map(str::to_string),
            games_running: None,
            rooms_waiting: None,
            players_online: None,
        })
    };
    let count = |app: &mut App| {
        presses(app)
            .into_iter()
            .filter(|press| *press == Press::Front(FrontPress::OpenImpressum))
            .count()
    };
    let mut app = headless();
    sized(&mut app, 390.0);
    to_gateway_face(&mut app);
    app.world_mut().resource_mut::<LobbyState>().about_open = true;
    app.update();
    // No gateway has answered: no link, and a press would open nothing.
    assert_eq!(count(&mut app), 0, "no answer yet");
    let state = app.world().resource::<LobbyState>();
    assert_eq!(address_of(FrontPress::OpenImpressum, state), None);

    for (planted, offered) in [
        (None, None),
        (
            Some("https://example.org/impressum"),
            Some("https://example.org/impressum"),
        ),
        (Some("https://a@b.example/"), None),
        (Some("http://example.org/impressum"), None),
        (Some("javascript:alert(1)"), None),
        (Some("https://example.org/\u{202E}x"), None),
    ] {
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            let gateway = state.gateway.clone();
            state.probes.insert(gateway, impressum_probe(planted));
        }
        app.update();
        assert_eq!(
            count(&mut app),
            usize::from(offered.is_some()),
            "{planted:?}: the About sheet's link"
        );
        let state = app.world().resource::<LobbyState>();
        assert_eq!(
            address_of(FrontPress::OpenImpressum, state).as_deref(),
            offered,
            "{planted:?}: what a press opens"
        );
    }
}

/// The community row offers `WhatsApp`, Discord, GitHub, and baylee.app pills;
/// clicking any pill opens its QR-Code modal dialog with details and a
/// browser action button.
#[test]
fn the_corner_tiles_stand_in_their_corners_and_open_what_they_show() {
    use super::super::front::CommunityKind;
    let mut app = headless();
    app.init_resource::<Assets<Image>>();
    sized(&mut app, 1920.0);
    to_gateway_face(&mut app);
    app.update();
    let found = presses(&mut app);
    for kind in [
        CommunityKind::WhatsApp,
        CommunityKind::Discord,
        CommunityKind::GitHub,
        CommunityKind::Website,
    ] {
        assert!(
            found.contains(&Press::Front(FrontPress::OpenCommunityDialog(kind))),
            "{kind:?} pill missing from community row"
        );
    }
    press(
        &mut app,
        Press::Front(FrontPress::OpenCommunityDialog(CommunityKind::Discord)),
    );
    assert_eq!(
        app.world().resource::<LobbyState>().community_dialog,
        Some(CommunityKind::Discord)
    );
    let modal_presses = presses(&mut app);
    assert!(modal_presses.contains(&Press::Front(FrontPress::OpenDiscord)));
    assert!(modal_presses.contains(&Press::Front(FrontPress::CloseCommunityDialog)));
    press(&mut app, Press::Front(FrontPress::CloseCommunityDialog));
    assert_eq!(app.world().resource::<LobbyState>().community_dialog, None);
}

/// The Discord tile glows a second in every round, and between pulses
/// nothing is written; `reduce_motion` keeps it dark.
#[test]
fn the_discord_tile_beckons_now_and_then_and_never_under_reduce_motion() {
    use super::super::front::door::{
        BECKON_AT, BECKON_PERIOD, BECKON_PULSE, Beckon, beckon, beckon_strength,
    };
    assert!(
        beckon_strength(0.0, false).abs() < f32::EPSILON,
        "dark at first"
    );
    assert!(beckon_strength(BECKON_AT - 0.1, false).abs() < f32::EPSILON);
    assert!(
        beckon_strength(BECKON_AT + BECKON_PULSE / 2.0, false) > 0.99,
        "lit mid-pulse"
    );
    assert!(beckon_strength(BECKON_AT + BECKON_PULSE + 0.1, false).abs() < f32::EPSILON);
    assert!(
        beckon_strength(BECKON_PERIOD + BECKON_AT + 0.5, false) > 0.9,
        "and again a round later"
    );
    assert!(
        (20.0..=30.0).contains(&BECKON_PERIOD) && (BECKON_PULSE - 1.0).abs() < 0.3,
        "every 20 to 30 s, about a second"
    );
    for since in [0.0, BECKON_AT + 0.5, BECKON_PERIOD + BECKON_AT + 0.5] {
        assert!(
            beckon_strength(since, true).abs() < f32::EPSILON,
            "{since}: reduce_motion"
        );
    }

    // The system: frames of a quarter second, and the shadow's change tick.
    let run = |still: bool| {
        let mut app = App::new();
        app.add_plugins(bevy::time::TimePlugin);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(250),
        ));
        let mut prefs = crate::prefs::Prefs::default();
        prefs.edit().reduce_motion = still;
        app.insert_resource(prefs);
        app.add_systems(Update, beckon);
        let tile = app
            .world_mut()
            .spawn((Beckon::default(), BoxShadow(vec![ShadowStyle::default()])))
            .id();
        app.update();
        let mut ticks = Vec::new();
        for _ in 0..40 {
            app.update();
            let shadow = app.world().entity(tile);
            let changed = shadow
                .get_change_ticks::<BoxShadow>()
                .expect("a shadow")
                .changed;
            let alpha = shadow.get::<BoxShadow>().expect("a shadow").0[0]
                .color
                .alpha();
            ticks.push((changed, alpha));
        }
        ticks
    };
    let lively = run(false);
    // 10 s of frames: dark, a pulse about 4–5 s in, dark again.
    let lit: Vec<usize> = (0..lively.len()).filter(|&i| lively[i].1 > 0.0).collect();
    assert!(
        !lit.is_empty() && lit.len() <= 5,
        "one short pulse: {lit:?}"
    );
    let rest = lit.last().copied().unwrap_or_default() + 2;
    for pair in lively[rest..].windows(2) {
        assert_eq!(pair[0].0, pair[1].0, "a write at rest between pulses");
    }
    for pair in lively[..lit[0].saturating_sub(1)].windows(2) {
        assert_eq!(pair[0].0, pair[1].0, "a write at rest before the pulse");
    }
    let still = run(true);
    assert!(
        still.iter().all(|(_, alpha)| *alpha == 0.0),
        "reduce_motion glows"
    );
    for pair in still.windows(2) {
        assert_eq!(pair[0].0, pair[1].0, "reduce_motion writes");
    }
}

#[test]
fn the_gateway_form_builds_with_its_controls_and_none_of_the_account_s() {
    let mut app = headless();
    // A desktop window tall enough for the full colophon (WP1).
    sized(&mut app, 1920.0);
    app.update();
    to_gateway_face(&mut app);
    assert_eq!(roots(&mut app).len(), 1, "exactly one tree");
    let found = presses(&mut app);
    for wanted in [
        Press::Shared(SharedPress::Focus(Field::Gateway)),
        Press::Front(FrontPress::AddGateway),
        // The header controls: what the gear used to hide (A6, WP1).
        Press::Settings(SettingsPress::OpenSettings),
        Press::Front(FrontPress::About(true)),
    ] {
        assert!(found.contains(&wanted), "{wanted:?} missing from {found:?}");
    }
    for elsewhere in [
        Press::Front(FrontPress::Submit),
        Press::Shared(SharedPress::Focus(Field::Username)),
        Press::Front(FrontPress::LeaveGateway),
    ] {
        assert!(
            !found.contains(&elsewhere),
            "{elsewhere:?} is on the other face of the card"
        );
    }
    let drawn = labels(&mut app);
    assert!(
        drawn.iter().any(|l| l == baylee_build::VERSION),
        "the version is on this face too"
    );
    assert!(
        drawn
            .iter()
            .any(|l| l == super::super::front::FAN_CONTENT_NOTICE)
    );
    assert!(
        drawn
            .iter()
            .any(|l| l == Phrase::ScryfallCredit.text(Lang::En)),
        "Scryfall's attribution is on this face too (#325)"
    );
}

/// The card header controls and login actions (WP1, A6): the languages by
/// their own names, the music, Settings, and About on every face, plus Play
/// offline on the sign-in face — no gear to open first.
#[test]
fn the_text_row_offers_the_languages_and_the_way_to_every_setting() {
    let mut app = headless();
    for face in ["sign in", "gateways"] {
        let found = presses(&mut app);
        let drawn = labels(&mut app);
        for offered in Lang::ALL {
            assert!(
                found.contains(&Press::Shared(SharedPress::PickLang(offered))),
                "{face}"
            );
            assert!(
                drawn.iter().any(|l| l == offered.name()),
                "each language by its own name: {offered:?}"
            );
        }
        for wanted in [
            Press::Settings(SettingsPress::OpenSettings),
            Press::Front(FrontPress::About(true)),
            Press::Shared(SharedPress::ToggleMusic),
        ] {
            assert!(found.contains(&wanted), "{face}: {wanted:?} missing");
        }
        if face == "sign in" {
            assert!(
                found.contains(&Press::Front(FrontPress::PlayOffline)),
                "{face}: PlayOffline missing"
            );
        }
        to_gateway_face(&mut app);
    }
    // A language picked applies at once.
    press(&mut app, Press::Shared(SharedPress::PickLang(Lang::De)));
    assert_eq!(app.world().resource::<LobbyState>().lobby.lang(), Lang::De);
}

/// About (N4-8) opens over the door with the full notice, the licence and
/// the third-party licences; Esc closes it and nothing else.
#[test]
fn about_holds_every_colophon_sentence_and_esc_closes_it() {
    let mut app = headless();
    press(&mut app, Press::Front(FrontPress::About(true)));
    let drawn = labels(&mut app);
    for wanted in [
        super::super::front::FAN_CONTENT_NOTICE,
        Phrase::ScryfallCredit.text(Lang::En),
        Phrase::AboutLicence.text(Lang::En),
        Phrase::AboutFonts.text(Lang::En),
        Phrase::AboutCrates.text(Lang::En),
    ] {
        assert!(drawn.iter().any(|l| l == wanted), "{wanted} missing");
    }
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(pressed(KeyCode::Escape, Key::Escape));
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert!(!state.about_open);
    assert!(
        state.lobby.gateway_chosen(),
        "still at the gateway it was at"
    );
}

#[test]
fn typing_reaches_the_form() {
    let mut app = headless();
    for ch in ['h', 'i'] {
        app.world_mut()
            .resource_mut::<Messages<KeyboardInput>>()
            .write(typed(ch));
    }
    app.update();
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .field(Field::Username),
        "hi"
    );
}

/// The point of the whole exercise: a correction made in the middle of what
/// was typed, which an append-only field could not do at all.
#[test]
fn the_caret_moves_and_typing_lands_where_it_is() {
    let mut app = headless();
    {
        let mut messages = app.world_mut().resource_mut::<Messages<KeyboardInput>>();
        for ch in ['a', 'b'] {
            messages.write(typed(ch));
        }
        messages.write(pressed(KeyCode::Home, Key::Home));
        messages.write(typed('x'));
    }
    app.update();
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .field(Field::Username),
        "xab"
    );
}

/// Shift and an arrow select, and the next character replaces the run.
#[test]
fn shift_and_an_arrow_select_what_the_next_key_replaces() {
    let mut app = headless();
    {
        let mut messages = app.world_mut().resource_mut::<Messages<KeyboardInput>>();
        for ch in ['a', 'b', 'c'] {
            messages.write(typed(ch));
        }
    }
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::ShiftLeft);
    {
        let mut messages = app.world_mut().resource_mut::<Messages<KeyboardInput>>();
        messages.write(pressed(KeyCode::ArrowLeft, Key::ArrowLeft));
        messages.write(pressed(KeyCode::ArrowLeft, Key::ArrowLeft));
    }
    app.update();
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .buffer(Field::Username)
            .selection(),
        Some(1..3)
    );
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::ShiftLeft);
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(typed('z'));
    app.update();
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .field(Field::Username),
        "az"
    );
}

/// ⇧Tab walks the face backwards (WP1: the kit's walker over its
/// `TabOrder`): back from the username is the face's `‹`, and the caret
/// parks there, so a letter typed goes nowhere.
#[test]
fn shift_tab_moves_the_focus_back_a_stop() {
    let mut app = headless();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::ShiftLeft);
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(pressed(KeyCode::Tab, Key::Tab));
    app.update();
    app.update();
    let report = app
        .world()
        .resource::<crate::shellkit::focus::FocusReport>()
        .stop;
    assert_eq!(report.map(|s| s.id), Some("back"), "back from the username");
    assert!(app.world().resource::<LobbyState>().lobby.caret_parked());
}

/// The caret is a node in the row of runs, so it is drawn between exactly the
/// letters it stands between — no glyph measuring anywhere.
#[test]
fn the_caret_is_drawn_between_the_letters_it_stands_between() {
    let mut app = headless();
    {
        let mut messages = app.world_mut().resource_mut::<Messages<KeyboardInput>>();
        for ch in ['a', 'b'] {
            messages.write(typed(ch));
        }
        messages.write(pressed(KeyCode::ArrowLeft, Key::ArrowLeft));
    }
    app.update();
    assert_eq!(drawn_field(&mut app, Field::Username), ["a", "|", "b"]);
    let mut carets = app.world_mut().query::<&Caret>();
    assert_eq!(
        carets.iter(app.world()).count(),
        1,
        "one field has the caret, so one bar is drawn"
    );
}

/// A selected run is a run with a fill behind it, and the caret is drawn at
/// the end the player is holding.
#[test]
fn a_selection_is_a_run_with_a_fill_behind_it() {
    let mut app = headless();
    {
        let mut messages = app.world_mut().resource_mut::<Messages<KeyboardInput>>();
        for ch in ['a', 'b'] {
            messages.write(typed(ch));
        }
        messages.write(pressed(KeyCode::Home, Key::Home));
    }
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::ShiftLeft);
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(pressed(KeyCode::ArrowRight, Key::ArrowRight));
    app.update();
    assert_eq!(
        drawn_field(&mut app, Field::Username),
        ["a", "|", "b"],
        "shift and right selects the a and leaves the caret past it"
    );
    assert_eq!(
        fills(&mut app),
        1,
        "exactly the selected run carries the fill"
    );
}

/// A password is drawn as bullets, and the field still holds the letters —
/// which is what lets the caret be an offset into the text and not into what
/// is on screen.
#[test]
fn a_password_is_drawn_as_bullets_and_an_address_is_not() {
    let mut app = headless();
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .focus_on(Field::Password);
    {
        let mut messages = app.world_mut().resource_mut::<Messages<KeyboardInput>>();
        for ch in ['p', 'w'] {
            messages.write(typed(ch));
        }
    }
    app.update();
    assert_eq!(
        drawn_field(&mut app, Field::Password),
        ["\u{2022}\u{2022}", "|"]
    );
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .field(Field::Password),
        "pw",
        "the bullets are drawn, never stored"
    );
}

/// The blink is a phase of how long the caret has stood still, so nothing has
/// to be kept in step with it — and `reduce_motion` stops it dead.
#[test]
fn the_caret_blinks_unless_it_was_asked_to_hold_still() {
    assert!(caret_lit(0.0, false), "solid the moment it moves");
    assert!(caret_lit(0.4, false));
    assert!(!caret_lit(0.6, false), "dark through the second half");
    assert!(caret_lit(1.1, false), "and lit again on the next round");
    assert!(caret_lit(0.6, true), "reduce_motion is a promise it holds");
}

/// A field nobody is typing into shows no selection either.
///
/// The fill and the ring are the same accent saying the same thing, so a
/// selection left standing in a field the caret has walked out of put that
/// claim in two boxes at once. Found by looking at the screen.
#[test]
fn a_field_without_the_caret_shows_no_selection() {
    let mut app = headless();
    {
        let mut messages = app.world_mut().resource_mut::<Messages<KeyboardInput>>();
        for ch in ['a', 'b'] {
            messages.write(typed(ch));
        }
        messages.write(pressed(KeyCode::Home, Key::Home));
    }
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::ShiftLeft);
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(pressed(KeyCode::ArrowRight, Key::ArrowRight));
    app.update();
    assert_eq!(fills(&mut app), 1, "the premise: a selection was made");
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::ShiftLeft);
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(pressed(KeyCode::Tab, Key::Tab));
    app.update();
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.focus(),
        Field::Password,
        "the caret left the field"
    );
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .buffer(Field::Username)
            .selection()
            .is_some(),
        "and the selection is still in the buffer, undrawn"
    );
    assert_eq!(fills(&mut app), 0, "nothing is drawn selected any more");
}

/// The eye beside a password shows what is being typed, and covers it again.
#[test]
fn the_eye_shows_the_password_and_the_bullets_come_back() {
    let mut app = headless();
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .focus_on(Field::Password);
    {
        let mut messages = app.world_mut().resource_mut::<Messages<KeyboardInput>>();
        for ch in ['p', 'w'] {
            messages.write(typed(ch));
        }
    }
    app.update();
    assert!(
        presses(&mut app).contains(&Press::Shared(SharedPress::Reveal(Field::Password))),
        "a password box carries an eye"
    );
    assert!(
        !presses(&mut app).contains(&Press::Shared(SharedPress::Reveal(Field::Username))),
        "and a box that is not masked does not"
    );
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .toggle_reveal(Field::Password);
    app.update();
    assert_eq!(drawn_field(&mut app, Field::Password), ["pw", "|"]);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .toggle_reveal(Field::Password);
    app.update();
    assert_eq!(
        drawn_field(&mut app, Field::Password),
        ["\u{2022}\u{2022}", "|"]
    );
}

/// The address is filled in from the settings and the caret starts on the
/// password, because that is the only thing still missing.
///
/// Through `from_settings` rather than `new`, which reads the defaults under
/// this crate's tests on purpose — the point of the split.
#[test]
fn the_sign_in_box_opens_on_the_name_that_used_it_last() {
    let blank = LobbyState::from_settings(crate::settings::ClientSettings::default());
    assert_eq!(blank.lobby.field(Field::Username), "");
    assert_eq!(
        blank.lobby.focus(),
        Field::Gateway,
        "the gateway form is the one on screen at launch"
    );

    let known = LobbyState::from_settings(crate::settings::ClientSettings {
        last_username: "Alice.B".to_string(),
        ..crate::settings::ClientSettings::default()
    });
    assert_eq!(known.lobby.field(Field::Username), "Alice.B");
    assert_eq!(
        known.lobby.focus(),
        Field::Gateway,
        "the gateway form is the one on screen at launch"
    );
}

/// The remembered name outlives the choice of gateway, which is the only
/// way the sign-in form is ever reached.
#[test]
fn choosing_a_gateway_keeps_the_name_that_used_it_last() {
    let mut known = LobbyState::from_settings(crate::settings::ClientSettings {
        last_username: "Alice.B".to_string(),
        gateways: vec!["https://one.example".into()],
        ..crate::settings::ClientSettings::default()
    });
    assert!(known.select_gateway(0));
    assert_eq!(known.lobby.field(Field::Username), "Alice.B");
    assert_eq!(known.lobby.focus(), Field::Password);

    known.leave_gateway();
    assert!(!known.gateway_selected);
    assert_eq!(known.lobby.focus(), Field::Gateway);
    assert!(known.select_gateway(0));
    assert_eq!(
        known.lobby.field(Field::Username),
        "Alice.B",
        "and a round trip through the gateway form"
    );
}

/// And it is written down by the sign-in that worked, not by the attempt:
/// the username the gateway answered, even when an address was typed, as a
/// player from before usernames does until the end of 2026 (#269).
#[test]
fn only_a_sign_in_that_worked_is_worth_remembering() {
    let mut app = headless();
    app.insert_resource(crate::settings::ClientSettings::default());
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state
            .lobby
            .set_field(Field::Username, "player@example.invalid");
    }

    // A refusal leaves the stored address alone: it may well be the typo.
    app.world()
        .resource::<Mailbox>()
        .0
        .lock()
        .expect("mailbox")
        .push(Reply::Event(LobbyEvent::Failed(
            "invalid credentials".to_string(),
        )));
    app.update();
    let settings = app.world().resource::<crate::settings::ClientSettings>();
    assert_eq!(
        settings.last_username, "",
        "a refused attempt says nothing about the address"
    );
    assert_eq!(
        settings.gateway_uses,
        baylee_client_core::lobby::gateway_use::GatewayUses::default(),
        "and is no use of the gateway"
    );

    app.world()
        .resource::<Mailbox>()
        .0
        .lock()
        .expect("mailbox")
        .push(Reply::Event(LobbyEvent::LoggedIn {
            token: "tok".to_string(),
            username: Some("Alice.B".to_string()),
        }));
    app.update();
    let gateway = app.world().resource::<LobbyState>().gateway.clone();
    let settings = app.world().resource::<crate::settings::ClientSettings>();
    assert_eq!(
        settings.last_username, "Alice.B",
        "the name, not the address it was reached by"
    );
    assert_eq!(
        settings.gateway_uses.of(&gateway).count,
        1,
        "the sign-in that worked is a use of its gateway, kept with the address"
    );
}

#[test]
fn issue_187_no_account_request_without_an_explicit_gateway() {
    let mut app = headless();
    let mut state = LobbyState::from_settings(crate::settings::ClientSettings {
        gateways: vec!["https://one.example".into(), "https://two.example/".into()],
        ..default()
    });
    state
        .lobby
        .set_field(Field::Username, "review@example.invalid");
    state
        .lobby
        .set_field(Field::Password, "temporary-test-password");
    assert!(!state.gateway_selected);
    assert!(state.lobby.submit().is_none());
    app.world_mut().insert_resource(state);
    app.update();
    assert!(!presses(&mut app).contains(&Press::Front(FrontPress::Submit)));
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        assert!(state.select_gateway(1));
        assert_eq!(state.gateway, "https://two.example");
        assert!(state.lobby.field(Field::Password).is_empty());
        state
            .lobby
            .set_field(Field::Username, "review@example.invalid");
        state
            .lobby
            .set_field(Field::Password, "temporary-test-password");
        assert!(state.lobby.submit().is_some());
        state.lobby.apply(LobbyEvent::Failed("test".into()));
    }
    app.update();
    assert!(presses(&mut app).contains(&Press::Front(FrontPress::Submit)));
    // An old registration reply cannot enable this gateway's registration.
    app.world()
        .resource::<Mailbox>()
        .0
        .lock()
        .unwrap()
        .push(Reply::Remote(
            0,
            Box::new(Reply::Registration {
                registration: Registration::Open,
                art_cache: false,
                submitted_decks: false,
                guests: false,
                central: false,
                guests_only: false,
            }),
        ));
    app.update();
    assert!(
        !app.world()
            .resource::<LobbyState>()
            .lobby
            .registration_enabled()
    );
}

#[test]
fn issue_187_saved_gateways_round_trip_without_selecting_one() {
    let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
    for url in ["https://example.test/", "https://example.test"] {
        state.lobby.set_field(Field::Gateway, url);
        let asked = state.check_gateway().expect("an address");
        state.gateway_answered(asked, Probe::Older);
    }
    assert_eq!(state.gateways, ["https://example.test"]);
    assert!(!state.gateway_selected, "saving is not selecting");
    let settings = crate::settings::ClientSettings {
        gateways: state.gateways.clone(),
        ..default()
    };
    let json = serde_json::to_string(&settings).unwrap();
    let restored = LobbyState::from_settings(serde_json::from_str(&json).unwrap());
    // The same addresses, in the order a launch draws them: the saved uses'
    // (`GatewayUses::order`; by address where none was used), not the order
    // they were saved in.
    let mut drawn = state.gateways.clone();
    settings.gateway_uses.order(&mut drawn);
    assert_eq!(restored.gateways, drawn);
    assert!(!restored.gateway_selected);
}

#[test]
fn issue_187_sign_out_ignores_late_account_responses() {
    let mut app = headless();
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::LoggedIn {
            token: "first-account".into(),
            username: None,
        });
    app.update();
    let epoch = app.world().resource::<LobbyState>().gateway_epoch;
    sign_out_from_the_header(&mut app);
    app.world()
        .resource::<Mailbox>()
        .0
        .lock()
        .unwrap()
        .push(Reply::Remote(
            epoch,
            Box::new(Reply::Event(LobbyEvent::LoggedIn {
                token: "stale-account".into(),
                username: None,
            })),
        ));
    app.update();
    assert!(app.world().resource::<LobbyState>().lobby.token().is_none());
}

#[test]
fn deeply_nested_button_contents_still_activate_their_button() {
    let mut app = headless();
    let button = app
        .world_mut()
        .spawn(Press::Front(FrontPress::PlayOffline))
        .id();
    let mut leaf = button;
    for _ in 0..12 {
        let child = app.world_mut().spawn_empty().id();
        app.world_mut().entity_mut(leaf).add_child(child);
        leaf = child;
    }
    tap(&mut app, leaf);
    app.update();
    assert!(app.world().resource::<LobbyState>().offline.is_some());
}

/// A gateway answering `/info` as this client's own build would.
fn gateway_info(name: Option<&str>, version: &str, view: u32) -> Probe {
    Probe::Known(baylee_client_core::lobby::gateway_info::GatewayInfo {
        name: name.map(str::to_string),
        version: version.to_string(),
        protocol_version: baylee_protocol::PROTOCOL_VERSION,
        view_version: view,
        source: None,
        terms: None,
        impressum: None,
        players_online: None,
        games_running: None,
        rooms_waiting: None,
    })
}

#[test]
fn an_address_is_saved_only_once_a_gateway_answers_there() {
    let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
    state
        .lobby
        .set_field(Field::Gateway, "https://typo.example/");
    let asked = state.check_gateway().expect("an address");
    assert_eq!(asked, "https://typo.example");
    assert!(
        state.gateways.is_empty(),
        "nothing is saved before the answer"
    );

    assert!(!state.gateway_answered("https://other.example".into(), Probe::Older));
    assert_eq!(
        state.adding.as_deref(),
        Some("https://typo.example"),
        "an answer about another address settles nothing"
    );

    assert!(!state.gateway_answered(asked, Probe::Silent));
    assert!(state.gateways.is_empty());
    assert_eq!(state.adding, None);
    assert_eq!(state.lobby.tone(), Tone::Refusal);
    assert!(state.lobby.status().contains("https://typo.example"));
    assert_eq!(
        state.lobby.field(Field::Gateway),
        "https://typo.example/",
        "what was typed stays, to be corrected"
    );

    // An incompatible gateway is still a gateway: saved, and drawn with its
    // warning.
    let asked = state.check_gateway().expect("an address");
    let newer = gateway_info(None, "9.9.9", baylee_view::VIEW_VERSION + 1);
    assert!(state.gateway_answered(asked, newer));
    assert_eq!(state.gateways, ["https://typo.example"]);
    assert!(state.lobby.field(Field::Gateway).is_empty());
    assert_eq!(state.lobby.tone(), Tone::Note);
}

#[test]
fn the_save_button_waits_for_the_answer_the_mailbox_brings() {
    let mut app = headless();
    to_gateway_face(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.set_field(Field::Gateway, "https://new.example");
        state.check_gateway().expect("an address");
    }
    app.update();
    assert!(
        !presses(&mut app).contains(&Press::Front(FrontPress::AddGateway)),
        "no second question while one is out"
    );
    app.world()
        .resource::<Mailbox>()
        .0
        .lock()
        .unwrap()
        .push(Reply::Gateway {
            url: "https://new.example".into(),
            probe: gateway_info(Some("New Hall"), "0.1.0", baylee_view::VIEW_VERSION),
        });
    app.update();
    assert_eq!(
        app.world().resource::<LobbyState>().gateways,
        ["https://new.example"]
    );
    let pressable = presses(&mut app);
    assert!(pressable.contains(&Press::Front(FrontPress::AddGateway)));
    assert!(pressable.contains(&Press::Front(FrontPress::SelectGateway(0))));
    let drawn = labels(&mut app);
    assert!(drawn.iter().any(|l| l == "New Hall"), "the name leads");
    assert!(
        drawn.iter().any(|l| l == "https://new.example"),
        "and the address stays in sight under it"
    );
}

#[test]
fn enter_in_the_gateway_address_saves_it_and_signs_nothing_in() {
    let mut app = headless();
    to_gateway_face(&mut app);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .set_field(Field::Gateway, "https://new.example");
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.focus(),
        Field::Gateway,
        "the premise: the caret is in the address"
    );
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(pressed(KeyCode::Enter, Key::Enter));
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert_eq!(
        state.adding.as_deref(),
        Some("https://new.example"),
        "the address is asked about, as the Save button would"
    );
    assert_ne!(
        state.lobby.tone(),
        Tone::Refusal,
        "and no sign-in was tried: {:?}",
        state.lobby.status()
    );
    assert_eq!(
        app.world_mut().resource_mut::<LobbyState>().check_gateway(),
        None,
        "and a second Enter asks nothing while the first answer is owed"
    );
}

#[test]
fn empty_sign_in_and_gateway_add_focus_the_missing_field() {
    let mut app = headless();
    sized(&mut app, 1400.0);
    app.update();
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .park_caret();
    press(&mut app, Press::Front(FrontPress::Submit));
    {
        let state = app.world().resource::<LobbyState>();
        assert_eq!(state.lobby.focus(), Field::Username);
        assert!(state.lobby.typing_here());
    }

    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.set_field(Field::Username, "alice");
        state.lobby.park_caret();
    }
    press(&mut app, Press::Front(FrontPress::Submit));
    {
        let state = app.world().resource::<LobbyState>();
        assert_eq!(state.lobby.focus(), Field::Password);
        assert!(state.lobby.typing_here());
    }

    to_gateway_face(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.set_field(Field::Gateway, "");
        state.lobby.park_caret();
    }
    press(&mut app, Press::Front(FrontPress::AddGateway));
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.lobby.focus(), Field::Gateway);
    assert!(state.lobby.typing_here());
}

#[test]
fn a_gateway_whose_games_would_not_open_is_marked_and_says_why() {
    let mut app = headless();
    to_gateway_face(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.gateways = vec![
            "https://newer.example".into(),
            "https://same.example".into(),
            "https://older.example".into(),
            "https://silent.example".into(),
        ];
        let newer = gateway_info(None, "9.9.9+build.7", baylee_view::VIEW_VERSION + 1);
        let same = gateway_info(None, "0.1.0", baylee_view::VIEW_VERSION);
        state.probes.insert("https://newer.example".into(), newer);
        state.probes.insert("https://same.example".into(), same);
        state
            .probes
            .insert("https://older.example".into(), Probe::Older);
        state
            .probes
            .insert("https://silent.example".into(), Probe::Silent);
    }
    app.update();
    // Incompatible and offline sections start folded by default; unfolding
    // them reveals their rows and version marks.
    for group in [
        baylee_client_core::lobby::gateway_list::GatewayGroup::Incompatible,
        baylee_client_core::lobby::gateway_list::GatewayGroup::Offline,
    ] {
        press(
            &mut app,
            Press::Front(FrontPress::ToggleGatewayGroup(group)),
        );
    }
    app.update();
    let mut query = app.world_mut().query::<(&Text, &TextColor)>();
    let inks: Vec<(String, Color)> = query
        .iter(app.world())
        .map(|(text, colour)| (text.0.clone(), colour.0))
        .collect();
    let ink = |label: &str| inks.iter().find(|(text, _)| text == label).map(|i| i.1);
    // The row says the release alone; the build is in its hint.
    assert_eq!(ink("v9.9.9"), Some(palette::DANGER));
    assert_eq!(ink("v0.1.0"), Some(TAVERN.ready));
    assert_eq!(ink("v?"), Some(palette::ACTIVE));

    let mut hints = app
        .world_mut()
        .query::<(Entity, &super::super::hint::HoverHint)>();
    let said: Vec<(Entity, String)> = hints
        .iter(app.world())
        .map(|(entity, hint)| (entity, hint.0.clone()))
        .collect();
    assert!(
        said.iter().any(|(_, s)| s == "9.9.9+build.7"),
        "the version in full is one point away: {said:?}"
    );
    let dots = |phrase: Phrase| {
        said.iter()
            .filter(|(_, s)| s == phrase.text(Lang::En))
            .count()
    };
    assert_eq!(dots(Phrase::GatewayAnswering), 3, "newer, same and older");
    assert!(
        dots(Phrase::GatewayNotAnswering) >= 1,
        "the silent one's dot"
    );

    // The marks are the cells the warning glyph stands in.
    let mut glyphs = app.world_mut().query::<(&Text, &ChildOf)>();
    let cells: Vec<Entity> = glyphs
        .iter(app.world())
        .filter(|(text, _)| text.0 == super::super::gateway::WARNING_GLYPH.to_string())
        .map(|(_, parent)| parent.parent())
        .collect();
    let marks: Vec<(Entity, String)> = said
        .iter()
        .filter(|(entity, _)| cells.contains(entity))
        .cloned()
        .collect();
    assert_eq!(
        marks.len(),
        2,
        "the newer and the older are marked; the compatible one is not, and the silent one \
         says so with its dot alone: {marks:?}"
    );
    let newer = (baylee_view::VIEW_VERSION + 1).to_string();
    let (mark, _) = marks
        .iter()
        .find(|(_, said)| said.contains(&newer))
        .expect("the mismatch names the gateway's view version");

    // Pointing at the mark draws its sentence; leaving takes it away. The
    // sentence is the label the pointing added, not any label holding the
    // number: the build line holds the commit id, and an id that happens to
    // hold the same two digits failed "no label says it" with the hint gone.
    let before = labels(&mut app);
    let hit = bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None);
    app.world_mut()
        .write_message(aimed(*mark, crate::test_pointer::Over { hit: hit.clone() }));
    app.update();
    let sentence = labels(&mut app)
        .into_iter()
        .find(|l| l.contains(&newer) && !before.contains(l))
        .expect("pointing at the mark drew a sentence naming the version");
    app.world_mut()
        .write_message(aimed(*mark, crate::test_pointer::Out { hit }));
    app.update();
    assert!(!labels(&mut app).contains(&sentence), "{sentence:?} stayed");
}

/// Each front door panel standing, with its scale across and whether it is
/// drawn in front, in the order the panels are named.
fn card_poses(app: &mut App) -> Vec<(Panel, f32, i32)> {
    let mut cards = app
        .world_mut()
        .query::<(&FrontCard, &bevy::ui::UiTransform, &ZIndex)>();
    let mut found: Vec<(Panel, f32, i32)> = cards
        .iter(app.world())
        .map(|(card, pose, z)| (card.0, pose.scale.x, z.0))
        .collect();
    found.sort_by_key(|(panel, ..)| *panel as u8);
    found
}

/// How opaque the first text reading `label` is drawn on `panel`.
fn ink_on(app: &mut App, panel: Panel, label: &str) -> Option<f32> {
    let card = {
        let mut cards = app.world_mut().query::<(Entity, &FrontCard)>();
        cards
            .iter(app.world())
            .find(|(_, card)| card.0 == panel)
            .map(|(entity, _)| entity)?
    };
    let world = app.world();
    let mut waiting = vec![card];
    while let Some(node) = waiting.pop() {
        if let (Some(text), Some(ink)) = (world.get::<Text>(node), world.get::<TextColor>(node))
            && text.0 == label
        {
            return Some(ink.0.alpha());
        }
        if let Some(children) = world.get::<Children>(node) {
            waiting.extend(children.iter());
        }
    }
    None
}

/// A tenth of the passage through the cavity per frame, about a fifth of the
/// panels' own film and of the carousel.
fn frames_of_a_fifth(app: &mut App) {
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(100),
    ));
}

/// Runs `frames` frames.
fn run(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
    }
}

/// Runs frames until the front door stands still, and says how many it took.
fn frames_to_land(app: &mut App) -> usize {
    for frame in 1..=10 {
        app.update();
        if card_poses(app).len() == 1 {
            return frame;
        }
    }
    panic!("still moving after ten frames: {:?}", card_poses(app));
}

#[test]
#[allow(clippy::too_many_lines)] // one journey, in and back out
fn choosing_a_gateway_goes_into_it_and_back_comes_out_the_same_way() {
    let mut app = headless();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.gateways = vec!["https://hall.example".into()];
        let hall = gateway_info(Some("Hall"), "0.1.0", baylee_view::VIEW_VERSION);
        state.probes.insert("https://hall.example".into(), hall);
    }
    to_gateway_face(&mut app);
    assert_eq!(
        card_poses(&mut app),
        [(Panel::Gateway, 1.0, 1)],
        "a panel at rest carries no pose"
    );

    frames_of_a_fifth(&mut app);
    assert!(
        app.world_mut()
            .resource_mut::<LobbyState>()
            .select_gateway(0)
    );
    // The passage through the cavity (#295) takes a second, ten of these
    // frames; the rim brightens for the first two, and the panels move from
    // the third.
    run(&mut app, 3);
    let poses = card_poses(&mut app);
    let [
        (Panel::Gateway, list, list_z),
        (Panel::SignIn, form, form_z),
    ] = poses[..]
    else {
        panic!("both panels stand while it moves: {poses:?}");
    };
    assert!(list > 1.0, "the list grows towards the viewer: {list}");
    assert!(
        (0.9..1.0).contains(&form),
        "the form comes up out of the distance: {form}"
    );
    assert!(list_z > form_z, "the list passes in front of the form");
    let continuing = Phrase::SignIn.text(Lang::En);
    assert_eq!(
        ink_on(&mut app, Panel::SignIn, continuing),
        Some(0.0),
        "the form is not in sight yet"
    );
    let choosing = Phrase::ChooseGateway.text(Lang::En);
    let fading = ink_on(&mut app, Panel::Gateway, choosing).expect("the list's title");
    assert!(
        fading > 0.0 && fading < 1.0,
        "the list is on its way out: {fading}"
    );

    // Pressed while it moves, neither panel answers.
    press(&mut app, Press::Front(FrontPress::About(true)));
    assert!(!app.world().resource::<LobbyState>().about_open);

    let landed = frames_to_land(&mut app);
    assert!(landed <= 7, "landed in {landed} more frames");
    assert_eq!(card_poses(&mut app), [(Panel::SignIn, 1.0, 1)]);
    let found = presses(&mut app);
    assert!(
        found.contains(&Press::Front(FrontPress::Submit))
            && found.contains(&Press::Front(FrontPress::LeaveGateway))
    );
    assert!(!found.contains(&Press::Front(FrontPress::AddGateway)));
    assert_eq!(
        ink_on(&mut app, Panel::SignIn, continuing),
        Some(1.0),
        "and whole once it stands"
    );
    assert!(
        labels(&mut app).iter().any(|l| l == "Hall"),
        "the account form is titled with its gateway"
    );

    // Back is the same film the other way: the list comes back from past
    // the viewer, in front, and the form sinks away behind it.
    app.world_mut().resource_mut::<LobbyState>().leave_gateway();
    // Back takes 0.8 s over the same curves: the far gate leaves first.
    run(&mut app, 3);
    let poses = card_poses(&mut app);
    let [
        (Panel::Gateway, list, list_z),
        (Panel::SignIn, form, form_z),
    ] = poses[..]
    else {
        panic!("both panels stand on the way back: {poses:?}");
    };
    assert!(list > 1.4, "the list starts where going in left it: {list}");
    assert!(form < 1.0 && list_z > form_z);
    app.update();
    let (_, before, _) = card_poses(&mut app)[0];

    // Asked in again half-way back, it turns round from where it is rather
    // than starting over.
    assert!(
        app.world_mut()
            .resource_mut::<LobbyState>()
            .select_gateway(0)
    );
    app.update();
    let (_, after, _) = card_poses(&mut app)[0];
    assert!(
        after > before,
        "the list goes on growing from {before} and not from 1: {after}"
    );
    let landed = frames_to_land(&mut app);
    assert!(
        landed <= 4,
        "and has only what it came back to go: {landed}"
    );
    assert_eq!(card_poses(&mut app), [(Panel::SignIn, 1.0, 1)]);

    app.world_mut().resource_mut::<LobbyState>().leave_gateway();
    frames_to_land(&mut app);
    assert_eq!(card_poses(&mut app), [(Panel::Gateway, 1.0, 1)]);
    assert!(presses(&mut app).contains(&Press::Front(FrontPress::AddGateway)));
}

#[test]
fn the_tabs_turn_the_form_round_with_both_sides_in_sight() {
    let mut app = headless();
    frames_of_a_fifth(&mut app);
    press(&mut app, Press::Front(FrontPress::ToggleRegistering));
    app.update();
    let poses = card_poses(&mut app);
    let [(Panel::SignIn, leaving, _), (Panel::Create, coming, _)] = poses[..] else {
        panic!("both sides stand while it turns: {poses:?}");
    };
    assert!(
        leaving > 0.0 && leaving < 1.0 && coming > 0.0 && coming < 1.0,
        "each foreshortened as it turns: {poses:?}"
    );
    // Nothing fades on a carousel: the side turning away is darkened, not
    // thinned.
    let continuing = Phrase::Username.text(Lang::En);
    assert_eq!(ink_on(&mut app, Panel::SignIn, continuing), Some(1.0));
    assert_eq!(ink_on(&mut app, Panel::Create, continuing), Some(1.0));
    let mut shades = app
        .world_mut()
        .query_filtered::<&BackgroundColor, With<FrontShade>>();
    let dark: Vec<f32> = shades.iter(app.world()).map(|s| s.0.alpha()).collect();
    assert!(
        dark.iter().filter(|a| **a > 0.0).count() == 2,
        "both sides are turned away from the light by some amount: {dark:?}"
    );

    frames_to_land(&mut app);
    assert_eq!(card_poses(&mut app), [(Panel::Create, 1.0, 1)]);
    assert!(presses(&mut app).contains(&Press::Shared(SharedPress::Focus(Field::PasswordAgain))));
}

#[test]
fn under_reduce_motion_the_front_door_changes_panel_at_once() {
    let mut app = headless();
    app.world_mut().resource_mut::<LobbyState>().gateways = vec!["https://hall.example".into()];
    to_gateway_face(&mut app);
    app.world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .reduce_motion = true;
    app.update();
    assert!(
        app.world_mut()
            .resource_mut::<LobbyState>()
            .select_gateway(0)
    );
    app.update();
    assert!(presses(&mut app).contains(&Press::Front(FrontPress::Submit)));
    assert_eq!(
        card_poses(&mut app),
        [(Panel::SignIn, 1.0, 1)],
        "and nothing moved on the way"
    );
    // As the gateway's answer would.
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .set_registration(Registration::Open);
    app.update();
    press(&mut app, Press::Front(FrontPress::ToggleRegistering));
    app.update();
    assert_eq!(card_poses(&mut app), [(Panel::Create, 1.0, 1)]);
}

#[test]
fn a_saved_gateway_leaves_the_list_only_once_the_player_says_so() {
    let mut app = headless();
    app.insert_resource(crate::settings::ClientSettings::default());
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.gateways = vec!["https://a.example".into(), "https://b.example".into()];
        state.uses.record("https://b.example");
    }
    to_gateway_face(&mut app);
    assert_eq!(
        app.world().resource::<LobbyState>().gateways,
        ["https://b.example", "https://a.example"],
        "the used one is drawn first"
    );
    let found = presses(&mut app);
    assert!(
        found.contains(&Press::Front(FrontPress::ForgetGateway(0)))
            && found.contains(&Press::Front(FrontPress::ForgetGateway(1)))
    );

    press(&mut app, Press::Front(FrontPress::ForgetGateway(0)));
    assert!(
        labels(&mut app)
            .iter()
            .any(|l| l.contains("https://b.example")),
        "the question names the gateway"
    );
    press(&mut app, Press::Shared(SharedPress::CancelDestructive));
    assert_eq!(app.world().resource::<LobbyState>().gateways.len(), 2);

    press(&mut app, Press::Front(FrontPress::ForgetGateway(0)));
    press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
    assert_eq!(
        app.world().resource::<LobbyState>().gateways,
        ["https://a.example"]
    );
    let settings = app.world().resource::<crate::settings::ClientSettings>();
    assert_eq!(
        settings.gateways,
        ["https://a.example"],
        "and it stays gone"
    );
    assert_eq!(
        settings.gateway_uses.of("https://b.example").count,
        0,
        "with what this device knew about it"
    );
}

/// Presses one key that has no text of its own, and lets it land.
fn key(app: &mut App, code: KeyCode, key: Key) {
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(pressed(code, key));
    app.update();
}

#[test]
fn the_arrows_walk_the_saved_gateways_and_enter_goes_into_one() {
    let mut app = headless();
    app.world_mut().resource_mut::<LobbyState>().gateways = vec![
        "https://a.example".into(),
        "https://b.example".into(),
        "https://c.example".into(),
    ];
    to_gateway_face(&mut app);
    let cursor = |app: &App| app.world().resource::<LobbyState>().gateway_cursor;
    key(&mut app, KeyCode::ArrowDown, Key::ArrowDown);
    assert_eq!(cursor(&app), Some(0), "down from nowhere is the first row");
    for _ in 0..3 {
        key(&mut app, KeyCode::ArrowDown, Key::ArrowDown);
    }
    assert_eq!(
        cursor(&app),
        Some(2),
        "and the last row is as far as it goes"
    );
    key(&mut app, KeyCode::ArrowUp, Key::ArrowUp);
    assert_eq!(cursor(&app), Some(1));

    let lit = {
        let mut rows = app.world_mut().query::<(&Press, &BorderColor)>();
        rows.iter(app.world())
            .filter(|(press, border)| {
                matches!(press, Press::Front(FrontPress::SelectGateway(_)))
                    && border.top == TAVERN.accent
            })
            .map(|(press, _)| *press)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        lit,
        [Press::Front(FrontPress::SelectGateway(1))],
        "the row the arrows are on"
    );

    key(&mut app, KeyCode::Enter, Key::Enter);
    let state = app.world().resource::<LobbyState>();
    assert!(state.lobby.gateway_chosen());
    assert_eq!(state.gateway, "https://b.example");

    settle(&mut app);
    key(&mut app, KeyCode::Escape, Key::Escape);
    assert!(
        !app.world().resource::<LobbyState>().lobby.gateway_chosen(),
        "Escape is the way back out"
    );
}

#[test]
fn a_long_list_of_gateways_scrolls_in_a_frame_that_keeps_its_height() {
    /// The scrollbars on screen, and the height of the frame the list
    /// stands in.
    fn framed(app: &mut App, count: usize) -> (usize, Option<Val>) {
        app.world_mut().resource_mut::<LobbyState>().gateways = (0..count)
            .map(|n| format!("https://gw{n}.example"))
            .collect();
        to_gateway_face(app);
        // The gateway list's bar; the page's own (shown only when the page
        // runs over) is not this list's.
        let bars = app
            .world_mut()
            .query_filtered::<&bevy::ui_widgets::Scrollbar, Without<super::super::scrollbars::OnlyWhenNeeded>>()
            .iter(app.world())
            .count();
        let list = app
            .world_mut()
            .query::<(Entity, &Scrollable)>()
            .iter(app.world())
            .find(|(_, s)| s.0 == List::Gateways)
            .map(|(entity, _)| entity)
            .expect("the gateway list");
        let world = app.world();
        let frame = world
            .get::<ChildOf>(list)
            .and_then(|host| world.get::<ChildOf>(host.parent()))
            .and_then(|frame| world.get::<Node>(frame.parent()))
            .map(|node| node.height);
        (bars, frame)
    }
    let mut app = headless();
    let (bars, _) = framed(&mut app, super::super::gateway::ROWS_IN_SIGHT);
    assert_eq!(bars, 0, "a list that fits does not scroll");
    let (bars, eight) = framed(&mut app, 8);
    assert_eq!(bars, 1);
    let (_, twelve) = framed(&mut app, 12);
    assert!(matches!(eight, Some(Val::Px(h)) if h > 0.0), "{eight:?}");
    assert_eq!(eight, twelve, "more gateways do not make the panel taller");

    // The row the arrows reach is scrolled into sight.
    let offset = |app: &mut App| {
        app.world_mut()
            .query::<(&Scrollable, &ScrollPosition)>()
            .iter(app.world())
            .find(|(s, _)| s.0 == List::Gateways)
            .map(|(_, at)| at.y)
            .expect("the gateway list")
    };
    assert!(offset(&mut app) <= 0.0);
    key(&mut app, KeyCode::ArrowUp, Key::ArrowUp);
    assert_eq!(
        app.world().resource::<LobbyState>().gateway_cursor,
        Some(11)
    );
    let bottom = offset(&mut app);
    assert!(bottom > 0.0, "the last row is brought into sight: {bottom}");
    for _ in 0..11 {
        key(&mut app, KeyCode::ArrowUp, Key::ArrowUp);
    }
    let top = offset(&mut app);
    assert!(top.abs() < 0.5, "and the first: {top}");
}

/// The gateway's mirror serves only a session (#273), so card art comes from
/// it only while signed in there, and the session goes with it; signed out,
/// or at a gateway without a mirror, art comes from Scryfall and the mirror
/// is shown nothing.
///
/// Through `art_source` rather than the system that applies it: the base is
/// process-wide, and a test that set it would move every other test's art.
#[test]
fn card_art_comes_from_the_mirror_only_while_signed_in_there() {
    let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
    state.gateway = "http://127.0.0.1:28766".to_string();
    state.art_cache = true;
    assert_eq!(art_source(&state), (None, None), "signed out: Scryfall");

    state.lobby.apply(LobbyEvent::LoggedIn {
        token: "tok".to_string(),
        username: None,
    });
    assert_eq!(
        art_source(&state),
        (Some("http://127.0.0.1:28766/art".to_string()), Some("tok"))
    );

    state.art_cache = false;
    assert_eq!(
        art_source(&state).0,
        None,
        "a gateway without a mirror leaves art with Scryfall"
    );

    state.art_cache = true;
    state.lobby.sign_out();
    assert_eq!(art_source(&state), (None, None), "and signing out ends it");
}

/// #270: card text is asked of the gateway the lobby is signed in to, with
/// its session, and of none while signed out, offline play included.
#[test]
fn card_text_is_asked_of_the_gateway_only_while_signed_in_there() {
    let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
    state.gateway = "http://127.0.0.1:28766".to_string();
    assert_eq!(text_source(&state), None, "signed out");

    state.lobby.apply(LobbyEvent::LoggedIn {
        token: "tok".to_string(),
        username: None,
    });
    assert_eq!(
        text_source(&state),
        Some(crate::cardtext::SignedIn {
            base: "http://127.0.0.1:28766".to_string(),
            token: "tok".to_string(),
        })
    );

    state.lobby.sign_out();
    assert_eq!(text_source(&state), None, "and signing out ends it");
}

/// And the system that hands it to the table does hand it over, and takes
/// it back at sign-out.
#[test]
fn the_table_is_told_where_card_text_comes_from() {
    use bevy::ecs::system::RunSystemOnce;
    let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
    state.gateway = "http://127.0.0.1:28766".to_string();
    state.lobby.apply(LobbyEvent::LoggedIn {
        token: "tok".to_string(),
        username: None,
    });
    let mut app = App::new();
    app.insert_resource(state)
        .init_resource::<crate::cardtext::TextGateway>();
    app.world_mut()
        .run_system_once(text_follows_the_session)
        .expect("runs");
    let told = |app: &App| {
        app.world()
            .resource::<crate::cardtext::TextGateway>()
            .0
            .clone()
    };
    assert_eq!(
        told(&app).map(|signed| signed.base),
        Some("http://127.0.0.1:28766".to_string())
    );

    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .sign_out();
    app.world_mut()
        .run_system_once(text_follows_the_session)
        .expect("runs");
    assert_eq!(told(&app), None, "signed out, the table asks no gateway");
}

/// The face's wide button is pressed by a pointer as well as by Enter:
/// a click on Sign in with both fields filled sends the sign-in (seen live
/// once as a click that did nothing; this pins the click itself).
#[test]
fn a_click_on_sign_in_sends_it() {
    let mut app = headless();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        super::super::central::enable(&mut state);
        state.lobby.set_field(Field::Username, "someone");
        state.lobby.set_field(Field::Password, "correct-horse-9");
    }
    app.update();
    assert!(!app.world().resource::<LobbyState>().lobby.busy());
    press(&mut app, Press::Front(FrontPress::Submit));
    assert!(
        app.world().resource::<LobbyState>().lobby.busy(),
        "the click sent the sign-in"
    );
}

/// With Central off a password has nowhere to go: however the form came to be
/// there, nothing is sent and the player is told.
#[test]
fn a_password_goes_nowhere_with_central_off() {
    let mut app = headless();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.central = None;
        state.lobby.set_field(Field::Username, "someone");
        state.lobby.set_field(Field::Password, "correct-horse-9");
    }
    app.update();
    press(&mut app, Press::Front(FrontPress::Submit));
    assert!(
        !app.world().resource::<LobbyState>().lobby.busy(),
        "nothing was sent to the gateway"
    );
}

#[test]
fn front_logo_casts_silhouette_shadows_and_warm_aura_without_box_or_layout_shift() {
    use super::super::front::door::{FrontLogoAura, FrontLogoFace, logo_face_color};
    use bevy::picking::hover::Hovered;

    let mut app = headless();
    app.world_mut()
        .insert_resource(crate::prefs::Prefs::default());
    app.world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .reduce_motion = true;
    sized(&mut app, 1920.0);
    app.update();

    let brand = press_target(
        &mut app,
        Press::Memorial(crate::lobby::memorial::MemorialPress::Open),
    );
    assert!(
        app.world()
            .get::<super::super::hint::HoverHint>(brand)
            .is_none(),
        "login Baylee emblem must not display a hover tooltip"
    );
    assert!(
        app.world()
            .get::<crate::shellkit::controls::Tooltip>(brand)
            .is_none(),
        "login Baylee emblem must not attach a floating tooltip"
    );
    assert_eq!(
        app.world().get::<BackgroundColor>(brand),
        Some(&BackgroundColor(Color::NONE)),
        "transparent emblem wrapper must have no rectangular fill"
    );
    assert!(
        app.world().get::<BoxShadow>(brand).is_none(),
        "transparent PNG wrapper must never wear a rectangular BoxShadow"
    );
    assert_eq!(
        app.world().get::<Node>(brand).unwrap().border,
        UiRect::DEFAULT,
        "transparent emblem wrapper must have zero border width"
    );
    assert_eq!(
        app.world().get::<BorderColor>(brand),
        Some(&BorderColor::DEFAULT),
        "transparent emblem wrapper must have transparent BorderColor"
    );
    assert!(
        app.world()
            .get::<crate::ambience::FeelBorder>(brand)
            .is_none(),
        "transparent emblem wrapper must have no hover border"
    );
    assert!(
        app.world().get::<crate::ambience::Feel>(brand).is_none(),
        "emblem uses warm ImageNode color lift instead of rectangular Feel ground"
    );

    let kids: Vec<Entity> = app.world().get::<Children>(brand).unwrap().to_vec();
    assert_eq!(
        kids.len(),
        5,
        "dark veil + 2 silhouettes + aura + crisp logo"
    );
    let aura = kids
        .iter()
        .copied()
        .find(|&e| app.world().get::<FrontLogoAura>(e).is_some())
        .expect("aura child");
    let crisp = kids
        .iter()
        .copied()
        .find(|&e| app.world().get::<FrontLogoFace>(e).is_some())
        .expect("crisp logo child");
    assert_eq!(
        app.world().get::<Visibility>(aura),
        Some(&Visibility::Hidden)
    );
    assert_eq!(
        app.world().get::<ImageNode>(crisp).unwrap().color,
        Color::WHITE
    );

    app.world_mut().entity_mut(brand).insert(Hovered(true));
    app.update();

    assert_eq!(
        app.world().get::<ImageNode>(crisp).unwrap().color,
        logo_face_color(1.0)
    );
    assert_eq!(
        app.world().get::<Visibility>(aura),
        Some(&Visibility::Inherited)
    );
    assert_eq!(
        app.world().get::<UiTransform>(brand).unwrap().scale,
        Vec2::ONE,
        "hovering the emblem must cause zero layout shift or scale jitter"
    );
}

#[test]
fn login_screen_cards_and_controls_carry_shellkit_elevation_shadows() {
    use crate::shellkit::surfaces::{elevation_card, elevation_control};

    let mut app = headless();
    sized(&mut app, 1920.0);
    app.update();

    let card_shadows = app
        .world_mut()
        .query_filtered::<&BoxShadow, With<super::super::front::FrontCard>>()
        .iter(app.world())
        .count();
    assert_eq!(card_shadows, 1);
    let card_shadow = app
        .world_mut()
        .query_filtered::<&BoxShadow, With<super::super::front::FrontCard>>()
        .iter(app.world())
        .next()
        .unwrap();
    assert_eq!(card_shadow, &elevation_card());

    let version = press_target(&mut app, Press::Front(FrontPress::OpenChangelog));
    assert_eq!(
        app.world().get::<BoxShadow>(version),
        Some(&elevation_control())
    );
    let info = press_target(&mut app, Press::Front(FrontPress::About(true)));
    assert_eq!(
        app.world().get::<BoxShadow>(info),
        Some(&elevation_control())
    );
}

#[test]
fn login_cards_mist_plates_and_confirm_modals_use_single_quad_cut_glass() {
    use crate::shellkit::role::Role;
    use bevy::ui::Gradient;

    let mut app = headless();
    app.world_mut().resource_mut::<LobbyState>().gateways = vec!["https://a.example".into()];
    sized(&mut app, 1920.0);
    app.update();

    let check_single_quad_glass = |world: &World,
                                   entity: Entity,
                                   min_alpha: f32,
                                   max_alpha: f32,
                                   label: &str| {
        assert_eq!(
            world.get::<BackgroundColor>(entity),
            Some(&BackgroundColor(Color::NONE)),
            "{label}: BackgroundColor must be Color::NONE to prevent Bevy 0.20 double-quad opacity stacking"
        );
        let grad = world
            .get::<BackgroundGradient>(entity)
            .unwrap_or_else(|| panic!("{label}: missing BackgroundGradient"));
        let Gradient::Linear(linear) = &grad.0[0] else {
            panic!("{label}: expected linear glass gradient");
        };
        assert_eq!(
            linear.stops.len(),
            3,
            "{label}: expected 3-stop cut-glass gradient"
        );
        for stop in &linear.stops {
            let a = stop.color.alpha();
            assert!(
                (min_alpha..=max_alpha).contains(&a),
                "{label}: stop alpha {a} outside {min_alpha}..={max_alpha}"
            );
        }
    };

    let sign_in_card = app
        .world_mut()
        .query_filtered::<Entity, With<super::super::front::FrontCard>>()
        .single(app.world())
        .expect("sign-in FrontCard");
    check_single_quad_glass(app.world(), sign_in_card, 0.88, 0.96, "sign-in FrontCard");

    let mist_plates: Vec<Entity> = app
        .world_mut()
        .query::<(Entity, &Role)>()
        .iter(app.world())
        .filter_map(|(e, r)| (*r == Role::Mist).then_some(e))
        .collect();
    assert!(
        mist_plates.len() >= 2,
        "expected tagline + bottom colophon mist plates"
    );
    for plate in mist_plates {
        check_single_quad_glass(app.world(), plate, 0.84, 0.96, "Role::Mist plate");
    }

    to_gateway_face(&mut app);
    let gateway_card = app
        .world_mut()
        .query_filtered::<Entity, With<super::super::front::FrontCard>>()
        .single(app.world())
        .expect("gateway FrontCard");
    check_single_quad_glass(app.world(), gateway_card, 0.88, 0.96, "gateway FrontCard");

    press(&mut app, Press::Front(FrontPress::ForgetGateway(0)));
    // The modal, not the first surface that swallows a press on its own
    // ground: the front door's closed menus carry that press too, and are
    // opaque. A confirmation is the one such surface standing in a scrim.
    let confirm_modal = app
        .world_mut()
        .query::<(Entity, &Press, &ChildOf)>()
        .iter(app.world())
        .find(|(_, press, parent)| {
            **press == Press::Shared(SharedPress::PickerNothing)
                && app
                    .world()
                    .get::<crate::shellkit::surfaces::ModalScrim>(parent.parent())
                    .is_some()
        })
        .map(|(entity, ..)| entity)
        .expect("a confirmation in its scrim");
    check_single_quad_glass(app.world(), confirm_modal, 0.88, 0.95, "confirm modal");
}

#[test]
fn front_field_prefix_icons_and_version_tag_exist_in_shipped_font_and_tint_on_focus() {
    use super::super::field::{FieldLeadIcon, LEAD_FOCUS_INK, LEAD_REST_INK, lead_glyph};
    use super::super::front::door::VERSION_TAG_GLYPH;

    let fa_bytes = include_bytes!("../../../assets/fonts/fa-solid-900.ttf");
    let font = swash::FontRef::from_index(fa_bytes, 0).expect("fa-solid-900.ttf");
    let cmap = font.charmap();
    for (name, ch) in [
        ("USER", lead_glyph::USER),
        ("ID_CARD", lead_glyph::ID_CARD),
        ("LOCK", lead_glyph::LOCK),
        ("KEY", lead_glyph::KEY),
        ("GLOBE", lead_glyph::GLOBE),
        ("SEARCH", lead_glyph::SEARCH),
        ("VERSION_TAG", VERSION_TAG_GLYPH),
    ] {
        assert_ne!(
            cmap.map(ch),
            0,
            "{name} ({}) missing from shipped fa-solid-900.ttf",
            ch as u32
        );
    }

    let lead_of = |app: &mut App, field: Field| -> (String, Color) {
        let mut boxes = app.world_mut().query::<(&Press, &Children)>();
        let kids: Vec<Entity> = boxes
            .iter(app.world())
            .find(|(p, _)| **p == Press::Shared(SharedPress::Focus(field)))
            .expect("field box")
            .1
            .to_vec();
        let slot = kids
            .into_iter()
            .find(|&e| app.world().get::<FieldLeadIcon>(e).is_some())
            .expect("FieldLeadIcon inside field box");
        let glyph_entity = app.world().get::<Children>(slot).unwrap()[0];
        let text = app.world().get::<Text>(glyph_entity).unwrap().0.clone();
        let color = app.world().get::<TextColor>(glyph_entity).unwrap().0;
        (text, color)
    };

    let mut app = headless();
    sized(&mut app, 1920.0);
    app.update();

    let (u_glyph, u_ink) = lead_of(&mut app, Field::Username);
    let (p_glyph, p_ink) = lead_of(&mut app, Field::Password);
    assert_eq!(u_glyph, lead_glyph::USER.to_string());
    assert_eq!(p_glyph, lead_glyph::LOCK.to_string());
    assert_eq!(u_ink, LEAD_FOCUS_INK, "focused Username icon warms up");
    assert_eq!(p_ink, LEAD_REST_INK, "unfocused Password icon stays muted");

    press(&mut app, Press::Front(FrontPress::ToggleRegistering));
    settle(&mut app);
    assert_eq!(
        lead_of(&mut app, Field::DisplayName).0,
        lead_glyph::ID_CARD.to_string()
    );
    assert_eq!(
        lead_of(&mut app, Field::PasswordAgain).0,
        lead_glyph::LOCK.to_string()
    );

    app.world_mut().resource_mut::<LobbyState>().gateways = vec!["https://a.example".into()];
    to_gateway_face(&mut app);
    assert_eq!(
        lead_of(&mut app, Field::Gateway).0,
        lead_glyph::GLOBE.to_string()
    );
    assert_eq!(
        lead_of(&mut app, Field::GatewaySearch).0,
        lead_glyph::SEARCH.to_string()
    );

    let version = press_target(&mut app, Press::Front(FrontPress::OpenChangelog));
    let ver_kids: Vec<Entity> = app.world().get::<Children>(version).unwrap().to_vec();
    assert_eq!(
        app.world().get::<Text>(ver_kids[0]).unwrap().0,
        VERSION_TAG_GLYPH.to_string(),
        "version pill leads with release-tag icon"
    );
    assert_eq!(
        app.world().get::<Text>(ver_kids[1]).unwrap().0,
        baylee_build::VERSION
    );
    assert!(
        super::super::front::FAN_CONTENT_NOTICE.starts_with("Baylee is unofficial Fan Content"),
        "bottom Fan Content notice capitalizes Baylee"
    );
}

#[test]
fn colophon_renders_hover_underlined_hyperlinks_and_always_opens_on_click() {
    use super::super::front::links::{HyperlinkFace, HyperlinkPart, SpanRole};
    use super::super::source::{
        ExternalLink, FAN_CONTENT_POLICY_URL, SCRYFALL_URL, take_opened_urls_for_test,
    };
    use bevy::picking::hover::PickingInteraction;

    let mut app = headless();
    sized(&mut app, 1920.0);
    app.update();

    // 1. Bottom colophon under the Sign-In form links both Fan Content Policy and Scryfall.
    let front_presses = presses(&mut app);
    assert!(
        front_presses.contains(&Press::Front(FrontPress::OpenExternal(
            ExternalLink::FanContentPolicy
        ))),
        "bottom colophon must link Fan Content Policy"
    );
    assert!(
        front_presses.contains(&Press::Front(FrontPress::OpenExternal(
            ExternalLink::Scryfall
        ))),
        "bottom colophon must link Scryfall"
    );

    // Every hyperlink icon node holds strictly a single codepoint (no Thin Space
    // `U+2009` in `fa-solid-900.ttf`, which caused a `.notdef` `☒` tofu box), and
    // every hyperlink label starts NOT underlined (`UnderlineColor::NONE`) and
    // reveals its underline on hover.
    let mut part_q = app
        .world_mut()
        .query::<(Entity, &HyperlinkPart, &Text, Option<&UnderlineColor>)>();
    let mut first_label = None;
    for (e, part, text, ul) in part_q.iter(app.world()) {
        assert!(
            !text.0.contains('\u{2009}'),
            "no U+2009 Thin Space in hyperlink text: {:?}",
            text.0
        );
        match part.role {
            SpanRole::Icon => assert_eq!(
                text.0.chars().count(),
                1,
                "Font Awesome icon node must hold a single glyph: {:?}",
                text.0
            ),
            SpanRole::Label => {
                let ul_col = ul.expect("label carries UnderlineColor").0;
                assert_eq!(
                    ul_col.alpha(),
                    0.0,
                    "hyperlink must not be underlined at rest"
                );
                first_label.get_or_insert(e);
            }
        }
    }
    let label_entity = first_label.expect("at least one hyperlink label on front door");
    let face_entity = app
        .world()
        .get::<ChildOf>(label_entity)
        .expect("label inside HyperlinkFace")
        .parent();
    assert!(app.world().get::<HyperlinkFace>(face_entity).is_some());
    let hit_entity = app
        .world()
        .get::<ChildOf>(face_entity)
        .map_or(face_entity, ChildOf::parent);
    *app.world_mut()
        .get_mut::<PickingInteraction>(hit_entity)
        .unwrap() = PickingInteraction::Hovered;
    app.world_mut()
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(32),
        ));
    for _ in 0..5 {
        app.update();
    }
    let hovered_ul = app.world().get::<UnderlineColor>(label_entity).unwrap().0;
    assert!(
        hovered_ul.alpha() > 0.5,
        "hovering a hyperlink must reveal its underline, got {hovered_ul:?}"
    );

    // Clicking front-door colophon links while Username holds focus opens them immediately.
    let _ = take_opened_urls_for_test(&app);
    press(
        &mut app,
        Press::Front(FrontPress::OpenExternal(ExternalLink::FanContentPolicy)),
    );
    press(
        &mut app,
        Press::Front(FrontPress::OpenExternal(ExternalLink::Scryfall)),
    );
    let opened_front = take_opened_urls_for_test(&app);
    assert!(
        opened_front.contains(&FAN_CONTENT_POLICY_URL.to_string())
            && opened_front.contains(&SCRYFALL_URL.to_string()),
        "front-door colophon links must always open on click, got {opened_front:?}"
    );
}

#[test]
fn submit_button_carries_leading_icon_and_stationary_click_pulse() {
    let mut app = headless();
    sized(&mut app, 1920.0);
    app.update();

    let mut submit_q = app
        .world_mut()
        .query_filtered::<&Children, With<super::super::front::AccountSubmit>>();
    let submit_kids: Vec<Entity> = submit_q.single(app.world()).unwrap().to_vec();
    let submit_face = submit_kids[0];
    assert_eq!(
        app.world()
            .get::<crate::ambience::Feel>(submit_face)
            .unwrap()
            .lift,
        0.0,
        "Submit button must never change size on press/hover"
    );
    assert!(
        app.world()
            .get::<crate::ambience::ClickPulse>(submit_face)
            .is_some(),
        "Submit button must carry stationary ClickPulse"
    );
}

#[test]
fn about_dialog_renders_structured_hyperlinks_and_always_opens_on_click() {
    use super::super::front::about::full_build_line;
    use super::super::source::{ExternalLink, take_opened_urls_for_test};

    let mut app = headless();
    sized(&mut app, 1920.0);
    app.update();

    press(&mut app, Press::Front(FrontPress::About(true)));
    let about_labels = labels(&mut app);
    assert!(
        about_labels.contains(&full_build_line()),
        "About dialog must show full build identification at the bottom"
    );
    assert!(
        !about_labels
            .iter()
            .any(|l| l == Phrase::SheetClose.text(Lang::En)),
        "old bottom Close button footer was removed in favour of top-right ×"
    );
    let about_presses = presses(&mut app);
    for expected in [
        ExternalLink::FanContentPolicy,
        ExternalLink::Scryfall,
        ExternalLink::AgplLicence,
        ExternalLink::Bevy,
        ExternalLink::Rav1d,
        ExternalLink::OpaqueKe,
        ExternalLink::ElevenLabs,
    ] {
        assert!(
            about_presses.contains(&Press::Front(FrontPress::OpenExternal(expected))),
            "About dialog missing hyperlink for {expected:?}"
        );
    }
    let _ = take_opened_urls_for_test(&app);
    press(
        &mut app,
        Press::Front(FrontPress::OpenExternal(ExternalLink::Bevy)),
    );
    press(
        &mut app,
        Press::Front(FrontPress::OpenExternal(ExternalLink::AgplLicence)),
    );
    let opened_about = take_opened_urls_for_test(&app);
    assert!(
        opened_about.contains(&ExternalLink::Bevy.url().to_string())
            && opened_about.contains(&ExternalLink::AgplLicence.url().to_string()),
        "About dialog hyperlinks must open even while state.about_open modal guard is active, got {opened_about:?}"
    );
}

#[test]
fn login_in_progress_replaces_inner_form_and_buttons_with_connection_and_queue_view() {
    use super::super::front::progress::{AuthDemo, AuthProgressMemory, AuthProgressRoot};

    let mut app = headless();
    sized(&mut app, 1920.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        super::super::central::enable(&mut state);
        state.lobby.set_field(Field::Username, "viktor_test");
        state.lobby.set_field(Field::Password, "correct-horse-9");
    }
    app.update();

    // Before login: SignIn submit + secondary buttons exist; AuthProgressRoot is absent.
    assert!(presses(&mut app).contains(&Press::Front(FrontPress::Submit)));
    assert!(presses(&mut app).contains(&Press::Front(FrontPress::PlayOffline)));
    assert_eq!(
        app.world_mut()
            .query::<&AuthProgressRoot>()
            .iter(app.world())
            .count(),
        0
    );

    // Submit login: inner form fields & buttons disappear on the same frame,
    // replaced inside FrontCard by AuthProgressRoot while outer community pills remain intact.
    press(&mut app, Press::Front(FrontPress::Submit));
    assert!(!presses(&mut app).contains(&Press::Front(FrontPress::Submit)));
    assert!(!presses(&mut app).contains(&Press::Front(FrontPress::PlayOffline)));
    assert!(
        presses(&mut app).contains(&Press::Front(FrontPress::OpenCommunityDialog(
            super::super::front::CommunityKind::Discord
        ))),
        "outer community buttons stay visible below the glass card"
    );
    assert_eq!(
        app.world_mut()
            .query::<&AuthProgressRoot>()
            .iter(app.world())
            .count(),
        1
    );
    let connecting_labels = labels(&mut app);
    assert!(
        connecting_labels.contains(&"viktor_test".to_string()),
        "AuthProgress displays the signing-in account badge"
    );
    assert!(
        connecting_labels.contains(&Phrase::AuthStepConnect.text(Lang::En).to_string()),
        "AuthProgress displays the 3-step connection strip"
    );

    // Step through all four AuthDemo stages (Connecting, Authenticating, Queued,
    // OpeningSession) and verify each renders its distinct phase copy cleanly.
    for (demo, expected_phrase) in [
        (AuthDemo::Connecting, Phrase::AuthDescConnecting),
        (AuthDemo::Authenticating, Phrase::AuthDescAuthenticating),
        (AuthDemo::OpeningSession, Phrase::AuthDescOpeningSession),
    ] {
        app.world_mut().resource_mut::<AuthProgressMemory>().demo = Some(demo);
        app.update();
        let stage_labels = labels(&mut app);
        assert!(
            stage_labels.contains(&expected_phrase.text(Lang::En).to_string()),
            "{demo:?} missing expected copy: {stage_labels:?}"
        );
    }

    // Step into the login queue state and verify queue position & estimate render.
    app.world_mut().resource_mut::<AuthProgressMemory>().demo = Some(AuthDemo::Queued {
        position: Some(4),
        estimated_seconds: Some(15),
    });
    app.update();
    let queued_labels = labels(&mut app);
    assert!(
        queued_labels.contains(&Phrase::AuthQueueBanner.fill(Lang::En, &["4"])),
        "Queued state shows queue position: {queued_labels:?}"
    );
    assert!(
        queued_labels.contains(&Phrase::AuthQueueEstimate.fill(Lang::En, &["15"])),
        "Queued state shows estimated wait time: {queued_labels:?}"
    );
}

#[test]
fn front_door_controls_carry_click_pulse_and_dialogs_mount_animated_modal_surfaces() {
    let mut app = headless();
    sized(&mut app, 1920.0);
    app.update();

    // Every front-door button using ClickPulse (Submit, Offline, Community pills,
    // Donate card, etc.) should be present and interactive without requiring scale motion.
    let pulses = app
        .world_mut()
        .query::<&crate::ambience::ClickPulse>()
        .iter(app.world())
        .count();
    assert!(
        pulses >= 5,
        "expected front-door buttons to carry ClickPulse, found only {pulses}"
    );

    // Opening About, Community, and Donate dialogs each mount a ModalScrim + ModalKey + ModalSurface.
    for (name, action, close) in [
        (
            "About",
            Press::Front(FrontPress::About(true)),
            Press::Front(FrontPress::About(false)),
        ),
        (
            "Community",
            Press::Front(FrontPress::OpenCommunityDialog(
                super::super::front::CommunityKind::Discord,
            )),
            Press::Front(FrontPress::CloseCommunityDialog),
        ),
        (
            "Donate",
            Press::Front(FrontPress::Donate),
            Press::Front(FrontPress::CloseDonate),
        ),
    ] {
        press(&mut app, action);
        let scrim_count = app
            .world_mut()
            .query_filtered::<&crate::shellkit::surfaces::ModalKey, With<crate::shellkit::surfaces::ModalScrim>>()
            .iter(app.world())
            .count();
        let surface_count = app
            .world_mut()
            .query::<&crate::shellkit::surfaces::ModalSurface>()
            .iter(app.world())
            .count();
        assert_eq!(
            scrim_count, 1,
            "{name} dialog should mount a keyed ModalScrim"
        );
        assert_eq!(
            surface_count, 1,
            "{name} dialog should mount an animated ModalSurface"
        );
        press(&mut app, close);
    }
}
