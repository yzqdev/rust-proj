use crate::pinger::PingResult;
use std::net::Ipv4Addr;
use std::sync::OnceLock;
use std::sync::RwLock;
use std::time::Instant;

type MacCache = RwLock<std::collections::HashMap<Ipv4Addr, String>>;
static ARP_CACHE: OnceLock<MacCache> = OnceLock::new();

fn cache() -> &'static MacCache {
    ARP_CACHE.get_or_init(|| RwLock::new(std::collections::HashMap::new()))
}

pub fn refresh_neighbor_cache() -> Result<usize, String> {
    let entries = read_neighbor_table()?;
    let mut guard = cache().write().map_err(|e| e.to_string())?;
    guard.clear();
    guard.extend(entries.iter().cloned());
    Ok(entries.len())
}

pub fn lookup_mac(ip: &Ipv4Addr) -> Option<String> {
    cache().read().ok()?.get(ip).cloned()
}

pub async fn probe_arp(ip: Ipv4Addr) -> Result<PingResult, String> {
    let started = Instant::now();
    let method = if let Some(mac) = lookup_mac(&ip) {
        format!("arp-neighbor:{mac}")
    } else {
        "arp-neighbor".to_string()
    };
    Ok(PingResult {
        up: lookup_mac(&ip).is_some(),
        response_time_ms: started.elapsed().as_secs_f64() * 1000.0,
        ttl: None,
        method,
    })
}

#[cfg(windows)]
fn read_neighbor_table() -> Result<Vec<(Ipv4Addr, String)>, String> {
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::NetworkManagement::IpHelper::{GetIpNetTable2, MIB_IPNET_TABLE2};
    use windows::Win32::Networking::WinSock::AF_UNSPEC;

    unsafe {
        let mut table: *mut MIB_IPNET_TABLE2 = std::ptr::null_mut();
        let code = GetIpNetTable2(AF_UNSPEC, &mut table);
        if code != ERROR_SUCCESS || table.is_null() {
            return Err(format!("GetIpNetTable2 失败: {code:?}"));
        }
        let count = (*table).NumEntries as usize;
        let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), count);
        let mut result = Vec::new();
        for row in rows {
            if row.Address.si_family == windows::Win32::Networking::WinSock::AF_INET
                && row.PhysicalAddressLength >= 6
                && row.PhysicalAddressLength <= 32
            {
                let octets = row.Address.Ipv4.sin_addr.S_un.S_addr.to_ne_bytes();
                let mac = &row.PhysicalAddress[..row.PhysicalAddressLength as usize];
                result.push((Ipv4Addr::from(octets), format_mac(mac)));
            }
        }
        windows::Win32::NetworkManagement::IpHelper::FreeMibTable(table as *const std::ffi::c_void);
        Ok(result)
    }
}

#[cfg(not(windows))]
fn read_neighbor_table() -> Result<Vec<(Ipv4Addr, String)>, String> {
    let text = std::fs::read_to_string("/proc/net/arp").map_err(|e| e.to_string())?;
    let mut result = Vec::new();
    for line in text.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() >= 4 && cols[3] != "00:00:00:00:00:00" {
            if let Ok(ip) = cols[0].parse::<Ipv4Addr>() {
                result.push((ip, cols[3].to_uppercase()));
            }
        }
    }
    Ok(result)
}

fn format_mac(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(":")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_format() {
        assert_eq!(format_mac(&[0x00, 0x1A, 0x2B, 0x3C, 0x4D, 0x5E]), "00:1A:2B:3C:4D:5E");
    }

    #[tokio::test]
    async fn arp_probe_no_panic() {
        refresh_neighbor_cache().ok();
        let _ = probe_arp(Ipv4Addr::LOCALHOST).await.unwrap();
    }
}
