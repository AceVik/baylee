//! A connection of its own for calls, to the signed-in Central endpoint, and
//! the doors of the gateways a call may go over.
//!
//! Who is called wants to hear of it at once, so what a call has to say does
//! not queue behind the account's other work.

use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use central_api::SignedToken;
use central_api::call::relay::{Ask, Door, PATH, Place, Side};
use central_api::call::{CallRequest, CallResponse};
use url::Url;
use zeroize::Zeroizing;

use crate::{Account, Error, http, wire};

/// What a call waits for may take so long at most.
const PATIENT: Duration = Duration::from_secs(8);
/// How long a gateway may take to give a place. There is another one.
const ENTERS: Duration = Duration::from_secs(4);
/// The longest answer of a gateway, and the most addresses in one.
const LONGEST: u64 = 4096;
const ADDRESSES: usize = 4;

/// Made on the account's worker and used on the calls' own thread.
pub struct Link {
    bearer: Zeroizing<String>,
    agent: ureq::Agent,
    origin: String,
    deployed: bool,
}

impl Account {
    /// A connection for calls, without the account's keys.
    #[must_use]
    pub fn call_link(&self) -> Option<Link> {
        let deployed = self.http.endpoint().is_deployed();
        Some(Link {
            agent: http::agent_for_files(deployed, PATIENT),
            deployed,
            origin: self.endpoint_origin().trim_end_matches('/').into(),
            bearer: self.bearer_header()?,
        })
    }
}

impl Link {
    /// Asks Central once.
    ///
    /// # Errors
    /// `Conflict` if a friend's devices are others now, `Busy` if it is asked
    /// too often, `Unavailable` without an answer, and `Rejected` for what may
    /// not be, which is also what a Central without calls says.
    pub fn ask(&self, request: CallRequest) -> Result<CallResponse, Error> {
        let request = wire::Request::Call { request };
        let bytes = Zeroizing::new(central_api::encode(&request)?);
        let response = self
            .agent
            .post(format!("{}/v1/native", self.origin))
            .header("Content-Type", "application/json")
            .header("Authorization", self.bearer.as_str())
            .header(central_api::PROTOCOL_HEADER, central_api::PROTOCOL_VERSION)
            .send(bytes.as_slice())
            .map_err(|_| Error::Unavailable)?;
        match http::decode_response(response)? {
            wire::Response::Call { response } => Ok(response),
            _ => Err(Error::Rejected),
        }
    }

    /// A gateway Central named for a call. None if this client would not speak to
    /// one at such an address.
    #[must_use]
    pub fn gate(&self, door: Door) -> Option<Gate> {
        let development = !self.deployed;
        central_api::gateway::validate_origin(&door.gateway, development).ok()?;
        Some(Gate {
            agent: http::agent_for_files(self.deployed, ENTERS),
            origin: door.gateway,
            ticket: door.ticket,
            development,
        })
    }
}

/// The door of a gateway a call may go over. It hears Central's word for this
/// call and nothing of the account's sign-ins, be it at Central or there.
pub struct Gate {
    agent: ureq::Agent,
    origin: String,
    ticket: SignedToken,
    development: bool,
}

/// A place at a gateway.
pub struct Entered {
    /// Its number.
    pub number: u64,
    /// This end at the gateway's relay, if the place is a new one.
    pub side: Side,
    /// Where the relay takes datagrams; nowhere if the gateway has no such port.
    pub udp: Vec<SocketAddr>,
}

impl Gate {
    /// The gateway's address.
    #[must_use]
    pub fn origin(&self) -> &str {
        &self.origin
    }

    /// Asks for a place, or for more time at the one with this `number`. It looks
    /// the gateway's name up as well, so it may take its time.
    ///
    /// # Errors
    /// `Unavailable` without an answer or without room, and what a refusal says.
    pub fn enter(&self, number: Option<u64>) -> Result<Entered, Error> {
        // A ticket is copied for nothing but to show it.
        let ticket = SignedToken::new(Zeroizing::new(self.ticket.expose().to_owned()))?;
        let ask = Zeroizing::new(
            serde_json::to_vec(&Ask { ticket, number }).map_err(|_| Error::Rejected)?,
        );
        let mut response = self
            .agent
            .post(format!("{}{PATH}", self.origin))
            .header("Content-Type", "application/json")
            .send(ask.as_slice())
            .map_err(|_| Error::Unavailable)?;
        if let Some(error) = http::status_error(response.status().as_u16()) {
            return Err(error);
        }
        let body = response.body_mut().with_config().limit(LONGEST);
        let body = body.read_to_vec().map_err(|_| Error::Unavailable)?;
        let place: Place = serde_json::from_slice(&body).map_err(|_| Error::Rejected)?;
        Ok(Entered {
            number: place.number,
            side: Side::new(place.number, &self.ticket),
            udp: self.datagrams(&place),
        })
    }

