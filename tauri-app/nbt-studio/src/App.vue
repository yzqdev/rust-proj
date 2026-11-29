<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { ElMessage, ElMessageBox, ElNotification } from "element-plus";
import {
  FolderOpened,
  Folder as FolderIcon,
  Document,
  DocumentCopy,
  RefreshLeft,
  RefreshRight,
  Search as SearchIcon,
  Refresh,
} from "@element-plus/icons-vue";
import { useI18n } from "vue-i18n";
import {
  api,
  pickOpenFile,
  pickOpenFolder,
  pickSaveFile,
  copyText,
  openUrl,
  pathDisplay,
  type NodeDto,
  type PathSeg,
  type SaveSettings,
  type RecentFile,
  type UpdateInfo,
} from "@/api";
import { useDocsStore } from "@/stores/docs";
import NbtTree from "@/components/NbtTree.vue";
import EditValueDialog from "@/components/EditValueDialog.vue";
import SnbtDialog from "@/components/SnbtDialog.vue";
import HexDialog from "@/components/HexDialog.vue";
import SearchDialog from "@/components/SearchDialog.vue";
import { ICON_THEMES, restoreTheme, applyTheme } from "@/theme/themes";

const { t, locale } = useI18n();
const store = useDocsStore();

const editDialogVisible = ref(false);
const editMode = ref<"add" | "edit" | "batch">("add");
const batchPaths = ref<NodeDto[]>([]);
const snbtDialogVisible = ref(false);
const snbtMode = ref<"edit" | "paste">("edit");
const hexDialogVisible = ref(false);
const searchDialogVisible = ref(false);
const saveAsVisible = ref(false);
const treeRef = ref<InstanceType<typeof NbtTree> | null>(null);
const recentFiles = ref<RecentFile[]>([]);

// save-as options
const saveSnbt = ref(false);
const saveMinified = ref(true);
const saveJson = ref(false);
const saveCompression = ref("ZLib");
const saveBigEndian = ref(true);
const saveBedrockHeader = ref(false);

const activeDocId = computed(() => store.activeId);
const selected = computed(() => store.selected);
/** doc that owns the selected node (routes edits inside folder documents) */
const editDocId = computed(() => selected.value?.doc_id ?? activeDocId.value ?? 0);
const isRootSelected = computed(() => selected.value && selected.value.path.length === 0);
const canEditSelection = computed(
  () => selected.value && selected.value.tag_type !== "Chunk",
);
const namedSelection = computed(
  () =>
    selected.value &&
    typeof selected.value.path[selected.value.path.length - 1] === "string",
);

onMounted(async () => {
  setupDragDrop();
  await loadRecent();
  restoreTheme();
  // silent update check at startup; failures are ignored
  api
    .checkUpdate()
    .then((info) => {
      if (info.update_available) {
        updateInfo.value = info;
        ElNotification({
          title: t("update.availableTitle"),
          message: t("update.available", { v: info.latest_version }),
          type: "info",
          duration: 8000,
        });
      }
    })
    .catch(() => undefined);
});

async function loadRecent(): Promise<void> {
  try {
    recentFiles.value = await api.listRecentFiles();
  } catch {
    recentFiles.value = [];
  }
}

async function onRecentCommand(command: string | number | object): Promise<void> {
  if (command === "__clear") {
    await clearRecent();
    return;
  }
  if (typeof command === "string" && !command.startsWith("__")) {
    await openPath(command);
  }
}

function clearTreeChecked(): void {
  treeRef.value?.clearChecked();
  syncChecked();
}

async function onOpen(): Promise<void> {
  const path = await pickOpenFile();
  if (path) await openPath(path);
}

async function onOpenFolder(): Promise<void> {
  const path = await pickOpenFolder();
  if (path) await openPath(path);
}

async function openPath(path: string): Promise<void> {
  try {
    const info = await api.openFile(path);
    store.addDoc(info);
    ElMessage.success(t("messages.opened", { name: info.title }));
    await loadRecent();
  } catch (e) {
    ElMessage.error(t("messages.loadFailed", { msg: String(e) }));
  }
}

