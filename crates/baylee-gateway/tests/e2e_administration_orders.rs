//! The orders about the gateway itself, all through `POST /manage/orders`
//! (`docs/protocol/orders.md` §"More of the administration from the client"): what
//! holds for every word of the list, whatever it comes to. A word that is added is added
//! to [`own`], and all of this is asked of it too.

use crate::common::http;
use crate::e2e_administration::listing;
use crate::e2e_administration::{account_of, ban, claim, give, post, signed};
use crate::e2e_administration_settings::Desk;
use crate::e2e_manage::{ADMIN, COLLEAGUE, House, NO_GAME, PLAYER};
use crate::stub_central::linked;
use baylee_client_core::manage::Overview;
use baylee_client_core::manage::answers::Cap;
use baylee_client_core::manage::asks::Order;
use central_api::wire::SignInMode;
use central_api::wire::{GatewayOrder, OrderName};
use serde_json::{Value, json};

fn name(text: &str) -> OrderName {
    OrderName::new(text).expect("a name")
}

/// Every order about the gateway itself, each with one that differs from it in
/// what it is about or in the value alone: about things this gateway may or may
/// not have.
#[allow(clippy::too_many_lines)] // the list, twice
fn own() -> Vec<(GatewayOrder, GatewayOrder)> {
    use GatewayOrder as G;
    let maintenance = |starts_in, minutes, end_games| G::BeginMaintenance {
        starts_in,
        minutes,
        end_games,
    };
    let profile = |host, enabled| G::SetProfile {
        host: name(host),
        profile: name("none"),
        enabled,
    };
    let account = uuid::Uuid::now_v7().into_bytes();
    let other = uuid::Uuid::now_v7().into_bytes();
    let tell = |text: &str| G::TellPlayer {
        account,
        text: text.into(),
    };
    let plan = |ends_games| G::PlanMaintenance {
        begins_at: 2_100_000_000,
        minutes: 45,
        ends_games,
        text: "Upgrade".into(),
    };
    vec![
        (
            G::SignOutPlayer { account },
            G::SignOutPlayer { account: other },
        ),
        (tell("Hello"), tell("Goodbye")),
        (
            G::DeletePlayer { account },
            G::DeletePlayer { account: other },
        ),
        (
            G::SetSignIn {
                mode: SignInMode::Mixed,
            },
            G::SetSignIn {
                mode: SignInMode::Guests,
            },
        ),
        (G::StopGame { game: account }, G::StopGame { game: other }),
        (G::DropPlan { plan: account }, G::DropPlan { plan: other }),
        (maintenance(5, 30, false), maintenance(5, 30, true)),
        (G::EndMaintenance {}, G::StartBackup {}),
        (plan(false), plan(true)),
        (
            G::SetLimit {
                limit: name("none"),
                to: 4,
            },
            G::SetLimit {
                limit: name("none"),
                to: 40,
            },
        ),
        (
            G::SetSwitch {
                switch: name("updates"),
                to: name("tell"),
            },
            G::SetSwitch {
                switch: name("updates"),
                to: name("off"),
            },
        ),
        (
            G::SetThreshold {
                threshold: name("none"),
                to: 85,
            },
            G::SetThreshold {
                threshold: name("none"),
                to: 100,
            },
        ),
        (
            G::RaiseLog {
                part: name("none"),
                minutes: 10,
            },
            G::RaiseLog {
                part: name("none"),
                minutes: 60,
            },
        ),
        (
            G::Upkeep { task: name("none") },
            G::Upkeep {
                task: name("other"),
            },
        ),
        (profile("none", false), profile("none", true)),
        (G::LookForUpdate {}, G::EndMaintenance {}),
        (
            G::InstallUpdate {
                version: name("9.9.9"),
            },
            G::InstallUpdate {
                version: name("9.9.8"),
            },
        ),
        (
            G::AgreeToUpdate {
                version: name("9.9.9"),
            },
            G::InstallUpdate {
                version: name("9.9.9"),
            },
        ),
        (
            G::HoldUpdate {
                version: name("9.9.9"),
            },
            G::HoldUpdate {
                version: name("9.9.8"),
            },
        ),
        (
            G::GoBack {
                version: name("9.9.7"),
            },
            G::GoBack {
                version: name("9.9.8"),
            },
        ),
        (
            G::RestartPart { part: name("none") },
            G::RestartPart {
                part: name("other"),
            },
        ),
        (G::StartBackup {}, G::LookForUpdate {}),
    ]
}

