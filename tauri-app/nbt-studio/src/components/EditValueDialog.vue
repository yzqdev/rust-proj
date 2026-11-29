<script setup lang="ts">
import { ref, watch, computed } from "vue";
import { useI18n } from "vue-i18n";
import { api, type NodeDto, type PathSeg, type TagInput } from "@/api";
import { useDocsStore } from "@/stores/docs";

const props = defineProps<{
  visible: boolean;
  docId: number;
  /** add mode: path of the parent; edit mode: path of the node */
  target: NodeDto | null;
  mode: "add" | "edit" | "batch";
  /** batch mode: paths to set the value on */
  batchPaths?: NodeDto[];
}>();
const emit = defineEmits<{ (e: "update:visible", v: boolean): void; (e: "done"): void }>();

const { t } = useI18n();
const store = useDocsStore();

const SCALARS = ["Byte", "Short", "Int", "Long", "Float", "Double", "String"];
const CONTAINERS = ["Compound", "List", "ByteArray", "IntArray", "LongArray"];

const tagType = ref("String");
const name = ref("");
const value = ref("");
const editing = computed(() => props.mode === "edit");
const batching = computed(() => props.mode === "batch");

watch(
  () => props.visible,
  (v) => {
    if (!v) return;
    if (props.mode === "edit" && props.target) {
      tagType.value = props.target.tag_type;
      name.value = props.target.name ?? "";
      value.value = props.target.value ?? "";
    } else {
      tagType.value = "String";
      name.value = "";
      value.value = "";
    }
  },
);

function parseValue(type: string, raw: string): unknown | null {
  const trimmed = raw.trim();
  switch (type) {
    case "Byte":
    case "Short":
    case "Int":
      return Number.parseInt(trimmed, 10);
    case "Long":
      // longs may exceed JS safe integers; send as string and let Rust parse
      return trimmed;
    case "Float":
    case "Double":
      return Number(trimmed);
    case "String":
      return raw;
    default:
      return null;
  }
}

async function confirm(): Promise<void> {
  try {
    if (props.mode === "add") {
      const parent = props.target;
      const parentPath = parent ? parent.path : [];
      const input: TagInput = { tag_type: tagType.value, value: parseValue(tagType.value, value.value) };
      await api.addChild(props.target?.doc_id ?? props.docId, parentPath, name.value.trim() || null, input);
    } else if (props.mode === "batch") {
      const input: TagInput = { tag_type: tagType.value, value: parseValue(tagType.value, value.value) };
      // batch hits may span several documents (folder trees): group by owner
      const byDoc = new Map<number, PathSeg[][]>();
      for (const n of props.batchPaths ?? []) {
        const list = byDoc.get(n.doc_id) ?? [];
        list.push(n.path);
        byDoc.set(n.doc_id, list);
      }
      let updated = 0;
      let skipped = 0;
      for (const [docId, paths] of byDoc) {
        const [u, sk] = await api.setValues(docId, paths, input);
        updated += u;
        skipped += sk;
      }
      if (skipped > 0) {
        ElMessage.info(`updated ${updated}, skipped ${skipped} (type mismatch)`);
      }
    } else if (props.target) {
      const target = props.target;
      if (SCALARS.includes(tagType.value)) {
        const input: TagInput = { tag_type: tagType.value, value: parseValue(tagType.value, value.value) };
        await api.setValue(target.doc_id, target.path, input);
      }
      if (target.name !== null && name.value !== target.name) {
        await api.renameTag(target.doc_id, target.path, name.value);
      }
    }
    emit("update:visible", false);
    store.refresh();
    emit("done");
  } catch (e) {
    ElMessage.error(String(e));
  }
}

function cancel(): void {
  emit("update:visible", false);
}

import { ElMessage } from "element-plus";
</script>

<template>
  <el-dialog
    :model-value="visible"
    :title="editing ? t('edit.editValue') : t('edit.addTag')"
    width="420px"
    @update:model-value="emit('update:visible', $event)"
  >
    <el-form label-width="80px">
      <el-form-item v-if="editing && target?.name === null" :label="t('tag.List')">
        <span>{{ target?.tag_type }}</span>
      </el-form-item>
      <el-form-item v-if="batching" :label="t('edit.value')">
        <span>{{ (props.batchPaths ?? []).length }} tags</span>
      </el-form-item>
      <el-form-item :label="t('edit.addType')">
        <el-select v-model="tagType" :disabled="editing" filterable>
          <el-option-group :label="t('edit.addType')">
            <el-option v-for="s in SCALARS" :key="s" :label="t('tag.' + s)" :value="s" />
          </el-option-group>
          <el-option-group v-if="!editing && !batching" :label="t('edit.snbt')">
            <el-option v-for="c in CONTAINERS" :key="c" :label="t('tag.' + c)" :value="c" />
          </el-option-group>
        </el-select>
      </el-form-item>
      <el-form-item v-if="!editing && !batching || (editing && target?.name !== null)" :label="t('edit.name')">
        <el-input v-model="name" :placeholder="editing ? t('edit.name') : t('edit.nameOptional')" />
      </el-form-item>
      <el-form-item v-if="SCALARS.includes(tagType)" :label="t('edit.value')">
        <el-input v-model="value" :placeholder="t('edit.value')" />
      </el-form-item>
    </el-form>
    <template #footer>
      <el-button @click="cancel">{{ t("edit.cancel") }}</el-button>
      <el-button type="primary" @click="confirm">{{ t("edit.save") }}</el-button>
    </template>
  </el-dialog>
</template>
