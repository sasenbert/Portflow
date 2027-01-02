use serde::Serialize;
use std::{
    io,
    net::{IpAddr, SocketAddr, SocketAddrV6, TcpStream, ToSocketAddrs},
    time::{Duration, Instant},
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Probe {
    host: String,
    port: u16,
    resolve_ms: Option<u64>,
    addresses: Vec<String>,
    resolve_error: Option<i32>,
    connected: Option<SocketAddr>,
    connect_ms: Option<u64>,
    attempts: Vec<Attempt>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Attempt {
    address: SocketAddr,
    error: &'static str,
}

pub fn target(host: String, port: u16) -> Result<(String, u16), &'static str> {
    let host = host.trim();
    let host = host
        .strip_prefix('[')
        .and_then(|host| host.strip_suffix(']'))
        .unwrap_or(host);
    let valid_name = !host.is_empty()
        && host.len() <= 253
        && host.trim_end_matches('.').split('.').all(|label| {
            (1..=63).contains(&label.len())
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == b'-')
        });
    if port == 0 || !(valid_name || literal(host, port).is_some()) {
        return Err("target");
    }
    Ok((host.to_owned(), port))
}

fn literal(host: &str, port: u16) -> Option<SocketAddr> {
    if let Some((ip, zone)) = host.split_once('%') {
        return Some(SocketAddrV6::new(ip.parse().ok()?, port, 0, zone.parse().ok()?).into());
    }
    Some(SocketAddr::new(host.parse::<IpAddr>().ok()?, port))
}

pub fn run(host: String, port: u16) -> Probe {
    let mut probe = Probe {
        host,
        port,
        resolve_ms: None,
        addresses: vec![],
        resolve_error: None,
        connected: None,
        connect_ms: None,
        attempts: vec![],
    };
    let start = Instant::now();
    let mut resolved = Vec::new();
    if let Some(address) = literal(&probe.host, port) {
        resolved.push(address);
    } else {
        match (probe.host.as_str(), port).to_socket_addrs() {
            Ok(addresses) => {
                for address in addresses.take(32) {
                    if !resolved.contains(&address) {
                        resolved.push(address);
                    }
                }
            }
            Err(error) => probe.resolve_error = error.raw_os_error(),
        }
        probe.resolve_ms = Some(start.elapsed().as_millis() as u64);
    }
    probe.addresses = resolved
        .iter()
        .map(|address| match address {
            SocketAddr::V6(v6) if v6.scope_id() != 0 => format!("{}%{}", v6.ip(), v6.scope_id()),
            _ => address.ip().to_string(),
        })
        .collect();

    // Try the preferred address first, then the first address of the other family.
    let first = resolved.first();
    let other = first.and_then(|first| resolved.iter().find(|ip| ip.is_ipv4() != first.is_ipv4()));
    let candidates = first.into_iter().chain(other).chain(
        resolved
            .iter()
            .filter(|ip| Some(*ip) != first && Some(*ip) != other),
    );
    let budget = Instant::now() + Duration::from_secs(5);
    for &address in candidates.take(4) {
        let remaining = budget.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        let start = Instant::now();
        match TcpStream::connect_timeout(&address, remaining.min(Duration::from_millis(1500))) {
            Ok(_) => {
                probe.connected = Some(address);
                probe.connect_ms = Some(start.elapsed().as_millis() as u64);
                break;
            }
            Err(error) => {
                let error = match error.kind() {
                    io::ErrorKind::ConnectionRefused => "refused",
                    io::ErrorKind::NetworkUnreachable | io::ErrorKind::HostUnreachable => {
                        "unreachable"
                    }
                    io::ErrorKind::TimedOut => "timeout",
                    _ => "other",
                };
                probe.attempts.push(Attempt { address, error });
            }
        }
    }
    probe
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn connects_to_one_local_endpoint_without_sending_data() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let result = run("127.0.0.1".into(), address.port());
        assert_eq!(result.connected, Some(address));
        assert!(result.resolve_ms.is_none());
        assert!(target("https://example.com/".into(), 443).is_err());
        assert_eq!(
            literal("fe80::1%12", 443).unwrap().to_string(),
            "[fe80::1%12]:443"
        );
    }
}
