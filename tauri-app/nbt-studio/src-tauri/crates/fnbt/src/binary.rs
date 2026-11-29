//! Binary NBT reading/writing (port of fNbt NbtFile/NbtBinaryReader/NbtWriter core).

use crate::{NbtCompound, NbtError, NbtList, NbtTag, NbtTagType, Result, MAX_DEPTH};
use std::io::{Read, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compression {
    None,
    GZip,
    ZLib,
}

/// A parsed NBT file: root name + root tag + the compression used to load it.
#[derive(Debug, Clone)]
pub struct NbtFile {
    pub root_name: String,
    pub root: NbtTag,
    pub file_compression: Compression,
    pub big_endian: bool,
}

impl NbtFile {
    pub fn new(root_name: impl Into<String>, root: NbtTag, big_endian: bool) -> Self {
        Self {
            root_name: root_name.into(),
            root,
            file_compression: Compression::None,
            big_endian,
        }
    }

    /// Parses NBT data from a reader. Auto-detects compression when
    /// `compression` is None. The reader must be seekable for auto-detection
    /// (use load_from_bytes otherwise).
    pub fn load_from_reader<R: Read + std::io::Seek>(
        mut reader: R,
        compression: Option<Compression>,
        big_endian: bool,
    ) -> Result<Self> {
        let compression = match compression {
            Some(c) => c,
            None => detect_compression(&mut reader)?,
        };
        let data = match compression {
            Compression::None => {
                let mut data = Vec::new();
                reader.read_to_end(&mut data)?;
                data
            }
            Compression::GZip => {
                let mut data = Vec::new();
                flate2::read::GzDecoder::new(reader).read_to_end(&mut data)?;
                data
            }
            Compression::ZLib => {
                let mut data = Vec::new();
                flate2::read::ZlibDecoder::new(reader).read_to_end(&mut data)?;
                data
            }
        };
        let mut cursor = std::io::Cursor::new(&data[..]);
        let (root_name, root) = read_root_tag(&mut cursor, big_endian)?;
        Ok(Self {
            root_name,
            root,
            file_compression: compression,
            big_endian,
        })
    }

    pub fn load_from_bytes(data: &[u8], compression: Option<Compression>, big_endian: bool) -> Result<Self> {
        let mut cursor = std::io::Cursor::new(data);
        Self::load_from_reader(&mut cursor, compression, big_endian)
    }

    pub fn load_from_path(path: &std::path::Path, compression: Option<Compression>, big_endian: bool) -> Result<Self> {
        let file = std::fs::File::open(path)?;
        let mut reader = std::io::BufReader::new(file);
        Self::load_from_reader(&mut reader, compression, big_endian)
    }

    /// Serializes the whole file (root tag incl. name) to bytes.
    pub fn save_to_bytes(&self, compression: Compression) -> Result<Vec<u8>> {
        let mut buf = Vec::with_capacity(4096);
        self.save_to_writer(&mut buf, compression)?;
        Ok(buf)
    }

    pub fn save_to_writer<W: Write>(&self, writer: &mut W, compression: Compression) -> Result<()> {
        let mut data = Vec::with_capacity(4096);
        {
            let mut tag_writer = TagWriter {
                writer: &mut data,
                big_endian: self.big_endian,
            };
            // root: type byte + name + payload; root name may be empty but must exist
            write_tag(&mut tag_writer, &self.root_name, &self.root)?;
        }
        match compression {
            Compression::None => {
                writer.write_all(&data)?;
            }
            Compression::GZip => {
                let mut enc = flate2::write::GzEncoder::new(writer, flate2::Compression::default());
                enc.write_all(&data)?;
                enc.finish()?;
            }
            Compression::ZLib => {
                let mut enc = flate2::write::ZlibEncoder::new(writer, flate2::Compression::default());
                enc.write_all(&data)?;
                enc.finish()?;
            }
        }
        Ok(())
    }

    /// Reads just the root tag's name (C# NbtFile.ReadRootTagName).
    pub fn read_root_name(data: &[u8], compression: Option<Compression>, big_endian: bool) -> Result<String> {
        let file = Self::load_from_bytes(data, compression, big_endian)?;
        Ok(file.root_name)
    }
}

/// Detects compression from the first byte (C# DetectCompression).
pub fn detect_compression<R: Read + std::io::Seek>(reader: &mut R) -> Result<Compression> {
    let mut first = [0u8; 1];
    let n = reader.read(&mut first)?;
    if n == 0 {
        return Err(NbtError::EndOfStream);
    }
    reader.seek(std::io::SeekFrom::Current(-1))?;
    match first[0] {
        0x01..=0x0c => Ok(Compression::None),
        0x1f => Ok(Compression::GZip),
        0x78 => Ok(Compression::ZLib),
        _ => Err(NbtError::Format("Could not auto-detect compression format.".into())),
    }
}

/// Reads a named root tag: one type byte + string name + payload.
pub fn read_root_tag<R: Read>(reader: &mut R, big_endian: bool) -> Result<(String, NbtTag)> {
    let mut r = TagReader {
        reader,
        big_endian,
        depth: 0,
    };
    let type_byte = read_u8(&mut r)?;
    let tag_type = NbtTagType::from_byte(type_byte)?;
    let name = read_string(&mut r)?;
    let tag = read_tag_payload(&mut r, tag_type)?;
    Ok((name, tag))
}

struct TagReader<'a, R: Read> {
    reader: &'a mut R,
    big_endian: bool,
    depth: usize,
}