/// A gateway whose operator lets everything be ordered.
fn all(label: &str) -> House {
    House::with(label, &[("BAYLEE_ADMIN_ORDERS", "all".to_owned())])
}

#[test]
fn an_order_about_the_gateway_is_good_for_its_own_values_and_once() {
    let house = all("administration_own");
    let port = house.port();
    let own = own();
    for (at, two) in own.chunks(2).enumerate() {
        // Ten orders a minute are a session's; five are given of each.
        let key = 20 + u8::try_from(at).expect("a few");
        house.stub.knows(key);
        house.stub.appoint(key);
        let admin = house.stub.sign_in_admin(port, key, 0);
        for (order, other) in two {
            let sign =
                |age, order: &GatewayOrder| house.stub.order_token(port, key, age, claim(order));
            let give = |token: &str| post(&house, &admin, &Order::Own(order.clone()), token);
            let word = json!(order);
            assert_eq!(give("junk").0, 403, "{word} without a token");
            assert_eq!(give(&sign(0, other)).0, 403, "{word} for {}", json!(other));
            assert_eq!(give(&sign(45, order)).0, 403, "{word} too late");
            let token = sign(0, order);
            let (status, said) = give(&token);
            assert!(
                matches!(status, 204 | 404 | 409),
                "{word} was proven: {status} {said}"
            );
            assert_eq!(give(&token).0, 403, "{word} twice");
        }
    }
    // Each stands in the audit once: what was refused at the door does not.
    let given = |rest: &str| {
        let sql = format!("SELECT count(*) FROM audit WHERE door = 'client'{rest}");
        usize::try_from(house.gw.scalar(&sql)).expect("a count")
    };
    assert_eq!(given(""), own.len());
    assert_eq!(
        given(" AND done IS NOT NULL"),
        own.len(),
        "and how it ended"
    );
    let who = house.stub.account(23);
    let values =
        "action = 'maintenance.begin' AND value = 'starts_in=5 minutes=30 end_games=false'";
    assert_eq!(given(&format!(" AND admin = '{who}' AND {values}")), 1);
    let switch = "action = 'switch.set' AND object = 'updates' AND value = 'tell'";
    assert_eq!(given(&format!(" AND {switch}")), 1);
}

fn id(text: &str) -> [u8; 16] {
    uuid::Uuid::parse_str(text).unwrap().into_bytes()
}

