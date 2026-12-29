//! Shape conversion only; cryptographic trust remains in the core machine.
use baylee_account::{Error, chat_api as chat, clerk::Clerk, groups, social as api};
use baylee_client_core::social::RetainedMessage;
use baylee_protocol::social as wire;

pub(super) fn person(person: api::Person) -> wire::Person {
    use baylee_client_core::social::invites;
    wire::Person {
        handle: invites::handle(&person),
        tag: invites::tag(&person),
        guest: false,
    }
}
pub(super) async fn snapshot(account: &mut Clerk) -> Result<wire::Snapshot, Error> {
    let contacts = super::http::contacts(account).await?;
    let api::SocialResponse::Group {
        response: groups::GroupResponse::Groups { snapshot },
    } = account
        .social(api::SocialRequest::Group {
            request: groups::GroupRequest::List,
        })
        .await?
    else {
        return Err(Error::Rejected);
    };
    let mut state = wire::Snapshot::default();
    for contact in contacts {
        let person = person(contact.person);
        match contact.relation {
            api::Relation::Friend => state.friends.push(wire::Friend {
                person,
                since: 0,
                presence: wire::Presence::offline(),
            }),
            api::Relation::Incoming => state.incoming.push(person),
            api::Relation::Outgoing => state.outgoing.push(person),
            api::Relation::Blocked => state.blocked.push(person),
        }
    }
    state.groups = snapshot
        .groups
        .into_iter()
        .map(|group| wire::GroupInfo {
            id: group.id,
            name: group.name,
            members: group
                .members
                .into_iter()
                .map(|member| wire::Member {
                    person: person(member.person),
                    owner: member.owner,
                })
                .collect(),
            invited: group.invited.into_iter().map(person).collect(),
        })
        .collect();
    state.group_invites = snapshot
        .invites
        .into_iter()
        .map(|invite| wire::GroupInvite {
            group: invite.group,
            name: invite.name,
            inviter: person(invite.inviter),
            at: invite.at,
        })
        .collect();
    Ok(state)
}
/// One delivery as the machine takes it. What cannot be read goes to it as it
/// came, in the conversation with its sender, where it stands as a message
/// that cannot be opened: the machine reads the frame again and says so.
pub(super) fn delivery(delivery: chat::Delivery, own: &str, device: &str) -> RetainedMessage {
    let conv = conversation(&delivery, device);
    let sender = person(delivery.sender);
    let sealed = delivery.sealed;
    let readable = conv.is_some();
    RetainedMessage {
        seq: delivery.seq,
        at: delivery.at,
        conv: conv.unwrap_or_else(|| {
            wire::Conv::dm(own, &sender.tag).map_or_default(|conv| conv.to_string())
        }),
        from: wire::Sender {
            tag: sender.tag,
            handle: sender.handle,
            device: delivery.device.id,
            guest: false,
        },
        sealed: wire::Delivered {
            hdr: if readable { sealed.hdr } else { String::new() },
            n: sealed.n,
            ct: sealed.ct,
            epk: sealed.epk,
            sig: sealed.sig,
            k: sealed.wraps.first().map_or_default(|wrap| wrap.k.clone()),
        },
    }
}

/// The conversation a delivery's header names, if the delivery holds
/// together: sealed for this device alone, by the sender Central says.
fn conversation(delivery: &chat::Delivery, device: &str) -> Option<String> {
    let sealed = &delivery.sealed;
    if sealed.wraps.len() != 1
        || sealed.wraps[0].device != device
        || sealed.hdr.len() > wire::MAX_HEADER_BYTES * 2
    {
        return None;
    }
    let bytes = baylee_seal::b64::url::decode(&sealed.hdr).ok()?;
    let header: wire::Header = serde_json::from_slice(&bytes).ok()?;
    (header.from == format!("{:04x}", delivery.sender.tag)
        && header.dev == delivery.device.id
        && header.ts.abs_diff(delivery.at) <= 600_000)
        .then_some(header.conv)
}
