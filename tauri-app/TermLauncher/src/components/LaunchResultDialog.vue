<script setup lang="ts">
import { computed } from "vue";
import type { LaunchResult } from "../types";

const props = defineProps<{
  modelValue: boolean;
  result: LaunchResult | null;
}>();

const emit = defineEmits<{
  "update:modelValue": [value: boolean];
}>();

const open = computed({
  get: () => props.modelValue,
  set: (value: boolean) => emit("update:modelValue", value),
});

const summary = computed(() => {
  if (!props.result) {
    return "";
  }

  return props.result.success
    ? `已启动 ${props.result.startedCount} 个工作区。`
    : `启动失败：${props.result.error ?? "存在未成功的工作区"}`;
});
</script>

<template>
  <el-dialog
    v-model="open"
    title="启动结果"
    width="580px"
    class="tl-dialog"
    append-to-body
  >
    <div v-if="result" class="space-y-3">
      <el-alert
        :type="result.success ? 'success' : 'error'"
        :closable="false"
        show-icon
        :title="summary"
      />

      <div class="max-h-[340px] overflow-auto pr-2">
        <el-timeline class="pt-1">
          <el-timeline-item
            v-for="entry in result.entries"
            :key="entry.workspaceId"
            :type="entry.success ? 'success' : 'danger'"
            :hollow="!entry.success"
            size="normal"
          >
            <div class="text-[12.5px] font-medium">{{ entry.workspaceId }}</div>
            <div class="tl-hint mt-0.5 break-all">{{ entry.message }}</div>
            <ul
              v-if="entry.issues.length"
              class="mt-1 list-disc space-y-0.5 pl-4 text-[11.5px]"
            >
              <li
                v-for="issue in entry.issues"
                :key="issue.code + issue.message"
                :class="issue.severity === 'Error' ? 'text-danger' : 'text-warn'"
              >
                [{{ issue.code }}] {{ issue.message }}
              </li>
            </ul>
          </el-timeline-item>
        </el-timeline>
      </div>

      <el-collapse v-if="result.terminalArguments?.length">
        <el-collapse-item
          title="查看 wt 参数"
          :name="`args-${result.startedCount}-${result.terminalArguments.length}`"
        >
          <pre
            class="selectable max-h-40 overflow-auto whitespace-pre-wrap break-all font-mono text-[11.5px] text-muted"
            >{{ result.terminalArguments.join(" ") }}</pre
          >
        </el-collapse-item>
      </el-collapse>
    </div>

    <template #footer>
      <el-button type="primary" @click="open = false">关闭</el-button>
    </template>
  </el-dialog>
</template>
