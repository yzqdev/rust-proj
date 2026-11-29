//! Tauri IPC commands. All state lives in a Mutex<HashMap<u64, Document>>.

use crate::model::*;
use fnbt::snbt::{to_snbt_named, SnbtOptions};
use fnbt::{Compression, ExportSettings, NbtCompound, NbtError, NbtList, NbtTag, NbtTagType};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{Manager, State};

const RECENT_MAX: usize = 15;

#[derive(Serialize, Deserialize, Clone)]
pub struct RecentFile {
    pub path: String,
    pub name: String,
    pub opened_at: u64,
}

fn recent_file_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("recent.json"))
}

fn load_recent(app: &tauri::AppHandle) -> Vec<RecentFile> {
    let Ok(path) = recent_file_path(app) else {
        return Vec::new();
    };
    std::fs::read(&path)
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default()
}

fn save_recent(app: &tauri::AppHandle, files: &[RecentFile]) -> Result<(), String> {
    let path = recent_file_path(app)?;
    let data = serde_json::to_vec_pretty(files).map_err(|e| e.to_string())?;
    std::fs::write(path, data).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_recent_files(app: tauri::AppHandle) -> CmdResult<Vec<RecentFile>> {
    Ok(load_recent(&app))
}

#[tauri::command]
pub fn push_recent_file(app: tauri::AppHandle, path: String) -> CmdResult<()> {
    let mut files = load_recent(&app);
    files.retain(|f| f.path != path);
    let name = PathBuf::from(&path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.clone());
    files.insert(
        0,
        RecentFile {
            path,
            name,
            opened_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
        },
    );
    files.truncate(RECENT_MAX);
    save_recent(&app, &files)
}

#[tauri::command]
pub fn clear_recent_files(app: tauri::AppHandle) -> CmdResult<()> {
    save_recent(&app, &[])
}

// ---------- update check ----------

#[tauri::command]
pub fn check_update() -> CmdResult<crate::updater::UpdateInfo> {
    let current = env!("CARGO_PKG_VERSION");
    crate::updater::check_update(current).map_err(err)
}

#[tauri::command]
pub fn get_app_version() -> CmdResult<String> {
    Ok(env!("CARGO_PKG_VERSION").to_string())
}

pub struct AppState {
    pub documents: Mutex<HashMap<u64, Document>>,
    pub next_id: Mutex<u64>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            documents: Mutex::new(HashMap::new()),
            next_id: Mutex::new(1),
        }
    }
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

type CmdResult<T> = Result<T, String>;

fn with_doc<T>(
    state: &State<AppState>,
    id: u64,
    f: impl FnOnce(&mut Document) -> Result<T, NbtError>,
) -> CmdResult<T> {
    let mut docs = state.documents.lock().unwrap();
    let doc = docs
        .get_mut(&id)
        .ok_or_else(|| format!("No document with id {id}"))?;
    f(doc).map_err(err)
}

// ---------- document lifecycle ----------

#[derive(Serialize)]
pub struct OpenedDoc {
    pub id: u64,
    pub title: String,
    pub is_region: bool,
    pub can_save: bool,
    pub has_unsaved_changes: bool,
    pub root: NodeDto,
    pub children: Vec<NodeDto>,
}

#[tauri::command]
pub fn open_file(app: tauri::AppHandle, state: State<AppState>, path: String) -> CmdResult<OpenedDoc> {
    let path_buf = PathBuf::from(&path);
    let (file_path, kind) = crate::model::open_file(&path_buf).map_err(err)?;
    let mut docs = state.documents.lock().unwrap();
    let id = {
        let mut next = state.next_id.lock().unwrap();
        *next += 1;
        *next
    };
    let mut doc = Document {
        id,
        path: file_path,
        has_unsaved_changes: false,
        kind,
        undo: UndoHistory::default(),
    };
    let root = root_nodes(&doc).pop().unwrap();
    let children = get_children(&doc, id, &[]).unwrap_or_default();
    let title = doc.file_title();
    let is_region = matches!(doc.kind, DocKind::Region { .. });
    let can_save = doc.can_save();
    docs.insert(id, doc);
    drop(docs);
    let _ = push_recent_file(app, path);
    Ok(OpenedDoc {
        id,
        title,
        is_region,
        can_save,
        has_unsaved_changes: false,
        root,
        children,
    })
}

#[tauri::command]
pub fn close_document(state: State<AppState>, id: u64) -> CmdResult<()> {
    let mut docs = state.documents.lock().unwrap();
    // closing a folder closes its registered child documents too
    let mut to_close: Vec<u64> = Vec::new();
    if let Some(doc) = docs.get(&id) {
        if let DocKind::Folder { loaded_files } = &doc.kind {
            to_close.extend(loaded_files.values().copied());
        }
    }
    docs.remove(&id);
    for child_id in to_close {
        docs.remove(&child_id);
    }
    Ok(())
}

#[derive(Serialize)]
pub struct DocInfo {
    pub id: u64,
    pub title: String,
    pub is_region: bool,
    pub can_save: bool,
    pub has_unsaved_changes: bool,
    pub can_undo: bool,
    pub can_redo: bool,
}

fn doc_info(doc: &Document) -> DocInfo {
    DocInfo {
        id: doc.id,
        title: doc.file_title(),
        is_region: matches!(doc.kind, DocKind::Region { .. }),
        can_save: doc.can_save(),
        has_unsaved_changes: doc.has_unsaved_changes,
        can_undo: doc.undo.can_undo(),
        can_redo: doc.undo.can_redo(),
    }
}

#[tauri::command]
pub fn get_doc_info(state: State<AppState>, id: u64) -> CmdResult<DocInfo> {
    let docs = state.documents.lock().unwrap();
    let doc = docs.get(&id).ok_or_else(|| format!("No document with id {id}"))?;
    Ok(doc_info(doc))
}

// ---------- tree ----------

