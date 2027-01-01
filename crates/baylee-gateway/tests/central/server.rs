//! Owned Central and gateway listeners for the synthetic integration fixture.
use super::{BridgeFile, Endpoint, Token, aliases, bridge_file, common};
use central_crypto::jwt::SigningKey;
use central_crypto::opaque::server::ServerKeys;
use central_http::DevelopmentServer;
use central_identity::{IdentityService, TokenKeys};
use central_postgres::{AccountStore, LegacyStore};
use std::{
    net::{SocketAddr, TcpStream},
    sync::Arc,
    time::Duration,
};
use tokio::{runtime::Runtime, sync::oneshot, task::JoinHandle};

#[cfg(feature = "test-packages")]
#[path = "wire.rs"]
mod wire;

/// The label under which [`serve`] puts a [`wire::Wire`] before Central.
#[cfg(feature = "test-packages")]
pub(super) const CUTTABLE: &str = "central-cuttable";
/// The label under which [`serve`] keeps Central's own gateway in
/// [`Served::own`].
#[cfg(feature = "test-packages")]
pub(super) const OWN: &str = "central-own";

/// A Central development server over the fixture's store, its identity
/// service (with `terms` in force) and a gateway bridged to it.
pub(super) struct Served {
    pub(super) endpoint: Endpoint,
    pub(super) gateway: common::Gateway,
    pub(super) origin: String,
    pub(super) service: Arc<IdentityService>,
    /// The bridge credential the gateway holds, for a second bridge-mode
    /// gateway (`central/official.rs`).
    pub(super) bridge: Token,
    pub(super) secret_file: BridgeFile,
    pub(super) stop: oneshot::Sender<()>,
    pub(super) serving: JoinHandle<()>,
    pub(super) address: SocketAddr,
    pub(super) gateway_address: SocketAddr,
    /// Under [`OWN`] the bridged gateway whose address Central knows as its
    /// own, for a case to host ranked matches with; `gateway` is a second one.
    #[cfg(feature = "test-packages")]
    pub(super) own: std::sync::Mutex<Option<common::Gateway>>,
    pub(super) tower: Option<super::tower_native::Fixture>,
    /// Restarts Central: see [`Restart`].
    #[cfg(feature = "test-packages")]
    pub(super) restart: tokio::sync::mpsc::UnboundedSender<Restart>,
    /// What cuts a process off from Central, under [`CUTTABLE`].
    #[cfg(feature = "test-packages")]
    pub(super) wire: Option<wire::Wire>,
}

/// Central as a new process would be: gone for `down`, then a new service over
/// new database connections, with the deployment's keys and nothing the old one
/// held in memory. (The process's few statics, caches and a connection count,
/// stay: it is not a second process.)
#[cfg(feature = "test-packages")]
pub(super) struct Restart {
    pub(super) down: Duration,
    pub(super) store: AccountStore,
    pub(super) legacy: LegacyStore,
}

