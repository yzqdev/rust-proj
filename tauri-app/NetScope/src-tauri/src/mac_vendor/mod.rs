use crate::error::{AppError, AppResult};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;

static VENDORS: OnceLock<HashMap<String, String>> = OnceLock::new();

/// 内置常用 OUI 前缀。仅作为离线基线，完整数据库从外部 CSV 加载。
const BUILTIN_OUI: &[(&str, &str)] = &[
    ("00:1A:2B", "Apple, Inc."),
    ("00:1B:63", "Apple, Inc."),
    ("00:23:12", "Apple, Inc."),
    ("3C:22:FB", "Apple, Inc."),
    ("A4:83:E7", "Apple, Inc."),
    ("F0:18:98", "Apple, Inc."),
    ("B8:27:EB", "Raspberry Pi Foundation"),
    ("DC:A6:32", "Raspberry Pi Foundation"),
    ("E4:5F:01", "Raspberry Pi Foundation"),
    ("00:1B:21", "Intel Corporation"),
    ("00:15:00", "Cisco Systems, Inc."),
    ("00:1E:58", "Cisco Systems, Inc."),
    ("00:25:9E", "Cisco Systems, Inc."),
    ("00:0C:29", "VMware, Inc."),
    ("00:1C:14", "Dell Inc."),
    ("00:14:22", "Dell Inc."),
    ("00:19:B9", "Dell Inc."),
    ("3C:D9:2B", "Hewlett Packard"),
    ("00:1E:67", "Hewlett Packard"),
    ("00:26:B9", "Hewlett Packard"),
    ("00:1D:7E", "Samsung Electronics Co., Ltd."),
    ("E8:50:8B", "Samsung Electronics Co., Ltd."),
    ("00:1E:90", "Huawei Technologies Co., Ltd."),
    ("00:22:A1", "Huawei Technologies Co., Ltd."),
    ("AC:DE:48", "Huawei Technologies Co., Ltd."),
    ("00:1F:3A", "ASUSTek Computer Inc."),
    ("00:26:18", "ASUS"),
    ("00:1A:4B", "Microsoft Corporation"),
    ("00:15:5D", "Microsoft Corporation"),
    ("00:0D:3A", "D-Link Corporation"),
    ("00:1D:7D", "TP-LINK Technologies Co., Ltd."),
    ("14:CC:20", "TP-LINK Technologies Co., Ltd."),
    ("00:1A:07", "TP-LINK Technologies Co., Ltd."),
    ("00:11:32", "Synology Inc."),
    ("90:09:D0", "Synology Inc."),
    ("00:50:56", "VMware, Inc."),
    ("02:42:AC", "Docker Container"),
    ("52:54:00", "QEMU Virtual NIC"),
    ("08:00:27", "Oracle VirtualBox"),
    ("00:1A:2A", "Juniper Networks, Inc."),
    ("00:12:17", "NETGEAR, Inc."),
    ("00:1B:2F", "Belkin International Inc."),
    ("00:1C:DF", "Lexmark International, Inc."),
    ("00:17:31", "Lite-On Technology Corp."),
    ("00:23:54", "Lite-On Technology Corp."),
    ("00:09:8A", "Siemens AG"),
    ("00:0E:8C", "Siemens AG"),
    ("00:04:4B", "NVIDIA Corporation"),
    ("00:18:4D", "Broadcom Corporation"),
    ("00:10:18", "Broadcom Corporation"),
    ("00:12:3F", "Broadcom Corporation"),
    ("00:15:C5", "Intel Corporation"),
    ("00:16:EA", "Intel Corporation"),
    ("00:13:02", "Intel Corporation"),
    ("00:18:DE", "Intel Corporation"),
    ("A0:36:9F", "Intel Corporation"),
    ("00:1B:78", "AzureWave Technology Inc."),
    ("00:24:D7", "AzureWave Technology Inc."),
    ("00:21:6A", "Intel Corporation"),
    ("00:19:D1", "Intel Corporation"),
    ("00:13:20", "Cisco Systems, Inc."),
    ("00:14:4F", "Cisco Systems, Inc."),
    ("00:17:0C", "Cisco Systems, Inc."),
    ("00:1B:0C", "Cisco Systems, Inc."),
    ("00:0F:34", "Cisco Systems, Inc."),
    ("00:14:F1", "Cisco Systems, Inc."),
    ("00:1A:1E", "Cisco Systems, Inc."),
    ("00:1B:D5", "Dell Inc."),
    ("00:18:8B", "Sony Corporation"),
    ("00:19:C6", "Sharp Corporation"),
    ("00:1E:8F", "Toshiba Corporation"),
    ("00:1F:16", "Nokia Corporation"),
    ("00:21:E8", "Nokia Corporation"),
];

