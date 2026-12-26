//! What players' chats went through before it broke: each test plays one
//! piece of that history with real clients and asks that both sides still
//! read and write afterwards.
use super::client::{Machine, Player, Servers, arrived, line, sent};
use super::{befriend, passes};
use serde_json::json;

/// Two registered players and their machines.
fn two(servers: &Servers) -> [(Player, Machine); 2] {
    ["ada", "ben"].map(|name| (Player::register(servers, name), Machine::new()))
}

#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn what_is_written_to_somebody_who_is_away_waits_for_them() {
    let servers = Servers::stand();
    let [(ada, one), (ben, two)] = two(&servers);
    let (mut a, mut b) = (one.start(), two.start());
    a.sign_in(&servers, &ada, true);
    b.sign_in(&servers, &ben, true);
    befriend((&mut a, &ada), (&mut b, &ben));
    let conv = ada.with(&ben);
    passes(&mut a, &mut b, &conv, "hello Ben");
    b.quit();
    a.say(&conv, "are you there?");
    a.until("it is sent", |s| sent(s, &conv, "are you there?"));
    a.quit();

    let mut b = two.start();
    b.sign_in(&servers, &ben, true);
    b.until("it waited for Ben", |s| arrived(s, &conv, "are you there?"));
    b.until("what was said before is kept", |s| {
        arrived(s, &conv, "hello Ben")
    });
    b.say(&conv, "now I am");
    b.until("it is sent", |s| sent(s, &conv, "now I am"));
    let mut a = one.start();
    a.sign_in(&servers, &ada, true);
    a.until("it waited for Ada", |s| arrived(s, &conv, "now I am"));
    passes(&mut a, &mut b, &conv, "good");
    passes(&mut b, &mut a, &conv, "very good");
}

#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn a_player_who_moves_to_another_machine_and_back_keeps_their_chat() {
    let servers = Servers::stand();
    let [(ada, one), (ben, two)] = two(&servers);
    let other = Machine::new();
    let (mut a, mut b) = (one.start(), two.start());
    a.sign_in(&servers, &ada, true);
    b.sign_in(&servers, &ben, true);
    befriend((&mut a, &ada), (&mut b, &ben));
    let conv = ada.with(&ben);
    passes(&mut a, &mut b, &conv, "from the first machine");

    // Central knows one session of an account: the first machine's ends.
    let mut second = other.start();
    second.sign_in(&servers, &ada, true);
    second.until("the archive came along", |s| {
        sent(s, &conv, "from the first machine")
    });
    passes(&mut second, &mut b, &conv, "from the second machine");
    passes(&mut b, &mut second, &conv, "I read you there");

    // Back at the first machine, whose client was never closed.
    a.until("its session ended", |s| s["signed_in"] == false);
    a.sign_in(&servers, &ada, true);
    a.until("what the second machine wrote", |s| {
        line(s, &conv, "from the second machine").is_some()
    });
    passes(&mut a, &mut b, &conv, "back again");
    passes(&mut b, &mut a, &conv, "welcome back");
}

#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn a_session_replaced_while_the_chat_opens_opens_it_again() {
    let servers = Servers::stand();
    let [(ada, one), (ben, two)] = two(&servers);
    servers.befriend(&ada, &ben);
    let mut b = two.start();
    b.sign_in(&servers, &ben, true);
    let mut a = one.start();
    a.log_in(&servers, &ada, true);
    // The same account signs in once more before the chat stood: the first
    // session is gone while the archive is being read with it.
    let mut elsewhere = Machine::new().start();
    elsewhere.log_in(&servers, &ada, true);
    elsewhere.quit();
    a.until("its session ended", |s| s["signed_in"] == false);
    a.sign_in(&servers, &ada, true);
    let conv = ada.with(&ben);
    passes(&mut a, &mut b, &conv, "hello Ben");
    passes(&mut b, &mut a, &conv, "hello Ada");
}

#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn a_clock_that_is_wrong_neither_silences_nor_deafens() {
    let servers = Servers::stand();
    for minutes in [61, -61] {
        let [(ada, one), (ben, two)] = two(&servers);
        servers.befriend(&ada, &ben);
        let (mut a, mut b) = (one.start(), two.start_with_clock(minutes));
        a.sign_in(&servers, &ada, true);
        b.sign_in(&servers, &ben, true);
        let conv = ada.with(&ben);
        passes(&mut a, &mut b, &conv, "what time is it?");
        passes(&mut b, &mut a, &conv, "about noon");
    }
}

