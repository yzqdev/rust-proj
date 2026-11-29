//! Application model: open documents, tree addressing, undo/redo.
//!
//! Node identity for the frontend is a path of segments (compound name or
//! list index), optionally rooted at a region chunk. Undo records
//! before/after snapshots of the edited subtree, which preserves behavior
//! equivalent to the C# UndoableAction system without object references.

use fnbt::{
    Compression, ExportSettings, NbtCompound, NbtError, NbtList, NbtTag, NbtTagType, RegionFile,
    Result as NbtResult, SnbtOptions,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

// ---------- path addressing ----------

/// One segment of a node path. Compound children are addressed by name, list
/// items by index; region chunk data is addressed by an optional leading
/// chunk segment; folder documents address files/subdirectories with file
/// segments (registration happens lazily when children are requested).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PathSeg {
    Name(String),
    Index(usize),
    Chunk { x: i32, z: i32 },
    File { file: String },
}

pub type TreePath = Vec<PathSeg>;

/// Resolves a path to a mutable tag. Region chunk paths require the document
/// to be a region file.
pub fn resolve_mut<'a>(doc: &'a mut Document, path: &[PathSeg]) -> Option<&'a mut NbtTag> {
    let (first, rest) = match path.split_first() {
        Some(x) => x,
        None => match &mut doc.kind {
            DocKind::Nbt { root, .. } => return Some(root),
            _ => return None,
        },
    };
    match first {
        PathSeg::Chunk { x, z } => {
            let region = match &mut doc.kind {
                DocKind::Region { region } => region,
                _ => return None,
            };
            let chunk = region.get_chunk_mut(*x as usize, *z as usize)?;
            let data = chunk.data.as_mut()?;
            resolve_in_compound_mut(data, rest)
        }
        seg => {
            let root = match &mut doc.kind {
                DocKind::Nbt { root, .. } => root,
                _ => return None,
            };
            // remaining segments start after the first
            let rest: Vec<PathSeg> = std::iter::once(seg.clone())
                .chain(rest.iter().cloned())
                .collect();
            resolve_in_tag(root, &rest)
        }
    }
}

fn resolve_in_tag<'a>(tag: &'a mut NbtTag, path: &[PathSeg]) -> Option<&'a mut NbtTag> {
    let (first, rest) = path.split_first()?;
    let current = match (first, tag) {
        (PathSeg::Name(name), NbtTag::Compound(c)) => c.get_mut(name)?,
        (PathSeg::Index(i), NbtTag::List(l)) => l.get_mut(*i)?,
        _ => return None,
    };
    if rest.is_empty() {
        Some(current)
    } else {
        resolve_in_tag(current, rest)
    }
}

/// Resolve starting from a compound (chunk data roots are compounds).
fn resolve_in_compound_mut<'a>(c: &'a mut NbtCompound, path: &[PathSeg]) -> Option<&'a mut NbtTag> {
    let (first, rest) = path.split_first()?;
    let current = match first {
        PathSeg::Name(name) => c.get_mut(name)?,
        _ => return None,
    };
    if rest.is_empty() {
        Some(current)
    } else {
        resolve_in_tag(current, rest)
    }
}

fn resolve_in_compound_ref<'a>(c: &'a NbtCompound, path: &[PathSeg]) -> Option<&'a NbtTag> {
    let (first, rest) = path.split_first()?;
    let current = match first {
        PathSeg::Name(name) => c.get(name)?,
        _ => return None,
    };
    if rest.is_empty() {
        Some(current)
    } else {
        resolve_in_tag_ref(current, rest)
    }
}

// ---------- documents ----------

#[derive(Debug)]
pub enum DocKind {
    Nbt {
        root_name: String,
        root: NbtTag,
        settings: Option<ExportSettings>,
    },
    Region {
        region: RegionFile,
    },
    /// A virtual container: the directory is listed lazily, child files are
    /// opened as their own documents when expanded (C# FolderNode).
    Folder {
        /// child documents registered so far, keyed by absolute file path
        loaded_files: std::collections::HashMap<PathBuf, u64>,
    },
}

#[derive(Debug)]
pub struct Document {
    pub id: u64,
    pub path: Option<PathBuf>,
    pub has_unsaved_changes: bool,
    pub kind: DocKind,
    pub undo: UndoHistory,
}

impl Document {
    pub fn can_save(&self) -> bool {
        match &self.kind {
            DocKind::Nbt { settings, .. } => self.path.is_some() && settings.is_some(),
            DocKind::Region { .. } => self.path.is_some(),
            DocKind::Folder { .. } => false, // children save individually
        }
    }

    pub fn is_folder(&self) -> bool {
        matches!(self.kind, DocKind::Folder { .. })
    }

    pub fn file_title(&self) -> String {
        let base = self
            .path
            .as_ref()
            .map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
            .unwrap_or_else(|| "New File".into());
        if self.has_unsaved_changes {
            format!("{base} *")
        } else {
            base
        }
    }
}

// ---------- undo ----------

#[derive(Debug, Clone)]
pub enum EditState {
    Missing,
    Tag(NbtTag),
}

