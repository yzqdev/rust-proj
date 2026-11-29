import { createRouter, createWebHashHistory, type RouteRecordRaw } from 'vue-router'
import MainLayout from '../layouts/MainLayout.vue'

const routes: RouteRecordRaw[] = [
  {
    path: '/onboarding',
    name: 'onboarding',
    component: () => import('../views/onboarding/OnboardingView.vue'),
    meta: { title: '首次运行', public: true },
  },
  {
    path: '/',
    component: MainLayout,
    children: [
      { path: '', redirect: 'home' },
      { path: 'home', name: 'home', component: () => import('../views/home/HomeView.vue'), meta: { title: '首页' } },
      { path: 'gacha', name: 'gacha', component: () => import('../views/gacha/GachaView.vue'), meta: { title: '抽卡记录' } },
      { path: 'yihuan', name: 'yihuan', component: () => import('../views/yihuan/YihuanView.vue'), meta: { title: '异环抽卡' } },
      { path: 'yihuan/records', name: 'yihuan-records', component: () => import('../views/yihuan/YhRecordsView.vue'), meta: { title: '异环记录管理' } },
      { path: 'records', name: 'records', component: () => import('../views/records/RecordsView.vue'), meta: { title: '记录管理' } },
      { path: 'database', name: 'database', component: () => import('../views/database/DatabaseView.vue'), meta: { title: 'SQLite' } },
      { path: 'logs', name: 'logs', component: () => import('../views/logs/LogsView.vue'), meta: { title: '日志' } },
      { path: 'sign', name: 'sign', component: () => import('../views/sign/SignView.vue'), meta: { title: '每日签到' } },
      { path: 'settings', name: 'settings', component: () => import('../views/settings/SettingsView.vue'), meta: { title: '设置' } },
      { path: 'about', name: 'about', component: () => import('../views/about/AboutView.vue'), meta: { title: '关于' } },
    ],
  },
]

export default createRouter({
  history: createWebHashHistory(),
  routes,
})
