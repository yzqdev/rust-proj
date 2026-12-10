use crate::error::{AppError, AppResult};
use crate::feeders::netmask_to_prefix;
use crate::models::{InterfaceKind, InterfaceOperStatus, NetworkInterfaceInfo};
use std::net::IpAddr;

pub fn list_interfaces() -> AppResult<Vec<NetworkInterfaceInfo>> {
    #[cfg(windows)]
    { windows_impl::list_interfaces() }
    #[cfg(not(windows))]
    { non_windows::list_interfaces() }
}

pub fn is_admin() -> bool {
    #[cfg(windows)]
    { windows_impl::is_admin() }
    #[cfg(not(windows))]
    { false }
}

fn kind_from_name(name: &str, desc: &str) -> InterfaceKind {
    let text = format!("{name} {desc}").to_lowercase();
    if text.contains("loopback") || name.eq_ignore_ascii_case("lo") {
        InterfaceKind::Loopback
    } else if text.contains("vpn") || text.contains("tap") || text.contains("wsl")
        || text.contains("hyper-v") || text.contains("virtualbox") || text.contains("vmware") {
        InterfaceKind::Vpn
    } else if text.contains("virtual") || (text.contains("adapter") && text.contains("wan miniport")) {
        InterfaceKind::Virtual
    } else if text.contains("ethernet") || text.contains("wi-fi") || text.contains("wireless") {
        InterfaceKind::Physical
    } else {
        InterfaceKind::Unknown
    }
}

fn prefix_v4(prefix: u8) -> Option<String> {
    if prefix > 32 { return None; }
    let mask = if prefix == 0 { 0 } else { u32::MAX << (32 - prefix) };
    Some(std::net::Ipv4Addr::from(mask).to_string())
}

#[cfg(windows)]
mod windows_impl {
    use super::*;
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::NetworkManagement::IpHelper::{
        GetAdaptersAddresses, IP_ADAPTER_ADDRESSES_LH, GAA_FLAG_INCLUDE_GATEWAYS,
    };
    use windows::Win32::Networking::WinSock::{
        AF_INET, AF_INET6, AF_UNSPEC, SOCKADDR, SOCKADDR_IN, SOCKADDR_IN6,
    };

