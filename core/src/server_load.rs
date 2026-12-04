// SPDX-License-Identifier: GPL-3.0-or-later
//! The load of a server for the status bar: CPU, memory, network and how full
//! the disk of / is. Read over the shared connection of an SSH tab with one
//! command that only reads /proc and runs `df`; nothing is changed on the
//! server. Off by default.
//!
//! What the server sends is not trusted: only numbers are taken from it, and
//! what is not understood is left out.

use crate::i18n::gettext;

/// What runs on the server, in the user's login shell: no shell syntax beyond
/// `;`, so that sh, bash, zsh, fish and csh run it alike. `df` first: the
/// list of interfaces may be long, and the end of a long answer is cut off.
pub const COMMAND: &str =
    "env LC_ALL=C df -P /; head -n 1 /proc/stat; cat /proc/meminfo /proc/net/dev";

/// Interfaces whose traffic also passes another one: containers, bridges,
/// virtual machines and tunnels. Not counted, so that it is not counted
/// twice. Bonds and VLANs may still count twice.
const VIRTUAL: [&str; 12] = [
    "lo", "veth", "docker", "br-", "virbr", "vnet", "cali", "flannel", "cni", "tun", "tap", "wg",
];

/// More is not read of the answer.
pub const MAX_ANSWER: usize = 64 * 1024;

/// Counters at one moment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sample {
    /// Busy and all CPU time since the start, in ticks.
    pub cpu: Option<(u64, u64)>,
    /// Memory in all and available, in KiB.
    pub memory: Option<(u64, u64)>,
    /// Bytes received and sent on all interfaces but loopback and the
    /// virtual ones (`VIRTUAL`).
    pub network: Option<u64>,
    /// How full / is, in percent.
    pub disk: Option<u8>,
}

impl Sample {
    /// Whether anything was understood: not, for example, on a server
    /// without /proc.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// What the status bar shows: from two samples, as CPU and network are
/// counters.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Load {
    /// Percent.
    pub cpu: Option<u8>,
    /// Percent in use.
    pub memory: Option<u8>,
    /// Bytes per second, in and out together.
    pub network: Option<f64>,
    /// Percent of / in use.
    pub disk: Option<u8>,
}

/// Reads the answer of `COMMAND`.
pub fn parse(text: &str) -> Sample {
    let mut sample = Sample::default();
    let (mut total, mut available, mut free, mut buffers, mut cached) =
        (None, None, None, None, None);
    let mut network: Option<u64> = None;
    for line in text.lines() {
        let mut fields = line.split_whitespace();
        let Some(first) = fields.next() else {
            continue;
        };
        if first == "cpu" {
            let ticks: Vec<u64> = fields.map_while(|f| f.parse().ok()).collect();
            // user nice system idle iowait irq softirq steal; guests are in
            // user and nice already.
            if ticks.len() >= 4 {
                let all: u64 = ticks.iter().take(8).fold(0, |a, b| a.saturating_add(*b));
                let idle = ticks[3].saturating_add(ticks.get(4).copied().unwrap_or(0));
                sample.cpu = Some((all.saturating_sub(idle), all));
            }
            continue;
        }
        let kib = || {
            line.split_whitespace()
                .nth(1)
                .and_then(|v| v.parse::<u64>().ok())
        };
        match first {
            "MemTotal:" => total = kib(),
            "MemAvailable:" => available = kib(),
            "MemFree:" => free = kib(),
            "Buffers:" => buffers = kib(),
            "Cached:" => cached = kib(),
            _ => {}
        }
        // /proc/net/dev: "  eth0: 1234 ..." or "eth0:1234 ...".
        if let Some((name, counters)) = line.split_once(':') {
            let name = name.trim();
            let counters: Vec<u64> = counters
                .split_whitespace()
                .map_while(|f| f.parse().ok())
                .collect();
            let interface = !name.is_empty()
                && !name.contains(char::is_whitespace)
                && !name.ends_with("Mem")
                && counters.len() >= 16;
            if interface && !VIRTUAL.iter().any(|prefix| name.starts_with(prefix)) {
                let bytes = counters[0].saturating_add(counters[8]);
                network = Some(network.unwrap_or(0).saturating_add(bytes));
            }
        }
        // df -P: "... 37% /", the mount point last.
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.len() >= 6 && words.last() == Some(&"/") {
            let used = words[words.len() - 2].strip_suffix('%');
            if let Some(percent) = used.and_then(|p| p.parse::<u32>().ok()) {
                sample.disk = Some(percent.min(100) as u8);
            }
        }
    }
    // Older kernels have no MemAvailable.
    let available = available.or_else(|| {
        Some(
            free?
                .saturating_add(buffers.unwrap_or(0))
                .saturating_add(cached.unwrap_or(0)),
        )
    });
    if let (Some(total), Some(available)) = (total, available) {
        if total > 0 {
            sample.memory = Some((total, available.min(total)));
        }
    }
    sample.network = network;
    sample
}

