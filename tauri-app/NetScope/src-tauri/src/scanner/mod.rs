use crate::error::{AppError, AppResult};
use crate::models::{
    Device, HostDiscoveredEvent, HostStatus, ProbeStatus, ScanConfig,
    ScanState, ScanStateEvent, ScanStatistics, ScanSummary, StatisticsEvent,
};
use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::Emitter;
use tokio::sync::{Mutex, Notify, RwLock, Semaphore};
use tokio::task::JoinHandle;
use uuid::Uuid;

/// 扫描任务控制器，前端只通过 Tauri 命令与其交互。
pub struct ScanTask {
    pub id: String,
    pub config: ScanConfig,
    pub state: Arc<RwLock<ScanState>>,
    pub summary: Arc<RwLock<ScanSummary>>,
    pub devices: Arc<RwLock<HashMap<String, Device>>>,
    pub statistics: Arc<RwLock<ScanStatistics>>,
    pub cancelled: Arc<AtomicBool>,
    pub paused: Arc<AtomicBool>,
    pub pause_notify: Arc<Notify>,
    handle: Mutex<Option<JoinHandle<()>>>,
}

#[derive(Clone)]
pub struct ScanManager {
    tasks: Arc<RwLock<HashMap<String, Arc<ScanTask>>>>,
    last_id: Arc<RwLock<Option<String>>>,
    app_handle: tauri::AppHandle,
}

impl ScanManager {
    pub fn new(app_handle: tauri::AppHandle) -> Self {
        Self {
            tasks: Arc::new(RwLock::new(HashMap::new())),
            last_id: Arc::new(RwLock::new(None)),
            app_handle,
        }
    }

    pub async fn start(&self, config: ScanConfig) -> AppResult<String> {
        let targets = crate::feeders::parse_targets(&config.target, config.max_targets)?;
        if !config.risk_acknowledged {
            let analysis = crate::feeders::analyze_target(&config.target, config.max_targets);
            if analysis.risk == crate::feeders::RiskLevel::High {
                return Err(AppError::InvalidInput(
                    "目标包含公网地址或无法解析，需在前端确认风险后重试".to_string(),
                ));
            }
        }

        let id = Uuid::new_v4().to_string();
        let now = chrono::Utc::now();
        let total = targets.len();
        let state = Arc::new(RwLock::new(ScanState::Running));
        let summary = Arc::new(RwLock::new(ScanSummary {
            id: id.clone(),
            name: config.name.clone(),
            target: config.target.clone(),
            state: ScanState::Running,
            started_at: now,
            finished_at: None,
            duration_ms: 0,
            total_hosts: total,
            online_hosts: 0,
            open_ports: 0,
            config_json: serde_json::to_string(&config)?,
            error: None,
        }));
        let devices = Arc::new(RwLock::new(HashMap::new()));
        let statistics = Arc::new(RwLock::new(ScanStatistics {
            total,
            ..Default::default()
        }));

        // 启动前刷新一次 ARP 邻居表（不逐 IP 查询）
        let _ = crate::arp::refresh_neighbor_cache();

        let task = Arc::new(ScanTask {
            id: id.clone(),
            config: config.clone(),
            state: state.clone(),
            summary: summary.clone(),
            devices: devices.clone(),
            statistics: statistics.clone(),
            cancelled: Arc::new(AtomicBool::new(false)),
            paused: Arc::new(AtomicBool::new(false)),
            pause_notify: Arc::new(Notify::new()),
            handle: Mutex::new(None),
        });

        let task_for_spawn = task.clone();
        let app = self.app_handle.clone();
        let handle = tokio::spawn(async move {
            run_scan(task_for_spawn, targets, app).await;
        });
        *task.handle.lock().await = Some(handle);

        self.tasks.write().await.insert(id.clone(), task);
        *self.last_id.write().await = Some(id.clone());
        let _ = self.app_handle.emit(
            "scan:started",
            ScanStateEvent {
                task_id: id.clone(),
                state: ScanState::Running,
                message: Some(format!("开始扫描 {total} 个目标")),
            },
        );
        Ok(id)
    }

    pub async fn get(&self, id: &str) -> AppResult<Arc<ScanTask>> {
        self.tasks
            .read()
            .await
            .get(id)
            .cloned()
            .ok_or_else(|| AppError::TaskNotFound(id.to_string()))
    }

    pub async fn pause(&self, id: &str) -> AppResult<()> {
        let task = self.get(id).await?;
        if *task.state.read().await != ScanState::Running {
            return Err(AppError::Scan("只有运行中的任务可以暂停".to_string()));
        }
        task.paused.store(true, Ordering::SeqCst);
        *task.state.write().await = ScanState::Paused;
        self.emit_state(&task, ScanState::Paused, Some("扫描已暂停"));
        Ok(())
    }

