<script setup lang="ts">
import { ref, watch } from "vue";
import { ElMessage } from "element-plus";
import { useI18n } from "vue-i18n";
import { api, type NodeDto } from "@/api";
import { useDocsStore } from "@/stores/docs";

const props = defineProps<{
  visible: boolean;
  docId: number;
  target: NodeDto | null;
  /** edit the node's SNBT, or paste a new child into it */
  mode: "edit" | "paste";
}>();
const emit = defineEmits<{ (e: "update:visible", v: boolean): void; (e: "done"): void }>();

const { t } = useI18n();
const store = useDocsStore();
const text = ref("");
const expanded = ref(true);

watch(
  () => props.visible,
  async (v) => {
    if (!v || !props.target) return;
    if (props.mode === "edit") {
      try {
        text.value = await api.getSnbt(props.target.doc_id, props.target.path, expanded.value, false);
      } catch (e) {
        ElMessage.error(String(e));
      }
    } else {
      text.value = "";
    }
  },
);

async function toggleExpanded(): Promise<void> {
  if (props.mode === "edit" && props.target) {
    text.value = await api.getSnbt(props.target.doc_id, props.target.path, expanded.value, false);
  }
}

async function confirm(): Promise<void> {
  if (!props.target) return;
  try {
    if (props.mode === "edit") {
      await api.editSnbt(props.target.doc_id, props.target.path, text.value);
    } else {
      await api.pasteSnbt(props.target.doc_id, props.target.path, text.value);
    }
    emit("update:visible", false);
    store.refresh();
    emit("done");
  } catch (e) {
    ElMessage.error(String(e));
  }
}
</script>

<template>
  <el-dialog
    :model-value="visible"
    :title="mode === 'edit' ? t('edit.editSnbt') : t('edit.pasteSnbt')"
    width="640px"
    @update:model-value="emit('update:visible', $event)"
  >
    <div style="margin-bottom: 8px">
      <el-checkbox
        v-if="mode === 'edit'"
        v-model="expanded"
        @change="toggleExpanded"
        >expanded</el-checkbox
      >
    </div>
    <el-input v-model="text" type="textarea" :rows="18" class="snbt-box" spellcheck="false" />
    <template #footer>
      <el-button @click="emit('update:visible', false)">{{ t("edit.cancel") }}</el-button>
      <el-button type="primary" @click="confirm">{{ t("edit.save") }}</el-button>
    </template>
  </el-dialog>
</template>
