use crate::error::{AppError, AppResult};
use crate::exporters::{self, ExportFormat};
use crate::models::{AppSettings, Device, ScanHistoryRecord, ScanTemplate};
use crate::scanner::ScanManager;
use crate::storage::Database;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ExportRequest {
    pub devices: Vec<Device>,
    pub format: String,
    pub fields: Vec<String>,
    pub path: String,
}

#[derive(Debug, serde::Serialize)]
pub struct PortPreset {
    pub name: String,
    pub ports: Vec<u16>,
}

// ---------- 网络接口/环境 ----------

#[tauri::command]
pub fn list_interfaces() -> AppResult<Vec<crate::models::NetworkInterfaceInfo>> {
    crate::network::list_interfaces()
}

#[tauri::command]
pub fn is_admin() -> bool {
    crate::network::is_admin()
}

#[tauri::command]
pub fn app_data_dir() -> AppResult<String> {
    Ok(crate::mac_vendor::directories_base()?.to_string_lossy().to_string())
}

/// 读取用户通过文件对话框选择的 IP 列表文本文件（限制 1MB）
#[tauri::command]
pub fn read_target_file(path: String) -> AppResult<String> {
    let meta = std::fs::metadata(&path)?;
    if meta.len() > 1024 * 1024 {
        return Err(AppError::InvalidInput("文件超过 1MB 限制".to_string()));
    }
    let content = std::fs::read_to_string(&path)?;
    Ok(content)
}

// ---------- 目标解析 ----------

#[tauri::command]
pub fn analyze_target(target: String, max_targets: usize) -> crate::feeders::TargetPreview {
    crate::feeders::analyze_target(&target, max_targets)
}

#[tauri::command]
pub fn parse_ports(input: String) -> AppResult<Vec<u16>> {
    crate::ports::parse_ports(&input)
}

#[tauri::command]
pub fn port_presets() -> Vec<PortPreset> {
    crate::ports::PRESETS
        .iter()
        .map(|(name, ports)| PortPreset { name: name.to_string(), ports: ports.to_vec() })
        .collect()
}

// ---------- 扫描控制 ----------

#[tauri::command]
pub async fn scan_start(
    config: crate::models::ScanConfig,
    manager: tauri::State<'_, ScanManager>,
) -> AppResult<String> {
    validate_config(&config)?;
    manager.start(config).await
}

fn validate_config(config: &crate::models::ScanConfig) -> AppResult<()> {
    if config.target.trim().is_empty() {
        return Err(AppError::InvalidInput("扫描目标不能为空".to_string()));
    }
    if config.concurrency == 0 || config.concurrency > 512 {
        return Err(AppError::InvalidInput("并发数必须在 1-512 之间".to_string()));
    }
    if config.timeout_ms < 10 || config.timeout_ms > 60_000 {
        return Err(AppError::InvalidInput("超时必须在 10-60000ms 之间".to_string()));
    }
    if config.max_targets == 0 || config.max_targets > 65_536 {
        return Err(AppError::InvalidInput("目标数量上限必须在 1-65536 之间".to_string()));
    }
    if config.ports.iter().any(|&p| p == 0) {
        return Err(AppError::InvalidInput("端口不能为 0".to_string()));
    }
    if config.scan_ports && config.ports.is_empty() {
        return Err(AppError::InvalidInput("启用端口扫描时必须指定端口".to_string()));
    }
    Ok(())
}

#[tauri::command]
pub async fn scan_pause(id: String, manager: tauri::State<'_, ScanManager>) -> AppResult<()> {
    manager.pause(&id).await
}

#[tauri::command]
pub async fn scan_resume(id: String, manager: tauri::State<'_, ScanManager>) -> AppResult<()> {
    manager.resume(&id).await
}

#[tauri::command]
pub async fn scan_cancel(id: String, manager: tauri::State<'_, ScanManager>) -> AppResult<()> {
    manager.cancel(&id).await
}

#[tauri::command]
pub async fn scan_status(
    id: String,
    manager: tauri::State<'_, ScanManager>,
) -> AppResult<serde_json::Value> {
    Ok(serde_json::json!({
        "summary": manager.get_summary(&id).await?,
        "statistics": manager.get_statistics(&id).await?,
    }))
}

#[tauri::command]
pub async fn scan_devices(
    id: String,
    manager: tauri::State<'_, ScanManager>,
) -> AppResult<Vec<Device>> {
    manager.get_devices(&id).await
}

#[tauri::command]
pub async fn latest_task(manager: tauri::State<'_, ScanManager>) -> AppResult<Option<String>> {
    Ok(manager.latest_id().await)
}

// ---------- 独立端口扫描 ----------