    pub async fn resume(&self, id: &str) -> AppResult<()> {
        let task = self.get(id).await?;
        if *task.state.read().await != ScanState::Paused {
            return Err(AppError::Scan("只有暂停的任务可以继续".to_string()));
        }
        task.paused.store(false, Ordering::SeqCst);
        *task.state.write().await = ScanState::Running;
        task.pause_notify.notify_waiters();
        self.emit_state(&task, ScanState::Running, Some("扫描已继续"));
        Ok(())
    }

    pub async fn cancel(&self, id: &str) -> AppResult<()> {
        let task = self.get(id).await?;
        let current = *task.state.read().await;
        if matches!(current, ScanState::Completed | ScanState::Cancelled | ScanState::Failed) {
            return Ok(());
        }
        task.cancelled.store(true, Ordering::SeqCst);
        task.paused.store(false, Ordering::SeqCst);
        task.pause_notify.notify_waiters();
        *task.state.write().await = ScanState::Cancelled;
        if let Some(handle) = task.handle.lock().await.take() {
            handle.abort();
        }
        self.finalize(&task, ScanState::Cancelled).await?;
        self.emit_state(&task, ScanState::Cancelled, Some("扫描已取消"));
        Ok(())
    }

    pub async fn get_devices(&self, id: &str) -> AppResult<Vec<Device>> {
        let task = self.get(id).await?;
        let map = task.devices.read().await;
        let mut list: Vec<Device> = map.values().cloned().collect();
        list.sort_by_key(|d| ip_to_u32(&d.ip));
        Ok(list)
    }

    pub async fn get_statistics(&self, id: &str) -> AppResult<ScanStatistics> {
        Ok(self.get(id).await?.statistics.read().await.clone())
    }

    pub async fn get_summary(&self, id: &str) -> AppResult<ScanSummary> {
        Ok(self.get(id).await?.summary.read().await.clone())
    }

    pub async fn latest_id(&self) -> Option<String> {
        self.last_id.read().await.clone()
    }

    fn emit_state(&self, task: &ScanTask, state: ScanState, message: Option<&str>) {
        let _ = self.app_handle.emit(
            match state {
                ScanState::Paused => "scan:paused",
                ScanState::Running => "scan:resumed",
                ScanState::Completed => "scan:completed",
                ScanState::Cancelled => "scan:cancelled",
                ScanState::Failed => "scan:error",
            },
            ScanStateEvent {
                task_id: task.id.clone(),
                state,
                message: message.map(|s| s.to_string()),
            },
        );
    }

    async fn finalize(&self, task: &ScanTask, state: ScanState) -> AppResult<()> {
        let started = task.summary.read().await.started_at;
        let mut summary = task.summary.write().await;
        summary.state = state;
        summary.finished_at = Some(chrono::Utc::now());
        summary.duration_ms = (chrono::Utc::now() - started).num_milliseconds().max(0) as u64;
        summary.online_hosts = task.statistics.read().await.up;
        summary.open_ports = task.statistics.read().await.open_ports;
        Ok(())
    }
}

fn ip_to_u32(ip: &str) -> u32 {
    ip.parse::<std::net::Ipv4Addr>()
        .map(u32::from)
        .unwrap_or(0)
}

