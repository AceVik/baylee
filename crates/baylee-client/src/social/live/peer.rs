//! One client: a process of its own with a config folder of its own, driven
//! by lines of JSON ([`super::client`] writes them).
//!
//! It is the client's own code from the sign-in to the disk: the lobby's
//! account worker and admission, the chat's driver, its vault, its bridge to
//! Baylee Central and its socket to the gateway. Only what draws is absent.
use crate::lobby::{LobbyState, live};
use crate::social::{ChatUi, SocialHost, driver, table_context, vault_access::Access};
use baylee_client_core::social::{ChatTab, Conversation, Intent, LineKind, LineState, Social};
use bevy::prelude::*;
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::sync::mpsc;
use std::time::Duration;

/// Marks a peer's answers among whatever else its process prints.
pub(super) const ANSWER: &str = "@peer ";

/// Runs the client until its director is gone or says so.
pub(super) fn run(password: &str) {
    crate::settings::open_store();
    // Its log goes to its director, who shows it when a test fails.
    let _ = bevy::log::tracing_subscriber::fmt()
        .with_env_filter("baylee_client=debug,baylee_client_table=info")
        .with_ansi(false)
        .with_writer(std::io::stderr)
        .try_init();
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(bevy::state::app::StatesPlugin)
        .init_state::<crate::DuelPhase>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<SocialHost>()
        .init_resource::<ChatUi>();
    live::install(&mut app);
    app.add_systems(Update, (driver::drive, table_context).chain());

    let (send, orders) = mpsc::channel::<Value>();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            let order = serde_json::from_str(&line).expect("an order is JSON");
            if send.send(order).is_err() {
                break;
            }
        }
    });
    loop {
        app.update();
        match orders.recv_timeout(Duration::from_millis(8)) {
            Ok(order) => {
                let quits = order["do"] == "quit";
                let answer = obey(app.world_mut(), &order, password);
                let mut out = std::io::stdout().lock();
                writeln!(out, "\n{ANSWER}{answer}").expect("the director listens");
                out.flush().expect("the director listens");
                if quits {
                    break;
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            // A director that is gone leaves no client behind.
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    // As a client that is closed: the state is written, the account worker
    // signs out before the process ends.
    app.world_mut().resource_mut::<SocialHost>().end();
    drop(app);
    std::thread::sleep(Duration::from_millis(700));
}

/// Carries one order out and answers it.
fn obey(world: &mut World, order: &Value, password: &str) -> Value {
    let text = |key: &str| order[key].as_str().map(ToOwned::to_owned);
    let need = |key: &str| text(key).unwrap_or_else(|| panic!("the order names no {key}"));
    match order["do"].as_str().expect("an order says what to do") {
        "sign_in" => {
            let endpoint = baylee_account::Endpoint::development(&need("central"))
                .expect("a loopback Central");
            live::sign_in(
                world,
                endpoint,
                text("gateway"),
                need("username"),
                password.to_owned(),
            );
            json!({})
        }
        "enter" => json!({ "entered": live::enter(world, &need("gateway")) }),
        "state" => state(world),
        "add_friend" => act(
            world,
            Intent::AddFriend {
                handle: need("handle"),
            },
        ),
        "accept" => act(world, Intent::Accept { tag: need("tag") }),
        "whisper" => act(world, Intent::Whisper { tag: need("tag") }),
        "open" => act(world, Intent::OpenConv(conv(&need("conv")))),
        "close" => act(world, Intent::CloseConv(conv(&need("conv")))),
        "new_group" => act(world, Intent::NewGroup { name: need("name") }),
        "invite_to_group" => act(
            world,
            Intent::InviteToGroup {
                id: need("id"),
                tag: need("tag"),
            },
        ),
        "join_group" => act(world, Intent::JoinGroup { id: need("id") }),
        "say" => say(world, &need("conv"), &need("text")),
        "retry" => {
            let line = baylee_client_core::social::LineKey {
                conv: conv(&need("conv")),
                id: need("line"),
            };
            act(world, Intent::Retry { line })
        }
        "check" => act(
            world,
            Intent::Check {
                with: Some(need("tag")),
            },
        ),
        "verify" => verify(world, need("tag")),
        "use_new_keys" => use_new_keys(world, conv(&need("conv"))),
        "choose_name" => json!({ "asked": live::choose_name(world, need("name")) }),
        "tables" => {
            live::list_tables(world);
            json!({})
        }
        "old_device" => {
            let seed = order["seed"].as_u64().expect("the order names a seed");
            old_device(world, seed, text("tag"))
        }
        "http" => {
            let gateway = world.resource::<LobbyState>().gateway.clone();
            let token = live::token(world).expect("a session at the gateway");
            http(
                &gateway,
                &token,
                &need("method"),
                &need("path"),
                &order["body"],
            )
        }
        "quit" => json!({}),
        other => panic!("no such order: {other}"),
    }
}

/// Compares the safety number of `tag` and says it is right.
fn verify(world: &mut World, tag: String) -> Value {
    let expected = world
        .resource::<SocialHost>()
        .machine()
        .and_then(|machine| machine.safety(&tag))
        .map(|safety| safety.expected);
    let Some(expected) = expected else {
        return json!({ "verified": false });
    };
    act(world, Intent::Verify { tag, expected });
    json!({ "verified": true })
}

/// The answer under a line of `conv` that asks about somebody's new key.
fn use_new_keys(world: &mut World, conv: baylee_client_core::social::ConvId) -> Value {
    let ask = world
        .resource::<SocialHost>()
        .machine()
        .and_then(|machine| machine.key_ask(&conv));
    let Some(ask) = ask else {
        return json!({ "asked": false });
    };
    act(
        world,
        Intent::UseNewKeys {
            conv,
            tag: ask.tag,
            expected: ask.expected,
        },
    );
    json!({ "asked": true })
}

/// A device of this account from before Baylee Central: registered at the
/// gateway, with keys nobody has any more, under `tag` or the tag the
/// account has now.
fn old_device(world: &mut World, seed: u64, tag: Option<String>) -> Value {
    let tag = tag
        .or_else(|| {
            let host = world.resource::<SocialHost>();
            host.machine().map(|machine| machine.me().tag.clone())
        })
        .expect("the chat stands");
    let (_, public) = baylee_seal::testkit::registered(&tag, seed);
    let encode = baylee_seal::b64::url::encode;
    let body = json!({
        "ik": encode(&public.ik),
        "dk": encode(&public.dk),
        "dsig": encode(&public.dsig),
        "label": "macOS",
    });
    let gateway = world.resource::<LobbyState>().gateway.clone();
    let token = live::token(world).expect("a session at the gateway");
    http(&gateway, &token, "POST", "/social/devices", &body)
}

fn conv(id: &str) -> baylee_client_core::social::ConvId {
    id.parse().expect("a conversation's id")
}

fn act(world: &mut World, intent: Intent) -> Value {
    world.resource_mut::<SocialHost>().act(intent);
    json!({})
}

/// Writes `text` in the composer of `id` and presses Enter.
fn say(world: &mut World, id: &str, text: &str) -> Value {
    let mut host = world.resource_mut::<SocialHost>();
    host.act(Intent::OpenConv(conv(id)));
    let Some(machine) = host.machine.as_mut() else {
        return json!({ "said": false });
    };
    machine.composer_mut().typed(text);
    host.act(Intent::Submit);
    json!({ "said": true })
}

/// One request of the gateway with the player's session.
fn http(gateway: &str, token: &str, method: &str, path: &str, body: &Value) -> Value {
    let mut request = ehttp::Request::post(
        format!("{gateway}{path}"),
        if body.is_null() {
            Vec::new()
        } else {
            body.to_string().into_bytes()
        },
    );
    request.method = match method {
        "GET" => ehttp::Method::GET,
        "POST" => ehttp::Method::POST,
        "DELETE" => ehttp::Method::DELETE,
        other => panic!("no such method: {other}"),
    };
    request.headers = ehttp::Headers::new(&[("Content-Type", "application/json")]);
    request
        .headers
        .insert("Authorization", format!("Bearer {token}"));
    let answer = crate::transport::fetch_blocking(&request).expect("the gateway answers");
    json!({
        "status": answer.status,
        "body": serde_json::from_slice::<Value>(&answer.bytes).unwrap_or(Value::Null),
    })
}

/// Everything a test asks about, and nothing a player could not see but the
/// session's own standing.
fn state(world: &World) -> Value {
    let host = world.resource::<SocialHost>();
    let lobby = world.resource::<LobbyState>();
    let error = |access: &Access| access.error.map(|error| format!("{error:?}"));
    let Some(machine) = host.machine() else {
        return json!({
            "chat": false,
            "session": host.session.is_some(),
            "vault_error": error(&host.vault),
            "trouble": host.trouble(ChatTab::Table).map(|trouble| format!("{trouble:?}")),
            "signed_in": lobby.central_ready(),
            "at_gateway": live::token(world).is_some(),
            "busy": lobby.lobby.busy(),
            "said": lobby.lobby.status(),
        });
    };
    let contacts = machine.contacts();
    let tags = |people: &[baylee_protocol::social::Person]| -> Vec<String> {
        people.iter().map(|person| person.tag.clone()).collect()
    };
    json!({
        "chat": true,
        "ready": host.central.as_ref().is_some_and(super::super::central::Bridge::chat_open),
        "online": machine.online(),
        // As a problem report says it.
        "check": crate::social::check_summary(host, crate::social::now_ms())["check"],
        "stopped": machine.stopped(),
        "vault_error": error(&host.vault),
        "trouble": host.trouble(ChatTab::Table).map(|trouble| format!("{trouble:?}")),
        "signed_in": lobby.central_ready(),
        "at_gateway": live::token(world).is_some(),
        "tag": machine.me().tag,
        "handle": machine.me().handle,
        "device": machine.device_id(),
        "friends": contacts.friends.iter().map(|f| f.person.tag.clone()).collect::<Vec<_>>(),
        "incoming": tags(&contacts.incoming),
        "groups": contacts.groups.iter().map(|g| json!({
            "id": g.id, "members": g.members.len(),
        })).collect::<Vec<_>>(),
        "group_invites": contacts.group_invites.iter().map(|g| g.group.clone()).collect::<Vec<_>>(),
        "table": machine.table().map(|table| table.game.clone()),
        "conversations": machine.conversations().iter().map(|conv| conversation(machine, conv)).collect::<Vec<_>>(),
        "notices": host.toasts.iter().map(|toast| format!("{toast:?}")).collect::<Vec<_>>(),
    })
}

fn conversation(machine: &Social, conv: &Conversation) -> Value {
    json!({
        "id": conv.id.to_string(),
        "unread": conv.unread,
        "open": conv.open,
        "members": conv.members.len(),
        "asks": machine.key_ask(&conv.id).map(|ask| ask.tag),
        "lines": conv.lines.iter().map(|line| {
            let (status, about) = machine.line_status(line);
            let mut said = json!({
                "id": line.key.id,
                "state": match line.state {
                    LineState::Final => "final",
                    LineState::Pending => "pending",
                    LineState::Failed => "failed",
                },
                "hidden": line.hidden,
                "failure": line.failure.map(|phrase| format!("{phrase:?}")),
                "status": format!("{status:?}"),
                "about": about,
                "unchecked": line.unchecked,
            });
            match &line.kind {
                LineKind::Message { from, mine, body } => {
                    said["from"] = json!(from.tag);
                    said["mine"] = json!(mine);
                    said["text"] = json!(body.text);
                }
                LineKind::Unopened { from, phrase } => {
                    said["from"] = json!(from.tag);
                    said["unopened"] = json!(format!("{phrase:?}"));
                }
                LineKind::Notice { phrase, .. } | LineKind::Server { phrase, .. } => {
                    said["notice"] = json!(format!("{phrase:?}"));
                }
            }
            said
        }).collect::<Vec<_>>(),
    })
}
