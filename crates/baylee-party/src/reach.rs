//! Which networks a party is on, who may connect, and what its host reads out.

use baylee_party_wire::host::{Failure, Reach};
use baylee_party_wire::limits::PEOPLE;
use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use tokio::net::{TcpListener, TcpStream};

/// Whether a party may listen beyond its own computer. It may not before the
/// security review of this program (decided on 23.12.2026): whoever does the
/// review turns this, and the test that holds it, in the same change.
const REVIEWED: bool = false;

/// How many connections may wait to be accepted. More are the network's flood.
const WAITING: i32 = PEOPLE as i32 * 2;

/// Interfaces between a computer and its own virtual machines and containers.
/// Nobody else is there, so their addresses would only confuse.
const INSIDE: [&str; 5] = ["docker", "br-", "veth", "virbr", "vEthernet"];

/// One network this computer is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Network {
    pub address: IpAddr,
    pub prefix: u8,
    /// Only this computer and what runs in it.
    pub inside: bool,
}

/// The networks this computer is on now. Asks the system: not on a thread that
/// serves anybody.
pub(crate) fn networks() -> Vec<Network> {
    let Ok(networks) = sysinfo::Networks::new_with_refreshed_list() else {
        return Vec::new();
    };
    let mut all: Vec<Network> = networks
        .iter()
        .flat_map(|(name, network)| {
            let name = name.to_string_lossy();
            let inside = INSIDE.iter().any(|start| name.starts_with(start));
            network.ip_networks().iter().map(move |one| Network {
                address: one.addr,
                prefix: one.prefix,
                inside,
            })
        })
        .filter(|one| !one.address.is_loopback() && !one.address.is_unspecified())
        .collect();
    // The system lists them in no order; a list on a screen has one.
    all.sort_by_key(|one| one.address);
    all
}

/// The address this computer would speak from to the rest of the world: the
/// network people mean. Nothing is sent for this.
pub(crate) fn preferred() -> Option<IpAddr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    // An address for examples (RFC 5737). Connecting only picks a route.
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    Some(socket.local_addr().ok()?.ip())
}

/// Whether `peer` may connect at all: this computer, a private range, or one of
/// its own networks. So a computer with a public address does not have its
/// party on the internet, whatever stands between them or does not.
pub(crate) fn admits(peer: IpAddr, own: &[Network]) -> bool {
    let peer = peer.to_canonical();
    let near = match peer {
        IpAddr::V4(peer) => peer.is_loopback() || peer.is_private() || peer.is_link_local(),
        IpAddr::V6(peer) => {
            peer.is_loopback() || peer.is_unicast_link_local() || peer.is_unique_local()
        }
    };
    near || own.iter().any(|network| network.holds(peer))
}

impl Network {
    fn holds(&self, peer: IpAddr) -> bool {
        let prefix = u32::from(self.prefix);
        match (self.address, peer) {
            // A mask wider than any network of one's own is a mistake or a
            // tunnel to everywhere.
            (IpAddr::V4(own), IpAddr::V4(peer)) if (16..=32).contains(&prefix) => {
                (own.to_bits() ^ peer.to_bits()) & (u32::MAX << (32 - prefix)) == 0
            }
            (IpAddr::V6(own), IpAddr::V6(peer)) if (48..=128).contains(&prefix) => {
                (own.to_bits() ^ peer.to_bits()) & (u128::MAX << (128 - prefix)) == 0
            }
            _ => false,
        }
    }
}

/// What the host reads out: one IPv4 address a network, the likely one first
/// and those of a bare cable between two computers last.
pub(crate) fn shown(own: &[Network], preferred: Option<IpAddr>, port: u16) -> Vec<SocketAddr> {
    let mut all: Vec<Ipv4Addr> = own
        .iter()
        .filter(|network| !network.inside)
        .filter_map(|network| match network.address {
            IpAddr::V4(address) => Some(address),
            IpAddr::V6(_) => None,
        })
        .collect();
    all.sort_by_key(|address| {
        (
            address.is_link_local(),
            Some(IpAddr::V4(*address)) != preferred,
        )
    });
    all.dedup();
    all.into_iter()
        .map(|address| SocketAddr::from((address, port)))
        .collect()
}

/// The sockets of one party.
pub(crate) struct Listeners {
    first: TcpListener,
    second: Option<TcpListener>,
}

