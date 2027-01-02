use serde::Serialize;
use windows_sys::Win32::{
    NetworkManagement::IpHelper::{GetTcpStatisticsEx2, MIB_TCPSTATS2},
    Networking::WinSock::{AF_INET, AF_INET6},
};

pub fn read() -> [Option<MIB_TCPSTATS2>; 2] {
    [AF_INET, AF_INET6].map(|family| {
        let mut row = MIB_TCPSTATS2::default();
        // SAFETY: The statistics API writes one fixed-size structure to row.
        (unsafe { GetTcpStatisticsEx2(&mut row, family.into()) } == 0).then_some(row)
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TcpCounters {
    sent_segments: u64,
    retransmitted_segments: u32,
    failed_opens: u32,
    resets: u32,
}

pub fn compare(
    before: [Option<MIB_TCPSTATS2>; 2],
    after: [Option<MIB_TCPSTATS2>; 2],
) -> [Option<TcpCounters>; 2] {
    std::array::from_fn(|i| {
        let before = before[i]?;
        let after = after[i]?;
        Some(TcpCounters {
            sent_segments: after.dw64OutSegs.checked_sub(before.dw64OutSegs)?,
            retransmitted_segments: after.dwRetransSegs.checked_sub(before.dwRetransSegs)?,
            failed_opens: after.dwAttemptFails.checked_sub(before.dwAttemptFails)?,
            resets: after.dwEstabResets.checked_sub(before.dwEstabResets)?,
        })
    })
}
