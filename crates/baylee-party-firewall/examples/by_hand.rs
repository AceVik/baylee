//! The firewall step by hand, for `docs/lan-party.md` §"To try on Windows".
//!
//! `by_hand rule | allow | forget | listen`. The last one stands in for a party:
//! it takes connections on its port from the network, says from where, and closes
//! them unread.

use baylee_party_firewall::{allow, forget, rule};
use baylee_party_wire::limits::PORT;
use std::net::{Ipv4Addr, Ipv6Addr, TcpListener};
use std::thread;

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("rule") => println!("{:?}", rule()),
        Some("allow") => println!("{:?}", allow()),
        Some("forget") => println!("{:?}", forget()),
        Some("listen") => listen(),
        _ => eprintln!("by_hand rule | allow | forget | listen"),
    }
}

fn listen() {
    let open = [
        TcpListener::bind((Ipv6Addr::UNSPECIFIED, PORT)),
        TcpListener::bind((Ipv4Addr::UNSPECIFIED, PORT)),
    ];
    let threads: Vec<_> = open
        .into_iter()
        .filter_map(|listener| {
            let listener = listener.inspect_err(|why| eprintln!("{why}")).ok()?;
            println!("listening on {}", listener.local_addr().ok()?);
            Some(thread::spawn(move || {
                for one in listener.incoming().flatten() {
                    println!("reached from {:?}", one.peer_addr());
                }
            }))
        })
        .collect();
    for thread in threads {
        let _ = thread.join();
    }
}
