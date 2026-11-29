//! services/types.rs —— 对应 Go services/types.go。
//! JSON 字段名与 Go struct tag 一一对应，保证前端契约不变。

use serde::{Deserialize, Serialize};
use serde_json::Value;

/** 卡池规则（前端由 shared/constants 提供，Rust 版用 CardPoolCfg；保留以对齐 Go API） */
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
pub struct CardPool {
    #[serde(rename = "cardPoolId")]
    pub card_pool_id: i64,
    #[serde(rename = "cardPoolType")]
    pub card_pool_type: String,
    #[serde(rename = "fiveStarPity")]
    pub five_star_pity: Option<i64>,
    #[serde(rename = "fourStarPity")]
    pub four_star_pity: Option<i64>,
    #[serde(rename = "isPityEnable")]
    pub is_pity_enable: bool,
}

/** 与原表结构一一对应的抽卡记录（Go 版 json tag 为小写驼峰） */
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GachaRecordRow {
    pub id: String,
    pub uid: String,
    pub card_pool_id: i64,
    pub card_pool_type: String,
    pub resource_id: i64,
    pub quality_level: i64,
    pub resource_type: String,
    pub name: String,
    pub count: i64,
    pub time: String,
}

/// `records:create` / `records:update` 的入参：前端可能缺字段，全部给默认值。
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GachaRecordRowInput {
    pub id: String,
    pub uid: String,
    pub card_pool_id: i64,
    pub card_pool_type: String,
    pub resource_id: i64,
    pub quality_level: i64,
    pub resource_type: String,
    pub name: String,
    pub count: i64,
    pub time: String,
}

impl From<GachaRecordRowInput> for GachaRecordRow {
    fn from(i: GachaRecordRowInput) -> Self {
        GachaRecordRow {
            id: i.id,
            uid: i.uid,
            card_pool_id: i.card_pool_id,
            card_pool_type: i.card_pool_type,
            resource_id: i.resource_id,
            quality_level: i.quality_level,
            resource_type: i.resource_type,
            name: i.name,
            count: i.count,
            time: i.time,
        }
    }
}

/** 本地 JSON（SourceData）中的单条记录 */
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SourceGachaRecord {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_pool_type: Option<String>,
    pub resource_id: i64,
    pub quality_level: i64,
    pub resource_type: String,
    pub name: String,
    pub count: i64,
    pub time: String,
    pub id: String,
}

/** 本地 JSON 中的卡池分组 */
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SourceRecord {
    pub card_pool_id: i64,
    pub card_pool_type: String,
    pub records: Vec<SourceGachaRecord>,
}

