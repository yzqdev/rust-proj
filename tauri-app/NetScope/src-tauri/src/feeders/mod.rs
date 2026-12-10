use crate::error::{AppError, AppResult};
use ipnet::Ipv4Net;
use serde::{Deserialize, Serialize};
use std::net::{Ipv4Addr, IpAddr};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetPreview {
    pub count: usize,
    pub first: Option<String>,
    pub last: Option<String>,
    pub risk: RiskLevel,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RiskLevel {
    Low,
    Medium,
    High,
}

/// 解析目标输入，返回去重后的 IPv4 地址列表。
/// 支持：单 IP、空格/逗号/换行分隔的多 IP、IPv4 范围 (a-b)、CIDR。
/// IPv6 显式拒绝并给出说明（本版本扫描核心基于 IPv4）。
pub fn parse_targets(input: &str, max_targets: usize) -> AppResult<Vec<Ipv4Addr>> {
    let mut result: Vec<Ipv4Addr> = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for raw in input.split(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == '、') {
        let token = raw.trim();
        if token.is_empty() {
            continue;
        }
        if token.contains(':') {
            return Err(AppError::InvalidInput(format!(
                "不支持 IPv6 扫描目标: {token}（当前版本仅支持 IPv4）"
            )));
        }
        if token.contains('/') {
            let net: Ipv4Net = token
                .parse()
                .map_err(|_| AppError::InvalidInput(format!("无效 CIDR: {token}")))?;
            for ip in net.hosts() {
                if seen.insert(ip) {
                    result.push(ip);
                }
                check_limit(result.len(), max_targets)?;
            }
        } else if let Some((start, end)) = token.split_once('-') {
            let start: Ipv4Addr = start
                .trim()
                .parse()
                .map_err(|_| AppError::InvalidInput(format!("无效范围起点: {start}")))?;
            let end: Ipv4Addr = end
                .trim()
                .parse()
                .map_err(|_| AppError::InvalidInput(format!("无效范围终点: {end}")))?;
            let s = u32::from(start);
            let e = u32::from(end);
            if s > e {
                return Err(AppError::InvalidInput(format!("范围起点大于终点: {token}")));
            }
            for n in s..=e {
                let ip = IpAddr::V4(Ipv4Addr::from(n));
                if let IpAddr::V4(v4) = ip {
                    if seen.insert(v4) {
                        result.push(v4);
                    }
                }
                check_limit(result.len(), max_targets)?;
            }
        } else {
            let ip: Ipv4Addr = token
                .parse()
                .map_err(|_| AppError::InvalidInput(format!("无效 IP 地址: {token}")))?;
            if seen.insert(ip) {
                result.push(ip);
            }
            check_limit(result.len(), max_targets)?;
        }
    }

    if result.is_empty() {
        return Err(AppError::InvalidInput("未识别到任何有效 IPv4 目标".to_string()));
    }
    Ok(result)
}

fn check_limit(len: usize, max: usize) -> AppResult<()> {
    if len > max {
        Err(AppError::InvalidInput(format!(
            "扫描目标数量超过上限 {max}。请缩小范围以提高安全性与可控性。"
        )))
    } else {
        Ok(())
    }
}

pub fn analyze_target(input: &str, max_targets: usize) -> TargetPreview {
    match parse_targets(input, max_targets) {
        Ok(ips) => {
            let count = ips.len();
            let public_count = ips.iter().filter(|ip| !is_private(ip)).count();
            let (risk, warnings) = if public_count > 0 {
                (
                    RiskLevel::High,
                    vec![format!(
                        "目标包含 {public_count} 个公网地址。仅扫描你有权管理的网络；继续前请确认授权。"
                    )],
                )
            } else if count > 256 {
                (
                    RiskLevel::Medium,
                    vec![format!("目标包含 {count} 个地址，扫描耗时可能较长。")],
                )
            } else {
                (RiskLevel::Low, Vec::new())
            };
            TargetPreview {
                count,
                first: ips.first().map(|ip| ip.to_string()),
                last: ips.last().map(|ip| ip.to_string()),
                risk,
                warnings,
            }
        }
        Err(e) => TargetPreview {
            count: 0,
            first: None,
            last: None,
            risk: RiskLevel::High,
            warnings: vec![e.to_string()],
        },
    }
}

fn is_private(ip: &Ipv4Addr) -> bool {
    let o = ip.octets();
    o[0] == 10
        || (o[0] == 172 && (16..=31).contains(&o[1]))
        || (o[0] == 192 && o[1] == 168)
        || (o[0] == 127)
        || (o[0] == 169 && o[1] == 254)
        || (o[0] == 100 && (64..127).contains(&o[1]))
}

/// 将接口地址 + 前缀转换为规范 CIDR（网络地址/前缀）。
pub fn to_cidr(ip: &str, prefix: u8) -> AppResult<String> {
    let addr: Ipv4Addr = ip
        .parse()
        .map_err(|_| AppError::InvalidInput(format!("无效 IPv4: {ip}")))?;
    if prefix > 32 {
        return Err(AppError::InvalidInput("前缀长度不能超过 32".to_string()));
    }
    let net = Ipv4Net::new(addr, prefix)
        .map_err(|e| AppError::InvalidInput(format!("无效前缀: {e}")))?;
    Ok(format!("{}/{}", net.network(), net.prefix_len()))
}

/// 掩码字符串 → 前缀长度
pub fn netmask_to_prefix(mask: &str) -> Option<u8> {
    let m: Ipv4Addr = mask.parse().ok()?;
    let bits = u32::from(m);
    // 必须是连续的 1 后跟 0
    let inverted = !bits;
    if inverted & (inverted + 1) != 0 {
        return None;
    }
    Some(bits.count_ones() as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_ipv4() {
        assert_eq!(parse_targets("192.168.1.1", 100).unwrap(), vec![Ipv4Addr::new(192, 168, 1, 1)]);
    }

    #[test]
    fn ipv4_range() {
        let ips = parse_targets("192.168.1.1-192.168.1.3", 100).unwrap();
        assert_eq!(ips.len(), 3);
        assert_eq!(ips[0], Ipv4Addr::new(192, 168, 1, 1));
        assert_eq!(ips[2], Ipv4Addr::new(192, 168, 1, 3));
    }

    #[test]
    fn cidr() {
        let ips = parse_targets("192.168.1.0/30", 100).unwrap();
        assert_eq!(ips.len(), 2);
        assert_eq!(ips[0], Ipv4Addr::from([192, 168, 1, 1]));
        assert_eq!(ips[1], Ipv4Addr::from([192, 168, 1, 2]));
    }

    #[test]
    fn multiple_ips_dedup() {
        let ips = parse_targets("10.0.0.1, 10.0.0.2\n10.0.0.1", 100).unwrap();
        assert_eq!(ips, vec![Ipv4Addr::new(10, 0, 0, 1), Ipv4Addr::from([10, 0, 0, 2])]);
    }

    #[test]
    fn invalid_addresses() {
        assert!(parse_targets("999.1.1.1", 100).is_err());
        assert!(parse_targets("not-an-ip", 100).is_err());
        assert!(parse_targets("10.0.0.2-10.0.0.1", 100).is_err());
    }

    #[test]
    fn ipv6_rejected() {
        let err = parse_targets("::1", 100).unwrap_err();
        assert!(err.to_string().contains("IPv6"));
    }

    #[test]
    fn max_targets_limit() {
        assert!(parse_targets("10.0.0.0/16", 100).is_err());
        assert!(parse_targets("192.168.0.0/24", 300).is_ok());
        assert!(parse_targets("10.0.0.1-10.0.0.1", 1).is_ok());
        assert!(parse_targets("10.0.0.1-10.0.0.2", 1).is_err());
    }

    #[test]
    fn risk_analysis() {
        assert_eq!(analyze_target("192.168.1.1", 100).risk, RiskLevel::Low);
        assert_eq!(analyze_target("8.8.8.8", 100).risk, RiskLevel::High);
        assert_eq!(analyze_target("bad input", 100).risk, RiskLevel::High);
    }

    #[test]
    fn mask_conversion() {
        assert_eq!(netmask_to_prefix("255.255.255.0"), Some(24));
        assert_eq!(netmask_to_prefix("255.255.254.0"), Some(23));
        assert_eq!(netmask_to_prefix("255.0.255.0"), None);
    }

    #[test]
    fn cidr_normalization() {
        assert_eq!(to_cidr("192.168.1.5", 24).unwrap(), "192.168.1.0/24");
        assert!(to_cidr("x", 24).is_err());
        assert!(to_cidr("192.168.1.1", 33).is_err());
    }
}
