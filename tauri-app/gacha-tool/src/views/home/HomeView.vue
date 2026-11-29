<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { ArrowLeft, ArrowRight, Coin, StarFilled, User } from '@element-plus/icons-vue'
import { invoke } from '../../services/api'
import { useAppStore } from '../../stores/app'
import { useGachaStore } from '../../stores/gacha'
import StatCard from '../../components/common/StatCard.vue'
import { formatInteger } from '../../utils/format'
import type { HomeBanner, HomePost } from '../../shared/types/ipc'

const appStore = useAppStore()
const gachaStore = useGachaStore()
const background = ref<string | null>(null)
const videoSrc = ref('')
const banners = ref<HomeBanner[]>([])
const posts = ref<Record<string, HomePost[]>>({ activity: [], news: [], notice: [] })
const loading = ref(true)
const gamePath = ref(appStore.config?.Config_GamePath ?? 'Null')
const pathMessage = ref('')

// coverflow 轮播状态
const activeBanner = ref(0)
let carouselTimer: number | undefined

const bannerCount = computed(() => banners.value.length)
function bannerIndex(i: number): number {
  // 环形索引，支持负数与越界
  const n = bannerCount.value
  return n ? ((i % n) + n) % n : 0
}
/** 相对当前激活项的偏移：-2..2 显示，超出隐藏 */
function bannerOffset(i: number): number {
  const n = bannerCount.value
  if (!n) return 99
  let d = i - activeBanner.value
  if (d > n / 2) d -= n
  if (d < -n / 2) d += n
  return d
}
function cardStyle(i: number): Record<string, string> {
  const d = bannerOffset(i)
  const abs = Math.abs(d)
  if (abs > 2) return { opacity: '0', pointerEvents: 'none', transform: 'translateX(-50%) scale(0.7)' }
  // 中间居中放大，左右两侧错位、缩小、降低透明度，模拟参考图半露效果
  const x = d === 0 ? 0 : d * 46
  const scale = d === 0 ? 1 : d === 1 || d === -1 ? 0.86 : 0.74
  const z = 10 - abs
  return {
    transform: `translateX(calc(-50% + ${x}%)) scale(${scale})`,
    opacity: d === 0 ? '1' : abs === 1 ? '0.7' : '0.35',
    zIndex: String(z),
  }
}
function goBanner(delta: number): void {
  if (!bannerCount.value) return
  activeBanner.value = bannerIndex(activeBanner.value + delta)
  restartTimer()
}
function selectBanner(i: number): void {
  activeBanner.value = bannerIndex(i)
  restartTimer()
}
function restartTimer(): void {
  if (carouselTimer !== undefined) window.clearInterval(carouselTimer)
  if (bannerCount.value > 1) {
    carouselTimer = window.setInterval(() => {
      activeBanner.value = (activeBanner.value + 1) % bannerCount.value
    }, 5000)
  }
}

onMounted(async () => {
  loading.value = true
  try {
    const [bg, vid, bannerList, activity, news, notice] = await Promise.all([
      invoke('home:getBackground', {}),
      invoke('home:getVideo'),
      invoke('home:getBanners', {}),
      invoke('home:getPosts', { category: 'activity' }),
      invoke('home:getPosts', { category: 'news' }),
      invoke('home:getPosts', { category: 'notice' }),
    ])
    background.value = bg
    videoSrc.value = vid.src
    banners.value = bannerList
    activeBanner.value = 0
    restartTimer()
    posts.value = { activity, news, notice }
    await gachaStore.refreshAll()
  } finally {
    loading.value = false
  }
})

onUnmounted(() => {
  if (carouselTimer !== undefined) window.clearInterval(carouselTimer)
})

async function selectGamePath(): Promise<void> {
  const selected = await invoke('home:selectGamePath')
  if (!selected) return
  const check = await invoke('home:checkGamePath', { path: selected })
  pathMessage.value = check.message
  if (check.valid) {
    await appStore.setConfig('Config_GamePath', selected)
    gamePath.value = selected
  }
}

async function openLink(url: string): Promise<void> {
  if (!url) return
  await invoke('app:openExternal', { url })
}
</script>

