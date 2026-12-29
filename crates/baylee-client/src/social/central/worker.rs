//! Bounded account-worker jobs. No HTTP, key derivation or waits on the render thread.
use super::{http, mapping};
use baylee_account::{Error, chat_api as chat, clerk::Clerk};
use baylee_client_core::social::{HttpTag, Method, RetainedMessage};
use baylee_protocol::social as wire;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex},
};

/// The exact ciphertext of each send not answered yet, by its message's id.
pub(super) type Retries = Arc<Mutex<BTreeMap<String, chat::Sealed>>>;
#[derive(Clone)]
pub(super) enum Job {
    Connect {
        own: String,
        device: String,
    },
    /// Account contacts can still be read when this device cannot register.
    Contacts {
        generation: u64,
    },
    Http {
        own: String,
        tag: HttpTag,
        method: Method,
        path: String,
        body: Option<Value>,
    },
    Send {
        req: u32,
        conv: String,
        tags: Vec<String>,
        sealed: wire::Sealed,
    },
    Poll {
        own: String,
        device: String,
        after: u64,
        generation: u64,
        metadata: bool,
    },
}
impl Job {
    /// Its name in the log; nothing of whom or what it is about.
    pub(super) fn name(&self) -> &'static str {
        match self {
            Self::Connect { .. } => "enrolling this device",
            Self::Contacts { .. } => "reading the contacts",
            Self::Http {
                tag: HttpTag::Keys(_),
                ..
            } => "reading keys",
            Self::Http { .. } => "a change to contacts or groups",
            Self::Send { .. } => "a send",
            Self::Poll { .. } => "reading the inbox",
        }
    }
}
pub(super) enum Reply {
    Connected {
        registration: Value,
    },
    /// Only the authenticated account worker can supply a replacement tag.
    ProfileChanged(String),
    /// Central refused this device because the account has no display name.
    Unnamed,
    Contacts {
        generation: u64,
        snapshot: wire::Snapshot,
    },
    Http {
        tag: HttpTag,
        status: u16,
        body: Vec<u8>,
        snapshot: Option<wire::Snapshot>,
    },
    Keys {
        tags: Vec<String>,
        keys: Vec<wire::AccountKeys>,
    },
    Sent {
        req: u32,
        id: String,
        at: u64,
    },
    Poll {
        generation: u64,
        metadata: Metadata,
        /// The senders' keys, unless Central's answer could not be read.
        keys: Option<Vec<wire::AccountKeys>>,
        messages: Vec<RetainedMessage>,
        after: u64,
        more: bool,
    },
}
/// What one inbox read learned of the account's contacts and groups.
pub(super) enum Metadata {
    /// Not asked for this time.
    Skipped,
    /// Read.
    Read(Box<wire::Snapshot>),
    /// Asked for and refused, while the inbox read beside it was served: the
    /// session stands, and this build cannot read what Central answered.
    /// Central's types refuse a field they do not know, so a newer Central
    /// adding one (group administrators, once) does this to an older build.
    /// Never a reason to end the session: a refused session refuses the
    /// inbox too.
    Unreadable,
}

/// The contacts half of a read, judged once the inbox half was served.
pub(super) fn judged(read: Result<wire::Snapshot, Error>) -> Result<Metadata, Error> {
    match read {
        Ok(snapshot) => Ok(Metadata::Read(Box::new(snapshot))),
        Err(Error::Rejected) => Ok(Metadata::Unreadable),
        Err(error) => Err(error),
    }
}

pub(super) async fn run(account: &mut Clerk, job: &Job, retries: &Retries) -> Result<Reply, Error> {
    match job {
        Job::Connect { own, device } => {
            let connected = match http::tag(own) {
                Ok(_) => connect(account, own, device).await,
                Err(error) => Err(error),
            };
            match connected {
                Err(error @ (Error::Rejected | Error::Conflict)) => {
                    // A manual tag change can invalidate the saved statement.
                    // Refresh once, only on refusal, using Central's own export.
                    // Paired sessions may lack a recent password proof for it.
                    match account
                        .profile_handle()
                        .await
                        .filter(|handle| changed_tag(own, handle))
                    {
                        Some(handle) => Ok(Reply::ProfileChanged(handle)),
                        None if account.named().await == Ok(false) => Ok(Reply::Unnamed),
                        None => Err(error),
                    }
                }
                result => result,
            }
        }
        Job::Contacts { generation } => Ok(Reply::Contacts {
            generation: *generation,
            snapshot: mapping::snapshot(account).await?,
        }),
        Job::Http {
            own,
            tag,
            method,
            path,
            body,
        } => {
            if let HttpTag::Keys(tags) = tag {
                return Ok(Reply::Keys {
                    tags: tags.clone(),
                    keys: http::keys(account, tags).await?,
                });
            }
            let (status, body) = http::run(account, own, tag, *method, path, body.as_ref()).await?;
            let changed = matches!(
                tag,
                HttpTag::AddFriend(_) | HttpTag::Friendship(_) | HttpTag::Group
            );
            let snapshot = if changed {
                mapping::snapshot(account).await.ok()
            } else {
                None
            };
            Ok(Reply::Http {
                tag: tag.clone(),
                status,
                body: serde_json::to_vec(&body).map_err(|_| Error::Rejected)?,
                snapshot,
            })
        }
        Job::Send {
            req,
            conv,
            tags,
            sealed,
        } => send(account, retries, *req, conv, tags, sealed).await,
        Job::Poll {
            own,
            device,
            after,
            generation,
            metadata,
        } => poll(account, own, device, *after, *generation, *metadata).await,
    }
}
pub(super) fn changed_tag(own: &str, profile: &str) -> bool {
    baylee_client_core::social::tag_of(profile)
        .is_some_and(|tag| tag != own && http::tag(tag).is_ok())
}

