//! The firewall step by hand, for `docs/play/lan-party.md` §"To try on
//! Windows".
//!
//! `by_hand rule | lines | allow | forget [<program>]`. `lines` prints what Windows
//! keeps about our port and the program, which is this one unless another is named.

use baylee_party_firewall::Firewall;
use std::path::PathBuf;

fn main() {
    let mut words = std::env::args().skip(1);
    let word = words.next();
    let program = words.next().map_or_else(
        || std::env::current_exe().expect("where this program is"),
        PathBuf::from,
    );
    let firewall = Firewall::of(program);
    match word.as_deref() {
        Some("rule") => println!("{:?}", firewall.rule(None)),
        Some("allow") => println!("{:?}", firewall.allow()),
        Some("forget") => println!("{:?}", firewall.forget()),
        Some("lines") => firewall.lines().iter().for_each(|line| println!("{line}")),
        _ => eprintln!("by_hand rule | lines | allow | forget [<program>]"),
    }
}
