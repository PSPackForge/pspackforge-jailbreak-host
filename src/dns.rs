// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.

use std::net::{IpAddr, Ipv4Addr, UdpSocket as StdUdpSocket};
use std::time::Duration;
use tokio::net::UdpSocket;

pub fn is_lan_peer(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_private() || v4.is_loopback() || v4.is_link_local(),
        IpAddr::V6(v6) => {
            v6.is_loopback() || v6.is_unique_local() || v6.is_unicast_link_local()
        }
    }
}

/// Forwards a non-Sony DNS query to public resolvers (`1.1.1.1`, fallback `8.8.8.8`),
/// verifying the 2-byte Transaction ID before returning the reply.
pub async fn forward_dns_query(query: &[u8]) -> Option<Vec<u8>> {
    if query.len() < 12 {
        return None;
    }
    for upstream in ["1.1.1.1:53", "8.8.8.8:53"] {
        let Ok(sock) = UdpSocket::bind("0.0.0.0:0").await else {
            continue;
        };
        if sock.send_to(query, upstream).await.is_err() {
            continue;
        }
        let mut resp = [0u8; 1500];
        if let Ok(Ok((n, _))) =
            tokio::time::timeout(Duration::from_secs(2), sock.recv_from(&mut resp)).await
        {
            if n >= 12 && resp[0..2] == query[0..2] {
                return Some(resp[..n].to_vec());
            }
        }
    }
    None
}

pub fn detect_lan_ipv4() -> Ipv4Addr {
    if let Ok(sock) = StdUdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                if let std::net::IpAddr::V4(v4) = addr.ip() {
                    if !v4.is_loopback() {
                        return v4;
                    }
                }
            }
        }
    }
    Ipv4Addr::new(127, 0, 0, 1)
}

pub fn is_allowed_guide_domain(domain: &str) -> bool {
    let lower = domain.trim_end_matches('.').to_ascii_lowercase();
    lower == "manuals.playstation.net"
        || lower.ends_with(".manuals.playstation.net")
        || lower == "webkitty.arabpixel.net"
        || lower == "breadjs.github.io"
}

pub fn is_blocked_sony_domain(domain: &str) -> bool {
    let lower = domain.trim_end_matches('.').to_ascii_lowercase();
    if is_allowed_guide_domain(&lower) {
        return false;
    }
    let sony_suffixes = [
        "playstation.net",
        "playstation.com",
        "sonyentertainmentnetwork.com",
        "sony.com",
        "scea.com",
        "scee.com",
        "scej.co.jp",
        "psndl.net",
    ];
    if sony_suffixes
        .iter()
        .any(|sfx| lower == *sfx || lower.ends_with(&format!(".{sfx}")))
    {
        return true;
    }
    let update_prefixes = [
        "fus01.", "feu01.", "fjp01.", "fau01.", "fkr01.", "fcn01.", "fuk01.", "deu01.",
    ];
    update_prefixes.iter().any(|p| lower.starts_with(p))
        || lower.contains("telemetry")
        || lower.contains("analytics")
}

/// Builds a strict offline-isolated DNS reply: only allowed User's Guide / host
/// domains resolve (Type A) to `advertise_ip`; Sony update, PSN, telemetry, CDN,
/// and all external domains return NXDOMAIN (RCODE = 3).
pub fn build_dns_reply(query: &[u8], advertise_ip: Ipv4Addr) -> Option<(String, u16, Vec<u8>)> {
    if query.len() < 12 {
        return None;
    }
    let tx_id = &query[0..2];
    let flags = u16::from_be_bytes([query[2], query[3]]);
    let rd = flags & 0x0100;

    let mut pos = 12usize;
    let mut labels = Vec::new();
    while pos < query.len() {
        let len = query[pos] as usize;
        pos += 1;
        if len == 0 {
            break;
        }
        if pos + len > query.len() {
            return None;
        }
        labels.push(String::from_utf8_lossy(&query[pos..pos + len]).to_string());
        pos += len;
    }
    if pos + 4 > query.len() {
        return None;
    }
    let qtype = u16::from_be_bytes([query[pos], query[pos + 1]]);
    let qclass = u16::from_be_bytes([query[pos + 2], query[pos + 3]]);
    let question_end = pos + 4;
    let qname = labels.join(".");

    let allowed = is_allowed_guide_domain(&qname);
    let mut resp = Vec::with_capacity(question_end + 16);
    resp.extend_from_slice(tx_id);
    let rcode = if allowed { 0x0000 } else { 0x0003 };
    let resp_flags = 0x8480 | rd | rcode;
    resp.extend_from_slice(&resp_flags.to_be_bytes());
    resp.extend_from_slice(&1u16.to_be_bytes());

    if allowed && qtype == 1 && qclass == 1 {
        resp.extend_from_slice(&1u16.to_be_bytes());
        resp.extend_from_slice(&0u16.to_be_bytes());
        resp.extend_from_slice(&0u16.to_be_bytes());
        resp.extend_from_slice(&query[12..question_end]);
        resp.extend_from_slice(&[0xC0, 0x0C]);
        resp.extend_from_slice(&1u16.to_be_bytes());
        resp.extend_from_slice(&1u16.to_be_bytes());
        resp.extend_from_slice(&60u32.to_be_bytes());
        resp.extend_from_slice(&4u16.to_be_bytes());
        resp.extend_from_slice(&advertise_ip.octets());
    } else {
        resp.extend_from_slice(&0u16.to_be_bytes());
        resp.extend_from_slice(&0u16.to_be_bytes());
        resp.extend_from_slice(&0u16.to_be_bytes());
        resp.extend_from_slice(&query[12..question_end]);
    }

    Some((qname, qtype, resp))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_dns_query(tx: [u8; 2], labels: &[&str]) -> Vec<u8> {
        let mut query = vec![
            tx[0], tx[1], 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ];
        for label in labels {
            query.push(label.len() as u8);
            query.extend_from_slice(label.as_bytes());
        }
        query.push(0);
        query.extend_from_slice(&[0x00, 0x01, 0x00, 0x01]);
        query
    }

    #[test]
    fn allows_guide_domains_and_blocks_sony_and_external_domains() {
        let ip = Ipv4Addr::new(192, 168, 1, 50);
        let q = make_dns_query([0x12, 0x34], &["manuals", "playstation", "net"]);
        let (name, qtype, reply) = build_dns_reply(&q, ip).unwrap();
        assert_eq!(name, "manuals.playstation.net");
        assert_eq!(qtype, 1);
        assert_eq!(reply[3] & 0x0F, 0);
        assert_eq!(reply[6..8], [0x00, 0x01]);
        assert_eq!(&reply[reply.len() - 4..], &[192, 168, 1, 50]);

        for blocked in [
            vec!["fus01", "ps5", "update", "playstation", "net"],
            vec!["telemetry-console", "api", "playstation", "com"],
            vec!["example", "com"],
        ] {
            let bq = make_dns_query([0xAB, 0xCD], &blocked);
            let (_, _, breply) = build_dns_reply(&bq, ip).unwrap();
            assert_eq!(breply[3] & 0x0F, 3);
            assert_eq!(breply[6..8], [0x00, 0x00]);
        }
    }
}