impl<'a, R: Read> TagReader<'a, R> {
    fn enter(&mut self) -> Result<()> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(NbtError::Format(format!(
                "Maximum NBT nesting depth of {MAX_DEPTH} exceeded."
            )));
        }
        Ok(())
    }

    fn exit(&mut self) {
        self.depth -= 1;
    }

    fn read_i16(&mut self) -> Result<i16> {
        let mut buf = [0u8; 2];
        self.reader.read_exact(&mut buf)?;
        Ok(if self.big_endian {
            i16::from_be_bytes(buf)
        } else {
            i16::from_le_bytes(buf)
        })
    }

    fn read_i32(&mut self) -> Result<i32> {
        let mut buf = [0u8; 4];
        self.reader.read_exact(&mut buf)?;
        Ok(if self.big_endian {
            i32::from_be_bytes(buf)
        } else {
            i32::from_le_bytes(buf)
        })
    }

    fn read_i64(&mut self) -> Result<i64> {
        let mut buf = [0u8; 8];
        self.reader.read_exact(&mut buf)?;
        Ok(if self.big_endian {
            i64::from_be_bytes(buf)
        } else {
            i64::from_le_bytes(buf)
        })
    }

    fn read_f32(&mut self) -> Result<f32> {
        let mut buf = [0u8; 4];
        self.reader.read_exact(&mut buf)?;
        Ok(if self.big_endian {
            f32::from_be_bytes(buf)
        } else {
            f32::from_le_bytes(buf)
        })
    }

    fn read_f64(&mut self) -> Result<f64> {
        let mut buf = [0u8; 8];
        self.reader.read_exact(&mut buf)?;
        Ok(if self.big_endian {
            f64::from_be_bytes(buf)
        } else {
            f64::from_le_bytes(buf)
        })
    }
}

fn read_u8<R: Read>(r: &mut TagReader<'_, R>) -> Result<u8> {
    let mut buf = [0u8; 1];
    match r.reader.read(&mut buf)? {
        1 => Ok(buf[0]),
        _ => Err(NbtError::EndOfStream),
    }
}

fn read_string<R: Read>(r: &mut TagReader<'_, R>) -> Result<String> {
    // NBT string length is an *unsigned* short (regression: was treated signed)
    let mut buf = [0u8; 2];
    r.reader.read_exact(&mut buf)?;
    // Java/fNbt always write the length prefix big-endian, even in little-endian
    // files (Bedrock strings are also BE-prefixed modified UTF-8 in practice)
    let length = u16::from_be_bytes(buf) as usize;
    let mut data = vec![0u8; length];
    r.reader.read_exact(&mut data)?;
    // C# uses Encoding.UTF8.GetString which replaces invalid sequences
    Ok(String::from_utf8_lossy(&data).into_owned())
}