async function clearRecent(): Promise<void> {
  await api.clearRecentFiles();
  recentFiles.value = [];
}

// ---------- multi-select batch operations ----------

const checkedNodes = ref<NodeDto[]>([]);

function syncChecked(): void {
  checkedNodes.value = treeRef.value?.getCheckedDtos() ?? [];
}

function onBatchDelete(): void {
  if (checkedNodes.value.length === 0) return;
  const nodes = checkedNodes.value;
  ElMessageBox.confirm(
    t("confirm.batchDeleteText", { n: nodes.length }),
    t("confirm.deleteTitle"),
    { type: "warning" },
  )
    .then(async () => {
      try {
        const byDoc = new Map<number, PathSeg[][]>();
        for (const n of nodes) {
          const list = byDoc.get(n.doc_id) ?? [];
          list.push(n.path);
          byDoc.set(n.doc_id, list);
        }
        for (const [docId, paths] of byDoc) {
          await api.deleteTags(docId, paths);
        }
        treeRef.value?.clearChecked();
        syncChecked();
        store.refresh();
      } catch (e) {
        ElMessage.error(String(e));
      }
    })
    .catch(() => undefined);
}

function onBatchEdit(): void {
  if (checkedNodes.value.length === 0) return;
  editMode.value = "batch";
  batchPaths.value = checkedNodes.value;
  editDialogVisible.value = true;
}

async function onBatchCopySnbt(): Promise<void> {
  if (checkedNodes.value.length === 0) return;
  try {
    const texts: string[] = [];
    for (const node of checkedNodes.value) {
      texts.push(await api.getSnbt(node.doc_id, node.path, true, node.name !== null));
    }
    await copyText(texts.join("\n"));
    ElMessage.success(t("messages.copied"));
  } catch (e) {
    ElMessage.error(String(e));
  }
}

// ---------- search → multi-select linkage ----------

function onSelectAllResults(hits: { path: PathSeg[]; doc_id: number }[]): void {
  treeRef.value?.setCheckedPaths(hits);
  syncChecked();
  ElMessage.success(t("search.selectedResults", { n: hits.length }));
}

// ---------- icon theme ----------

const currentTheme = ref("tryashtar");

function onThemeChange(id: string): void {
  currentTheme.value = applyTheme(id);
}

// ---------- update check ----------

const updateInfo = ref<UpdateInfo | null>(null);
const updateDialogVisible = ref(false);

async function onCheckUpdate(): Promise<void> {
  try {
    const info = await api.checkUpdate();
    updateInfo.value = info;
    updateDialogVisible.value = true;
  } catch {
    ElMessage.warning(t("update.checkFailed"));
  }
}

function openReleasePage(): void {
  const url = updateInfo.value?.release_url;
  if (url) openUrl(url).catch((e) => ElMessage.error(String(e)));
}

// ---------- save ----------

async function onSave(): Promise<void> {
  if (activeDocId.value === null) return;
  try {
    const saved = await api.save(activeDocId.value);
    if (saved) {
      ElMessage.success(t("messages.saved"));
      store.refresh();
    } else {
      saveAsVisible.value = true;
    }
  } catch (e) {
    ElMessage.error(String(e));
  }
}

async function onSaveAs(): Promise<void> {
  if (activeDocId.value === null) return;
  saveAsVisible.value = true;
}

async function confirmSaveAs(): Promise<void> {
  const path = await pickSaveFile(saveSnbt.value ? "file.snbt" : "file.dat");
  if (!path || activeDocId.value === null) return;
  const settings: SaveSettings = {
    snbt: saveSnbt.value,
    minified: saveMinified.value,
    json: saveJson.value,
    compression: saveCompression.value,
    big_endian: saveBigEndian.value,
    bedrock_header: saveBedrockHeader.value,
  };
  try {
    await api.saveAs(activeDocId.value, path, settings);
    ElMessage.success(t("messages.saved"));
    saveAsVisible.value = false;
    store.refresh();
  } catch (e) {
    ElMessage.error(String(e));
  }
}