pub(super) fn status(error: Error) -> u16 {
    match error {
        Error::Rejected => 403,
        Error::Conflict => 409,
        Error::Busy => 429,
        Error::UpdateRequired => 426,
        Error::TermsRequired => 451,
        Error::Unavailable => 0,
    }
}

async fn connect(account: &mut Clerk, own: &str, device: &str) -> Result<Reply, Error> {
    let secrets = account.chat_identity().await?;
    let keys = baylee_seal::DeviceSecrets::from_bytes(secrets.bytes());
    if keys.device_id() != device {
        return Err(Error::Rejected);
    }
    let public = keys.public(own).map_err(|_| Error::Rejected)?;
    let registration = chat::DeviceRegistration {
        ik: baylee_seal::b64::url::encode(&public.ik),
        dk: baylee_seal::b64::url::encode(&public.dk),
        dsig: baylee_seal::b64::url::encode(&public.dsig),
        label: "Account".into(),
    };
    match http::chat(
        account,
        chat::ChatRequest::Register {
            device: registration.clone(),
        },
    )
    .await?
    {
        chat::ChatResponse::Registered { id } if id == *device => Ok(Reply::Connected {
            registration: serde_json::to_value(registration).map_err(|_| Error::Rejected)?,
        }),
        _ => Err(Error::Rejected),
    }
}

async fn send(
    account: &mut Clerk,
    retries: &Retries,
    req: u32,
    conv: &str,
    tags: &[String],
    sealed: &wire::Sealed,
) -> Result<Reply, Error> {
    let key = message_id(&sealed.hdr).ok_or(Error::Rejected)?;
    let previous = retries
        .lock()
        .map_err(|_| Error::Unavailable)?
        .get(&key)
        .filter(|previous| previous.hdr == sealed.hdr)
        .cloned();
    let prepared = if let Some(previous) = previous {
        previous
    } else {
        let keys = http::keys(account, tags)
            .await
            .map_err(|error| match error {
                // Not this message's refusal: the directory was not read.
                Error::Rejected => Error::Unavailable,
                error => error,
            })?;
        if keys.len() != tags.len()
            || tags
                .iter()
                .any(|tag| !keys.iter().any(|key| key.tag == *tag))
        {
            return Err(Error::Conflict);
        }
        super::directory::validate_wraps(sealed, keys.iter())?;
        let selected: chat::Sealed = serde_json::to_value(sealed)
            .and_then(serde_json::from_value)
            .map_err(|_| Error::Rejected)?;
        let mut cache = retries.lock().map_err(|_| Error::Unavailable)?;
        if cache.len() >= 64 && !cache.contains_key(&key) {
            return Err(Error::Busy);
        }
        cache.insert(key.clone(), selected.clone());
        selected
    };
    let response = http::chat(
        account,
        chat::ChatRequest::Send {
            conv: conv.to_owned(),
            sealed: prepared,
        },
    )
    .await;
    if matches!(response, Err(Error::Conflict)) {
        // A definite refusal committed no new ciphertext. The core may fetch and
        // confirm the new membership/key set before producing a replacement.
        retries.lock().map_err(|_| Error::Unavailable)?.remove(&key);
    }
    match response? {
        chat::ChatResponse::Sent { id, at } if id == key => {
            // Kept until the main thread applies the receipt. A network retry
            // always uses identical ciphertext, nonce and recipient wraps.
            Ok(Reply::Sent { req, id, at })
        }
        _ => Err(Error::Rejected),
    }
}

/// The id of the message a sealed header names.
pub(super) fn message_id(hdr: &str) -> Option<String> {
    let bytes = baylee_seal::b64::url::decode(hdr).ok()?;
    let header: wire::Header = serde_json::from_slice(&bytes).ok()?;
    Some(header.id)
}

async fn poll(
    account: &mut Clerk,
    own: &str,
    device: &str,
    after: u64,
    generation: u64,
    metadata: bool,
) -> Result<Reply, Error> {
    // Read before the inbox as ever; a refusal is judged after it, since
    // only the inbox says whether it was the session's.
    let read = if metadata {
        match mapping::snapshot(account).await {
            Err(error) if error != Error::Rejected => return Err(error),
            read => Some(read),
        }
    } else {
        None
    };
    let chat::ChatResponse::Inbox { messages, more } = http::chat(
        account,
        chat::ChatRequest::Inbox {
            device: device.to_owned(),
            after,
        },
    )
    .await?
    else {
        return Err(Error::Rejected);
    };
    if messages.len() > chat::PAGE_SIZE || (more && messages.len() != chat::PAGE_SIZE) {
        return Err(Error::Rejected);
    }
    let mut cursor = after;
    let mut tags = BTreeSet::new();
    let mut deliveries = Vec::new();
    for message in messages {
        if message.seq <= cursor {
            return Err(Error::Rejected);
        }
        cursor = message.seq;
        tags.insert(format!("{:04x}", message.sender.tag));
        // One that cannot be read ends neither the page nor the session.
        deliveries.push(mapping::delivery(message, own, device));
    }
    let keys = if tags.is_empty() {
        Some(Vec::new())
    } else {
        match http::keys(account, &tags.into_iter().collect::<Vec<_>>()).await {
            // The inbox beside it was served, so the session stands.
            Err(Error::Rejected) => None,
            read => Some(read?),
        }
    };
    Ok(Reply::Poll {
        generation,
        metadata: read.map_or(Ok(Metadata::Skipped), judged)?,
        keys,
        messages: deliveries,
        after: cursor,
        more,
    })
}
