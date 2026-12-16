//! Only a loopback port is accepted. No environment proxies, redirects,
//! supplied secrets, credential files or HTTP response bodies in errors.
use anyhow::{Context, Result, anyhow, ensure};
use baylee_world_protocol::{MAX_FRAME, Status, VERSION};
use serde_json::{Value, json};
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async_with_config,
    tungstenite::{client::IntoClientRequest, protocol::WebSocketConfig},
};

pub(super) type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;
const IO: Duration = Duration::from_secs(5);

pub(super) struct Local {
    port: u16,
    http: ureq::Agent,
}

impl Local {
    pub fn new(port: u16) -> Self {
        Self {
            port,
            http: ureq::Agent::config_builder()
                .proxy(None)
                .max_redirects(0)
                .timeout_global(Some(IO))
                .http_status_as_error(false)
                .build()
                .new_agent(),
        }
    }

    fn request(&self, path: &str, bearer: Option<&str>, body: Option<Value>) -> Result<Value> {
        let url = format!("http://127.0.0.1:{}{path}", self.port);
        let mut response = if let Some(content) = body {
            let mut post = self.http.post(url);
            if let Some(secret) = bearer {
                post = post.header("Authorization", format!("Bearer {secret}"));
            }
            post.send_json(content)
        } else {
            let mut get = self.http.get(url);
            if let Some(secret) = bearer {
                get = get.header("Authorization", format!("Bearer {secret}"));
            }
            get.call()
        }
        .map_err(|_| anyhow!("{path} transport failure"))?;
        let code = response.status().as_u16();
        ensure!((200..300).contains(&code), "{path} returned HTTP {code}");
        if code == 204 {
            return Ok(Value::Null);
        }
        response
            .body_mut()
            .with_config()
            .limit(131_072)
            .read_json()
            .map_err(|_| anyhow!("{path} returned invalid JSON"))
    }

    pub fn online_workers(&self) -> Result<u64> {
        let health = self.request("/health", None, None)?;
        let world = &health["world"];
        let count = world["workers"]
            .as_u64()
            .context("missing /health world worker count")?;
        Ok(if world["online"] == true { count } else { 0 })
    }

    pub fn guest(&self, name: &str) -> Result<Guest<'_>> {
        let response = self.request("/auth/guest", None, Some(json!({"display_name":name})))?;
        ensure!(response["guest"] == true, "expected a guest session");
        let guest = Guest {
            local: self,
            token: secret(&response, "token")?.to_owned(),
        };
        let status: Status =
            serde_json::from_value(self.request("/world/status", Some(&guest.token), None)?)
                .context("invalid world status")?;
        ensure!(
            status.online && status.version == VERSION,
            "world unavailable or incompatible"
        );
        Ok(guest)
    }

    async fn connect(&self, path: &str, bearer: Option<&str>, limit: usize) -> Result<Socket> {
        let mut request = format!("ws://127.0.0.1:{}{path}", self.port)
            .into_client_request()
            .map_err(|_| anyhow!("could not prepare socket"))?;
        if let Some(secret) = bearer {
            request
                .headers_mut()
                .insert("Authorization", format!("Bearer {secret}").parse()?);
        }
        let config = WebSocketConfig::default()
            .max_message_size(Some(limit))
            .max_frame_size(Some(limit));
        let (socket, _) = timeout(IO, connect_async_with_config(request, Some(config), true))
            .await?
            .map_err(|_| anyhow!("websocket upgrade refused"))?;
        Ok(socket)
    }

    fn game_ticket(&self, socket: &str, game: &str, token: &str) -> Result<String> {
        let id = uuid::Uuid::try_parse(game).context("invalid table ID")?;
        ensure!(
            id.to_string() == game && id.get_version_num() == 7,
            "unexpected table identity"
        );
        // The gateway waits for the engine on this socket. A single-use
        // ticket goes into the upgrade path, never the seat or login token.
        let ticket = self.request(
            baylee_protocol::WS_TICKET_PATH,
            Some(token),
            Some(json!({"socket": socket, "game": game})),
        )?;
        Ok(secret(&ticket, "ticket")?.to_owned())
    }

    pub async fn table(&self, game: &str, token: &str) -> Result<Socket> {
        let ticket = self.game_ticket("seat", game, token)?;
        let path = baylee_protocol::seat_socket_path(game, &ticket);
        self.connect(&path, None, 8 * 1024 * 1024).await
    }
}

fn secret<'a>(response: &'a Value, field: &str) -> Result<&'a str> {
    response[field]
        .as_str()
        .filter(|value| value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit()))
        .context("missing or malformed gateway credential")
}

/// Fresh guest created by this invocation. Logout even on early return.
pub(super) struct Guest<'a> {
    local: &'a Local,
    token: String,
}

impl Guest<'_> {
    pub async fn watch(&self, game: &str) -> Result<Socket> {
        let ticket = self.local.game_ticket("watch", game, &self.token)?;
        let path = baylee_protocol::watch_socket_path(game, &ticket);
        self.local.connect(&path, None, 8 * 1024 * 1024).await
    }

    pub async fn world(&self) -> Result<Socket> {
        self.local
            .connect(
                &format!("/world/ws?version={VERSION}"),
                Some(&self.token),
                MAX_FRAME,
            )
            .await
    }
}

impl Drop for Guest<'_> {
    fn drop(&mut self) {
        if let Err(e) = self
            .local
            .request("/auth/logout", Some(&self.token), Some(json!({})))
        {
            eprintln!("Guest cleanup failed: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_fixed_length_hex_ticket_can_enter_the_upgrade_path() {
        let expected = "e".repeat(64);
        let good = json!({"ticket":expected});
        assert_eq!(secret(&good, "ticket").unwrap(), expected);
        for bad in ["&".repeat(64), "f".repeat(63), String::new()] {
            let error = secret(&json!({"ticket":bad}), "ticket").unwrap_err();
            assert_eq!(error.to_string(), "missing or malformed gateway credential");
        }
    }
}