#[derive(Debug)]
pub enum UndoEntry {
    /// A tag subtree was replaced (covers value edits, renames, add/remove,
    /// reorder, SNBT edits — everything below document level).
    Tag { path: TreePath, before: EditState, after: EditState, description: String },
    /// Chunk-level structural operations in region files.
    Region(RegionOp),
    /// A tag moved between parents (cross-parent drag & drop / reorder).
    MoveTag {
        src_parent: TreePath,
        src_name: Option<String>,
        src_index: usize,
        dest_parent: TreePath,
        dest_name: String,
        dest_index: usize,
        tag: NbtTag,
    },
    /// A group of edits performed together (multi-select batch operations).
    Batch(Vec<UndoEntry>),
}

#[derive(Debug)]
pub enum RegionOp {
    AddChunk { x: i32, z: i32 },
    RemoveChunk { x: i32, z: i32, data: Option<NbtCompound>, compression: Compression },
    MoveChunk { from: (i32, i32), to: (i32, i32) },
}

#[derive(Debug, Default)]
pub struct UndoHistory {
    pub undo_stack: Vec<UndoEntry>,
    pub redo_stack: Vec<UndoEntry>,
}

impl UndoHistory {
    pub fn push(&mut self, entry: UndoEntry) {
        self.undo_stack.push(entry);
        self.redo_stack.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}

/// Captures the current state at `path` for undo bookkeeping.
pub fn snapshot(doc: &Document, path: &[PathSeg]) -> EditState {
    match resolve_ref_impl(doc, path) {
        Some(tag) => EditState::Tag(tag.clone()),
        None => EditState::Missing,
    }
}

// immutable resolve (implemented without the placeholder above)
pub fn resolve_ref_impl<'a>(doc: &'a Document, path: &[PathSeg]) -> Option<&'a NbtTag> {
    if path.is_empty() {
        // empty path = the document root (NBT docs only)
        return match &doc.kind {
            DocKind::Nbt { root, .. } => Some(root),
            _ => None,
        };
    }
    let (first, rest) = path.split_first()?;
    match first {
        PathSeg::Chunk { x, z } => {
            let region = match &doc.kind {
                DocKind::Region { region } => region,
                _ => return None,
            };
            let data = region.chunk_data(*x as usize, *z as usize)?;
            resolve_in_compound_ref(data, rest)
        }
        seg => {
            let root = match &doc.kind {
                DocKind::Nbt { root, .. } => root,
                _ => return None,
            };
            let rest_all: Vec<PathSeg> = std::iter::once(seg.clone())
                .chain(rest.iter().cloned())
                .collect();
            resolve_in_tag_ref(root, &rest_all)
        }
    }
}

fn resolve_in_tag_ref<'a>(tag: &'a NbtTag, path: &[PathSeg]) -> Option<&'a NbtTag> {
    let (first, rest) = path.split_first()?;
    let current = match (first, tag) {
        (PathSeg::Name(name), NbtTag::Compound(c)) => c.get(name)?,
        (PathSeg::Index(i), NbtTag::List(l)) => l.get(*i)?,
        _ => return None,
    };
    if rest.is_empty() {
        Some(current)
    } else {
        resolve_in_tag_ref(current, rest)
    }
}

/// Applies an EditState at a path (sets or removes the node).
pub fn apply_edit_state(doc: &mut Document, path: &[PathSeg], state: &EditState) -> Result<(), NbtError> {
    let (parent_path, last) = match path.split_last() {
        Some((last, parent)) => (parent, last),
        None => {
            // replacing the whole root: only supported for Nbt docs
            return match state {
                EditState::Tag(tag) => match &mut doc.kind {
                    DocKind::Nbt { root, .. } => {
                        *root = tag.clone();
                        Ok(())
                    }
                    _ => Err(NbtError::Argument("Cannot replace region root".into())),
                },
                EditState::Missing => Err(NbtError::Argument("Cannot remove root".into())),
            };
        }
    };
    match last {
        PathSeg::Name(name) => {
            let parent = resolve_mut(doc, parent_path)
                .ok_or_else(|| NbtError::Argument("Parent node not found".into()))?;
            let compound = parent
                .as_compound_mut()
                .ok_or_else(|| NbtError::Argument("Parent is not a compound".into()))?;
            match state {
                EditState::Tag(tag) => compound.set(name.clone(), tag.clone()),
                EditState::Missing => {
                    compound.remove(name);
                }
            }
            Ok(())
        }
        PathSeg::Index(i) => {
            let parent = resolve_mut(doc, parent_path)
                .ok_or_else(|| NbtError::Argument("Parent node not found".into()))?;
            let list = parent
                .as_list_mut()
                .ok_or_else(|| NbtError::Argument("Parent is not a list".into()))?;
            match state {
                EditState::Tag(tag) => {
                    if *i > list.len() {
                        list.add(tag.clone());
                    } else {
                        list.insert(*i, tag.clone());
                    }
                }
                EditState::Missing => {
                    list.remove(*i);
                }
            }
            Ok(())
        }
        PathSeg::Chunk { .. } | PathSeg::File { .. } => Err(NbtError::Argument("Invalid edit path".into())),
    }
}