// ---------- editing ----------

async function onUndo(): Promise<void> {
  if (activeDocId.value === null) return;
  const done = await api.undo(editDocId.value);
  if (done) {
    store.refresh();
  } else {
    ElMessage.info(t("messages.nothingToUndo"));
  }
}

async function onRedo(): Promise<void> {
  if (activeDocId.value === null) return;
  const done = await api.redo(editDocId.value);
  if (done) {
    store.refresh();
  } else {
    ElMessage.info(t("messages.nothingToRedo"));
  }
}

function onAdd(): void {
  if (activeDocId.value === null) return;
  editMode.value = "add";
  editDialogVisible.value = true;
}

function onEdit(): void {
  if (activeDocId.value === null || !selected.value) return;
  editMode.value = "edit";
  editDialogVisible.value = true;
}

function onSnbtEdit(): void {
  snbtMode.value = "edit";
  snbtDialogVisible.value = true;
}

function onSnbtPaste(): void {
  snbtMode.value = "paste";
  snbtDialogVisible.value = true;
}

async function onCopySnbt(): Promise<void> {
  if (!selected.value) return;
  const text = await api.getSnbt(editDocId.value, selected.value.path, true, selected.value.name !== null);
  await copyText(text);
  ElMessage.success(t("messages.copied"));
}

async function onCopyValue(): Promise<void> {
  if (!selected.value?.value) return;
  await copyText(selected.value.value);
  ElMessage.success(t("messages.copied"));
}

async function onDelete(): Promise<void> {
  if (!selected.value || selected.value.path.length === 0) return;
  const name = selected.value.name ?? pathDisplay(selected.value.path);
  const ok = await ElMessageBox.confirm(t("confirm.deleteText", { name }), t("confirm.deleteTitle"), {
    type: "warning",
  }).catch(() => false);
  if (!ok) return;
  try {
    await api.deleteTag(editDocId.value, selected.value.path);
    store.markSelected(null);
    store.refresh();
  } catch (e) {
    ElMessage.error(String(e));
  }
}

async function onDuplicate(): Promise<void> {
  if (!selected.value) return;
  try {
    await api.duplicateTag(editDocId.value, selected.value.path);
    store.refresh();
  } catch (e) {
    ElMessage.error(String(e));
  }
}

async function onMove(delta: number): Promise<void> {
  if (!selected.value) return;
  try {
    const path = selected.value.path;
    const siblings = await api.getChildren(editDocId.value, path.slice(0, -1));
    const nameSeg = path[path.length - 1];
    const idx = siblings.findIndex((s) => s.name === (nameSeg as string));
    if (idx < 0) return;
    await api.moveChild(editDocId.value, path, idx + delta);
    store.refresh();
  } catch (e) {
    ElMessage.error(String(e));
  }
}

function onRename(): void {
  onEdit();
}

function onHex(): void {
  hexDialogVisible.value = true;
}

// ---------- region chunk operations ----------

async function regionAdd(): Promise<void> {
  if (activeDocId.value === null) return;
  try {
    await api.regionAddChunk(activeDocId.value, 0, 0);
    store.refresh();
  } catch (e) {
    ElMessage.error(String(e));
  }
}

async function regionRemove(): Promise<void> {
  if (!selected.value) return;
  const seg = selected.value.path[0];
  if (typeof seg !== "object" || !("chunk" in seg)) return;
  try {
    await api.regionRemoveChunk(selected.value.doc_id, seg.chunk.x, seg.chunk.z);
    store.markSelected(null);
    store.refresh();
  } catch (e) {
    ElMessage.error(String(e));
  }
}