#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn a_friend_written_to_before_they_ever_had_chat_reads_it_and_answers() {
    let servers = Servers::stand();
    let [(ada, one), (ben, two)] = two(&servers);
    servers.befriend(&ada, &ben);
    let mut a = one.start();
    a.sign_in(&servers, &ada, true);
    let conv = ada.with(&ben);
    a.say(&conv, "hello Ben");
    a.until("the line stands", |s| line(s, &conv, "hello Ben").is_some());
    std::thread::sleep(std::time::Duration::from_secs(3));

    let mut b = two.start();
    b.sign_in(&servers, &ben, true);
    b.say(&conv, "hello Ada");
    b.until("it is sent", |s| sent(s, &conv, "hello Ada"));
    a.until("Ben's first words arrive", |s| {
        arrived(s, &conv, "hello Ada")
    });
    a.until("the line waited for Ben's keys", |s| {
        sent(s, &conv, "hello Ben")
    });
    b.until("Ada's first words arrive", |s| {
        arrived(s, &conv, "hello Ben")
    });
}

#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn a_friend_looked_up_before_they_ever_had_chat_is_written_to_after_a_restart() {
    let servers = Servers::stand();
    let [(ada, one), (ben, two)] = two(&servers);
    servers.befriend(&ada, &ben);
    let mut a = one.start();
    a.sign_in(&servers, &ada, true);
    let conv = ada.with(&ben);
    a.say(&conv, "lost with the first client");
    std::thread::sleep(std::time::Duration::from_secs(3));
    a.quit();

    let mut b = two.start();
    b.sign_in(&servers, &ben, true);
    let mut a = one.start();
    a.sign_in(&servers, &ada, true);
    passes(&mut a, &mut b, &conv, "hello Ben");
    passes(&mut b, &mut a, &conv, "hello Ada");
}

#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn a_friend_with_a_new_vault_is_read_and_written_to_at_once() {
    let servers = Servers::stand();
    let [(ada, one), (ben, two)] = two(&servers);
    servers.befriend(&ada, &ben);
    let (mut a, mut b) = (one.start(), two.start());
    a.sign_in(&servers, &ada, true);
    b.sign_in(&servers, &ben, true);
    let conv = ada.with(&ben);
    passes(&mut a, &mut b, &conv, "hello Ben");
    passes(&mut b, &mut a, &conv, "hello Ada");
    b.quit();
    servers.new_vault(&ben);

    let mut b = Machine::new().start();
    b.sign_in(&servers, &ben, true);
    passes(&mut b, &mut a, &conv, "I lost my password");
    passes(&mut a, &mut b, &conv, "never mind");
}

/// Baylee Central carries no message of an account without a display name:
/// the window's head says so, and the chat stands once the name is chosen.
#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn an_account_without_a_chosen_name_is_told_so_and_writes_once_it_has_one() {
    let servers = Servers::stand();
    let (ada, ben) = (
        Player::nameless(&servers, "ada"),
        Player::register(&servers, "ben"),
    );
    servers.befriend(&ada, &ben);
    let (one, two) = (Machine::new(), Machine::new());
    let (mut a, mut b) = (one.start(), two.start());
    b.sign_in(&servers, &ben, true);
    a.log_in(&servers, &ada, true);
    a.until("the head says what is missing", |s| {
        s["trouble"] == "NoName"
    });
    let conv = ada.with(&ben);
    a.say(&conv, "hello Ben");

    let name = format!("Ada{}", &ada.tag[..4]);
    a.tell(&json!({ "do": "choose_name", "name": name }));
    a.until("the line waited for the name", |s| {
        sent(s, &conv, "hello Ben")
    });
    b.until("it arrives", |s| arrived(s, &conv, "hello Ben"));
    passes(&mut b, &mut a, &conv, "hello Ada");
}

/// "Check chat" asks the services themselves: it finds nothing where the chat
/// works, and names the friend who has none.
#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn the_check_of_the_chat_says_what_is_so() {
    let servers = Servers::stand();
    let [(ada, one), (ben, two)] = two(&servers);
    let cleo = Player::register(&servers, "cleo");
    servers.befriend(&ada, &cleo);
    let (mut a, mut b) = (one.start(), two.start());
    a.sign_in(&servers, &ada, true);
    b.sign_in(&servers, &ben, true);
    befriend((&mut a, &ada), (&mut b, &ben));
    let conv = ada.with(&ben);
    passes(&mut a, &mut b, &conv, "hello Ben");
    passes(&mut b, &mut a, &conv, "hello Ada");
    a.tell(&json!({ "do": "check", "tag": ben.tag }));
    let done = a.until("every step works", |s| {
        ["service", "device", "inbox", "keys", "sealing"]
            .iter()
            .all(|step| s["check"][step] == "works")
    });
    for step in ["sent", "received"] {
        let said = done["check"][step].as_str().unwrap();
        assert!(said.ends_with("min ago"), "{step}: {said}");
    }
    a.tell(&json!({ "do": "check", "tag": cleo.tag }));
    a.until("Cleo never opened the chat", |s| {
        s["check"]["keys"] == "fails: NoChatYet" && s["check"]["inbox"] == "works"
    });
}

