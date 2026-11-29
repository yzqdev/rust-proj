/** 卡池规则 */
export interface CardPool {
  cardPoolId: number
  cardPoolType: string
  fiveStarPity: number | null
  fourStarPity: number | null
  isPityEnable: boolean
}

/** 与 WaveTools 表结构一一对应的抽卡记录 */
export interface GachaRecordRow {
  id: string
  uid: string
  cardPoolId: number
  cardPoolType: string
  resourceId: number
  qualityLevel: number
  resourceType: string
  name: string
  count: number
  time: string
}

/** 本地 JSON（SourceData）中的单条记录 */
export interface SourceGachaRecord {
  cardPoolType?: string | null
  resourceId: number
  qualityLevel: number
  resourceType: string
  name: string
  count: number
  time: string
  id: string
}

/** 本地 JSON 中的卡池分组 */
export interface SourceRecord {
  cardPoolId: number
  cardPoolType: string
  records: SourceGachaRecord[]
}

/** 本地 GachaRecords/{uid}.json 结构 */
export interface SourceData {
  info: { uid: string }
  list: SourceRecord[]
}

/** WWGF v0.1b 单条记录 */
export interface WwgfRecord {
  gacha_id: string
  gacha_type: string
  item_id: string
  count: string
  time: string
  name: string
  item_type: string
  rank_type: string
  id: string
}

/** WWGF v0.1b 完整文件 */
export interface WwgfData {
  info: {
    uid: string
    lang?: string
    region_time_zone?: number
    export_timestamp?: number
    export_app?: string
    export_app_version?: string
    wwgf_version?: string
  }
  list: WwgfRecord[]
}

/** 从日志解析出的抽卡链接信息 */
export interface GachaUrlEntry {
  gachaLink: string
  playerId: string
  gachaId: string
  cardPoolType: string
  resourcesId: string
  serverId: string
  languageCode: string
  recordId: string
}

/** UID 概览 */
export interface UidSummary {
  uid: string
  recordCount: number
  latestTime: string | null
  linkSaved: boolean
}

/** 单卡池统计结果 */
export interface GachaStatistics {
  uid: string
  cardPoolId: number
  cardPoolType: string
  totalCount: number
  fiveStarCount: number
  fourStarCount: number
  threeStarCount: number
  estimatedCost: number
  failCount: number
  upCount: number
  guaranteedCount: number
  isCharacterEventPool: boolean
  avgFiveStar: number | null
  avgFourStar: number | null
  avgUpStar: number | null
  fiveStarRate: number
  fourStarRate: number
  sinceLastFiveStar: number
  sinceLastFourStar: number
  maxPityFiveStar: number
  maxPityFourStar: number
  latestFiveStarTime: string | null
  fiveStarIntervals: number[]
  fourStarIntervals: number[]
  upStarIntervals: number[]
  fiveStarDetails: Array<{ name: string; count: number; pity: string; time: string }>
  records: GachaRecordRow[]
  luck: LuckAnalysis
}

/** 欧非分析结果 */
export interface LuckAnalysis {
  rating: string
  luckValue: number
  scoreText: string
  avgDetailText: string
  offRateText: string
  percentileText: string
  commentText: string
}

/** 记录管理筛选条件 */
export interface RecordQuery {
  uid?: string
  cardPoolId?: number
  qualityLevel?: number
  keyword?: string
  startTime?: string
  endTime?: string
  sortBy?: 'time' | 'qualityLevel' | 'cardPoolId' | 'name'
  sortOrder?: 'asc' | 'desc'
  page?: number
  pageSize?: number
}

/** 分页结果 */
export interface PagedResult<T> {
  items: T[]
  total: number
  page: number
  pageSize: number
  summary: {
    total: number
    fiveStar: number
    fourStar: number
    threeStar: number
    fiveStarRate: number
  }
}
