<script setup lang="ts">
import { ref, watch } from "vue";
import { ElMessage } from "element-plus";
import { api, pathKey, type NodeDto, type PathSeg } from "@/api";
import { useDocsStore } from "@/stores/docs";
import { tagIconSvg } from "@/theme/icons";

const props = defineProps<{ docId: number; isRegion: boolean; refreshTick: number }>();
const emit = defineEmits<{
  (e: "select", node: NodeDto): void;
  (e: "moved"): void;
  (e: "checked"): void;
}>();

const store = useDocsStore();
const treeKey = ref(0);
const expandedKeys = ref<string[]>([]);
/** controlled checked keys (multi-select), mirrored to checkedDtos */
const checkedKeys = ref<string[]>([]);
/** dto by tree key for checked nodes (multi-select) */
const checkedDtos = ref<Map<string, NodeDto>>(new Map());

interface TreeItem {
  key: string;
  isLeaf: boolean;
  dto: NodeDto;
}

interface TreeNode {
  level: number;
  data: TreeItem;
}

const nodeToItem = (dto: NodeDto): TreeItem => ({
  key: pathKey(dto.tree_path),
  isLeaf: !dto.expandable,
  dto,
});

// English plural like the original UI: [1 entry] / [18 entries], [1 int] / [4 ints]
function plural(n: number, word: string): string {
  if (n === 1) return word;
  return word === "entry" ? "entries" : word + "s";
}

/** Value part after "name: ", mirroring the original tree labels. */
function labelRest(dto: NodeDto): string {
  switch (dto.tag_type) {
    case "Compound":
      return `[${dto.child_count} ${plural(dto.child_count, "entry")}]`;
    case "List": {
      const elem = dto.list_element_type ?? "end";
      return `[${dto.child_count} ${plural(dto.child_count, elem)}]`;
    }
    case "ByteArray":
    case "IntArray":
    case "LongArray":
      return dto.value ? `[${dto.value}]` : "";
    case "Folder":
    case "File":
    case "Chunk":
      return dto.value ?? "";
    default:
      return dto.value ?? "";
  }
}

async function loadChildren(node: unknown, resolve: (items: TreeItem[]) => void): Promise<void> {
  const treeNode = node as { level: number; data?: TreeItem };
  try {
    if (treeNode.level === 0) {
      const roots = await api.getRoot(props.docId);
      const rootDto = roots[0];
      if (props.isRegion) {
        // region docs list chunks directly under the virtual root
        resolve(roots.map(nodeToItem));
        return;
      }
      // like the original: the root node itself is shown (file-name labeled)
      // and expands to its children
      if (!rootDto.tree_path.length) {
        emit("select", rootDto);
      }
      resolve(roots.map(nodeToItem));
    } else {
      const dto = treeNode.data!.dto;
      if (dto.tag_type === "Chunk") {
        const seg = dto.tree_path[0];
        if (typeof seg === "object" && "chunk" in seg) {
          await api.regionLoadChunk(dto.doc_id, seg.chunk.x, seg.chunk.z);
        }
      }
      // routing rules:
      // - Folder/File nav nodes: ask the tree root document with the
      //   folder-view path (the folder branch strips File segments)
      // - child-document root (path empty, tree_path prefixed): ask the child
      //   document with an empty path → returns the root's children
      // - everything else: ask the owning document with its edit path
      let reqDoc: number;
      let reqPath: PathSeg[];
      if (dto.tag_type === "Folder" || dto.tag_type === "File") {
        reqDoc = props.docId;
        reqPath = dto.tree_path;
      } else if (dto.path.length === 0 && dto.tree_path.length > 0) {
        reqDoc = dto.doc_id;
        reqPath = [];
      } else {
        reqDoc = dto.doc_id || props.docId;
        reqPath = dto.path;
      }
      const children = await api.getChildren(reqDoc, reqPath);
      resolve(children.map(nodeToItem));
    }
  } catch (e) {
    // surface lazy-load failures instead of silently rendering an empty tree
    ElMessage.error(`tree load failed: ${String(e)}`);
    console.error("load children failed", e);
    resolve([]);
  }
}

// rebuild synchronously; restoring expanded keys afterwards perturbs the
// freshly-mounted lazy tree and intermittently swallows the root load
watch(
  () => props.refreshTick,
  () => {
    treeKey.value++;
    store.refresh();
  },
);

// switching documents rebuilds the tree from scratch: stale lazy nodes from
// the previous document would otherwise shadow the new document's content
watch(
  () => props.docId,
  () => {
    expandedKeys.value = [];
    checkedKeys.value = [];
    checkedDtos.value = new Map();
    treeKey.value++;
  },
);

