use super::Flow;
use std::{io, net::IpAddr};
use windows_sys::Win32::{
    Foundation::ERROR_INSUFFICIENT_BUFFER,
    NetworkManagement::IpHelper::*,
    Networking::WinSock::{AF_INET, AF_INET6},
};

pub fn append(rows: &mut Vec<Flow>, v6: bool, udp: bool) -> io::Result<()> {
    let family = if v6 { AF_INET6 } else { AF_INET } as u32;
    let mut buf = vec![0u32; 1024];
    loop {
        let mut len = (buf.len() * 4) as u32;
        let ptr = buf.as_mut_ptr().cast();
        // SAFETY: Both APIs accept a DWORD-aligned writable buffer with byte size in len.
        let error = unsafe {
            if udp {
                GetExtendedUdpTable(ptr, &mut len, 0, family, UDP_TABLE_OWNER_PID, 0)
            } else {
                GetExtendedTcpTable(ptr, &mut len, 0, family, TCP_TABLE_OWNER_PID_ALL, 0)
            }
        };
        match error {
            ERROR_INSUFFICIENT_BUFFER => buf.resize(len as usize / 4 + 256, 0),
            0 => break,
            _ => return Err(io::Error::from_raw_os_error(error as i32)),
        }
    }
    let port = |p: u32| u16::from_be(p as u16);
    let ip = |a: u32| IpAddr::from(a.to_ne_bytes());
    // All four OWNER_PID row types contain only DWORDs and byte arrays.
    // The first DWORD is the count, followed by contiguous rows aligned to 4.
    macro_rules! table {
        ($t:ty, $r:ident, $flow:expr) => {
            for chunk in buf[1..]
                .chunks_exact(size_of::<$t>() / 4)
                .take(buf[0] as usize)
            {
                // SAFETY: Each initialized row covers a full struct with no invalid bit patterns.
                let $r = unsafe { chunk.as_ptr().cast::<$t>().read_unaligned() };
                rows.push($flow);
            }
        };
    }
    match (udp, v6) {
        (true, false) => {
            table!(
                MIB_UDPROW_OWNER_PID,
                r,
                Flow {
                    pid: r.dwOwningPid,
                    udp,
                    local: ip(r.dwLocalAddr),
                    port: port(r.dwLocalPort),
                    peer: None,
                    remote: 0
                }
            );
        }
        (true, true) => {
            table!(
                MIB_UDP6ROW_OWNER_PID,
                r,
                Flow {
                    pid: r.dwOwningPid,
                    udp,
                    local: r.ucLocalAddr.into(),
                    port: port(r.dwLocalPort),
                    peer: None,
                    remote: 0
                }
            );
        }
        (false, false) => {
            table!(MIB_TCPROW_OWNER_PID, r, {
                if !matches!(r.dwState, 2 | 5) {
                    continue;
                }
                Flow {
                    pid: r.dwOwningPid,
                    udp,
                    local: ip(r.dwLocalAddr),
                    port: port(r.dwLocalPort),
                    peer: (r.dwState == 5).then(|| ip(r.dwRemoteAddr)),
                    remote: port(r.dwRemotePort),
                }
            });
        }
        (false, true) => {
            table!(MIB_TCP6ROW_OWNER_PID, r, {
                if !matches!(r.dwState, 2 | 5) {
                    continue;
                }
                Flow {
                    pid: r.dwOwningPid,
                    udp,
                    local: r.ucLocalAddr.into(),
                    port: port(r.dwLocalPort),
                    peer: (r.dwState == 5).then(|| r.ucRemoteAddr.into()),
                    remote: port(r.dwRemotePort),
                }
            });
        }
    }
    Ok(())
}
