use anyhow::Result;
use netstat::{AddressFamilyFlags, ProtocolFlags, get_sockets_info};
#[derive(Clone, Debug)]
pub struct ConnectRow {
    pub proto: String,
    pub local: String,
    pub remote: String,
    pub state: String,
}

pub fn get_connections_for_pid(pid: u32) -> Result<Vec<ConnectRow>> {
    let af_flags = AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6;
    let proto_flags = ProtocolFlags::TCP | ProtocolFlags::UDP;

    let sockes_info = get_sockets_info(af_flags, proto_flags)?;

    let mut rows = vec![];
    for socket in sockes_info {
        if !socket.associated_pids.contains(&pid) {
            continue;
        }
        match socket.protocol_socket_info {
            netstat::ProtocolSocketInfo::Tcp(tcp) => {
                rows.push(ConnectRow {
                    proto: "TCP".to_string(),
                    local: format!("{}:{}", tcp.local_addr, tcp.local_port),
                    remote: format!("{}:{}", tcp.remote_addr, tcp.remote_port),
                    state: format!("{:?}", tcp.state),
                });
            }
            netstat::ProtocolSocketInfo::Udp(udp) => {
                rows.push(ConnectRow {
                    proto: "UDP".to_string(),
                    local: format!("{}:{}", udp.local_addr, udp.local_port),
                    remote: "*:*".to_string(),
                    state: "-".to_string(),
                });
            }
        }
    }

    rows.sort_by(|a, b| {
        a.proto
            .cmp(&b.proto)
            .then(a.remote.cmp(&b.remote))
            .then(a.local.cmp(&b.local))
    });
    Ok(rows)
}
