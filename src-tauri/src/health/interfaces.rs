use serde::Serialize;
use std::{net::Ipv6Addr, ptr, slice};
use windows_sys::Win32::{
    NetworkManagement::{
        IpHelper::{
            FreeMibTable, GetIfTable2, GetIpForwardTable2, GetUnicastIpAddressTable,
            IF_TYPE_SOFTWARE_LOOPBACK, MIB_IF_ROW2, MIB_IF_TABLE2, MIB_IPFORWARD_ROW2,
            MIB_IPFORWARD_TABLE2, MIB_UNICASTIPADDRESS_ROW, MIB_UNICASTIPADDRESS_TABLE,
        },
        Ndis::IfOperStatusUp,
    },
    Networking::WinSock::{AF_INET, AF_INET6, AF_UNSPEC, SOCKADDR_INET},
};

struct MibTable<T>(*mut T);

impl<T> Drop for MibTable<T> {
    fn drop(&mut self) {
        // SAFETY: These pointers are returned by IP Helper and have not yet been freed.
        unsafe { FreeMibTable(self.0.cast()) };
    }
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Counters {
    received: u64,
    sent: u64,
    receive_errors: u64,
    send_errors: u64,
    receive_discards: u64,
    send_discards: u64,
}

impl Counters {
    fn since(self, before: Self) -> Option<Self> {
        Some(Self {
            received: self.received.checked_sub(before.received)?,
            sent: self.sent.checked_sub(before.sent)?,
            receive_errors: self.receive_errors.checked_sub(before.receive_errors)?,
            send_errors: self.send_errors.checked_sub(before.send_errors)?,
            receive_discards: self.receive_discards.checked_sub(before.receive_discards)?,
            send_discards: self.send_discards.checked_sub(before.send_discards)?,
        })
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Adapter {
    index: u32,
    #[serde(skip)]
    luid: u64,
    name: String,
    description: String,
    up: bool,
    mtu: u32,
    receive_link_bps: Option<u64>,
    send_link_bps: Option<u64>,
    addresses: Option<Vec<String>>,
    #[serde(skip)]
    counters: Counters,
    delta: Option<Counters>,
}

fn wide_string(units: &[u16]) -> String {
    String::from_utf16_lossy(units.split(|&ch| ch == 0).next().unwrap_or_default())
}

pub fn adapters() -> Result<Vec<Adapter>, u32> {
    let mut raw = ptr::null_mut::<MIB_IF_TABLE2>();
    // SAFETY: Windows initializes raw on success. Table is a flexible array after the header.
    let result = unsafe { GetIfTable2(&mut raw) };
    if result != 0 || raw.is_null() {
        return Err(result);
    }
    let table = MibTable(raw);
    let mut rows: Vec<_> = unsafe {
        slice::from_raw_parts::<MIB_IF_ROW2>(
            ptr::addr_of!((*table.0).Table).cast(),
            (*table.0).NumEntries as usize,
        )
    }
    .iter()
    .filter(|row| row.Type != IF_TYPE_SOFTWARE_LOOPBACK)
    .map(|row| Adapter {
        index: row.InterfaceIndex,
        luid: unsafe { row.InterfaceLuid.Value },
        name: wide_string(&row.Alias),
        description: wide_string(&row.Description),
        up: row.OperStatus == IfOperStatusUp,
        mtu: row.Mtu,
        receive_link_bps: link_speed(row.ReceiveLinkSpeed),
        send_link_bps: link_speed(row.TransmitLinkSpeed),
        addresses: None,
        counters: Counters {
            received: row.InOctets,
            sent: row.OutOctets,
            receive_errors: row.InErrors,
            send_errors: row.OutErrors,
            receive_discards: row.InDiscards,
            send_discards: row.OutDiscards,
        },
        delta: None,
    })
    .collect();
    rows.sort_unstable_by_key(|row| (!row.up, row.name.to_lowercase(), row.index));
    Ok(rows)
}

pub fn add_addresses(adapters: &mut [Adapter]) {
    let mut raw = ptr::null_mut::<MIB_UNICASTIPADDRESS_TABLE>();
    // SAFETY: IP Helper returns a table of NumEntries flexible-array rows.
    if unsafe { GetUnicastIpAddressTable(AF_UNSPEC, &mut raw) } != 0 || raw.is_null() {
        return;
    }
    let table = MibTable(raw);
    let rows = unsafe {
        slice::from_raw_parts::<MIB_UNICASTIPADDRESS_ROW>(
            ptr::addr_of!((*table.0).Table).cast(),
            (*table.0).NumEntries as usize,
        )
    };
    for adapter in adapters {
        let mut addresses: Vec<_> = rows
            .iter()
            .filter(|row| row.InterfaceIndex == adapter.index)
            .filter_map(|row| {
                address(&row.Address).map(|ip| format!("{ip}/{}", row.OnLinkPrefixLength))
            })
            .collect();
        addresses.sort_unstable();
        adapter.addresses = Some(addresses);
    }
}

fn link_speed(speed: u64) -> Option<u64> {
    (speed != 0 && speed != u64::MAX).then_some(speed)
}

pub fn compare(before: &[Adapter], after: &mut [Adapter]) {
    for row in after.iter_mut().filter(|row| row.up) {
        if let Some(old) = before.iter().find(|old| old.luid == row.luid && old.up) {
            row.delta = row.counters.since(old.counters);
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Route {
    family: u8,
    interface_index: u32,
    gateway: Option<String>,
    route_metric: u32,
}

fn address(raw: &SOCKADDR_INET) -> Option<String> {
    // SAFETY: The address family identifies the initialized member of the union.
    unsafe {
        match raw.si_family {
            AF_INET => {
                let ip = std::net::Ipv4Addr::from(raw.Ipv4.sin_addr.S_un.S_addr.to_ne_bytes());
                (!ip.is_unspecified()).then(|| ip.to_string())
            }
            AF_INET6 => {
                let addr = raw.Ipv6;
                let ip = Ipv6Addr::from(addr.sin6_addr.u.Byte);
                let scope = addr.Anonymous.sin6_scope_id;
                if ip.is_unspecified() {
                    None
                } else if scope == 0 {
                    Some(ip.to_string())
                } else {
                    Some(format!("{ip}%{scope}"))
                }
            }
            _ => None,
        }
    }
}

pub fn default_routes() -> Result<Vec<Route>, u32> {
    let mut raw = ptr::null_mut::<MIB_IPFORWARD_TABLE2>();
    // SAFETY: The successful API result owns a table of NumEntries flexible-array rows.
    let result = unsafe { GetIpForwardTable2(AF_UNSPEC, &mut raw) };
    if result != 0 || raw.is_null() {
        return Err(result);
    }
    let table = MibTable(raw);
    let rows = unsafe {
        slice::from_raw_parts::<MIB_IPFORWARD_ROW2>(
            ptr::addr_of!((*table.0).Table).cast(),
            (*table.0).NumEntries as usize,
        )
    };
    let mut routes: Vec<_> = rows
        .iter()
        .filter(|row| row.DestinationPrefix.PrefixLength == 0)
        .filter_map(|row| {
            let family = match unsafe { row.DestinationPrefix.Prefix.si_family } {
                AF_INET => 4,
                AF_INET6 => 6,
                _ => return None,
            };
            Some(Route {
                family,
                interface_index: row.InterfaceIndex,
                gateway: address(&row.NextHop),
                route_metric: row.Metric,
            })
        })
        .collect();
    routes.sort_unstable_by_key(|route| (route.family, route.route_metric, route.interface_index));
    Ok(routes)
}
