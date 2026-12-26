//! Decode seat envelopes and merge consecutive log frames.
use crate::HostMessage;
use baylee_engine::choice::Pending;
use baylee_engine::engine::DecisionNote;
use baylee_protocol::v1::{self, Envelope};
use baylee_view::{LogTail, StaticReader, ViewReader};

/// `text`, as one short line of what can be seen.
fn one_line(text: &str) -> String {
    baylee_protocol::refusal::clean_text(text).unwrap_or_default()
}

/// What one seat's frames have left it. A frame may be a patch on the last
/// view, so a host keeps this for as long as it reads the seat.
#[derive(Debug, Default)]
pub struct SeatViews {
    reader: ViewReader,
    statics: StaticReader,
    /// A frame could not be placed: the view held stands, and the table has
    /// to be asked for a whole one.
    lost: bool,
}

impl SeatViews {
    /// Whether the table has to be asked for a whole view, once.
    pub const fn take_lost(&mut self) -> bool {
        std::mem::replace(&mut self.lost, false)
    }
}

/// Decodes one server envelope into the message a client acts on.
///
/// Every host shares this: the in-process one and the networked one differ in
/// where the bytes come from, never in what they mean. Envelopes this client
/// has no use for (heartbeats, the handshake) decode to nothing rather than to
/// an error — a server is allowed to say more than a renderer listens to.
pub fn host_message(envelope: Envelope, views: &mut SeatViews) -> Option<HostMessage> {
    Some(match envelope.msg? {
        v1::envelope::Msg::GameStatic(msg) => {
            if msg.view_version == baylee_view::VIEW_VERSION {
                match views.statics.read(&msg.statics, &msg.more) {
                    Ok(Some(statics)) => HostMessage::Static(Box::new(statics.clone())),
                    // A whole payload is on its way with a whole view.
                    Ok(None) => return None,
                    Err(why) if !msg.more.is_empty() => {
                        tracing::warn!("asking the table for a whole view: {why}");
                        views.lost = true;
                        return None;
                    }
                    Err(e) => HostMessage::Failed(format!("unreadable game setup: {e}")),
                }
            } else {
                // Refused rather than rendered wrong: the payload's *shape* is
                // exactly what a version bump changes, which is why the version
                // rides outside it.
                HostMessage::Failed(format!(
                    "this client renders game views version {}, the table speaks {}",
                    baylee_view::VIEW_VERSION,
                    msg.view_version
                ))
            }
        }
        v1::envelope::Msg::StateDelta(delta) => match views.reader.read(&delta.view_frame) {
            Ok(Some(view)) => HostMessage::View(Box::new(view.clone()), log_tail(&delta.log)),
            // A whole view is on its way, with the whole log: nothing here is
            // news, and the table stays drawn as it is until it comes.
            Ok(None) => return None,
            Err(why) => {
                tracing::warn!("asking the table for a whole view: {why}");
                views.lost = true;
                return None;
            }
        },
        v1::envelope::Msg::ChoiceRequest(req) => {
            // While waiting for a snapshot after a lost view frame, the held
            // view is stale; forwarding the new question would let client
            // autopilot evaluate a green phase against an outdated red step.
            // The requested snapshot carries the standing choice behind it.
            if views.reader.is_waiting() {
                return None;
            }
            match baylee_core::wire::decode::<Pending>(&req.pending) {
                // A note this build cannot read is no note: the question
                // stands without it.
                Ok(pending) => HostMessage::Choice(
                    Box::new(pending),
                    DecisionNote::from_wire(&req.context).map(Box::new),
                ),
                Err(e) => HostMessage::Failed(format!("unreadable choice: {e}")),
            }
        }
        // A table's words reach the player as they are, so a hostile gateway's
        // are held to one short line of what can be seen.
        v1::envelope::Msg::Error(err) => HostMessage::Failed(one_line(&err.message)),
        v1::envelope::Msg::Curtain(_) => HostMessage::Curtain,
        v1::envelope::Msg::AiLog(ai_log) => HostMessage::AiLog(ai_log),
        v1::envelope::Msg::Spectators(s) => HostMessage::Spectators(s.count),
        v1::envelope::Msg::GameClosed(closed) => HostMessage::Closed(one_line(&closed.reason)),
        // What the mana stream joins the record on (#574); a line of a kind
        // this client does not know names nobody it answers for.
        v1::envelope::Msg::SeatInputs(inputs) => HostMessage::Applied(
            inputs
                .applied
                .iter()
                .filter_map(|input| {
                    let by = match input.by() {
                        v1::InputBy::Seat => baylee_protocol::mana::By::Seat,
                        v1::InputBy::Clock => baylee_protocol::mana::By::Clock,
                        v1::InputBy::House => baylee_protocol::mana::By::House,
                        v1::InputBy::StandIn => baylee_protocol::mana::By::StandIn,
                        v1::InputBy::Unspecified => return None,
                    };
                    Some(crate::messages::Applied { n: input.n, by })
                })
                .collect(),
        ),
        // Hidden cards for an administrator who follows the game unseen. This
        // is every other table's reader, and none of them is owed one: a host
        // that sent it is wrong, and what it sent is dropped unread.
        v1::envelope::Msg::AdministratorTable(_) | v1::envelope::Msg::AdministratorFrame(_) => {
            tracing::warn!("a frame for administrators came to an ordinary table");
            return None;
        }
        _ => return None,
    })
}