#[tauri::command]
pub fn get_root(state: State<AppState>, id: u64) -> CmdResult<Vec<NodeDto>> {
    let docs = state.documents.lock().unwrap();
    let doc = docs.get(&id).ok_or_else(|| format!("No document with id {id}"))?;
    Ok(root_nodes(doc))
}

#[tauri::command]
pub fn get_children_cmd(state: State<AppState>, id: u64, path: Vec<PathSeg>) -> CmdResult<Vec<NodeDto>> {
    let mut docs = state.documents.lock().unwrap();
    let doc = docs.get(&id).ok_or_else(|| format!("No document with id {id}"))?;
    if doc.is_folder() {
        folder_children(&state, &mut docs, id, &path)
    } else {
        get_children(doc, id, &path).map_err(err)
    }
}

/// Folder document children: the leading `File` segments navigate into the
/// directory tree; when they reach a file, it is opened lazily as its own
/// document and its root children are returned (C# FolderNode semantics).
fn folder_children(
    state: &AppState,
    docs: &mut HashMap<u64, Document>,
    folder_id: u64,
    path: &[PathSeg],
) -> CmdResult<Vec<NodeDto>> {
    let folder_path = docs
        .get(&folder_id)
        .ok_or_else(|| format!("No document with id {folder_id}"))?
        .path
        .clone()
        .ok_or_else(|| "Folder has no path".to_string())?;

    // split leading File segments from the rest
    let mut file_segs: Vec<PathSeg> = Vec::new();
    let mut rest: &[PathSeg] = path;
    for seg in path {
        if matches!(seg, PathSeg::File { .. }) {
            file_segs.push(seg.clone());
            rest = &rest[1..];
        } else {
            break;
        }
    }

    if rest.is_empty() {
        // the whole path is file segments: last segment decides dir vs file
        let Some(PathSeg::File { file: last_file_name }) = file_segs.last().cloned() else {
            // folder root: list the directory itself
            return Ok(scan_dir(&folder_path, &[], folder_id));
        };
        let child_path = folder_child_path(&folder_path, &file_segs)
            .ok_or_else(|| "Invalid folder path".to_string())?;
        if child_path.is_dir() {
            return Ok(scan_dir(&child_path, path, folder_id));
        }
        // openable file: lazily register its document and show its root
        let child_id = register_child_doc(state, docs, folder_id, &child_path)?;
        let child_doc = docs
            .get(&child_id)
            .ok_or_else(|| format!("Child document {child_id} vanished"))?;
        let mut children = root_nodes(child_doc);
        prefix_tree_paths(&mut children, path);
        // label the root with the file name, like the original tree
        if let Some(root_dto) = children.first_mut() {
            if root_dto.name.as_deref().map(str::is_empty).unwrap_or(true) {
                root_dto.name = Some(last_file_name);
            }
        }
        return Ok(children);
    }

    // path continues inside a child document's content
    let child_path = folder_child_path(&folder_path, &file_segs)
        .ok_or_else(|| "Invalid folder path".to_string())?;
    let child_id = register_child_doc(state, docs, folder_id, &child_path)?;
    let child_doc = docs
        .get(&child_id)
        .ok_or_else(|| format!("Child document {child_id} vanished"))?;
    let mut children = get_children(child_doc, child_id, &rest).map_err(err)?;
    prefix_tree_paths(&mut children, path);
    Ok(children)
}

fn prefix_tree_paths(children: &mut [NodeDto], prefix: &[PathSeg]) {
    for dto in children.iter_mut() {
        let mut tp = prefix.to_vec();
        tp.extend(dto.tree_path.drain(..));
        dto.tree_path = tp;
    }
}

/// Opens a child file as its own document and registers it under the folder.
/// Repeated requests reuse the already-registered document.
fn register_child_doc(
    state: &AppState,
    docs: &mut HashMap<u64, Document>,
    folder_id: u64,
    child_path: &PathBuf,
) -> CmdResult<u64> {
    // check the folder's cache first
    let cached = docs.get(&folder_id).and_then(|d| match &d.kind {
        DocKind::Folder { loaded_files } => loaded_files.get(child_path).copied(),
        _ => None,
    });
    if let Some(id) = cached {
        return Ok(id);
    }
    let (file_path, kind) = crate::model::open_file(child_path).map_err(err)?;
    let new_id = {
        let mut next = state.next_id.lock().unwrap();
        *next += 1;
        *next
    };
    docs.insert(
        new_id,
        Document {
            id: new_id,
            path: file_path,
            has_unsaved_changes: false,
            kind,
            undo: UndoHistory::default(),
        },
    );
    if let Some(folder) = docs.get_mut(&folder_id) {
        if let DocKind::Folder { loaded_files } = &mut folder.kind {
            loaded_files.insert(child_path.clone(), new_id);
        }
    }
    Ok(new_id)
}

// ---------- editing ----------

/// Value input for creating/scalar-editing tags. `value` is a JSON scalar;
/// arrays are handled through dedicated commands.
#[derive(Deserialize)]
pub struct TagInput {
    pub tag_type: String,
    pub value: Option<serde_json::Value>,
}

fn parse_scalar(tag_type: &str, value: &serde_json::Value) -> Result<NbtTag, String> {
    let t = tag_type.to_uppercase();
    match t.as_str() {
        "BYTE" => Ok(NbtTag::Byte(
            serde_json::from_value::<i8>(value.clone()).map_err(|e| e.to_string())?,
        )),
        "SHORT" => Ok(NbtTag::Short(
            serde_json::from_value::<i16>(value.clone()).map_err(|e| e.to_string())?,
        )),
        "INT" => Ok(NbtTag::Int(
            serde_json::from_value::<i32>(value.clone()).map_err(|e| e.to_string())?,
        )),
        "LONG" => Ok(NbtTag::Long(
            serde_json::from_value::<i64>(value.clone()).map_err(|e| e.to_string())?,
        )),
        "FLOAT" => Ok(NbtTag::Float(
            serde_json::from_value::<f32>(value.clone()).map_err(|e| e.to_string())?,
        )),
        "DOUBLE" => Ok(NbtTag::Double(
            serde_json::from_value::<f64>(value.clone()).map_err(|e| e.to_string())?,
        )),
        "STRING" => Ok(NbtTag::String(
            serde_json::from_value::<String>(value.clone()).map_err(|e| e.to_string())?,
        )),
        _ => Err(format!("Unsupported value type: {tag_type}")),
    }
}