#[test]
fn private_notice_and_session_orders_reach_only_the_named_player() {
    let desk = Desk::new("administration_private", &[]);
    let house = &desk.house;
    let player = linked(&house.gw, &house.stub, PLAYER);
    let other = house.plays(COLLEAGUE);
    let account = id(&account_of(house, &player));
    let tell = |text: &str| GatewayOrder::TellPlayer {
        account,
        text: text.into(),
    };
    assert_eq!(desk.give(&tell("Your deck is restored")).0, 204);
    let mine = listing(house, &player);
    assert_eq!(mine["lines"][0]["private"], true);
    assert_eq!(mine["lines"][0]["text"], "Your deck is restored");
    assert!(listing(house, &other)["lines"].is_null());
    assert!(
        !house
            .read(&house.admin(), "/manage/orders")
            .to_string()
            .contains("restored")
    );
    let admin = id(&account_of(house, &other));
    assert_eq!(
        desk.give(&GatewayOrder::SignOutPlayer { account: admin }).0,
        409
    );
    assert_eq!(
        desk.give(&GatewayOrder::DeletePlayer { account: admin }).0,
        409
    );
    assert_eq!(desk.give(&GatewayOrder::SignOutPlayer { account }).0, 204);
    assert_eq!(house.get(Some(&player), "/me").0, 401);
    assert_eq!(house.get(Some(&other), "/me").0, 200);
    let again = house.plays(PLAYER);
    assert_eq!(id(&account_of(house, &again)), account);
    assert_eq!(desk.give(&GatewayOrder::DeletePlayer { account }).0, 204);
    assert_eq!(house.get(Some(&again), "/me").0, 401);
    assert_eq!(
        house.gw.scalar(
            "SELECT count(*) FROM audit WHERE done AND action LIKE 'account.%' AND object IS NULL"
        ),
        3
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn only_an_explicit_stop_ends_a_game() {
    let desk = Desk::new("administration_stop", &[]);
    let house = &desk.house;
    let _agent = crate::common::attach_agent(&house.gw).await;
    let player = linked(&house.gw, &house.stub, PLAYER);
    let account = id(&account_of(house, &player));
    let (game, chair) = house.game(&player, "");
    let _seat = crate::common::dial_seat(house.port(), &game, &chair).await;
    assert_eq!(desk.give(&GatewayOrder::SignOutPlayer { account }).0, 409);
    assert_eq!(desk.give(&GatewayOrder::DeletePlayer { account }).0, 409);
    assert_eq!(house.get(Some(&player), "/me").0, 200);
    assert_eq!(
        desk.give(&GatewayOrder::StopGame { game: id(&game) }).0,
        204
    );
}

#[test]
fn a_plan_has_a_stable_id_and_a_public_countdown_after_restart() {
    let mut desk = Desk::new("administration_plan", &[]);
    let begins_at = time::OffsetDateTime::now_utc().unix_timestamp() + 7200;
    let order = GatewayOrder::PlanMaintenance {
        begins_at,
        minutes: 30,
        ends_games: false,
        text: "Storage upgrade".into(),
    };
    assert_eq!(desk.give(&order).0, 204);
    let plan = desk.settings()["maintenance"]["planned"].clone();
    assert!(desk.house.gw.stop());
    desk.house.gw.restart();
    crate::common::central_ready(desk.house.port());
    assert_eq!(desk.settings()["maintenance"]["planned"], plan);
    let player = desk.house.plays(PLAYER);
    let told = listing(&desk.house, &player)["announcements"][0].clone();
    assert_eq!(told["text"], "Storage upgrade");
    assert_eq!(told["starts_at"], plan["begins"]);
    assert_eq!(told["id"], plan["plan"]);
    let drop = GatewayOrder::DropPlan {
        plan: id(plan["plan"].as_str().unwrap()),
    };
    assert_eq!(desk.give(&drop).0, 204);
    assert!(listing(&desk.house, &player)["announcements"].is_null());
    assert_eq!(desk.give(&order).0, 204);
    assert_eq!(desk.give(&drop).0, 409);
    assert_ne!(desk.settings()["maintenance"]["planned"], plan);
}

#[test]
fn a_mode_never_closes_the_administrators_door_or_overrides_the_operator() {
    let desk = Desk::new(
        "administration_modes",
        &[("BAYLEE_AUTH_MODE", String::new())],
    );
    for (mode, expected) in [
        (SignInMode::Guests, "guests"),
        (SignInMode::Central, "central"),
        (SignInMode::Mixed, "mixed"),
    ] {
        assert_eq!(desk.give(&GatewayOrder::SetSignIn { mode }).0, 204);
        assert_eq!(desk.settings()["sign_in"], expected);
    }
    let locked = Desk::new(
        "administration_modes_locked",
        &[("BAYLEE_AUTH_MODE", "central".into())],
    );
    assert_eq!(
        locked
            .give(&GatewayOrder::SetSignIn {
                mode: SignInMode::Mixed
            })
            .0,
        409
    );
    assert_eq!(locked.settings()["sign_in_locked"], true);
    desk.house.gw.sql("ALTER TABLE audit ADD CONSTRAINT refuse_success CHECK (done IS DISTINCT FROM true) NOT VALID");
    assert_eq!(
        desk.give(&GatewayOrder::SetSignIn {
            mode: SignInMode::Central
        })
        .0,
        503
    );
    assert_eq!(desk.settings()["sign_in"], "mixed");
    assert_eq!(
        desk.house
            .gw
            .scalar("SELECT count(*) FROM auth_mode WHERE mode='mixed'"),
        1
    );
}

#[test]
fn what_is_no_order_about_the_gateway_is_refused_before_its_token_is_looked_at() {
    let house = all("administration_own_shape");
    let port = house.port();
    let admin = house.admin();
    let order = GatewayOrder::EndMaintenance {};
    let token = house.stub.order_token(port, ADMIN, 0, claim(&order));
    let token = token.as_str();
    let limit = |limit: &str| json!({"order": "set_limit", "limit": limit, "to": 1});
    for (body, why) in [
        (json!({"token": token}), "no order"),
        (json!({"order": order}), "no token"),
        (
            json!({"token": token, "order": {"order": "run", "command": "reboot"}}),
            "no word of the list",
        ),
        (
            json!({"token": token, "order": {"order": "end_maintenance", "now": true}}),
            "a field too many",
        ),
        (
            json!({"token": token, "order": order, "reason": "x"}),
            "a field beside it",
        ),
        (
            json!({"token": token, "order": limit("../agent")}),
            "no name",
        ),
        (
            json!({"token": token, "order": limit(&"x".repeat(65))}),
            "a name too long",
        ),
        (
            json!({"token": token, "order": {"order": "ban", "account": vec![1; 16]}}),
            "one with an address of its own",
        ),
    ] {
        let body = body.to_string();
        let (status, said) = http(port, "POST", "/manage/orders", Some(&admin), &body);
        assert_eq!(status, 400, "{why}: {said}");
        if why == "no word of the list" {
            assert_eq!(
                serde_json::from_str::<Value>(&said).unwrap()["refusal"]["code"],
                "unknown_order"
            );
        }
    }
    let (status, said) = post(&house, &admin, &Order::Own(order), token);
    assert_ne!(status, 403, "the token was still good: {said}");
}

/// The operator's word on how much may be ordered from the client, which the
/// page is told and no token gets round.
#[test]
fn an_operator_leaves_orders_out() {
    let update =
        Order::update_mode(baylee_client_core::manage::server::UpdateMode::Off).expect("a switch");
    for (said, cap) in [(None, Cap::Play), (Some("off"), Cap::Off)] {
        let env: Vec<_> = said
            .map(|said| ("BAYLEE_ADMIN_ORDERS", said.to_owned()))
            .into_iter()
            .collect();
        let house = House::with(&format!("administration_cap_{cap:?}").to_lowercase(), &env);
        let player = linked(&house.gw, &house.stub, PLAYER);
        let me = account_of(&house, &player);
        let admin = house.admin();
        let told: Overview =
            serde_json::from_value(house.read(&admin, "/manage/overview")).expect("the page's");
        assert_eq!(told.orders, cap);
        let (status, body) = give(&house, &admin, &update);
        assert_eq!(status, 409, "{body}");

        let (ended, banned) = if cap == Cap::Off {
            (409, 409)
        } else {
            (404, 204)
        };
        assert_eq!(house.end(&admin, NO_GAME, ADMIN, "x").0, ended, "{cap:?}");
        let spam = ban(&me, "Spam");
        let sign = |key| house.stub.order_token(house.port(), key, 0, signed(&spam));
        assert_eq!(
            post(&house, &admin, &spam, &sign(ADMIN)).0,
            banned,
            "{cap:?}"
        );
        // What was left out is counted nowhere and written nowhere.
        let rows = house.gw.scalar("SELECT count(*) FROM audit");
        assert_eq!(rows, i64::from(cap == Cap::Play));
        if cap == Cap::Off {
            for _ in 0..12 {
                assert_eq!(post(&house, &admin, &spam, &sign(COLLEAGUE)).0, 409);
            }
        }
    }
}

/// Nothing is carried out that cannot be written down.
#[test]
fn an_order_without_its_line_in_the_audit_is_not_carried_out() {
    let house = House::new("administration_unwritten");
    let player = linked(&house.gw, &house.stub, PLAYER);
    let me = account_of(&house, &player);
    let admin = house.admin();
    let here = || http(house.port(), "GET", "/me", Some(&player), "").0;
    house.gw.sql("ALTER TABLE audit RENAME TO audit_gone");
    assert_eq!(give(&house, &admin, &ban(&me, "Spam")).0, 503);
    assert_eq!(here(), 200, "nobody was banned");
    house.gw.sql("ALTER TABLE audit_gone RENAME TO audit");
    assert_eq!(give(&house, &admin, &ban(&me, "Spam")).0, 204);
    assert_eq!(here(), 401);
}

/// Whoever deletes their data here is no longer the one an order was about: the
/// line stays, with who ordered it, and names nobody else.
#[test]
fn an_account_that_is_deleted_leaves_the_audit() {
    let house = House::new("administration_forgotten");
    let player = linked(&house.gw, &house.stub, PLAYER);
    let me = account_of(&house, &player);
    let admin = house.admin();
    assert_eq!(give(&house, &admin, &ban(&me, "Spam")).0, 204);
    let lift = Order::LiftBan {
        account: me.clone(),
    };
    assert_eq!(give(&house, &admin, &lift).0, 204);
    let lines = |rest: &str| {
        let sql = format!("SELECT count(*) FROM audit WHERE done AND admin <> ''{rest}");
        house.gw.scalar(&sql)
    };
    assert_eq!(lines(&format!(" AND object = '{me}'")), 2);
    // The page says who gave each order and names the player.
    let page = house.read(&admin, "/manage/orders");
    let (newest, handle) = (&page["orders"][0], &page["orders"][1]["player"]["handle"]);
    assert_eq!(newest["action"], "account.unban", "{page}");
    assert_eq!(newest["was"], "banned");
    assert_eq!(newest["became"], "active");
    assert_eq!(
        (&newest["done"], &newest["door"]),
        (&json!(true), &json!("client"))
    );
    assert!(newest["by"].is_string() && newest["object"].is_null());
    assert_eq!(newest["player"], json!({"id": me, "handle": handle}));

    let back = house.plays(PLAYER);
    assert_eq!(account_of(&house, &back), me, "the same account");
    let (status, body) = http(house.port(), "DELETE", "/account", Some(&back), "{}");
    assert_eq!(status, 204, "{body}");
    assert_eq!(lines(""), 2);
    assert_eq!(lines(" AND object IS NULL"), 2);
    let named = format!("SELECT count(*) FROM audit WHERE audit::text LIKE '%{me}%'");
    assert_eq!(house.gw.scalar(&named), 0);
    let page = house.read(&house.admin(), "/manage/orders");
    assert_eq!(page["orders"].as_array().map(Vec::len), Some(2));
    assert_eq!(page["orders"][0]["player"], Value::Null, "{page}");
}

#[test]
fn the_orders_are_read_a_page_at_a_time() {
    let house = House::new("administration_audit");
    let admin = house.admin();
    let page = |rest: &str| house.read(&admin, &format!("/manage/orders{rest}"));
    let none = page("");
    assert_eq!(
        (&none["orders"], &none["next"]),
        (&json!([]), &Value::Null),
        "{none}"
    );
    assert_eq!(none["kept_days"], 365);
    house.gw.sql(
        "INSERT INTO card_block (id, card_index, card_name, reason, created_by) VALUES \
             ('019b0000-0000-7000-8000-000000000003', 2147483647, 'Shock', 'why', 'ops'); \
         INSERT INTO audit (admin, door, action, object, value, done) \
             SELECT 'ops', 'console', 'limit.set', 'tables', n::text, true \
             FROM generate_series(1, 60) n; \
         INSERT INTO audit (admin, door, action, object) VALUES \
             ('ops', 'console', 'card.unblock', '019b0000-0000-7000-8000-000000000003')",
    );
    let first = page("");
    let orders = first["orders"].as_array().expect("a list");
    assert_eq!(orders.len(), 50);
    assert_eq!(
        (&orders[0]["card"], &orders[0]["done"], &orders[0]["by"]),
        (&json!("Shock"), &Value::Null, &json!("ops"))
    );
    let next = first["next"].as_str().expect("there are older ones");
    assert_eq!(orders[49]["id"], next);
    let rest = page(&format!("?before={next}"));
    assert_eq!(rest["orders"].as_array().map(Vec::len), Some(11));
    assert_eq!(rest["next"], Value::Null);
    for wrong in ["?before=none", "?after=1", "?before="] {
        let (status, _) = house.get(Some(&admin), &format!("/manage/orders{wrong}"));
        assert_eq!(status, 400, "{wrong}");
    }
}
