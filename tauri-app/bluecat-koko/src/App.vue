<script setup lang="ts">
import { onMounted, ref } from "vue";
import { Setting } from "@element-plus/icons-vue";
import HomeView from "./views/HomeView.vue";
import AboutView from "./views/AboutView.vue";
import SettingsView from "./views/SettingsView.vue";
import { loadConfig } from "./state";

type Page = "home" | "about" | "settings";

const page = ref<Page>("home");

onMounted(async () => {
  try {
    await loadConfig();
  } catch (error) {
    console.error("加载配置失败", error);
  }
});

function go(target: Page) {
  page.value = target;
}
</script>

<template>
  <div class="app-shell">
    <header class="app-header">
      <div class="brand">
        <span class="brand-mark">▶</span>
        <span>视频解析助手</span>
      </div>
      <nav class="nav">
        <button :class="{ active: page === 'home' }" @click="go('home')">首页</button>
        <button :class="{ active: page === 'about' }" @click="go('about')">关于</button>
      </nav>
      <div class="header-spacer"></div>
      <el-button
        circle
        text
        :class="{ 'is-active': page === 'settings' }"
        title="设置"
        @click="go('settings')"
      >
        <el-icon :size="18"><Setting /></el-icon>
      </el-button>
    </header>

    <main class="app-content">
      <HomeView v-if="page === 'home'" @open-settings="go('settings')" />
      <AboutView v-else-if="page === 'about'" />
      <SettingsView v-else />
    </main>
  </div>
</template>