function onNodeExpand(data: TreeItem, expanded: boolean): void {
  const set = new Set(expandedKeys.value);
  if (expanded) set.add(data.key);
  else set.delete(data.key);
  expandedKeys.value = [...set];
}

function onNodeClick(data: TreeItem): void {
  store.markSelected(data.dto);
  emit("select", data.dto);
}

// ---------- multi-select (checkboxes) ----------

function onCheckChange(data: TreeItem, checked: boolean): void {
  if (checked) {
    checkedDtos.value.set(data.key, data.dto);
    if (!checkedKeys.value.includes(data.key)) checkedKeys.value = [...checkedKeys.value, data.key];
  } else {
    checkedDtos.value.delete(data.key);
    checkedKeys.value = checkedKeys.value.filter((k) => k !== data.key);
  }
  // trigger reactivity on the map
  checkedDtos.value = new Map(checkedDtos.value);
  emit("checked");
}

function clearChecked(): void {
  checkedKeys.value = [];
  checkedDtos.value = new Map();
  emit("checked");
}

function getCheckedDtos(): NodeDto[] {
  return [...checkedDtos.value.values()];
}

/** External injection (e.g. select-all search results): registers hits as
 * checked nodes with their edit path + owning doc. */
function setCheckedPaths(hits: { path: PathSeg[]; doc_id: number }[]): void {
  const keys: string[] = [];
  const dtos = new Map<string, NodeDto>();
  for (const hit of hits) {
    // search hits carry the edit path; synthesize the tree key from it
    const key = pathKey(hit.path) + "@" + hit.doc_id;
    const existing = checkedDtos.value.get(key);
    const nameSeg = hit.path[hit.path.length - 1];
    const name = typeof nameSeg === "string" ? nameSeg : null;
    keys.push(key);
    dtos.set(key, existing ?? {
      path: hit.path,
      tree_path: hit.path,
      doc_id: hit.doc_id,
      name,
      tag_type: "?",
      list_element_type: null,
      value: null,
      child_count: 0,
      expandable: false,
    });
  }
  checkedKeys.value = keys;
  checkedDtos.value = dtos;
  emit("checked");
}

defineExpose({ getCheckedDtos, clearChecked, setCheckedPaths });

// ---------- drag & drop move ----------

function isDescendantPath(ancestor: NodeDto, node: NodeDto): boolean {
  const a = pathKey(ancestor.path);
  const b = pathKey(node.path);
  return a.length > 0 && b.startsWith(a);
}

function allowDrop(draggingNode: TreeNode, dropNode: TreeNode, type: "before" | "after" | "inside"): boolean {
  const dragging = draggingNode.data.dto;
  const drop = dropNode.data.dto;
  // root has no siblings to drop beside
  if (type !== "inside" && drop.path.length === 0) return false;
  // cannot drop a node into itself or its descendants
  if (isDescendantPath(dragging, drop)) return false;
  if (type === "inside") {
    // only containers accept children (chunks must be loaded)
    return drop.expandable;
  }
  return true;
}

async function onNodeDrop(draggingNode: TreeNode, dropNode: TreeNode, type: "before" | "after" | "inside"): Promise<void> {
  const dragging = draggingNode.data.dto;
  const drop = dropNode.data.dto;
  try {
    if (type === "inside") {
      await api.moveTag(props.docId, dragging.path, drop.path, drop.child_count);
    } else {
      const parentPath = drop.path.slice(0, -1);
      // find the drop position among the siblings
      const siblings = await api.getChildren(props.docId, parentPath);
      let index = siblings.findIndex((s) => pathKey(s.path) === pathKey(drop.path));
      if (type === "after") index += 1;
      await api.moveTag(props.docId, dragging.path, parentPath, Math.max(0, index));
    }
    store.refresh();
    emit("moved");
  } catch (e) {
    ElMessage.error(String(e));
  }
}
</script>

<template>
  <!-- el-tree (not el-tree-v2): the virtualized tree has no lazy/load support -->
  <div class="tree-container">
    <el-tree
      :key="treeKey"
      node-key="key"
      lazy
      :load="loadChildren"
      :default-expanded-keys="expandedKeys"
      :default-checked-keys="checkedKeys"
      show-checkbox
      check-strictly
      draggable
      :allow-drop="allowDrop"
      @node-expand="onNodeExpand"
      @node-click="onNodeClick"
      @check-change="onCheckChange"
      @node-drop="onNodeDrop"
    >
      <template #default="{ data }">
        <span class="node-label">
          <span class="node-icon" v-html="tagIconSvg(data.dto.tag_type)"></span>
          <span class="node-name">{{ data.dto.name ?? "" }}{{ labelRest(data.dto) ? ":" : "" }}</span>
          <span class="node-value">{{ labelRest(data.dto) }}</span>
        </span>
      </template>
    </el-tree>
  </div>
</template>