async fn run_scan(task: Arc<ScanTask>, targets: Vec<Ipv4Addr>, app: tauri::AppHandle) {
    let started = Instant::now();
    let semaphore = Arc::new(Semaphore::new(task.config.concurrency.max(1).min(512)));
    let completed = Arc::new(AtomicUsize::new(0));
    let batch = Arc::new(Mutex::new(Vec::<Device>::new()));
    let batch_app = app.clone();
    let batch_task_id = task.id.clone();
    let batch_flush = {
        let batch = batch.clone();
        let cancelled = task.cancelled.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_millis(160)).await;
                if cancelled.load(Ordering::SeqCst) {
                    break;
                }
                let mut guard = batch.lock().await;
                if guard.is_empty() {
                    continue;
                }
                let devices = std::mem::take(&mut *guard);
                let _ = batch_app.emit(
                    "scan:host-discovered",
                    HostDiscoveredEvent { task_id: batch_task_id.clone(), devices },
                );
            }
        })
    };

    let timeout = Duration::from_millis(task.config.timeout_ms.max(10));
    let mut targets_iter = targets.into_iter();

    let mut total_dispatched = 0usize;
    loop {
        // 有界并发：先等待信号量，再生成任务
        let permit = match semaphore.clone().acquire_owned().await {
            Ok(p) => p,
            Err(_) => break,
        };
        let Some(ip) = targets_iter.next() else { break };
        total_dispatched += 1;

        if task.cancelled.load(Ordering::SeqCst) {
            break;
        }
        while task.paused.load(Ordering::SeqCst) && !task.cancelled.load(Ordering::SeqCst) {
            task.pause_notify.notified().await;
        }
        if task.cancelled.load(Ordering::SeqCst) {
            break;
        }

        let task_clone = task.clone();
        let completed_clone = completed.clone();
        let batch_clone = batch.clone();
        let app_clone = app.clone();
        let rate_delay = Duration::from_millis(task.config.rate_limit_ms);

        tokio::spawn(async move {
            let _permit = permit;
            if rate_delay.as_millis() > 0 {
                tokio::time::sleep(rate_delay).await;
            }
            let device = scan_single(&task_clone, ip, timeout).await;

            let n = completed_clone.fetch_add(1, Ordering::SeqCst) + 1;
            let mut stats = task_clone.statistics.write().await;
            stats.completed = n;
            if device.status == HostStatus::Up {
                stats.up += 1;
            } else {
                stats.down += 1;
            }
            stats.open_ports += device.ports.len();
            let elapsed = started.elapsed().as_millis() as u64;
            stats.elapsed_ms = elapsed;
            stats.hosts_per_second = if elapsed > 0 { n as f64 / (elapsed as f64 / 1000.0) } else { 0.0 };
            let stats_snapshot = stats.clone();
            drop(stats);

            task_clone.devices.write().await.insert(device.id.clone(), device.clone());
            batch_clone.lock().await.push(device);

            // 每完成 16 台推送一次统计，避免 UI 过载
            if n % 16 == 0 {
                let _ = app_clone.emit(
                    "scan:statistics",
                    StatisticsEvent { task_id: task_clone.id.clone(), statistics: stats_snapshot },
                );
            }
        });
    }

    // 等待所有已生成任务完成
    while completed.load(Ordering::SeqCst) < total_dispatched
        && !task.cancelled.load(Ordering::SeqCst)
    {
        tokio::time::sleep(Duration::from_millis(30)).await;
    }

    batch_flush.abort();
    {
        let remaining = std::mem::take(&mut *batch.lock().await);
        if !remaining.is_empty() {
            let _ = app.emit(
                "scan:host-discovered",
                HostDiscoveredEvent { task_id: task.id.clone(), devices: remaining },
            );
        }
    }

    if task.cancelled.load(Ordering::SeqCst) {
        return;
    }

    let mut summary = task.summary.write().await;
    summary.state = ScanState::Completed;
    summary.finished_at = Some(chrono::Utc::now());
    summary.duration_ms = started.elapsed().as_millis() as u64;
    summary.online_hosts = task.statistics.read().await.up;
    summary.open_ports = task.statistics.read().await.open_ports;
    drop(summary);
    *task.state.write().await = ScanState::Completed;

    let _ = app.emit(
        "scan:completed",
        StatisticsEvent {
            task_id: task.id.clone(),
            statistics: task.statistics.read().await.clone(),
        },
    );
}

async fn scan_single(task: &ScanTask, ip: Ipv4Addr, timeout: Duration) -> Device {
    let mut device = Device::new(std::net::IpAddr::V4(ip));

    let probe_result = crate::pinger::probe(
        ip,
        task.config.method,
        timeout,
        task.config.ports.first().copied().unwrap_or(80),
    )
    .await;

    match probe_result {
        Ok(r) => {
            device.status = if r.up { HostStatus::Up } else { HostStatus::Down };
            device.response_time_ms = Some(r.response_time_ms);
            device.ttl = r.ttl;
            device.detection_methods.push(r.method.clone());
            device.probe = ProbeStatus::Confirmed;
        }
        Err(e) => {
            device.status = HostStatus::Unknown;
            device.probe = ProbeStatus::Unknown;
            device.detection_methods.push(format!("error: {e}"));
        }
    }

    if device.status == HostStatus::Up {
        if task.config.resolve_mac {
            if let Some(mac) = crate::arp::lookup_mac(&ip) {
                device.mac = Some(crate::mac_vendor::normalize_mac(&mac));
                device.mac_vendor = crate::mac_vendor::lookup_vendor(device.mac.as_deref().unwrap_or(""));
            }
        }
        if task.config.resolve_hostname {
            device.hostname = crate::discovery::resolve_hostname(ip, Duration::from_millis(600)).await;
        }
        if task.config.scan_ports && !task.config.ports.is_empty() {
            let mut ports = Vec::new();
            // 端口扫描复用有界并发：同一 IP 上顺序扫描，避免二次爆炸
            for &port in &task.config.ports {
                if task.cancelled.load(Ordering::SeqCst) {
                    break;
                }
                if let Ok(mut info) = crate::ports::scan_port(ip, port, timeout).await {
                    if info.state == crate::models::PortState::Open && task.config.service_detection {
                        info.service = crate::services::detect_service(ip, port, Duration::from_millis(700))
                            .await
                            .ok();
                    }
                    ports.push(info);
                }
            }
            device.ports = ports;
            device.os_guess = crate::discovery::guess_os(device.ttl, &device.ports);
        }
    }
    device.last_seen = chrono::Utc::now();
    device
}

