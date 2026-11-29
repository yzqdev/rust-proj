//! Rust port of the fNbt library (from tryashtar/nbt-studio) plus the
//! NbtStudio data layer: SNBT parsing/making, region files, chunk editing.
//!
//! The C# original is an object graph with parent pointers and change events.
//! Here the tag tree is a plain value tree; the application layer (nbt-studio
//! src-tauri crate) maintains node identities and undo on top of it.

pub mod binary;
pub mod export;
pub mod region;
pub mod snbt;
pub mod writer;

pub use binary::{Compression, NbtFile};
pub use export::ExportSettings;
pub use region::{Chunk, RegionFile};
pub use snbt::{to_snbt, SnbtOptions, SnbtParser};
pub use writer::NbtWriter;

use std::fmt;

/// Maximum NBT nesting depth, guards against stack overflow from corrupt data.
/// Same limit as the C# reader (fNbt.NbtBinaryReader.MaxDepth).
pub const MAX_DEPTH: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NbtTagType {
    End = 0x00,
    Byte = 0x01,
    Short = 0x02,
    Int = 0x03,
    Long = 0x04,
    Float = 0x05,
    Double = 0x06,
    ByteArray = 0x07,
    String = 0x08,
    List = 0x09,
    Compound = 0x0a,
    IntArray = 0x0b,
    LongArray = 0x0c,
    Unknown = 0xff,
}

impl NbtTagType {
    pub fn from_byte(b: u8) -> Result<NbtTagType> {
        match b {
            0x00 => Ok(NbtTagType::End),
            0x01 => Ok(NbtTagType::Byte),
            0x02 => Ok(NbtTagType::Short),
            0x03 => Ok(NbtTagType::Int),
            0x04 => Ok(NbtTagType::Long),
            0x05 => Ok(NbtTagType::Float),
            0x06 => Ok(NbtTagType::Double),
            0x07 => Ok(NbtTagType::ByteArray),
            0x08 => Ok(NbtTagType::String),
            0x09 => Ok(NbtTagType::List),
            0x0a => Ok(NbtTagType::Compound),
            0x0b => Ok(NbtTagType::IntArray),
            0x0c => Ok(NbtTagType::LongArray),
            _ => Err(NbtError::Format(format!("NBT tag type out of range: {b}"))),
        }
    }

    /// Canonical (Notchy) name, e.g. "TAG_Byte_Array" for ByteArray.
    pub fn canonical_name(self) -> Option<&'static str> {
        match self {
            NbtTagType::Byte => Some("TAG_Byte"),
            NbtTagType::ByteArray => Some("TAG_Byte_Array"),
            NbtTagType::Compound => Some("TAG_Compound"),
            NbtTagType::Double => Some("TAG_Double"),
            NbtTagType::End => Some("TAG_End"),
            NbtTagType::Float => Some("TAG_Float"),
            NbtTagType::Int => Some("TAG_Int"),
            NbtTagType::IntArray => Some("TAG_Int_Array"),
            NbtTagType::LongArray => Some("TAG_Long_Array"),
            NbtTagType::List => Some("TAG_List"),
            NbtTagType::Long => Some("TAG_Long"),
            NbtTagType::Short => Some("TAG_Short"),
            NbtTagType::String => Some("TAG_String"),
            _ => None,
        }
    }

    /// Whether tags of this type carry a scalar value (all but Compound/List/End).
    pub fn has_value(self) -> bool {
        !matches!(
            self,
            NbtTagType::Compound | NbtTagType::End | NbtTagType::List | NbtTagType::Unknown
        )
    }
}

#[derive(Debug)]
pub enum NbtError {
    /// Malformed NBT/SNBT data (C# NbtFormatException / FormatException).
    Format(String),
    /// Data ended earlier than expected (C# EndOfStreamException).
    EndOfStream,
    Io(std::io::Error),
    /// Type mismatch when casting (C# InvalidCastException / InvalidOperationException).
    InvalidCast(String),
    /// Wrong argument (C# ArgumentException).
    Argument(String),
}