#[tauri::command]
pub fn set_value(state: State<AppState>, id: u64, path: Vec<PathSeg>, input: TagInput) -> CmdResult<()> {
    let new_tag = parse_scalar(&input.tag_type, input.value.as_ref().unwrap_or(&serde_json::Value::Null))
        .map_err(err)?;
    with_doc(&state, id, |doc| {
        perform_tag_edit(doc, &path, "Edit value".into(), |doc| {
            let tag = resolve_mut(doc, &path)
                .ok_or_else(|| NbtError::Argument("Node not found".into()))?;
            *tag = new_tag;
            Ok(())
        })
    })
}

#[tauri::command]
pub fn rename_tag(state: State<AppState>, id: u64, path: Vec<PathSeg>, new_name: String) -> CmdResult<()> {
    // path points at the tag; the parent compound entry name is the last segment
    let (parent_path, old_name) = match path.split_last() {
        Some((PathSeg::Name(n), parent)) => (parent.to_vec(), n.clone()),
        _ => return Err("Node is not a named compound entry".into()),
    };
    with_doc(&state, id, |doc| {
        let parent_snapshot_path = parent_path.clone();
        perform_tag_edit(doc, &parent_snapshot_path, format!("Rename to {new_name}"), |doc| {
            let parent = resolve_mut(doc, &parent_path)
                .ok_or_else(|| NbtError::Argument("Parent not found".into()))?;
            let compound = parent
                .as_compound_mut()
                .ok_or_else(|| NbtError::Argument("Parent is not a compound".into()))?;
            compound.rename(&old_name, &new_name)?;
            Ok(())
        })
    })
}

#[tauri::command]
pub fn add_child(
    state: State<AppState>,
    id: u64,
    path: Vec<PathSeg>,
    name: Option<String>,
    input: TagInput,
) -> CmdResult<Vec<PathSeg>> {
    // build the new tag first (scalars now, containers as empty)
    let new_tag = build_tag(&input).map_err(err)?;
    with_doc(&state, id, |doc| {
        let parent = resolve_mut(doc, &path)
            .ok_or_else(|| NbtError::Argument("Parent not found".into()))?;
        // decide the child path segment before mutating
        let seg = match (&*parent, name) {
            (NbtTag::Compound(_), name) => {
                let auto = get_automatic_name(parent.as_compound().unwrap(), name.as_deref(), new_tag.tag_type());
                PathSeg::Name(auto)
            }
            (NbtTag::List(l), _) => {
                if l.len() > 0 && l.list_type() != new_tag.tag_type() {
                    return Err(NbtError::Argument(format!(
                        "Items in this list must be of type {:?}",
                        l.list_type()
                    )));
                }
                PathSeg::Index(l.len())
            }
            _ => return Err(NbtError::Argument("Parent is not a container".into())),
        };
        let mut child_path = path.clone();
        child_path.push(seg.clone());
        perform_tag_edit(doc, &child_path, "Add tag".into(), |doc| {
            let parent = resolve_mut(doc, &path)
                .ok_or_else(|| NbtError::Argument("Parent not found".into()))?;
            match parent {
                NbtTag::Compound(c) => {
                    let seg_name = match &seg {
                        PathSeg::Name(n) => n.clone(),
                        _ => unreachable!(),
                    };
                    c.add(seg_name, new_tag)?;
                }
                NbtTag::List(l) => l.add(new_tag),
                _ => unreachable!(),
            }
            Ok(())
        })?;
        Ok(child_path)
    })
}

fn build_tag(input: &TagInput) -> Result<NbtTag, NbtError> {
    let t = input.tag_type.to_uppercase();
    match t.as_str() {
        "BYTE" | "SHORT" | "INT" | "LONG" | "FLOAT" | "DOUBLE" | "STRING" => {
            let value = input.value.clone().unwrap_or(serde_json::Value::Null);
            parse_scalar(&t, &value).map_err(NbtError::Format)
        }
        "COMPOUND" => Ok(NbtTag::Compound(NbtCompound::new())),
        "LIST" => Ok(NbtTag::List(NbtList::new())),
        "BYTE_ARRAY" => Ok(NbtTag::ByteArray(Vec::new())),
        "INT_ARRAY" => Ok(NbtTag::IntArray(Vec::new())),
        "LONG_ARRAY" => Ok(NbtTag::LongArray(Vec::new())),
        _ => Err(NbtError::Argument(format!("Unsupported tag type: {}", input.tag_type))),
    }
}

#[tauri::command]
pub fn move_tag_cmd(
    state: State<AppState>,
    id: u64,
    src_path: Vec<PathSeg>,
    dest_parent: Vec<PathSeg>,
    dest_index: usize,
) -> CmdResult<()> {
    with_doc(&state, id, |doc| {
        move_tag(doc, &src_path, &dest_parent, dest_index).map(|_| ())
    })
}

/// Deletes multiple tags in one undoable batch.
#[tauri::command]
pub fn delete_tags(state: State<AppState>, id: u64, paths: Vec<Vec<PathSeg>>) -> CmdResult<usize> {
    with_doc(&state, id, |doc| {
        let mut entries: Vec<UndoEntry> = Vec::new();
        for path in &paths {
            let before = snapshot(doc, path);
            if matches!(before, EditState::Missing) {
                continue;
            }
            apply_edit_state(doc, path, &EditState::Missing)?;
            entries.push(UndoEntry::Tag {
                path: path.clone(),
                before,
                after: EditState::Missing,
                description: "Batch delete".into(),
            });
        }
        let count = entries.len();
        if count > 0 {
            doc.has_unsaved_changes = true;
            doc.undo.push(UndoEntry::Batch(entries));
        }
        Ok(count)
    })
}

