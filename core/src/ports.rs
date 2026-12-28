// SPDX-License-Identifier: GPL-3.0-or-later
//! The ports of "Check Ports…": as they are typed, and those that computers
//! usually offer something on. Pure functions.

/// Ports of TCP services with the name of what usually answers there.
const USUAL: &[(u16, &str)] = &[
    (21, "FTP"),
    (22, "SSH"),
    (23, "Telnet"),
    (25, "SMTP"),
    (53, "DNS"),
    (80, "HTTP"),
    (88, "Kerberos"),
    (110, "POP3"),
    (111, "rpcbind"),
    (135, "Windows RPC"),
    (139, "NetBIOS"),
    (143, "IMAP"),
    (389, "LDAP"),
    (443, "HTTPS"),
    (445, "SMB"),
    (465, "SMTPS"),
    (515, "LPD"),
    (587, "SMTP submission"),
    (631, "IPP"),
    (636, "LDAPS"),
    (993, "IMAPS"),
    (995, "POP3S"),
    (1433, "Microsoft SQL Server"),
    (1521, "Oracle"),
    (1883, "MQTT"),
    (2049, "NFS"),
    (2222, "SSH"),
    (3000, "HTTP"),
    (3128, "HTTP proxy"),
    (3306, "MySQL, MariaDB"),
    (3389, "RDP"),
    (5000, "HTTP"),
    (5432, "PostgreSQL"),
    (5672, "AMQP"),
    (5900, "VNC"),
    (5901, "VNC"),
    (5985, "WinRM"),
    (5986, "WinRM over TLS"),
    (6379, "Redis"),
    (6443, "Kubernetes"),
    (8000, "HTTP"),
    (8006, "Proxmox VE"),
    (8080, "HTTP"),
    (8443, "HTTPS"),
    (8888, "HTTP"),
    (9090, "Cockpit, Prometheus"),
    (9100, "Printer"),
    (9200, "Elasticsearch"),
    (10000, "Webmin"),
    (27017, "MongoDB"),
];

/// The ports that a check of the usual ones tries.
pub fn usual() -> Vec<u16> {
    USUAL.iter().map(|(port, _)| *port).collect()
}

/// What usually answers on the port; the number alone proves nothing.
pub fn name_of(port: u16) -> Option<&'static str> {
    let index = USUAL.binary_search_by_key(&port, |(port, _)| *port).ok()?;
    Some(USUAL[index].1)
}

/// Ports as they are typed, "22, 80 8000-8100", in order and each once.
/// `None` if a part is no port and no range; empty for no text.
pub fn parse(text: &str) -> Option<Vec<u16>> {
    let port = |text: &str| -> Option<u16> {
        let plain = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
        text.parse().ok().filter(|port| plain && *port > 0)
    };
    let mut found = Vec::new();
    // A range may have spaces around its dash.
    let text = text.replace(" -", "-").replace("- ", "-");
    let parts = text.split(|c: char| c == ',' || c == ';' || c.is_whitespace());
    for part in parts.filter(|part| !part.is_empty()) {
        match part.split_once('-') {
            Some((from, to)) => {
                let (from, to) = (port(from)?, port(to)?);
                if from > to {
                    return None;
                }
                found.extend(from..=to);
            }
            None => found.push(port(part)?),
        }
    }
    found.sort_unstable();
    found.dedup();
    Some(found)
}

/// The ports as `parse` reads them.
pub fn text_of(ports: &[u16]) -> String {
    let texts: Vec<String> = ports.iter().map(u16::to_string).collect();
    texts.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_ports_are_read() {
        assert_eq!(parse(""), Some(vec![]));
        assert_eq!(parse(" , ; "), Some(vec![]));
        assert_eq!(parse("22"), Some(vec![22]));
        assert_eq!(parse("443,22;80 22"), Some(vec![22, 80, 443]));
        assert_eq!(parse("8000-8003, 8002"), Some(vec![8000, 8001, 8002, 8003]));
        assert_eq!(parse("20 - 22"), Some(vec![20, 21, 22]));
        assert_eq!(parse("1-65535").map(|all| all.len()), Some(65535));
        for wrong in ["0", "65536", "ssh", "22-", "-22", "30-20", "+22", "1-2-3"] {
            assert_eq!(parse(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn usual_ports_are_in_order_and_named() {
        let usual = usual();
        assert!(usual.is_sorted_by(|a, b| a < b));
        assert_eq!(parse(&text_of(&usual)), Some(usual));
        assert_eq!(name_of(3389), Some("RDP"));
        assert_eq!(name_of(3390), None);
    }
}
