use crate::capture::Flow;
use ferrisetw::{EventRecord, parser::Parser, schema_locator::SchemaLocator};

pub fn event(record: &EventRecord, locator: &SchemaLocator) -> Option<(Flow, usize, u32)> {
    let id = record.event_id();
    let send = match id {
        10 | 26 | 42 | 58 => true,
        11 | 27 | 43 | 59 => false,
        _ => return None,
    };
    let schema = locator.event_schema(record).ok()?;
    let parser = Parser::create(record, &schema);
    let (local, port, peer, remote) = if send {
        ("saddr", "sport", "daddr", "dport")
    } else {
        ("daddr", "dport", "saddr", "sport")
    };
    let flow = Flow {
        pid: parser.try_parse("PID").ok()?,
        udp: id >= 42,
        local: parser.try_parse(local).ok()?,
        port: u16::from_be(parser.try_parse(port).ok()?),
        peer: Some(parser.try_parse(peer).ok()?),
        remote: u16::from_be(parser.try_parse(remote).ok()?),
    };
    Some((flow, usize::from(send), parser.try_parse("size").ok()?))
}
