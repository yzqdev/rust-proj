import { createRouter, createWebHashHistory } from "vue-router";

// 所有路由集中在这里；菜单选中态由 Router 驱动（AppSidebar 绑定 route.path）
const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: "/", redirect: "/json" },
    { path: "/json", name: "json", component: () => import("@/views/JsonTomlTool.vue") },
    { path: "/sql", name: "sql", component: () => import("@/views/SqlTool.vue") },
    { path: "/qr", name: "qr", component: () => import("@/views/QrTool.vue") },
  ],
});

export default router;