/// Sets the same scalar value on multiple tags of a matching type.
/// Returns (updated, skipped) — tags whose type does not match are skipped.
#[tauri::command]
pub fn set_values(
    state: State<AppState>,
    id: u64,
    paths: Vec<Vec<PathSeg>>,
    input: TagInput,
) -> CmdResult<(usize, usize)> {
    let new_tag = parse_scalar(&input.tag_type, input.value.as_ref().unwrap_or(&serde_json::Value::Null))
        .map_err(err)?;
    with_doc(&state, id, |doc| {
        let mut entries: Vec<UndoEntry> = Vec::new();
        let mut skipped = 0usize;
        for path in &paths {
            let before = snapshot(doc, path);
            let matches = match &before {
                EditState::Tag(t) => t.tag_type() == new_tag.tag_type(),
                EditState::Missing => false,
            };
            if !matches {
                skipped += 1;
                continue;
            }
            apply_edit_state(doc, path, &EditState::Tag(new_tag.clone()))?;
            entries.push(UndoEntry::Tag {
                path: path.clone(),
                before,
                after: EditState::Tag(new_tag.clone()),
                description: "Batch edit".into(),
            });
        }
        let updated = entries.len();
        if updated > 0 {
            doc.has_unsaved_changes = true;
            doc.undo.push(UndoEntry::Batch(entries));
        }
        Ok((updated, skipped))
    })
}

/// Moves multiple tags into one destination parent (batch drag & drop).
#[tauri::command]
pub fn move_tags(
    state: State<AppState>,
    id: u64,
    src_paths: Vec<Vec<PathSeg>>,
    dest_parent: Vec<PathSeg>,
) -> CmdResult<usize> {
    with_doc(&state, id, |doc| {
        let mut entries: Vec<UndoEntry> = Vec::new();
        for src_path in &src_paths {
            match move_tag_single(doc, src_path, &dest_parent) {
                Ok(Some(entry)) => entries.push(entry),
                Ok(None) => {}
                Err(e) => return Err(e),
            }
        }
        let count = entries.len();
        if count > 1 {
            doc.undo.push(UndoEntry::Batch(entries));
        } else if count == 1 {
            doc.undo.push(entries.pop().unwrap());
        }
        Ok(count)
    })
}

/// One move as part of a batch; returns the undo entry instead of pushing it.
fn move_tag_single(
    doc: &mut Document,
    src_path: &[PathSeg],
    dest_parent_path: &[PathSeg],
) -> Result<Option<UndoEntry>, NbtError> {
    let Some((last, src_parent)) = src_path.split_last() else {
        return Err(NbtError::Argument("Cannot move the root".into()));
    };
    if dest_parent_path.len() >= src_path.len() && dest_parent_path.starts_with(src_path) {
        return Err(NbtError::Argument(
            "Cannot move a tag into itself or its descendants".into(),
        ));
    }
    let dest_is_compound = matches!(
        resolve_ref_impl(doc, dest_parent_path).map(|t| t.tag_type()),
        Some(NbtTagType::Compound)
    );
    let src_index = match last {
        PathSeg::Index(i) => *i,
        PathSeg::Name(n) => resolve_ref_impl(doc, src_parent)
            .and_then(|t| t.as_compound())
            .and_then(|c| c.index_of(n))
            .ok_or_else(|| NbtError::Argument("Entry not found".into()))?,
        PathSeg::Chunk { .. } | PathSeg::File { .. } => return Err(NbtError::Argument("Cannot move a chunk".into())),
    };
    let tag = resolve_ref_impl(doc, src_path)
        .ok_or_else(|| NbtError::Argument("Node not found".into()))?
        .clone();
    let src_name = match last {
        PathSeg::Name(n) => Some(n.clone()),
        _ => None,
    };
    if !dest_is_compound {
        if let Some(list) = resolve_ref_impl(doc, dest_parent_path).and_then(|t| t.as_list()) {
            if list.len() > 0 && list.list_type() != tag.tag_type() {
                return Err(NbtError::Argument(format!(
                    "Items in this list must be of type {:?}",
                    list.list_type()
                )));
            }
        } else {
            return Err(NbtError::Argument("Destination is not a container".into()));
        }
    }
    let dest_name = if dest_is_compound {
        let dest = resolve_ref_impl(doc, dest_parent_path)
            .and_then(|t| t.as_compound())
            .ok_or_else(|| NbtError::Argument("Destination not found".into()))?;
        match &src_name {
            Some(n) if !dest.contains(n) => n.clone(),
            _ => get_automatic_name(dest, src_name.as_deref(), tag.tag_type()),
        }
    } else {
        String::new()
    };
    let Some(removed) = remove_from_parent(doc, src_parent, src_name.as_deref(), src_index) else {
        return Err(NbtError::Argument("Failed to remove from source".into()));
    };
    let dest_list_len = resolve_ref_impl(doc, dest_parent_path)
        .map(|t| match t {
            NbtTag::List(l) => l.len(),
            NbtTag::Compound(c) => c.len(),
            _ => 0,
        })
        .unwrap_or(0);
    insert_into_parent(
        doc,
        dest_parent_path,
        if dest_is_compound { Some(&dest_name) } else { None },
        dest_list_len,
        removed,
    )?;
    doc.has_unsaved_changes = true;
    Ok(Some(UndoEntry::MoveTag {
        src_parent: src_parent.to_vec(),
        src_name,
        src_index,
        dest_parent: dest_parent_path.to_vec(),
        dest_name,
        dest_index: dest_list_len,
        tag,
    }))
}

#[tauri::command]
pub fn delete_tag(state: State<AppState>, id: u64, path: Vec<PathSeg>) -> CmdResult<()> {
    with_doc(&state, id, |doc| {
        perform_tag_edit(doc, &path, "Delete tag".into(), |doc| {
            apply_edit_state(doc, &path, &EditState::Missing)
        })
    })
}