/// Records and performs a tag subtree replacement (undoable).
pub fn perform_tag_edit(
    doc: &mut Document,
    path: &[PathSeg],
    description: String,
    mutate: impl FnOnce(&mut Document) -> Result<(), NbtError>,
) -> Result<(), NbtError> {
    let before = snapshot(doc, path);
    mutate(doc)?;
    let after = snapshot(doc, path);
    doc.has_unsaved_changes = true;
    doc.undo.push(UndoEntry::Tag {
        path: path.to_vec(),
        before,
        after,
        description,
    });
    Ok(())
}

pub fn undo(doc: &mut Document) -> bool {
    let Some(entry) = doc.undo.undo_stack.pop() else {
        return false;
    };
    let ok = apply_entry(doc, &entry, true);
    if ok {
        doc.undo.redo_stack.push(entry);
        doc.has_unsaved_changes = true;
    }
    ok
}

pub fn redo(doc: &mut Document) -> bool {
    let Some(entry) = doc.undo.redo_stack.pop() else {
        return false;
    };
    let ok = apply_entry(doc, &entry, false);
    if ok {
        doc.undo.undo_stack.push(entry);
        doc.has_unsaved_changes = true;
    }
    ok
}

fn apply_entry(doc: &mut Document, entry: &UndoEntry, is_undo: bool) -> bool {
    match entry {
        UndoEntry::Tag { path, before, after, .. } => {
            let state = if is_undo { before } else { after };
            apply_edit_state(doc, path, state).is_ok()
        }
        UndoEntry::Region(op) => apply_region_op(doc, op, is_undo),
        UndoEntry::MoveTag { src_parent, src_name, src_index, dest_parent, dest_name, dest_index, tag } => {
            apply_move(doc, src_parent, src_name, *src_index, dest_parent, dest_name, *dest_index, tag, is_undo)
        }
        UndoEntry::Batch(entries) => {
            // all-or-nothing would need rollback; batch entries are generated
            // in one pass over validated paths so partial failure is not expected
            let mut all_ok = true;
            for e in entries {
                if !apply_entry(doc, e, is_undo) {
                    all_ok = false;
                }
            }
            all_ok
        }
    }
}

pub(crate) fn remove_from_parent(doc: &mut Document, parent_path: &[PathSeg], name: Option<&str>, index: usize) -> Option<NbtTag> {
    let parent = resolve_mut(doc, parent_path)?;
    match parent {
        NbtTag::Compound(c) => {
            let name = match name {
                Some(n) => n.to_string(),
                None => c.index_name(index)?.to_string(),
            };
            c.remove(&name)
        }
        NbtTag::List(l) => l.remove(index),
        _ => None,
    }
}

pub(crate) fn insert_into_parent(
    doc: &mut Document,
    parent_path: &[PathSeg],
    name: Option<&str>,
    index: usize,
    tag: NbtTag,
) -> Result<(), NbtError> {
    let parent = resolve_mut(doc, parent_path)
        .ok_or_else(|| NbtError::Argument("Parent not found".into()))?;
    match parent {
        NbtTag::Compound(c) => {
            let name = name
                .map(|s| s.to_string())
                .unwrap_or_else(|| get_automatic_name(c, None, tag.tag_type()));
            if c.contains(&name) {
                return Err(NbtError::Argument(format!(
                    "A tag with the name '{name}' already exists"
                )));
            }
            let idx = index.min(c.len());
            c.insert(idx, name, tag)
        }
        NbtTag::List(l) => {
            let idx = index.min(l.len());
            l.insert(idx, tag);
            Ok(())
        }
        _ => Err(NbtError::Argument("Parent is not a container".into())),
    }
}

fn apply_move(
    doc: &mut Document,
    src_parent: &[PathSeg],
    src_name: &Option<String>,
    src_index: usize,
    dest_parent: &[PathSeg],
    dest_name: &str,
    dest_index: usize,
    _tag: &NbtTag,
    is_undo: bool,
) -> bool {
    if is_undo {
        // move back: remove from dest (by the name it has there), insert at src
        let Some(removed) = remove_from_parent(doc, dest_parent, Some(dest_name), dest_index) else {
            return false;
        };
        insert_into_parent(doc, src_parent, src_name.as_deref(), src_index, removed).is_ok()
    } else {
        let Some(removed) = remove_from_parent(doc, src_parent, None, src_index) else {
            return false;
        };
        insert_into_parent(doc, dest_parent, Some(dest_name), dest_index, removed).is_ok()
    }
}

