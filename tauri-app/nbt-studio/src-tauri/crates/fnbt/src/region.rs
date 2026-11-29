//! Region file (.mca/.mcr) and chunk editing (port of NbtStudio RegionFile.cs / Chunk.cs).
//!
//! Data-safety semantics preserved from the C# original:
//! - saves go through a temp file + rename (a failed save never corrupts the region)
//! - external chunks (data in .mcc, high bit of compression byte) keep their
//!   original raw bytes on save
//! - corrupt chunks are written as empty (removed) rather than garbage
//! - saving truncates removed chunks

use crate::binary::Compression;
use crate::export::{read_exact_bytes, write_file_atomically};
use crate::{NbtCompound, NbtError, NbtTag, Result};
use regex::Regex;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const CHUNK_X_DIMENSION: usize = 32;
pub const CHUNK_Z_DIMENSION: usize = 32;
pub const BLOCKS_X_DIMENSION: usize = 16;
pub const BLOCKS_Z_DIMENSION: usize = 16;
const HEADER_SIZE: usize = 8192;
const SECTOR: usize = 4096;

#[derive(Debug, Clone)]
pub struct Chunk {
    pub x: i32,
    pub z: i32,
    /// Parsed root compound when the chunk is loaded.
    pub data: Option<NbtCompound>,
    pub offset: u32,
    pub size: u32,
    pub compression: Compression,
    pub is_corrupt: bool,
    pub is_external: bool,
    pub external_compression: u8,
    pub has_unsaved_changes: bool,
}

impl Chunk {
    pub fn is_loaded(&self) -> bool {
        self.data.is_some()
    }

    /// A fresh chunk from data (C# Chunk.EmptyChunk), zlib compressed.
    pub fn empty(data: NbtCompound, x: i32, z: i32) -> Chunk {
        Chunk {
            x,
            z,
            data: Some(data),
            offset: 0,
            size: 0,
            compression: Compression::ZLib,
            is_corrupt: false,
            is_external: false,
            external_compression: 0,
            has_unsaved_changes: true,
        }
    }

    /// Serialized chunk bytes incl. the 5-byte header (length + compression).
    pub fn save_bytes(&self, source: &RegionSource) -> Result<Vec<u8>> {
        // external chunks are stored in a separate .mcc file; preserve their
        // original region bytes (length prefix + compression byte) untouched
        if self.is_external || !self.is_loaded() {
            return self.read_raw_data(source);
        }
        if self.is_corrupt {
            return Ok(Vec::new());
        }
        let data = self.data.as_ref().unwrap();
        let file = crate::binary::NbtFile::new("", NbtTag::Compound(data.clone()), true);
        let bytes = file.save_to_bytes(self.compression)?;
        let mut with_header = Vec::with_capacity(bytes.len() + 5);
        with_header.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
        with_header.push(match self.compression {
            Compression::GZip => 1,
            Compression::ZLib => 2,
            Compression::None => 3,
        });
        with_header.extend_from_slice(&bytes);
        Ok(with_header)
    }

    fn read_raw_data(&self, source: &RegionSource) -> Result<Vec<u8>> {
        let path = source
            .path()
            .ok_or_else(|| NbtError::Format("Chunk has no source region file".into()))?;
        let mut file = std::fs::File::open(path)?;
        file.seek(SeekFrom::Start(self.offset as u64))?;
        read_exact_bytes(&mut file, self.size as usize)
    }

    pub fn mark_saved(&mut self) {
        self.has_unsaved_changes = false;
    }
}

/// Where raw (unread) chunk data comes from; differs from the region's path
/// when saving to a new file.
#[derive(Debug, Clone, Default)]
pub struct RegionSource {
    path: Option<PathBuf>,
}

