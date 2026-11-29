/** 异环（塔吉多接口）共享类型：主进程与渲染进程共用，均为编译期类型 */

/** 登录凭证（token 明文只在主进程内存/加密存储中存在，不传给渲染进程） */
export interface TajiduoCredential {
  uid: string
  accessToken: string
  refreshToken: string
  deviceId: string
  roleId: string
  roleName: string
  protocol: 'v1' | 'v2'
  obtainedAt: number
  loginVariant?: string
}

/** 进行中的短信授权会话（手机号只在内存流转） */
export interface AuthSession {
  phone: string
  deviceId: string
  createdAt: number
}

/** 发给界面的会话摘要（不含手机号/设备号） */
export interface AuthSessionInfo {
  sessionId: string
  phoneMask: string
  cooldownSec: number
  expiresIn: number
}

/** 账号摘要（不含任何 token） */
export interface AccountSummary {
  id: string
  phoneMask: string
  uid: string
  roleId: string
  roleName: string
  protocol: 'v1' | 'v2'
  obtainedAt: number
  remark: string
}

export interface NormalizedDraw {
  itemId: string
  name: string
  nameSource: 'api' | 'none'
  draws: number
  cumulative: number
  ts: number
  time: string
  luckyType: unknown
  pityMax: number
  pityPct: number | null
  nearPity: boolean
}

export interface NormalizedItem {
  itemId: string
  name: string
  nameSource: 'api' | 'none'
  times: number
  totalDraws: number
  maxDraws: number
  minDraws: number
  avgDraws: number
  lastTs: number
  lastTime: string
  firstTs: number
  firstTime: string
}

export interface NormalizedPool {
  tab: string
  drawCount: number
  rareCount: number
  average: number
  pityMax: number
  detailCount: number
  drawSum: number
  drawConsistent: boolean
  coverage: number
  items: NormalizedItem[]
  details: NormalizedDraw[]
  /** 本地历史中比本次服务端明细多出的条数（滚动期外的历史） */
  historicalOnlyCount?: number
}

export interface NormalizedGacha {
  roleId: string
  roleName: string
  level: number
  luckTitle: string
  totalDraw: number
  totalRare: number
  totalDetail: number
  pools: NormalizedPool[]
  fetchedAt: number
}

/** 异环抽卡明细行（对应 YhGachaRecords 表） */
export interface YhRecordRow {
  drawKey: string
  roleId: string
  tab: string
  itemId: string
  name: string
  nameSource: 'api' | 'none'
  draws: number
  cumulative: number
  ts: number
  time: string
  luckyType: number | null
  pityMax: number
  pityPct: number | null
  nearPity: boolean
  updatedAt: number
}

/** 异环记录管理筛选条件 */
export interface YhRecordQuery {
  roleId?: string
  tab?: string
  keyword?: string
  sortBy?: 'time' | 'draws' | 'cumulative' | 'name'
  sortOrder?: 'asc' | 'desc'
  page?: number
  pageSize?: number
}

/** 异环记录分页 + 汇总 */
export interface YhPagedResult {
  items: YhRecordRow[]
  total: number
  page: number
  pageSize: number
  summary: {
    total: number
    totalDraws: number
    pools: number
    latestTime: string | null
  }
}
