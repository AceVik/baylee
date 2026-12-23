//! Which networks this computer is on, and who reaches the party over one.
//!
//! Beside the own computer a party is on one network at a time, the one its host
//! sees and can change. It listens on this computer's address there and on no
//! other, and only to that network's own computers: a company's tunnel or a
//! second network on the same machine is not the party's, unless the host says
//! so. Guests type an IPv4 address, so there is no IPv6.

use baylee_party_wire::host::NetworkView;
use baylee_party_wire::limits::PEOPLE;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use sysinfo::MacAddr;
use tokio::net::{TcpListener, TcpStream};

/// How many connections may wait to be accepted. More are the network's flood.
const WAITING: i32 = PEOPLE as i32 * 2;

/// Interfaces between a computer and its own virtual machines and containers.
/// Nobody else is there, so their addresses would only confuse.
const INSIDE: [&str; 5] = ["docker", "br-", "veth", "virbr", "vEthernet"];

/// How tunnels are called that look like a network card otherwise.
const TUNNELS: [&str; 9] = [
    "tun",
    "tap",
    "vpn",
    "wg",
    "ppp",
    "wireguard",
    "tailscale",
    "zerotier",
    "openvpn",
];

/// One network this computer is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Network {
    /// What the system calls the interface.
    pub name: String,
    pub address: Ipv4Addr,
    pub prefix: u8,
    pub tunnel: bool,
}

/// The networks this computer is on now, the likely one first and those of a
/// bare cable between two computers after the others; tunnels last. Asks the
/// system: not on a thread that serves anybody.
pub(crate) fn networks() -> Vec<Network> {
    let Ok(networks) = sysinfo::Networks::new_with_refreshed_list() else {
        return Vec::new();
    };
    let all = networks
        .iter()
        .flat_map(|(name, network)| {
            let name = name.to_string_lossy();
            let mac = network.mac_address();
            network
                .ip_networks()
                .iter()
                .filter_map(|one| Network::found(&name, mac, one.addr, one.prefix))
                .collect::<Vec<_>>()
        })
        .collect();
    sorted(all, preferred())
}

/// The address this computer would speak from to the rest of the world: the
/// network people mean. Nothing is sent for this.
fn preferred() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    // An address for examples (RFC 5737). Connecting only picks a route.
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(address) => Some(address),
        IpAddr::V6(_) => None,
    }
}

fn sorted(mut all: Vec<Network>, preferred: Option<Ipv4Addr>) -> Vec<Network> {
    all.sort_by_key(|one| {
        (
            one.tunnel,
            one.address.is_link_local(),
            Some(one.address) != preferred,
            one.address,
        )
    });
    all.dedup_by_key(|one| one.address);
    all
}

impl Network {
    /// `None` for what nobody else is on, and for IPv6.
    fn found(name: &str, mac: MacAddr, address: IpAddr, prefix: u8) -> Option<Self> {
        let IpAddr::V4(address) = address else {
            return None;
        };
        let nobody = address.is_loopback()
            || address.is_unspecified()
            || !NEIGHBOURS.contains(&prefix)
            || INSIDE.iter().any(|start| name.starts_with(start));
        let called = name.to_lowercase();
        (!nobody).then(|| Self {
            name: name.to_owned(),
            address,
            prefix,
            // A tunnel has no card, so no number of one.
            tunnel: mac == MacAddr::UNSPECIFIED
                || prefix <= WIDE
                || TUNNELS.iter().any(|tunnel| called.contains(tunnel)),
        })
    }

    /// Whether `peer` is on it. So a computer with a public address does not
    /// have its party on the internet, whatever stands between them or does not.
    pub fn holds(&self, peer: IpAddr) -> bool {
        match peer.to_canonical() {
            IpAddr::V4(peer) if NEIGHBOURS.contains(&self.prefix) => {
                (self.address.to_bits() ^ peer.to_bits()) >> (32 - u32::from(self.prefix)) == 0
            }
            _ => false,
        }
    }

    pub fn view(&self, open: Option<Ipv4Addr>) -> NetworkView {
        NetworkView {
            name: self.name.clone(),
            address: self.address,
            tunnel: self.tunnel,
            open: open == Some(self.address),
        }
    }
}

/// The networks with room for somebody else, up to the widest private one
/// (`10.0.0.0/8`).
const NEIGHBOURS: std::ops::RangeInclusive<u8> = 8..=30;

/// One this wide is more often a tunnel than a home, so its host picks it.
const WIDE: u8 = 15;

/// Which network the party is on.
#[derive(Debug, Default)]
pub(crate) struct Choice {
    /// The interface, once there was one, and this computer's address there. It is
    /// kept while it is gone: a party does not move to another network because a
    /// cable was pulled.
    on: Option<(String, Ipv4Addr)>,
}