    /// Where the relay takes datagrams: at the gateway's own host, or where it
    /// says.
    fn datagrams(&self, place: &Place) -> Vec<SocketAddr> {
        let own = place.port.filter(|port| *port != 0).map(|port| {
            let url = Url::parse(&self.origin).ok();
            let found = url.and_then(|url| url.socket_addrs(|| None).ok());
            one_of_each(found.into_iter().flatten(), port)
        });
        let named = place.udp.iter().take(ADDRESSES).copied();
        let named = named.filter(|at| may_be_named(*at, self.development));
        own.into_iter().flatten().chain(named).collect()
    }

    /// The address of the tunnel for a network without datagrams.
    #[must_use]
    pub fn tunnel(&self) -> String {
        // `http` becomes `ws`, `https` becomes `wss`.
        let rest = self.origin.strip_prefix("http").unwrap_or_default();
        format!("ws{rest}{PATH}")
    }
}

/// The first address of either internet a name was found at, with this port. The
/// line tries one of each.
fn one_of_each(found: impl Iterator<Item = SocketAddr>, port: u16) -> Vec<SocketAddr> {
    let mut all: Vec<SocketAddr> = Vec::new();
    for at in found {
        if !all.iter().any(|one| one.is_ipv6() == at.is_ipv6()) {
            all.push(SocketAddr::new(at.ip(), port));
        }
    }
    all
}

/// Whether a gateway may point a client at this address: one of the internet,
/// and nothing in the network the client is in.
fn may_be_named(at: SocketAddr, development: bool) -> bool {
    let inside = match at.ip() {
        IpAddr::V4(ip) => {
            let [a, b, ..] = ip.octets();
            ip.is_private()
                || ip.is_link_local()
                || ip.is_documentation()
                // This network, shared ones, and what has no one owner.
                || a == 0
                || a == 100 && (64..128).contains(&b)
                || a >= 224
        }
        // Only what is given out on the internet, without its examples.
        IpAddr::V6(ip) => {
            ip.segments()[0] & 0xe000 != 0x2000 || ip.segments()[..2] == [0x2001, 0xdb8]
        }
    };
    at.port() != 0 && (development && at.ip().is_loopback() || !inside && !at.ip().is_loopback())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gate(origin: &str, development: bool) -> Option<Gate> {
        let link = Link {
            bearer: Zeroizing::new("Bearer none".into()),
            agent: http::agent_for_files(!development, PATIENT),
            origin: "https://central.example".into(),
            deployed: !development,
        };
        link.gate(Door {
            gateway: origin.into(),
            ticket: SignedToken::try_from("a.b.c".to_owned()).unwrap(),
        })
    }

    #[test]
    fn a_gate_is_at_a_gateway_s_address_and_nowhere_else() {
        let live = gate("https://play.example", false).unwrap();
        assert_eq!(live.tunnel(), "wss://play.example/call/relay");
        assert_eq!(live.origin(), "https://play.example");
        let local = gate("http://127.0.0.1:28766", true).unwrap();
        assert_eq!(local.tunnel(), "ws://127.0.0.1:28766/call/relay");
        for wrong in [
            "http://play.example",
            "http://127.0.0.1:28766",
            "https://play.example/",
            "https://play.example/x",
            "https://me:word@play.example",
            "https://play.example?x",
            "file:///etc",
            "play.example",
        ] {
            assert!(gate(wrong, false).is_none(), "{wrong}");
        }
        assert!(gate("https://play.example", true).is_none());
    }

    #[test]
    fn a_gateway_points_at_nothing_in_the_client_s_network() {
        let at = |text: &str| text.parse::<SocketAddr>().unwrap();
        for named in ["203.0.114.7:3478", "[2a01:4f8::1]:28766"] {
            assert!(may_be_named(at(named), false), "{named}");
        }
        for inside in [
            "192.168.1.1:80",
            "10.0.0.1:53",
            "172.16.0.9:3478",
            "169.254.169.254:80",
            "100.64.0.1:3478",
            "127.0.0.1:3478",
            "0.0.0.0:3478",
            "0.1.2.3:3478",
            "224.0.0.251:5353",
            "255.255.255.255:9",
            "203.0.113.7:3478",
            "203.0.114.7:0",
            "[::1]:3478",
            "[::]:3478",
            "[fe80::1]:3478",
            "[fd00::1]:3478",
            "[ff02::fb]:5353",
            "[2001:db8::1]:3478",
            "[::ffff:192.168.1.1]:3478",
        ] {
            assert!(!may_be_named(at(inside), false), "{inside}");
        }
        assert!(may_be_named(at("127.0.0.1:3478"), true));
        assert!(!may_be_named(at("192.168.1.1:3478"), true));
    }

    #[test]
    fn a_name_gives_one_address_of_either_internet() {
        let found = [
            "192.0.2.1:443",
            "192.0.2.2:443",
            "[2001:db8::1]:443",
            "[2001:db8::2]:443",
        ];
        let found = found.map(|at| at.parse().unwrap());
        let wanted = ["192.0.2.1:28766", "[2001:db8::1]:28766"].map(|at| at.parse().unwrap());
        assert_eq!(one_of_each(found.into_iter(), 28_766), wanted);
    }
}