/** 本地 GachaRecords/{uid}.json 结构 */
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SourceData {
    pub info: SourceDataInfo,
    pub list: Vec<SourceRecord>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SourceDataInfo {
    pub uid: String,
}

/** WWGF v0.1b 单条记录 */
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", default)]
pub struct WwgfRecord {
    pub gacha_id: String,
    pub gacha_type: String,
    pub item_id: String,
    pub count: String,
    pub time: String,
    pub name: String,
    pub item_type: String,
    pub rank_type: String,
    pub id: String,
}

/** WWGF v0.1b 完整文件 */
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", default)]
pub struct WwgfData {
    pub info: WwgfInfo,
    pub list: Vec<WwgfRecord>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", default)]
pub struct WwgfInfo {
    pub uid: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_time_zone: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub export_timestamp: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub export_app: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub export_app_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wwgf_version: Option<String>,
}

/** 从日志解析出的抽卡链接信息 */
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GachaUrlEntry {
    pub gacha_link: String,
    pub player_id: String,
    pub gacha_id: String,
    pub card_pool_type: String,
    pub resources_id: String,
    pub server_id: String,
    pub language_code: String,
    pub record_id: String,
}

/** UID 概览 */
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UidSummary {
    pub uid: String,
    pub record_count: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_time: Option<String>,
    #[serde(rename = "linkSaved")]
    pub link_saved: bool,
}

/** 五星详情行 */
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveStarDetail {
    pub name: String,
    pub count: i64,
    pub pity: String,
    pub time: String,
}

/// Go 的 details[0] 是 `FiveStarDetail{Name:"已垫"}` —— pity/time 为空串。
/// 保持默认空串即可。

/** 欧非分析结果 */
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LuckAnalysis {
    pub rating: String,
    #[serde(rename = "luckValue")]
    pub luck_value: i64,
    #[serde(rename = "scoreText")]
    pub score_text: String,
    #[serde(rename = "avgDetailText")]
    pub avg_detail_text: String,
    #[serde(rename = "offRateText")]
    pub off_rate_text: String,
    #[serde(rename = "percentileText")]
    pub percentile_text: String,
    #[serde(rename = "commentText")]
    pub comment_text: String,
}

/** 单卡池统计结果 */
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GachaStatistics {
    pub uid: String,
    #[serde(rename = "cardPoolId")]
    pub card_pool_id: i64,
    #[serde(rename = "cardPoolType")]
    pub card_pool_type: String,
    pub total_count: i64,
    pub five_star_count: i64,
    pub four_star_count: i64,
    pub three_star_count: i64,
    pub estimated_cost: i64,
    pub fail_count: i64,
    pub up_count: i64,
    pub guaranteed_count: i64,
    #[serde(rename = "isCharacterEventPool")]
    pub is_character_event_pool: bool,
    #[serde(rename = "avgFiveStar")]
    pub avg_five_star: Option<f64>,
    #[serde(rename = "avgFourStar")]
    pub avg_four_star: Option<f64>,
    #[serde(rename = "avgUpStar")]
    pub avg_up_star: Option<f64>,
    #[serde(rename = "fiveStarRate")]
    pub five_star_rate: f64,
    #[serde(rename = "fourStarRate")]
    pub four_star_rate: f64,
    #[serde(rename = "sinceLastFiveStar")]
    pub since_last_five_star: i64,
    #[serde(rename = "sinceLastFourStar")]
    pub since_last_four_star: i64,
    #[serde(rename = "maxPityFiveStar")]
    pub max_pity_five_star: i64,
    #[serde(rename = "maxPityFourStar")]
    pub max_pity_four_star: i64,
    #[serde(rename = "latestFiveStarTime")]
    pub latest_five_star_time: Option<String>,
    #[serde(rename = "fiveStarIntervals")]
    pub five_star_intervals: Vec<i64>,
    #[serde(rename = "fourStarIntervals")]
    pub four_star_intervals: Vec<i64>,
    #[serde(rename = "upStarIntervals")]
    pub up_star_intervals: Vec<i64>,
    #[serde(rename = "fiveStarDetails")]
    pub five_star_details: Vec<FiveStarDetail>,
    pub records: Vec<GachaRecordRow>,
    pub luck: LuckAnalysis,
}

/** 记录管理筛选条件 */
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RecordQuery {
    pub uid: Option<String>,
    pub card_pool_id: Option<i64>,
    pub quality_level: Option<i64>,
    pub keyword: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub sort_by: String,
    pub sort_order: String,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

/** 分页结果汇总 */
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordSummary {
    pub total: i64,
    #[serde(rename = "fiveStar")]
    pub five_star: i64,
    #[serde(rename = "fourStar")]
    pub four_star: i64,
    #[serde(rename = "threeStar")]
    pub three_star: i64,
    #[serde(rename = "fiveStarRate")]
    pub five_star_rate: f64,
}

/** 分页结果 */
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PagedGachaResult {
    pub items: Vec<GachaRecordRow>,
    pub total: i64,
    pub page: i64,
    #[serde(rename = "pageSize")]
    pub page_size: i64,
    pub summary: RecordSummary,
}

/** SQL 演示结果 */
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SqlResult {
    pub columns: Vec<String>,
    pub rows: Vec<std::collections::BTreeMap<String, Value>>,
    pub changes: i64,
    #[serde(rename = "elapsedMs")]
    pub elapsed_ms: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/** 应用配置（与原 config.toml 键一一对应） */
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(
        rename = "Config_AutoCheckUpdate",
        alias = "ConfigAutoCheckUpdate",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub config_auto_check_update: String,
    #[serde(rename = "Config_DayNight", alias = "ConfigDayNight", default, skip_serializing_if = "String::is_empty")]
    pub config_day_night: String,
    #[serde(rename = "Config_GamePath", alias = "ConfigGamePath", default, skip_serializing_if = "String::is_empty")]
    pub config_game_path: String,
    #[serde(rename = "Config_UpdateService", alias = "ConfigUpdateService", default, skip_serializing_if = "String::is_empty")]
    pub config_update_service: String,
    #[serde(rename = "Config_FirstRun", alias = "ConfigFirstRun", default, skip_serializing_if = "String::is_empty")]
    pub config_first_run: String,
    #[serde(rename = "Config_FirstRunStatus", alias = "ConfigFirstRunStatus", default, skip_serializing_if = "String::is_empty")]
    pub config_first_run_status: String,
    #[serde(rename = "Config_ConsoleMode", alias = "ConfigConsoleMode", default, skip_serializing_if = "String::is_empty")]
    pub config_console_mode: String,
    #[serde(rename = "Config_TerminalMode", alias = "ConfigTerminalMode", default, skip_serializing_if = "String::is_empty")]
    pub config_terminal_mode: String,
    #[serde(rename = "Config_AdminMode", alias = "ConfigAdminMode", default, skip_serializing_if = "String::is_empty")]
    pub config_admin_mode: String,
    #[serde(rename = "Config_MinimizeToTray", default, skip_serializing_if = "String::is_empty")]
    pub config_minimize_to_tray: String,
    #[serde(rename = "Config_StartOnLogin", default, skip_serializing_if = "String::is_empty")]
    pub config_start_on_login: String,
    #[serde(rename = "Config_Animations", default, skip_serializing_if = "String::is_empty")]
    pub config_animations: String,
    #[serde(rename = "Config_BackgroundEnabled", default, skip_serializing_if = "String::is_empty")]
    pub config_background_enabled: String,
    #[serde(rename = "Config_Keyword", default, skip_serializing_if = "String::is_empty")]
    pub config_keyword: String,
    #[serde(rename = "Config_KuroToken", default, skip_serializing_if = "String::is_empty")]
    pub config_kuro_token: String,
}

/** 首页资讯 */
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HomePost {
    pub content: String,
    #[serde(rename = "jumpUrl")]
    pub jump_url: String,
    pub time: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover_url: Option<String>,
}

/** 首页轮播图 */
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HomeBanner {
    pub title: String,
    #[serde(rename = "coverUrl")]
    pub cover_url: String,
    #[serde(rename = "jumpUrl")]
    pub jump_url: String,
}

/** 日志文件条目 */
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogFileEntry {
    pub date: String,
    #[serde(rename = "fileName")]
    pub file_name: String,
    pub size: i64,
}

/** 更新信息 */
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub notes: String,
    #[serde(rename = "downloadUrl")]
    pub download_url: String,
    #[serde(rename = "publishedAt")]
    pub published_at: String,
}

/** 应用信息（JSON 字段沿用 Electron 版遗留命名） */
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    /// 原 Electron 版字段名 electronVersion；Tauri 版填运行时名
    #[serde(rename = "electronVersion")]
    pub runtime_version: String,
    #[serde(rename = "chromiumVersion")]
    pub engine_version: String,
    #[serde(rename = "nodeVersion")]
    pub language_version: String,
    pub name: String,
    #[serde(rename = "dataPath")]
    pub data_path: String,
    #[serde(rename = "isDev")]
    pub is_dev: bool,
}

/** 全局通知事件 */
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationPayload {
    #[serde(rename = "id", skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub title: String,
    pub message: String,
    #[serde(skip_serializing_if = "is_zero_i64")]
    pub duration: i64,
    #[serde(rename = "actionText", skip_serializing_if = "Option::is_none")]
    pub action_text: Option<String>,
    #[serde(rename = "actionId", skip_serializing_if = "Option::is_none")]
    pub action_id: Option<String>,
}

fn is_zero_i64(v: &i64) -> bool {
    *v == 0
}

/** 等待遮罩事件 */
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WaitPayload {
    pub visible: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percent: Option<f64>,
    #[serde(rename = "cancellable", skip_serializing_if = "std::ops::Not::not")]
    pub cancellable: bool,
    #[serde(rename = "taskId", skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
}

/** 进度事件 */
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressPayload {
    #[serde(rename = "taskId")]
    pub task_id: String,
    pub title: String,
    pub detail: String,
    pub current: i64,
    pub total: i64,
    pub percent: f64,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub completed: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cancelled: bool,
}

/** 日志行事件 */
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEventPayload {
    pub level: String,
    pub message: String,
    pub time: String,
}

/** 数据库完整性检查结果 */
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckResult {
    pub ok: bool,
    pub message: String,
}

/** 数据备份条目 */
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DataBackupEntry {
    pub name: String,
    pub path: String,
    pub size: i64,
    pub time: i64,
}
