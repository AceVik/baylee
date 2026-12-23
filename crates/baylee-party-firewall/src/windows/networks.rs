//! Which of this computer's networks Windows counts as private.

use std::net::Ipv4Addr;
use windows::Win32::NetworkManagement::IpHelper::{
    ConvertInterfaceGuidToLuid, FreeMibTable, GetUnicastIpAddressTable, MIB_UNICASTIPADDRESS_ROW,
    MIB_UNICASTIPADDRESS_TABLE,
};
use windows::Win32::NetworkManagement::Ndis::NET_LUID_LH;
use windows::Win32::Networking::NetworkListManager::{
    INetworkListManager, NLM_NETWORK_CATEGORY_PRIVATE, NetworkListManager,
};
use windows::Win32::Networking::WinSock::AF_INET;
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::core::Result;

/// The adapter an address or a network belongs to, as Windows numbers it.
type Adapter = u64;

/// This computer's address on each network, and whether that network is private.
/// `None`: Windows does not say.
pub(super) fn all() -> Option<Vec<(Ipv4Addr, bool)>> {
    // On a thread of its own: how the caller's uses COM is the caller's business.
    let asked = std::thread::spawn(|| {
        // SAFETY: a new thread that has not used COM. A success is paired with
        // `CoUninitialize` below, on this same thread.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok()?;
        let found = found();
        // SAFETY: pairs the initialisation above. What `found` took from COM it has
        // given back.
        unsafe { CoUninitialize() };
        found
    });
    asked.join().ok()?.ok()
}

fn found() -> Result<Vec<(Ipv4Addr, bool)>> {
    let networks = networks()?;
    let private = |adapter| {
        let mut on = networks.iter().filter(|(one, _)| *one == adapter);
        let first = on.next()?.1;
        Some(first && on.all(|(_, private)| *private))
    };
    let addresses = addresses()?.into_iter();
    Ok(addresses
        .filter_map(|(adapter, address)| Some((address, private(adapter)?)))
        .collect())
}

/// Every network this computer is on now.
fn networks() -> Result<Vec<(Adapter, bool)>> {
    let mut all = Vec::new();
    // SAFETY: COM is initialised on this thread for as long as this function runs. Every
    // pointer is to a local that outlives its call, and what COM hands out is counted
    // and given back by its wrapper.
    unsafe {
        let manager: INetworkListManager = CoCreateInstance(&NetworkListManager, None, CLSCTX_ALL)?;
        let connections = manager.GetNetworkConnections()?;
        loop {
            let mut one = [None];
            connections.Next(&mut one, None)?;
            let [Some(connection)] = one else {
                return Ok(all);
            };
            let mut adapter = NET_LUID_LH::default();
            ConvertInterfaceGuidToLuid(&connection.GetAdapterId()?, &raw mut adapter).ok()?;
            let category = connection.GetNetwork()?.GetCategory()?;
            all.push((adapter.Value, category == NLM_NETWORK_CATEGORY_PRIVATE));
        }
    }
}

/// Every IPv4 address this computer has.
fn addresses() -> Result<Vec<(Adapter, Ipv4Addr)>> {
    let mut table: *mut MIB_UNICASTIPADDRESS_TABLE = std::ptr::null_mut();
    // SAFETY: `table` is where the system puts its own allocation. On success that holds
    // `NumEntries` rows one behind the other from `Table` on, each of them an IPv4 one,
    // as asked. It is read before it is given back, exactly once.
    unsafe {
        GetUnicastIpAddressTable(AF_INET, &raw mut table).ok()?;
        let first = (&raw const (*table).Table).cast::<MIB_UNICASTIPADDRESS_ROW>();
        let rows = std::slice::from_raw_parts(first, (*table).NumEntries as usize);
        let all = rows.iter().map(|row| {
            // The four bytes stand in the order in which they are written.
            let address = row.Address.Ipv4.sin_addr.S_un.S_addr.to_ne_bytes();
            (row.InterfaceLuid.Value, Ipv4Addr::from(address))
        });
        let all = all.collect();
        FreeMibTable(table.cast());
        Ok(all)
    }
}