/// Somebody compared the safety number: a new key does not go unnoticed, and
/// it stops nobody from reading.
#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn a_verified_friend_with_a_new_vault_is_read_and_asked_about_once() {
    let servers = Servers::stand();
    let [(ada, one), (ben, two)] = two(&servers);
    servers.befriend(&ada, &ben);
    let (mut a, mut b) = (one.start(), two.start());
    a.sign_in(&servers, &ada, true);
    b.sign_in(&servers, &ben, true);
    let conv = ada.with(&ben);
    passes(&mut a, &mut b, &conv, "hello Ben");
    let verified = a.tell(&json!({ "do": "verify", "tag": ben.tag }));
    assert_eq!(verified["verified"], true);
    passes(&mut a, &mut b, &conv, "I compared your number");
    b.quit();
    servers.new_vault(&ben);

    let mut b = Machine::new().start();
    b.sign_in(&servers, &ben, true);
    passes(&mut b, &mut a, &conv, "is it still me?");
    let read = a.until("it is marked", |s| {
        line(s, &conv, "is it still me?").is_some_and(|line| line["unchecked"] == true)
    });
    assert_eq!(asks(&read, &conv), None, "reading asks nothing");
    a.say(&conv, "I will ask");
    let asked = a.until("sending asks", |s| asks(s, &conv).is_some());
    assert_eq!(asks(&asked, &conv).as_deref(), Some(&*ben.tag));
    a.tell(&json!({ "do": "use_new_keys", "conv": conv }));
    a.until("it goes", |s| sent(s, &conv, "I will ask"));
    b.until("it arrives", |s| arrived(s, &conv, "I will ask"));
    passes(&mut a, &mut b, &conv, "and never again");
    // The other way there never was anything to ask.
    passes(&mut b, &mut a, &conv, "good");
}

/// Whose new key a line of `conv` asks about.
fn asks(state: &serde_json::Value, conv: &str) -> Option<String> {
    let held = state["conversations"].as_array()?;
    let held = held.iter().find(|held| held["id"] == conv)?;
    held["asks"].as_str().map(ToOwned::to_owned)
}

/// A group is sealed for everybody in it, whoever is away.
#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn a_group_of_three_reads_each_other_and_waits_for_the_one_away() {
    let servers = Servers::stand();
    let players = ["ada", "ben", "cleo"].map(|name| Player::register(&servers, name));
    servers.befriend(&players[0], &players[1]);
    servers.befriend(&players[0], &players[2]);
    let machines = [Machine::new(), Machine::new(), Machine::new()];
    let [mut a, mut b, mut c] = [0, 1, 2].map(|at| {
        let mut client = machines[at].start();
        client.sign_in(&servers, &players[at], true);
        client
    });
    a.tell(&json!({ "do": "new_group", "name": "Friday" }));
    let stands = a.until("the group stands", |s| {
        s["groups"]
            .as_array()
            .is_some_and(|groups| !groups.is_empty())
    });
    let id = stands["groups"][0]["id"].as_str().unwrap().to_owned();
    for (client, player) in [(&mut b, &players[1]), (&mut c, &players[2])] {
        a.tell(&json!({ "do": "invite_to_group", "id": id, "tag": player.tag }));
        client.until("the invitation arrives", |s| {
            s["group_invites"]
                .as_array()
                .is_some_and(|ids| ids.contains(&json!(id)))
        });
        client.tell(&json!({ "do": "join_group", "id": id }));
    }
    for client in [&mut a, &mut b, &mut c] {
        client.until("everybody is in", |s| s["groups"][0]["members"] == 3);
    }
    let conv = format!("grp:{id}");
    passes(&mut a, &mut b, &conv, "Ada to all");
    c.until("it arrives", |s| arrived(s, &conv, "Ada to all"));
    // Ben and Cleo are no contacts of each other.
    passes(&mut b, &mut c, &conv, "Ben to all");
    c.quit();
    passes(&mut a, &mut b, &conv, "Cleo is away");
    let mut c = machines[2].start();
    c.sign_in(&servers, &players[2], true);
    c.until("it waited for Cleo", |s| arrived(s, &conv, "Cleo is away"));
    passes(&mut c, &mut a, &conv, "I am back");
    b.until("it arrives", |s| arrived(s, &conv, "I am back"));
}

#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn the_account_alone_is_enough_without_any_gateway() {
    let servers = Servers::stand();
    let [(ada, one), (ben, two)] = two(&servers);
    servers.befriend(&ada, &ben);
    let (mut a, mut b) = (one.start(), two.start());
    a.sign_in(&servers, &ada, false);
    b.sign_in(&servers, &ben, false);
    let conv = ada.with(&ben);
    passes(&mut a, &mut b, &conv, "hello Ben");
    passes(&mut b, &mut a, &conv, "hello Ada");
    // Entering a gateway later leaves the personal chat as it stands.
    let entered = b.tell(&json!({ "do": "enter", "gateway": servers.gateway }));
    assert_eq!(entered["entered"], true);
    b.until("the gateway admits Ben", |s| s["at_gateway"] == true);
    passes(&mut b, &mut a, &conv, "I am at a gateway now");
    passes(&mut a, &mut b, &conv, "I am not");
}
