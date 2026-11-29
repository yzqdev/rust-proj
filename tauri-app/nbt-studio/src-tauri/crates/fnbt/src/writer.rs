//! Streaming NBT writer (port of fNbt NbtWriter) — writes tags sequentially
//! into an open compound, used for large payloads like chunk data.

use crate::{NbtError, Result};
use std::io::{Read, Write};

/// Big-endian streaming writer. The constructor immediately writes
/// TAG_Compound + the root name; call `finish` to close all open compounds.
pub struct NbtWriter<'a, W: Write> {
    writer: &'a mut W,
    /// Open compounds, root included (C# closures list starts with the root).
    open_compounds: usize,
}

impl<'a, W: Write> NbtWriter<'a, W> {
    pub fn new(writer: &'a mut W, root_name: &str) -> Result<Self> {
        writer.write_all(&[0x0a])?; // TAG_Compound
        write_named_string(writer, root_name)?;
        Ok(Self {
            writer,
            open_compounds: 1,
        })
    }

    fn write_name(&mut self, name: &str) -> Result<()> {
        write_named_string(self.writer, name)
    }

    pub fn write_byte(&mut self, name: &str, value: i8) -> Result<()> {
        self.writer.write_all(&[0x01])?;
        self.write_name(name)?;
        self.writer.write_all(&(value as u8).to_be_bytes())?;
        Ok(())
    }

    pub fn write_short(&mut self, name: &str, value: i16) -> Result<()> {
        self.writer.write_all(&[0x02])?;
        self.write_name(name)?;
        self.writer.write_all(&value.to_be_bytes())?;
        Ok(())
    }

    pub fn write_int(&mut self, name: &str, value: i32) -> Result<()> {
        self.writer.write_all(&[0x03])?;
        self.write_name(name)?;
        self.writer.write_all(&value.to_be_bytes())?;
        Ok(())
    }

    pub fn write_long(&mut self, name: &str, value: i64) -> Result<()> {
        self.writer.write_all(&[0x04])?;
        self.write_name(name)?;
        self.writer.write_all(&value.to_be_bytes())?;
        Ok(())
    }

    pub fn write_float(&mut self, name: &str, value: f32) -> Result<()> {
        self.writer.write_all(&[0x05])?;
        self.write_name(name)?;
        self.writer.write_all(&value.to_be_bytes())?;
        Ok(())
    }

    pub fn write_double(&mut self, name: &str, value: f64) -> Result<()> {
        self.writer.write_all(&[0x06])?;
        self.write_name(name)?;
        self.writer.write_all(&value.to_be_bytes())?;
        Ok(())
    }

    pub fn write_string(&mut self, name: &str, value: &str) -> Result<()> {
        self.writer.write_all(&[0x08])?;
        self.write_name(name)?;
        write_named_string(self.writer, value)?;
        Ok(())
    }

    /// Writes a byte array from a slice (offset + count variant; the C#
    /// original had a regression where offset > 0 truncated the output).
    pub fn write_byte_array(&mut self, name: &str, data: &[u8], offset: usize, count: usize) -> Result<()> {
        if offset + count > data.len() {
            return Err(NbtError::Argument(
                "offset + count exceed the data length".into(),
            ));
        }
        self.writer.write_all(&[0x07])?;
        self.write_name(name)?;
        self.writer.write_all(&(count as i32).to_be_bytes())?;
        self.writer.write_all(&data[offset..offset + count])?;
        Ok(())
    }

    /// Writes a byte array by streaming `count` bytes from a source reader.
    /// Errors with EndOfStream if the source is short (regression: used to
    /// loop forever).
    pub fn write_byte_array_from<R: Read>(&mut self, name: &str, source: &mut R, count: usize) -> Result<()> {
        self.writer.write_all(&[0x07])?;
        self.write_name(name)?;
        self.writer.write_all(&(count as i32).to_be_bytes())?;
        let mut remaining = count;
        let mut buffer = [0u8; 4096];
        while remaining > 0 {
            let to_read = remaining.min(buffer.len());
            let read = source.read(&mut buffer[..to_read])?;
            if read == 0 {
                return Err(NbtError::EndOfStream);
            }
            self.writer.write_all(&buffer[..read])?;
            remaining -= read;
        }
        Ok(())
    }

    pub fn write_int_array(&mut self, name: &str, data: &[i32], offset: usize, count: usize) -> Result<()> {
        if offset + count > data.len() {
            return Err(NbtError::Argument(
                "offset + count exceed the data length".into(),
            ));
        }
        self.writer.write_all(&[0x0b])?;
        self.write_name(name)?;
        self.writer.write_all(&(count as i32).to_be_bytes())?;
        for v in &data[offset..offset + count] {
            self.writer.write_all(&v.to_be_bytes())?;
        }
        Ok(())
    }

    pub fn write_long_array(&mut self, name: &str, data: &[i64], offset: usize, count: usize) -> Result<()> {
        if offset + count > data.len() {
            return Err(NbtError::Argument(
                "offset + count exceed the data length".into(),
            ));
        }
        self.writer.write_all(&[0x0c])?;
        self.write_name(name)?;
        self.writer.write_all(&(count as i32).to_be_bytes())?;
        for v in &data[offset..offset + count] {
            self.writer.write_all(&v.to_be_bytes())?;
        }
        Ok(())
    }

    /// Starts a nested named compound.
    pub fn write_compound_start(&mut self, name: &str) -> Result<()> {
        self.writer.write_all(&[0x0a])?;
        self.write_name(name)?;
        self.open_compounds += 1;
        Ok(())
    }

    /// Ends the innermost open compound (root included, like the C# EndCompound).
    pub fn end_compound(&mut self) -> Result<()> {
        if self.open_compounds == 0 {
            return Err(NbtError::Format("No open compound to end".into()));
        }
        self.open_compounds -= 1;
        self.writer.write_all(&[0x00])?;
        Ok(())
    }

    /// Closes any remaining open compounds and flushes.
    pub fn finish(&mut self) -> Result<()> {
        while self.open_compounds > 0 {
            self.open_compounds -= 1;
            self.writer.write_all(&[0x00])?;
        }
        self.writer.flush()?;
        Ok(())
    }
}

fn write_named_string<W: Write>(writer: &mut W, s: &str) -> Result<()> {
    let bytes = s.as_bytes();
    if bytes.len() > u16::MAX as usize {
        return Err(NbtError::Format(format!(
            "String is too long to write: {} bytes (max 65535)",
            bytes.len()
        )));
    }
    writer.write_all(&(bytes.len() as u16).to_be_bytes())?;
    writer.write_all(bytes)?;
    Ok(())
}
