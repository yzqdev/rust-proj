use crate::error::{AppError, AppResult};
use crate::models::ProbeMethod;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::{Duration, Instant};
use tokio::net::TcpStream;

#[derive(Debug, Clone)]
pub struct PingResult {
    pub up: bool,
    pub response_time_ms: f64,
    pub ttl: Option<u8>,
    pub method: String,
}

pub async fn probe(
    ip: Ipv4Addr,
    method: ProbeMethod,
    timeout: Duration,
    port: u16,
) -> AppResult<PingResult> {
    let started = Instant::now();
    let result = match method {
        ProbeMethod::Icmp => icmp_ping(ip, timeout).await,
        ProbeMethod::Tcp => tcp_ping(ip, port, timeout).await,
        ProbeMethod::Arp => crate::arp::probe_arp(ip)
            .await
            .map_err(AppError::Network),
        ProbeMethod::Udp => udp_probe(ip, port, timeout).await,
        ProbeMethod::Combined => match icmp_ping(ip, timeout).await {
            Ok(r) if r.up => Ok(r),
            _ => match tcp_ping(ip, 80, timeout).await {
                Ok(r) if r.up => Ok(r),
                _ => crate::arp::probe_arp(ip).await.map_err(AppError::Network),
            },
        },
    };
    result.map(|mut r| {
        if r.response_time_ms == 0.0 {
            r.response_time_ms = started.elapsed().as_secs_f64() * 1000.0;
        }
        r
    })
}

#[cfg(windows)]
pub async fn icmp_ping(ip: Ipv4Addr, timeout: Duration) -> AppResult<PingResult> {
    let addr = u32::from_ne_bytes(ip.octets());
    let millis = timeout.as_millis().clamp(1, u32::MAX as u128) as u32;
    tokio::task::spawn_blocking(move || windows_icmp(addr, millis))
        .await
        .map_err(|e| AppError::Network(format!("ICMP 任务异常: {e}")))?
}

#[cfg(windows)]
fn windows_icmp(addr: u32, timeout_ms: u32) -> AppResult<PingResult> {
    use windows::Win32::NetworkManagement::IpHelper::{
        IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho, ICMP_ECHO_REPLY,
    };
    unsafe {
        let handle = IcmpCreateFile().map_err(|e| {
            AppError::PermissionDenied(format!("无法创建 ICMP 句柄: {e}"))
        })?;
        let mut reply_buf = [0u8; std::mem::size_of::<ICMP_ECHO_REPLY>() + 64];
        let payload = b"netscope";
        let started = Instant::now();
        let count = IcmpSendEcho(
            handle,
            addr,
            payload.as_ptr().cast(),
            payload.len() as u16,
            None,
            reply_buf.as_mut_ptr().cast(),
            reply_buf.len() as u32,
            timeout_ms,
        );
        let elapsed = started.elapsed().as_secs_f64() * 1000.0;
        let _ = IcmpCloseHandle(handle);
        if count == 0 {
            return Ok(PingResult {
                up: false,
                response_time_ms: elapsed,
                ttl: None,
                method: "icmp".to_string(),
            });
        }
        let reply = &*(reply_buf.as_ptr() as *const ICMP_ECHO_REPLY);
        Ok(PingResult {
            up: reply.Status == 0,
            response_time_ms: reply.RoundTripTime as f64,
            ttl: if reply.Status == 0 { Some(reply.Options.Ttl) } else { None },
            method: "icmp".to_string(),
        })
    }
}

#[cfg(not(windows))]
pub async fn icmp_ping(ip: IpAddr, timeout: Duration) -> AppResult<PingResult> {
    Err(AppError::PermissionDenied(format!(
        "非 Windows 平台 ICMP 原始套接字不可用（目标 {ip}）；可使用 TCP 探测"
    )))
}

pub async fn tcp_ping(ip: Ipv4Addr, port: u16, timeout: Duration) -> AppResult<PingResult> {
    let addr = SocketAddr::new(IpAddr::V4(ip), port);
    let started = Instant::now();
    match tokio::time::timeout(timeout, TcpStream::connect(addr)).await {
        Ok(Ok(_)) => Ok(PingResult {
            up: true,
            response_time_ms: started.elapsed().as_secs_f64() * 1000.0,
            ttl: None,
            method: format!("tcp:{port}"),
        }),
        Ok(Err(_)) => Ok(PingResult {
            up: false,
            response_time_ms: started.elapsed().as_secs_f64() * 1000.0,
            ttl: None,
            method: format!("tcp:{port}"),
        }),
        Err(_) => Ok(PingResult {
            up: false,
            response_time_ms: timeout.as_secs_f64() * 1000.0,
            ttl: None,
            method: format!("tcp:{port}"),
        }),
    }
}

/// UDP 启发式探测：发送空 UDP 报；主机在线通常会返回 ICMP port unreachable，
/// 通过 readable() 检测该错误。结果明确标记为启发式，不作为精确存活结论。
pub async fn udp_probe(ip: Ipv4Addr, port: u16, timeout: Duration) -> AppResult<PingResult> {
    let socket = tokio::net::UdpSocket::bind("0.0.0.0:0").await?;
    let addr = SocketAddr::new(IpAddr::V4(ip), port);
    let _ = socket.send_to(b"", addr).await;
    let started = Instant::now();
    let up = tokio::time::timeout(timeout, socket.readable()).await.is_ok();
    Ok(PingResult {
        up,
        response_time_ms: started.elapsed().as_secs_f64() * 1000.0,
        ttl: None,
        method: "udp-heuristic".to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn tcp_ping_localhost_open_port() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let task = tokio::spawn(async move { let _ = listener.accept().await; });
        let r = tcp_ping(Ipv4Addr::LOCALHOST, port, Duration::from_millis(500)).await.unwrap();
        assert!(r.up);
        task.abort();
    }

    #[tokio::test]
    async fn tcp_ping_closed_port() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        let r = tcp_ping(Ipv4Addr::LOCALHOST, port, Duration::from_millis(200)).await.unwrap();
        assert!(!r.up);
    }

    #[tokio::test]
    async fn tcp_ping_timeout() {
        let r = tcp_ping(Ipv4Addr::LOCALHOST, 65000, Duration::from_millis(100)).await;
        assert!(r.is_ok());
    }
}
