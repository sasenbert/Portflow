mod processes;
mod tables;
pub(crate) mod tcp_states;
pub use processes::names;
use serde::Serialize;
use std::net::IpAddr;

#[derive(Clone, Copy, Hash, Eq, PartialEq, Serialize, Debug)]
pub struct Flow {
    pub pid: u32,
    pub udp: bool,
    pub local: IpAddr,
    pub port: u16,
    pub peer: Option<IpAddr>,
    pub remote: u16,
}
pub fn snapshot() -> std::io::Result<Vec<Flow>> {
    let mut flows = Vec::new();
    for ipv6 in [false, true] {
        for udp in [false, true] {
            tables::append(&mut flows, ipv6, udp)?;
        }
    }
    Ok(flows)
}
#[cfg(test)]
mod tests {
    #[test]
    fn finds_local_sockets() {
        let tcp = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let udp = std::net::UdpSocket::bind("[::1]:0").unwrap();
        let client = std::net::TcpStream::connect(tcp.local_addr().unwrap()).unwrap();
        let (_server, _) = tcp.accept().unwrap();
        let rows = super::snapshot().unwrap();
        assert!(rows.iter().any(|r| r.pid == std::process::id()
            && r.peer == Some(client.local_addr().unwrap().ip())
            && r.port == tcp.local_addr().unwrap().port()
            && r.remote == client.local_addr().unwrap().port()));
        assert!(super::names().contains_key(&std::process::id()));
        for (protocol, socket) in [
            (false, tcp.local_addr().unwrap()),
            (true, udp.local_addr().unwrap()),
        ] {
            assert!(rows.iter().any(|r| r.pid == std::process::id()
                && r.port == socket.port()
                && r.local == socket.ip()
                && r.udp == protocol
                && r.peer.is_none()));
        }
    }
}
