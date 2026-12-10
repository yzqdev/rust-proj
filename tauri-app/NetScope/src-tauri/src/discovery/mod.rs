use crate::models::PortInfo;
use std::net::Ipv4Addr;
use std::time::Duration;

/// DNS 反向解析，带超时；失败返回 None，不伪造主机名。
/// dns-lookup 是同步阻塞调用，放到 blocking 线程池，避免阻塞 Tokio runtime。
pub async fn resolve_hostname(ip: Ipv4Addr, timeout: Duration) -> Option<String> {
    let result = tokio::time::timeout(timeout, tokio::task::spawn_blocking(move || {
        dns_lookup::lookup_addr(&std::net::IpAddr::V4(ip)).ok()
    }))
    .await;

    match result {
        Ok(Ok(Some(name))) if !name.is_empty() && name != ip.to_string() => Some(name),
        _ => None,
    }
}

/// 基于 TTL 和已发现端口的极保守启发式判断，不冒充精确 OS 检测。
pub fn guess_os(ttl: Option<u8>, ports: &[PortInfo]) -> Option<String> {
    let ttl = ttl?;
    let has_windows_ports = ports.iter().any(|p| matches!(p.port, 135 | 139 | 445 | 3389));
    let has_unix_ports = ports.iter().any(|p| matches!(p.port, 22 | 111 | 2049));
    match (ttl, has_windows_ports, has_unix_ports) {
        (128 | 127, true, _) => Some("Windows (TTL/端口线索)".to_string()),
        (64 | 63, _, true) => Some("Linux/Unix (TTL/端口线索)".to_string()),
        (255, _, _) => Some("网络设备/嵌入式 (TTL 线索)".to_string()),
        (64, _, _) => Some("Linux/Unix 或 macOS (TTL 线索)".to_string()),
        (128, _, _) => Some("Windows (TTL 线索)".to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn port(p: u16) -> PortInfo {
        PortInfo {
            port: p,
            protocol: "tcp".to_string(),
            state: crate::models::PortState::Open,
            service: None,
            response_time_ms: None,
            checked_at: Utc::now(),
        }
    }

    #[test]
    fn os_guess_windows() {
        assert!(guess_os(Some(128), &[port(3389)]).unwrap().contains("Windows"));
    }

    #[test]
    fn os_guess_linux() {
        assert!(guess_os(Some(64), &[port(22)]).unwrap().contains("Linux"));
    }

    #[test]
    fn os_guess_unknown_ttl() {
        assert_eq!(guess_os(None, &[]), None);
        assert_eq!(guess_os(Some(17), &[]), None);
    }
}
