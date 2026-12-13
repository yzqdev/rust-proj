use std::sync::OnceLock;

use tracing_subscriber::EnvFilter;

static INIT: OnceLock<()> = OnceLock::new();

pub fn init_logging() {
    INIT.get_or_init(|| {
        let dir = crate::services::filesystem::app_data_dir()
            .map(|p| p.join("logs"))
            .unwrap_or_else(|_| std::path::PathBuf::from("logs"));
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("starward-tauri.log");
        let file_appender = tracing_appender::rolling::never(&dir, file.file_name().unwrap());
        let _ = tracing_subscriber::fmt()
            .with_env_filter(EnvFilter::from_default_env())
            .with_writer(file_appender)
            .try_init();
    });
}