/// Moves a tag between parents (cross-parent drag & drop, undoable).
/// `dest_index` is the insertion position in the destination parent
/// (adjusted by the caller for same-parent reordering).
pub fn move_tag(
    doc: &mut Document,
    src_path: &[PathSeg],
    dest_parent_path: &[PathSeg],
    dest_index: usize,
) -> Result<(), NbtError> {
    let Some((last, src_parent)) = src_path.split_last() else {
        return Err(NbtError::Argument("Cannot move the root".into()));
    };
    // destination must not be the node itself or one of its descendants
    if dest_parent_path.len() >= src_path.len() && dest_parent_path.starts_with(src_path) {
        return Err(NbtError::Argument(
            "Cannot move a tag into itself or its descendants".into(),
        ));
    }
    // validate destination type before mutating
    let dest_is_compound = matches!(
        resolve_ref_impl(doc, dest_parent_path).map(|t| t.tag_type()),
        Some(NbtTagType::Compound)
    );

    // same-parent reorder: adjust index after removal
    let same_parent = src_parent == dest_parent_path;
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

    let mut adjusted_dest = dest_index;
    if same_parent {
        let _ = dest_is_compound;
        if dest_index > src_index {
            adjusted_dest -= 1;
        }
    }
    if !same_parent && !dest_is_compound {
        // destination list: type must match (empty list accepts anything)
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

    // determine destination name for compounds
    let dest_name = if !same_parent && dest_is_compound {
        let dest = resolve_ref_impl(doc, dest_parent_path)
            .and_then(|t| t.as_compound())
            .ok_or_else(|| NbtError::Argument("Destination not found".into()))?;
        match &src_name {
            Some(n) if !dest.contains(n) => n.clone(),
            _ => get_automatic_name(dest, src_name.as_deref(), tag.tag_type()),
        }
    } else {
        match last {
            PathSeg::Name(n) => n.clone(),
            _ => String::new(),
        }
    };

    // perform: remove from src, insert into dest
    let Some(removed) = remove_from_parent(doc, src_parent, src_name.as_deref(), src_index) else {
        return Err(NbtError::Argument("Failed to remove from source".into()));
    };
    insert_into_parent(
        doc,
        dest_parent_path,
        if dest_is_compound { Some(&dest_name) } else { None },
        adjusted_dest,
        removed,
    )?;
    doc.has_unsaved_changes = true;
    doc.undo.push(UndoEntry::MoveTag {
        src_parent: src_parent.to_vec(),
        src_name,
        src_index,
        dest_parent: dest_parent_path.to_vec(),
        dest_name,
        dest_index: adjusted_dest,
        tag,
    });
    Ok(())
}

fn apply_region_op(doc: &mut Document, op: &RegionOp, is_undo: bool) -> bool {
    let DocKind::Region { region } = &mut doc.kind else {
        return false;
    };
    match op {
        RegionOp::AddChunk { x, z } => {
            if is_undo {
                region.remove_chunk(*x as usize, *z as usize).is_some()
            } else {
                // redo of an add: re-add an empty compound (best effort)
                region
                    .add_chunk(*x, *z, NbtCompound::new())
                    .is_ok()
            }
        }
        RegionOp::RemoveChunk { x, z, data, compression } => {
            if is_undo {
                if let Some(data) = data.clone() {
                    if region.add_chunk(*x, *z, data).is_ok() {
                        if let Some(chunk) = region.get_chunk_mut(*x as usize, *z as usize) {
                            chunk.compression = *compression;
                            chunk.has_unsaved_changes = true;
                        }
                        return true;
                    }
                }
                false
            } else {
                region.remove_chunk(*x as usize, *z as usize).is_some()
            }
        }
        RegionOp::MoveChunk { from, to } => {
            let (a, b) = if is_undo { (*to, *from) } else { (*from, *to) };
            region.move_chunk(a.0, a.1, b.0, b.1).is_ok()
        }
    }
}

// ---------- node DTOs ----------

#[derive(Debug, Clone, Serialize)]
pub struct NodeDto {
    /// Edit path: valid for commands against `doc_id` (may be empty for
    /// pure navigation nodes like Folder/File entries).
    pub path: Vec<PathSeg>,
    /// Display path used for tree keys; includes file segments inside
    /// folder documents so sibling files never collide.
    pub tree_path: Vec<PathSeg>,
    /// Document that owns this node (routes edits/children requests).
    pub doc_id: u64,
    pub name: Option<String>,
    pub tag_type: String,
    /// Element type name for lists (lowercase, e.g. "int"), mirroring the
    /// original UI's "[N int]" list labels.
    pub list_element_type: Option<String>,
    pub value: Option<String>,
    pub child_count: usize,
    pub expandable: bool,
}

/// Children of the node at `path` (or root children when path is empty).
/// `doc_id` identifies the owning document for the returned DTOs.
/// Folder documents are handled at the commands layer (they register child
/// documents lazily); this function covers NBT and region documents.
pub fn get_children(doc: &Document, doc_id: u64, path: &[PathSeg]) -> Result<Vec<NodeDto>, NbtError> {
    // chunk path: children of the chunk's root compound
    if path.len() == 1 {
        if let PathSeg::Chunk { x, z } = &path[0] {
            let region = match &doc.kind {
                DocKind::Region { region } => region,
                _ => return Err(NbtError::Argument("Not a region file".into())),
            };
            let data = region
                .chunk_data(*x as usize, *z as usize)
                .ok_or_else(|| NbtError::Argument("Chunk not loaded".into()))?;
            return Ok(compound_children(path, data, doc_id));
        }
    }

    let tag = resolve_ref_impl(doc, path)
        .ok_or_else(|| NbtError::Argument("Node not found".into()))?;
    match tag {
        NbtTag::Compound(c) => Ok(compound_children(path, c, doc_id)),
        NbtTag::List(l) => Ok(list_children(path, l, doc_id)),
        _ => Ok(Vec::new()),
    }
}

fn compound_children(parent_path: &[PathSeg], compound: &NbtCompound, doc_id: u64) -> Vec<NodeDto> {
    compound
        .iter()
        .map(|(name, tag)| {
            let mut p = parent_path.to_vec();
            p.push(PathSeg::Name(name.to_string()));
            node_dto(p.clone(), p, doc_id, Some(name.to_string()), tag)
        })
        .collect()
}

fn list_children(parent_path: &[PathSeg], list: &NbtList, doc_id: u64) -> Vec<NodeDto> {
    list.as_slice()
        .iter()
        .enumerate()
        .map(|(i, tag)| {
            let mut p = parent_path.to_vec();
            p.push(PathSeg::Index(i));
            node_dto(p.clone(), p, doc_id, None, tag)
        })
        .collect()
}

fn lowercase_type(t: NbtTagType) -> String {
    let camel = format!("{:?}", t);
    let mut out = String::with_capacity(camel.len());
    for (i, ch) in camel.chars().enumerate() {
        if ch.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(ch.to_ascii_lowercase());
    }
    out
}

fn node_dto(
    path: TreePath,
    tree_path: TreePath,
    doc_id: u64,
    name: Option<String>,
    tag: &NbtTag,
) -> NodeDto {
    let (value, child_count, expandable, list_element_type) = match tag {
        NbtTag::Compound(c) => (None, c.len(), true, None),
        NbtTag::List(l) => (
            None,
            l.len(),
            true,
            Some(lowercase_type(if l.list_type() == fnbt::NbtTagType::Unknown {
                // empty list: element type unknown
                fnbt::NbtTagType::End
            } else {
                l.list_type()
            })),
        ),
        NbtTag::ByteArray(v) => (Some(format!("{} bytes", v.len())), v.len(), false, None),
        NbtTag::IntArray(v) => (Some(format!("{} ints", v.len())), v.len(), false, None),
        NbtTag::LongArray(v) => (Some(format!("{} longs", v.len())), v.len(), false, None),
        other => (other.string_value().ok(), 0, false, None),
    };
    NodeDto {
        path,
        tree_path,
        doc_id,
        name,
        tag_type: format!("{:?}", tag.tag_type()),
        list_element_type,
        value,
        child_count,
        expandable,
    }
}

/// Root-level children of a document (for the tree UI).
pub fn root_nodes(doc: &Document) -> Vec<NodeDto> {
    match &doc.kind {
        DocKind::Nbt { root_name, root, .. } => {
            // the original UI shows the file name as the root label when the
            // root compound is unnamed (e.g. "level.dat: [2 entries]")
            let display_name = if root_name.is_empty() {
                doc.path
                    .as_ref()
                    .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                    .unwrap_or_else(|| root_name.clone())
            } else {
                root_name.clone()
            };
            vec![node_dto(Vec::new(), Vec::new(), doc.id, Some(display_name), root)]
        }
        DocKind::Region { region } => region
            .all_chunks()
            .map(|(x, z, chunk)| NodeDto {
                path: vec![PathSeg::Chunk { x: x as i32, z: z as i32 }],
                tree_path: vec![PathSeg::Chunk { x: x as i32, z: z as i32 }],
                doc_id: doc.id,
                name: Some(format!("Chunk [{x}, {z}]")),
                tag_type: "Chunk".into(),
                list_element_type: None,
                value: Some(if chunk.is_external {
                    "external".into()
                } else if chunk.is_corrupt {
                    "corrupt".into()
                } else if chunk.is_loaded() {
                    "loaded".into()
                } else {
                    "not loaded".into()
                }),
                child_count: if chunk.is_loaded() {
                    chunk.data.as_ref().map(|d| d.len()).unwrap_or(0)
                } else {
                    0
                },
                expandable: chunk.is_loaded(),
            })
            .collect(),
        DocKind::Folder { .. } => {
            // virtual root for the tree UI
            vec![NodeDto {
                path: Vec::new(),
                tree_path: Vec::new(),
                doc_id: doc.id,
                name: doc
                    .path
                    .as_ref()
                    .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                    .or_else(|| Some("Folder".into())),
                tag_type: "Folder".into(),
                list_element_type: None,
                value: None,
                child_count: 0,
                expandable: true,
            }]
        }
    }
}

/// File extensions that folder documents offer as openable children.
pub fn is_openable_file_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    [".nbt", ".dat", ".dat_old", ".mca", ".mcr", ".snbt", ".json", ".mcstructure", ".litematic", ".schem", ".construction"]
        .iter()
        .any(|ext| lower.ends_with(ext))
}

