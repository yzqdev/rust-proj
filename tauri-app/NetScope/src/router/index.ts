import { createRouter, createWebHashHistory } from 'vue-router';

const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: '/', redirect: '/workbench' },
    {
      path: '/workbench',
      name: 'workbench',
      component: () => import('@/views/WorkbenchView.vue'),
      meta: { title: '扫描工作台', icon: 'Radar' },
    },
    {
      path: '/devices',
      name: 'devices',
      component: () => import('@/views/DevicesView.vue'),
      meta: { title: '设备管理', icon: 'Monitor' },
    },
    {
      path: '/ports',
      name: 'ports',
      component: () => import('@/views/PortsView.vue'),
      meta: { title: '端口扫描', icon: 'ScanLine' },
    },
    {
      path: '/interfaces',
      name: 'interfaces',
      component: () => import('@/views/InterfacesView.vue'),
      meta: { title: '网络接口', icon: 'Network' },
    },
    {
      path: '/history',
      name: 'history',
      component: () => import('@/views/HistoryView.vue'),
      meta: { title: '扫描历史', icon: 'History' },
    },
    {
      path: '/favorites',
      name: 'favorites',
      component: () => import('@/views/FavoritesView.vue'),
      meta: { title: '收藏设备', icon: 'Star' },
    },
    {
      path: '/settings',
      name: 'settings',
      component: () => import('@/views/SettingsView.vue'),
      meta: { title: '设置', icon: 'Settings' },
    },
  ],
});

export default router;