/// The load between two samples taken `seconds` apart; without an earlier
/// one, only memory and disk.
pub fn load(before: Option<&Sample>, now: &Sample, seconds: f64) -> Load {
    let percent = |part: u64, all: u64| -> Option<u8> {
        (all > 0).then(|| ((part.min(all) as f64 * 100.0 / all as f64).round()) as u8)
    };
    let cpu = match (before.and_then(|b| b.cpu), now.cpu) {
        (Some((busy0, all0)), Some((busy1, all1))) if all1 > all0 => {
            percent(busy1.saturating_sub(busy0), all1 - all0)
        }
        _ => None,
    };
    let network = match (before.and_then(|b| b.network), now.network) {
        // A counter that went back (a new interface, a restart) tells nothing.
        (Some(a), Some(b)) if b >= a && seconds > 0.0 => Some((b - a) as f64 / seconds),
        _ => None,
    };
    Load {
        cpu,
        memory: now
            .memory
            .and_then(|(total, available)| percent(total - available, total)),
        network,
        disk: now.disk,
    }
}

/// Bytes per second, short: "820 B/s", "1.2 kB/s", "45 MB/s".
pub fn rate(bytes: f64) -> String {
    let units = ["B/s", "kB/s", "MB/s", "GB/s"];
    let mut value = bytes.max(0.0);
    let mut unit = 0;
    while value >= 1000.0 && unit < units.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    if unit == 0 || value >= 10.0 {
        format!("{value:.0} {}", units[unit])
    } else {
        format!("{value:.1} {}", units[unit])
    }
}