/// Lists a directory as folder-document children: subdirectories and
/// openable files. Paths are navigation-only (no edit path).
pub fn scan_dir(dir: &std::path::Path, tree_prefix: &[PathSeg], folder_doc_id: u64) -> Vec<NodeDto> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut folders: Vec<NodeDto> = Vec::new();
    let mut files: Vec<NodeDto> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if !is_dir && !is_openable_file_name(&name) {
            continue;
        }
        let mut tree_path = tree_prefix.to_vec();
        tree_path.push(PathSeg::File { file: name.clone() });
        let dto = NodeDto {
            path: Vec::new(), // navigation-only node
            tree_path,
            doc_id: folder_doc_id,
            name: Some(name),
            tag_type: if is_dir { "Folder" } else { "File" }.into(),
            list_element_type: None,
            value: None,
            child_count: 0,
            expandable: true,
        };
        if is_dir {
            folders.push(dto);
        } else {
            files.push(dto);
        }
    }
    // directories first, then files, both alphabetically
    folders.extend(files);
    let mut result = folders;
    result.sort_by(|a, b| {
        let ta = if a.tag_type == "Folder" { 0 } else { 1 };
        let tb = if b.tag_type == "Folder" { 0 } else { 1 };
        ta.cmp(&tb).then(a.name.cmp(&b.name))
    });
    result
}

