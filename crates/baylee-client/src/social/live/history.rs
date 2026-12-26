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

#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn an_account_without_a_chosen_name_writes_too() {
    let servers = Servers::stand();
    let (ada, ben) = (
        Player::nameless(&servers, "ada"),
        Player::register(&servers, "ben"),
    );
    servers.befriend(&ada, &ben);
    let (one, two) = (Machine::new(), Machine::new());
    let (mut a, mut b) = (one.start(), two.start());
    a.sign_in(&servers, &ada, true);
    b.sign_in(&servers, &ben, true);
    let conv = ada.with(&ben);
    passes(&mut a, &mut b, &conv, "hello Ben");
    passes(&mut b, &mut a, &conv, "hello Ada");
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
