//! An older client beside this one, and what one left on the disk.
//! `cargo dev central chat --old-client <its test program>` says where it
//! is; without it these have nothing to run and say so.
use super::client::{Client, Machine, Player, Servers, arrived, line, sent};
use super::passes;
use super::tables::{everybody_reads, sit_down};
use serde_json::json;
use std::path::PathBuf;

/// The old client's test program, where one was given.
fn old_client() -> Option<PathBuf> {
    let old = std::env::var_os("BAYLEE_CHAT_OLD_CLIENT").map(PathBuf::from);
    if old.is_none() {
        eprintln!("no old client was given (--old-client): nothing was tested");
    }
    old
}

fn started(machine: &Machine, program: &std::path::Path) -> Client {
    machine.start_program(program, &[])
}

#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn an_old_client_and_this_one_read_each_other() {
    let Some(old) = old_client() else { return };
    let servers = Servers::stand();
    let players = ["ada", "ben", "cleo"].map(|name| Player::register(&servers, name));
    let machines = [Machine::new(), Machine::new(), Machine::new()];
    servers.befriend(&players[0], &players[1]);
    let mut a = started(&machines[0], &old);
    let (mut b, mut c) = (machines[1].start(), machines[2].start());
    for (client, player) in [&mut a, &mut b, &mut c].into_iter().zip(&players) {
        client.sign_in(&servers, player, true);
    }
    let conv = players[0].with(&players[1]);
    passes(&mut a, &mut b, &conv, "from the old one");
    passes(&mut b, &mut a, &conv, "from the new one");
    b.quit();
    a.say(&conv, "while you were away");
    a.until("it is sent", |s| sent(s, &conv, "while you were away"));
    let mut b = machines[1].start();
    b.sign_in(&servers, &players[1], true);
    b.until("it waited", |s| arrived(s, &conv, "while you were away"));

    let mut table = [&mut a, &mut b, &mut c];
    let conv = sit_down(&mut table);
    everybody_reads(&mut table, 0, &conv, "the old one at the table");
    everybody_reads(&mut table, 1, &conv, "a new one");
    everybody_reads(&mut table, 2, &conv, "and another");
}

/// What the old client kept back, as one up to 0.5.2 does, stands and goes with
/// this one's first start: nobody was compared by hand, so nothing waits for a
/// hand. An old client that holds nothing back moves over the same way.
#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn what_an_old_client_held_back_is_shown_and_sent_by_this_one() {
    let Some(old) = old_client() else { return };
    let servers = Servers::stand();
    let [ada, ben] = ["ada", "ben"].map(|name| Player::register(&servers, name));
    servers.befriend(&ada, &ben);
    let (one, two) = (Machine::new(), Machine::new());
    let (mut a, mut b) = (started(&one, &old), two.start());
    a.sign_in(&servers, &ada, true);
    b.sign_in(&servers, &ben, true);
    let conv = ada.with(&ben);
    passes(&mut a, &mut b, &conv, "in the old days");
    passes(&mut b, &mut a, &conv, "they were good");
    b.quit();
    servers.new_vault(&ben);
    let mut b = Machine::new().start();
    b.sign_in(&servers, &ben, true);
    b.say(&conv, "do you hear me?");
    b.until("it is sent", |s| sent(s, &conv, "do you hear me?"));
    // The old client hears of the new key and holds what it signed.
    a.say(&conv, "Ben?");
    std::thread::sleep(std::time::Duration::from_secs(5));
    let held = a.state();
    // Only a client up to 0.5.2 holds them; a later one has shown the line
    // and sent its own, and all of the move after it is the same.
    if arrived(&held, &conv, "do you hear me?") {
        a.until("nor does it hold its own", |s| sent(s, &conv, "Ben?"));
    } else {
        assert!(!sent(&held, &conv, "Ben?"), "{held:#}");
    }
    a.quit();

    let mut a = one.start();
    a.sign_in(&servers, &ada, true);
    a.until("what was held is shown", |s| {
        arrived(s, &conv, "do you hear me?")
    });
    for said in ["in the old days", "they were good"] {
        assert!(line(&a.state(), &conv, said).is_some(), "{said} is kept");
    }
    passes(&mut a, &mut b, &conv, "now I do");
    passes(&mut b, &mut a, &conv, "at last");

    // Back to the old client, as somebody without the update has it on a
    // second computer: what this one wrote is readable there.
    a.quit();
    let mut a = started(&one, &old);
    a.sign_in(&servers, &ada, true);
    a.until("the old client reads the same archive", |s| {
        sent(s, &conv, "now I do") && arrived(s, &conv, "at last")
    });
}

/// Somebody whose other computer still has 0.5.2: an archive this client wrote
/// opens there, and a line that waits here still goes afterwards. Over the same
/// disk the old one opens, reads and writes too, but knows no lines that wait
/// and forgets them (`docs/client.md` §"Friends and chat").
#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn an_old_client_opens_what_this_one_left() {
    let Some(old) = old_client() else { return };
    let servers = Servers::stand();
    let [ada, ben, cleo] = ["ada", "ben", "cleo"].map(|name| Player::register(&servers, name));
    servers.befriend(&ada, &ben);
    servers.befriend(&ada, &cleo);
    let (one, other, two) = (Machine::new(), Machine::new(), Machine::new());
    let (mut a, mut b) = (one.start(), two.start());
    a.sign_in(&servers, &ada, true);
    b.sign_in(&servers, &ben, true);
    let (with_ben, with_cleo) = (ada.with(&ben), ada.with(&cleo));
    passes(&mut a, &mut b, &with_ben, "from the new one");
    a.say(&with_cleo, "hello Cleo");
    let waits = |s: &serde_json::Value| {
        line(s, &with_cleo, "hello Cleo").is_some_and(|line| line["state"] == "pending")
    };
    a.until("it waits for Cleo's first sign-in", waits);
    a.tell(&json!({ "do": "close", "conv": with_ben }));
    std::thread::sleep(std::time::Duration::from_secs(5));
    a.quit();

    let mut round = |machine: &Machine, place: &str| {
        let mut a = started(machine, &old);
        a.sign_in(&servers, &ada, true);
        a.until("the old client opened it", |s| {
            sent(s, &with_ben, "from the new one")
        });
        let (says, reads) = (format!("old, {place}"), format!("read, {place}"));
        passes(&mut a, &mut b, &with_ben, &says);
        passes(&mut b, &mut a, &with_ben, &reads);
        a.quit();
        let mut a = one.start();
        a.sign_in(&servers, &ada, true);
        a.until("what the old one wrote is here", |s| {
            sent(s, &with_ben, &says) && arrived(s, &with_ben, &reads)
        });
        a
    };
    let mut a = round(&other, "elsewhere");
    a.until("the line still waits", waits);
    let mut c = Machine::new().start();
    c.sign_in(&servers, &cleo, true);
    // Her words bring her keys at once; without them it takes a minute.
    c.say(&with_cleo, "who is there?");
    a.until("the line that waited goes", |s| {
        sent(s, &with_cleo, "hello Cleo")
    });
    c.until("and arrives", |s| arrived(s, &with_cleo, "hello Cleo"));
    a.tell(&json!({ "do": "close", "conv": with_ben }));
    std::thread::sleep(std::time::Duration::from_secs(5));
    a.quit();

    let mut a = round(&one, "over the same disk");
    passes(&mut a, &mut b, &with_ben, "and the new one goes on");
    passes(&mut c, &mut a, &with_cleo, "with everybody");
}