#[tauri::command]
pub fn move_child(state: State<AppState>, id: u64, path: Vec<PathSeg>, to_index: usize) -> CmdResult<()> {
    // reorder an entry within its parent compound (list reordering: not
    // meaningful in NBT lists without payload semantics, compounds only)
    let (parent_path, last) = match path.split_last() {
        Some((last, parent)) => (parent, last),
        None => return Err("Cannot move the root".into()),
    };
    let old_name = match last {
        PathSeg::Name(n) => n.clone(),
        _ => return Err("Only named compound entries can be reordered".into()),
    };
    with_doc(&state, id, |doc| {
        let from = resolve_ref_impl(doc, &parent_path)
            .and_then(|t| t.as_compound())
            .and_then(|c| c.index_of(&old_name))
            .ok_or_else(|| NbtError::Argument("Entry not found".into()))?;
        if from == to_index {
            return Ok(());
        }
        let parent_snapshot_path = parent_path.clone();
        perform_tag_edit(doc, &parent_snapshot_path, "Reorder".into(), |doc| {
            let parent = resolve_mut(doc, &parent_path)
                .ok_or_else(|| NbtError::Argument("Parent not found".into()))?;
            let compound = parent
                .as_compound_mut()
                .ok_or_else(|| NbtError::Argument("Parent is not a compound".into()))?;
            let entry = compound.remove_at(from).unwrap();
            let mut target = to_index;
            if to_index > from {
                target -= 1;
            }
            compound.insert(target.min(compound.len()), entry.0, entry.1)?;
            Ok(())
        })
    })
}

#[tauri::command]
pub fn duplicate_tag(state: State<AppState>, id: u64, path: Vec<PathSeg>) -> CmdResult<Vec<PathSeg>> {
    let tag = {
        let docs = state.documents.lock().unwrap();
        let doc = docs.get(&id).ok_or_else(|| format!("No document with id {id}"))?;
        resolve_ref_impl(doc, &path)
            .ok_or_else(|| format!("Node not found"))?
            .clone()
    };
    with_doc(&state, id, |doc| {
        let (parent_path, last) = match path.split_last() {
            Some((last, parent)) => (parent, last),
            None => return Err(NbtError::Argument("Cannot duplicate the root".into())),
        };
        let seg = match last {
            PathSeg::Name(name) => {
                let parent = resolve_ref_impl(doc, &parent_path)
                    .and_then(|t| t.as_compound())
                    .ok_or_else(|| NbtError::Argument("Parent not found".into()))?;
                PathSeg::Name(get_automatic_name(parent, Some(name), tag.tag_type()))
            }
            PathSeg::Index(i) => PathSeg::Index(i + 1),
            PathSeg::Chunk { .. } | PathSeg::File { .. } => return Err(NbtError::Argument("Cannot duplicate a chunk".into())),
        };
        let mut child_path = parent_path.to_vec();
        child_path.push(seg.clone());
        perform_tag_edit(doc, &child_path, "Duplicate".into(), |doc| {
            let parent = resolve_mut(doc, &parent_path)
                .ok_or_else(|| NbtError::Argument("Parent not found".into()))?;
            match parent {
                NbtTag::Compound(c) => {
                    let name = match &seg {
                        PathSeg::Name(n) => n.clone(),
                        _ => unreachable!(),
                    };
                    c.add(name, tag.clone())?;
                }
                NbtTag::List(l) => l.insert(seg_index(&seg), tag.clone()),
                _ => return Err(NbtError::Argument("Parent is not a container".into())),
            }
            Ok(())
        })?;
        Ok(child_path)
    })
}

fn seg_index(seg: &PathSeg) -> usize {
    match seg {
        PathSeg::Index(i) => *i,
        _ => 0,
    }
}

// ---------- SNBT ----------

#[tauri::command]
pub fn get_snbt(state: State<AppState>, id: u64, path: Vec<PathSeg>, expanded: bool, named: bool) -> CmdResult<String> {
    let docs = state.documents.lock().unwrap();
    let doc = docs.get(&id).ok_or_else(|| format!("No document with id {id}"))?;
    let tag = resolve_ref_impl(doc, &path).ok_or_else(|| format!("Node not found"))?;
    let options = if expanded {
        SnbtOptions::default_expanded()
    } else {
        SnbtOptions::default_options()
    };
    if named {
        let name = match path.last() {
            Some(PathSeg::Name(n)) => n.clone(),
            _ => String::new(),
        };
        Ok(to_snbt_named(&name, tag, &options))
    } else {
        Ok(fnbt::to_snbt(tag, &options))
    }
}

#[tauri::command]
pub fn edit_snbt(state: State<AppState>, id: u64, path: Vec<PathSeg>, snbt: String) -> CmdResult<()> {
    let parsed = fnbt::SnbtParser::parse(&snbt, false).map_err(err)?;
    with_doc(&state, id, |doc| {
        let old_type = resolve_ref_impl(doc, &path).map(|t| t.tag_type());
        perform_tag_edit(doc, &path, "Edit SNBT".into(), |doc| {
            let current = resolve_mut(doc, &path)
                .ok_or_else(|| NbtError::Argument("Node not found".into()))?;
            if Some(current.tag_type()) == old_type {
                current.set_equal_to(&parsed)?;
            } else {
                *current = parsed.clone();
            }
            Ok(())
        })
    })
}

