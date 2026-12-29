//! What a desktop or a phone gives the account: sockets, a clock and a thread
//! that can wait. `page.rs` is the same for a browser.
use std::time::{Duration, SystemTime};
use ureq::{config::ConfigBuilder, typestate::AgentScope};

/// The time of day.
pub(crate) fn now() -> SystemTime {
    SystemTime::now()
}

pub(crate) use std::thread::sleep as pause;

/// Settings of an agent that proves whom it speaks to.
pub(crate) fn connected(_: bool, _: Duration) -> ConfigBuilder<AgentScope> {
    ureq::Agent::config_builder().tls_config(
        ureq::tls::TlsConfig::builder()
            .root_certs(ureq::tls::RootCerts::WebPki)
            .disable_verification(false)
            .build(),
    )
}
