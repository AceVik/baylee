//! Coalesced polling, backoff and account-worker completions.
use super::{
    Answer, Down, Error, Flight, HttpTag, Job, OsEntropy, Reply, SocialHost, apply, http_answer,
    keys, refused, wire, worker,
};
use crate::social::{set_wrong, standing::Trouble};
use baylee_client_core::social::{ChatPhrase, Delay, RetainedMessage, SocialLink};
use std::{
    collections::BTreeSet,
    sync::{Mutex, mpsc},
};
use worker::Metadata;

/// How often the inbox and contacts are read while Central's push socket is
/// live, in milliseconds. A push wakes a read at once; this is the floor
/// under a socket that stopped pushing without closing.
const LIVE_POLL_MS: u64 = 60_000;

pub(in crate::social) fn tick(host: &mut SocialHost, now: u64) {
    if host.machine.is_none() {
        host.central = None;
        return;
    }
    let Some(bridge) = host.central.as_mut() else {
        return;
    };
    if !bridge.handle.is_active() {
        reject_session(host, now);
        return;
    }
    let arrived = bridge.flight.as_ref().and_then(landed);
    if let Some((result, clock)) = arrived {
        let Some(flight) = bridge.flight.take() else {
            return;
        };
        if let Some(offset) = clock
            && let Some(machine) = host.machine.as_mut()
        {
            bridge.clock = clock;
            machine.set_clock_offset(offset);
        }
        complete(host, flight.job, result, now);
    }
    let Some(bridge) = host.central.as_mut() else {
        return;
    };
    if bridge.refreshed_profile.is_some() {
        return;
    }
    if bridge.ready && bridge.wanted && !bridge.welcomed {
        bridge.welcomed = true;
        let frame = Down::Welcome {
            tag: bridge.session.tag.clone(),
            handle: bridge.session.handle.clone(),
            device: bridge.device.clone(),
            guest: false,
        };
        if let Some(machine) = host.machine.as_mut() {
            let effects = machine.on_link(SocialLink::Up, now);
            host.carry_out(effects);
        }
        apply(host, frame);
    }
    super::gateway::register(host, now);
    sync_ws_signals(host, now);
    super::status::tick(host, now);
    let Some(bridge) = host.central.as_mut() else {
        return;
    };
    if bridge.flight.is_some() {
        return;
    }
    if bridge.jobs.is_empty() {
        if !bridge.wanted || now < bridge.next {
            return;
        }
        if !bridge.ready && bridge.refusal.is_some() && now >= bridge.connect_at {
            let again = bridge.enrolment();
            bridge.jobs.push_back(again);
        } else if bridge.ready {
            bridge.jobs.push_back(Job::Poll {
                own: bridge.session.tag.clone(),
                device: bridge.device.clone(),
                after: bridge.cursor,
                generation: bridge.generation,
                metadata: now >= bridge.metadata_at,
            });
        } else if now >= bridge.metadata_at {
            // A refused registration must not strand friend requests.
            // This read uses the account session alone and never opens chat.
            bridge.jobs.push_back(Job::Contacts {
                generation: bridge.generation,
            });
        }
    }
    dispatch(host, now);
}

/// Submit ready work even when the last input arrived after the frame's
/// regular poll. A live flight and failure backoff still take precedence.
pub(in crate::social) fn dispatch(host: &mut SocialHost, now: u64) {
    let Some(bridge) = host.central.as_mut() else {
        return;
    };
    if bridge.flight.is_some()
        || now < bridge.retry_at
        || !bridge.handle.is_active()
        || bridge.refreshed_profile.is_some()
    {
        return;
    }
    let Some(job) = bridge.jobs.front().cloned() else {
        return;
    };
    let work = job.clone();
    let retries = bridge.retries.clone();
    let (send, receive) = mpsc::sync_channel(1);
    if bridge.handle.submit(async move |account| {
        let reply = worker::run(account, &work, &retries).await;
        let clock = account.clock_offset().await.map(|by| by - set_wrong());
        let _ = send.send((reply, clock));
    }) {
        bridge.jobs.pop_front();
        bridge.flight = Some(Flight {
            job,
            receive: Mutex::new(receive),
        });
    } else {
        bridge.retry_at = now.saturating_add(1000);
    }
}