#[allow(clippy::too_many_lines)]
pub(super) fn serve(
    runtime: &Runtime,
    store: &AccountStore,
    legacy: &LegacyStore,
    label: &str,
    terms: Option<baylee_account::terms::TermsDocument>,
) -> Served {
    let native_listen = if std::env::var("BAYLEE_CENTRAL_DEMO").as_deref() == Ok("1") {
        let port = std::env::var("BAYLEE_CENTRAL_DEMO_NATIVE_PORT")
            .ok()
            .map_or(0, |port| port.parse::<u16>().expect("demo native port"));
        format!("127.0.0.1:{port}")
    } else {
        "127.0.0.1:0".into()
    };
    let server = runtime
        .block_on(DevelopmentServer::bind(
            central_policy::config::Config::from_pairs([
                ("BAYLEE_CENTRAL_LISTEN", native_listen.as_str()),
                ("BAYLEE_CENTRAL_REQUEST_BYTES", "1056768"),
            ])
            .unwrap(),
        ))
        .unwrap();
    let address = server.local_addr();
    #[cfg(feature = "test-packages")]
    let wire = (label == CUTTABLE).then(|| runtime.block_on(wire::Wire::open(address)));
    #[cfg(feature = "test-packages")]
    let reached = wire.as_ref().map_or(address, |wire| wire.address);
    #[cfg(not(feature = "test-packages"))]
    let reached = address;
    let endpoint = Endpoint::development(&format!("http://{reached}")).unwrap();
    let bridge = Token::generate().unwrap();
    let secret_file = bridge_file(&endpoint, &bridge);
    let tower = runtime.block_on(super::tower_native::Fixture::optional(&endpoint));
    let mut environment = vec![
        (
            "BAYLEE_CENTRAL_CONFIG_FILE",
            secret_file.0.to_string_lossy().into_owned(),
        ),
        ("BAYLEE_BIND", "127.0.0.1".into()),
        ("BAYLEE_REGISTRATION", "open".into()),
    ];
    if let Some(tower) = &tower {
        environment.extend(tower.environment());
    }
    if std::env::var("BAYLEE_CENTRAL_ADVENT_UI").as_deref() == Ok("1") {
        environment.push(("BAYLEE_AUTH_MODE", "mixed".into()));
    }
    let gateway = common::spawn_gateway_with(label, &environment);
    #[cfg(feature = "test-packages")]
    // It is not bridged: two gateways with the one credential would both
    // speak as Central's own, and one without an agent offers no seat.
    let second = (label == OWN).then(|| common::spawn_gateway_with(label, &environment[1..]));
    let gateway_address = format!("127.0.0.1:{}", gateway.port).parse().unwrap();
    let origin = format!("http://{gateway_address}");
    if let Some(tower) = &tower {
        runtime.block_on(tower.approve(&origin));
    }
    // What a deployment keeps across restarts, and a service built from it.
    let keys = ServerKeys::generate().to_secret_bytes();
    let seed = SigningKey::generate_seed().unwrap();
    let kept: Token = serde_json::from_value(serde_json::to_value(&bridge).unwrap()).unwrap();
    let tower_origin = tower
        .as_ref()
        .map(|tower| tower.origin.clone())
        .or_else(|| super::tower_awards::enabled().then(|| super::tower_awards::ORIGIN.to_owned()));
    let at = endpoint.clone();
    let own_origin = origin.clone();
    let build = move |store: AccountStore, legacy: LegacyStore| {
        Arc::new(
            IdentityService::new(
                store,
                &at,
                ServerKeys::from_secret_bytes(&keys).unwrap(),
                &kept,
                &own_origin,
                TokenKeys::new(SigningKey::from_seed(&seed), Vec::new()).unwrap(),
            )
            .unwrap()
            .with_aliases(vec![aliases::ALIAS.into()])
            .unwrap()
            .with_terms(terms.clone())
            .with_tower(tower_origin.as_deref())
            .unwrap()
            .with_registration_challenge(0, central_crypto::proof::MIN_MEMORY, Duration::ZERO)
            .with_legacy(legacy)
            .unwrap(),
        )
    };
    let service = build(store.clone(), legacy.clone());
    let (stop, stopped) = oneshot::channel();
    // The listener insists on its own address; with a wire before it, what
    // everybody else is told is the wire's.
    let served_endpoint = Endpoint::development(&format!("http://{address}")).unwrap();
    let identity = Arc::clone(&service);
    #[cfg(not(feature = "test-packages"))]
    let serving = runtime.spawn(async move {
        server
            .run_with_identity(&served_endpoint, identity, async {
                let _ = stopped.await;
            })
            .await
            .unwrap();
    });
    #[cfg(feature = "test-packages")]
    let (restart, mut restarts) = tokio::sync::mpsc::unbounded_channel::<Restart>();
    #[cfg(feature = "test-packages")]
    let serving = runtime.spawn(async move {
        let mut server = server;
        let mut stopped = stopped;
        let mut identity = identity;
        loop {
            let (end, ended) = oneshot::channel::<()>();
            let serving_identity = Arc::clone(&identity);
            let at = served_endpoint.clone();
            let mut run = tokio::spawn(async move {
                server
                    .run_with_identity(&at, serving_identity, async {
                        let _ = ended.await;
                    })
                    .await
                    .unwrap();
            });
            let down = tokio::select! {
                _ = &mut stopped => None,
                down = restarts.recv() => down,
            };
            let _ = end.send(());
            // Sockets that never end by themselves go with their process.
            if tokio::time::timeout(Duration::from_secs(3), &mut run)
                .await
                .is_err()
            {
                run.abort();
            }
            let Some(restart) = down else { return };
            identity = build(restart.store, restart.legacy);
            tokio::time::sleep(restart.down).await;
            server = DevelopmentServer::bind(
                central_policy::config::Config::from_pairs([
                    ("BAYLEE_CENTRAL_LISTEN", address.to_string().as_str()),
                    ("BAYLEE_CENTRAL_REQUEST_BYTES", "1056768"),
                ])
                .unwrap(),
            )
            .await
            .unwrap();
        }
    });
    common::central_ready(gateway.port);
    #[cfg(feature = "test-packages")]
    let (gateway, own) = match second {
        Some(second) => (second, Some(gateway)),
        None => (gateway, None),
    };
    Served {
        endpoint,
        gateway,
        #[cfg(feature = "test-packages")]
        own: std::sync::Mutex::new(own),
        origin,
        service,
        bridge,
        secret_file,
        stop,
        serving,
        address,
        gateway_address,
        tower,
        #[cfg(feature = "test-packages")]
        restart,
        #[cfg(feature = "test-packages")]
        wire,
    }
}

impl Served {
    /// Stops the gateway and Central, and checks both listeners are gone.
    pub(super) fn close(self, runtime: &Runtime) {
        drop(self.gateway);
        drop(self.secret_file);
        if let Some(tower) = self.tower {
            runtime.block_on(tower.close());
        }
        let _ = self.stop.send(());
        runtime.block_on(async {
            tokio::time::timeout(Duration::from_secs(5), self.serving)
                .await
                .unwrap()
                .unwrap();
        });
        for closed in [self.address, self.gateway_address] {
            // Windows may report loopback refusal after about two seconds; a
            // shorter timeout is not evidence that a listener remains or closed.
            let error = TcpStream::connect_timeout(&closed, Duration::from_secs(5))
                .expect_err("owned service listener must be closed");
            assert_eq!(error.kind(), std::io::ErrorKind::ConnectionRefused);
        }
    }
}