fn read_tag_payload<R: Read>(r: &mut TagReader<'_, R>, tag_type: NbtTagType) -> Result<NbtTag> {
    Ok(match tag_type {
        NbtTagType::Byte => NbtTag::Byte(read_u8(r)? as i8),
        NbtTagType::Short => NbtTag::Short(r.read_i16()?),
        NbtTagType::Int => NbtTag::Int(r.read_i32()?),
        NbtTagType::Long => NbtTag::Long(r.read_i64()?),
        NbtTagType::Float => NbtTag::Float(r.read_f32()?),
        NbtTagType::Double => NbtTag::Double(r.read_f64()?),
        NbtTagType::ByteArray => {
            let length = r.read_i32()?;
            if length < 0 {
                return Err(NbtError::Format("Negative array length given.".into()));
            }
            let mut data = vec![0u8; length as usize];
            r.reader.read_exact(&mut data)?;
            NbtTag::ByteArray(data)
        }
        NbtTagType::String => NbtTag::String(read_string(r)?),
        NbtTagType::List => {
            r.enter()?;
            let result = read_list_payload(r);
            r.exit();
            result?
        }
        NbtTagType::Compound => {
            r.enter()?;
            let result = read_compound_payload(r);
            r.exit();
            result?
        }
        NbtTagType::IntArray => {
            let length = r.read_i32()?;
            if length < 0 {
                return Err(NbtError::Format("Negative array length given.".into()));
            }
            let mut data = Vec::with_capacity(length as usize);
            for _ in 0..length {
                data.push(r.read_i32()?);
            }
            NbtTag::IntArray(data)
        }
        NbtTagType::LongArray => {
            let length = r.read_i32()?;
            if length < 0 {
                return Err(NbtError::Format("Negative array length given.".into()));
            }
            let mut data = Vec::with_capacity(length as usize);
            for _ in 0..length {
                data.push(r.read_i64()?);
            }
            NbtTag::LongArray(data)
        }
        NbtTagType::End | NbtTagType::Unknown => {
            return Err(NbtError::Format(format!(
                "Unsupported tag type found: {tag_type:?}"
            )));
        }
    })
}

fn read_list_payload<R: Read>(r: &mut TagReader<'_, R>) -> Result<NbtTag> {
    let type_byte = read_u8(r)?;
    let item_type = NbtTagType::from_byte(type_byte)?;
    let length = r.read_i32()?;
    if length < 0 {
        return Err(NbtError::Format("Negative list size given.".into()));
    }
    let mut list = NbtList::default();
    if length == 0 {
        // empty list: element type is unknown (serialized back as End)
        return Ok(NbtTag::List(list));
    }
    list.list_type = item_type;
    // list items may be any valid tag type including containers; only
    // End/Unknown are invalid as element types (C# CreateTag behavior)
    for _ in 0..length {
        let item = read_tag_payload(r, item_type)?;
        list.items.push(item);
    }
    Ok(NbtTag::List(list))
}

fn read_compound_payload<R: Read>(r: &mut TagReader<'_, R>) -> Result<NbtTag> {
    let mut compound = NbtCompound::new();
    loop {
        let type_byte = read_u8(r)?;
        if type_byte == 0x00 {
            return Ok(NbtTag::Compound(compound));
        }
        let tag_type = NbtTagType::from_byte(type_byte)?;
        let name = read_string(r)?;
        let tag = read_tag_payload(r, tag_type)?;
        if compound.contains(&name) {
            return Err(NbtError::Format(format!(
                "Duplicate tag name in compound: '{name}'"
            )));
        }
        compound.entries.push((name, tag));
    }
}

