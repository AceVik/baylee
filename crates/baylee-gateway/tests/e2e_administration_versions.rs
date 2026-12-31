//! The words about a gateway's versions, carried out by its supervisor (played
//! here by a thread), and what the page is told of a way back, a release that is
//! held back and an order that waits (`docs/protocol/orders.md` §"More of the
//! administration from the client").

use crate::e2e_administration_hands::{Helper, hands, restart};
use crate::e2e_administration_settings::{Desk, name};
use crate::e2e_supervised::supervised;
use baylee_client_core::manage::server::{Held, Server, UpdateStage, Updates, Waiting};
use baylee_companions::order::{Refused, Restarts, What};
use baylee_companions::wire::{HeldBack, Stage, Told, Turn, Update};
use central_api::wire::GatewayOrder;
use std::time::Duration;

/// Every word about a version goes to the supervisor with its value, and what it
/// refuses is refused.
#[test]
fn a_supervisor_hears_the_words_about_versions() {
    let supervisor = Helper::supervisor();
    let desk = Desk::new(
        "administration_supervisor",
        &supervised(supervisor.dir.path()),
    );
    let version = |text: &str| semver::Version::parse(text).expect("a version");
    for (order, what) in [
        (GatewayOrder::LookForUpdate {}, What::Look),
        (
            GatewayOrder::InstallUpdate {
                version: name("9.9.10"),
            },
            What::Install {
                version: version("9.9.10"),
            },
        ),
        (
            GatewayOrder::HoldUpdate {
                version: name("9.9.10"),
            },
            What::Hold {
                version: version("9.9.10"),
            },
        ),
        (
            GatewayOrder::GoBack {
                version: name("9.9.8"),
            },
            What::Back {
                version: version("9.9.8"),
            },
        ),
        (
            restart("agent"),
            What::Restart {
                part: Restarts::Agent,
            },
        ),
    ] {
        let (status, said) = desk.give(&order);
        assert_eq!(status, 204, "{said}");
        assert_eq!(supervisor.took(), [what]);
    }
    // No version at all is none anybody knows, and nobody is asked.
    let (status, said) = desk.give(&GatewayOrder::GoBack {
        version: name("latest"),
    });
    assert_eq!(status, 404, "{said}");
    assert_eq!(supervisor.took(), []);
    // It makes no backup, and there is no helper beside it.
    assert_eq!(desk.give(&GatewayOrder::StartBackup {}).0, 404);
    supervisor.says(Some(Refused::Withdrawn));
    let (status, said) = desk.give(&GatewayOrder::GoBack {
        version: name("9.9.8"),
    });
    assert_eq!(status, 409, "{said}");
    let shown = hands(&desk);
    assert_eq!(shown["refused"]["order"], "go_back");
    assert_eq!(shown["refused"]["why"], "withdrawn");
    assert_eq!(shown["updates"], true);
    assert_eq!(shown["waits"], true);
}

/// What waits for games is told apart from a release that does: the page has a
/// word for each.
#[test]
fn an_order_that_waits_for_games_is_told_with_what_it_does() {
    let supervisor = Helper::supervisor();
    let mut desk = Desk::new(
        "administration_supervisor_waits",
        &supervised(supervisor.dir.path()),
    );
    let mut told = Told {
        update: Update {
            package: true,
            installed: "9.9.9".into(),
            available: Some("9.9.10".into()),
            back: Some("9.9.8".into()),
            held: Some(HeldBack {
                version: "9.9.10".into(),
                since: 1_798_000_000,
            }),
            stage: Stage::Ready,
            turn: Some(Turn::Back {
                version: "9.9.8".into(),
            }),
            ends_at: Some(1_798_086_400),
            ..Update::default()
        },
        ..Told::default()
    };
    desk.house.gw.tell(&told);
    let page = |desk: &Desk| -> Updates {
        let admin = desk.house.admin();
        let server = desk.house.read(&admin, "/manage/server?hours=1");
        let server: Server = serde_json::from_value(server).expect("the page reads it");
        server.updates.expect("the supervisor said")
    };
    let soon = |desk: &Desk, order: &str| {
        for _ in 0..30 {
            let updates = page(desk);
            let there = updates.waiting.as_ref().map(|of| of.order.as_str());
            if there.unwrap_or_default() == order {
                return updates;
            }
            std::thread::sleep(Duration::from_secs(1));
        }
        panic!("never: {order:?}\n{}", desk.house.gw.logs());
    };
    let updates = soon(&desk, "go_back");
    assert_eq!(updates.back.as_deref(), Some("9.9.8"));
    assert_eq!(
        updates.held,
        Some(Held {
            version: "9.9.10".into(),
            since: Some("2026-12-23T04:26:40Z".into()),
        })
    );
    assert_eq!(
        updates.waiting,
        Some(Waiting {
            order: "go_back".into(),
            what: "9.9.8".into(),
            until: Some("2026-12-24T04:26:40Z".into()),
        })
    );
    // No newer release goes in meanwhile, so none is said to.
    assert_eq!(updates.stage, UpdateStage::Idle);
    assert_eq!(updates.installs_at, None);

    told.update.turn = Some(Turn::Restart {
        part: Restarts::Gateway,
    });
    desk.house.gw.tell(&told);
    let updates = soon(&desk, "restart_part");
    let waiting = updates.waiting.expect("it waits");
    assert_eq!((waiting.what.as_str(), waiting.until), ("gateway", None));

    told.update.turn = None;
    desk.house.gw.tell(&told);
    let updates = soon(&desk, "");
    assert_eq!(updates.stage, UpdateStage::Ready);
    assert!(updates.installs_at.is_some());
}
