//! Which of the machine's addresses a call is tried from.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, UdpSocket};

use if_addrs::{IfOperStatus, Interface};

/// The most that are worth trying. Every one is tried against every one of
/// the other side.
const MOST: usize = 5;

/// The beginnings of the names of networks that end inside this machine.
const INSIDE: [&str; 10] = [
    "docker",
    "br-",
    "veth",
    "virbr",
    "vboxnet",
    "vmnet",
    "vnic",
    "bridge1",
    "vEthernet",
    "lxc",
];

/// The best first.
pub(crate) fn addresses() -> Vec<IpAddr> {
    let all = if_addrs::get_if_addrs().unwrap_or_default();
    choose(&all, outward(Ipv4Addr::new(192, 0, 2, 1).into()), {
        outward(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1).into())
    })
}

/// The own address that the system would use for the way out. Nothing is
/// sent: a socket only learns where it would leave from. The two addresses
/// asked about belong to nobody.
fn outward(to: IpAddr) -> Option<IpAddr> {
    let any: IpAddr = match to {
        IpAddr::V4(_) => Ipv4Addr::UNSPECIFIED.into(),
        IpAddr::V6(_) => Ipv6Addr::UNSPECIFIED.into(),
    };
    let socket = UdpSocket::bind((any, 0)).ok()?;
    socket.connect((to, 9)).ok()?;
    let own = socket.local_addr().ok()?.ip();
    (!own.is_unspecified() && !own.is_loopback()).then_some(own)
}

fn choose(all: &[Interface], four: Option<IpAddr>, six: Option<IpAddr>) -> Vec<IpAddr> {
    let mut chosen: Vec<IpAddr> = four.into_iter().chain(six).collect();
    for one in all {
        let up = matches!(one.oper_status, IfOperStatus::Up | IfOperStatus::Unknown);
        let inside = INSIDE.iter().any(|name| one.name.starts_with(name));
        // Of the long addresses only the one the system prefers: the others
        // may name this machine for good.
        let ip = one.ip();
        if up
            && !inside
            && !one.is_loopback()
            && !one.is_link_local()
            && ip.is_ipv4()
            && !chosen.contains(&ip)
        {
            chosen.push(ip);
        }
    }
    chosen.truncate(MOST);
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;
    use if_addrs::{IfAddr, Ifv4Addr};

    fn net(name: &str, ip: [u8; 4], up: bool) -> Interface {
        Interface {
            name: name.into(),
            addr: IfAddr::V4(Ifv4Addr {
                ip: ip.into(),
                netmask: [255, 255, 255, 0].into(),
                broadcast: None,
                prefixlen: 24,
            }),
            index: None,
            oper_status: if up {
                IfOperStatus::Up
            } else {
                IfOperStatus::Down
            },
            is_p2p: false,
            #[cfg(windows)]
            adapter_name: String::new(),
        }
    }

    #[test]
    fn the_way_out_comes_first_and_inner_networks_not_at_all() {
        let all = [
            net("lo0", [127, 0, 0, 1], true),
            net("docker0", [172, 17, 0, 1], true),
            net("en5", [169, 254, 3, 4], true),
            net("en1", [192, 168, 0, 9], true),
            net("en0", [192, 168, 0, 7], true),
            net("en7", [10, 0, 0, 3], false),
        ];
        let out: IpAddr = [192, 168, 0, 7].into();
        let chosen = choose(&all, Some(out), None);
        assert_eq!(chosen, [out, IpAddr::from([192, 168, 0, 9])]);
    }

    #[test]
    fn this_machine_can_be_asked() {
        let all = addresses();
        assert!(all.len() <= MOST);
        assert!(
            all.iter()
                .all(|one| !one.is_loopback() && !one.is_unspecified())
        );
    }
}
