<script setup lang="ts">
import { useRoute } from "vue-router";

const route = useRoute();

const menus = [
  { path: "/json", label: "JSON → TOML" },
  { path: "/sql", label: "SQL 格式化 / 校验" },
  { path: "/qr", label: "二维码生成 / 识别" },
];
</script>

<template>
  <aside class="flex w-56 flex-col border-r border-gray-200 bg-white">
    <div class="px-5 py-4 text-lg font-bold">Web Tools</div>
    <el-menu
      :default-active="route.path"
      router
      class="menu flex-1 border-r-0!"
    >
      <el-menu-item v-for="m in menus" :key="m.path" :index="m.path">
        {{ m.label }}
      </el-menu-item>
    </el-menu>
    <div class="px-5 py-3 text-xs text-gray-400">Rust WASM，本地运行</div>
  </aside>
</template>

<style scoped lang="scss">
// 菜单选中态与 hover 反馈（覆盖 el-menu 默认配色）
.menu {
  :deep(.el-menu-item) {
    margin: 4px 8px;
    border-radius: 6px;

    &.is-active {
      background-color: var(--el-color-primary-light-9);
      color: var(--el-color-primary);
      font-weight: 600;
    }

    &:hover {
      background-color: var(--el-fill-color-light);
    }
  }
}
</style>