async function regionMove(): Promise<void> {
  if (!selected.value) return;
  const seg = selected.value.path[0];
  if (typeof seg !== "object" || !("chunk" in seg)) return;
  try {
    const result = await ElMessageBox.prompt(
      `${t("region.toX")}, ${t("region.toZ")}`,
      t("region.moveChunk"),
    ).catch(() => null);
    if (!result) return;
    const [x, z] = result.value.split(",").map((s: string) => parseInt(s.trim(), 10));
    if (Number.isNaN(x) || Number.isNaN(z)) return;
    await api.regionMoveChunk(selected.value.doc_id, seg.chunk.x, seg.chunk.z, x, z);
    store.refresh();
  } catch (e) {
    ElMessage.error(String(e));
  }
}

function closeTab(id: number): void {
  store.closeDoc(id);
}

function switchLocale(): void {
  locale.value = locale.value === "zh" ? "en" : "zh";
}

function refreshDoc(): void {
  store.refresh();
}

// drag & drop open via tauri's native drag-drop event (carries file paths)
async function setupDragDrop(): Promise<void> {
  const { getCurrentWebview } = await import("@tauri-apps/api/webview");
  await getCurrentWebview().onDragDropEvent(async (event) => {
    if (event.payload.type === "drop") {
      for (const path of event.payload.paths) {
        await openPath(path);
      }
    }
  });
}

// ---------- menu bar ----------

async function onMenuSelect(index: string): Promise<void> {
  if (index.startsWith("recent:")) {
    await openPath(index.slice("recent:".length));
    return;
  }
  switch (index) {
    case "__clear": await clearRecent(); break;
    case "open": await onOpen(); break;
    case "openFolder": await onOpenFolder(); break;
    case "save": await onSave(); break;
    case "saveAs": await onSaveAs(); break;
    case "close": if (activeDocId.value !== null) closeTab(activeDocId.value); break;
    case "undo": await onUndo(); break;
    case "redo": await onRedo(); break;
    case "editValue": onEdit(); break;
    case "rename": onRename(); break;
    case "duplicate": await onDuplicate(); break;
    case "delete": await onDelete(); break;
    case "copySnbt": await onCopySnbt(); break;
    case "pasteSnbt": onSnbtPaste(); break;
    case "copyValue": await onCopyValue(); break;
    case "search": searchDialogVisible.value = true; break;
    case "refresh": refreshDoc(); break;
    case "checkUpdate": await onCheckUpdate(); break;
  }
}

// ---------- context menu (the original's primary interaction path) ----------

interface CtxItem {
  label: string;
  action: () => void;
  danger?: boolean;
  divider?: boolean;
}

const ctx = ref<{ x: number; y: number; items: CtxItem[] } | null>(null);

function onNodeContextmenu(event: MouseEvent, dto: NodeDto): void {
  event.preventDefault();
  store.markSelected(dto);
  syncChecked();
  const items: CtxItem[] = [];
  const isNav = dto.tag_type === "Folder" || dto.tag_type === "File";
  if (checkedNodes.value.length > 1) {
    items.push(
      { label: t("edit.batchEdit"), action: onBatchEdit },
      { label: t("edit.copySnbt"), action: onBatchCopySnbt },
      { label: t("edit.batchDelete"), action: onBatchDelete, danger: true },
      { label: "", action: () => undefined, divider: true },
    );
  }
  if (!isNav && dto.tag_type !== "Chunk") {
    if (dto.expandable) {
      items.push({ label: t("edit.addTag"), action: onAdd });
    }
    if (["ByteArray", "IntArray", "LongArray"].includes(dto.tag_type)) {
      items.push({ label: t("hex.title"), action: onHex });
    }
    items.push(
      { label: t("edit.editValue"), action: onEdit },
      { label: t("edit.editSnbt"), action: onSnbtEdit },
      { label: t("edit.pasteSnbt"), action: onSnbtPaste },
      { label: t("edit.copySnbt"), action: onCopySnbt },
    );
    if (dto.value) {
      items.push({ label: t("edit.copyValue"), action: onCopyValue });
    }
    if (dto.name !== null && dto.path.length > 0) {
      items.push({ label: t("edit.rename"), action: onRename });
    }
    items.push({ label: t("edit.duplicate"), action: onDuplicate });
    if (dto.name !== null && dto.path.length > 0) {
      items.push(
        { label: t("edit.moveUp"), action: () => onMove(-1) },
        { label: t("edit.moveDown"), action: () => onMove(1) },
      );
    }
    if (dto.path.length > 0) {
      if (items.length && !items[items.length - 1].divider) {
        items.push({ label: "", action: () => undefined, divider: true });
      }
      items.push({ label: t("edit.delete"), action: onDelete, danger: true });
    }
  }
  if (dto.tag_type === "Chunk") {
    items.push(
      { label: t("region.removeChunk"), action: regionRemove, danger: true },
      { label: t("region.moveChunk"), action: regionMove },
    );
  }
  if (store.tabs.find((x) => x.id === activeDocId.value)?.isRegion) {
    items.push({ label: t("region.addChunk"), action: regionAdd });
  }
  if (items.length === 0) return;
  const x = Math.min(event.clientX, window.innerWidth - 200);
  const y = Math.min(event.clientY, window.innerHeight - items.length * 28 - 12);
  ctx.value = { x, y, items };
}

