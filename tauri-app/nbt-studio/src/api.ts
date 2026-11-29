// Typed wrappers around the Tauri IPC commands.

export type PathSeg =
  | string
  | number
  | { chunk: { x: number; z: number } }
  | { file: string };

export interface NodeDto {
  /// edit path: valid for commands against doc_id (empty for nav-only nodes)
  path: PathSeg[];
  /// display path for tree keys (includes file segments in folder docs)
  tree_path: PathSeg[];
  /// document that owns this node
  doc_id: number;
  name: string | null;
  tag_type: string;
  /// list element type (lowercase, e.g. "int") — mirrors the original "[N int]"
  list_element_type: string | null;
  value: string | null;
  child_count: number;
  expandable: boolean;
}

export interface OpenedDoc {
  id: number;
  title: string;
  is_region: boolean;
  can_save: boolean;
  has_unsaved_changes: boolean;
  root: NodeDto;
  children: NodeDto[];
}

export interface DocInfo {
  id: number;
  title: string;
  is_region: boolean;
  can_save: boolean;
  has_unsaved_changes: boolean;
  can_undo: boolean;
  can_redo: boolean;
}

export interface TagInput {
  tag_type: string;
  value: unknown | null;
}

export interface SaveSettings {
  snbt: boolean;
  minified: boolean;
  json: boolean;
  compression: string;
  big_endian: boolean;
  bedrock_header: boolean;
}

export interface SearchQuery {
  text: string;
  regex: boolean;
  match_name: boolean;
  match_value: boolean;
  case_sensitive: boolean;
}

export interface SearchHit {
  path: PathSeg[];
  doc_id: number;
  name: string | null;
  tag_type: string;
}

export interface RecentFile {
  path: string;
  name: string;
  opened_at: number;
}

export interface UpdateInfo {
  current_version: string;
  latest_version: string;
  update_available: boolean;
  release_url: string;
  notes: string;
  assets: { name: string; url: string }[];
}

export interface ArraySlice {
  total: number;
  start: number;
  values: string[];
}

const invoke = <T>(cmd: string, args?: Record<string, unknown>): Promise<T> =>
  window.__TAURI_INTERNALS__.invoke(cmd, args) as Promise<T>;

// encode PathSeg the way serde expects (untagged: string | number | {chunk:{x,z}})
function segRpc(seg: PathSeg): unknown {
  if (typeof seg === "string") return seg;
  if (typeof seg === "number") return seg;
  if ("chunk" in seg) return { x: seg.chunk.x, z: seg.chunk.z };
  return { file: seg.file };
}

function pathRpc(path: PathSeg[]): unknown[] {
  return path.map(segRpc);
}