/// Resolves the physical path of a file segment chain inside a folder document.
pub fn folder_child_path(folder_path: &PathBuf, file_segments: &[PathSeg]) -> Option<PathBuf> {
    let mut path = folder_path.clone();
    for seg in file_segments {
        match seg {
            PathSeg::File { file } => path = path.join(file),
            _ => return None,
        }
    }
    Some(path)
}

// ---------- loading ----------

/// Tries to load a file the same ways as the C# NbtFile.TryCreate:
/// SNBT first, then NBT (BE), NBT (LE), NBT (LE + bedrock header).
/// Region files (.mca/.mcr) load through RegionFile.
pub fn open_file(path: &PathBuf) -> NbtResult<(Option<PathBuf>, DocKind)> {
    // directories become folder documents (virtual containers)
    if path.is_dir() {
        return Ok((
            Some(path.clone()),
            DocKind::Folder {
                loaded_files: std::collections::HashMap::new(),
            },
        ));
    }
    let lower = path.to_string_lossy().to_lowercase();
    if lower.ends_with(".mcr") || lower.ends_with(".mca") {
        let region = RegionFile::try_create(path)?;
        return Ok((Some(path.clone()), DocKind::Region { region }));
    }

    let data = std::fs::read(path)?;

    // SNBT: must start with '{'
    let looks_snbt = data.first().map(|b| *b == b'{').unwrap_or(false)
        && std::str::from_utf8(&data[..data.len().min(8)]).is_ok();
    if looks_snbt {
        if let Ok(text) = std::string::String::from_utf8(data.clone()) {
            if let Ok(tag) = fnbt::SnbtParser::parse(&text, false) {
                if tag.as_compound().is_some() {
                    let minified = !text.contains('\n');
                    let json = lower.ends_with(".json");
                    return Ok((
                        Some(path.clone()),
                        DocKind::Nbt {
                            root_name: String::new(),
                            root: tag,
                            settings: Some(ExportSettings::as_snbt(minified, json)),
                        },
                    ));
                }
            }
        }
    }

    // binary NBT attempts
    let attempts: [(Option<Compression>, bool, bool); 3] = [
        (None, true, false),  // java files
        (None, false, false), // bedrock files
        (None, false, true),  // bedrock level.dat files
    ];
    let mut first_success: Option<NbtResult<(String, NbtTag, Compression, bool, bool)>> = None;
    for (_, big_endian, bedrock_header) in attempts {
        let payload = if bedrock_header { &data[8.min(data.len())..] } else { &data[..] };
        let result = fnbt::NbtFile::load_from_bytes(payload, None, big_endian).map(|f| {
            (f.root_name.clone(), f.root.clone(), f.file_compression, big_endian, bedrock_header)
        });
        match result {
            Ok((name, root, compression, be, bh)) => {
                let suspicious = match &root {
                    NbtTag::Compound(c) => c.is_empty(),
                    _ => false,
                } || looks_suspicious(&root);
                if !suspicious {
                    let settings = ExportSettings::as_nbt(compression, be, bh);
                    return Ok((
                        Some(path.clone()),
                        DocKind::Nbt {
                            root_name: name,
                            root,
                            settings: Some(settings),
                        },
                    ));
                }
                if first_success.is_none() {
                    first_success = Some(Ok((name, root, compression, be, bh)));
                }
            }
            Err(e) => {
                if first_success.is_none() {
                    first_success = Some(Err(e));
                }
            }
        }
    }
    match first_success {
        Some(Ok((name, root, compression, be, bh))) => {
            let settings = ExportSettings::as_nbt(compression, be, bh);
            Ok((
                Some(path.clone()),
                DocKind::Nbt {
                    root_name: name,
                    root,
                    settings: Some(settings),
                },
            ))
        }
        Some(Err(e)) => Err(e),
        None => Err(NbtError::Format("Could not load file".into())),
    }
}

fn looks_suspicious(tag: &NbtTag) -> bool {
    match tag {
        NbtTag::String(s) => s.chars().any(|c| c.is_control()),
        NbtTag::Compound(c) => c.iter().any(|(name, t)| {
            name.chars().any(|ch| ch.is_control()) || looks_suspicious(t)
        }),
        NbtTag::List(l) => l.as_slice().iter().any(looks_suspicious),
        _ => false,
    }
}

// ---------- saving ----------

