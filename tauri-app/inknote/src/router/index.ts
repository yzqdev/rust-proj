import { createRouter, createWebHashHistory } from 'vue-router'
import DashboardView from '../views/DashboardView.vue'

const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: '/', name: 'dashboard', component: DashboardView, meta: { title: '工作台' } },
    { path: '/library', name: 'library', component: () => import('../views/LibraryView.vue'), meta: { title: '知识库' } },
    { path: '/tasks', name: 'tasks', component: () => import('../views/TasksView.vue'), meta: { title: '任务' } },
    { path: '/resources', name: 'resources', component: () => import('../views/ResourcesView.vue'), meta: { title: '资源' } },
    { path: '/calendar', name: 'calendar', component: () => import('../views/CalendarView.vue'), meta: { title: '日历' } },
    { path: '/settings', name: 'settings', component: () => import('../views/SettingsView.vue'), meta: { title: '设置' } }
  ]
})

router.afterEach((to) => {
  document.title = `InkNote · ${String(to.meta.title ?? '')}`
})

export default router