#[tauri::command]
pub fn paste_snbt(state: State<AppState>, id: u64, path: Vec<PathSeg>, snbt: String) -> CmdResult<Vec<PathSeg>> {
    // parse as named value when possible, else anonymous value
    let parsed_named = fnbt::SnbtParser::parse_named(&snbt).ok();
    let parsed = match &parsed_named {
        Some((_, tag)) => tag.clone(),
        None => fnbt::SnbtParser::parse(&snbt, false).map_err(err)?,
    };
    with_doc(&state, id, |doc| {
        let parent = resolve_mut(doc, &path)
            .ok_or_else(|| NbtError::Argument("Parent not found".into()))?;
        let seg = match &*parent {
            NbtTag::Compound(_) => {
                let desired = parsed_named.as_ref().map(|(n, _)| n.clone());
                let auto = get_automatic_name(parent.as_compound().unwrap(), desired.as_deref(), parsed.tag_type());
                PathSeg::Name(auto)
            }
            NbtTag::List(l) => {
                if l.len() > 0 && l.list_type() != parsed.tag_type() {
                    return Err(NbtError::Argument("Pasted tag type does not match the list".into()));
                }
                PathSeg::Index(l.len())
            }
            _ => return Err(NbtError::Argument("Parent is not a container".into())),
        };
        let mut child_path = path.clone();
        child_path.push(seg.clone());
        perform_tag_edit(doc, &child_path, "Paste".into(), |doc| {
            let parent = resolve_mut(doc, &path)
                .ok_or_else(|| NbtError::Argument("Parent not found".into()))?;
            match parent {
                NbtTag::Compound(c) => {
                    let name = match &seg {
                        PathSeg::Name(n) => n.clone(),
                        _ => unreachable!(),
                    };
                    c.add(name, parsed)?;
                }
                NbtTag::List(l) => l.add(parsed),
                _ => unreachable!(),
            }
            Ok(())
        })?;
        Ok(child_path)
    })
}

// ---------- arrays ----------

#[derive(Serialize)]
pub struct ArraySlice {
    pub total: usize,
    pub start: usize,
    /// byte arrays: 0-255 numbers; int/long arrays: decimal strings
    pub values: Vec<String>,
}

#[tauri::command]
pub fn get_array_slice(state: State<AppState>, id: u64, path: Vec<PathSeg>, start: usize, count: usize) -> CmdResult<ArraySlice> {
    let docs = state.documents.lock().unwrap();
    let doc = docs.get(&id).ok_or_else(|| format!("No document with id {id}"))?;
    let tag = resolve_ref_impl(doc, &path).ok_or_else(|| format!("Node not found"))?;
    let values: Vec<String> = match tag {
        NbtTag::ByteArray(v) => v
            .iter()
            .skip(start)
            .take(count)
            .map(|b| b.to_string())
            .collect(),
        NbtTag::IntArray(v) => v
            .iter()
            .skip(start)
            .take(count)
            .map(|i| i.to_string())
            .collect(),
        NbtTag::LongArray(v) => v
            .iter()
            .skip(start)
            .take(count)
            .map(|l| l.to_string())
            .collect(),
        _ => return Err("Node is not an array".into()),
    };
    let total = match tag {
        NbtTag::ByteArray(v) => v.len(),
        NbtTag::IntArray(v) => v.len(),
        NbtTag::LongArray(v) => v.len(),
        _ => unreachable!(),
    };
    Ok(ArraySlice { total, start, values })
}

#[tauri::command]
pub fn set_array_element(state: State<AppState>, id: u64, path: Vec<PathSeg>, index: usize, value: String) -> CmdResult<()> {
    with_doc(&state, id, |doc| {
        perform_tag_edit(doc, &path, "Edit array element".into(), |doc| {
            let tag = resolve_mut(doc, &path)
                .ok_or_else(|| NbtError::Argument("Node not found".into()))?;
            match tag {
                NbtTag::ByteArray(v) => {
                    let b: u8 = value.parse().map_err(|_| NbtError::Format("Invalid byte value".into()))?;
                    let b = b as i8;
                    if index >= v.len() {
                        return Err(NbtError::Argument("Index out of range".into()));
                    }
                    v[index] = b as u8;
                }
                NbtTag::IntArray(v) => {
                    let i: i32 = value.parse().map_err(|_| NbtError::Format("Invalid int value".into()))?;
                    if index >= v.len() {
                        return Err(NbtError::Argument("Index out of range".into()));
                    }
                    v[index] = i;
                }
                NbtTag::LongArray(v) => {
                    let l: i64 = value.parse().map_err(|_| NbtError::Format("Invalid long value".into()))?;
                    if index >= v.len() {
                        return Err(NbtError::Argument("Index out of range".into()));
                    }
                    v[index] = l;
                }
                _ => return Err(NbtError::Argument("Node is not an array".into())),
            }
            Ok(())
        })
    })
}

// ---------- search ----------

#[derive(Deserialize)]
pub struct SearchQuery {
    pub text: String,
    pub regex: bool,
    pub match_name: bool,
    pub match_value: bool,
    pub case_sensitive: bool,
}

/// A search hit: an editable path in the document that owns it.
#[derive(Serialize, Clone)]
pub struct SearchHit {
    pub path: TreePath,
    pub doc_id: u64,
    pub name: Option<String>,
    pub tag_type: String,
}

#[tauri::command]
pub fn search(state: State<AppState>, id: u64, query: SearchQuery) -> CmdResult<Vec<SearchHit>> {
    let mut docs = state.documents.lock().unwrap();
    let is_folder = {
        let doc = docs.get(&id).ok_or_else(|| format!("No document with id {id}"))?;
        doc.is_folder()
    };
    let matcher = SearchMatcher::build(&query)?;
    let mut results = Vec::new();
    if is_folder {
        // folder: walk the directory tree directly (registers children lazily)
        let children = folder_children(&state, &mut docs, id, &[])?;
        for child in children {
            search_children(&state, &mut docs, child.doc_id, &child.path, &matcher, &mut results, 10000)?;
        }
    } else {
        let children = get_children(docs.get(&id).unwrap(), id, &[]).map_err(err)?;
        for child in children {
            search_children(&state, &mut docs, child.doc_id, &child.path, &matcher, &mut results, 10000)?;
        }
    }
    Ok(results)
}

struct SearchMatcher {
    regex: Option<regex::Regex>,
    text: Option<String>,
    match_name: bool,
    match_value: bool,
    case_sensitive: bool,
}

