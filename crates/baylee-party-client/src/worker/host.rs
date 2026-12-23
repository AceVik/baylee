//! A host before the party is open: Windows' firewall, then the program.

use super::helm::{self, Helm};
use super::wall::look;
use super::{Desk, Left, inside};
use crate::page::{Firewall, InTheWay, NotOpen, Page, Question};
use crate::{Hosted, Press};
use baylee_party_firewall as wall;
use baylee_party_guest::Inside;
use baylee_party_wire::host::Begin;
use std::net::SocketAddr;

/// A party that a program holds open: how to order it about, where it is, and the
/// host's own pass.
pub(super) type Opened = (Helm, SocketAddr, Inside);

/// Opens a party with `open`, as soon as `firewall` lets guests through.
pub(super) async fn host(
    mut desk: Desk,
    party: Hosted,
    firewall: Option<wall::Firewall>,
    mut open: impl AsyncFnMut(&Begin) -> Result<Opened, NotOpen>,
) -> Result<(), Left> {
    let begin = helm::begin(&party.party, &party.host);
    loop {
        if let Some(firewall) = &firewall {
            through_the_firewall(&mut desk, firewall).await?;
        }
        desk.show(Page::Opening);
        match desk.during(open(&begin)).await? {
            Ok((helm, address, me)) => {
                let host = inside::Host::new(helm, party.records, firewall);
                return inside::stay(desk, address, me, Some(host)).await;
            }
            Err(why) => desk.show(Page::NotOpen(why)),
        }
        desk.until(|press| *press == Press::Again).await?;
    }
}

/// Comes back when guests can reach the program, and only then.
async fn through_the_firewall(desk: &mut Desk, firewall: &wall::Firewall) -> Result<(), Left> {
    let mut question = Question::NotYet;
    loop {
        let Some(rule) = desk.during(look(firewall.clone(), None)).await? else {
            return Ok(());
        };
        let asks = matches!(rule, InTheWay::Missing | InTheWay::Blocked);
        if !asks {
            question = Question::NotYet;
        }
        desk.show(Page::Firewall(Firewall { rule, question }));
        if !asks {
            // Nothing Windows could ask about. The player changes it, and then it is
            // looked at again.
            desk.until(|press| *press == Press::Again).await?;
            continue;
        }
        desk.until(|press| *press == Press::Allow).await?;
        desk.show(Page::Firewall(Firewall {
            rule,
            question: Question::Asking,
        }));
        let asked = firewall.clone();
        let asked = tokio::task::spawn_blocking(move || asked.allow());
        // After a yes that worked the next look finds nothing in the way.
        question = match desk.during(asked).await? {
            Ok(Ok(())) => Question::NotYet,
            Ok(Err(_)) | Err(_) => Question::No,
        };
    }
}
