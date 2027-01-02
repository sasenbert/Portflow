use super::Flow;
use std::{io, net::IpAddr};
use windows_sys::Win32::{
    Foundation::ERROR_INSUFFICIENT_BUFFER,
    NetworkManagement::IpHelper::*,
    Networking::WinSock::{AF_INET, AF_INET6},
};

fn read_table(v6: bool, udp: bool) -> io::Result<Vec<u32>> {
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
            0 => return Ok(buf),
            _ => return Err(io::Error::from_raw_os_error(error as i32)),
        }
    }
}

// OWNER_PID tables contain a DWORD count followed by rows of DWORDs and byte arrays.
macro_rules! table {
    ($buf:ident, $t:ty, $r:ident, $body:expr) => {
        for chunk in $buf[1..]
            .chunks_exact(size_of::<$t>() / 4)
            .take($buf[0] as usize)
        {
            // SAFETY: The chunk covers a full row with no invalid bit patterns.
            let $r = unsafe { chunk.as_ptr().cast::<$t>().read_unaligned() };
            $body;
        }
    };
}

pub(super) fn visit_tcp(mut visit: impl FnMut(u32, u32)) -> io::Result<()> {
    let buf = read_table(false, false)?;
    table!(
        buf,
        MIB_TCPROW_OWNER_PID,
        r,
        visit(r.dwOwningPid, r.dwState)
    );
    let buf = read_table(true, false)?;
    table!(
        buf,
        MIB_TCP6ROW_OWNER_PID,
        r,
        visit(r.dwOwningPid, r.dwState)
    );
    Ok(())
}

pub fn append(rows: &mut Vec<Flow>, v6: bool, udp: bool) -> io::Result<()> {
    let buf = read_table(v6, udp)?;
    let port = |p: u32| u16::from_be(p as u16);
    let ip = |a: u32| IpAddr::from(a.to_ne_bytes());
    match (udp, v6) {
        (true, false) => {
            table!(
                buf,
                MIB_UDPROW_OWNER_PID,
                r,
                rows.push(Flow {
                    pid: r.dwOwningPid,
                    udp,
                    local: ip(r.dwLocalAddr),
                    port: port(r.dwLocalPort),
                    peer: None,
                    remote: 0
                })
            );
        }
        (true, true) => {
            table!(
                buf,
                MIB_UDP6ROW_OWNER_PID,
                r,
                rows.push(Flow {
                    pid: r.dwOwningPid,
                    udp,
                    local: r.ucLocalAddr.into(),
                    port: port(r.dwLocalPort),
                    peer: None,
                    remote: 0
                })
            );
        }
        (false, false) => {
            table!(buf, MIB_TCPROW_OWNER_PID, r, {
                if !matches!(r.dwState, 2 | 5) {
                    continue;
                }
                rows.push(Flow {
                    pid: r.dwOwningPid,
                    udp,
                    local: ip(r.dwLocalAddr),
                    port: port(r.dwLocalPort),
                    peer: (r.dwState == 5).then(|| ip(r.dwRemoteAddr)),
                    remote: port(r.dwRemotePort),
                })
            });
        }
        (false, true) => {
            table!(buf, MIB_TCP6ROW_OWNER_PID, r, {
                if !matches!(r.dwState, 2 | 5) {
                    continue;
                }
                rows.push(Flow {
                    pid: r.dwOwningPid,
                    udp,
                    local: r.ucLocalAddr.into(),
                    port: port(r.dwLocalPort),
                    peer: (r.dwState == 5).then(|| r.ucRemoteAddr.into()),
                    remote: port(r.dwRemotePort),
                })
            });
        }
    }
    Ok(())
}
