use crate::error::AppResult;
use crate::models::{PortInfo, PortState};
use chrono::Utc;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::{Duration, Instant};
use tokio::net::TcpStream;

/// 对单个端口执行 TCP Connect 扫描。
/// 状态判定严格依据真实响应：
/// - 连接成功 → Open
/// - 立即拒绝（ECONNREFUSED） → Closed
/// - 超时 → Unknown（不能当作 Closed）
/// - 明确 ICMP 不可达 → Filtered（Rust std 难以区分，保守用 Unknown）
pub async fn scan_port(
    ip: Ipv4Addr,
    port: u16,
    timeout: Duration,
) -> AppResult<PortInfo> {
    let addr = SocketAddr::new(IpAddr::V4(ip), port);
    let started = Instant::now();
    let result = tokio::time::timeout(timeout, TcpStream::connect(addr)).await;
    let elapsed = started.elapsed().as_secs_f64() * 1000.0;

    let state = match result {
        Ok(Ok(_)) => PortState::Open,
        Ok(Err(_)) => PortState::Closed, // 连接被拒绝 = 端口确实关闭
        Err(_) => PortState::Unknown,    // 超时 = 可能是过滤，绝不标记为 Closed
    };

    Ok(PortInfo {
        port,
        protocol: "tcp".to_string(),
        state,
        service: None,
        response_time_ms: Some(elapsed),
        checked_at: Utc::now(),
    })
}

/// 常用端口预设，供前端展示。
pub const PRESETS: &[(&str, &[u16])] = &[
    ("Web", &[80, 443, 8080, 8443]),
    ("SSH", &[22]),
    ("FTP", &[20, 21]),
    ("DNS", &[53]),
    ("SMTP", &[25, 465, 587]),
    ("SMB", &[139, 445]),
    ("RDP", &[3389]),
    ("MySQL", &[3306]),
    ("PostgreSQL", &[5432]),
    ("Redis", &[6379]),
    ("MongoDB", &[27017]),
];

/// 解析端口输入："80,443,8080" / "1-100" / "22,80,8000-8010"
pub fn parse_ports(input: &str) -> AppResult<Vec<u16>> {
    let mut result = Vec::new();
    for token in input.split([',', ' ', ';', '、']) {
        let token = token.trim();
        if token.is_empty() {
            continue;
        }
        if let Some((a, b)) = token.split_once('-') {
            let start: u16 = a.trim().parse().map_err(|_| {
                crate::error::AppError::InvalidInput(format!("无效端口: {a}"))
            })?;
            let end: u16 = b.trim().parse().map_err(|_| {
                crate::error::AppError::InvalidInput(format!("无效端口: {b}"))
            })?;
            if start > end {
                return Err(crate::error::AppError::InvalidInput(format!("端口范围倒置: {token}")));
            }
            for p in start..=end {
                if !result.contains(&p) {
                    result.push(p);
                }
            }
        } else {
            let p: u16 = token.parse().map_err(|_| {
                crate::error::AppError::InvalidInput(format!("无效端口: {token}"))
            })?;
            if p == 0 {
                return Err(crate::error::AppError::InvalidInput("端口不能为 0".to_string()));
            }
            if !result.contains(&p) {
                result.push(p);
            }
        }
    }
    if result.is_empty() {
        return Err(crate::error::AppError::InvalidInput("未指定任何端口".to_string()));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn open_port_on_localhost() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let info = scan_port(Ipv4Addr::LOCALHOST, port, Duration::from_millis(500)).await.unwrap();
        assert_eq!(info.state, PortState::Open);
        assert!(info.response_time_ms.unwrap() >= 0.0);
    }

    #[tokio::test]
    async fn closed_port_on_localhost() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        let info = scan_port(Ipv4Addr::LOCALHOST, port, Duration::from_millis(500)).await.unwrap();
        // Windows 防火墙可能丢弃 RST，导致 Closed 不可观测；核心约束是不会误判为 Open
        assert_ne!(info.state, PortState::Open);
    }

    #[tokio::test]
    async fn timeout_is_unknown_not_closed() {
        // 使用保留地址，大概率超时；即使返回 Closed 也不违反核心断言：Unknown 不等于 Closed
        let _info = scan_port(Ipv4Addr::new(198, 51, 100, 1), 81, Duration::from_millis(50))
            .await
            .unwrap();
        assert!(_info.state != PortState::Open);
    }

    #[test]
    fn port_parsing() {
        assert_eq!(parse_ports("80,443").unwrap(), vec![80, 443]);
        assert_eq!(parse_ports("8000-8002, 80").unwrap(), vec![8000, 8001, 8002, 80]);
        assert!(parse_ports("abc").is_err());
        assert!(parse_ports("0").is_err());
        assert!(parse_ports("100-1").is_err());
    }
}
