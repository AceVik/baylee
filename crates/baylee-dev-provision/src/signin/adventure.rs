//! Follow the desktop's authenticated discovery and initial projection.
//! No game commands are sent. Never propagate server text, headers or URLs.

use anyhow::{Context as _, Result, anyhow, bail, ensure};
use baylee_world_protocol::{Event, MAX_FRAME, Status, VERSION, wire};
use futures_util::StreamExt as _;
use std::{net::SocketAddr, time::Duration};
use tokio::{net::TcpStream, runtime::Runtime, time::timeout};
use tokio_tungstenite::{
    client_async_with_config,
    tungstenite::{
        Error, Message, client::IntoClientRequest, http::HeaderValue, protocol::WebSocketConfig,
    },
};

pub(super) fn address(origin: &str) -> Result<SocketAddr> {
    origin
        .strip_prefix("http://")
        .and_then(|host| host.parse::<SocketAddr>().ok())
        .filter(|host| host.ip().is_loopback() && host.port() != 0)
        .context("Adventure needs the stack's numeric loopback gateway")
}

pub(super) fn prove(
    runtime: &Runtime,
    http: &ureq::Agent,
    gateway: SocketAddr,
    token: &str,
) -> Result<()> {
    let mut reply = http
        .get(format!("http://{gateway}/world/status"))
        .header("Authorization", format!("Bearer {token}"))
        .call()
        .map_err(|error| match error {
            ureq::Error::StatusCode(code) => anyhow!("Adventure discovery refused (HTTP {code})"),
            _ => anyhow!("Adventure discovery failed"),
        })?;
    ensure!(
        reply.status() == 200,
        "unexpected Adventure discovery response"
    );
    let status: Status = reply
        .body_mut()
        .with_config()
        .limit(1024)
        .read_json()
        .map_err(|_| anyhow!("invalid Adventure discovery response"))?;
    ensure!(status.version == VERSION, "incompatible Adventure protocol");
    ensure!(status.online, "Adventure is offline");
    // Bound the entire socket lifetime, including a peer that trickles data.
    runtime.block_on(async {
        timeout(Duration::from_secs(20), selection(gateway, token))
            .await
            .context("timed out waiting for Adventure character selection")?
    })
}

async fn selection(gateway: SocketAddr, token: &str) -> Result<()> {
    let mut request = format!("ws://{gateway}/world/ws?version={VERSION}")
        .into_client_request()
        .map_err(|_| anyhow!("could not prepare the Adventure upgrade"))?;
    let mut header = HeaderValue::from_str(&format!("Bearer {token}"))
        .map_err(|_| anyhow!("invalid Adventure authorization"))?;
    header.set_sensitive(true);
    request.headers_mut().insert("Authorization", header);
    let config = WebSocketConfig::default()
        .max_message_size(Some(MAX_FRAME))
        .max_frame_size(Some(MAX_FRAME));
    let stream = TcpStream::connect(gateway)
        .await
        .map_err(|_| anyhow!("could not reach the Adventure gateway"))?;
    let (mut socket, _) = client_async_with_config(request, stream, Some(config))
        .await
        .map_err(|error| match error {
            Error::Http(reply) => anyhow!(
                "Adventure upgrade refused (HTTP {})",
                reply.status().as_u16()
            ),
            _ => anyhow!("Adventure socket upgrade failed"),
        })?;
    let result = loop {
        match socket.next().await {
            Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
            Some(Ok(Message::Binary(payload))) => break selection_event(&payload),
            _ => {
                break Err(anyhow!(
                    "Adventure socket ended without character selection"
                ));
            }
        }
    };
    let _ = socket.close(None).await;
    result
}

fn selection_event(payload: &[u8]) -> Result<()> {
    ensure!(payload.len() <= MAX_FRAME, "oversized Adventure projection");
    match wire::decode::<Event>(payload) {
        Ok(event @ (Event::Create | Event::Roster(_))) if event.valid() => Ok(()),
        Ok(_) => bail!("Adventure did not offer valid character selection"),
        Err(_) => bail!("invalid Adventure player message"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::{Appearance, Hero, Zone};
    use uuid::Uuid;

    #[test]
    fn only_a_direct_loopback_gateway_is_eligible() {
        for origin in ["http://127.0.0.1:28766", "http://[::1]:28766"] {
            assert!(address(origin).is_ok());
        }
        for origin in [
            "http://localhost:28766",
            "http://192.0.2.1:28766",
            "http://127.0.0.1:0",
            "http://someone@127.0.0.1:28766",
            "http://127.0.0.1:28766/other",
        ] {
            assert!(address(origin).is_err());
        }
    }

    #[test]
    fn a_fresh_account_or_a_valid_roster_proves_entry() {
        let hero = Hero {
            id: Uuid::now_v7(),
            name: "Scout".into(),
            appearance: Appearance::default(),
            starter: 1,
            zone: Zone::Town,
        };
        let check = |event| selection_event(&wire::encode(&event).unwrap());
        check(Event::Create).unwrap();
        check(Event::Roster(vec![hero.clone()])).unwrap();
        assert!(check(Event::Roster(vec![])).is_err());
        assert!(check(Event::Roster(vec![hero.clone(), hero])).is_err());
        assert!(check(Event::Notice(baylee_world_protocol::Notice::Unavailable)).is_err());
    }

    #[test]
    fn a_reflected_or_oversized_value_is_never_reported() {
        let error = selection_event(&wire::encode("reflected").unwrap()).unwrap_err();
        assert!(!format!("{error:#}").contains("reflected"));
        assert!(selection_event(br#""Create""#).is_err());
        let mut padded = wire::encode(&Event::Create).unwrap();
        padded.resize(MAX_FRAME + 1, 0);
        assert!(selection_event(&padded).is_err());
    }
}
