<script setup lang="ts">
import { computed, onMounted } from "vue";
import { ElMessage } from "element-plus";
import { Link } from "@element-plus/icons-vue";
import { openUrl } from "@tauri-apps/plugin-opener";
import { appState, loadConfig } from "../state";

const config = computed(() => appState.config);
const repo = computed(() => config.value?.repositoryUrl || "https://github.com/K12f/BlueCatKoKo");

onMounted(async () => {
  try {
    if (!appState.loaded) await loadConfig();
  } catch (error) {
    console.error(error);
  }
});

async function openRepository() {
  try {
    await openUrl(repo.value);
  } catch (error) {
    ElMessage.error(`打开仓库失败：${error instanceof Error ? error.message : String(error)}`);
  }
}
</script>

<template>
  <div class="page">
    <div class="card">
      <div class="section-title">关于</div>
      <h2 style="margin: 0 0 12px; font-size: 18px">BlueCatKoKo · Tauri 版</h2>

      <div class="kv-row">
        <span class="kv-key">版本</span>
        <span>{{ config?.version || "未知" }}</span>
      </div>
      <div class="kv-row">
        <span class="kv-key">下载目录</span>
        <span>{{ config?.downloadPath || "—" }}</span>
      </div>

      <div class="divider"></div>

      <p class="about-text">
        解析抖音 / 快手分享链接，展示作者、封面、文案与互动数据，支持预览并下载无水印视频。
      </p>
      <p class="about-text">
        技术栈：Tauri 2 + Rust + Vue 3 + TypeScript + Element Plus。解析与下载全部在 Rust 侧完成，前端仅负责展示与交互。
      </p>
      <p class="about-text">
        说明：关闭主窗口会最小化到系统托盘，可在托盘菜单中显示主窗口或退出应用。
      </p>

      <el-button type="primary" :icon="Link" style="margin-top: 14px" @click="openRepository">
        打开 GitHub 仓库
      </el-button>
    </div>
  </div>
</template>