function runCtx(item: CtxItem): void {
  ctx.value = null;
  item.action();
}
</script>

<template>
  <div class="layout" @click="ctx = null">
    <el-menu mode="horizontal" class="menubar" :ellipsis="false" @select="onMenuSelect">
      <el-sub-menu index="file">
        <template #title>File</template>
        <el-menu-item index="open">Open…</el-menu-item>
        <el-menu-item index="openFolder">Open Folder…</el-menu-item>
        <el-menu-item v-if="recentFiles.length" disabled divided>{{
          t("recent.title")
        }}</el-menu-item>
        <el-menu-item
          v-for="f in recentFiles"
          :key="f.path"
          :index="'recent:' + f.path"
          :title="f.path"
          >{{ f.name }}</el-menu-item
        >
        <el-menu-item v-if="recentFiles.length" index="__clear" divided>{{
          t("recent.clear")
        }}</el-menu-item>
        <el-menu-item index="save" :disabled="activeDocId === null" divided>Save</el-menu-item>
        <el-menu-item index="saveAs" :disabled="activeDocId === null">Save As…</el-menu-item>
        <el-menu-item index="close" :disabled="activeDocId === null">Close Document</el-menu-item>
      </el-sub-menu>
      <el-sub-menu index="edit">
        <template #title>Edit</template>
        <el-menu-item index="undo" :disabled="activeDocId === null">Undo</el-menu-item>
        <el-menu-item index="redo" :disabled="activeDocId === null">Redo</el-menu-item>
        <el-menu-item index="editValue" :disabled="!canEditSelection" divided>Edit Value…</el-menu-item>
        <el-menu-item index="rename" :disabled="!canEditSelection">Rename…</el-menu-item>
        <el-menu-item index="duplicate" :disabled="!selected">Duplicate</el-menu-item>
        <el-menu-item index="delete" :disabled="!canEditSelection || isRootSelected">Delete</el-menu-item>
        <el-menu-item index="copySnbt" :disabled="!selected" divided>Copy SNBT</el-menu-item>
        <el-menu-item index="pasteSnbt" :disabled="!selected">Paste SNBT…</el-menu-item>
        <el-menu-item index="copyValue" :disabled="!selected?.value">Copy Value</el-menu-item>
      </el-sub-menu>
      <el-sub-menu index="search">
        <template #title>Search</template>
        <el-menu-item index="search" :disabled="activeDocId === null">Search…</el-menu-item>
        <el-menu-item index="refresh" :disabled="activeDocId === null">Refresh</el-menu-item>
      </el-sub-menu>
      <el-sub-menu index="help">
        <template #title>Help</template>
        <el-menu-item index="checkUpdate">Check Updates…</el-menu-item>
      </el-sub-menu>
      <div class="menubar-spacer"></div>
    </el-menu>

    <div class="toolbar">
      <el-tooltip :content="t('app.open')" placement="bottom">
        <el-button size="small" :icon="FolderOpened" @click="onOpen" />
      </el-tooltip>
      <el-tooltip :content="t('app.openFolder')" placement="bottom">
        <el-button size="small" :icon="FolderIcon" @click="onOpenFolder" />
      </el-tooltip>
      <el-tooltip :content="t('app.save')" placement="bottom">
        <el-button size="small" :icon="Document" :disabled="activeDocId === null" @click="onSave" />
      </el-tooltip>
      <el-tooltip :content="t('app.saveAs')" placement="bottom">
        <el-button size="small" :icon="DocumentCopy" :disabled="activeDocId === null" @click="onSaveAs" />
      </el-tooltip>
      <el-divider direction="vertical" />
      <el-tooltip :content="t('app.undo')" placement="bottom">
        <el-button size="small" :icon="RefreshLeft" :disabled="activeDocId === null" @click="onUndo" />
      </el-tooltip>
      <el-tooltip :content="t('app.redo')" placement="bottom">
        <el-button size="small" :icon="RefreshRight" :disabled="activeDocId === null" @click="onRedo" />
      </el-tooltip>
      <el-divider direction="vertical" />
      <el-tooltip :content="t('app.search')" placement="bottom">
        <el-button size="small" :icon="SearchIcon" :disabled="activeDocId === null" @click="searchDialogVisible = true" />
      </el-tooltip>
      <el-tooltip :content="t('app.refresh')" placement="bottom">
        <el-button size="small" :icon="Refresh" :disabled="activeDocId === null" @click="refreshDoc" />
      </el-tooltip>
      <span class="toolbar-spacer"></span>
      <el-select v-model="currentTheme" size="small" style="width: 100px" @change="onThemeChange">
        <el-option v-for="th in ICON_THEMES" :key="th.id" :label="th.label" :value="th.id" />
      </el-select>
      <el-button size="small" @click="switchLocale">中/EN</el-button>
    </div>

    <el-tabs
      v-if="store.tabs.length"
      v-model="store.activeId"
      class="doc-tabs"
      type="card"
      closable
      @tab-remove="closeTab"
    >
      <el-tab-pane v-for="tab in store.tabs" :key="tab.id" :label="tab.title" :name="tab.id" />
    </el-tabs>

    <div v-if="checkedNodes.length" class="batch-bar">
      <span>{{ t("edit.batchSelected", { n: checkedNodes.length }) }}</span>
      <el-button size="small" @click="onBatchEdit">{{ t("edit.batchEdit") }}</el-button>
      <el-button size="small" @click="onBatchCopySnbt">{{ t("edit.copySnbt") }}</el-button>
      <el-button size="small" type="danger" @click="onBatchDelete">{{ t("edit.batchDelete") }}</el-button>
      <el-button size="small" link @click="clearTreeChecked">{{ t("edit.cancel") }}</el-button>
    </div>

    <div class="main-area">
      <NbtTree
        ref="treeRef"
        :doc-id="activeDocId ?? 0"
        :is-region="store.tabs.find((x) => x.id === activeDocId)?.isRegion ?? false"
        :refresh-tick="store.refreshTick"
        @select="store.markSelected"
        @checked="syncChecked"
        @node-contextmenu="onNodeContextmenu"
      />
      <div
        v-if="ctx"
        class="ctx-menu"
        :style="{ left: ctx.x + 'px', top: ctx.y + 'px' }"
        @click.stop
      >
        <template v-for="(item, i) in ctx.items" :key="i">
          <div v-if="item.divider" class="ctx-divider"></div>
          <div v-else class="ctx-item" :class="{ danger: item.danger }" @click="runCtx(item)">
            {{ item.label }}
          </div>
        </template>
      </div>
    </div>

    <div class="statusbar">
      {{ store.tabs.length }} doc(s)
      <span v-if="selected"> — {{ pathDisplay(selected.path) }}</span>
      <span class="statusbar-spacer"></span>
      <span v-if="updateInfo?.update_available" style="color: var(--el-color-warning)">
        {{ t("update.available", { v: updateInfo.latest_version }) }}
      </span>
    </div>

    <EditValueDialog
      v-model:visible="editDialogVisible"
      :doc-id="editDocId"
      :target="selected"
      :mode="editMode"
      :batch-paths="batchPaths"
    />
    <SnbtDialog
      v-model:visible="snbtDialogVisible"
      :doc-id="editDocId"
      :target="selected"
      :mode="snbtMode"
    />
    <HexDialog v-model:visible="hexDialogVisible" :doc-id="editDocId" :target="selected" />
    <SearchDialog v-model:visible="searchDialogVisible" :doc-id="activeDocId ?? 0" @select-all="onSelectAllResults" />

    <el-dialog v-model="updateDialogVisible" :title="t('update.dialogTitle')" width="460px">
      <template v-if="updateInfo">
        <p v-if="updateInfo.update_available">
          {{ t("update.available", { v: updateInfo.latest_version }) }}
          <span style="color: var(--el-text-color-secondary)">
            ({{ t("update.current", { v: updateInfo.current_version }) }})
          </span>
        </p>
        <p v-else>{{ t("update.upToDate", { v: updateInfo.current_version }) }}</p>
        <div class="snbt-box" style="white-space: pre-wrap; max-height: 200px; overflow: auto; font-size: 12px">{{
          updateInfo.notes
        }}</div>
      </template>
      <template #footer>
        <el-button @click="updateDialogVisible = false">{{ t("edit.cancel") }}</el-button>
        <el-button v-if="updateInfo?.update_available" type="primary" @click="openReleasePage">
          {{ t("update.openRelease") }}
        </el-button>
      </template>
    </el-dialog>

    <el-dialog v-model="saveAsVisible" :title="t('app.saveAs')" width="440px">
      <el-form label-width="110px">
        <el-form-item :label="t('save.format')">
          <el-radio-group v-model="saveSnbt">
            <el-radio-button :label="false">{{ t("save.nbt") }}</el-radio-button>
            <el-radio-button :label="true">{{ t("save.snbt") }}</el-radio-button>
          </el-radio-group>
        </el-form-item>
        <template v-if="!saveSnbt">
          <el-form-item :label="t('save.compression')">
            <el-radio-group v-model="saveCompression">
              <el-radio-button label="None">{{ t("save.none") }}</el-radio-button>
              <el-radio-button label="GZip">GZip</el-radio-button>
              <el-radio-button label="ZLib">ZLib</el-radio-button>
            </el-radio-group>
          </el-form-item>
          <el-form-item :label="t('save.bigEndian')">
            <el-switch v-model="saveBigEndian" />
            <span style="margin-left: 8px; font-size: 12px; color: var(--el-text-color-secondary)">
              {{ saveBigEndian ? t("save.bigEndian") : t("save.littleEndian") }}
            </span>
          </el-form-item>
          <el-form-item :label="t('save.bedrockHeader')">
            <el-switch v-model="saveBedrockHeader" />
          </el-form-item>
        </template>
        <template v-else>
          <el-form-item :label="t('save.expanded')">
            <el-switch v-model="saveMinified" />
            <span style="margin-left: 8px; font-size: 12px; color: var(--el-text-color-secondary)">
              {{ saveMinified ? t("save.minified") : t("save.expanded") }}
            </span>
          </el-form-item>
          <el-form-item label="JSON">
            <el-switch v-model="saveJson" />
          </el-form-item>
        </template>
      </el-form>
      <template #footer>
        <el-button @click="saveAsVisible = false">{{ t("edit.cancel") }}</el-button>
        <el-button type="primary" @click="confirmSaveAs">{{ t("edit.save") }}</el-button>
      </template>
    </el-dialog>
  </div>
</template>
