import type { CardPool } from '../types/gacha'

/** GachaTool 独立数据根目录（与原 WaveTools 的 Brant/WaveTools 完全分离） */
export const DATA_FOLDER = 'GachaTool'

/** 网络接口 */
export const GACHA_API_URL = 'https://gmserver-api.aki-game2.com/gacha/record/query'
export const KURO_EVENT_API = 'https://api.kurobbs.com/forum/companyEvent/findEventList'
export const KURO_BANNER_API = 'https://api.kurobbs.com/forum/getBannerList'
export const KURO_LAUNCHER_API = 'https://api.kurobbs.com/launcher/game/getConfigList'
export const GITHUB_API = 'https://api.github.com/repos/yuanhaodong/WaveTools/releases/latest'
export const KURO_LAUNCHER_MANIFEST = 'https://prod-cn-alicdn-gamestarter.kurogame.com/pcstarter/prod/starter/10003_Y8xXrXk65DqFHEDgApn3cpK5lfczpFx5/G152/index.json'
export const KURO_DOWNLOAD_BASE = 'https://pcdownload-wangsu.aki-game.com/'
export const LAUNCHER_ICON_URL = 'https://pcdownload-huoshan.aki-game.com/launcher/clientUpload/q9ewofc2wqr0ruavp5.png'
export const BACKGROUND_VIDEO_URL = 'https://pcdownload-huoshan.aki-game.com/launcher/clientUpload/tx80hu9wo1xgj446qg.mp4'

/** 抽卡链接正则（与原项目一致） */
export const GACHA_URL_PATTERN = /https:\/\/aki-gm-resources\.aki-game\.com\/aki\/gacha\/index\.html#\/record\?.*?(?="|\})/g

/** 默认游戏日志相对路径（从游戏可执行文件所在目录推导） */
export const CLIENT_LOG_RELATIVE = 'Client/Saved/Logs/Client.log'
export const GAME_EXE_NAME = 'Wuthering Waves.exe'

/** 七类卡池配置（原样迁移自 WaveTools/Model/GachaPool.cs） */
export const CARD_POOLS: readonly CardPool[] = [
  { cardPoolId: 1, cardPoolType: '角色活动唤取', fiveStarPity: 80, fourStarPity: 10, isPityEnable: true },
  { cardPoolId: 2, cardPoolType: '武器活动唤取', fiveStarPity: 80, fourStarPity: 10, isPityEnable: true },
  { cardPoolId: 3, cardPoolType: '角色常驻唤取', fiveStarPity: 80, fourStarPity: 10, isPityEnable: true },
  { cardPoolId: 4, cardPoolType: '武器常驻唤取', fiveStarPity: 80, fourStarPity: 10, isPityEnable: true },
  { cardPoolId: 5, cardPoolType: '新手唤取', fiveStarPity: null, fourStarPity: null, isPityEnable: false },
  { cardPoolId: 6, cardPoolType: '新手自选唤取', fiveStarPity: null, fourStarPity: null, isPityEnable: false },
  { cardPoolId: 7, cardPoolType: '新手自选唤取（感恩定向唤取）', fiveStarPity: null, fourStarPity: null, isPityEnable: false },
] as const

/** 常驻五星名单，用于"歪"判定（原样迁移自 GachaConstant.cs） */
export const STANDARD_FIVE_STAR_NAMES: readonly string[] = ['维里奈', '安可', '卡卡罗', '凌阳', '鉴心']

/** 欧非分析常量（原样迁移自 GachaPanelViewModel.cs） */
export const LUCK_AVERAGE = 62.5
export const LUCK_INDEX_DIVISOR = 35
export const LUCK_STD_DEV = 12

/** 主题值：与原配置 Config_DayNight 保持一致 0=跟随系统 1=浅色 2=深色 */
export const THEME_SYSTEM = 0
export const THEME_LIGHT = 1
export const THEME_DARK = 2

/** 下载渠道：2=JSG-DS，0=GitHub */
export const UPDATE_SERVICE_JSG = 2
export const UPDATE_SERVICE_GITHUB = 0

/** IPC 通道前缀，防止与其他通道冲突 */
export const IPC_PREFIX = 'gachatool:'