/// The texts of the four fields, `None` for what is not known.
pub fn texts(load: &Load) -> [Option<String>; 4] {
    // Each text where gettext is called, so that xgettext finds it.
    let percent = |text: String, value: Option<u8>| {
        value.map(|value| text.replace("{percent}", &value.to_string()))
    };
    [
        percent(gettext("CPU {percent} %"), load.cpu),
        percent(gettext("Memory {percent} %"), load.memory),
        load.network
            .map(|bytes| gettext("Network {rate}").replace("{rate}", &rate(bytes))),
        percent(gettext("Disk / {percent} %"), load.disk),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &str = "cpu  100 0 50 800 50 0 0 0 0 0
MemTotal:        8000000 kB
MemFree:          500000 kB
MemAvailable:    6000000 kB
Buffers:          100000 kB
Cached:          1000000 kB
SwapCached:            0 kB
Inter-|   Receive                                                |  Transmit
 face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop fifo colls carrier compressed
    lo: 9999999    100    0    0    0     0          0         0  9999999     100    0    0    0     0       0          0
  eth0: 1000000   1000    0    0    0     0          0         0   200000    500    0    0    0     0       0          0
Filesystem     1024-blocks     Used Available Capacity Mounted on
/dev/sda1         41152736 14921216  24117980      39% /
";

    const SECOND: &str = "cpu  250 0 100 1550 100 0 0 0 0 0
MemTotal:        8000000 kB
MemAvailable:    2000000 kB
Inter-|   Receive                                                |  Transmit
 face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop fifo colls carrier compressed
    lo: 99999999    100    0    0    0     0          0         0  99999999     100    0    0    0     0       0          0
  eth0: 3000000   1000    0    0    0     0          0         0   1200000    500    0    0    0     0       0          0
wlan0:500000 1 0 0 0 0 0 0 500000 1 0 0 0 0 0 0
Filesystem     1024-blocks     Used Available Capacity Mounted on
/dev/mapper/my disk 41152736 14921216  24117980      40% /
";

    #[test]
    fn the_answer_is_read_and_the_load_counted() {
        let first = parse(FIRST);
        assert_eq!(first.cpu, Some((150, 1000)));
        assert_eq!(first.memory, Some((8_000_000, 6_000_000)));
        assert_eq!(first.network, Some(1_200_000));
        assert_eq!(first.disk, Some(39));
        // Without an earlier sample: memory and disk only.
        let only = load(None, &first, 5.0);
        assert_eq!(
            (only.cpu, only.memory, only.network, only.disk),
            (None, Some(25), None, Some(39))
        );
        let second = parse(SECOND);
        // A name of the file system with a space: the mount point counts.
        assert_eq!(second.disk, Some(40));
        let now = load(Some(&first), &second, 5.0);
        // 200 busy of 1000 ticks (idle and iowait are not busy); 75 % of
        // memory in use; 4 MB in 5 seconds (eth0 and wlan0, not lo).
        assert_eq!(now.cpu, Some(20));
        assert_eq!(now.memory, Some(75));
        assert_eq!(now.network, Some(800_000.0));
        assert_eq!(
            texts(&now),
            [
                Some("CPU 20 %".to_owned()),
                Some("Memory 75 %".to_owned()),
                Some("Network 800 kB/s".to_owned()),
                Some("Disk / 40 %".to_owned()),
            ]
        );
    }

    #[test]
    fn what_is_not_understood_is_left_out() {
        // A server without /proc, and one that sends something else.
        assert!(parse("head: cannot open '/proc/stat'\ndf: /: not found\n").is_empty());
        let odd = parse(
            "cpu  a b c\nMemTotal: x kB\nMemAvailable: 9 kB\nx: 1 2\nFilesystem\nnone 1 1 1 999% /\nz 1 1 1 -5% /\n",
        );
        assert_eq!(
            odd,
            Sample {
                disk: Some(100),
                ..Sample::default()
            }
        );
        // Older kernels: free, buffers and cached.
        let old = parse("MemTotal: 1000 kB\nMemFree: 100 kB\nBuffers: 100 kB\nCached: 300 kB\n");
        assert_eq!(old.memory, Some((1000, 500)));
        // Numbers at the end of u64 do not overflow.
        let max = u64::MAX;
        let huge = parse(&format!(
            "MemTotal: {max} kB\nMemFree: {max} kB\nBuffers: {max} kB\nCached: {max} kB\ncpu  {max} {max} {max} {max} {max} {max} {max} {max}\n eth0: {max} 0 0 0 0 0 0 0 {max} 0 0 0 0 0 0 0\n eth1: {max} 0 0 0 0 0 0 0 {max} 0 0 0 0 0 0 0\n"
        ));
        assert_eq!(huge.memory, Some((max, max)));
        assert_eq!(huge.network, Some(max));
        let _ = load(Some(&huge), &huge, 5.0);
        // Virtual interfaces are not counted twice.
        let virtual_ = parse(
            "  eth0: 100 0 0 0 0 0 0 0 100 0 0 0 0 0 0 0\nveth12ab: 50 0 0 0 0 0 0 0 50 0 0 0 0 0 0 0\ndocker0: 50 0 0 0 0 0 0 0 50 0 0 0 0 0 0 0\nbr-1f2e: 50 0 0 0 0 0 0 0 50 0 0 0 0 0 0 0\n",
        );
        assert_eq!(virtual_.network, Some(200));
        // Counters that went back tell nothing.
        let (a, b) = (parse(SECOND), parse(FIRST));
        let back = load(Some(&a), &b, 5.0);
        assert_eq!((back.cpu, back.network), (None, None));
    }

    #[test]
    fn rates_are_short() {
        assert_eq!(rate(820.0), "820 B/s");
        assert_eq!(rate(1234.0), "1.2 kB/s");
        assert_eq!(rate(45_000_000.0), "45 MB/s");
        assert_eq!(rate(-1.0), "0 B/s");
        assert_eq!(rate(5e15), "5000000 GB/s");
    }
}