impl RegionSource {
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegionCoords {
    pub x: i32,
    pub z: i32,
}

impl RegionCoords {
    /// Parses coords from a filename like "r.-1.3.mca" (C# CoordsRegex).
    pub fn from_filename(filename: &str) -> Option<RegionCoords> {
        let regex = coords_regex();
        let caps = regex.captures(filename)?;
        let x: i32 = caps["x"].parse().ok()?;
        let z: i32 = caps["z"].parse().ok()?;
        Some(RegionCoords { x, z })
    }
}

fn coords_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^r\.(?<x>-?[0-9]+)\.(?<z>-?[0-9]+)").unwrap())
}

#[derive(Debug, Default)]
pub struct RegionFile {
    pub path: Option<PathBuf>,
    source_path: Option<PathBuf>,
    /// Indexed by z * 32 + x.
    chunks: Vec<Option<Chunk>>,
    locations: Vec<u8>,
    timestamps: Vec<u8>,
    pub chunk_count: usize,
    pub has_chunk_changes: bool,
}

fn index_of(x: usize, z: usize) -> usize {
    z * CHUNK_Z_DIMENSION + x
}

impl RegionFile {
    /// Loads a region file; errors on malformed headers/chunks.
    pub fn try_create(path: &Path) -> Result<RegionFile> {
        let mut region = RegionFile {
            path: Some(path.to_path_buf()),
            source_path: Some(path.to_path_buf()),
            ..Default::default()
        };
        region.load()?;
        Ok(region)
    }

    /// A brand-new empty region with no file path (C# EmptyRegion).
    pub fn empty() -> RegionFile {
        RegionFile {
            chunks: (0..CHUNK_X_DIMENSION * CHUNK_Z_DIMENSION).map(|_| None).collect(),
            locations: vec![0u8; SECTOR],
            timestamps: vec![0u8; SECTOR],
            ..Default::default()
        }
    }

    fn load(&mut self) -> Result<()> {
        self.chunks = (0..CHUNK_X_DIMENSION * CHUNK_Z_DIMENSION).map(|_| None).collect();
        self.locations = vec![0u8; SECTOR];
        self.timestamps = vec![0u8; SECTOR];
        self.chunk_count = 0;

        let path = self
            .source_path
            .as_ref()
            .or(self.path.as_ref())
            .ok_or_else(|| NbtError::Format("Region has no file path".into()))?;
        let mut stream = std::fs::File::open(path)?;
        let file_len = stream.metadata()?.len() as usize;
        self.locations = read_exact_bytes(&mut stream, SECTOR)?;
        self.timestamps = read_exact_bytes(&mut stream, SECTOR)?;

        let mut first_pending: Option<(usize, usize)> = None;
        for z in 0..CHUNK_Z_DIMENSION {
            for x in 0..CHUNK_X_DIMENSION {
                let offset = self.chunk_offset(x, z);
                let size = self.chunk_size(x, z);
                if offset > 0 && offset < HEADER_SIZE {
                    return Err(NbtError::Format(format!(
                        "Invalid region file, thinks there's a chunk at position {offset} but the header tables are there"
                    )));
                }
                if offset > file_len {
                    return Err(NbtError::Format(format!(
                        "Invalid region file, thinks there's a {size}-long chunk at position {offset} but file is only {file_len} long"
                    )));
                }
                if size > 0 {
                    self.chunk_count += 1;
                    self.chunks[index_of(x, z)] = Some(Chunk {
                        x: x as i32,
                        z: z as i32,
                        data: None,
                        offset: offset as u32,
                        size: size as u32,
                        compression: Compression::ZLib,
                        is_corrupt: false,
                        is_external: false,
                        external_compression: 0,
                        has_unsaved_changes: false,
                    });
                    if first_pending.is_none() {
                        first_pending = Some((x, z));
                    }
                }
            }
        }
        if self.chunk_count == 0 {
            return Err(NbtError::Format("Region doesn't contain any chunks".into()));
        }
        // load the first one to check if this is really a region file
        if let Some((x, z)) = first_pending {
            self.load_chunk(x, z)?;
        }
        Ok(())
    }

    pub fn get_chunk(&self, x: usize, z: usize) -> Option<&Chunk> {
        if x >= CHUNK_X_DIMENSION || z >= CHUNK_Z_DIMENSION {
            return None;
        }
        self.chunks[index_of(x, z)].as_ref()
    }

