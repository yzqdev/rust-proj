<script setup lang="ts">
import { computed, onMounted, reactive, toRefs } from "vue";
import { useClipboard } from "@vueuse/core";
import { convertJson, loadJsonConverter, type JsonConverter } from "@/adapters/json";

const state = reactive({
  wasmReady: false,
  initError: "",
  input: '{"name": "web-tools", "tags": ["rust", "wasm"], "nested": {"ok": true}}',
  compatible: false,
  output: "",
  converting: false,
});
const { wasmReady, initError, input, compatible, output, converting } = toRefs(state);

const sample = computed(() =>
  JSON.stringify(
    {
      name: "web-tools",
      version: "0.1.0",
      tags: ["rust", "wasm", "vue"],
      nested: { strict: null, note: "兼容模式会跳过 null 字段" },
    },
    null,
    2,
  ),
);

const { copy } = useClipboard();

onMounted(async () => {
  try {
    await loadJsonConverter();
    state.wasmReady = true;
  } catch (err) {
    state.initError = `WASM 初始化失败: ${String(err)}`;
  }
});

async function run(load: () => Promise<JsonConverter> = loadJsonConverter) {
  state.output = "";
  state.converting = true;
  try {
    state.output = await convertJson(state.input, state.compatible, load);
    ElMessage.success(state.compatible ? "转换完成（兼容模式）" : "转换完成（严格模式）");
  } catch (err) {
    ElMessage.error(String(err));
  } finally {
    state.converting = false;
  }
}

function loadSample() {
  state.input = sample.value;
}

async function copyOutput() {
  if (state.output) {
    await copy(state.output);
    ElMessage.success("已复制到剪贴板");
  }
}
</script>

<template>
  <section>
    <el-alert
      v-if="initError"
      :title="initError"
      type="error"
      show-icon
      :closable="false"
      class="mb-4"
    />
    <el-tag v-else-if="wasmReady" type="success" effect="plain">
      WASM 已就绪（serde_json + toml，转换在浏览器本地完成）
    </el-tag>
    <el-tag v-else type="info" effect="plain">WASM 加载中…</el-tag>

    <el-card shadow="never" class="mt-4" v-loading="converting">
      <div class="mb-4 flex flex-wrap items-center gap-4">
        <el-checkbox v-model="compatible">兼容模式（跳过 null）</el-checkbox>
        <el-button type="primary" :disabled="!wasmReady" @click="run()">转换</el-button>
        <el-button @click="loadSample">示例</el-button>
      </div>
      <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
        <el-input v-model="input" type="textarea" :rows="12" spellcheck="false" placeholder="输入 JSON" />
        <el-input
          :model-value="output"
          type="textarea"
          :rows="12"
          readonly
          spellcheck="false"
          placeholder="输出 TOML"
        />
      </div>
      <div class="mt-4">
        <el-button :disabled="!output" @click="copyOutput">复制输出</el-button>
      </div>
    </el-card>
  </section>
</template>
