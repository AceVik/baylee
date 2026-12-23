//! A host before the party is open: Windows' firewall, then the program.

use super::helm::{self, Helm};
use super::{Desk, Left, inside};
use crate::page::{Firewall, InTheWay, NotOpen, Page, Question};
use crate::{Hosted, Hosting, Lan, Press};
use baylee_party_firewall::{Rule, allow, rule};

pub(super) async fn host(mut desk: Desk, party: Hosted) -> Result<(), Left> {
    let begin = helm::begin(&party.party, &party.host);
    loop {
        let opened = match Lan::hosting() {
            Hosting::Yes => {
                through_the_firewall(&mut desk).await?;
                desk.show(Page::Opening);
                desk.during(Helm::start(&begin)).await?
            }
            Hosting::NotYet | Hosting::No => Err(NotOpen::System),
        };
        match opened {
            Ok((helm, address, me)) => {
                let host = inside::Host::new(helm, party.records);
                return inside::stay(desk, address, me, Some(host)).await;
            }
            Err(why) => desk.show(Page::NotOpen(why)),
        }
        desk.until(|press| *press == Press::Again).await?;
    }
}

/// Comes back when guests can reach the program.
async fn through_the_firewall(desk: &mut Desk) -> Result<(), Left> {
    let Ok(program) = helm::program() else {
        return Ok(());
    };
    let mut question = Question::NotYet;
    loop {
        let path = program.clone();
        let found = tokio::task::spawn_blocking(move || rule(&path));
        let rule = match desk.during(found).await? {
            Ok(Rule::Missing) => InTheWay::Missing,
            Ok(Rule::Blocked) => InTheWay::Blocked,
            Ok(Rule::Barred) => InTheWay::Barred,
            Ok(Rule::NotNeeded | Rule::Present) | Err(_) => return Ok(()),
        };
        desk.show(Page::Firewall(Firewall { rule, question }));
        if rule == InTheWay::Barred {
            // Whoever set it up can take it away, and then it is looked at again.
            desk.until(|press| *press == Press::Again).await?;
            continue;
        }
        desk.until(|press| *press == Press::Allow).await?;
        desk.show(Page::Firewall(Firewall {
            rule,
            question: Question::Asking,
        }));
        let path = program.clone();
        let asked = tokio::task::spawn_blocking(move || allow(&path));
        question = match desk.during(asked).await? {
            Ok(Ok(())) => return Ok(()),
            Ok(Err(_)) | Err(_) => Question::No,
        };
    }
}