    pub fn get_chunk_mut(&mut self, x: usize, z: usize) -> Option<&mut Chunk> {
        if x >= CHUNK_X_DIMENSION || z >= CHUNK_Z_DIMENSION {
            return None;
        }
        self.chunks[index_of(x, z)].as_mut()
    }

    /// All present chunks with their coordinates.
    pub fn all_chunks(&self) -> impl Iterator<Item = (usize, usize, &Chunk)> {
        self.chunks.iter().enumerate().filter_map(|(i, c)| {
            c.as_ref().map(|chunk| (i % CHUNK_Z_DIMENSION, i / CHUNK_Z_DIMENSION, chunk))
        })
    }

    pub fn available_coords(&self, starting_x: usize, starting_z: usize) -> Vec<(usize, usize)> {
        let mut result = Vec::new();
        for x in starting_x..CHUNK_X_DIMENSION {
            let z_start = if x == starting_x { starting_z } else { 0 };
            for z in z_start..CHUNK_Z_DIMENSION {
                if self.get_chunk(x, z).is_none() {
                    result.push((x, z));
                }
            }
        }
        result
    }

    /// Parses and loads a chunk's data from the region file.
    /// External chunks stay unloaded. Corrupt chunks are removed.
    pub fn load_chunk(&mut self, x: usize, z: usize) -> Result<()> {
        let (offset, size) = {
            let chunk = self
                .get_chunk(x, z)
                .ok_or_else(|| NbtError::Argument("No chunk at those coordinates".into()))?;
            if chunk.is_corrupt || chunk.is_external || chunk.is_loaded() {
                return Ok(());
            }
            (chunk.offset as usize, chunk.size as usize)
        };
        let path = self
            .source_path
            .as_ref()
            .or(self.path.as_ref())
            .ok_or_else(|| NbtError::Format("Region has no file path".into()))?
            .clone();
        let mut file = std::fs::File::open(&path)?;
        file.seek(SeekFrom::Start(offset as u64 + 4))?;
        let mut compression_byte = [0u8; 1];
        let n = file.read(&mut compression_byte)?;
        if n == 0 {
            self.mark_corrupt_and_remove(x, z);
            return Err(NbtError::EndOfStream);
        }
        if compression_byte[0] & (1 << 7) != 0 {
            // external chunk: payload lives in a .mcc file
            let chunk = self.get_chunk_mut(x, z).unwrap();
            chunk.is_external = true;
            chunk.external_compression = compression_byte[0];
            return Ok(());
        }
        let payload_len = size.saturating_sub(5);
        let mut payload = vec![0u8; payload_len];
        let read = file.read(&mut payload)?;
        payload.truncate(read);
        let result = crate::binary::NbtFile::load_from_bytes(&payload, None, true);
        match result {
            Ok(parsed) => match parsed.root {
                NbtTag::Compound(compound) => {
                    let chunk = self.get_chunk_mut(x, z).unwrap();
                    chunk.data = Some(compound);
                    chunk.compression = parsed.file_compression;
                    chunk.has_unsaved_changes = false;
                    Ok(())
                }
                _ => {
                    self.mark_corrupt_and_remove(x, z);
                    Err(NbtError::Format("Chunk did not contain an NBT compound".into()))
                }
            },
            Err(e) => {
                self.mark_corrupt_and_remove(x, z);
                Err(e)
            }
        }
    }

    fn mark_corrupt_and_remove(&mut self, x: usize, z: usize) {
        if let Some(chunk) = self.get_chunk_mut(x, z) {
            chunk.is_corrupt = true;
        }
        self.remove_chunk(x, z);
    }

    /// Removes the chunk at the coordinates (C# RegionFile.RemoveChunk).
    pub fn remove_chunk(&mut self, x: usize, z: usize) -> Option<Chunk> {
        let slot = self.chunks.get_mut(index_of(x, z))?;
        if slot.is_some() {
            self.has_chunk_changes = true;
        }
        let removed = slot.take();
        if removed.is_some() {
            self.chunk_count -= 1;
        }
        removed
    }