fn vendors() -> &'static HashMap<String, String> {
    VENDORS.get_or_init(|| {
        let mut map: HashMap<String, String> = BUILTIN_OUI
            .iter()
            .map(|(p, v)| (normalize_prefix(p), (*v).to_string()))
            .collect();
        if let Ok(path) = oui_path() {
            if let Ok(text) = std::fs::read_to_string(path) {
                for line in text.lines() {
                    let line = line.trim();
                    if line.is_empty() || line.starts_with('#') {
                        continue;
                    }
                    // IEEE OUI 文本格式: "00-1A-2B   Vendor Name" 或 CSV "00:1A:2B,Vendor"
                    let mut parts = line.splitn(2, |c: char| c == ',' || c.is_whitespace());
                    let prefix = parts.next().unwrap_or("");
                    let name = parts.next().unwrap_or("").trim().trim_matches(',').trim();
                    if name.is_empty() || prefix.len() < 7 {
                        continue;
                    }
                    map.insert(normalize_prefix(prefix), name.to_string());
                }
            }
        }
        map
    })
}

fn oui_path() -> AppResult<PathBuf> {
    let base = directories_base()?;
    Ok(base.join("data").join("oui.csv"))
}

pub fn directories_base() -> AppResult<PathBuf> {
    let appdata = std::env::var("APPDATA")
        .or_else(|_| std::env::var("XDG_DATA_HOME"))
        .map_err(|_| AppError::Io(std::io::Error::other("无法定位数据目录")))?;
    Ok(PathBuf::from(appdata).join("NetScope"))
}

fn normalize_prefix(s: &str) -> String {
    let hex: String = s.chars().filter(|c| c.is_ascii_hexdigit()).collect::<String>().to_uppercase();
    hex.chars().take(6).collect()
}

pub fn normalize_mac(mac: &str) -> String {
    let hex: String = mac.chars().filter(|c| c.is_ascii_hexdigit()).collect::<String>().to_uppercase();
    if hex.len() != 12 {
        return mac.trim().to_uppercase();
    }
    hex.chars()
        .collect::<Vec<_>>()
        .chunks(2)
        .map(|c| c.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join(":")
}

pub fn lookup_vendor(mac: &str) -> Option<String> {
    let prefix: String = mac
        .chars()
        .filter(|c| c.is_ascii_hexdigit())
        .take(6)
        .collect::<String>()
        .to_uppercase();
    vendors().get(&prefix).cloned()
}

pub fn import_oui_csv(path: &str) -> AppResult<usize> {
    let text = std::fs::read_to_string(path)?;
    let target = oui_path()?;
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    // 过滤掉明显的非 OUI 行，保留原始格式供后续解析
    let mut count = 0;
    let mut out = String::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let first = trimmed.split(|c: char| c == ',' || c.is_whitespace()).next().unwrap_or("");
        let hex: String = first.chars().filter(|c| c.is_ascii_hexdigit()).collect();
        if hex.len() >= 6 {
            out.push_str(trimmed);
            out.push('\n');
            count += 1;
        }
    }
    std::fs::write(&target, out)?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_mac_formats() {
        assert_eq!(normalize_mac("00-1a-2b-3c-4d-5e"), "00:1A:2B:3C:4D:5E");
        assert_eq!(normalize_mac("001a2b3c4d5e"), "00:1A:2B:3C:4D:5E");
        assert_eq!(normalize_mac("invalid"), "INVALID");
    }

    #[test]
    fn lookup_known_vendor() {
        assert_eq!(lookup_vendor("00:1A:2B:11:22:33").as_deref(), Some("Apple, Inc."));
        assert_eq!(lookup_vendor("not-a-mac"), None);
    }

    #[test]
    fn unknown_prefix_returns_none() {
        assert_eq!(lookup_vendor("FF:FF:FF:00:00:00"), None);
    }
}