<template>
  <div class="page-container relative space-y-5">
    <div v-if="background" class="pointer-events-none fixed inset-0 -z-10 bg-cover bg-center opacity-20" :style="{ backgroundImage: `url(${background})` }"></div>
    <div v-if="videoSrc" class="pointer-events-none fixed inset-0 -z-10 overflow-hidden opacity-10">
      <video :src="videoSrc" autoplay loop muted playsinline class="h-full w-full object-cover"></video>
    </div>

    <div class="app-card overflow-hidden">
      <div v-if="banners.length" class="cf-viewport">
        <div class="cf-stage">
          <div
            v-for="(banner, i) in banners"
            :key="banner.coverUrl + i"
            class="cf-card"
            :class="{ 'is-center': bannerOffset(i) === 0 }"
            :style="cardStyle(i)"
            @click="bannerOffset(i) === 0 ? openLink(banner.jumpUrl) : selectBanner(i)"
          >
            <div class="cf-cover" :style="{ backgroundImage: `url(${banner.coverUrl})` }"></div>
            <div class="cf-mask"><div class="cf-title">{{ banner.title || '点击查看公告' }}</div></div>
          </div>
        </div>
        <button class="cf-arrow left" @click="goBanner(-1)"><el-icon><ArrowLeft /></el-icon></button>
        <button class="cf-arrow right" @click="goBanner(1)"><el-icon><ArrowRight /></el-icon></button>
        <div class="cf-dots">
          <span
            v-for="(_, i) in banners"
            :key="i"
            class="cf-dot"
            :class="{ active: i === activeBanner }"
            @click="selectBanner(i)"
          ></span>
        </div>
      </div>
      <el-skeleton v-else-if="loading" :rows="6" animated class="p-5" />
      <div v-else class="flex h-[300px] items-center justify-center text-sm text-[var(--app-muted)]">暂无轮播数据</div>
    </div>

    <div class="grid gap-4 lg:grid-cols-3">
      <div class="app-card p-4 lg:col-span-2">
        <div class="mb-4 flex items-center justify-between">
          <h2 class="text-base font-semibold">资讯中心</h2>
          <el-button size="small" @click="invoke('app:openExternal', { url: 'https://www.kurobbs.com/mc/' })">打开社区</el-button>
        </div>
        <el-tabs>
          <el-tab-pane v-for="(label, key) in { activity: '活动', news: '新闻', notice: '公告' }" :key="key" :label="label">
            <div v-if="posts[key]?.length" class="space-y-2">
              <button v-for="post in posts[key]" :key="post.jumpUrl" class="flex w-full items-center gap-3 rounded-lg px-2 py-2 text-left hover:bg-[var(--app-bg)]" @click="openLink(post.jumpUrl)">
                <img v-if="post.coverUrl" :src="post.coverUrl" class="h-12 w-16 rounded object-cover" />
                <div class="min-w-0 flex-1">
                  <div class="truncate text-sm">{{ post.content }}</div>
                  <div class="text-[11px] text-[var(--app-muted)]">{{ post.time }}</div>
                </div>
              </button>
            </div>
            <el-empty v-else description="暂无数据" :image-size="60" />
          </el-tab-pane>
        </el-tabs>
      </div>

      <div class="space-y-4">
        <div class="app-card p-4">
          <h2 class="mb-4 text-base font-semibold">快捷概览</h2>
          <div class="grid grid-cols-2 gap-2.5">
            <StatCard label="当前 UID" :value="gachaStore.currentUid || '未选择'" :icon="User" tone="neutral" />
            <StatCard label="总抽数" :value="formatInteger(gachaStore.stats?.totalCount ?? 0)" :icon="Coin" tone="neutral" />
            <StatCard label="五星数量" :value="formatInteger(gachaStore.stats?.fiveStarCount ?? 0)" :icon="StarFilled" tone="rarity5" />
            <StatCard label="最近五星" :value="gachaStore.stats?.latestFiveStarTime ?? '无'" :icon="StarFilled" tone="rarity5" compact />
          </div>
        </div>
        <div class="app-card p-4">
          <h2 class="mb-3 text-base font-semibold">游戏路径</h2>
          <div class="break-all text-xs text-[var(--app-muted)]">{{ gamePath }}</div>
          <el-button class="mt-3" size="small" @click="selectGamePath">选择游戏路径</el-button>
          <div v-if="pathMessage" class="mt-2 text-xs">{{ pathMessage }}</div>
        </div>
      </div>
    </div>
  </div>
</template>
