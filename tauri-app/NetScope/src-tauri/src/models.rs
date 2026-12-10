use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::IpAddr;
use uuid::Uuid;

// ---------- 通用状态 ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ProbeStatus {
    /// 已通过真实响应确认
    Confirmed,
    /// 探测失败，原因未知（超时/无响应），不能推断为关闭
    Unknown,
    #[default]
    Unsupported,
}

// ---------- 网络接口 ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInterfaceInfo {
    pub name: String,
    pub description: String,
    pub mac: Option<String>,
    pub ipv4: Vec<String>,
    pub ipv6: Vec<String>,
    pub netmask: Option<String>,
    pub gateway: Option<String>,
    pub dns_servers: Vec<String>,
    pub kind: InterfaceKind,
    pub oper_status: InterfaceOperStatus,
    pub speed_mbps: Option<u64>,
    pub cidr: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InterfaceKind {
    Physical,
    Virtual,
    Vpn,
    Loopback,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InterfaceOperStatus {
    Up,
    Down,
    Unknown,
}

// ---------- 主机与端口 ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum HostStatus {
    Up,
    Down,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PortState {
    Open,
    Closed,
    /// TCP Connect 无法准确判定；仅在明确收到 ICMP 不可达等信号时使用
    Filtered,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceInfo {
    pub name: String,
    pub version: Option<String>,
    pub banner: Option<String>,
    pub confidence: f32,
    pub method: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortInfo {
    pub port: u16,
    pub protocol: String,
    pub state: PortState,
    pub service: Option<ServiceInfo>,
    pub response_time_ms: Option<f64>,
    pub checked_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub id: String,
    pub ip: String,
    pub mac: Option<String>,
    pub mac_vendor: Option<String>,
    pub hostname: Option<String>,
    pub status: HostStatus,
    pub response_time_ms: Option<f64>,
    pub ttl: Option<u8>,
    pub ports: Vec<PortInfo>,
    pub os_guess: Option<String>,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub favorite: bool,
    pub note: Option<String>,
    #[serde(default)]
    pub probe: ProbeStatus,
    #[serde(default)]
    pub detection_methods: Vec<String>,
}

impl Device {
    pub fn new(ip: IpAddr) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            ip: ip.to_string(),
            mac: None,
            mac_vendor: None,
            hostname: None,
            status: HostStatus::Unknown,
            response_time_ms: None,
            ttl: None,
            ports: Vec::new(),
            os_guess: None,
            first_seen: now,
            last_seen: now,
            favorite: false,
            note: None,
            probe: ProbeStatus::Unsupported,
            detection_methods: Vec::new(),
        }
    }
}

// ---------- 扫描配置与统计 ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanConfig {
    pub name: String,
    pub target: String,
    pub method: ProbeMethod,
    pub timeout_ms: u64,
    pub concurrency: usize,
    pub resolve_hostname: bool,
    pub resolve_mac: bool,
    pub scan_ports: bool,
    pub ports: Vec<u16>,
    pub service_detection: bool,
    pub rate_limit_ms: u64,
    pub max_targets: usize,
    /// 用户确认过高风险/大范围扫描
    #[serde(default)]
    pub risk_acknowledged: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ProbeMethod {
    #[default]
    Icmp,
    Tcp,
    Arp,
    Udp,
    Combined,
}

impl Default for ScanConfig {
    fn default() -> Self {
        Self {
            name: String::new(),
            target: String::new(),
            method: ProbeMethod::Icmp,
            timeout_ms: 800,
            concurrency: 64,
            resolve_hostname: true,
            resolve_mac: true,
            scan_ports: false,
            ports: Vec::new(),
            service_detection: false,
            rate_limit_ms: 0,
            max_targets: 65536,
            risk_acknowledged: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ScanState {
    Running,
    Paused,
    Completed,
    Cancelled,
    #[default]
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanStatistics {
    pub total: usize,
    pub completed: usize,
    pub up: usize,
    pub down: usize,
    pub open_ports: usize,
    pub elapsed_ms: u64,
    pub hosts_per_second: f64,
}

impl Default for ScanStatistics {
    fn default() -> Self {
        Self {
            total: 0,
            completed: 0,
            up: 0,
            down: 0,
            open_ports: 0,
            elapsed_ms: 0,
            hosts_per_second: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanSummary {
    pub id: String,
    pub name: String,
    pub target: String,
    pub state: ScanState,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub duration_ms: u64,
    pub total_hosts: usize,
    pub online_hosts: usize,
    pub open_ports: usize,
    pub config_json: String,
    pub error: Option<String>,
}

// ---------- 事件 ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostDiscoveredEvent {
    pub task_id: String,
    pub devices: Vec<Device>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanStateEvent {
    pub task_id: String,
    pub state: ScanState,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatisticsEvent {
    pub task_id: String,
    pub statistics: ScanStatistics,
}

// ---------- 历史与对比 ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanHistoryRecord {
    pub id: String,
    pub name: String,
    pub target: String,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub duration_ms: u64,
    pub total_hosts: usize,
    pub online_hosts: usize,
    pub open_ports: usize,
    pub config_json: String,
    pub devices_json: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanDiff {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub changed: Vec<DeviceChange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceChange {
    pub ip: String,
    pub changes: HashMap<String, FieldChange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldChange {
    pub old: Option<String>,
    pub new: Option<String>,
}

// ---------- 应用设置 ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: String,
    pub language: String,
    pub default_timeout_ms: u64,
    pub default_concurrency: usize,
    pub default_ports: Vec<u16>,
    pub default_method: ProbeMethod,
    pub resolve_hostname: bool,
    pub resolve_mac: bool,
    pub service_detection: bool,
    pub scan_ports: bool,
    pub large_scan_threshold: usize,
    pub public_range_warning: bool,
    pub auto_save_history: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "system".to_string(),
            language: "zh-CN".to_string(),
            default_timeout_ms: 800,
            default_concurrency: 64,
            default_ports: vec![21, 22, 25, 53, 80, 110, 139, 143, 443, 445, 3306, 3389, 5432, 6379, 8080, 8443, 27017],
            default_method: ProbeMethod::Icmp,
            resolve_hostname: true,
            resolve_mac: true,
            service_detection: false,
            scan_ports: false,
            large_scan_threshold: 1024,
            public_range_warning: true,
            auto_save_history: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanTemplate {
    pub id: String,
    pub name: String,
    pub description: String,
    pub config: ScanConfig,
    pub created_at: String,
}
