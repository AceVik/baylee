//! What keeps guests out while the party is open. A rule can go while somebody plays, and
//! a network can turn out not to be private, so it is looked at again and again.

use crate::page::InTheWay;
use baylee_party_firewall::{Firewall, Rule};
use std::net::Ipv4Addr;
use std::pin::Pin;
use std::time::Duration;
use tokio::task::spawn_blocking;
use tokio::time::{sleep, timeout};

/// How long after one look comes the next.
const EVERY: Duration = if cfg!(test) {
    Duration::from_millis(20)
} else {
    Duration::from_secs(5)
};

/// How long the system may take to say how it stands, and how long it is left alone when
/// it did not.
const PATIENCE: Duration = Duration::from_secs(10);
const REST: Duration = Duration::from_secs(60);

/// What is between guests and a party at `at`, or at any network before it has one.
/// Whatever is not known is in the way: a party must never look open and not be.
pub(super) async fn look(firewall: Firewall, at: Option<Ipv4Addr>) -> Option<InTheWay> {
    let looked = timeout(PATIENCE, spawn_blocking(move || firewall.rule(at))).await;
    match looked {
        Ok(Ok(Rule::NotNeeded | Rule::Present)) => None,
        Ok(Ok(Rule::Missing)) => Some(InTheWay::Missing),
        Ok(Ok(Rule::Blocked)) => Some(InTheWay::Blocked),
        Ok(Ok(Rule::Barred)) => Some(InTheWay::Barred),
        Ok(Ok(Rule::Shut)) => Some(InTheWay::Shut),
        Ok(Ok(Rule::NotPrivate)) => Some(InTheWay::NotPrivate),
        Ok(Ok(Rule::Unknown) | Err(_)) | Err(_) => Some(InTheWay::Unknown),
    }
}

type Look = Pin<Box<dyn Future<Output = Option<InTheWay>> + Send>>;

/// The eye on it for one party.
pub(super) struct Watch {
    /// `None`: guests are on this computer, where no firewall stands.
    firewall: Option<Firewall>,
    at: Option<Ipv4Addr>,
    /// What was in the way at the last look, once there was one at this address.
    seen: Option<Seen>,
    look: Option<Look>,
}

struct Seen(Option<InTheWay>);

impl Watch {
    pub fn new(firewall: Option<Firewall>) -> Self {
        let mut watch = Self {
            firewall,
            at: None,
            seen: None,
            look: None,
        };
        watch.again(Duration::ZERO);
        watch
    }

    /// The party is heard here now.
    pub fn at(&mut self, at: Option<Ipv4Addr>) {
        if self.at != at {
            self.at = at;
            self.seen = None;
            self.again(Duration::ZERO);
        }
    }

    fn again(&mut self, after: Duration) {
        let at = self.at;
        self.look = self.firewall.clone().map(|firewall| -> Look {
            Box::pin(async move {
                sleep(after).await;
                look(firewall, at).await
            })
        });
    }

    /// Looks, and comes back when it has. To be called again whenever something else came
    /// first.
    pub async fn next(&mut self) {
        let Some(look) = &mut self.look else {
            return std::future::pending().await;
        };
        let wall = look.await;
        self.seen = Some(Seen(wall));
        let unknown = wall == Some(InTheWay::Unknown);
        self.again(if unknown { REST } else { EVERY });
    }

    /// Whether it is known how it stands where the party is heard.
    pub fn knows(&self) -> bool {
        self.firewall.is_none() || self.seen.is_some()
    }

    /// What is in the way.
    pub fn wall(&self) -> Option<InTheWay> {
        self.seen.as_ref().and_then(|seen| seen.0)
    }
}