pub fn save_document(doc: &mut Document, path: Option<&PathBuf>) -> NbtResult<()> {
    match (&mut doc.kind, path) {
        (DocKind::Nbt { root_name, root, settings }, Some(p)) => {
            let settings = settings
                .as_ref()
                .ok_or_else(|| NbtError::Format("No export settings".into()))?;
            settings.export(p, root_name, root)?;
            doc.path = Some(p.clone());
            doc.has_unsaved_changes = false;
            Ok(())
        }
        (DocKind::Nbt { .. }, None) => {
            let current = doc
                .path
                .clone()
                .ok_or_else(|| NbtError::Format("File has no path; use Save As".into()))?;
            save_document(doc, Some(&current))
        }
        (DocKind::Region { region }, Some(p)) => {
            region.save_as(p)?;
            doc.path = Some(p.clone());
            doc.has_unsaved_changes = false;
            Ok(())
        }
        (DocKind::Region { .. }, None) => {
            let current = doc
                .path
                .clone()
                .ok_or_else(|| NbtError::Format("File has no path; use Save As".into()))?;
            save_document(doc, Some(&current))
        }
        // folders save their children individually, not as a whole
        (DocKind::Folder { .. }, _) => Err(NbtError::Argument(
            "Folders cannot be saved directly; save the individual files".into(),
        )),
    }
}

// ---------- shared helpers ----------

pub fn default_snbt_options(expanded: bool) -> SnbtOptions {
    if expanded {
        SnbtOptions::default_expanded()
    } else {
        SnbtOptions::default_options()
    }
}

/// Generates an automatic name for a new child in a compound (C# GetAutomaticName).
pub fn get_automatic_name(compound: &NbtCompound, desired: Option<&str>, tag_type: NbtTagType) -> String {
    let basename = desired
        .map(|s| s.to_string())
        .unwrap_or_else(|| tag_type.canonical_name().unwrap_or("tag").to_lowercase().replace("tag_", "_").replace('_', "_"));
    if !compound.contains(&basename) {
        return basename;
    }
    for i in 1..999999 {
        let name = format!("{basename}{i}");
        if !compound.contains(&name) {
            return name;
        }
    }
    "tag".into()
}

// ---------- tests ----------

#[cfg(test)]
mod tests {
    use super::*;

    fn nbt_doc() -> Document {
        let mut root = NbtCompound::new();
        let mut a = NbtCompound::new();
        a.set("x", NbtTag::Int(1));
        root.set("a", NbtTag::Compound(a));
        root.set("b", NbtTag::Int(2));
        let mut list_items = NbtList::new();
        list_items.add(NbtTag::Int(10));
        root.set("list", NbtTag::List(list_items));
        Document {
            id: 1,
            path: None,
            has_unsaved_changes: false,
            kind: DocKind::Nbt {
                root_name: String::new(),
                root: NbtTag::Compound(root),
                settings: None,
            },
            undo: UndoHistory::default(),
        }
    }

    fn get_child(root: &NbtCompound, name: &str) -> NbtTag {
        root.get(name).unwrap().clone()
    }

    #[test]
    fn move_cross_parent_and_undo() {
        let mut doc = nbt_doc();
        // move root["b"] into root["a"] (as a.x's sibling)
        let src = vec![PathSeg::Name("b".into())];
        let dest = vec![PathSeg::Name("a".into())];
        move_tag(&mut doc, &src, &dest, 1).unwrap();

        let DocKind::Nbt { root, .. } = &doc.kind else { panic!() };
        let c = root.as_compound().unwrap();
        assert!(c.get("b").is_none(), "b removed from root");
        let a = c.get("a").unwrap().as_compound().unwrap();
        assert_eq!(a.get("b").unwrap().int_value().unwrap(), 2);
        assert_eq!(a.len(), 2, "a contains x and b");

        // undo puts it back
        assert!(undo(&mut doc));
        let DocKind::Nbt { root, .. } = &doc.kind else { panic!() };
        let c = root.as_compound().unwrap();
        assert_eq!(c.get("b").unwrap().int_value().unwrap(), 2);
        assert!(c.get("a").unwrap().as_compound().unwrap().get("b").is_none());

        // redo moves it again
        assert!(redo(&mut doc));
        let DocKind::Nbt { root, .. } = &doc.kind else { panic!() };
        let a = root
            .as_compound()
            .unwrap()
            .get("a")
            .unwrap()
            .as_compound()
            .unwrap();
        assert_eq!(a.get("b").unwrap().int_value().unwrap(), 2);
    }

    #[test]
    fn move_name_conflict_gets_automatic_name() {
        let mut doc = nbt_doc();
        // create a["b"] conflict: add "b" inside "a" first via direct set
        let mut a = NbtCompound::new();
        a.set("b", NbtTag::String("original".into()));
        let DocKind::Nbt { root, .. } = &mut doc.kind else { panic!() };
        root.as_compound_mut().unwrap().set("a", NbtTag::Compound(a));

        let src = vec![PathSeg::Name("b".into())];
        let dest = vec![PathSeg::Name("a".into())];
        move_tag(&mut doc, &src, &dest, 2).unwrap();

        let DocKind::Nbt { root, .. } = &doc.kind else { panic!() };
        let a = root.as_compound().unwrap().get("a").unwrap().as_compound().unwrap();
        assert_eq!(a.get("b").unwrap().string_value().unwrap(), "original");
        assert_eq!(
            a.get("b1").unwrap().int_value().unwrap(),
            2,
            "moved b renamed to b1 on conflict"
        );
    }