impl SearchMatcher {
    fn build(query: &SearchQuery) -> Result<SearchMatcher, String> {
        if query.regex {
            let pattern = if query.case_sensitive {
                regex::Regex::new(&query.text)
            } else {
                regex::Regex::new(&format!("(?i){}", regex::escape(&query.text)))
            };
            let regex = pattern.map_err(|e| e.to_string())?;
            Ok(SearchMatcher {
                regex: Some(regex),
                text: None,
                match_name: query.match_name,
                match_value: query.match_value,
                case_sensitive: query.case_sensitive,
            })
        } else {
            Ok(SearchMatcher {
                regex: None,
                text: Some(if query.case_sensitive {
                    query.text.clone()
                } else {
                    query.text.to_lowercase()
                }),
                match_name: query.match_name,
                match_value: query.match_value,
                case_sensitive: query.case_sensitive,
            })
        }
    }

    fn matches(&self, s: &str) -> bool {
        match (&self.regex, &self.text) {
            (Some(re), _) => re.is_match(s),
            (None, Some(t)) => {
                if self.case_sensitive {
                    s.contains(t.as_str())
                } else {
                    s.to_lowercase().contains(t.as_str())
                }
            }
            _ => false,
        }
    }
}

fn search_children(
    state: &AppState,
    docs: &mut HashMap<u64, Document>,
    doc_id: u64,
    path: &[PathSeg],
    matcher: &SearchMatcher,
    results: &mut Vec<SearchHit>,
    budget: usize,
) -> CmdResult<()> {
    if budget == 0 || results.len() >= 1000 {
        return Ok(());
    }
    let is_folder = docs
        .get(&doc_id)
        .map(|d| d.is_folder())
        .unwrap_or(false);
    let children = if is_folder {
        folder_children(state, docs, doc_id, path)?
    } else if let Some(doc) = docs.get(&doc_id) {
        get_children(doc, doc_id, path).map_err(err)?
    } else {
        return Ok(());
    };
    for child in children {
        let mut hit = false;
        if matcher.match_name {
            if let Some(name) = &child.name {
                hit = matcher.matches(name);
            }
        }
        if !hit && matcher.match_value {
            if let Some(value) = &child.value {
                hit = matcher.matches(value);
            }
        }
        if hit && !child.path.is_empty() {
            results.push(SearchHit {
                path: child.path.clone(),
                doc_id: child.doc_id,
                name: child.name.clone(),
                tag_type: child.tag_type.clone(),
            });
        }
        search_children(state, docs, child.doc_id, &child.path, matcher, results, budget - 1)?;
    }
    Ok(())
}

// ---------- undo/redo ----------

#[tauri::command]
pub fn undo_cmd(state: State<AppState>, id: u64) -> CmdResult<bool> {
    with_doc(&state, id, |doc| Ok(undo(doc)))
}

#[tauri::command]
pub fn redo_cmd(state: State<AppState>, id: u64) -> CmdResult<bool> {
    with_doc(&state, id, |doc| Ok(redo(doc)))
}

// ---------- save ----------

#[derive(Deserialize)]
pub struct SaveSettings {
    pub snbt: bool,
    pub minified: bool,
    pub json: bool,
    pub compression: String,
    pub big_endian: bool,
    pub bedrock_header: bool,
}

fn parse_settings(s: &SaveSettings) -> Result<ExportSettings, String> {
    if s.snbt {
        Ok(ExportSettings::as_snbt(s.minified, s.json))
    } else {
        let compression = match s.compression.to_uppercase().as_str() {
            "NONE" => Compression::None,
            "GZIP" => Compression::GZip,
            "ZLIB" => Compression::ZLib,
            _ => return Err(format!("Unknown compression: {}", s.compression)),
        };
        Ok(ExportSettings::as_nbt(compression, s.big_endian, s.bedrock_header))
    }
}

#[tauri::command]
pub fn save_document_cmd(state: State<AppState>, id: u64) -> CmdResult<bool> {
    with_doc(&state, id, |doc| {
        if !doc.can_save() {
            return Ok(false);
        }
        save_document(doc, None)?;
        Ok(true)
    })
}

#[tauri::command]
pub fn save_as_document(state: State<AppState>, id: u64, path: String, settings: Option<SaveSettings>) -> CmdResult<()> {
    let path = PathBuf::from(path);
    with_doc(&state, id, |doc| {
        if let Some(s) = &settings {
            let parsed = parse_settings(s).map_err(NbtError::Format)?;
            if let DocKind::Nbt { settings, .. } = &mut doc.kind {
                *settings = Some(parsed);
            }
        }
        save_document(doc, Some(&path))
    })
}

// ---------- region commands ----------

#[derive(Serialize)]
pub struct ChunkInfo {
    pub x: i32,
    pub z: i32,
    pub loaded: bool,
    pub external: bool,
    pub corrupt: bool,
}

#[tauri::command]
pub fn region_load_chunk(state: State<AppState>, id: u64, x: i32, z: i32) -> CmdResult<ChunkInfo> {
    with_doc(&state, id, |doc| {
        let DocKind::Region { region } = &mut doc.kind else {
            return Err(NbtError::Argument("Not a region file".into()));
        };
        region.load_chunk(x as usize, z as usize)?;
        let chunk = region
            .get_chunk(x as usize, z as usize)
            .ok_or_else(|| NbtError::Argument("Chunk not found".into()))?;
        Ok(ChunkInfo {
            x,
            z,
            loaded: chunk.is_loaded(),
            external: chunk.is_external,
            corrupt: chunk.is_corrupt,
        })
    })
}

#[tauri::command]
pub fn region_add_chunk(state: State<AppState>, id: u64, x: i32, z: i32) -> CmdResult<()> {
    with_doc(&state, id, |doc| {
        doc.has_unsaved_changes = true;
        let DocKind::Region { region } = &mut doc.kind else {
            return Err(NbtError::Argument("Not a region file".into()));
        };
        region.add_chunk(x, z, NbtCompound::new())?;
        doc.undo.push(UndoEntry::Region(RegionOp::AddChunk { x, z }));
        Ok(())
    })
}