export const api = {
  openFile: (path: string) => invoke<OpenedDoc>("open_file", { path }),
  closeDocument: (id: number) => invoke<void>("close_document", { id }),
  getDocInfo: (id: number) => invoke<DocInfo>("get_doc_info", { id }),
  getRoot: (id: number) => invoke<NodeDto[]>("get_root", { id }),
  getChildren: (id: number, path: PathSeg[]) =>
    invoke<NodeDto[]>("get_children_cmd", { id, path: pathRpc(path) }),
  setValue: (id: number, path: PathSeg[], input: TagInput) =>
    invoke<void>("set_value", { id, path: pathRpc(path), input }),
  renameTag: (id: number, path: PathSeg[], newName: string) =>
    invoke<void>("rename_tag", { id, path: pathRpc(path), newName }),
  addChild: (id: number, path: PathSeg[], name: string | null, input: TagInput) =>
    invoke<PathSeg[]>("add_child", { id, path: pathRpc(path), name, input }),
  deleteTag: (id: number, path: PathSeg[]) =>
    invoke<void>("delete_tag", { id, path: pathRpc(path) }),
  moveChild: (id: number, path: PathSeg[], toIndex: number) =>
    invoke<void>("move_child", { id, path: pathRpc(path), toIndex }),
  moveTag: (id: number, srcPath: PathSeg[], destParent: PathSeg[], destIndex: number) =>
    invoke<void>("move_tag_cmd", {
      id,
      srcPath: pathRpc(srcPath),
      destParent: pathRpc(destParent),
      destIndex,
    }),
  deleteTags: (id: number, paths: PathSeg[][]) =>
    invoke<number>("delete_tags", { id, paths: paths.map(pathRpc) }),
  setValues: (id: number, paths: PathSeg[][], input: TagInput) =>
    invoke<[number, number]>("set_values", { id, paths: paths.map(pathRpc), input }),
  moveTags: (id: number, srcPaths: PathSeg[][], destParent: PathSeg[]) =>
    invoke<number>("move_tags", { id, srcPaths: srcPaths.map(pathRpc), destParent: pathRpc(destParent) }),
  listRecentFiles: () => invoke<RecentFile[]>("list_recent_files"),
  clearRecentFiles: () => invoke<void>("clear_recent_files"),
  checkUpdate: () => invoke<UpdateInfo>("check_update"),
  getAppVersion: () => invoke<string>("get_app_version"),
  duplicateTag: (id: number, path: PathSeg[]) =>
    invoke<PathSeg[]>("duplicate_tag", { id, path: pathRpc(path) }),
  getSnbt: (id: number, path: PathSeg[], expanded: boolean, named: boolean) =>
    invoke<string>("get_snbt", { id, path: pathRpc(path), expanded, named }),
  editSnbt: (id: number, path: PathSeg[], snbt: string) =>
    invoke<void>("edit_snbt", { id, path: pathRpc(path), snbt }),
  pasteSnbt: (id: number, path: PathSeg[], snbt: string) =>
    invoke<PathSeg[]>("paste_snbt", { id, path: pathRpc(path), snbt }),
  getArraySlice: (id: number, path: PathSeg[], start: number, count: number) =>
    invoke<ArraySlice>("get_array_slice", { id, path: pathRpc(path), start, count }),
  setArrayElement: (id: number, path: PathSeg[], index: number, value: string) =>
    invoke<void>("set_array_element", { id, path: pathRpc(path), index, value }),
  search: (id: number, query: SearchQuery) =>
    invoke<SearchHit[]>("search", { id, query }),
  undo: (id: number) => invoke<boolean>("undo_cmd", { id }),
  redo: (id: number) => invoke<boolean>("redo_cmd", { id }),
  save: (id: number) => invoke<boolean>("save_document_cmd", { id }),
  saveAs: (id: number, path: string, settings: SaveSettings | null) =>
    invoke<void>("save_as_document", { id, path, settings }),
  regionLoadChunk: (id: number, x: number, z: number) =>
    invoke<{ loaded: boolean; external: boolean; corrupt: boolean }>("region_load_chunk", { id, x, z }),
  regionAddChunk: (id: number, x: number, z: number) =>
    invoke<void>("region_add_chunk", { id, x, z }),
  regionRemoveChunk: (id: number, x: number, z: number) =>
    invoke<void>("region_remove_chunk", { id, x, z }),
  regionMoveChunk: (id: number, fromX: number, fromZ: number, toX: number, toZ: number) =>
    invoke<void>("region_move_chunk", { id, fromX, fromZ, toX, toZ }),
};

// ---------- tree key helpers ----------

export function pathKey(path: PathSeg[]): string {
  return path
    .map((seg) => {
      if (typeof seg === "string") return `n:${seg}`;
      if (typeof seg === "number") return `i:${seg}`;
      if ("chunk" in seg) return `c:${seg.chunk.x},${seg.chunk.z}`;
      return `f:${seg.file}`;
    })
    .join("/");
}

export function parentPath(path: PathSeg[]): PathSeg[] {
  return path.slice(0, -1);
}

export function pathDisplay(path: PathSeg[]): string {
  return path
    .map((seg) => {
      if (typeof seg === "string") return seg;
      if (typeof seg === "number") return `[${seg}]`;
      if ("chunk" in seg) return `chunk(${seg.chunk.x},${seg.chunk.z})`;
      return seg.file;
    })
    .join(".");
}

// ---------- dialog plugin helpers ----------

export async function pickOpenFile(): Promise<string | null> {
  const { open } = await import("@tauri-apps/plugin-dialog");
  const result = await open({
    multiple: false,
    filters: [
      {
        name: "NBT / Region",
        extensions: ["nbt", "dat", "mca", "mcr", "snbt", "json", "mcstructure", "litematic", "schem", "construction"],
      },
      { name: "All files", extensions: ["*"] },
    ],
  });
  return typeof result === "string" ? result : null;
}

export async function pickOpenFolder(): Promise<string | null> {
  const { open } = await import("@tauri-apps/plugin-dialog");
  const result = await open({ directory: true, multiple: false });
  return typeof result === "string" ? result : null;
}

export async function pickSaveFile(defaultName: string): Promise<string | null> {
  const { save } = await import("@tauri-apps/plugin-dialog");
  return await save({ defaultPath: defaultName });
}

export async function copyText(text: string): Promise<void> {
  const { writeText } = await import("@tauri-apps/plugin-clipboard-manager");
  await writeText(text);
}

export async function openUrl(url: string): Promise<void> {
  const { openUrl } = await import("@tauri-apps/plugin-opener");
  await openUrl(url);
}
