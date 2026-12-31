//! What a gateway says of itself (`docs/protocol/orders.md` §"More of the
//! administration from the client"): its log, what went wrong, and what the
//! front page tells of the time since an administrator was last here.

use crate::common::json_field;
use crate::e2e_administration::{account_of, answer, ban, post, signed, soon};
use crate::e2e_manage::{COLLEAGUE, House, PLAYER, console_ban};
use crate::stub_central::linked;
use baylee_client_core::manage::asks::Question;
use baylee_client_core::manage::log::{Errors, FaultKind, Level, Log};
use baylee_client_core::manage::today::{Rule, Today};
use std::time::Duration;

fn log(level: Level, text: &str) -> Question {
    Question::Log {
        level,
        text: text.into(),
        before: None,
    }
}

/// An order that cannot be written down fails: that is counted and read again,
/// and neither the log nor the front page names whom it was about.
#[tokio::test(flavor = "multi_thread")]
async fn what_went_wrong_is_told_and_nobody_named() {
    let house = House::new("administration_log");
    let port = house.port();
    let player = linked(&house.gw, &house.stub, PLAYER);
    let me = account_of(&house, &player);
    let handle = {
        let (_, body) = house.get(Some(&player), "/me");
        json_field(&body, "handle").to_owned()
    };
    let admin = house.admin();
    let colleague = house.stub.sign_in_admin(port, COLLEAGUE, 0);
    let spam = ban(&me, "Spam");
    let give = || {
        let token = house.stub.order_token(port, COLLEAGUE, 0, signed(&spam));
        post(&house, &colleague, &spam, &token).0
    };
    house.gw.sql("ALTER TABLE audit RENAME TO audit_gone");
    assert_eq!(give(), 503);
    house.gw.sql("ALTER TABLE audit_gone RENAME TO audit");
    assert_eq!(give(), 204);

    let errors = soon("the failed order is counted", || {
        let errors: Errors = answer(&house, &admin, &Question::Errors { days: 1 });
        let request = |of: &&baylee_client_core::manage::log::Fault| of.kind == FaultKind::Request;
        errors.kinds.iter().any(|of| request(&of)).then_some(errors)
    })
    .await;
    assert_eq!(errors.steps, 24);
    let mut requests = errors.kinds.iter();
    let request = requests.find(|of| of.kind == FaultKind::Request);
    let request = request.expect("the request");
    assert_eq!((request.status, request.times), (Some(503), 1));
    assert_eq!(request.place, "POST /manage/players/{id}/ban", "its route");
    assert_eq!(request.line.iter().sum::<u64>(), 1);
    assert!(!request.builds.is_empty());

    // The log says it too, at its level and by its words.
    let said: Log = answer(&house, &admin, &log(Level::Error, ""));
    assert!(!said.lines.is_empty(), "the store refused something");
    assert!(said.lines.iter().all(|line| line.level == Level::Error));
    let begun: Log = answer(&house, &admin, &log(Level::Info, "LISTENING"));
    assert_eq!(begun.lines.len(), 1, "{begun:?}");
    assert!(begun.whole_since.is_some() && begun.next.is_none());
    let none: Log = answer(&house, &admin, &log(Level::Info, "no such words"));
    assert!(none.lines.is_empty());

    let everything = [
        log(Level::Info, "").path(),
        Question::Errors { days: 30 }.path(),
        Question::Today { since: None }.path(),
    ];
    for path in everything {
        let (status, body) = house.get(Some(&admin), &path);
        assert_eq!(status, 200, "{path}: {body}");
        let account = house.stub.account(COLLEAGUE).to_string();
        for named in [&me, &handle, &account, &colleague, &player] {
            assert!(!body.contains(named.as_str()), "{path} names {named}");
        }
        assert!(!body.contains("127.0.0.1"), "{path} names an address");
    }

    // The one who gave the order is told of nobody else's, and the other of one.
    let told: Today = answer(&house, &admin, &Question::Today { since: None });
    let orders = told.orders.expect("a colleague's order");
    assert_eq!(orders.orders, 1, "what was never written is none");
    assert_eq!(told.starts.len(), 1);
    assert!(!told.starts[0].update, "the first start of all");
    assert!(told.new_errors.iter().any(|new| new.status == Some(503)));
    assert!(told.backup.is_none() && !told.backups);
    let own: Today = answer(&house, &colleague, &Question::Today { since: None });
    assert_eq!(own.orders, None);
    // Whoever was here a moment ago has missed nothing.
    let now = time::OffsetDateTime::now_utc().unix_timestamp() + 1;
    tokio::time::sleep(Duration::from_secs(2)).await;
    let since: Today = answer(&house, &admin, &Question::Today { since: Some(now) });
    assert!(since.orders.is_none() && since.starts.is_empty() && since.new_errors.is_empty());
}

/// The console's own hand goes ahead where nobody can write its order down, and
/// the log says that it did: which order, and nobody's account.
#[tokio::test(flavor = "multi_thread")]
async fn an_unwritten_order_names_nobody_in_the_log() {
    let (house, console) = House::with_console("administration_unwritten");
    let player = linked(&house.gw, &house.stub, PLAYER);
    let me = account_of(&house, &player);
    let admin = house.admin();
    house.gw.sql("ALTER TABLE audit RENAME TO audit_gone");
    let done = console_ban(console, &me);
    assert!(done.starts_with("HTTP/1.1 2"), "{done}");
    house.gw.sql("ALTER TABLE audit_gone RENAME TO audit");
    let banned = "SELECT count(*) FROM account_ban";
    assert_eq!(house.gw.scalar(banned), 1);
    let said: Log = answer(&house, &admin, &log(Level::Info, "account.ban"));
    assert_eq!(said.lines.len(), 1, "{said:?}");
    assert_eq!(said.lines[0].level, Level::Warn);
    assert_eq!(said.lines[0].part, "baylee_gateway::orders");
    let (_, all) = house.get(Some(&admin), &log(Level::Info, "").path());
    assert!(!all.contains(&me) && !all.contains("a test"), "{all}");
}

/// A backup nobody made is a notice, for as long as it is so.
#[tokio::test(flavor = "multi_thread")]
async fn a_backup_that_is_missing_wants_somebody() {
    let dir = tempfile::tempdir().expect("a directory");
    let stamp = dir.path().join("backup.json");
    let house = House::with(
        "administration_notice",
        &[("BAYLEE_BACKUP_STAMP", stamp.display().to_string())],
    );
    let admin = house.admin();
    let told = soon("the missing backup is noticed", || {
        let told: Today = answer(&house, &admin, &Question::Today { since: None });
        told.notices
            .iter()
            .any(|of| of.rule == Rule::Backup)
            .then_some(told)
    })
    .await;
    let mut notices = told.notices.iter();
    let notice = notices.find(|of| of.rule == Rule::Backup).expect("found");
    assert!(notice.grave && notice.value.is_none() && notice.since.is_some());
    assert!(told.backups && told.backup.is_none());
}