/// What the worker answered with Central's clock, once it has; a worker that
/// is gone is an answer too.
fn landed(flight: &Flight) -> Option<Answer> {
    let Ok(receive) = flight.receive.lock() else {
        return Some((Err(Error::Unavailable), None));
    };
    match receive.try_recv() {
        Ok(reply) => Some(reply),
        Err(mpsc::TryRecvError::Empty) => None,
        Err(mpsc::TryRecvError::Disconnected) => Some((Err(Error::Unavailable), None)),
    }
}

fn sync_ws_signals(host: &mut SocialHost, now: u64) {
    let Some(bridge) = host.central.as_mut() else {
        return;
    };
    let chat_seq = bridge.handle.chat_seq();
    let social_seq = bridge.handle.social_seq();
    let presence_seq = bridge.handle.presence_seq();
    if presence_seq != bridge.seen_presence_seq
        || bridge.directory_check_at.is_some_and(|at| now >= at)
    {
        bridge.seen_presence_seq = presence_seq;
        let seen = bridge.handle.seen();
        let here = baylee_client_core::social::doing::origin_of(&bridge.session.gateway);
        if seen
            .tables
            .values()
            .any(|t| Some(t.origin.as_str()) != here.as_deref())
        {
            bridge.directory_check_at = Some(bridge.handle.read_directory(now));
        } else {
            bridge.directory_check_at = None;
        }
        if bridge.wanted && (bridge.contacts_loaded || bridge.welcomed) {
            let snapshot = bridge.snapshot();
            apply(host, Down::Snapshot(snapshot));
        }
        if seen.told {
            super::status::heard(host, seen.me);
        }
    }
    let Some(bridge) = host.central.as_mut() else {
        return;
    };
    if social_seq != bridge.seen_social_seq {
        bridge.seen_social_seq = social_seq;
        bridge.seen_chat_seq = chat_seq;
        bridge.metadata_at = 0;
        bridge.next = 0;
    } else if chat_seq != bridge.seen_chat_seq {
        bridge.seen_chat_seq = chat_seq;
        bridge.next = 0;
    } else if !bridge.handle.ws_live() && bridge.next == u64::MAX {
        bridge.next = now + 2000;
        bridge.metadata_at = now + 5000;
    } else if bridge.next == u64::MAX && now >= bridge.live_poll_at {
        // A socket that says it is live and pushes nothing may be half-open:
        // read the inbox anyway, slowly, so it cannot stop chat for good.
        bridge.next = 0;
    }
}

fn apply_personal_snapshot(host: &mut SocialHost, snapshot: Option<wire::Snapshot>, now: u64) {
    let Some(snapshot) = snapshot else {
        return;
    };
    let Some(bridge) = host.central.as_mut() else {
        return;
    };
    bridge.personal = snapshot;
    bridge.contacts_loaded = true;
    bridge.unreadable = false;
    // Never "not until a push": a socket that drops mid-poll leaves this as
    // it stands, and contacts must still come again within the minute.
    bridge.metadata_at = if bridge.handle.ws_live() {
        now + LIVE_POLL_MS
    } else {
        now + 5000
    };
    let merged = bridge.snapshot();
    apply(host, Down::Snapshot(merged));
}

/// Central did not take this device. It is asked again slowly: a name chosen
/// or a device made room for must not need a restart. Contacts are read
/// meanwhile.
fn refuse(bridge: &mut super::Bridge, why: Trouble, now: u64) {
    bridge.refusal = Some(why);
    bridge.connect_at = now + LIVE_POLL_MS;
}

/// Contacts and groups this build could not read, on a session that stands
/// (`worker::Metadata::Unreadable`): chat goes on with the ones read last,
/// and they are asked for again a minute on rather than with every read.
fn unreadable_metadata(host: &mut SocialHost, now: u64) {
    let Some(bridge) = host.central.as_mut() else {
        return;
    };
    bridge.metadata_at = now + LIVE_POLL_MS;
    bridge.unreadable = true;
    bevy::log::warn!(
        "chat: Central's contacts and groups could not be read; this build may be older than Central"
    );
}

