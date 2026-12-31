use super::*;

/// The order as the gateway writes it, in the words of its own types, and read
/// here: neither side has a word the other does not know the same way.
#[test]
fn both_sides_read_an_order_alike() {
    use baylee_companions::order::{Order, Restarts, What};
    let version = "0.6.1".parse::<semver::Version>().unwrap();
    for (what, want) in [
        (What::Backup, Want::Backup),
        (
            What::Restart {
                part: Restarts::Agent,
            },
            Want::Agent,
        ),
        (
            What::Restart {
                part: Restarts::Gateway,
            },
            Want::Gateway,
        ),
        (What::Look, Want::Other),
        (What::Back { version }, Want::Other),
    ] {
        let order = Order {
            id: "0198-a".into(),
            what,
        };
        let text = serde_json::to_string(&order).unwrap();
        assert_eq!(parse(&text), Some(("0198-a".into(), want)), "{text}");
    }
}

#[test]
fn both_sides_read_an_answer_alike() {
    use baylee_companions::order::{Answer, Refused};
    let dir = tempfile::tempdir().unwrap();
    let places = Places {
        orders: dir.path().join("in"),
        answers: dir.path().to_owned(),
        state: dir.path().to_owned(),
        etc: dir.path().to_owned(),
        deploy_lock: dir.path().join("lock"),
        backup_lock: dir.path().join("backup"),
        lasts: Duration::ZERO,
        says_it: Duration::ZERO,
    };
    for (no, refused) in [
        (No::Unknown, Refused::Unknown),
        (No::Busy, Refused::Busy),
        (No::Operator, Refused::Operator),
        (No::Games, Refused::Games),
        (No::Often, Refused::Often),
        (No::Disk, Refused::Disk),
    ] {
        answer(&places, "7", Some(no));
        assert_eq!(
            Answer::to("7", dir.path()).unwrap().refused,
            Some(refused),
            "{no:?}"
        );
    }
    answer(&places, "8", None);
    assert_eq!(Answer::to("8", dir.path()).unwrap().refused, None);
}

#[test]
fn what_is_no_order_is_not_guessed() {
    for text in [
        "",
        "backup",
        "[]",
        r#"{"id":"1"}"#,
        r#"{"what":"backup"}"#,
        r#"{"id":"","what":"backup"}"#,
        r#"{"id":"../1","what":"backup"}"#,
        r#"{"id":1,"what":"backup"}"#,
        r#"{"id":"1","what":"backup","as":"root"}"#,
    ] {
        assert_eq!(parse(text), None, "{text}");
    }
    for text in [
        r#"{"id":"1","what":"reboot"}"#,
        r#"{"id":"1","what":{"restart":{"part":"sshd"}}}"#,
        r#"{"id":"1","what":{"restart":{"part":"agent","unit":"sshd"}}}"#,
        r#"{"id":"1","what":{"restart":{"part":"agent"},"backup":{}}}"#,
    ] {
        assert_eq!(parse(text), Some(("1".into(), Want::Other)), "{text}");
    }
}