    /// Adds a loaded chunk with the given data (C# Chunk.EmptyChunk + AddChunk).
    pub fn add_chunk(&mut self, x: i32, z: i32, data: NbtCompound) -> Result<()> {
        let (ux, uz) = (x as usize, z as usize);
        if ux >= CHUNK_X_DIMENSION || uz >= CHUNK_Z_DIMENSION {
            return Err(NbtError::Argument(format!(
                "Chunk coordinates out of range: {x}, {z}"
            )));
        }
        if self.chunks[index_of(ux, uz)].is_some() {
            return Err(NbtError::Argument(format!(
                "There is already a chunk at coordinates {x}, {z}"
            )));
        }
        self.chunks[index_of(ux, uz)] = Some(Chunk::empty(data, x, z));
        self.chunk_count += 1;
        self.has_chunk_changes = true;
        Ok(())
    }

    /// Moves a chunk to new in-region coordinates (C# Chunk.Move: coordinate
    /// rewriting through remove + add).
    pub fn move_chunk(&mut self, from_x: i32, from_z: i32, to_x: i32, to_z: i32) -> Result<()> {
        let chunk = self
            .remove_chunk(from_x as usize, from_z as usize)
            .ok_or_else(|| NbtError::Argument("No chunk to move".into()))?;
        let mut chunk = chunk;
        chunk.x = to_x;
        chunk.z = to_z;
        let (ux, uz) = (to_x as usize, to_z as usize);
        if ux >= CHUNK_X_DIMENSION || uz >= CHUNK_Z_DIMENSION {
            // put it back where it was rather than losing it
            let mut restored = chunk;
            restored.x = from_x;
            restored.z = from_z;
            self.chunks[index_of(from_x as usize, from_z as usize)] = Some(restored);
            self.chunk_count += 1;
            return Err(NbtError::Argument(format!(
                "Chunk coordinates out of range: {to_x}, {to_z}"
            )));
        }
        if self.chunks[index_of(ux, uz)].is_some() {
            let mut restored = chunk;
            restored.x = from_x;
            restored.z = from_z;
            self.chunks[index_of(from_x as usize, from_z as usize)] = Some(restored);
            self.chunk_count += 1;
            return Err(NbtError::Argument(format!(
                "There is already a chunk at coordinates {to_x}, {to_z}"
            )));
        }
        self.chunks[index_of(ux, uz)] = Some(chunk);
        self.chunk_count += 1;
        self.has_chunk_changes = true;
        Ok(())
    }

    fn chunk_data_location(x: usize, z: usize) -> usize {
        // C# uses % on ints; coordinates here are always 0..32 so plain index
        (x % CHUNK_X_DIMENSION + (z % CHUNK_Z_DIMENSION) * CHUNK_Z_DIMENSION) * 4
    }

    fn chunk_size(&self, x: usize, z: usize) -> usize {
        let location = Self::chunk_data_location(x, z);
        SECTOR * self.locations[location + 3] as usize
    }

    fn chunk_offset(&self, x: usize, z: usize) -> usize {
        let location = Self::chunk_data_location(x, z);
        let raw = ((self.locations[location] as u32) << 16)
            | ((self.locations[location + 1] as u32) << 8)
            | (self.locations[location + 2] as u32);
        SECTOR * raw as usize
    }

    fn can_write_chunk(chunk: Option<&Chunk>) -> bool {
        chunk.map(|c| !c.is_corrupt).unwrap_or(false)
    }

    pub fn can_save(&self) -> bool {
        self.path.is_some()
    }

