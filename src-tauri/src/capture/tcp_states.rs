use serde::Serialize;
use std::{collections::HashMap, io};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    MIB_TCP_STATE_CLOSE_WAIT, MIB_TCP_STATE_ESTAB, MIB_TCP_STATE_SYN_SENT, MIB_TCP_STATE_TIME_WAIT,
};

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct States {
    established: u32,
    syn_sent: u32,
    close_wait: u32,
    time_wait: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Owner {
    pid: u32,
    name: Option<String>,
    syn_sent: u32,
    close_wait: u32,
}

#[derive(Serialize)]
pub struct Overview {
    totals: States,
    owners: Vec<Owner>,
}

pub fn snapshot() -> io::Result<Overview> {
    let mut totals = States::default();
    let mut owning = HashMap::<u32, (u32, u32)>::new();
    super::tables::visit_tcp(|pid, state| match state as i32 {
        MIB_TCP_STATE_ESTAB => totals.established += 1,
        MIB_TCP_STATE_SYN_SENT => {
            totals.syn_sent += 1;
            if pid != 0 {
                owning.entry(pid).or_default().0 += 1;
            }
        }
        MIB_TCP_STATE_CLOSE_WAIT => {
            totals.close_wait += 1;
            if pid != 0 {
                owning.entry(pid).or_default().1 += 1;
            }
        }
        MIB_TCP_STATE_TIME_WAIT => totals.time_wait += 1,
        _ => {}
    })?;
    let mut ranked: Vec<_> = owning.into_iter().collect();
    ranked.sort_unstable_by_key(|&(pid, (syn, close))| (std::cmp::Reverse(syn + close), pid));
    let mut names = super::names();
    let owners = ranked
        .into_iter()
        .take(10)
        .map(|(pid, (syn_sent, close_wait))| Owner {
            pid,
            name: names.remove(&pid),
            syn_sent,
            close_wait,
        })
        .collect();
    Ok(Overview { totals, owners })
}