impl Choice {
    /// The host's own choice. `false`: there is no such network.
    pub fn pick(&mut self, address: Ipv4Addr, all: &[Network]) -> bool {
        let picked = all.iter().find(|one| one.address == address);
        if let Some(picked) = picked {
            self.on = Some((picked.name.clone(), address));
        }
        picked.is_some()
    }

    /// The network as things stand. A tunnel only when the host picked it.
    pub fn of<'a>(&mut self, all: &'a [Network]) -> Option<&'a Network> {
        let Some((name, address)) = &self.on else {
            let likely = all.iter().find(|one| !one.tunnel)?;
            self.on = Some((likely.name.clone(), likely.address));
            return Some(likely);
        };
        let there = || all.iter().filter(|one| one.name == *name);
        // The router may give it another address.
        there()
            .find(|one| one.address == *address)
            .or_else(|| there().next())
    }
}

/// A listening socket for this computer or for one network.
pub(crate) struct Door {
    socket: TcpListener,
    network: Option<Network>,
}

impl Door {
    /// The own computer's.
    pub fn of_this_computer(port: u16) -> io::Result<Self> {
        Ok(Self {
            socket: listener((Ipv4Addr::LOCALHOST, port).into())?,
            network: None,
        })
    }

    /// A network's, on this computer's address there.
    pub fn of(network: Network, port: u16) -> io::Result<Self> {
        Ok(Self {
            socket: listener((network.address, port).into())?,
            network: Some(network),
        })
    }

    pub fn port(&self) -> io::Result<u16> {
        Ok(self.socket.local_addr()?.port())
    }

    /// Whoever comes next and may. `None`: they may not, or the system could not.
    pub async fn accept(&self) -> io::Result<Option<(TcpStream, IpAddr)>> {
        let (stream, from) = std::future::poll_fn(|context| {
            crate::engine::without_a_child(|| {
                self.socket.poll_accept(context).map(|accepted| {
                    let (stream, from) = accepted?;
                    keep_to_ourselves(&stream)?;
                    Ok::<_, io::Error>((stream, from))
                })
            })
        })
        .await?;
        let from = from.ip().to_canonical();
        // The address they spoke to is this socket's, so it is this network
        // they came over, or one that forwards to it: then they are none of its
        // own.
        let near = match &self.network {
            None => from.is_loopback(),
            Some(network) => network.holds(from),
        };
        Ok(near.then_some((stream, from)))
    }
}

/// Whether taking a connection failed because of whoever made it: some systems say
/// so when it was reset before it was taken. Anybody can do that as often as they
/// like, so nobody waits because of it.
pub(crate) fn left(error: &io::Error) -> bool {
    use io::ErrorKind::{
        ConnectionAborted, ConnectionRefused, ConnectionReset, HostUnreachable, Interrupted,
        NetworkUnreachable, NotConnected, TimedOut,
    };
    matches!(
        error.kind(),
        ConnectionAborted
            | ConnectionRefused
            | ConnectionReset
            | HostUnreachable
            | Interrupted
            | NetworkUnreachable
            | NotConnected
            | TimedOut
    )
}

fn listener(address: SocketAddr) -> io::Result<TcpListener> {
    use socket2::{Domain, Protocol, Socket, Type};
    let socket = Socket::new(
        Domain::for_address(address),
        Type::STREAM,
        Some(Protocol::TCP),
    )?;
    // A party opened again finds its port, although old connections linger. On
    // Windows the same option would let another program take it over.
    #[cfg(not(windows))]
    socket.set_reuse_address(true)?;
    socket.set_nonblocking(true)?;
    socket.bind(&address.into())?;
    socket.listen(WAITING)?;
    TcpListener::from_std(socket.into())
}

/// Windows hands an accepted socket on to every process started later. An engine
/// must not hold a guest's connection: it has no business with the network, and
/// the connection would outlive its end here.
#[cfg(windows)]
fn keep_to_ourselves(stream: &TcpStream) -> io::Result<()> {
    socket2::SockRef::from(stream).set_no_inherit(true)
}

