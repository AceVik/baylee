//! A host's page as text, for `docs/play/lan-party.md` §"To try on
//! Windows".
//!
//! It is what the client does, without its screen: the same questions to Windows, the
//! same program, which has to lie beside this one. It says every page once and takes a
//! line for a press: `allow`, `again`, `network <address>`, `end`.

use baylee_party_client::host::Order;
use baylee_party_client::{Door, Hosted, Lan, Page, Press, Way};
use std::sync::mpsc;
use std::time::Duration;

fn main() {
    let mut lan = Lan::host(Hosted {
        party: "Trial".into(),
        host: "Host".into(),
        records: Box::new(|_, _| {}),
    });
    let (typed, lines) = mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(Result::ok) {
            if typed.send(line).is_err() {
                return;
            }
        }
    });
    let mut said = String::new();
    loop {
        lan.poll();
        let words = words(lan.page());
        if words != said {
            println!("{words}");
            said = words;
        }
        if matches!(lan.page(), Page::Over(_)) {
            return;
        }
        match lines.recv_timeout(Duration::from_millis(50)) {
            Ok(line) => match press(line.trim()) {
                Some(press) => lan.press(press),
                None => println!("allow | again | network <address> | end"),
            },
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            // Nobody types any more: the party ends with this program.
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn press(line: &str) -> Option<Press> {
    match line.split_once(' ') {
        None if line == "allow" => Some(Press::Allow),
        None if line == "again" => Some(Press::Again),
        None if line == "end" => Some(Press::Order(Order::End)),
        Some(("network", address)) => {
            let address = address.parse().ok()?;
            Some(Press::Order(Order::Network { address }))
        }
        _ => None,
    }
}

fn words(page: &Page) -> String {
    match page {
        Page::Firewall(firewall) => {
            format!("no party: {:?}, {:?}", firewall.rule, firewall.question)
        }
        Page::NotOpen(why) => format!("no party: {why:?}"),
        Page::Inside(inside) => {
            let here = inside.party.people.iter().filter(|one| one.here).count();
            let door = inside.door.as_ref().map_or_default(at);
            format!("{door}, {here} here")
        }
        page => format!("{page:?}"),
    }
}

fn at(door: &Door) -> String {
    let guests = match door.wall {
        Some(wall) => format!("NOBODY COMES IN: {wall:?}"),
        None => "guests come in".to_owned(),
    };
    let code = match &door.way {
        Way::Open(code) => code.0.as_str(),
        _ => "none",
    };
    let address = door.address().map(|address| address.to_string());
    let address = address.unwrap_or_else(|| "no address".to_owned());
    format!("{guests}; {:?} at {address}, code {code}", door.heard)
}
