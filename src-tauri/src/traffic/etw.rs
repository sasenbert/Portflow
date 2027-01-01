use super::{Counters, decode};
use ferrisetw::{provider::Provider, trace::*};

pub fn start(counts: Counters) -> Option<UserTrace> {
    // SAFETY: IsUserAnAdmin takes no pointers and queries only the current token.
    if unsafe { windows_sys::Win32::UI::Shell::IsUserAnAdmin() } == 0 {
        return None;
    }
    let network = Provider::by_guid(0x7dd42a49_5329_4832_8dfd_43d979153a88)
        .add_callback(move |record, locator| {
            if let Some((flow, index, bytes)) = decode::event(record, locator) {
                let mut map = counts.lock().unwrap();
                if map.len() < 65536 || map.contains_key(&flow) {
                    map.entry(flow).or_default()[index] += u64::from(bytes);
                }
            }
        })
        .build();
    UserTrace::new()
        .named(format!("{}-Network", crate::project::PRODUCT))
        .enable(network)
        .start_and_process()
        .ok()
}