/// The log lines a frame carries, if it carries any.
///
/// Empty bytes are "nothing new" and not a tail to decode. Lines that do not
/// decode are dropped and the view kept: the view is the game and the lines
/// are its commentary, and a frame's view is not wrong because its lines
/// are. Nothing is lost for good, either: the book counts the gap the next
/// tail leaves, and the host tells the whole log again on the next snapshot
/// or reconnect.
pub fn log_tail(bytes: &[u8]) -> Option<LogTail> {
    if bytes.is_empty() {
        return None;
    }
    baylee_core::wire::decode(bytes)
        .inspect_err(|e| tracing::warn!("unreadable game log: {e}"))
        .ok()
}

/// Folds a continuation `StateDelta` frame (same non-zero `seq`, contiguous
/// non-empty [`LogTail`]) into the preceding [`HostMessage::View`] without
/// rebuilding the board for it.
///
/// `Session::frames_of` splits a step with more than `LOG_TAIL_CAP` log lines
/// into several `StateDelta` frames carrying the same `seq`, the first with the
/// view and each with the next slice of `LogTail`. Merging contiguous chunks at
/// the host boundary keeps from rebuilding the board once per 200 log lines.
pub fn try_merge_log_chunk(out: &mut [HostMessage], envelope: &Envelope) -> bool {
    if let Some(v1::envelope::Msg::StateDelta(delta)) = &envelope.msg
        && delta.seq != 0
        && let Some(HostMessage::View(prev_view, Some(prev_tail))) = out.last_mut()
        && prev_view.seq == delta.seq
        && !prev_tail.entries.is_empty()
        && let Some(next_tail) = log_tail(&delta.log)
        && !next_tail.entries.is_empty()
        && prev_tail.from as usize + prev_tail.entries.len() == next_tail.from as usize
    {
        prev_tail.entries.extend(next_tail.entries);
        return true;
    }
    false
}

/// Decodes `envelope` and appends it to `out`, merging multi-chunk log tails
/// that repeat the same `seq` via [`try_merge_log_chunk`].
pub fn push_host_message(out: &mut Vec<HostMessage>, envelope: Envelope, views: &mut SeatViews) {
    if try_merge_log_chunk(out, &envelope) {
        return;
    }
    if let Some(msg) = host_message(envelope, views) {
        out.push(msg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame of hidden cards says nothing here, whatever is in it, and
    /// neither asks for a whole view nor moves what this seat holds.
    #[test]
    fn an_ordinary_table_drops_an_administrators_frame() {
        use v1::envelope::Msg;
        let mut views = SeatViews::default();
        let frame = vec![0; 40];
        let table = v1::AdministratorTable { layout: 1, frame };
        let wrapped = v1::AdministratorFrame {
            envelope: vec![0xc2, 0x03, 0].into(),
        };
        for msg in [
            Msg::AdministratorTable(table),
            Msg::AdministratorFrame(wrapped),
        ] {
            assert!(host_message(Envelope { msg: Some(msg) }, &mut views).is_none());
            assert!(!views.take_lost());
        }
    }
}
