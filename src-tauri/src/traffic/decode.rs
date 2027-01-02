use crate::capture::Flow;
use ferrisetw::{EventRecord, parser::Parser, schema_locator::SchemaLocator};

pub fn event(
    record: &EventRecord,
    locator: &SchemaLocator,
    udp: bool,
) -> Option<(Flow, usize, u32)> {
    let send = match record.opcode() {
        10 | 26 => true,
        11 | 27 => false,
        _ => return None,
    };
    let schema = locator.event_schema(record).ok()?;
    let parser = Parser::create(record, &schema);
    // Classic TCP events report the local endpoint first, even on receives.
    // UDP events report the packet's source and destination instead.
    let (local, port, peer, remote) = if send || !udp {
        ("saddr", "sport", "daddr", "dport")
    } else {
        ("daddr", "dport", "saddr", "sport")
    };
    let flow = Flow {
        pid: parser.try_parse("PID").ok()?,
        udp,
        local: parser.try_parse(local).ok()?,
        port: u16::from_be(parser.try_parse(port).ok()?),
        peer: Some(parser.try_parse(peer).ok()?),
        remote: u16::from_be(parser.try_parse(remote).ok()?),
    };
    Some((flow, usize::from(send), parser.try_parse("size").ok()?))
}
