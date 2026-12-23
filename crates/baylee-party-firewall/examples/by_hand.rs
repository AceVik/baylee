//! The firewall step by hand, for `docs/lan-party.md` §"To try on Windows".
//!
//! `by_hand rule | lines | allow | forget | listen`. `lines` prints what Windows keeps
//! about our port and this program. `listen` stands in for a party: it takes
//! connections on its port from the network, says from where, and closes them unread.

use baylee_party_firewall::{allow, forget, lines, rule};
use baylee_party_wire::limits::PORT;
use std::net::{Ipv4Addr, TcpListener};

fn main() {
    // Windows makes its rules for the program that listens: here this one.
    let program = std::env::current_exe().expect("where this program is");
    match std::env::args().nth(1).as_deref() {
        Some("rule") => println!("{:?}", rule(&program)),
        Some("allow") => println!("{:?}", allow(&program)),
        Some("forget") => println!("{:?}", forget()),
        Some("lines") => lines(&program).iter().for_each(|line| println!("{line}")),
        Some("listen") => listen(),
        _ => eprintln!("by_hand rule | lines | allow | forget | listen"),
    }
}

fn listen() {
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, PORT)).expect("the port");
    println!("listening on port {PORT}");
    for one in listener.incoming().flatten() {
        println!("reached from {:?}", one.peer_addr());
    }
}