/// Everywhere else a child process gets no socket it was not given.
#[cfg(not(windows))]
#[allow(clippy::unnecessary_wraps)] // the same shape as on Windows
fn keep_to_ourselves(_: &TcpStream) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARD: MacAddr = MacAddr([2, 0, 0, 0, 0, 7]);

    fn network(name: &str, address: &str, prefix: u8) -> Network {
        Network::found(name, CARD, address.parse().unwrap(), prefix).unwrap()
    }

    #[test]
    fn only_a_networks_own_computers_get_in() {
        let home = network("eth0", "192.168.0.20", 24);
        // A university's network: public addresses, and still one's own.
        let public = network("eth0", "141.30.7.9", 22);
        for (network, near) in [
            (&home, "192.168.0.99"),
            (&home, "192.168.0.20"),
            (&home, "::ffff:192.168.0.7"),
            (&public, "141.30.4.1"),
        ] {
            assert!(network.holds(near.parse().unwrap()), "{near}");
        }
        for (network, far) in [
            // Private like its own, and still another network.
            (&home, "192.168.1.99"),
            (&home, "10.8.0.6"),
            (&home, "172.16.0.1"),
            (&home, "169.254.3.4"),
            (&home, "127.0.0.1"),
            (&home, "8.8.8.8"),
            (&home, "fe80::1"),
            (&public, "141.30.8.1"),
        ] {
            assert!(!network.holds(far.parse().unwrap()), "{far}");
        }
        // Some homes are this wide. The host has to say so.
        let wide = network("eth0", "10.0.0.1", 8);
        assert!(wide.tunnel && wide.holds("10.200.0.1".parse().unwrap()));
        assert!(!wide.holds("11.0.0.1".parse().unwrap()));
        // Nobody could come over these, so nobody is offered them.
        for (address, prefix) in [
            ("5.6.7.8", 0),
            ("10.0.0.1", 7),
            ("10.9.0.2", 31),
            ("100.101.102.103", 32),
        ] {
            let address = address.parse().unwrap();
            assert_eq!(Network::found("eth0", CARD, address, prefix), None);
        }
    }

    /// By hand, on a system the tests are not run on: `cargo test -p baylee-party
    /// what_this_computer_is_on -- --ignored --nocapture`.
    #[test]
    #[ignore = "says what this computer is on, for somebody who knows"]
    fn what_this_computer_is_on() {
        let networks = networks();
        println!("{networks:#?}");
        assert!(!networks.is_empty());
    }

    #[test]
    fn a_tunnel_is_known_by_its_missing_card_or_its_name() {
        let none = MacAddr::UNSPECIFIED;
        let address: IpAddr = "10.8.0.2".parse().unwrap();
        for (name, card) in [
            ("utun4", none),
            ("Company", none),
            ("wg0", CARD),
            ("OpenVPN TAP-Windows6", CARD),
            ("Tailscale", CARD),
        ] {
            let found = Network::found(name, card, address, 24).unwrap();
            assert!(found.tunnel, "{name}");
        }
        for name in ["eth0", "Wi-Fi", "Ethernet 3", "en0", "wlp3s0"] {
            assert!(!network(name, "10.8.0.2", 24).tunnel, "{name}");
        }
        assert_eq!(Network::found("docker0", CARD, address, 24), None);
        assert_eq!(
            Network::found("eth0", CARD, "fe80::1".parse().unwrap(), 64),
            None
        );
    }

    #[test]
    fn the_likely_network_comes_first_and_a_tunnel_last_even_if_everything_goes_there() {
        let all = [
            network("wg0", "10.8.0.2", 24),
            network("eth1", "169.254.7.7", 16),
            network("wlan0", "192.168.7.3", 24),
            network("eth0", "192.168.0.20", 24),
        ];
        let names = |preferred: &str| {
            let sorted = sorted(all.to_vec(), Some(preferred.parse().unwrap()));
            sorted.into_iter().map(|one| one.name).collect::<Vec<_>>()
        };
        assert_eq!(names("192.168.7.3"), ["wlan0", "eth0", "eth1", "wg0"]);
        assert_eq!(names("10.8.0.2"), ["eth0", "wlan0", "eth1", "wg0"]);
    }

    #[test]
    fn whoever_resets_a_connection_makes_nobody_wait() {
        for theirs in [
            io::ErrorKind::ConnectionAborted,
            io::ErrorKind::ConnectionReset,
        ] {
            assert!(left(&theirs.into()));
        }
        // No more file handles: asking again at once would only spin.
        #[cfg(unix)]
        assert!(!left(&io::Error::from_raw_os_error(24)));
        assert!(!left(&io::ErrorKind::OutOfMemory.into()));
    }

    #[test]
    fn a_party_stays_on_its_network_and_takes_a_tunnel_only_by_hand() {
        let (home, wifi) = (
            network("eth0", "192.168.0.20", 24),
            network("wlan0", "192.168.7.3", 24),
        );
        let tunnel = network("wg0", "10.8.0.2", 24);
        let mut choice = Choice::default();
        assert_eq!(choice.of(std::slice::from_ref(&tunnel)), None);
        let all = [home.clone(), wifi.clone(), tunnel.clone()];
        assert_eq!(choice.of(&all), Some(&home));
        // The cable is out: it waits for it, with another address or not.
        assert_eq!(choice.of(&[wifi.clone(), tunnel.clone()]), None);
        let moved = network("eth0", "192.168.0.77", 24);
        assert_eq!(choice.of(&[wifi.clone(), moved.clone()]), Some(&moved));
        assert!(choice.pick(tunnel.address, &all));
        assert_eq!(choice.of(&all), Some(&tunnel));
        assert!(!choice.pick(Ipv4Addr::new(1, 2, 3, 4), &all));
        assert_eq!(choice.of(&all), Some(&tunnel));
    }
}
