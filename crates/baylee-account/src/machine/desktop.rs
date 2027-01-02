//! What a desktop or a phone gives the account: sockets, a clock and a thread
//! that can wait. `page.rs` is the same for a browser.
use std::time::{Duration, SystemTime};
use ureq::{config::ConfigBuilder, typestate::AgentScope};

#[cfg(feature = "client")]
pub mod calls;
#[cfg(feature = "client")]
pub mod chat_media;
#[cfg(feature = "client")]
pub mod quick;

/// The time of day.
pub(crate) fn now() -> SystemTime {
    SystemTime::now()
}

pub(crate) use std::thread::sleep as pause;

/// Where Central answers an installed client.
pub(crate) fn asked_at(central: &crate::Endpoint) -> String {
    central.native_url()
}

/// The origin of the ranked relay an installed client plays through.
#[cfg(feature = "client")]
pub(crate) fn relay_of(central: &crate::Endpoint) -> String {
    central.origin().into()
}

/// Where Central takes a file of an installed client's, and how.
#[cfg(feature = "client")]
pub(crate) fn upload_at(
    agent: &ureq::Agent,
    central: &crate::Endpoint,
    path: &str,
) -> ureq::RequestBuilder<ureq::typestate::WithBody> {
    agent.put(format!("{}{path}", central.origin()))
}

/// Settings of an agent that proves whom it speaks to.
pub(crate) fn connected(_: bool, _: Duration) -> ConfigBuilder<AgentScope> {
    ureq::Agent::config_builder().tls_config(
        ureq::tls::TlsConfig::builder()
            .root_certs(ureq::tls::RootCerts::WebPki)
            .disable_verification(false)
            .build(),
    )
}
