<script setup lang="ts">
import { ref, watch } from "vue";
import { ElMessage } from "element-plus";
import { useI18n } from "vue-i18n";
import { api, pathDisplay, type SearchHit } from "@/api";
import { useDocsStore } from "@/stores/docs";

const props = defineProps<{ visible: boolean; docId: number }>();
const emit = defineEmits<{
  (e: "update:visible", v: boolean): void;
  (e: "select-all", hits: { path: SearchHit["path"]; doc_id: number }[]): void;
}>();

const { t } = useI18n();
const store = useDocsStore();

const text = ref("");
const regex = ref(false);
const matchName = ref(true);
const matchValue = ref(true);
const caseSensitive = ref(false);
const hits = ref<SearchHit[]>([]);
const searched = ref(false);

async function find(): Promise<void> {
  try {
    hits.value = await api.search(props.docId, {
      text: text.value,
      regex: regex.value,
      match_name: matchName.value,
      match_value: matchValue.value,
      case_sensitive: caseSensitive.value,
    });
    searched.value = true;
  } catch (e) {
    ElMessage.error(String(e));
  }
}

/** check all matching nodes in the tree's multi-select */
function selectAll(): void {
  emit("select-all", hits.value.map((h) => ({ path: h.path, doc_id: h.doc_id })));
  emit("update:visible", false);
}

watch(
  () => props.visible,
  (v) => {
    if (v) {
      hits.value = [];
      searched.value = false;
    }
  },
);
</script>

<template>
  <el-dialog
    :model-value="visible"
    :title="t('search.title')"
    width="520px"
    @update:model-value="emit('update:visible', $event)"
  >
    <el-form label-width="90px">
      <el-form-item :label="t('search.text')">
        <el-input v-model="text" @keyup.enter="find" />
      </el-form-item>
      <el-form-item :label="t('search.regex')">
        <el-switch v-model="regex" />
      </el-form-item>
      <el-form-item :label="t('search.name')">
        <el-switch v-model="matchName" />
      </el-form-item>
      <el-form-item :label="t('search.value')">
        <el-switch v-model="matchValue" />
      </el-form-item>
      <el-form-item :label="t('search.caseSensitive')">
        <el-switch v-model="caseSensitive" />
      </el-form-item>
    </el-form>
    <div v-if="searched" style="max-height: 220px; overflow: auto">
      <div v-if="hits.length === 0" style="color: var(--el-text-color-secondary)">
        {{ t("search.noResults") }}
      </div>
      <div v-else>
        <div style="margin-bottom: 4px; display: flex; align-items: center; gap: 8px">
          <span>{{ t("search.results", { n: hits.length }) }}</span>
          <el-button size="small" type="primary" @click="selectAll">{{
            t("search.selectAll")
          }}</el-button>
        </div>
        <el-tag
          v-for="(r, i) in hits"
          :key="i"
          style="margin: 2px; font-family: Consolas, monospace"
          type="info"
        >
          {{ r.name ?? pathDisplay(r.path) }}
        </el-tag>
      </div>
    </div>
    <template #footer>
      <el-button @click="emit('update:visible', false)">{{ t("edit.cancel") }}</el-button>
      <el-button type="primary" @click="find">{{ t("search.find") }}</el-button>
    </template>
  </el-dialog>
</template>
