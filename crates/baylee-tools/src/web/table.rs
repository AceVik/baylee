//! What a game's socket tells the page, read on its way through the test's
//! server: that a game goes on is proved by the views the player is shown,
//! not by a picture somebody would have to look at.

use baylee_protocol::v1::{Envelope, envelope::Msg};
use baylee_view::ViewReader;
use prost::Message as _;

/// One game's socket, from the gateway to the page.
#[derive(Default)]
pub(super) struct Table {
    /// Bytes that do not make a whole answer or frame yet.
    rest: Vec<u8>,
    /// Past the answer that opened the socket.
    open: bool,
    /// A message that comes in several frames.
    message: Vec<u8>,
    reader: ViewReader,
    /// How many views the player was sent.
    pub(super) views: usize,
    /// The turn the last of them showed.
    pub(super) turn: u32,
    /// What the gateway or the engine refused, or what could not be read.
    pub(super) refused: Vec<String>,
}

impl Table {
    pub(super) fn hear(&mut self, bytes: &[u8]) {
        self.rest.extend_from_slice(bytes);
        if !self.open {
            let Some(end) = self.rest.windows(4).position(|four| four == b"\r\n\r\n") else {
                return;
            };
            self.rest.drain(..end + 4);
            self.open = true;
        }
        while let Some((kind, body, length)) = frame(&self.rest) {
            let last = self.rest[0] & 0x80 != 0;
            // A question whether anybody is there may come between two frames.
            if kind < 8 {
                self.message.extend_from_slice(&self.rest[body..length]);
                if last {
                    let message = std::mem::take(&mut self.message);
                    self.read(&message);
                }
            }
            self.rest.drain(..length);
        }
    }

    fn read(&mut self, message: &[u8]) {
        match Envelope::decode(message).map(|envelope| envelope.msg) {
            Ok(Some(Msg::StateDelta(delta))) => match self.reader.read(&delta.view_frame) {
                Ok(Some(view)) if !delta.view_frame.is_empty() => {
                    self.views += 1;
                    self.turn = view.turn;
                }
                Ok(_) => {}
                Err(lost) => self.refused.push(format!("a view is lost: {lost:?}")),
            },
            Ok(Some(Msg::Error(error))) => self
                .refused
                .push(format!("{} {}", error.code, error.message)),
            Ok(_) => {}
            Err(error) => self.refused.push(format!("no envelope: {error}")),
        }
    }
}

/// The first frame in `bytes` if it is whole: its kind, where its content
/// begins, and its length. A server's frames are never masked.
fn frame(bytes: &[u8]) -> Option<(u8, usize, usize)> {
    let (kind, short) = (bytes.first()? & 0x0f, usize::from(bytes.get(1)? & 0x7f));
    let (body, length): (usize, usize) = match short {
        126 => (
            4,
            usize::from(u16::from_be_bytes(bytes.get(2..4)?.try_into().ok()?)),
        ),
        127 => (
            10,
            usize::try_from(u64::from_be_bytes(bytes.get(2..10)?.try_into().ok()?)).ok()?,
        ),
        short => (2, short),
    };
    let end = body.checked_add(length)?;
    (bytes.len() >= end).then_some((kind, body, end))
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_protocol::v1;

    fn framed(first: u8, body: &[u8]) -> Vec<u8> {
        let mut bytes = vec![first];
        match u16::try_from(body.len()) {
            Ok(short @ 0..126) => bytes.push(u8::try_from(short).unwrap()),
            Ok(length) => {
                bytes.push(126);
                bytes.extend(length.to_be_bytes());
            }
            Err(_) => {
                bytes.push(127);
                bytes.extend((body.len() as u64).to_be_bytes());
            }
        }
        bytes.extend(body);
        bytes
    }

    /// The network cuts where it likes, a server may cut a message in two, and
    /// a question between the halves belongs to neither.
    #[test]
    fn a_message_is_read_however_it_was_cut() {
        for length in [20, 200, 70_000] {
            let said = Envelope {
                msg: Some(Msg::Error(v1::Error {
                    code: 9,
                    message: "x".repeat(length),
                })),
            }
            .encode_to_vec();
            let (one, two) = said.split_at(said.len() / 2);
            let mut bytes =
                b"HTTP/1.1 101 Switching Protocols\r\nupgrade: websocket\r\n\r\n".to_vec();
            bytes.extend(framed(0x82, &said));
            bytes.extend(framed(0x02, one));
            bytes.extend(framed(0x89, b"there?"));
            bytes.extend(framed(0x80, two));
            for step in [1, 7, bytes.len()] {
                let mut table = Table::default();
                bytes.chunks(step).for_each(|part| table.hear(part));
                assert_eq!(table.refused.len(), 2, "{length} in steps of {step}");
                assert_eq!(table.refused[0], format!("9 {}", "x".repeat(length)));
                assert_eq!(table.refused[0], table.refused[1]);
                assert!(table.rest.is_empty() && table.message.is_empty());
            }
        }
    }
}