    pub(super) fn is_admin() -> bool {
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
        use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
        unsafe {
            let mut token = HANDLE::default();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
                return false;
            }
            let mut elevation = TOKEN_ELEVATION::default();
            let mut len = 0u32;
            let ok = GetTokenInformation(
                token,
                TokenElevation,
                Some(&mut elevation as *mut _ as *mut std::ffi::c_void),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut len,
            ).is_ok();
            let _ = windows::Win32::Foundation::CloseHandle(token);
            ok && elevation.TokenIsElevated != 0
        }
    }

    unsafe fn sockaddr_to_string(addr: *const SOCKADDR) -> Option<String> {
        if addr.is_null() { return None; }
        // SAFETY: 调用方保证 addr 指向有效的 SOCKADDR 结构
        unsafe {
            match (*addr).sa_family {
                fam if fam.0 == AF_INET.0 => {
                    let sin = &*(addr as *const SOCKADDR_IN);
                    Some(IpAddr::V4(std::net::Ipv4Addr::from(sin.sin_addr.S_un.S_addr.to_ne_bytes())).to_string())
                }
                fam if fam.0 == AF_INET6.0 => {
                    let sin6 = &*(addr as *const SOCKADDR_IN6);
                    Some(IpAddr::V6(std::net::Ipv6Addr::from(sin6.sin6_addr.u.Byte)).to_string())
                }
                _ => None,
            }
        }
    }

    pub(super) fn list_interfaces() -> AppResult<Vec<NetworkInterfaceInfo>> {
        unsafe {
            let mut size = 0u32;
            let _ = GetAdaptersAddresses(
                AF_UNSPEC.0 as u32,
                GAA_FLAG_INCLUDE_GATEWAYS,
                None,
                None,
                &mut size,
            );
            let mut buf = vec![0u8; size as usize];
            let code = GetAdaptersAddresses(
                AF_UNSPEC.0 as u32,
                GAA_FLAG_INCLUDE_GATEWAYS,
                None,
                Some(buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH),
                &mut size,
            );
            if code != ERROR_SUCCESS.0 {
                return Err(AppError::Network(format!("GetAdaptersAddresses 失败: {code:?}")));
            }

            let mut cur = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
            let mut result = Vec::new();
            while !cur.is_null() {
                let adapter = &*cur;
                let name = adapter.AdapterName.to_string().unwrap_or_default();
                let desc = adapter.Description.to_string().unwrap_or_default();
                let mut ipv4 = Vec::new();
                let mut ipv6 = Vec::new();
                let mut netmask = None;

                let mut ua = adapter.FirstUnicastAddress;
                while !ua.is_null() {
                    let u = &*ua;
                    if let Some(ip) = sockaddr_to_string(u.Address.lpSockaddr) {
                        if let Ok(parsed) = ip.parse::<IpAddr>() {
                            if parsed.is_ipv4() {
                                if let Some(mask) = prefix_v4(u.OnLinkPrefixLength) {
                                    netmask = Some(mask);
                                }
                                ipv4.push(ip);
                            } else {
                                ipv6.push(ip);
                            }
                        }
                    }
                    ua = u.Next;
                }

                let mut gateway = None;
                let mut gw = adapter.FirstGatewayAddress;
                while !gw.is_null() {
                    let g = &*gw;
                    if let Some(ip) = sockaddr_to_string(g.Address.lpSockaddr) {
                        if ip.parse::<IpAddr>().is_ok_and(|x| x.is_ipv4()) {
                            gateway = Some(ip);
                            break;
                        }
                    }
                    gw = g.Next;
                }

                let mut dns_servers = Vec::new();
                let mut dns = adapter.FirstDnsServerAddress;
                while !dns.is_null() {
                    let d = &*dns;
                    if let Some(ip) = sockaddr_to_string(d.Address.lpSockaddr) {
                        dns_servers.push(ip);
                    }
                    dns = d.Next;
                }

                let mac = if adapter.PhysicalAddressLength == 6 {
                    let b = &adapter.PhysicalAddress[..6];
                    Some(b.iter().map(|x| format!("{x:02X}")).collect::<Vec<_>>().join(":"))
                } else { None };

                let cidr = match (ipv4.first(), netmask.as_deref()) {
                    (Some(ip), Some(mask)) => netmask_to_prefix(mask)
                        .and_then(|p| crate::feeders::to_cidr(ip, p).ok()),
                    _ => None,
                };
                let oper = match adapter.OperStatus.0 {
                    1 => InterfaceOperStatus::Up,
                    2 => InterfaceOperStatus::Down,
                    _ => InterfaceOperStatus::Unknown,
                };

                result.push(NetworkInterfaceInfo {
                    name: name.clone(),
                    description: desc.clone(),
                    mac,
                    ipv4,
                    ipv6,
                    netmask,
                    gateway,
                    dns_servers,
                    kind: kind_from_name(&name, &desc),
                    oper_status: oper,
                    speed_mbps: (adapter.ReceiveLinkSpeed != u64::MAX)
                        .then_some(adapter.ReceiveLinkSpeed / 1_000_000),
                    cidr,
                });
                cur = adapter.Next;
            }
            Ok(result)
        }
    }
}

#[cfg(not(windows))]
mod non_windows {
    use super::*;
    pub(super) fn list_interfaces() -> AppResult<Vec<NetworkInterfaceInfo>> {
        let mut result = Vec::new();
        let pairs = local_ip_address::list_afinet_netifas()
            .map_err(|e| AppError::Network(format!("获取接口失败: {e}")))?;
        for (name, ip) in pairs {
            let is_v4 = ip.is_ipv4();
            result.push(NetworkInterfaceInfo {
                name: name.clone(),
                description: name.clone(),
                mac: None,
                ipv4: if is_v4 { vec![ip.to_string()] } else { vec![] },
                ipv6: if is_v4 { vec![] } else { vec![ip.to_string()] },
                netmask: None,
                gateway: None,
                dns_servers: vec![],
                kind: if name == "lo" { InterfaceKind::Loopback } else { InterfaceKind::Unknown },
                oper_status: InterfaceOperStatus::Up,
                speed_mbps: None,
                cidr: None,
            });
        }
        Ok(result)
    }
}
