<script setup lang="ts">
import { ref, watch, computed } from "vue";
import { ElMessage } from "element-plus";
import { useI18n } from "vue-i18n";
import { api, pathDisplay, type NodeDto } from "@/api";
import { useDocsStore } from "@/stores/docs";

const props = defineProps<{
  visible: boolean;
  docId: number;
  target: NodeDto | null;
}>();
const emit = defineEmits<{ (e: "update:visible", v: boolean): void; (e: "done"): void }>();

const { t } = useI18n();
const store = useDocsStore();

const PAGE_SIZE = 256;
const offset = ref(0);
const total = ref(0);
const rows = ref<{ index: number; value: string }[]>([]);
const editingIndex = ref<number | null>(null);
const editValue = ref("");

const isByteArray = computed(() => props.target?.tag_type === "ByteArray");

async function load(): Promise<void> {
  if (!props.target) return;
  try {
    const slice = await api.getArraySlice(props.target.doc_id, props.target.path, offset.value, PAGE_SIZE);
    total.value = slice.total;
    rows.value = slice.values.map((v, i) => ({ index: slice.start + i, value: v }));
  } catch (e) {
    ElMessage.error(String(e));
  }
}

watch(
  () => props.visible,
  (v) => {
    if (v) {
      offset.value = 0;
      load();
    }
  },
);

const pages = computed(() => Math.max(1, Math.ceil(total.value / PAGE_SIZE)));
const page = computed(() => Math.floor(offset.value / PAGE_SIZE) + 1);

function gotoPage(p: number): void {
  offset.value = Math.min(Math.max(0, (p - 1) * PAGE_SIZE), Math.max(0, total.value - 1));
  load();
}

function startEdit(index: number, value: string): void {
  editingIndex.value = index;
  editValue.value = value;
}

async function commitEdit(): Promise<void> {
  if (editingIndex.value === null || !props.target) return;
  try {
    await api.setArrayElement(props.target.doc_id, props.target.path, editingIndex.value, editValue.value.trim());
    editingIndex.value = null;
    store.refresh();
    await load();
  } catch (e) {
    ElMessage.error(String(e));
  }
}

function byteDisplay(value: string): string {
  if (!isByteArray.value) return value;
  const n = Number(value);
  const hex = (n & 0xff).toString(16).toUpperCase().padStart(2, "0");
  return `${value} / 0x${hex}`;
}
</script>

<template>
  <el-dialog
    :model-value="visible"
    :title="`${t('hex.title')} — ${target ? pathDisplay(target.path) : ''}`"
    width="560px"
    @update:model-value="emit('update:visible', $event)"
  >
    <div style="display: flex; gap: 8px; align-items: center; margin-bottom: 8px">
      <span>{{ t("hex.page", { page, pages }) }}</span>
      <el-button size="small" :disabled="page <= 1" @click="gotoPage(page - 1)">{{
        t("hex.prev")
      }}</el-button>
      <el-button size="small" :disabled="page >= pages" @click="gotoPage(page + 1)">{{
        t("hex.next")
      }}</el-button>
      <span>{{ t("hex.total", { n: total }) }}</span>
    </div>
    <el-table :data="rows" height="380px" size="small" @cell-dblclick="(row: { index: number; value: string }) => startEdit(row.index, row.value)">
      <el-table-column prop="index" :label="t('hex.index')" width="110" />
      <el-table-column :label="t('hex.value')">
        <template #default="{ row }">
          <template v-if="editingIndex === row.index">
            <el-input
              v-model="editValue"
              size="small"
              autofocus
              @keyup.enter="commitEdit"
              @blur="commitEdit"
            />
          </template>
          <template v-else>
            <span style="font-family: Consolas, monospace">{{ byteDisplay(row.value) }}</span>
          </template>
        </template>
      </el-table-column>
    </el-table>
    <div v-if="isByteArray" style="color: var(--el-text-color-secondary); font-size: 12px; margin-top: 6px">
      {{ t("hex.byteHint") }}
    </div>
    <template #footer>
      <el-button @click="emit('update:visible', false)">{{ t("edit.cancel") }}</el-button>
    </template>
  </el-dialog>
</template>
