//! services/constants.rs —— 对应 Go services/constants.go。

use std::collections::HashMap;
use std::sync::LazyLock;

pub const DATA_FOLDER: &str = "GachaTool";

/** 网络接口 */
pub const GACHA_API_URL: &str = "https://gmserver-api.aki-game2.com/gacha/record/query";
pub const KURO_EVENT_API: &str = "https://api.kurobbs.com/forum/companyEvent/findEventList";
pub const KURO_BANNER_API: &str = "https://api.kurobbs.com/forum/getBannerList";
pub const GITHUB_API: &str = "https://api.github.com/repos/yuanhaodong/WaveTools/releases/latest";

/** 抽卡链接（与原项目一致的前缀；链接由日志解析产生） */
#[allow(dead_code)]
pub const GACHA_URL_PREFIX: &str = "https://aki-gm-resources.aki-game.com/aki/gacha/index.html#/record?";

/** 默认游戏日志相对路径 */
pub const CLIENT_LOG_RELATIVE: &str = "Client/Saved/Logs/Client.log";
pub const GAME_EXE_NAME: &str = "Wuthering Waves.exe";

/** 欧非分析常量 */
pub const LUCK_AVERAGE: f64 = 62.5;
pub const LUCK_INDEX_DIVISOR: f64 = 35.0;
pub const LUCK_STD_DEV: f64 = 12.0;

/** 主题值：0=跟随系统 1=浅色 2=深色 */
pub const THEME_SYSTEM: i64 = 0;
pub const THEME_LIGHT: i64 = 1;
pub const THEME_DARK: i64 = 2;

/** 数据库最多保留备份份数 */
pub const MAX_DB_BACKUPS: usize = 30;

/// 卡池保底
pub const PITY_FIVE: i64 = 80;
pub const PITY_FOUR: i64 = 10;

/** 常驻五星名单，用于"歪"判定 */
pub const STANDARD_FIVE_STAR_NAMES: [&str; 5] = ["维里奈", "安可", "卡卡罗", "凌阳", "鉴心"];

/** 七类卡池配置 */
pub fn card_pools() -> Vec<CardPoolCfg> {
    vec![
        CardPoolCfg { card_pool_id: 1, card_pool_type: "角色活动唤取".into(), five_star_pity: Some(PITY_FIVE), four_star_pity: Some(PITY_FOUR), is_pity_enable: true },
        CardPoolCfg { card_pool_id: 2, card_pool_type: "武器活动唤取".into(), five_star_pity: Some(PITY_FIVE), four_star_pity: Some(PITY_FOUR), is_pity_enable: true },
        CardPoolCfg { card_pool_id: 3, card_pool_type: "角色常驻唤取".into(), five_star_pity: Some(PITY_FIVE), four_star_pity: Some(PITY_FOUR), is_pity_enable: true },
        CardPoolCfg { card_pool_id: 4, card_pool_type: "武器常驻唤取".into(), five_star_pity: Some(PITY_FIVE), four_star_pity: Some(PITY_FOUR), is_pity_enable: true },
        CardPoolCfg { card_pool_id: 5, card_pool_type: "新手唤取".into(), five_star_pity: None, four_star_pity: None, is_pity_enable: false },
        CardPoolCfg { card_pool_id: 6, card_pool_type: "新手自选唤取".into(), five_star_pity: None, four_star_pity: None, is_pity_enable: false },
        CardPoolCfg { card_pool_id: 7, card_pool_type: "新手自选唤取（感恩定向唤取）".into(), five_star_pity: None, four_star_pity: None, is_pity_enable: false },
    ]
}

/// 内部使用的卡池配置（不经 JSON 序列化，避免 Option<i64> 序列化歧义）
#[derive(Debug, Clone)]
pub struct CardPoolCfg {
    pub card_pool_id: i64,
    pub card_pool_type: &'static str,
    pub five_star_pity: Option<i64>,
    pub four_star_pity: Option<i64>,
    pub is_pity_enable: bool,
}

// ---------------- 塔吉多（异环）接口配置 ----------------