#[tauri::command]
pub async fn scan_ports(
    ip: String,
    ports: Vec<u16>,
    timeout_ms: u64,
    service_detection: bool,
) -> AppResult<Vec<crate::models::PortInfo>> {
    let ip: std::net::Ipv4Addr = ip.parse().map_err(|_| {
        AppError::InvalidInput(format!("无效 IPv4: {ip}"))
    })?;
    if ports.is_empty() || ports.len() > 65_535 {
        return Err(AppError::InvalidInput("端口数量必须在 1-65535 之间".to_string()));
    }
    let timeout = std::time::Duration::from_millis(timeout_ms.clamp(10, 10_000));
    let mut results = Vec::new();
    for &port in &ports {
        let mut info = crate::ports::scan_port(ip, port, timeout).await?;
        if info.state == crate::models::PortState::Open && service_detection {
            info.service = crate::services::detect_service(
                ip,
                port,
                std::time::Duration::from_millis(800),
            )
            .await
            .ok();
        }
        results.push(info);
    }
    Ok(results)
}

// ---------- 设置 ----------

#[tauri::command]
pub fn get_settings(db: tauri::State<'_, Database>) -> AppResult<AppSettings> {
    db.get_settings()
}

#[tauri::command]
pub fn save_settings(settings: AppSettings, db: tauri::State<'_, Database>) -> AppResult<()> {
    db.save_settings(&settings)
}

// ---------- 历史 ----------

#[tauri::command]
pub fn list_history(
    limit: usize,
    db: tauri::State<'_, Database>,
) -> AppResult<Vec<ScanHistoryRecord>> {
    db.list_history(limit.clamp(1, 1000))
}

#[tauri::command]
pub fn get_history(id: String, db: tauri::State<'_, Database>) -> AppResult<Option<ScanHistoryRecord>> {
    db.get_history(&id)
}

#[tauri::command]
pub fn history_devices(id: String, db: tauri::State<'_, Database>) -> AppResult<Vec<Device>> {
    db.history_devices(&id)
}

#[tauri::command]
pub fn delete_history(id: String, db: tauri::State<'_, Database>) -> AppResult<()> {
    db.delete_history(&id)
}

#[tauri::command]
pub fn compare_history(
    a: String,
    b: String,
    db: tauri::State<'_, Database>,
) -> AppResult<crate::models::ScanDiff> {
    db.compare_history(&a, &b)
}

#[tauri::command]
pub fn save_scan_history(
    record: ScanHistoryRecord,
    devices: Vec<Device>,
    db: tauri::State<'_, Database>,
) -> AppResult<()> {
    db.save_scan(&record, &devices)
}

// ---------- 收藏/备注/模板 ----------

#[tauri::command]
pub fn set_favorite(
    ip: String,
    mac: Option<String>,
    hostname: Option<String>,
    favorite: bool,
    db: tauri::State<'_, Database>,
) -> AppResult<()> {
    db.set_favorite(&ip, mac.as_deref(), hostname.as_deref(), favorite)
}

#[tauri::command]
pub fn list_favorites(db: tauri::State<'_, Database>) -> AppResult<Vec<String>> {
    db.list_favorites()
}

#[tauri::command]
pub fn set_note(ip: String, note: String, db: tauri::State<'_, Database>) -> AppResult<()> {
    if note.chars().count() > 2000 {
        return Err(AppError::InvalidInput("备注长度不能超过 2000 字符".to_string()));
    }
    db.set_note(&ip, &note)
}

#[tauri::command]
pub fn get_note(ip: String, db: tauri::State<'_, Database>) -> AppResult<Option<String>> {
    db.get_note(&ip)
}

#[tauri::command]
pub fn save_template(template: ScanTemplate, db: tauri::State<'_, Database>) -> AppResult<()> {
    db.save_template(&template)
}

#[tauri::command]
pub fn list_templates(db: tauri::State<'_, Database>) -> AppResult<Vec<ScanTemplate>> {
    db.list_templates()
}

#[tauri::command]
pub fn delete_template(id: String, db: tauri::State<'_, Database>) -> AppResult<()> {
    db.delete_template(&id)
}

// ---------- OUI / 导出 ----------

#[tauri::command]
pub fn import_oui(path: String) -> AppResult<usize> {
    crate::mac_vendor::import_oui_csv(&path)
}

#[tauri::command]
pub fn export_devices(request: ExportRequest) -> AppResult<()> {
    let format = ExportFormat::from_str(&request.format)?;
    if request.devices.len() > 100_000 {
        return Err(AppError::InvalidInput("单次导出设备数超过 100000".to_string()));
    }
    exporters::export(
        &request.devices,
        format,
        &request.fields,
        std::path::Path::new(&request.path),
    )
}

#[tauri::command]
pub fn export_fields() -> Vec<serde_json::Value> {
    exporters::EXPORT_FIELDS
        .iter()
        .map(|(key, label)| serde_json::json!({ "key": key, "label": label }))
        .collect()
}