impl fmt::Display for NbtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NbtError::Format(s) => write!(f, "{s}"),
            NbtError::EndOfStream => write!(f, "unexpected end of stream"),
            NbtError::Io(e) => write!(f, "{e}"),
            NbtError::InvalidCast(s) => write!(f, "{s}"),
            NbtError::Argument(s) => write!(f, "{s}"),
        }
    }
}

impl std::error::Error for NbtError {}

impl Default for NbtTagType {
    fn default() -> Self {
        // C# Unknown default; used for empty NbtList element types
        NbtTagType::Unknown
    }
}

impl From<std::io::Error> for NbtError {
    fn from(e: std::io::Error) -> Self {
        if e.kind() == std::io::ErrorKind::UnexpectedEof {
            NbtError::EndOfStream
        } else {
            NbtError::Io(e)
        }
    }
}

pub type Result<T> = std::result::Result<T, NbtError>;

/// An ordered map of named tags. The C# version uses an OrderedDictionary;
/// entries keep insertion order, and lookups scan by name.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NbtCompound {
    pub(crate) entries: Vec<(String, NbtTag)>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct NbtList {
    pub(crate) items: Vec<NbtTag>,
    /// Element type; Unknown for an empty list. Written as End (0) when empty.
    pub(crate) list_type: NbtTagType,
}

#[derive(Debug, Clone, PartialEq)]
pub enum NbtTag {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(Vec<u8>),
    String(String),
    List(NbtList),
    Compound(NbtCompound),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
}

impl NbtTag {
    pub fn tag_type(&self) -> NbtTagType {
        match self {
            NbtTag::Byte(_) => NbtTagType::Byte,
            NbtTag::Short(_) => NbtTagType::Short,
            NbtTag::Int(_) => NbtTagType::Int,
            NbtTag::Long(_) => NbtTagType::Long,
            NbtTag::Float(_) => NbtTagType::Float,
            NbtTag::Double(_) => NbtTagType::Double,
            NbtTag::ByteArray(_) => NbtTagType::ByteArray,
            NbtTag::String(_) => NbtTagType::String,
            NbtTag::List(_) => NbtTagType::List,
            NbtTag::Compound(_) => NbtTagType::Compound,
            NbtTag::IntArray(_) => NbtTagType::IntArray,
            NbtTag::LongArray(_) => NbtTagType::LongArray,
        }
    }

    // ---- scalar accessors mirroring the C# *Value properties ----

    pub fn byte_value(&self) -> Result<u8> {
        match self {
            NbtTag::Byte(v) => Ok(*v as u8),
            _ => Err(self.cast_error("ByteValue")),
        }
    }

    pub fn short_value(&self) -> Result<i16> {
        match self {
            NbtTag::Byte(v) => Ok(*v as i16),
            NbtTag::Short(v) => Ok(*v),
            _ => Err(self.cast_error("ShortValue")),
        }
    }

    pub fn int_value(&self) -> Result<i32> {
        match self {
            NbtTag::Byte(v) => Ok(*v as i32),
            NbtTag::Short(v) => Ok(*v as i32),
            NbtTag::Int(v) => Ok(*v),
            _ => Err(self.cast_error("IntValue")),
        }
    }

    pub fn long_value(&self) -> Result<i64> {
        match self {
            NbtTag::Byte(v) => Ok(*v as i64),
            NbtTag::Short(v) => Ok(*v as i64),
            NbtTag::Int(v) => Ok(*v as i64),
            NbtTag::Long(v) => Ok(*v),
            _ => Err(self.cast_error("LongValue")),
        }
    }

    pub fn float_value(&self) -> Result<f32> {
        match self {
            NbtTag::Float(v) => Ok(*v),
            NbtTag::Double(v) => Ok(*v as f32),
            _ => self.numeric().map(|v| v as f32),
        }
    }

    pub fn double_value(&self) -> Result<f64> {
        match self {
            NbtTag::Float(v) => Ok(*v as f64),
            NbtTag::Double(v) => Ok(*v),
            _ => self.numeric().map(|v| v),
        }
    }

