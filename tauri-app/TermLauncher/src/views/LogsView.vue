<script setup lang="ts">
import { nextTick, ref, watch } from "vue";
import { ElMessage } from "element-plus";
import { Eraser } from "lucide-vue-next";
import { useLogStore } from "../stores/logs";
import { errorMessage } from "../api";

const logs = useLogStore();
const autoScroll = ref(true);
const listRef = ref<HTMLElement | null>(null);

watch(
  () => logs.entries.length,
  async () => {
    if (!autoScroll.value) {
      return;
    }

    await nextTick();
    const element = listRef.value;
    if (element) {
      element.scrollTop = element.scrollHeight;
    }
  },
);

async function clear() {
  try {
    await logs.clear();
    ElMessage.success("已清空（后续日志继续追加）。");
  } catch (error) {
    ElMessage.error(errorMessage(error));
  }
}
</script>

<template>
  <section class="flex min-h-0 flex-col gap-4">
    <header class="flex flex-wrap items-end justify-between gap-3">
      <div>
        <h1 class="tl-page-title">日志</h1>
        <p class="tl-hint mt-1">
          实时展示应用日志（最多 500 条）；文件日志写入数据目录并按天滚动。
        </p>
      </div>

      <div class="flex items-center gap-3">
        <el-tag type="info" size="small" effect="plain">
          {{ logs.entries.length }} 条记录
        </el-tag>
        <div class="flex items-center gap-2 text-[12px] text-muted">
          <el-switch v-model="autoScroll" size="small" />
          <span>自动滚动</span>
        </div>
        <el-button :icon="Eraser" @click="clear">清空显示</el-button>
      </div>
    </header>

    <el-card
      shadow="never"
      class="tl-ep-card"
      :body-style="{ padding: '8px', height: '100%', boxSizing: 'border-box' }"
      style="height: calc(100vh - 200px); min-height: 360px"
    >
      <div ref="listRef" class="selectable h-full overflow-auto">
        <div v-if="logs.entries.length === 0" class="flex h-full items-center justify-center">
          <el-empty :image-size="64" description="暂无日志。" />
        </div>

        <div
          v-for="entry in logs.entries"
          :key="entry.seq"
          class="tl-log-row"
        >
          <span class="text-muted">{{ entry.time }}</span>
          <span :class="`tl-log-level--${entry.level}`">{{ entry.level }}</span>
          <span class="break-words">{{ entry.message }}</span>
        </div>
      </div>
    </el-card>
  </section>
</template>
