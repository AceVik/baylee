//! A call's ways over the gateways Central named: a place at each, and the
//! gateway's web socket where no datagrams get through.

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::{Duration, Instant};

use baylee_account::calls::Gate;
use baylee_phone::{Closed, Door, Seat, Tunnel};

use crate::transport::{self, WsReceiver, WsSender};

/// How long the relay may take to open the socket.
const OPENS: Duration = Duration::from_secs(5);
/// How soon the socket's thread looks at what there is to send.
const TURNS: Duration = Duration::from_millis(1);
/// More than any frame of a call.
const MOST: usize = 4096;
/// How many frames that came may wait. More than this is no call, and late.
const WAITING: usize = 512;

struct Web {
    to: WsSender,
    from: WsReceiver,
    came: VecDeque<Vec<u8>>,
}

impl Web {
    /// Whether the socket opened since the last look.
    fn look(&mut self) -> Result<bool, Closed> {
        let mut opened = false;
        for event in transport::drain_socket(&self.from) {
            match event {
                ewebsock::WsEvent::Opened => opened = true,
                ewebsock::WsEvent::Message(ewebsock::WsMessage::Binary(frame)) => {
                    if self.came.len() < WAITING {
                        self.came.push_back(frame);
                    }
                }
                ewebsock::WsEvent::Message(_) => {}
                ewebsock::WsEvent::Closed | ewebsock::WsEvent::Error(_) => return Err(Closed),
            }
        }
        Ok(opened)
    }
}

impl Tunnel for Web {
    fn send(&mut self, frame: &[u8]) {
        self.to.send(ewebsock::WsMessage::Binary(frame.to_vec()));
    }

    fn heard(&mut self) -> Result<Option<Vec<u8>>, Closed> {
        if self.came.is_empty() {
            self.look()?;
        }
        Ok(self.came.pop_front())
    }
}

/// Opens the relay's socket at a gateway.
fn dig(gate: &Gate) -> Result<Box<dyn Tunnel>, Closed> {
    let options = ewebsock::Options {
        max_incoming_frame_size: MOST,
        read_timeout: Some(TURNS),
        ..ewebsock::Options::default()
    };
    let (to, from) = transport::ws_connect(gate.tunnel(), options).map_err(|_| Closed)?;
    let mut web = Web {
        to,
        from,
        came: VecDeque::new(),
    };
    let until = Instant::now() + OPENS;
    while !web.look()? {
        if Instant::now() > until {
            return Err(Closed);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Ok(Box::new(web))
}

/// The door of a gateway, as the phone goes through it.
pub(super) fn door(gate: Gate) -> Door {
    let gateway = gate.origin().to_owned();
    let gate = Arc::new(gate);
    let asked = gate.clone();
    Door {
        gateway,
        enter: Arc::new(move |number| {
            let entered = asked.enter(number).ok()?;
            Some(Seat {
                number: entered.number,
                side: entered.side,
                udp: entered.udp,
            })
        }),
        dig: Arc::new(move || dig(&gate)),
    }
}
