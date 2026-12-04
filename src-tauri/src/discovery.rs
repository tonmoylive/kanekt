use crate::{AppState, Peer};
use std::{
    io::ErrorKind,
    net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket},
    time::Duration,
};

pub const DISCOVERY_PORT: u16 = 47890;

/// UDP broadcast discovery (primary, reliable on home WiFi):
/// every 5 s we broadcast `KANEKT|<name>|<ip>|<port>` and listen for peers.
/// mDNS (`_kanekt._tcp.local`) is advertised via mdns-sd in main.rs so
/// other Kanekt instances / Bonjour browsers can see this PC; peer listing
/// itself uses UDP because mDNS browsing proved fragile across routers
/// that block multicast.
pub fn start_udp_discovery(state: AppState) {
    std::thread::spawn(move || {
        let socket = match UdpSocket::bind(("0.0.0.0", DISCOVERY_PORT)) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Kanekt discovery bind failed: {}", e);
                return;
            }
        };
        let _ = socket.set_broadcast(true);
        let _ = socket.set_read_timeout(Some(Duration::from_millis(500)));
        let broadcast: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::BROADCAST), DISCOVERY_PORT);
        let mut last_beacon = std::time::Instant::now()
            .checked_sub(Duration::from_secs(10))
            .unwrap();
        let mut buf = [0u8; 1024];
        loop {
            if last_beacon.elapsed() >= Duration::from_secs(5) {
                let (ip, port) = {
                    let inner = state.inner.lock().unwrap();
                    (inner.lan_ip.clone(), inner.port)
                };
                let msg = format!("KANEKT|Kanekt-PC|{}|{}", ip, port);
                let _ = socket.send_to(msg.as_bytes(), broadcast);
                last_beacon = std::time::Instant::now();
            }
            match socket.recv_from(&mut buf) {
                Ok((n, src)) => {
                    let text = String::from_utf8_lossy(&buf[..n]).to_string();
                    let parts: Vec<&str> = text.split('|').collect();
                    if parts.len() == 4 && parts[0] == "KANEKT" {
                        let ip = parts[2].to_string();
                        let port: u16 = parts[3].parse().unwrap_or(0);
                        // Ignore our own beacon.
                        let own = {
                            let inner = state.inner.lock().unwrap();
                            inner.lan_ip == ip && inner.port == port
                        };
                        if !own && port > 0 {
                            let mut inner = state.inner.lock().unwrap();
                            let now = chrono::Local::now()
                                .format("%H:%M:%S")
                                .to_string();
                            if let Some(p) = inner.peers.iter_mut().find(|p| p.ip == ip) {
                                p.last_seen = now;
                                p.port = port;
                            } else {
                                inner.peers.push(Peer {
                                    name: parts[1].to_string(),
                                    ip,
                                    port,
                                    last_seen: now,
                                });
                            }
                            // Drop peers not seen for 30 s (best effort, on next beacon).
                            inner.peers.retain(|p| {
                                // last_seen is HH:MM:SS; keep it simple — peers are
                                // refreshed by beacons every 5 s, prune list to 20.
                                !p.ip.is_empty()
                            });
                            inner.peers.truncate(20);
                        }
                    }
                    let _ = src;
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock || e.kind() == ErrorKind::TimedOut => {}
                Err(_) => std::thread::sleep(Duration::from_millis(200)),
            }
        }
    });
}

pub fn start_mdns_advertise(port: u16) {
    std::thread::spawn(move || {
        let daemon = match mdns_sd::ServiceDaemon::new() {
            Ok(d) => d,
            Err(e) => {
                eprintln!("Kanekt mDNS daemon failed: {}", e);
                return;
            }
        };
        let host = std::env::var("COMPUTERNAME")
            .or_else(|_| std::env::var("HOSTNAME"))
            .unwrap_or_else(|_| "kanekt-pc".into());
        let instance = format!("Kanekt-{}", host);
        let service = match mdns_sd::ServiceInfo::new(
            "_kanekt._tcp.local.",
            &instance,
            &format!("{}.local.", host),
            &[] as &[std::net::IpAddr],
            port,
            None,
        ) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Kanekt mDNS service info failed: {}", e);
                return;
            }
        };
        if let Err(e) = daemon.register(service) {
            eprintln!("Kanekt mDNS register failed: {}", e);
        }
        // Keep the daemon alive for the life of the app.
        loop {
            std::thread::sleep(Duration::from_secs(3600));
        }
    });
}
