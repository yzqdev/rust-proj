//! Core text operations shared by the `textkit` CLI.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use anyhow::{Context, Result};
use md5::{Digest, Md5};
use memmap2::MmapOptions;
use unicode_segmentation::UnicodeSegmentation;

const MD5_STREAM_THRESHOLD: u64 = 32 * 1024 * 1024;
const MD5_STREAM_BUF: usize = 1024 * 1024;

/// MD5 result plus optional performance statistics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileMd5 {
    pub digest: String,
    pub bytes: u64,
    pub elapsed: std::time::Duration,
    pub mmap: bool,
}

/// Compute MD5 of a file.
///
/// Files below 32 MiB are streamed with a 1 MiB buffer. Larger files are
/// memory-mapped and hashed in-place, avoiding repeated user-kernel copies.
pub fn md5_file(path: &Path) -> Result<FileMd5> {
    let file = File::open(path).with_context(|| format!("failed to open {}", path.display()))?;
    let metadata = file
        .metadata()
        .with_context(|| format!("failed to read metadata of {}", path.display()))?;
    if !metadata.is_file() {
        anyhow::bail!("not a regular file: {}", path.display());
    }

    let bytes = metadata.len();
    let started = std::time::Instant::now();
    let (digest, mmap) = if bytes >= MD5_STREAM_THRESHOLD {
        let mmap = unsafe { MmapOptions::new().map(&file) }
            .with_context(|| format!("failed to mmap {}", path.display()))?;
        let mut hasher = Md5::new();
        for chunk in mmap.chunks(MD5_STREAM_BUF) {
            hasher.update(chunk);
        }
        (format!("{:x}", hasher.finalize()), true)
    } else {
        let mut reader = BufReader::with_capacity(MD5_STREAM_BUF, file);
        let mut hasher = Md5::new();
        let mut buffer = vec![0u8; MD5_STREAM_BUF];
        loop {
            let read = reader
                .read(&mut buffer)
                .with_context(|| format!("failed to read {}", path.display()))?;
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
        }
        (format!("{:x}", hasher.finalize()), false)
    };

    Ok(FileMd5 {
        digest,
        bytes,
        elapsed: started.elapsed(),
        mmap,
    })
}

/// Count Unicode characters, words, and lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextStats {
    pub chars: usize,
    pub words: usize,
    pub lines: usize,
}

/// Reverse a string by Unicode grapheme clusters.
pub fn reverse(input: &str) -> String {
    input.graphemes(true).rev().collect()
}

/// Count Unicode characters, words, and lines.
pub fn count(input: &str) -> TextStats {
    TextStats {
        chars: input.chars().count(),
        words: input.unicode_words().count(),
        lines: input.lines().count(),
    }
}

/// Convert text into a lowercase ASCII slug.
pub fn slug(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut pending_dash = false;

    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            if pending_dash && !out.is_empty() {
                out.push('-');
            }
            out.push(ch.to_ascii_lowercase());
            pending_dash = false;
        } else {
            pending_dash = true;
        }
    }
    out
}

/// Count byte frequencies and return entries sorted by byte value.
pub fn byte_frequencies(input: &str) -> Vec<(u8, usize)> {
    let mut counts = BTreeMap::new();
    for byte in input.as_bytes() {
        *counts.entry(*byte).or_insert(0usize) += 1;
    }
    counts.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverses_grapheme_clusters() {
        assert_eq!(reverse("hello"), "olleh");
        assert_eq!(reverse("中文"), "文中");
    }

    #[test]
    fn counts_text() {
        let stats = count("Hello 世界\nsecond line");
        assert_eq!(stats.chars, 20);
        assert_eq!(stats.words, 5);
        assert_eq!(stats.lines, 2);
    }

    #[test]
    fn builds_slug() {
        assert_eq!(slug("  Hello, Rust 世界!  "), "hello-rust");
    }

    #[test]
    fn counts_bytes() {
        assert_eq!(byte_frequencies("aa"), vec![(b'a', 2)]);
    }

    #[test]
    fn md5_matches_known_value() {
        let dir = std::env::temp_dir().join(format!(
            "textkit-md5-unit-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("hello.txt");
        std::fs::write(&path, "hello").unwrap();
        let result = md5_file(&path).unwrap();
        assert_eq!(result.digest, "5d41402abc4b2a76b9719d911017c592");
        assert!(!result.mmap);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