    #[test]
    fn move_into_descendant_rejected() {
        let mut doc = nbt_doc();
        let src = vec![PathSeg::Name("a".into())];
        let dest = vec![PathSeg::Name("a".into()), PathSeg::Name("x".into())];
        let result = move_tag(&mut doc, &src, &dest, 0);
        assert!(result.is_err());
    }

    #[test]
    fn move_list_type_mismatch_rejected() {
        let mut doc = nbt_doc();
        let src = vec![PathSeg::Name("b".into())]; // Int(2)
        let dest = vec![PathSeg::Name("a".into())]; // compound → fine
        move_tag(&mut doc, &src, &dest, 2).unwrap();

        // now move compound "a" into "list" (Int items) — must fail
        let src = vec![PathSeg::Name("a".into())];
        let dest = vec![PathSeg::Name("list".into())];
        let result = move_tag(&mut doc, &src, &dest, 0);
        assert!(result.is_err());
    }

    #[test]
    fn batch_delete_and_undo_restores_all() {
        let mut doc = nbt_doc();
        let paths = vec![
            vec![PathSeg::Name("b".into())],
            vec![PathSeg::Name("list".into())],
        ];
        let (paths_owned): Vec<TreePath> = paths;
        // delete via the same logic the command uses
        let mut entries: Vec<UndoEntry> = Vec::new();
        for path in &paths_owned {
            let before = snapshot(&doc, path);
            apply_edit_state(&mut doc, path, &EditState::Missing).unwrap();
            entries.push(UndoEntry::Tag {
                path: path.clone(),
                before,
                after: EditState::Missing,
                description: "batch".into(),
            });
        }
        doc.undo.push(UndoEntry::Batch(entries));
        doc.has_unsaved_changes = true;

        let DocKind::Nbt { root, .. } = &doc.kind else { panic!() };
        let c = root.as_compound().unwrap();
        assert!(c.get("b").is_none() && c.get("list").is_none());

        assert!(undo(&mut doc));
        let DocKind::Nbt { root, .. } = &doc.kind else { panic!() };
        let c = root.as_compound().unwrap();
        assert_eq!(get_child(&c, "b").int_value().unwrap(), 2);
        assert_eq!(get_child(&c, "list").as_list().unwrap().len(), 1);
    }

    #[test]
    fn same_parent_reorder_and_undo() {
        let mut doc = nbt_doc();
        // reorder: move "a" (index 0) after "list" (index 2) → dest_index 3
        let src = vec![PathSeg::Name("a".into())];
        move_tag(&mut doc, &src, &[], 3).unwrap();

        let DocKind::Nbt { root, .. } = &doc.kind else { panic!() };
        let c = root.as_compound().unwrap();
        let names: Vec<&str> = c.names().collect();
        assert_eq!(names, vec!["b", "list", "a"]);

        assert!(undo(&mut doc));
        let DocKind::Nbt { root, .. } = &doc.kind else { panic!() };
        let names: Vec<&str> = root.as_compound().unwrap().names().collect();
        assert_eq!(names, vec!["a", "b", "list"]);
    }
}

#[cfg(test)]
mod folder_tests {
    use super::*;

    #[test]
    fn is_openable_file_name_filters_by_extension() {
        assert!(is_openable_file_name("level.dat"));
        assert!(is_openable_file_name("r.0.0.MCA"));
        assert!(is_openable_file_name("blockstates.json"));
        assert!(!is_openable_file_name("notes.txt"));
        assert!(!is_openable_file_name("README.md"));
    }

    #[test]
    fn folder_child_path_joins_file_segments() {
        let root = PathBuf::from("/tmp/world");
        let segs = vec![
            PathSeg::File { file: "region".into() },
            PathSeg::File { file: "r.0.0.mca".into() },
        ];
        let path = folder_child_path(&root, &segs).unwrap();
        assert!(path.ends_with("region/r.0.0.mca") || path.ends_with("region\r.0.0.mca"));
        // non-file segments are rejected
        assert!(folder_child_path(&root, &[PathSeg::Name("x".into())]).is_none());
    }

    #[test]
    fn scan_dir_lists_dirs_first_and_filters_files() {
        let dir = std::env::temp_dir().join(format!("nbtstudio_scan_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("subdir")).unwrap();
        std::fs::create_dir_all(dir.join("adir")).unwrap();
        std::fs::write(dir.join("level.dat"), b"x").unwrap();
        std::fs::write(dir.join("notes.txt"), b"skip").unwrap();
        let dtos = scan_dir(&dir, &[], 42);
        let types: Vec<&str> = dtos.iter().map(|d| d.tag_type.as_str()).collect();
        assert_eq!(types, vec!["Folder", "Folder", "File"], "dirs first, txt filtered");
        let names: Vec<&str> = dtos.iter().map(|d| d.name.as_deref().unwrap()).collect();
        assert_eq!(names, vec!["adir", "subdir", "level.dat"]);
        assert!(dtos.iter().all(|d| d.doc_id == 42));
        assert!(dtos.iter().all(|d| matches!(d.tree_path.last(), Some(PathSeg::File { .. }))));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