    pub fn byte_array_value(&self) -> Result<&[u8]> {
        match self {
            NbtTag::ByteArray(v) => Ok(v),
            _ => Err(self.cast_error("ByteArrayValue")),
        }
    }

    pub fn int_array_value(&self) -> Result<&[i32]> {
        match self {
            NbtTag::IntArray(v) => Ok(v),
            _ => Err(self.cast_error("IntArrayValue")),
        }
    }

    pub fn long_array_value(&self) -> Result<&[i64]> {
        match self {
            NbtTag::LongArray(v) => Ok(v),
            _ => Err(self.cast_error("LongArrayValue")),
        }
    }

    /// String value: exact for String, invariant stringified for numeric tags.
    pub fn string_value(&self) -> Result<String> {
        match self {
            NbtTag::String(s) => Ok(s.clone()),
            NbtTag::Byte(v) => Ok(v.to_string()),
            NbtTag::Short(v) => Ok(v.to_string()),
            NbtTag::Int(v) => Ok(v.to_string()),
            NbtTag::Long(v) => Ok(v.to_string()),
            NbtTag::Float(v) => Ok(crate::snbt::float_to_string(*v)),
            NbtTag::Double(v) => Ok(crate::snbt::double_to_string(*v)),
            _ => Err(self.cast_error("StringValue")),
        }
    }

    fn numeric(&self) -> Result<f64> {
        match self {
            NbtTag::Byte(v) => Ok(*v as f64),
            NbtTag::Short(v) => Ok(*v as f64),
            NbtTag::Int(v) => Ok(*v as f64),
            NbtTag::Long(v) => Ok(*v as f64),
            _ => Err(self.cast_error("numeric value")),
        }
    }

    fn cast_error(&self, what: &str) -> NbtError {
        let name = self.tag_type().canonical_name().unwrap_or("Unknown");
        NbtError::InvalidCast(format!("Cannot get {what} from {name}"))
    }

    // ---- container accessors ----

    pub fn as_compound(&self) -> Option<&NbtCompound> {
        match self {
            NbtTag::Compound(c) => Some(c),
            _ => None,
        }
    }

