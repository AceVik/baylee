//! Serialized orders keep reconciliation behind an already accepted launch,
//! even across realm reconnects. Database work must not block simulation I/O.
use crate::Shared;
use baylee_world_protocol::Entrant;
use std::sync::Arc;
use tokio::sync::mpsc;
use uuid::Uuid;

pub(super) enum Order {
    Watch {
        session: Uuid,
        encounter: Uuid,
        requested: std::time::Instant,
    },
    Launch {
        encounter: Uuid,
        players: Vec<Entrant>,
        foe: super::duel::Foe,
    },
    Reconcile {
        encounter: Uuid,
    },
}

pub(crate) struct Orders(mpsc::Receiver<Order>);

impl Orders {
    pub(super) fn channel() -> (mpsc::Sender<Order>, Self) {
        let (tx, rx) = mpsc::channel(32);
        (tx, Self(rx))
    }

    pub(crate) fn start(mut self, state: &Shared) {
        let state = Arc::downgrade(state);
        tokio::spawn(async move {
            while let Some(order) = self.0.recv().await {
                let Some(state) = state.upgrade() else { break };
                match order {
                    Order::Watch {
                        session,
                        encounter,
                        requested,
                    } => {
                        super::watching::authorize(&state, session, encounter, requested);
                    }
                    Order::Launch {
                        encounter,
                        players,
                        foe,
                    } => {
                        super::duel::launch(state, encounter, players, foe).await;
                    }
                    Order::Reconcile { encounter } => {
                        super::duel::reconcile(state, encounter).await;
                    }
                }
            }
        });
    }
}
