//! The chat of a table, which the gateway carries and whose keys it lists.
use super::client::{Client, Machine, Player, Servers, arrived, sent};
use serde_json::{Value, json};

/// A deck to sit down with.
fn deck(client: &mut Client) -> String {
    let made = client.gateway(
        "POST",
        "/decks",
        &json!({ "name": "d", "cards": ["40 Forest", "20 Swamp"] }),
    );
    made["deck_id"].as_str().unwrap().to_owned()
}

/// Opens a waiting room and seats everybody; the table's conversation.
pub(super) fn sit_down(clients: &mut [&mut Client]) -> String {
    let seats = clients.len();
    let (host, guests) = clients.split_first_mut().unwrap();
    let deck_id = deck(host);
    let room = host.gateway(
        "POST",
        "/lobby/games",
        &json!({ "deck_id": deck_id, "seats": seats, "name": "Chat" }),
    );
    let game = room["game_id"].as_str().unwrap().to_owned();
    for guest in guests {
        let deck_id = deck(guest);
        guest.gateway(
            "POST",
            &format!("/lobby/games/{game}/join"),
            &json!({ "deck_id": deck_id }),
        );
    }
    let conv = format!("tbl:{game}");
    for client in clients {
        client.tell(&json!({ "do": "tables" }));
        client.until("the table's chat stands with everybody", |s| {
            s["table"] == game.as_str() && members(s, &conv) == seats
        });
    }
    conv
}

/// How many people the client knows in `conv`.
fn members(state: &Value, conv: &str) -> usize {
    state["conversations"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|held| held["id"] == conv)
        .and_then(|held| held["members"].as_u64())
        .and_then(|members| usize::try_from(members).ok())
        .unwrap_or_default()
}

/// `text` from the first is taken and arrives at all the others.
pub(super) fn everybody_reads(clients: &mut [&mut Client], from: usize, conv: &str, text: &str) {
    clients[from].say(conv, text);
    clients[from].until("it is sent", |s| sent(s, conv, text));
    for (at, client) in clients.iter_mut().enumerate() {
        if at != from {
            client.until("it arrives", |s| arrived(s, conv, text));
        }
    }
}

#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn three_at_a_table_read_each_other_though_one_has_old_devices_there() {
    let servers = Servers::stand();
    let players = ["ada", "ben", "cleo"].map(|name| Player::register(&servers, name));
    let machines = [Machine::new(), Machine::new(), Machine::new()];
    let [mut a, mut b, mut c] = [0, 1, 2].map(|at| {
        let mut client = machines[at].start();
        client.sign_in(&servers, &players[at], true);
        client
    });
    for seed in 1..=2 {
        let made = a.tell(&json!({ "do": "old_device", "seed": seed_of(&players[0], seed) }));
        assert_eq!(made["status"], 201, "{made}");
    }
    let mut table = [&mut a, &mut b, &mut c];
    let conv = sit_down(&mut table);
    everybody_reads(&mut table, 1, &conv, "Ben speaks first");
    everybody_reads(&mut table, 0, &conv, "then Ada, who has old devices");
    everybody_reads(&mut table, 2, &conv, "then Cleo");
    everybody_reads(&mut table, 1, &conv, "and Ben again");
}

#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn five_old_devices_leave_room_for_the_table_s_chat() {
    let servers = Servers::stand();
    let players = ["ada", "ben"].map(|name| Player::register(&servers, name));
    let machines = [Machine::new(), Machine::new()];
    // The gateway knows the account with the five devices of its earlier
    // installations and not with this one: the next start finds no room.
    let mut a = machines[0].start();
    a.sign_in(&servers, &players[0], true);
    let own = a.state()["device"].as_str().unwrap().to_owned();
    a.quit();
    servers.gateway_sql(&format!("DELETE FROM social_device WHERE id = '{own}'"));
    for nth in 1..=5 {
        servers.old_device(&players[0], seed_of(&players[0], nth));
    }
    assert_eq!(servers.devices_at_gateway(&players[0].tag), 5);
    let mut a = machines[0].start();
    a.sign_in(&servers, &players[0], true);
    let mut b = machines[1].start();
    b.sign_in(&servers, &players[1], true);
    let mut table = [&mut a, &mut b];
    let conv = sit_down(&mut table);
    everybody_reads(&mut table, 0, &conv, "is there room for me?");
    everybody_reads(&mut table, 1, &conv, "there is");
    assert_eq!(servers.devices_at_gateway(&players[0].tag), 1);
}

/// An account's devices from October were registered under the tag it had at
/// this gateway then; since Baylee Central it has Central's, which their
/// statements do not name.
#[test]
#[ignore = "needs the servers of cargo dev central chat"]
fn devices_from_under_an_older_tag_silence_nobody() {
    let servers = Servers::stand();
    let players = ["ada", "ben", "cleo"].map(|name| Player::register(&servers, name));
    let machines = [Machine::new(), Machine::new(), Machine::new()];
    let mut a = machines[0].start();
    a.sign_in(&servers, &players[0], true);
    let now = u32::from_str_radix(&players[0].tag, 16).unwrap();
    let then = now ^ 0x4000_0000;
    let retag = |from: u32, to: u32| {
        servers.gateway_sql(&format!("UPDATE account SET tag = {to} WHERE tag = {from}"));
    };
    retag(now, then);
    for seed in 1..=2 {
        let made = a.tell(&json!({
            "do": "old_device",
            "seed": seed_of(&players[0], seed),
            "tag": format!("{then:04x}"),
        }));
        assert_eq!(made["status"], 201, "{made}");
    }
    a.quit();
    assert_eq!(servers.devices_at_gateway(&format!("{then:04x}")), 2);
    // The next sign-in takes Central's tag again, as every one does.
    let mut a = machines[0].start();
    a.sign_in(&servers, &players[0], true);
    let [mut b, mut c] = [1, 2].map(|at| {
        let mut client = machines[at].start();
        client.sign_in(&servers, &players[at], true);
        client
    });
    let mut table = [&mut a, &mut b, &mut c];
    let conv = sit_down(&mut table);
    everybody_reads(&mut table, 1, &conv, "Ben speaks first");
    everybody_reads(&mut table, 0, &conv, "then Ada, who was here before");
    everybody_reads(&mut table, 2, &conv, "then Cleo");
    assert_eq!(servers.devices_at_gateway(&players[0].tag), 1);
}

/// Keys no other account of the run has.
fn seed_of(player: &Player, nth: u64) -> u64 {
    (u64::from_str_radix(&player.tag, 16).unwrap() << 8) | nth
}