pub const TAJIDUO_BBS: &str = "https://bbs-api.tajiduo.com";
pub const TAJIDUO_LAOHU: &str = "https://user.laohu.com";
pub const TAJIDUO_GAME_ID: &str = "1289";
pub const TAJIDUO_APP_VERSION: &str = "1.2.8";
pub const TAJIDUO_LEGACY_VERSION: &str = "1.2.5";
pub const TAJIDUO_APP_ID_LAOHU: &str = "10550";
pub const TAJIDUO_APP_ID_UC: &str = "10551";
pub const TAJIDUO_SECRET: &str = "89155cc4e8634ec5b1b6364013b23e3e";
pub const TAJIDUO_CLOUD_SECRET: &str = "f1b7f11fc3774f898e387368cce4da04";
pub const TAJIDUO_DS_SECRET: &str = "pUds3dfMkl";
pub const TAJIDUO_USER_AGENT: &str = "okhttp/4.12.0";
pub const TAJIDUO_DEVICE_MODEL: &str = "LGE-AN10";
pub const TAJIDUO_SDK_VERSION: &str = "4.129.0";
pub const TAJIDUO_DEVICE_SYS: &str = "12";
pub const TAJIDUO_BID: &str = "com.pwrd.htassistant";
pub const TAJIDUO_CHANNEL_ID: &str = "1";
pub const TAJIDUO_AREA_CODE_ID: &str = "1";
pub const TAJIDUO_RENEW_AFTER_SEC: i64 = 14400;
pub const TAJIDUO_SESSION_TTL_MS: i64 = 10 * 60 * 1000;
pub const TAJIDUO_RESEND_COOLDOWN_MS: i64 = 60 * 1000;

pub fn tajiduo_endpoint(key: &str) -> &'static str {
    match key {
        "sendCaptcha" => "/m/newApi/sendPhoneCaptchaWithOutLogin",
        "checkCaptcha" => "/m/newApi/checkPhoneCaptchaWithOutLogin",
        "smsLogin" => "/openApi/sms/new/login",
        "ucLoginV1" => "/usercenter/api/login",
        "ucLoginV2" => "/usercenter/api/loginV2",
        "refreshV1" => "/usercenter/api/refreshToken",
        "getGameRoles" => "/usercenter/api/v2/getGameRoles",
        "gacha" => "/apihub/awapi/yh/gacha",
        "characters" => "/apihub/awapi/yh/characters",
        _ => "",
    }
}

/** 应用默认配置 */
pub fn default_config() -> crate::services::types::AppConfig {
    crate::services::types::AppConfig {
        config_auto_check_update: "0".into(),
        config_day_night: "2".into(),
        config_game_path: "Null".into(),
        config_update_service: "2".into(),
        config_first_run: "1".into(),
        config_first_run_status: "0".into(),
        config_console_mode: "0".into(),
        config_terminal_mode: "0".into(),
        config_admin_mode: "0".into(),
        config_minimize_to_tray: "1".into(),
        config_start_on_login: "0".into(),
        config_animations: "1".into(),
        config_background_enabled: "1".into(),
        ..Default::default()
    }
}

/** 欧非分级文案（与原 TIER_COMMENTS 一致） */
pub static TIER_COMMENTS: LazyLock<HashMap<&'static str, Vec<&'static str>>> = LazyLock::new(|| {
    HashMap::from([
        ("大欧皇", vec!["这运气建议直接去买彩票", "策划看了都想连夜改概率", "欧皇本皇,失敬失敬"]),
        ("欧皇", vec!["欧洲血统纯正,盖章认证", "保底?那是什么,能吃吗", "金光闪闪的一页"]),
        ("小欧", vec!["略微偏欧,低调低调", "运气小好,稳中带欧"]),
        ("常人", vec!["概率面前,人人平等", "平平无奇的抽卡小天才", "不好不坏,稳得一批"]),
        ("小非", vec!["稍微有点非,下一发一定出", "欧气正在充值中,请稍候"]),
        ("非酋", vec!["非洲大草原向你敞开", "保底才是唯一的依靠"]),
        ("大非酋", vec!["这就是命(拍肩)", "建议找欧皇朋友代抽", "非洲大酋长,闪亮登场"]),
    ])
});

/** 记录管理页可排序键 */
pub fn valid_sort_by(s: &str) -> &'static str {
    match s {
        "qualityLevel" => "qualityLevel",
        "cardPoolId" => "cardPoolId",
        "name" => "name",
        _ => "time",
    }
}

pub fn clamp_i64(v: i64, lo: i64, hi: i64) -> i64 {
    v.max(lo).min(hi)
}

/** 当前毫秒时间戳（与 Go 版 API 对齐保留） */
#[allow(dead_code)]
pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}
