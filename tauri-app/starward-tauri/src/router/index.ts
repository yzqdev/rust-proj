import { createRouter, createWebHashHistory, type RouteRecordRaw } from 'vue-router'
import LauncherView from '@/views/launcher/LauncherView.vue'
import GameSettingsView from '@/views/game-settings/GameSettingsView.vue'
import ScreenshotsView from '@/views/screenshots/ScreenshotsView.vue'
import GachaView from '@/views/gacha/GachaView.vue'
import RecordsView from '@/views/records/RecordsView.vue'
import SelfQueryView from '@/views/self-query/SelfQueryView.vue'
import BeyondGachaView from '@/views/beyond-gacha/BeyondGachaView.vue'
import SettingsView from '@/views/settings/SettingsView.vue'
import PlaceholderWindowView from '@/views/PlaceholderWindowView.vue'
import PlayTimeStatsView from '@/views/tools/PlayTimeStatsView.vue'
import FileManageSettingView from '@/views/settings/FileManageSettingView.vue'
import GeneralSettingView from '@/views/settings/GeneralSettingView.vue'
import ScreenshotSettingView from '@/views/settings/ScreenshotSettingView.vue'
import RecordSubPageView from '@/views/records/RecordSubPageView.vue'
import ToolWindowView from '@/views/ToolWindowView.vue'

const routes: RouteRecordRaw[] = [
  { path: '/', redirect: '/launcher' },
  { path: '/launcher', name: 'launcher', component: LauncherView, meta: { nav: 'launcher' } },
  {
    path: '/game-settings',
    name: 'game-settings',
    component: GameSettingsView,
    meta: { nav: 'gameSettings' },
  },
  {
    path: '/screenshots',
    name: 'screenshots',
    component: ScreenshotsView,
    meta: { nav: 'screenshot' },
  },
  { path: '/gacha', name: 'gacha', component: GachaView, meta: { nav: 'gacha' } },
  { path: '/records', name: 'records', component: RecordsView, meta: { nav: 'records' } },
  {
    path: '/self-query',
    name: 'self-query',
    component: SelfQueryView,
    meta: { nav: 'selfQuery' },
  },
  {
    path: '/beyond-gacha',
    name: 'beyond-gacha',
    component: BeyondGachaView,
    meta: { nav: 'beyondGacha' },
  },
  {
    path: '/settings',
    component: SettingsView,
    children: [
      { path: '', redirect: '/settings/about' },
      { path: 'about', name: 'settings-about', component: PlaceholderWindowView, props: { group: 'about' } },
      { path: 'general', name: 'settings-general', component: GeneralSettingView },
      { path: 'download', name: 'settings-download', component: PlaceholderWindowView, props: { group: 'download' } },
      { path: 'file-manage', name: 'settings-file-manage', component: FileManageSettingView },
      { path: 'screenshot', name: 'settings-screenshot', component: ScreenshotSettingView },
      { path: 'hotkey', name: 'settings-hotkey', component: PlaceholderWindowView, props: { group: 'hotkey' } },
      { path: 'gamepad', name: 'settings-gamepad', component: PlaceholderWindowView, props: { group: 'gamepad' } },
      { path: 'advanced', name: 'settings-advanced', component: PlaceholderWindowView, props: { group: 'advanced' } },
      { path: 'toolbox', name: 'settings-toolbox', component: PlaceholderWindowView, props: { group: 'toolbox' } },
    ],
    meta: { nav: 'settings' },
  },
  {
    path: '/records/:game/:page',
    name: 'record-subpage',
    component: RecordSubPageView,
    meta: { nav: 'records' },
  },
  {
    path: '/tools/playtime-stats',
    name: 'playtime-stats',
    component: PlayTimeStatsView,
    meta: { nav: null },
  },
  {
    path: '/tools/:tool',
    name: 'tool-window',
    component: ToolWindowView,
    meta: { nav: null },
  },
  { path: '/:pathMatch(.*)*', redirect: '/launcher' },
]

export const router = createRouter({
  history: createWebHashHistory(),
  routes,
})

export function isNavVisible(capabilities: string[], nav: string | null) {
  if (!nav || nav === 'settings') return true
  return capabilities.includes(nav)
}