struct TagWriter<'a, W: Write> {
    writer: &'a mut W,
    big_endian: bool,
}

impl<'a, W: Write> TagWriter<'a, W> {
    /// Endian-ordered bytes of a primitive.
    fn bytes_i16(&self, v: i16) -> [u8; 2] {
        if self.big_endian { v.to_be_bytes() } else { v.to_le_bytes() }
    }

    fn bytes_i32(&self, v: i32) -> [u8; 4] {
        if self.big_endian { v.to_be_bytes() } else { v.to_le_bytes() }
    }

    fn bytes_i64(&self, v: i64) -> [u8; 8] {
        if self.big_endian { v.to_be_bytes() } else { v.to_le_bytes() }
    }

    fn bytes_f32(&self, v: f32) -> [u8; 4] {
        if self.big_endian { v.to_be_bytes() } else { v.to_le_bytes() }
    }

    fn bytes_f64(&self, v: f64) -> [u8; 8] {
        if self.big_endian { v.to_be_bytes() } else { v.to_le_bytes() }
    }

    fn write_string(&mut self, s: &str) -> Result<()> {
        let bytes = s.as_bytes();
        if bytes.len() > u16::MAX as usize {
            // regression: strings over 64K must fail instead of wrapping
            return Err(NbtError::Format(format!(
                "String is too long to write: {} bytes (max 65535)",
                bytes.len()
            )));
        }
        // the length prefix is big-endian in both Java and Bedrock NBT
        self.writer
            .write_all(&(bytes.len() as u16).to_be_bytes())?;
        self.writer.write_all(bytes)?;
        Ok(())
    }
}

/// Writes one named tag (type byte + name + payload).
pub fn write_tag<W: Write>(w: &mut TagWriter<'_, W>, name: &str, tag: &NbtTag) -> Result<()> {
    w.writer.write_all(&[tag.tag_type() as u8])?;
    w.write_string(name)?;
    write_tag_payload(w, tag)
}

/// Writes just the payload (no type byte, no name) — used for list items.
fn write_tag_payload<W: Write>(w: &mut TagWriter<'_, W>, tag: &NbtTag) -> Result<()> {
    match tag {
        NbtTag::Byte(v) => w.writer.write_all(&[*v as u8])?,
        NbtTag::Short(v) => w.writer.write_all(&w.bytes_i16(*v))?,
        NbtTag::Int(v) => w.writer.write_all(&w.bytes_i32(*v))?,
        NbtTag::Long(v) => w.writer.write_all(&w.bytes_i64(*v))?,
        NbtTag::Float(v) => w.writer.write_all(&w.bytes_f32(*v))?,
        NbtTag::Double(v) => w.writer.write_all(&w.bytes_f64(*v))?,
        NbtTag::ByteArray(v) => {
            w.writer.write_all(&w.bytes_i32(v.len() as i32))?;
            w.writer.write_all(v)?;
        }
        NbtTag::String(s) => w.write_string(s)?,
        NbtTag::List(l) => {
            let list_type = if l.items.is_empty() || l.list_type == NbtTagType::Unknown {
                NbtTagType::End
            } else {
                l.list_type
            };
            w.writer.write_all(&[list_type as u8])?;
            w.writer.write_all(&w.bytes_i32(l.items.len() as i32))?;
            for item in &l.items {
                write_tag_payload(w, item)?;
            }
        }
        NbtTag::Compound(c) => {
            for (name, child) in &c.entries {
                write_tag(w, name, child)?;
            }
            w.writer.write_all(&[0u8])?; // TAG_End
        }
        NbtTag::IntArray(v) => {
            w.writer.write_all(&w.bytes_i32(v.len() as i32))?;
            for item in v {
                w.writer.write_all(&w.bytes_i32(*item))?;
            }
        }
        NbtTag::LongArray(v) => {
            w.writer.write_all(&w.bytes_i32(v.len() as i32))?;
            for item in v {
                w.writer.write_all(&w.bytes_i64(*item))?;
            }
        }
    }
    Ok(())
}
