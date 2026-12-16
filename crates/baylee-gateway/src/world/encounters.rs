//! Serialized orders keep reconciliation behind an already accepted launch,
//! even across realm reconnects. Database work must not block simulation I/O.
use crate::Shared;
use baylee_world_protocol::{EnemySetup, Entrant};
use std::sync::Arc;
use tokio::sync::mpsc;
use uuid::Uuid;

pub(super) enum Order {
    Launch {
        encounter: Uuid,
        players: Vec<Entrant>,
        tier: u8,
        enemy: EnemySetup,
        rival: baylee_world_protocol::Rival,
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
                    Order::Launch {
                        encounter,
                        players,
                        tier,
                        enemy,
                        rival,
                    } => {
                        super::duel::launch(state, encounter, players, tier, enemy, rival).await;
                    }
                    Order::Reconcile { encounter } => {
                        super::duel::reconcile(state, encounter).await;
                    }
                }
            }
        });
    }
}