/// Apply the senders' keys before handing the inbox page to the chat machine.
fn apply_messages(
    host: &mut SocialHost,
    fetched: Option<Vec<wire::AccountKeys>>,
    messages: Vec<RetainedMessage>,
    now: u64,
) {
    let tags = messages
        .iter()
        .map(|message| message.from.tag.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    if let Some(fetched) = fetched
        && !tags.is_empty()
    {
        keys(host, true, tags, fetched);
    }
    for message in messages {
        let Some(machine) = host.machine.as_mut().filter(|machine| !machine.stopped()) else {
            break;
        };
        let effects = machine.on_retained(message, now, &mut OsEntropy);
        host.carry_out(effects);
    }
}

fn complete(host: &mut SocialHost, job: Job, result: Result<Reply, Error>, now: u64) {
    let Some(bridge) = host.central.as_mut() else {
        return;
    };
    match result {
        Err(error) => {
            bevy::log::warn!("chat: Baylee Central: {} failed: {error:?}", job.name());
            failed(host, job, error, now);
        }
        Ok(reply) => {
            bridge.backoff = 2000;
            bridge.next = 0;
            bridge.retry_at = 0;
            bridge.outage = None;
            match reply {
                Reply::Connected { registration } => {
                    bevy::log::info!("chat: Baylee Central took this device");
                    bridge.ready = true;
                    bridge.refusal = None;
                    bridge.game_registration = Some(registration);
                    http_answer(host, HttpTag::RegisterDevice, 201, &[]);
                }
                Reply::ProfileChanged(profile) => {
                    bridge.refreshed_profile = Some(profile);
                }
                Reply::Unnamed => {
                    bevy::log::warn!("chat: the account has no display name yet");
                    refuse(bridge, Trouble::NoName, now);
                }
                Reply::Contacts {
                    generation,
                    snapshot,
                } => {
                    if generation == bridge.generation && bridge.wanted {
                        apply_personal_snapshot(host, Some(snapshot), now);
                    }
                }
                Reply::Http {
                    tag,
                    status,
                    body,
                    snapshot,
                } => {
                    bridge.metadata_at = 0;
                    apply_personal_snapshot(host, snapshot, now);
                    http_answer(host, tag, status, &body);
                }
                Reply::Keys {
                    tags,
                    keys: fetched,
                } => keys(host, true, tags, fetched),
                Reply::Sent { req, id, at } => {
                    if let Ok(mut cache) = bridge.retries.lock() {
                        cache.remove(&id);
                    }
                    apply(host, Down::Sent { req, id, at });
                }
                Reply::Poll {
                    generation,
                    metadata,
                    keys: fetched,
                    messages,
                    after,
                    more,
                } => {
                    if generation != bridge.generation || !bridge.wanted {
                        return;
                    }
                    match metadata {
                        Metadata::Read(snapshot) => {
                            apply_personal_snapshot(host, Some(*snapshot), now);
                        }
                        Metadata::Unreadable => unreadable_metadata(host, now),
                        Metadata::Skipped => {}
                    }
                    apply_messages(host, fetched, messages, now);
                    if let Some(bridge) = host.central.as_mut()
                        && bridge.generation == generation
                        && bridge.wanted
                    {
                        bridge.cursor = after;
                        let pending_push = bridge.handle.chat_seq() != bridge.seen_chat_seq
                            || bridge.handle.social_seq() != bridge.seen_social_seq;
                        bridge.next = if more || pending_push {
                            0
                        } else if bridge.handle.ws_live() {
                            bridge.live_poll_at = now + LIVE_POLL_MS;
                            u64::MAX
                        } else {
                            now + 2000
                        };
                        if !more && let Some(machine) = host.machine.as_mut() {
                            let effects = machine.on_inbox_read(now, &mut OsEntropy);
                            host.carry_out(effects);
                        }
                    }
                }
            }
        }
    }
}

fn failed(host: &mut SocialHost, job: Job, error: Error, now: u64) {
    let Some(bridge) = host.central.as_mut() else {
        return;
    };

    bridge.next = now + bridge.backoff;
    bridge.retry_at = bridge.next;
    bridge.backoff = (bridge.backoff * 2).min(30_000);
    match error {
        Error::Unavailable => bridge.outage = Some(Trouble::Unreachable),
        Error::TermsRequired => bridge.outage = Some(Trouble::Terms),
        Error::UpdateRequired => bridge.outage = Some(Trouble::Update),
        Error::Busy | Error::Conflict | Error::Rejected => {}
    }
    match job {
        job @ Job::Connect { .. }
            if matches!(
                error,
                Error::Unavailable | Error::Busy | Error::TermsRequired
            ) =>
        {
            bridge.jobs.push_front(job);
        }
        Job::Connect { .. } => {
            // The player is told once; the head goes on saying it.
            let first = bridge.refusal.is_none();
            refuse(bridge, Trouble::Refused, now);
            if first {
                http_answer(host, HttpTag::RegisterDevice, worker::status(error), &[]);
            }
        }
        Job::Contacts { .. } => {
            // Keep the last known blocks. A failed account read supplies
            // neither an empty list nor authority to open the inbox.
            bridge.metadata_at = now + LIVE_POLL_MS;
        }
        Job::Http { tag, .. } => http_answer(host, tag, worker::status(error), &[]),
        Job::Send { req, sealed, .. } => send_failed(host, req, &sealed, error, now),
        Job::Poll { .. } if error == Error::Rejected => reject_session(host, now),
        Job::Poll { .. } => {}
    }
}

/// How far a header may be from Central's clock before a refusal counts as
/// one for its time; Central itself allows ten minutes.
const HEADER_OFF_MS: u64 = 5 * 60 * 1000;

/// A send came back. What Central cannot take now goes again by itself, with
/// the same ciphertext; what it refused is told to the line.
fn send_failed(host: &mut SocialHost, req: u32, sealed: &wire::Sealed, error: Error, now: u64) {
    let delay = match error {
        Error::Conflict => return refused(host, req, wire::Why::Devices),
        Error::Busy => Some(Delay::Busy),
        Error::Unavailable => Some(Delay::Unreachable),
        Error::TermsRequired => Some(Delay::Terms),
        Error::Rejected | Error::UpdateRequired => None,
    };
    let (Some(bridge), Some(machine)) = (host.central.as_mut(), host.machine.as_mut()) else {
        return;
    };
    if let Some(delay) = delay {
        machine.put_off(req, delay, now);
        return;
    }
    let header = baylee_seal::b64::url::decode(&sealed.hdr)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<wire::Header>(&bytes).ok());
    if let Some(header) = &header
        && let Ok(mut retries) = bridge.retries.lock()
    {
        retries.remove(&header.id);
    }
    // Central says no more than that it refuses. Its clock tells whether the
    // header's time was the reason: that one is written anew.
    let there = bridge.clock.map(|offset| now.saturating_add_signed(offset));
    let effects = if error == Error::Rejected
        && let (Some(header), Some(there)) = (header, there)
        && header.ts.abs_diff(there) > HEADER_OFF_MS
    {
        machine.header_refused(req, now, &mut OsEntropy)
    } else {
        let phrase = if error == Error::UpdateRequired {
            ChatPhrase::SendUpdate
        } else {
            ChatPhrase::SendNotAllowed
        };
        machine.send_failed(req, phrase, now, &mut OsEntropy)
    };
    host.carry_out(effects);
}

/// Central ended this session. The chat closes with its keys, the window's
/// head says why, and opening it is tried again from the start.
fn reject_session(host: &mut SocialHost, now: u64) {
    bevy::log::warn!("chat: the session at Baylee Central ended, and the chat with it");
    let session = host.session.clone();
    host.end();
    host.session = session;
    host.vault.reject_transport(now);
}

#[cfg(test)]
mod tests;
