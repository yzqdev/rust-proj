<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { ElAlert, ElButton, ElCard, ElCheckbox, ElCol, ElMessage, ElRow, ElTag } from "element-plus";
import { convertJson, loadConverter } from "./converter";

const SAMPLE = `{
  "name": "Example",
  "version": "1.0.0",
  "enabled": true,
  "database": {
    "host": "localhost",
    "port": 3306
  },
  "tags": ["中文", "wasm"]
}`;

const input = ref(SAMPLE);
const output = ref("");
const compatible = ref(false);
const errorMessage = ref("");
const initStatus = ref("正在初始化 WASM...");
const wasmReady = ref(false);

const canConvert = computed(() => wasmReady.value && input.value.trim().length > 0);
const canCopy = computed(() => output.value.length > 0);

function clearOutput(message?: string): void {
  output.value = "";
  errorMessage.value = message ?? "";
}

async function runConvert(): Promise<void> {
  try {
    output.value = await convertJson(input.value, compatible.value);
    errorMessage.value = "";
  } catch (error) {
    clearOutput(error instanceof Error ? error.message : String(error));
  }
}

async function copyOutput(): Promise<void> {
  if (!output.value) return;
  try {
    await navigator.clipboard.writeText(output.value);
    ElMessage.success("已复制 TOML");
  } catch (error) {
    ElMessage.error(error instanceof Error ? error.message : "复制失败");
  }
}

function clearInput(): void {
  input.value = "";
  clearOutput();
}

function loadSample(): void {
  input.value = SAMPLE;
  clearOutput();
}

onMounted(() => {
  loadConverter()
    .then(() => {
      wasmReady.value = true;
      initStatus.value = "WASM 已就绪";
    })
    .catch((error: unknown) => {
      initStatus.value = "WASM 初始化失败";
      errorMessage.value = error instanceof Error ? error.message : String(error);
    });
});
</script>

<template>
  <main class="app-shell">
    <ElCard shadow="never">
      <template #header>
        <div class="flex items-center justify-between gap-3">
          <div>
            <h1 class="m-0 text-2xl font-semibold">JSON → TOML</h1>
            <p class="mb-0 mt-1 text-sm text-slate-500">转换完全在浏览器本地完成，输入不会上传到服务器。</p>
          </div>
          <ElTag :type="wasmReady ? 'success' : 'warning'">{{ initStatus }}</ElTag>
        </div>
      </template>

      <div class="flex flex-wrap items-center gap-3">
        <ElButton type="primary" :disabled="!canConvert" @click="runConvert">转换</ElButton>
        <ElButton :disabled="!canCopy" @click="copyOutput">复制 TOML</ElButton>
        <ElButton @click="clearInput">清空</ElButton>
        <ElButton @click="loadSample">载入示例</ElButton>
        <ElCheckbox v-model="compatible" @change="clearOutput()">
          兼容模式（跳过 null，可能丢失数据）
        </ElCheckbox>
      </div>

      <ElAlert
        v-if="errorMessage"
        class="mt-4"
        type="error"
        show-icon
        :closable="false"
        :title="errorMessage"
      />

      <ElRow :gutter="16" class="mt-4">
        <ElCol :xs="24" :md="12">
          <h2 class="mt-0 text-base font-medium">JSON 输入</h2>
          <ElInput
            v-model="input"
            class="code-pane"
            type="textarea"
            spellcheck="false"
            resize="vertical"
            placeholder="输入 JSON"
            @update:model-value="clearOutput()"
          />
        </ElCol>
        <ElCol :xs="24" :md="12">
          <h2 class="mt-0 text-base font-medium">TOML 输出</h2>
          <ElInput
            :model-value="output"
            class="code-pane"
            type="textarea"
            readonly
            spellcheck="false"
            resize="vertical"
            placeholder="TOML 输出"
          />
        </ElCol>
      </ElRow>
    </ElCard>
  </main>
</template>