    /// Saves the region atomically: everything goes to a temp file first, then
    /// replaces the original (C# RegionFile.Save).
    pub fn save(&mut self) -> Result<()> {
        let path = self
            .path
            .clone()
            .ok_or_else(|| NbtError::Format("Region has no file path".into()))?;
        let source = RegionSource {
            path: self.source_path.clone().or_else(|| self.path.clone()),
        };

        // phase 1: collect chunk payloads (reads from source if needed)
        let mut payloads: Vec<Option<Vec<u8>>> = Vec::with_capacity(1024);
        for z in 0..CHUNK_Z_DIMENSION {
            for x in 0..CHUNK_X_DIMENSION {
                let payload = match self.get_chunk(x, z) {
                    Some(chunk) if Self::can_write_chunk(Some(chunk)) => Some(chunk.save_bytes(&source)?),
                    _ => None,
                };
                payloads.push(payload);
            }
        }

        // phase 2: rebuild location table and write plan
        let mut locations = self.locations.clone();
        let mut timestamps = self.timestamps.clone();
        let mut current_offset = HEADER_SIZE;
        let mut writes: Vec<(u64, Vec<u8>)> = Vec::new();
        let mut saved_chunks: Vec<(usize, usize)> = Vec::new();
        let mut i = 0;
        for z in 0..CHUNK_Z_DIMENSION {
            for x in 0..CHUNK_X_DIMENSION {
                let chunk = self.get_chunk(x, z);
                let update_timestamp = chunk.map(|c| c.is_loaded()).unwrap_or(false);
                let data = payloads[i].clone().unwrap_or_default();
                i += 1;
                let size = ((data.len() + SECTOR - 1) / SECTOR).min(255) as u8;
                let location = Self::chunk_data_location(x, z);
                if Self::can_write_chunk(chunk) {
                    let sector = (current_offset / SECTOR) as u32;
                    locations[location] = (sector >> 16) as u8;
                    locations[location + 1] = (sector >> 8) as u8;
                    locations[location + 2] = sector as u8;
                    writes.push((current_offset as u64, data.clone()));
                } else {
                    locations[location] = 0;
                    locations[location + 1] = 0;
                    locations[location + 2] = 0;
                }
                locations[location + 3] = size;
                if update_timestamp {
                    let now = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);
                    timestamps[location..location + 4].copy_from_slice(&(now as u32).to_be_bytes());
                }
                if Self::can_write_chunk(chunk) {
                    if let Some(c) = chunk {
                        if c.is_loaded() {
                            saved_chunks.push((x, z));
                        }
                    }
                }
                current_offset += data.len();
                current_offset = current_offset.div_ceil(SECTOR) * SECTOR;
            }
        }

        // phase 3: atomic write of header + all chunk data
        write_file_atomically(&path, &mut |file| {
            file.write_all(&locations)?;
            file.write_all(&timestamps)?;
            for (offset, data) in &writes {
                file.seek(SeekFrom::Start(*offset))?;
                file.write_all(data)?;
            }
            Ok(())
        })?;

        self.locations = locations;
        self.timestamps = timestamps;
        self.source_path = Some(path);
        for (x, z) in saved_chunks {
            if let Some(c) = self.get_chunk_mut(x, z) {
                c.mark_saved();
            }
        }
        self.has_chunk_changes = false;
        Ok(())
    }

    pub fn save_as(&mut self, path: &Path) -> Result<()> {
        self.path = Some(path.to_path_buf());
        self.save()
    }

    pub fn refresh(&mut self) -> Result<()> {
        self.load()?;
        self.has_chunk_changes = false;
        Ok(())
    }

    pub fn move_file(&mut self, path: &Path) -> Result<()> {
        if let Some(current) = &self.path {
            std::fs::rename(current, path)?;
            self.path = Some(path.to_path_buf());
            self.source_path = Some(path.to_path_buf());
        }
        Ok(())
    }

    /// The parsed data of a loaded chunk (convenience for the app layer).
    pub fn chunk_data(&self, x: usize, z: usize) -> Option<&NbtCompound> {
        self.get_chunk(x, z).and_then(|c| c.data.as_ref())
    }

    pub fn chunk_data_mut(&mut self, x: usize, z: usize) -> Option<&mut NbtCompound> {
        self.get_chunk_mut(x, z).and_then(|c| c.data.as_mut())
    }
}
