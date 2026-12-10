use crate::error::AppResult;
use crate::models::ServiceInfo;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const MAX_BANNER: usize = 4096;
const READ_CHUNK: usize = 1024;

/// 对已确认开放的端口做有限度的服务识别。
/// 无法确认时返回 Unknown，绝不把端口号映射当成服务版本识别结果。
pub async fn detect_service(
    ip: Ipv4Addr,
    port: u16,
    timeout: Duration,
) -> AppResult<ServiceInfo> {
    let addr = SocketAddr::new(IpAddr::V4(ip), port);
    let mut stream = match tokio::time::timeout(timeout, TcpStream::connect(addr)).await {
        Ok(Ok(s)) => s,
        _ => return Ok(identify(port, "")),
    };

    // 只对 HTTP 类端口发送最小探针；其他服务先读取其主动 Banner。
    let probe: &[u8] = match port {
        80 | 8080 | 8000 | 8888 => b"GET / HTTP/1.0\r\nHost: netscope\r\n\r\n",
        _ => b"",
    };
    let _ = stream.write_all(probe).await;

    let mut collected = Vec::new();
    loop {
        let mut chunk = [0u8; READ_CHUNK];
        match tokio::time::timeout(Duration::from_millis(400), stream.read(&mut chunk)).await {
            Ok(Ok(0)) | Ok(Err(_)) | Err(_) => break,
            Ok(Ok(n)) => {
                collected.extend_from_slice(&chunk[..n]);
                if collected.len() >= MAX_BANNER {
                    break;
                }
            }
        }
    }

    Ok(identify(port, &String::from_utf8_lossy(&collected)))
}

fn identify(port: u16, banner: &str) -> ServiceInfo {
    let trimmed = banner.trim_start();
    let upper = trimmed.to_uppercase();

    if upper.starts_with("HTTP/") || upper.contains("\r\nHTTP/") {
        let name = if port == 443 || port == 8443 { "HTTPS" } else { "HTTP" };
        return ServiceInfo {
            name: name.to_string(),
            version: extract_version(trimmed),
            banner: Some(first_line(trimmed)),
            confidence: 0.95,
            method: "protocol-banner".to_string(),
        };
    }
    if upper.starts_with("SSH-") {
        return svc("SSH", trimmed, 0.95, "banner");
    }
    if upper.starts_with("220") {
        if upper.contains("FTP") {
            return svc("FTP", trimmed, 0.8, "banner");
        }
        if upper.contains("SMTP") || upper.contains("ESMTP") {
            return svc("SMTP", trimmed, 0.8, "banner");
        }
    }
    if upper.contains("MYSQL") || upper.contains("MARIADB") {
        return svc("MySQL", trimmed, 0.8, "banner");
    }
    if upper.contains("POSTGRESQL") {
        return svc("PostgreSQL", trimmed, 0.8, "banner");
    }
    if upper.contains("REDIS") || trimmed.starts_with("-ERR") || trimmed.starts_with("+PONG") {
        return svc("Redis", trimmed, 0.7, "banner");
    }
    if upper.contains("RDP") || upper.starts_with("03 00 00") {
        return svc("RDP", trimmed, 0.6, "handshake-signature");
    }
    if upper.contains("DNS") || trimmed.len() >= 12 && port == 53 {
        return svc("DNS", trimmed, 0.4, "port-context");
    }

    ServiceInfo {
        name: "Unknown".to_string(),
        version: None,
        banner: if banner.is_empty() { None } else { Some(first_line(banner)) },
        confidence: 0.0,
        method: "none".to_string(),
    }
}

fn svc(name: &str, banner: &str, confidence: f32, method: &str) -> ServiceInfo {
    ServiceInfo {
        name: name.to_string(),
        version: extract_version(banner),
        banner: Some(first_line(banner)),
        confidence,
        method: method.to_string(),
    }
}

fn first_line(s: &str) -> String {
    s.lines().next().unwrap_or("").trim().chars().take(200).collect()
}

fn extract_version(s: &str) -> Option<String> {
    let re = regex::Regex::new(r"\b\d+\.\d+(?:\.\d+)?\b").ok()?;
    re.find(s).map(|m| m.as_str().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identify_http_from_banner() {
        let info = identify(80, "HTTP/1.1 200 OK\r\nServer: nginx/1.24.0\r\n");
        assert_eq!(info.name, "HTTP");
        assert_eq!(info.version.as_deref(), Some("1.1"));
    }

    #[test]
    fn identify_ssh_from_banner() {
        let info = identify(22, "SSH-2.0-OpenSSH_9.2p1 Ubuntu\r\n");
        assert_eq!(info.name, "SSH");
        assert!(info.version.is_some());
    }

    #[test]
    fn unknown_when_no_evidence() {
        let info = identify(12345, "");
        assert_eq!(info.name, "Unknown");
        assert_eq!(info.confidence, 0.0);
    }

    #[test]
    fn identify_redis() {
        let info = identify(6379, "-ERR unknown command\r\n");
        assert_eq!(info.name, "Redis");
    }

    #[test]
    fn port_alone_is_not_service_identification() {
        let info = identify(3306, "");
        assert_eq!(info.name, "Unknown");
    }
}
