//! Atomic file writing (port of IOUtils.WriteFileAtomically) and ExportSettings.

use crate::binary::Compression;
use crate::snbt::{self, SnbtOptions};
use crate::{NbtError, NbtTag, Result};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

/// Writes to a temporary file next to the target, flushes to disk, then
/// replaces the target. If anything fails, the original file is untouched and
/// the temp file is cleaned up (C# IOUtils.WriteFileAtomically).
pub fn write_file_atomically(
    path: &Path,
    write: &mut dyn FnMut(&mut std::fs::File) -> Result<()>,
) -> Result<()> {
    // the C# temp path is literally path + ".tmp"
    let temp = std::path::PathBuf::from(format!("{}.tmp", path.to_string_lossy()));
    let result = (|| -> Result<()> {
        let mut file = std::fs::File::create(&temp)?;
        write(&mut file)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&temp, path).map_err(NbtError::Io)?;
        Ok(())
    })();
    if let Err(e) = result {
        let _ = std::fs::remove_file(&temp);
        return Err(e);
    }
    Ok(())
}

/// Reads exactly `count` bytes (C# IOUtils.ReadBytes).
pub fn read_exact_bytes<R: Read>(stream: &mut R, count: usize) -> Result<Vec<u8>> {
    let mut bytes = vec![0u8; count];
    stream.read_exact(&mut bytes)?;
    Ok(bytes)
}

/// Settings an NBT file can be saved with (C# ExportSettings).
#[derive(Debug, Clone, Copy)]
pub struct ExportSettings {
    pub snbt: bool,
    pub minified: bool,
    pub json: bool,
    pub compression: Compression,
    pub big_endian: bool,
    pub bedrock_header: bool,
}

impl ExportSettings {
    pub fn as_snbt(minified: bool, json: bool) -> Self {
        Self {
            snbt: true,
            minified,
            json,
            compression: Compression::None,
            big_endian: false,
            bedrock_header: false,
        }
    }

    pub fn as_nbt(compression: Compression, big_endian: bool, bedrock_header: bool) -> Self {
        Self {
            snbt: false,
            minified: false,
            json: false,
            compression,
            big_endian,
            bedrock_header,
        }
    }

    fn create_options(&self) -> SnbtOptions {
        let mut options = if self.json {
            SnbtOptions::json_like()
        } else {
            SnbtOptions::default_options()
        };
        if !self.minified {
            options.minified = false;
        }
        options
    }

    /// Exports a root tag to `path`, atomically.
    pub fn export(&self, path: &Path, root_name: &str, root: &NbtTag) -> Result<()> {
        if self.snbt {
            let text = snbt::to_snbt(root, &self.create_options());
            write_file_atomically(path, &mut |file| {
                file.write_all(text.as_bytes())?;
                Ok(())
            })
        } else {
            // serialize + compress fully in memory first, so failures happen
            // before touching the target; the bedrock header records the size
            // of the compressed payload
            let payload = serialize_compressed(root_name, root, self.big_endian, self.compression)?;
            write_file_atomically(path, &mut |file| {
                if self.bedrock_header {
                    file.seek(SeekFrom::Start(8))?;
                }
                file.write_all(&payload)?;
                if self.bedrock_header {
                    // header: magic number 8 then the size of the data
                    let size = payload.len() as i32;
                    file.seek(SeekFrom::Start(0))?;
                    file.write_all(&[8, 0, 0, 0])?;
                    let size_bytes = if self.big_endian {
                        size.to_be_bytes()
                    } else {
                        size.to_le_bytes()
                    };
                    file.write_all(&size_bytes)?;
                }
                Ok(())
            })
        }
    }
}

fn serialize_compressed(
    root_name: &str,
    root: &NbtTag,
    big_endian: bool,
    compression: Compression,
) -> Result<Vec<u8>> {
    let file = crate::binary::NbtFile::new(root_name, root.clone(), big_endian);
    file.save_to_bytes(compression)
}