#[tauri::command]
pub fn region_remove_chunk(state: State<AppState>, id: u64, x: i32, z: i32) -> CmdResult<()> {
    with_doc(&state, id, |doc| {
        let DocKind::Region { region } = &mut doc.kind else {
            return Err(NbtError::Argument("Not a region file".into()));
        };
        let removed = region.remove_chunk(x as usize, z as usize);
        if let Some(chunk) = removed {
            doc.has_unsaved_changes = true;
            doc.undo.push(UndoEntry::Region(RegionOp::RemoveChunk {
                x,
                z,
                data: chunk.data,
                compression: chunk.compression,
            }));
        }
        Ok(())
    })
}

#[tauri::command]
pub fn region_move_chunk(state: State<AppState>, id: u64, from_x: i32, from_z: i32, to_x: i32, to_z: i32) -> CmdResult<()> {
    with_doc(&state, id, |doc| {
        let DocKind::Region { region } = &mut doc.kind else {
            return Err(NbtError::Argument("Not a region file".into()));
        };
        region.move_chunk(from_x, from_z, to_x, to_z)?;
        doc.has_unsaved_changes = true;
        doc.undo
            .push(UndoEntry::Region(RegionOp::MoveChunk { from: (from_x, from_z), to: (to_x, to_z) }));
        Ok(())
    })
}

#[cfg(test)]
mod folder_e2e_tests {
    use super::*;
    use std::path::PathBuf;

    fn make_world() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nbtstudio_folder_e2e_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("region")).unwrap();
        // 一个真实 NBT 文件（gzip level.dat 风格但直接未压缩更简单——走 SNBT 探测不行，写二进制 NBT）
        let mut root = fnbt::NbtCompound::new();
        root.set("LevelName", fnbt::NbtTag::String("TestWorld".into()));
        root.set(
            "Data",
            fnbt::NbtTag::Compound({
                let mut d = fnbt::NbtCompound::new();
                d.set("DayTime", fnbt::NbtTag::Long(12345));
                d
            }),
        );
        let file = fnbt::NbtFile::new("", fnbt::NbtTag::Compound(root), true);
        std::fs::write(
            dir.join("level.dat"),
            file.save_to_bytes(fnbt::Compression::GZip).unwrap(),
        )
        .unwrap();
        // 一个真实 region 文件
        let mut region = fnbt::RegionFile::empty();
        let mut chunk = fnbt::NbtCompound::new();
        chunk.set("value", fnbt::NbtTag::Int(7));
        region.add_chunk(0, 0, chunk).unwrap();
        region.save_as(&dir.join("region").join("r.0.0.mca")).unwrap();
        dir
    }

    #[test]
    fn folder_children_e2e() {
        let dir = make_world();
        let state = AppState::new();
        let mut docs: HashMap<u64, Document> = HashMap::new();
        docs.insert(
            1,
            Document {
                id: 1,
                path: Some(dir.clone()),
                has_unsaved_changes: false,
                kind: DocKind::Folder {
                    loaded_files: HashMap::new(),
                },
                undo: UndoHistory::default(),
            },
        );

        // 1. 根：列目录
        let children = folder_children(&state, &mut docs, 1, &[]).unwrap();
        let names: Vec<String> = children.iter().map(|c| c.name.clone().unwrap()).collect();
        assert!(
            names.contains(&"level.dat".to_string()) && names.contains(&"region".to_string()),
            "expected level.dat and region in {names:?}"
        );

        // 2. 展开文件节点：懒注册子文档，返回其根
        let file_path = vec![PathSeg::File { file: "level.dat".into() }];
        let children = folder_children(&state, &mut docs, 1, &file_path).unwrap();
        assert_eq!(children.len(), 1, "file node shows the NBT root");
        let root_dto = &children[0];
        let child_doc_id = root_dto.doc_id;
        assert_ne!(child_doc_id, 1, "child document registered with own id");
        // unnamed roots are labeled with the file name (original UI behavior)
        assert_eq!(root_dto.name.as_deref(), Some("level.dat"));
        assert!(root_dto.expandable);

        // 3. 展开根的 children：看到 LevelName
        let children = folder_children(&state, &mut docs, 1, &file_path).unwrap();
        let root = &children[0];
        let children = {
            // child doc path (no File segment): root children via normal get_children
            let doc = docs.get(&root.doc_id).unwrap();
            get_children(doc, root.doc_id, &[]).unwrap()
        };
        let tag_names: Vec<&str> = children.iter().map(|c| c.name.as_deref().unwrap()).collect();
        assert!(
            tag_names.contains(&"LevelName") && tag_names.contains(&"Data"),
            "expected NBT children, got {tag_names:?}"
        );

        // 4. 展开子目录 region：列目录
        let region_path = vec![PathSeg::File { file: "region".into() }];
        let children = folder_children(&state, &mut docs, 1, &region_path).unwrap();
        let names: Vec<String> = children.iter().map(|c| c.name.clone().unwrap()).collect();
        assert!(names.contains(&"r.0.0.mca".to_string()), "got {names:?}");

        // 5. 展开 region 文件：chunk 列表
        let mca_path = vec![
            PathSeg::File { file: "region".into() },
            PathSeg::File { file: "r.0.0.mca".into() },
        ];
        let children = folder_children(&state, &mut docs, 1, &mca_path).unwrap();
        assert_eq!(children.len(), 1, "one chunk");
        assert_eq!(children[0].tag_type, "Chunk");

        // 6. chunk 展开（模拟 chunk 已加载后）
        {
            let chunk_seg = children[0].path[0].clone();
            let DocKind::Region { region } = &mut docs.get_mut(&children[0].doc_id).unwrap().kind
            else {
                panic!("child doc is region");
            };
            region.load_chunk(0, 0).unwrap();
            let _ = chunk_seg;
        }
        let children = folder_children(&state, &mut docs, 1, &[mca_path.clone(), children[0].path.clone()].concat()).unwrap();
        assert!(!children.is_empty(), "chunk children visible after load");

        // 7. 重复展开同一文件：复用已注册文档
        let children = folder_children(&state, &mut docs, 1, &file_path).unwrap();
        assert_eq!(children[0].doc_id, child_doc_id, "cache reused");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
