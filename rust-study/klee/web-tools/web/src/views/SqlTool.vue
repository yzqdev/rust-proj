<script setup lang="ts">
import { computed, onMounted, reactive, toRefs } from "vue";
import { useClipboard } from "@vueuse/core";
import { formatQuery, loadSqlTools, validateQuery, type SqlTools } from "@/adapters/sql";

const dialects = [
  { value: "generic", label: "通用" },
  { value: "ansi", label: "ANSI" },
  { value: "mysql", label: "MySQL" },
  { value: "postgresql", label: "PostgreSQL" },
  { value: "sqlite", label: "SQLite" },
];

const state = reactive({
  wasmReady: false,
  initError: "",
  input: "select a,b from t where x=1",
  dialect: "generic",
  indent: 2,
  uppercase: true,
  output: "",
  running: false,
});
const { wasmReady, initError, input, dialect, indent, uppercase, output, running } = toRefs(state);

const sample = computed(
  () => `SELECT u.id, u.name, count(*) AS total
FROM users u LEFT JOIN orders o ON o.user_id = u.id
WHERE u.created_at >= '2026-01-01' GROUP BY u.id, u.name ORDER BY total DESC LIMIT 10;`,
);

const { copy } = useClipboard();

onMounted(async () => {
  try {
    await loadSqlTools();
    state.wasmReady = true;
  } catch (err) {
    state.initError = `WASM 初始化失败: ${String(err)}`;
  }
});

async function run(action: "format" | "validate", load: () => Promise<SqlTools> = loadSqlTools) {
  state.output = "";
  state.running = true;
  try {
    if (action === "format") {
      state.output = await formatQuery(state.input, state.dialect, state.indent, state.uppercase, load);
      ElMessage.success("格式化完成");
    } else {
      const count = await validateQuery(state.input, state.dialect, load);
      ElMessage.success(`语法正确，共 ${count} 条语句`);
    }
  } catch (err) {
    ElMessage.error(String(err));
  } finally {
    state.running = false;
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
      WASM 已就绪（sqlparser 多方言解析，全部在浏览器本地运行）
    </el-tag>
    <el-tag v-else type="info" effect="plain">WASM 加载中…</el-tag>

    <el-card shadow="never" class="mt-4" v-loading="running">
      <div class="mb-4 flex flex-wrap items-center gap-4">
        <span class="flex items-center gap-2">
          方言
          <el-select v-model="dialect" class="w-36">
            <el-option v-for="d in dialects" :key="d.value" :value="d.value" :label="d.label" />
          </el-select>
        </span>
        <span class="flex items-center gap-2">
          缩进
          <el-select v-model.number="indent" class="w-28">
            <el-option :value="2" label="2 空格" />
            <el-option :value="4" label="4 空格" />
            <el-option :value="8" label="8 空格" />
          </el-select>
        </span>
        <el-checkbox v-model="uppercase">关键字大写</el-checkbox>
        <el-button type="primary" :disabled="!wasmReady" @click="run('format')">格式化</el-button>
        <el-button :disabled="!wasmReady" @click="run('validate')">校验</el-button>
        <el-button @click="loadSample">示例</el-button>
      </div>
      <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
        <el-input v-model="input" type="textarea" :rows="12" spellcheck="false" placeholder="输入 SQL" />
        <el-input
          :model-value="output"
          type="textarea"
          :rows="12"
          readonly
          spellcheck="false"
          placeholder="输出"
        />
      </div>
      <div class="mt-4">
        <el-button :disabled="!output" @click="copyOutput">复制输出</el-button>
      </div>
    </el-card>
  </section>
</template>
