//! Native owner API; human choices never enter the operator/verification namespace.
use crate::identity::Central;
use baylee_tower_api::{Request, Response};
use baylee_tower_store::{Snapshot, Store};
use central_api::Endpoint;
use std::sync::{Arc, Mutex, OnceLock};
use tokio::sync::Semaphore;
use uuid::Uuid;

mod dispatch;
mod http;
mod limits;
mod live;
mod socket;

/// Authenticated player service. Clone the Arc, not an account authorization result.
pub struct Players {
    store: Store,
    central: Central,
    slots: Semaphore,
    limits: Mutex<limits::Limits>,
    record_bytes: u64,
    sockets: Arc<Semaphore>,
    live: OnceLock<live::Changes>,
    connections: Mutex<std::collections::BTreeMap<Uuid, u8>>,
    /// Sockets of a page that have not shown whose they are. Few of their own, so
    /// that nobody without a ticket takes an installed client's place.
    unproven: Arc<Semaphore>,
    /// Which addresses those are of.
    waiting: limits::Places,
    /// Which addresses the requests are of that are being read.
    asking: limits::Places,
    /// The one page whose sockets are taken.
    page: Option<String>,
}

impl Players {
    /// Configure one trusted Central and one canonical Tower origin. Does not listen.
    /// The listener must be private behind verified HTTPS in production; no forwarded
    /// header can replace this explicit origin or select an identity endpoint. The
    /// address the proxy names decides only whose requests count together.
    /// # Errors
    /// Invalid destination or private-record budget.
    pub fn new(
        store: Store,
        endpoint: &Endpoint,
        own_origin: &str,
        record_bytes: u64,
    ) -> Result<Self, crate::Error> {
        if record_bytes == 0 || record_bytes > baylee_tower::v2::execution::MAX_RECORD_BYTES {
            return Err(crate::Error::Contract);
        }
        Ok(Self {
            store,
            central: Central::new(endpoint, own_origin)?,
            slots: Semaphore::new(16),
            limits: Mutex::new(limits::Limits::new()),
            record_bytes,
            sockets: Arc::new(Semaphore::new(256)),
            live: OnceLock::new(),
            connections: Mutex::new(std::collections::BTreeMap::new()),
            unproven: Arc::new(Semaphore::new(64)),
            waiting: limits::Places::new(limits::WAITING),
            asking: limits::Places::new(limits::ASKING),
            page: endpoint
                .legacy_origin()
                .is_some()
                .then(|| central_api::PLAY_ORIGIN.into()),
        })
    }

    /// Takes the sockets of a developer's page, served on this machine. Beside the
    /// live Central the page is Baylee's own and never another.
    /// # Errors
    /// The live Central, or an origin off this machine.
    pub fn with_page(mut self, origin: &str) -> Result<Self, crate::Error> {
        if self.page.is_some() || central_api::gateway::validate_origin(origin, true).is_err() {
            return Err(crate::Error::Contract);
        }
        self.page = Some(origin.into());
        Ok(self)
    }

    /// The native player endpoint and the socket of Baylee's own page. No browser
    /// CORS, operator routes or state override.
    /// Listen with `baylee_metered::Accepting` and hand on its `Switch`, by which a
    /// socket is read at its pace.
    pub fn router(self: Arc<Self>) -> axum::Router {
        http::router(self)
    }
}

fn project(snapshot: Snapshot) -> baylee_tower_api::Run {
    baylee_tower_api::Run::project(snapshot.id, snapshot.cohort, snapshot.state)
}

fn response(snapshot: Snapshot) -> Response {
    Response::Run {
        run: Box::new(project(snapshot)),
    }
}

pub(super) use crate::http::Failure;
