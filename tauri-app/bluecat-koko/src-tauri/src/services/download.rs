use crate::models::DownloadProgress;
use crate::services::{AppState, DESKTOP_UA, MOBILE_UA};
use futures_util::StreamExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter};
use tokio::io::AsyncWriteExt;

pub const PROGRESS_EVENT: &str = "download-progress";

/// 流式下载到本地文件，并向前端推送进度事件。
pub async fn download(
    app: &AppHandle,
    state: &AppState,
    url: &str,
    save_path: &str,
    file_name: &str,
    platform: &str,
) -> Result<String, String> {
    if save_path.trim().is_empty() {
        return Err("请先在设置中配置下载目录".into());
    }
    let directory = Path::new(save_path);
    std::fs::create_dir_all(directory).map_err(|e| format!("创建下载目录失败: {e}"))?;

    let target = directory.join(file_name);
    if target.exists() {
        return Err("文件已存在".into());
    }

    state.cancel.store(false, Ordering::SeqCst);

    // 抖音 CDN 只接受桌面端 UA，快手沿用移动端 UA；抖音依赖解析阶段种下的 ttwid Cookie。
    let user_agent = if platform == "douyin" {
        DESKTOP_UA
    } else {
        MOBILE_UA
    };

    let response = state
        .http
        .get(url)
        .header(reqwest::header::USER_AGENT, user_agent)
        .send()
        .await
        .map_err(|e| format!("发起下载请求失败: {e}"))?;

    if !response.status().is_success() {
        return Err(format!("下载地址返回状态码 {}", response.status()));
    }

    let total = response.content_length().unwrap_or(0);
    let mut file = tokio::fs::File::create(&target)
        .await
        .map_err(|e| format!("创建文件失败: {e}"))?;

    let mut downloaded: u64 = 0;
    let mut last_emitted: u64 = 0;
    let mut stream = response.bytes_stream();

    while let Some(chunk) = stream.next().await {
        if state.cancel.load(Ordering::SeqCst) {
            drop(file);
            let _ = tokio::fs::remove_file(&target).await;
            return Err("下载已取消".into());
        }

        let chunk = chunk.map_err(|e| format!("下载中断: {e}"))?;
        file.write_all(&chunk)
            .await
            .map_err(|e| format!("写入文件失败: {e}"))?;
        downloaded += chunk.len() as u64;

        // 按总大小 1%（且至少 256KB）节流，避免高频事件压垮前端渲染。
        let step = if total > 0 {
            (total / 100).max(256 * 1024)
        } else {
            512 * 1024
        };
        if downloaded - last_emitted >= step {
            last_emitted = downloaded;
            let percent = if total > 0 {
                downloaded as f64 / total as f64 * 100.0
            } else {
                0.0
            };
            let _ = app.emit(
                PROGRESS_EVENT,
                DownloadProgress {
                    downloaded,
                    total,
                    percent,
                },
            );
        }
    }

    file.flush().await.map_err(|e| format!("刷新文件失败: {e}"))?;
    drop(file);

    let _ = app.emit(
        PROGRESS_EVENT,
        DownloadProgress {
            downloaded,
            total: total.max(downloaded),
            percent: 100.0,
        },
    );

    let full: PathBuf = target;
    Ok(full.to_string_lossy().to_string())
}
