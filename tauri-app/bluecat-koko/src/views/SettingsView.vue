<script setup lang="ts">
import { onMounted, ref } from "vue";
import { ElMessage } from "element-plus";
import { FolderOpened } from "@element-plus/icons-vue";
import { open } from "@tauri-apps/plugin-dialog";
import { saveConfig, setAlwaysOnTop } from "../api";
import { appState, loadConfig } from "../state";
import type { AppConfig } from "../types";

const form = ref<AppConfig>({
  name: "",
  trayTitle: "",
  version: "",
  description: "",
  downloadPath: "",
  repositoryUrl: "",
  cookies: [],
  alwaysOnTop: false,
});
const saving = ref(false);
const status = ref("");

function errText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

onMounted(async () => {
  try {
    const config = await loadConfig();
    form.value = { ...config, cookies: config.cookies ?? [] };
  } catch (error) {
    ElMessage.error(`读取配置失败：${errText(error)}`);
  }
});

async function pickFolder() {
  try {
    const picked = await open({ directory: true, multiple: false, title: "选择下载目录" });
    if (typeof picked === "string") {
      form.value.downloadPath = picked;
      status.value = `已选择：${picked}`;
    }
  } catch (error) {
    ElMessage.error(`选择目录失败：${errText(error)}`);
  }
}

async function toggleAlwaysOnTop(value: string | number | boolean) {
  form.value.alwaysOnTop = Boolean(value);
  try {
    await setAlwaysOnTop(form.value.alwaysOnTop);
  } catch (error) {
    ElMessage.error(`切换置顶失败：${errText(error)}`);
  }
}

async function save() {
  saving.value = true;
  status.value = "";
  try {
    const saved = await saveConfig({ ...form.value, cookies: form.value.cookies ?? [] });
    form.value = { ...saved, cookies: saved.cookies ?? [] };
    if (appState.config) Object.assign(appState.config, saved);
    await setAlwaysOnTop(saved.alwaysOnTop);
    status.value = "✓ 设置已保存";
    ElMessage.success("设置已保存");
  } catch (error) {
    ElMessage.error(`保存失败：${errText(error)}`);
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <div class="page">
    <div class="card">
      <div class="section-title">应用信息</div>
      <div class="setting-row">
        <span class="setting-label">名称</span>
        <el-input v-model="form.name" placeholder="应用名称" />
      </div>
      <div class="setting-row">
        <span class="setting-label">托盘标题</span>
        <el-input v-model="form.trayTitle" placeholder="托盘提示文字" />
      </div>
      <div class="setting-row">
        <span class="setting-label">描述</span>
        <el-input v-model="form.description" placeholder="应用描述" />
      </div>
      <div class="setting-row">
        <span class="setting-label">仓库地址</span>
        <el-input v-model="form.repositoryUrl" placeholder="https://" />
      </div>
    </div>

    <div class="card">
      <div class="section-title">下载</div>
      <div class="setting-row">
        <span class="setting-label">下载目录</span>
        <div class="path-row">
          <el-input v-model="form.downloadPath" placeholder="请选择下载目录" />
          <el-button :icon="FolderOpened" @click="pickFolder">选择目录</el-button>
        </div>
      </div>
      <div class="setting-note">下载的视频会保存到此目录，文件名包含作者、视频号与文案。</div>
    </div>

    <div class="card">
      <div class="section-title">窗口</div>
      <div class="setting-row">
        <span class="setting-label">窗口置顶</span>
        <el-switch
          :model-value="form.alwaysOnTop"
          active-text="开启"
          inactive-text="关闭"
          @change="toggleAlwaysOnTop"
        />
      </div>
      <div class="setting-note">开启后窗口会一直显示在最前。关闭主窗口会最小化到系统托盘。</div>
    </div>

    <div class="status-text" v-if="status">{{ status }}</div>
    <el-button type="primary" :loading="saving" style="margin-top: 12px" @click="save">
      保存设置
    </el-button>
  </div>
</template>
