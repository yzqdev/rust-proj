//! services/hub.rs —— 对应 Go services/hub.go。
//! services 层不 import Tauri；UI 在启动时通过 set_hub 安装回调。

use crate::services::types::{NotificationPayload, ProgressPayload, WaitPayload};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{LazyLock, OnceLock};

pub struct Hub {
    pub notify: Box<dyn Fn(NotificationPayload) + Send + Sync>,
    pub wait: Box<dyn Fn(WaitPayload) + Send + Sync>,
    pub progress: Box<dyn Fn(ProgressPayload) + Send + Sync>,
    pub log_line: Box<dyn Fn(&str, &str, &str) + Send + Sync>,
    pub theme_changed: Box<dyn Fn(&str) + Send + Sync>,
    pub system_notify: Box<dyn Fn(&str, &str) -> bool + Send + Sync>,
    pub open_url: Box<dyn Fn(&str) + Send + Sync>,
    pub open_path: Box<dyn Fn(&str) + Send + Sync>,
    pub quit: Box<dyn Fn() + Send + Sync>,
}

impl Default for Hub {
    fn default() -> Self {
        Hub {
            notify: Box::new(|_| {}),
            wait: Box::new(|_| {}),
            progress: Box::new(|_| {}),
            log_line: Box::new(|_, _, _| {}),
            theme_changed: Box::new(|_| {}),
            system_notify: Box::new(|_, _| false),
            open_url: Box::new(|_| {}),
            open_path: Box::new(|_| {}),
            quit: Box::new(|| {}),
        }
    }
}

static HUB: OnceLock<Hub> = OnceLock::new();

/// 空实现兜底（未 set_hub 时，保证 services 可独立使用）
static NULL_HUB: LazyLock<Hub> = LazyLock::new(Hub::default);

/// UI 框架启动时调用：整体替换回调集。仅首次生效。
pub fn set_hub(h: Hub) {
    let _ = HUB.set(h);
}

fn hub() -> &'static Hub {
    HUB.get().unwrap_or(&NULL_HUB)
}

static NOTIFY_COUNTER: AtomicI64 = AtomicI64::new(0);

/** 推送应用内通知 */
pub fn notify(mut p: NotificationPayload) {
    let n = NOTIFY_COUNTER.fetch_add(1, Ordering::SeqCst) + 1;
    if p.id.is_empty() {
        p.id = format!("n-{n}");
    }
    (hub().notify)(p);
}

/** 显示/隐藏全局等待遮罩 */
pub fn wait(p: WaitPayload) {
    (hub().wait)(p);
}

/** 报告长任务进度 */
pub fn progress(p: ProgressPayload) {
    (hub().progress)(p);
}

/** 把一行日志实时推给 UI */
pub fn log_line(level: &str, message: &str, stamp: &str) {
    (hub().log_line)(level, message, stamp);
}

/** 通知 UI 主题已切换 */
pub fn theme_changed(theme: &str) {
    (hub().theme_changed)(theme);
}

/** 发送系统级通知（原版为 no-op，恒返回 true） */
pub fn system_notify(title: &str, body: &str) -> bool {
    (hub().system_notify)(title, body)
}

/** 用外部浏览器/系统方式打开 URL（含 ms-settings:） */
pub fn open_url(url: &str) {
    (hub().open_url)(url);
}

/** 打开本地文件或目录 */
pub fn open_path(path: &str) {
    (hub().open_path)(path);
}

/** 请求退出应用 */
pub fn quit() {
    (hub().quit)();
}
