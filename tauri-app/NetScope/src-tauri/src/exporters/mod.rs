use crate::error::{AppError, AppResult};
use crate::models::{Device, PortState};
use csv::WriterBuilder;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Csv,
    Json,
    Txt,
    Html,
}

impl ExportFormat {
    pub fn from_str(s: &str) -> AppResult<Self> {
        match s.to_lowercase().as_str() {
            "csv" => Ok(Self::Csv),
            "json" => Ok(Self::Json),
            "txt" => Ok(Self::Txt),
            "html" => Ok(Self::Html),
            _ => Err(AppError::InvalidInput(format!("不支持的导出格式: {s}"))),
        }
    }

    #[allow(dead_code)]
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Json => "json",
            Self::Txt => "txt",
            Self::Html => "html",
        }
    }
}

pub const EXPORT_FIELDS: &[(&str, &str)] = &[
    ("ip", "IP 地址"),
    ("mac", "MAC 地址"),
    ("mac_vendor", "厂商"),
    ("hostname", "主机名"),
    ("status", "状态"),
    ("response_time_ms", "响应时间(ms)"),
    ("ttl", "TTL"),
    ("ports", "开放端口"),
    ("os_guess", "系统线索"),
    ("note", "备注"),
    ("last_seen", "最后发现"),
];

/// 导出字段标识；空集合表示全部字段。
pub fn export(devices: &[Device], format: ExportFormat, fields: &[String], path: &Path) -> AppResult<()> {
    let fields: Vec<String> = if fields.is_empty() {
        EXPORT_FIELDS.iter().map(|(k, _)| k.to_string()).collect()
    } else {
        fields.to_vec()
    };
    let content = match format {
        ExportFormat::Csv => export_csv(devices, &fields)?,
        ExportFormat::Json => serde_json::to_string_pretty(devices)?,
        ExportFormat::Txt => export_txt(devices, &fields),
        ExportFormat::Html => export_html(devices, &fields),
    };
    std::fs::write(path, content)?;
    Ok(())
}

fn field_value(device: &Device, field: &str) -> String {
    match field {
        "ip" => device.ip.clone(),
        "mac" => device.mac.clone().unwrap_or_default(),
        "mac_vendor" => device.mac_vendor.clone().unwrap_or_default(),
        "hostname" => device.hostname.clone().unwrap_or_default(),
        "status" => match device.status {
            crate::models::HostStatus::Up => "online".to_string(),
            crate::models::HostStatus::Down => "offline".to_string(),
            crate::models::HostStatus::Unknown => "unknown".to_string(),
        },
        "response_time_ms" => device.response_time_ms.map(|v| v.to_string()).unwrap_or_default(),
        "ttl" => device.ttl.map(|v| v.to_string()).unwrap_or_default(),
        "ports" => device
            .ports
            .iter()
            .filter(|p| p.state == PortState::Open)
            .map(|p| p.port.to_string())
            .collect::<Vec<_>>()
            .join(";"),
        "os_guess" => device.os_guess.clone().unwrap_or_default(),
        "note" => device.note.clone().unwrap_or_default(),
        "last_seen" => device.last_seen.to_rfc3339(),
        _ => String::new(),
    }
}

fn field_label(field: &str) -> String {
    EXPORT_FIELDS
        .iter()
        .find(|(k, _)| *k == field)
        .map(|(_, l)| l.to_string())
        .unwrap_or_else(|| field.to_string())
}

fn export_csv(devices: &[Device], fields: &[String]) -> AppResult<String> {
    let mut wtr = WriterBuilder::new().from_writer(vec![]);
    wtr.write_record(fields.iter().map(|f| field_label(f)))
        .map_err(|e| AppError::Network(e.to_string()))?;
    for d in devices {
        wtr.write_record(fields.iter().map(|f| field_value(d, f)))
            .map_err(|e| AppError::Network(e.to_string()))?;
    }
    let bytes = wtr.into_inner().map_err(|e| AppError::Network(e.to_string()))?;
    String::from_utf8(bytes).map_err(|e| AppError::Network(e.to_string()))
}

fn export_txt(devices: &[Device], fields: &[String]) -> String {
    let mut out = String::new();
    for d in devices {
        let parts: Vec<String> = fields
            .iter()
            .map(|f| format!("{}: {}", field_label(f), field_value(d, f)))
            .filter(|s| !s.ends_with(": "))
            .collect();
        out.push_str(&parts.join(" | "));
        out.push('\n');
    }
    out
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn export_html(devices: &[Device], fields: &[String]) -> String {
    let mut out = String::from(
        "<!doctype html><html lang=\"zh-CN\"><head><meta charset=\"utf-8\">\
         <title>NetScope 扫描报告</title><style>body{font-family:system-ui,sans-serif;padding:24px;color:#1e293b}\
         table{border-collapse:collapse;width:100%;font-size:13px}th,td{border:1px solid #cbd5e1;padding:6px 10px;text-align:left}\
         th{background:#eff6ff}h1{font-size:20px}</style></head><body><h1>NetScope 扫描报告</h1><table><thead><tr>",
    );
    for f in fields {
        out.push_str(&format!("<th>{}</th>", escape_html(&field_label(f))));
    }
    out.push_str("</tr></thead><tbody>");
    for d in devices {
        out.push_str("<tr>");
        for f in fields {
            out.push_str(&format!("<td>{}</td>", escape_html(&field_value(d, f))));
        }
        out.push_str("</tr>");
    }
    out.push_str("</tbody></table></body></html>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Device> {
        let mut d = Device::new("192.168.1.1".parse().unwrap());
        d.mac = Some("00:1A:2B:3C:4D:5E".to_string());
        d.status = crate::models::HostStatus::Up;
        vec![d]
    }

    #[test]
    fn csv_export_has_header_and_row() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("result.csv");
        export(&sample(), ExportFormat::Csv, &[], &path).unwrap();
        let content = std::fs::read_to_string(path).unwrap();
        assert!(content.contains("IP 地址"));
        assert!(content.contains("192.168.1.1"));
    }

    #[test]
    fn json_export_contains_devices() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("result.json");
        export(&sample(), ExportFormat::Json, &[], &path).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(parsed.as_array().unwrap().len(), 1);
    }

    #[test]
    fn format_extension() {
        assert_eq!(ExportFormat::from_str("CSV").unwrap().extension(), "csv");
        assert!(ExportFormat::from_str("pdf").is_err());
    }
}
