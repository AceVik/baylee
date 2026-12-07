//! Keep listener setup and credential-store access off the renderer. The room
//! owns the result and closing it cancels an unclaimed pairing.
use super::{Offline, SeatKind};
use baylee_client_mcp::seat::Table;
use std::sync::{Arc, Mutex, mpsc};

#[derive(Clone)]
pub(super) struct Opening {
    pub(super) seat: u8,
    result: Arc<Mutex<mpsc::Receiver<Invitation>>>,
}

struct Invitation {
    seat: u8,
    issued: Option<(Table, String)>,
}

impl Drop for Invitation {
    fn drop(&mut self) {
        if let Some((table, id)) = self.issued.take() {
            table.revoke_pairing(self.seat, &id);
        }
    }
}

impl Offline {
    pub(in crate::lobby) fn mcp(&self) -> Option<&Table> {
        self.room.as_ref()?.mcp.as_ref()
    }

    pub(in crate::lobby) fn mcp_seats(&self) -> impl Iterator<Item = u8> + '_ {
        self.room
            .iter()
            .flat_map(|r| &r.chairs)
            .enumerate()
            .filter(|(at, c)| *at != 0 && c.kind == SeatKind::Human)
            .filter_map(|(at, _)| u8::try_from(at).ok())
    }

    pub(in crate::lobby) fn mcp_opening(&self) -> Option<u8> {
        Some(self.room.as_ref()?.pairing.as_ref()?.seat)
    }

    pub(in crate::lobby) fn pair_mcp(&mut self, seat: u8, reports: bool) -> Result<(), ()> {
        let room = self
            .room
            .as_mut()
            .filter(|r| r.pairing.is_none() && seat != 0)
            .ok_or(())?;
        let chair = room.chairs.get_mut(usize::from(seat)).ok_or(())?;
        if room.playing && chair.kind != SeatKind::Human
            || room.mcp.as_ref().is_some_and(|t| t.pairing(seat).is_some())
        {
            return Err(());
        }
        let (sender, receiver) = mpsc::sync_channel(1);
        let existing = room.mcp.clone();
        let directory = crate::settings::store::path("mcp-reports");
        std::thread::Builder::new()
            .name("baylee-mcp-pair".into())
            .spawn(move || {
                let result = existing
                    .map_or_else(|| Table::open(directory), Ok)
                    .and_then(|table| {
                        let pair = table.pair(seat, reports)?;
                        Ok((table, pair.id))
                    });
                let _ = sender.send(Invitation {
                    seat,
                    issued: result.ok(),
                });
            })
            .map_err(|_| ())?;
        room.pairing = Some(Opening {
            seat,
            result: Arc::new(Mutex::new(receiver)),
        });
        chair.kind = SeatKind::Human;
        chair.ready = false;
        Ok(())
    }

    /// None while idle or working. On success the next draw can show the
    /// invitation, on failure the host can select the chair again.
    pub(in crate::lobby) fn poll_mcp_pairing(&mut self) -> Option<bool> {
        let room = self.room.as_mut()?;
        let job = room.pairing.as_ref()?;
        let result = match job.result.lock().ok()?.try_recv() {
            Ok(mut invitation) => invitation.issued.take(),
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => None,
        };
        let seat = usize::from(job.seat);
        room.pairing = None;
        if let Some((table, _public_id)) = result {
            room.mcp = Some(table);
            Some(true)
        } else {
            if !room.playing {
                room.chairs[seat].kind = SeatKind::Ai;
                room.chairs[seat].ready = true;
            }
            Some(false)
        }
    }
}
