//! Port of nbt-studio-tests/RegionFileTests.cs — region loading/saving and
//! data safety around Save.

use fnbt::region::{RegionFile, RegionCoords};
use fnbt::{NbtCompound, NbtError, NbtTag};
use std::io::Write;
use std::path::PathBuf;

fn temp_path(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("nbtstudio_tests");
    std::fs::create_dir_all(&dir).unwrap();
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    dir.join(format!("{name}_{unique}"))
}

fn make_chunk_data(value: i32) -> NbtCompound {
    let mut data = NbtCompound::new();
    data.set("value", NbtTag::Int(value));
    data.set("name", NbtTag::String("x".repeat(100)));
    data
}

#[test]
fn region_round_trip() {
    let path = temp_path("roundtrip.mca");
    let mut region = RegionFile::empty();
    region.add_chunk(0, 0, make_chunk_data(1)).unwrap();
    region.add_chunk(5, 3, make_chunk_data(2)).unwrap();
    region.add_chunk(31, 31, make_chunk_data(3)).unwrap();
    region.save_as(&path).unwrap();

    let mut loaded = RegionFile::try_create(&path).unwrap();
    assert_eq!(loaded.chunk_count, 3);
    loaded.load_chunk(0, 0).unwrap();
    loaded.load_chunk(5, 3).unwrap();
    loaded.load_chunk(31, 31).unwrap();
    assert_eq!(
        loaded.chunk_data(0, 0).unwrap().get("value").unwrap().int_value().unwrap(),
        1
    );
    assert_eq!(
        loaded.chunk_data(5, 3).unwrap().get("value").unwrap().int_value().unwrap(),
        2
    );
    assert_eq!(
        loaded.chunk_data(31, 31).unwrap().get("value").unwrap().int_value().unwrap(),
        3
    );
    assert!(loaded.get_chunk(1, 1).is_none());
    let _ = std::fs::remove_file(&path);
}

// regression: saving used File.OpenWrite which never truncates, so removing
// chunks left stale data at the end of the file
#[test]
fn region_save_truncates_removed_chunks() {
    let path = temp_path("truncate.mca");
    let mut region = RegionFile::empty();
    region.add_chunk(0, 0, make_chunk_data(1)).unwrap();
    region.add_chunk(1, 1, make_chunk_data(2)).unwrap();
    region.save_as(&path).unwrap();
    let two_chunk_size = std::fs::metadata(&path).unwrap().len();

    let mut reloaded = RegionFile::try_create(&path).unwrap();
    reloaded.remove_chunk(1, 1); // removes the chunk
    reloaded.save().unwrap();
    let one_chunk_size = std::fs::metadata(&path).unwrap().len();

    assert!(
        one_chunk_size < two_chunk_size,
        "expected {one_chunk_size} < {two_chunk_size}"
    );
    let final_region = RegionFile::try_create(&path).unwrap();
    assert_eq!(final_region.chunk_count, 1);
    assert!(final_region.get_chunk(0, 0).is_some());
    assert!(final_region.get_chunk(1, 1).is_none());
    let _ = std::fs::remove_file(&path);
}

#[test]
fn region_save_leaves_no_temp_file() {
    let path = temp_path("notemp.mca");
    let mut region = RegionFile::empty();
    region.add_chunk(0, 0, make_chunk_data(1)).unwrap();
    region.save_as(&path).unwrap();

    assert!(path.exists());
    let tmp = PathBuf::from(format!("{}.tmp", path.to_string_lossy()));
    assert!(!tmp.exists(), "the temporary file should be gone after saving");
    let _ = std::fs::remove_file(&path);
}

// regression: chunks with the external flag (data in a .mcc file) used to be
// rewritten as zero-filled garbage with a wrong length prefix
#[test]
fn external_chunk_is_preserved_on_save() {
    // craft a region file with one external chunk (high bit of the compression byte set)
    let source = temp_path("external_src.mca");
    let mut header = vec![0u8; 8192];
    // location entry for chunk (0,0): offset sector 2 (8192 bytes), 1 sector long
    header[0] = 0;
    header[1] = 0;
    header[2] = 2;
    header[3] = 1;
    let mut file = std::fs::File::create(&source).unwrap();
    file.write_all(&header).unwrap();
    // chunk payload: 4-byte length prefix (1), compression byte 0x80|2 = external + zlib
    file.write_all(&[0, 0, 0, 1, 0x82]).unwrap();
    file.write_all(&vec![0u8; 4091]).unwrap();
    drop(file);

    let mut region = RegionFile::try_create(&source).unwrap();
    assert_eq!(region.chunk_count, 1);
    let chunk = region.get_chunk(0, 0).unwrap();
    assert!(chunk.is_external, "the chunk should be detected as external");

    let target = temp_path("external_dst.mca");
    region.save_as(&target).unwrap();

    let reloaded = RegionFile::try_create(&target).unwrap();
    assert_eq!(reloaded.chunk_count, 1);
    let reloaded_chunk = reloaded.get_chunk(0, 0);
    assert!(reloaded_chunk.is_some());
    assert!(reloaded_chunk.unwrap().is_external, "the external flag must survive a save");

    // the payload bytes (length prefix + compression byte) must be identical
    let original_bytes = &std::fs::read(&source).unwrap()[8192..8197];
    let saved_bytes = &std::fs::read(&target).unwrap()[8192..8197];
    assert_eq!(original_bytes, saved_bytes, "external chunk payload must be preserved byte for byte");
    let _ = std::fs::remove_file(&source);
    let _ = std::fs::remove_file(&target);
}

// a failed save must leave the original file intact
#[test]
fn failed_export_leaves_original_file_intact() {
    let path = temp_path("atomic.dat");
    std::fs::write(&path, "ORIGINAL CONTENT").unwrap();

    // a string too long for NBT (> 65535 bytes) makes serialization throw mid-way
    let mut root = NbtCompound::new();
    root.set("big", NbtTag::String("a".repeat(70000)));
    let settings = fnbt::ExportSettings::as_nbt(fnbt::binary::Compression::None, true, false);

    let result = settings.export(&path, "", &NbtTag::Compound(root));
    assert!(matches!(result, Err(NbtError::Format(_))), "expected Format, got {result:?}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "ORIGINAL CONTENT");
    let tmp = PathBuf::from(format!("{}.tmp", path.to_string_lossy()));
    assert!(!tmp.exists(), "the temporary file should be cleaned up");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn export_overwrites_existing_file() {
    let path = temp_path("overwrite.dat");
    std::fs::write(&path, "STALE DATA THAT IS LONGER THAN THE NEW CONTENT").unwrap();

    let mut root = NbtCompound::new();
    root.set("x", NbtTag::Int(5));
    let settings = fnbt::ExportSettings::as_snbt(true, false);
    settings.export(&path, "", &NbtTag::Compound(root)).unwrap();

    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text, "{x:5}");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn region_coords_from_filename() {
    let coords = RegionCoords::from_filename("r.-1.3.mca").unwrap();
    assert_eq!(coords.x, -1);
    assert_eq!(coords.z, 3);
    assert!(RegionCoords::from_filename("level.dat").is_none());
}