impl Listeners {
    pub fn open(reach: Reach, port: u16) -> Result<Self, Failure> {
        match reach {
            Reach::Computer => Ok(Self {
                first: listener((Ipv4Addr::LOCALHOST, port).into()).map_err(|_| Failure::Port)?,
                second: None,
            }),
            Reach::Network if !REVIEWED => Err(Failure::NoNetwork),
            Reach::Network => {
                let first =
                    listener((Ipv4Addr::UNSPECIFIED, port).into()).map_err(|_| Failure::Port)?;
                let port = first.local_addr().map_err(|_| Failure::Internal)?.port();
                Ok(Self {
                    first,
                    // Many systems have IPv6 turned off, and need none.
                    second: listener((Ipv6Addr::UNSPECIFIED, port).into()).ok(),
                })
            }
        }
    }

    pub fn port(&self) -> io::Result<u16> {
        Ok(self.first.local_addr()?.port())
    }

    pub async fn accept(&self) -> io::Result<(TcpStream, SocketAddr)> {
        match &self.second {
            None => self.first.accept().await,
            Some(second) => tokio::select! {
                accepted = self.first.accept() => accepted,
                accepted = second.accept() => accepted,
            },
        }
    }
}

fn listener(address: SocketAddr) -> io::Result<TcpListener> {
    use socket2::{Domain, Protocol, Socket, Type};
    let socket = Socket::new(
        Domain::for_address(address),
        Type::STREAM,
        Some(Protocol::TCP),
    )?;
    if address.is_ipv6() {
        // One family a socket: what is mapped or not differs by system.
        socket.set_only_v6(true)?;
    }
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
pub(crate) fn keep_to_ourselves(stream: &TcpStream) -> bool {
    socket2::SockRef::from(stream).set_no_inherit(true).is_ok()
}

/// Everywhere else a child process gets no socket it was not given.
#[cfg(not(windows))]
pub(crate) const fn keep_to_ourselves(_: &TcpStream) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn network(address: &str, prefix: u8) -> Network {
        Network {
            address: address.parse().unwrap(),
            prefix,
            inside: false,
        }
    }

    #[test]
    fn the_internet_does_not_get_in_and_the_neighbours_do() {
        let own = [
            network("192.168.0.20", 24),
            // A university's network: public addresses, and still one's own.
            network("141.30.7.9", 22),
            network("2003:e7:1234:5600::17", 64),
            // Tunnels: one address, or the whole world.
            network("100.101.102.103", 32),
            network("5.6.7.8", 0),
        ];
        for near in [
            "127.0.0.1",
            "::1",
            "192.168.0.99",
            "10.1.2.3",
            "172.31.0.1",
            "169.254.3.4",
            "141.30.4.1",
            "::ffff:192.168.7.7",
            "fe80::1",
            "fd00::5",
            "2003:e7:1234:5600:aaaa::1",
        ] {
            assert!(admits(near.parse().unwrap(), &own), "{near}");
        }
        for far in [
            "8.8.8.8",
            "141.30.8.1",
            "172.32.0.1",
            "100.101.102.104",
            "::ffff:8.8.8.8",
            "2003:e7:1234:5601::1",
            "2606:4700::1111",
        ] {
            assert!(!admits(far.parse().unwrap(), &own), "{far}");
        }
    }

    #[test]
    fn the_host_reads_out_one_address_a_network_and_the_likely_one_first() {
        let mut docker = network("172.17.0.1", 16);
        docker.inside = true;
        let own = [
            network("10.8.0.2", 24),
            docker,
            network("169.254.7.7", 16),
            network("192.168.0.20", 24),
            network("fe80::1", 64),
        ];
        let shown = |preferred: Option<&str>| {
            shown(&own, preferred.map(|one| one.parse().unwrap()), 28799)
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            shown(Some("192.168.0.20")),
            ["192.168.0.20:28799", "10.8.0.2:28799", "169.254.7.7:28799"]
        );
        assert_eq!(shown(None).len(), 3);
    }

    #[test]
    fn nothing_listens_beyond_this_computer_before_the_review() {
        assert_eq!(
            Listeners::open(Reach::Network, 0).map(drop).unwrap_err(),
            Failure::NoNetwork
        );
    }

    #[test]
    fn this_computer_s_own_networks_are_found() {
        // Whatever machine this is, it says nothing about itself as a peer.
        for network in networks() {
            assert!(!network.address.is_loopback());
            assert!(admits(network.address, &[]) || admits(network.address, &[network]));
        }
        let _ = preferred();
    }
}