    pub fn as_compound_mut(&mut self) -> Option<&mut NbtCompound> {
        match self {
            NbtTag::Compound(c) => Some(c),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Option<&NbtList> {
        match self {
            NbtTag::List(l) => Some(l),
            _ => None,
        }
    }

    pub fn as_list_mut(&mut self) -> Option<&mut NbtList> {
        match self {
            NbtTag::List(l) => Some(l),
            _ => None,
        }
    }

    /// Convenience: look up a child by name in a compound tag.
    pub fn get(&self, name: &str) -> Option<&NbtTag> {
        self.as_compound().and_then(|c| c.get(name))
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut NbtTag> {
        self.as_compound_mut().and_then(|c| c.get_mut(name))
    }

    // ---- SetEqualTo (ported from NbtUtil.cs) ----

    /// Pretty-prints this tag as if it were unnamed (the C# NbtTag.ToString()).
    pub fn to_pretty_string(&self) -> String {
        let mut sb = String::new();
        pretty_print_named("", self, "  ", 0, &mut sb);
        sb
    }

    /// Makes this tag's content equal to `source`'s, updating in place where
    /// possible (children with matching name+type are kept, order follows the
    /// template for compounds; list items are updated in place by index).
    pub fn set_equal_to(&mut self, source: &NbtTag) -> Result<()> {
        if self.tag_type() != source.tag_type() {
            return Err(NbtError::InvalidCast(format!(
                "Tag types must match: {:?} != {:?}",
                self.tag_type(),
                source.tag_type()
            )));
        }
        match (self, source) {
            (NbtTag::Compound(dest), NbtTag::Compound(src)) => {
                dest.set_compound_equal_to(src);
                Ok(())
            }
            (NbtTag::List(dest), NbtTag::List(src)) => {
                dest.set_list_equal_to(src);
                Ok(())
            }
            (dest, src) => {
                *dest = src.clone();
                Ok(())
            }
        }
    }
}

/// Depth-first pretty print with a known name, same layout as the C#
/// NbtTag.ToString(indentString). The root's own name is supplied by the caller
/// (NbtFile owns the root name in this port).
pub fn pretty_print_named(name: &str, tag: &NbtTag, indent_string: &str, indent_level: usize, sb: &mut String) {
    for _ in 0..indent_level {
        sb.push_str(indent_string);
    }
    match tag {
        NbtTag::Compound(c) => {
            sb.push_str("TAG_Compound");
            if !name.is_empty() {
                sb.push_str(&format!("(\"{name}\")"));
            }
            sb.push_str(&format!(": {} entries {{", c.entries.len()));
            if !c.entries.is_empty() {
                sb.push('\n');
                for (child_name, child) in &c.entries {
                    pretty_print_named(child_name, child, indent_string, indent_level + 1, sb);
                    sb.push('\n');
                }
                for _ in 0..indent_level {
                    sb.push_str(indent_string);
                }
            }
            sb.push('}');
        }
        NbtTag::List(l) => {
            sb.push_str("TAG_List");
            if !name.is_empty() {
                sb.push_str(&format!("(\"{name}\")"));
            }
            sb.push_str(&format!(": {} entries {{", l.items.len()));
            if !l.items.is_empty() {
                sb.push('\n');
                for item in &l.items {
                    // list items are nameless
                    pretty_print_named("", item, indent_string, indent_level + 1, sb);
                    sb.push('\n');
                }
                for _ in 0..indent_level {
                    sb.push_str(indent_string);
                }
            }
            sb.push('}');
        }
        _ => {
            sb.push_str(tag.tag_type().canonical_name().unwrap_or("TAG_Unknown"));
            if !name.is_empty() {
                sb.push_str(&format!("(\"{name}\")"));
            }
            sb.push_str(": ");
            match tag {
                NbtTag::String(s) => {
                    sb.push('"');
                    sb.push_str(s);
                    sb.push('"');
                }
                NbtTag::Byte(v) => sb.push_str(&format!("{}", v)), // i8 like C# sbyte print? see note
                NbtTag::Short(v) => sb.push_str(&v.to_string()),
                NbtTag::Int(v) => sb.push_str(&v.to_string()),
                NbtTag::Long(v) => sb.push_str(&v.to_string()),
                NbtTag::Float(v) => sb.push_str(&crate::snbt::float_to_string(*v)),
                NbtTag::Double(v) => sb.push_str(&crate::snbt::double_to_string(*v)),
                NbtTag::ByteArray(v) => sb.push_str(&format!("{} bytes", v.len())),
                NbtTag::IntArray(v) => sb.push_str(&format!("{} ints", v.len())),
                NbtTag::LongArray(v) => sb.push_str(&format!("{} longs", v.len())),
                _ => unreachable!("containers handled above"),
            }
        }
    }
}

impl NbtCompound {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_capacity(cap: usize) -> Self {
        Self {
            entries: Vec::with_capacity(cap),
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn contains(&self, name: &str) -> bool {
        self.entries.iter().any(|(k, _)| k == name)
    }

    pub fn get(&self, name: &str) -> Option<&NbtTag> {
        self.entries.iter().find(|(k, _)| k == name).map(|(_, v)| v)
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut NbtTag> {
        self.entries
            .iter_mut()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v)
    }

    pub fn index_tag(&self, i: usize) -> Option<&NbtTag> {
        self.entries.get(i).map(|(_, v)| v)
    }

    pub fn index_tag_mut(&mut self, i: usize) -> Option<&mut NbtTag> {
        self.entries.get_mut(i).map(|(_, v)| v)
    }

    pub fn index_name(&self, i: usize) -> Option<&str> {
        self.entries.get(i).map(|(k, _)| k.as_str())
    }

    /// Index of the entry with the given name, or None.
    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.entries.iter().position(|(k, _)| k == name)
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|(k, _)| k.as_str())
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &NbtTag)> {
        self.entries.iter().map(|(k, v)| (k.as_str(), v))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&str, &mut NbtTag)> {
        self.entries.iter_mut().map(|(k, v)| (k.as_str(), v))
    }

    /// Adds a named tag. Errors on duplicate names.
    pub fn add(&mut self, name: impl Into<String>, tag: NbtTag) -> Result<()> {
        let name = name.into();
        if self.contains(&name) {
            return Err(NbtError::Argument(format!(
                "A tag with the name '{name}' already exists in this compound"
            )));
        }
        self.entries.push((name, tag));
        Ok(())
    }

    /// Sets the entry with the given name, replacing it in place (keeping
    /// position) if present, appending otherwise. Mirrors the C# indexer set.
    pub fn set(&mut self, name: impl Into<String>, tag: NbtTag) {
        let name = name.into();
        if let Some(slot) = self.entries.iter_mut().find(|(k, _)| *k == name) {
            slot.1 = tag;
        } else {
            self.entries.push((name, tag));
        }
    }

    /// Inserts at the given index. Errors on duplicate names.
    pub fn insert(&mut self, index: usize, name: impl Into<String>, tag: NbtTag) -> Result<()> {
        let name = name.into();
        if self.contains(&name) {
            return Err(NbtError::Argument(format!(
                "Cannot insert: a tag with the name '{name}' already exists in this compound"
            )));
        }
        self.entries.insert(index, (name, tag));
        Ok(())
    }

    /// Removes the entry with the given name, keeping order.
    pub fn remove(&mut self, name: &str) -> Option<NbtTag> {
        let pos = self.index_of(name)?;
        Some(self.entries.remove(pos).1)
    }

    /// Removes the entry at the given index.
    pub fn remove_at(&mut self, index: usize) -> Option<(String, NbtTag)> {
        if index < self.entries.len() {
            Some(self.entries.remove(index))
        } else {
            None
        }
    }

    /// Renames an entry, keeping its position. Mirrors NbtCompound.RenameTag.
    pub fn rename(&mut self, old_name: &str, new_name: &str) -> Result<()> {
        if self.contains(new_name) {
            return Err(NbtError::Argument(
                "Cannot rename: a tag with the name already exists in this compound.".into(),
            ));
        }
        let pos = self
            .index_of(old_name)
            .ok_or_else(|| NbtError::Argument("Cannot rename: no tag found to rename.".into()))?;
        let slot = &mut self.entries[pos];
        slot.0 = new_name.to_string();
        Ok(())
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Replaces all entries with the given ones (used by sort/undo restore).
    pub fn set_entries(&mut self, entries: Vec<(String, NbtTag)>) {
        self.entries = entries;
    }

    pub fn entries(&self) -> &[(String, NbtTag)] {
        &self.entries
    }

    /// Sorts entries using the comparator; recursive sorts children compounds
    /// and lists-of-compounds too (mirrors NbtCompound.Sort with recursive=true).
    pub fn sort_by(&mut self, sorter: &dyn Fn(&str, &NbtTag, &str, &NbtTag) -> std::cmp::Ordering, recursive: bool) {
        if recursive {
            for (_, tag) in self.entries.iter_mut() {
                match tag {
                    NbtTag::Compound(sub) => sub.sort_by(sorter, true),
                    NbtTag::List(list) => sort_list_children(list, sorter),
                    _ => {}
                }
            }
        }
        self.entries
            .sort_by(|(an, av), (bn, bv)| sorter(an, av, bn, bv));
    }

    /// Port of NbtUtil.SetCompoundEqualTo: remove missing children, add new
    /// children (cloned), update common children in place, then re-order to
    /// match the template.
    pub fn set_compound_equal_to(&mut self, source: &NbtCompound) {
        let pseudo_contains = |compound: &NbtCompound, name: &str, ty: NbtTagType| -> bool {
            compound
                .get(name)
                .map(|t| t.tag_type() == ty)
                .unwrap_or(false)
        };

        let remove: Vec<String> = self
            .entries
            .iter()
            .filter(|(k, v)| !pseudo_contains(source, k, v.tag_type()))
            .map(|(k, _)| k.clone())
            .collect();
        let add: Vec<(String, NbtTag)> = source
            .entries
            .iter()
            .filter(|(k, v)| !pseudo_contains(self, k, v.tag_type()))
            .cloned()
            .collect();

        for name in &remove {
            self.remove(name);
        }
        for (name, tag) in add {
            // duplicate names can't occur (source is a valid compound)
            let _ = self.add(name, tag);
        }
        // update the surviving children in place
        for (name, tag) in self.entries.iter_mut() {
            if let Some(src) = source.get(name) {
                if src.tag_type() == tag.tag_type() {
                    let _ = tag.set_equal_to(src);
                }
            }
        }
        // reorder to match the template (ExistingCompoundSorter: by template index)
        self.entries
            .sort_by_key(|(k, _)| source.index_of(k).unwrap_or(usize::MAX));
    }
}

fn sort_list_children(
    list: &mut NbtList,
    sorter: &dyn Fn(&str, &NbtTag, &str, &NbtTag) -> std::cmp::Ordering,
) {
    match list.list_type {
        NbtTagType::Compound => {
            for item in list.items.iter_mut() {
                if let NbtTag::Compound(sub) = item {
                    sub.sort_by(sorter, true);
                }
            }
        }
        NbtTagType::List => {
            for item in list.items.iter_mut() {
                if let NbtTag::List(sub) = item {
                    sort_list_children(sub, sorter);
                }
            }
        }
        _ => {}
    }
}

impl NbtList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn list_type(&self) -> NbtTagType {
        self.list_type
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn get(&self, i: usize) -> Option<&NbtTag> {
        self.items.get(i)
    }

    pub fn get_mut(&mut self, i: usize) -> Option<&mut NbtTag> {
        self.items.get_mut(i)
    }

    pub fn iter(&self) -> std::slice::Iter<'_, NbtTag> {
        self.items.iter()
    }

    /// Direct access to the items for tree building in the app layer.
    pub fn as_slice(&self) -> &[NbtTag] {
        &self.items
    }

    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, NbtTag> {
        self.items.iter_mut()
    }

    /// Appends an item, setting the list type. Callers must ensure type
    /// consistency (the app layer checks CanAdd like the C# DoAdd).
    pub fn add(&mut self, tag: NbtTag) {
        self.list_type = tag.tag_type();
        self.items.push(tag);
    }

    pub fn insert(&mut self, index: usize, tag: NbtTag) {
        self.list_type = tag.tag_type();
        self.items.insert(index, tag);
    }

    pub fn remove(&mut self, index: usize) -> Option<NbtTag> {
        if index >= self.items.len() {
            return None;
        }
        let tag = self.items.remove(index);
        if self.items.is_empty() {
            self.list_type = NbtTagType::Unknown;
        }
        Some(tag)
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.list_type = NbtTagType::Unknown;
    }

    pub fn set_items(&mut self, items: Vec<NbtTag>) {
        self.list_type = items
            .first()
            .map(|t| t.tag_type())
            .unwrap_or(NbtTagType::Unknown);
        self.items = items;
    }

    /// Port of NbtUtil.SetListEqualTo.
    pub fn set_list_equal_to(&mut self, source: &NbtList) {
        if self.list_type != source.list_type {
            self.clear();
        }
        while self.items.len() > source.items.len() {
            self.items.pop();
        }
        let needs_updating = self.items.len();
        if source.items.len() > self.items.len() {
            self.items
                .extend(source.items[self.items.len()..].iter().cloned());
        }
        for i in 0..needs_updating {
            let _ = self.items[i].set_equal_to(&source.items[i]);
        }
        if !self.items.is_empty() {
            self.list_type = self.items[0].tag_type();
        }
    }
}
