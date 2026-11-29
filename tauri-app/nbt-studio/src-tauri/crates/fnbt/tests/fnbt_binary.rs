//! Port of nbt-studio-tests/FnbtBinary.cs — binary layer: compression,
//! endianness, malformed input regressions.

use fnbt::binary::Compression;
use fnbt::writer::NbtWriter;
use fnbt::{NbtCompound, NbtError, NbtList, NbtFile, NbtTag};
use std::io::Read;

fn sample_compound() -> NbtCompound {
    let mut compound = NbtCompound::new();
    compound.set("byte", NbtTag::Byte(-128));
    compound.set("short", NbtTag::Short(i16::MIN));
    compound.set("int", NbtTag::Int(i32::MIN));
    compound.set("long", NbtTag::Long(i64::MIN));
    compound.set("float", NbtTag::Float(1.5));
    compound.set("double", NbtTag::Double(-2.25));
    compound.set("string", NbtTag::String("héllo wörld".into()));
    compound.set("bytes", NbtTag::ByteArray(vec![0, 1, 2, 254, 255]));
    compound.set("ints", NbtTag::IntArray(vec![0, -1, i32::MAX]));
    compound.set("longs", NbtTag::LongArray(vec![0, i64::MAX]));
    let mut list = NbtList::new();
    list.add(NbtTag::String("a".into()));
    list.add(NbtTag::String("b".into()));
    compound.set("list", NbtTag::List(list));
    let mut inner = NbtCompound::new();
    inner.set("x", NbtTag::Int(42));
    compound.set("inner", NbtTag::Compound(inner));
    compound
}

#[test]
fn round_trip_all_compressions_and_endians() {
    for &compression in &[Compression::None, Compression::GZip, Compression::ZLib] {
        for &big_endian in &[true, false] {
            let original = sample_compound();
            let file = NbtFile::new("root", NbtTag::Compound(sample_compound()), big_endian);
            let buffer = file.save_to_bytes(compression).unwrap();

            let loaded = NbtFile::load_from_bytes(&buffer, Some(compression), big_endian).unwrap();
            assert_eq!(loaded.root_name, "root");
            let root = loaded.root.as_compound().unwrap();

            assert_eq!(
                original.get("byte").unwrap().byte_value().unwrap(),
                root.get("byte").unwrap().byte_value().unwrap()
            );
            assert_eq!(
                original.get("short").unwrap().short_value().unwrap(),
                root.get("short").unwrap().short_value().unwrap()
            );
            assert_eq!(
                original.get("int").unwrap().int_value().unwrap(),
                root.get("int").unwrap().int_value().unwrap()
            );
            assert_eq!(
                original.get("long").unwrap().long_value().unwrap(),
                root.get("long").unwrap().long_value().unwrap()
            );
            assert_eq!(
                original.get("float").unwrap().float_value().unwrap(),
                root.get("float").unwrap().float_value().unwrap()
            );
            assert_eq!(
                original.get("double").unwrap().double_value().unwrap(),
                root.get("double").unwrap().double_value().unwrap()
            );
            assert_eq!(
                original.get("string").unwrap().string_value().unwrap(),
                root.get("string").unwrap().string_value().unwrap()
            );
            assert_eq!(
                original.get("bytes").unwrap().byte_array_value().unwrap(),
                root.get("bytes").unwrap().byte_array_value().unwrap()
            );
            assert_eq!(
                original.get("ints").unwrap().int_array_value().unwrap(),
                root.get("ints").unwrap().int_array_value().unwrap()
            );
            assert_eq!(
                original.get("longs").unwrap().long_array_value().unwrap(),
                root.get("longs").unwrap().long_array_value().unwrap()
            );
            let inner = root.get("inner").unwrap().as_compound().unwrap();
            assert_eq!(inner.get("x").unwrap().int_value().unwrap(), 42);
        }
    }
}

#[test]
fn zlib_compression_has_adler32_checksum() {
    let file = NbtFile::new("root", NbtTag::Compound(sample_compound()), true);
    let buffer = file.save_to_bytes(Compression::ZLib).unwrap();
    assert_eq!(buffer[0], 0x78);
    // must decompress with an independent zlib decoder
    let mut decoder = flate2::read::ZlibDecoder::new(&buffer[..]);
    let mut decompressed = Vec::new();
    decoder.read_to_end(&mut decompressed).unwrap();
    assert!(!decompressed.is_empty());
}

#[test]
fn write_arrays_with_offset() {
    for &(offset, count) in &[(0usize, 3usize), (2, 3), (5, 0)] {
        let ints = [10i32, 20, 30, 40, 50];
        let bytes = write_to_buffer(|w| {
            w.write_int_array("name", &ints, offset, count).unwrap();
            w.end_compound().unwrap();
        });
        let loaded = NbtFile::load_from_bytes(&bytes, Some(Compression::None), true).unwrap();
        let array = loaded
            .root
            .as_compound()
            .unwrap()
            .get("name")
            .unwrap()
            .int_array_value()
            .unwrap();
        let expected: Vec<i32> = ints.iter().skip(offset).take(count).copied().collect();
        assert_eq!(array, expected);
    }
}

#[test]
fn write_long_arrays_with_offset() {
    let longs = [1i64, 2, 3, 4, 5];
    let bytes = write_to_buffer(|w| {
        w.write_long_array("name", &longs, 1, 3).unwrap();
        w.end_compound().unwrap();
    });
    let loaded = NbtFile::load_from_bytes(&bytes, Some(Compression::None), true).unwrap();
    let array = loaded
        .root
        .as_compound()
        .unwrap()
        .get("name")
        .unwrap()
        .long_array_value()
        .unwrap();
    assert_eq!(array, [2i64, 3, 4]);
}

#[test]
fn write_byte_array_from_short_stream_throws() {
    let mut stream = Vec::new();
    let mut writer = NbtWriter::new(&mut stream, "root").unwrap();
    let mut source: &[u8] = &[1, 2, 3];
    let result = writer.write_byte_array_from("name", &mut source, 10);
    assert!(matches!(result, Err(NbtError::EndOfStream)), "expected EndOfStream, got {result:?}");
    writer.finish().unwrap();
}

fn write_to_buffer(write: impl FnOnce(&mut NbtWriter<Vec<u8>>)) -> Vec<u8> {
    let mut stream = Vec::new();
    let mut writer = NbtWriter::new(&mut stream, "root").unwrap();
    write(&mut writer);
    writer.finish().unwrap();
    stream
}

#[test]
fn negative_array_length_is_rejected() {
    // a TAG_Int_Array with a negative length prefix
    let mut payload = vec![10u8, 0, 4];
    payload.extend_from_slice(b"root");
    payload.extend_from_slice(&[11, 0, 1]);
    payload.push(b'a');
    payload.extend_from_slice(&[0xFFu8; 4]);
    let result = NbtFile::load_from_bytes(&payload, Some(Compression::None), true);
    assert!(matches!(result, Err(NbtError::Format(_))), "expected Format, got {result:?}");
}

#[test]
fn truncated_file_is_rejected() {
    let file = NbtFile::new("root", NbtTag::Compound(sample_compound()), true);
    let buffer = file.save_to_bytes(Compression::None).unwrap();
    let truncated = &buffer[..buffer.len() / 2];
    let result = NbtFile::load_from_bytes(truncated, Some(Compression::None), true);
    assert!(matches!(result, Err(NbtError::EndOfStream)), "expected EndOfStream, got {result:?}");
}

// regression: string length prefixes were treated as signed shorts, so valid
// strings of 32768-65535 bytes were rejected as "negative"
#[test]
fn string_over_32k_bytes_round_trips() {
    let mut compound = NbtCompound::new();
    let big = "a".repeat(40000);
    compound.set("big", NbtTag::String(big.clone()));
    let file = NbtFile::new("root", NbtTag::Compound(compound), true);
    let buffer = file.save_to_bytes(Compression::None).unwrap();
    let loaded = NbtFile::load_from_bytes(&buffer, Some(Compression::None), true).unwrap();
    assert_eq!(
        loaded.root.as_compound().unwrap().get("big").unwrap().string_value().unwrap(),
        big
    );
}

#[test]
fn string_over_64k_bytes_fails_to_write() {
    let mut compound = NbtCompound::new();
    compound.set("big", NbtTag::String("a".repeat(70000)));
    let file = NbtFile::new("root", NbtTag::Compound(compound), true);
    let result = file.save_to_bytes(Compression::None);
    assert!(matches!(result, Err(NbtError::Format(_))), "expected Format, got {result:?}");
}

// regression: deeply nested NBT used to overflow the stack; must fail with a
// format error instead
#[test]
fn deeply_nested_nbt_is_rejected() {
    // run on a big stack: the reader may recurse close to its depth limit
    // before rejecting, and debug builds use large stack frames
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(deeply_nested_nbt_body)
        .unwrap()
        .join()
        .unwrap();
}

fn deeply_nested_nbt_body() {
    const DEPTH: usize = 600; // over the reader's limit of 512
    let mut payload = Vec::new();
    payload.push(0x0a); // Compound
    payload.extend_from_slice(&0u16.to_be_bytes()); // root name is empty
    for _ in 0..DEPTH {
        payload.push(0x0a);
        payload.extend_from_slice(&0u16.to_be_bytes());
    }
    for _ in 0..DEPTH {
        payload.push(0x00); // End
    }
    let result = NbtFile::load_from_bytes(&payload, Some(Compression::None), true);
    assert!(matches!(result, Err(NbtError::Format(_))), "expected Format, got {result:?}");
}

#[test]
fn moderately_nested_nbt_still_loads() {
    const DEPTH: usize = 100;
    let mut payload = Vec::new();
    payload.push(0x0a);
    payload.extend_from_slice(&0u16.to_be_bytes());
    for _ in 0..DEPTH {
        payload.push(0x0a);
        payload.extend_from_slice(&0u16.to_be_bytes());
    }
    // every compound (root plus the nested ones) needs its own End
    for _ in 0..=DEPTH {
        payload.push(0x00);
    }
    let file = NbtFile::load_from_bytes(&payload, Some(Compression::None), true).unwrap();
    assert!(file.root.as_compound().is_some());
}

// regression: NbtCompound[int] used to leave the removed tag's Parent dangling
// and always threw when assigning a tag already in the compound
#[test]
fn compound_indexer_replaces_in_place() {
    let mut compound = NbtCompound::new();
    compound.set("a", NbtTag::Int(1));
    compound.set("b", NbtTag::Int(2));
    compound.set("c", NbtTag::Int(3));

    // replace with itself: no-op
    let same = compound.index_tag(1).unwrap().clone();
    compound.set("b", same);
    assert_eq!(compound.len(), 3);
    assert_eq!(compound.index_name(1), Some("b"));

    // replace with a different tag at the same position
    compound.set("b", NbtTag::Int(99));
    assert_eq!(compound.len(), 3);
    assert_eq!(compound.index_name(1), Some("b"));
    assert_eq!(compound.index_name(0), Some("a"));
    assert_eq!(compound.get("b").unwrap().int_value().unwrap(), 99);
}

// regression: real Minecraft files store lists of compounds (level.dat
// Projectile_List etc.); the reader used to reject them via a has_value check
#[test]
fn list_of_compounds_round_trips() {
    let mut inner = fnbt::NbtCompound::new();
    inner.set("pos", fnbt::NbtTag::IntArray(vec![1, 2, 3]));
    let mut list = fnbt::NbtList::new();
    list.add(fnbt::NbtTag::Compound(inner.clone()));
    list.add(fnbt::NbtTag::Compound(inner.clone()));
    let mut compound = fnbt::NbtCompound::new();
    compound.set("entries", fnbt::NbtTag::List(list));
    let file = NbtFile::new("root", NbtTag::Compound(compound), true);
    let buffer = file.save_to_bytes(Compression::None).unwrap();
    let loaded = NbtFile::load_from_bytes(&buffer, Some(Compression::None), true).unwrap();
    let items = loaded
        .root
        .as_compound()
        .unwrap()
        .get("entries")
        .unwrap()
        .as_list()
        .unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items.list_type(), fnbt::NbtTagType::Compound);
    assert_eq!(
        items
            .get(0)
            .unwrap()
            .as_compound()
            .unwrap()
            .get("pos")
            .unwrap()
            .int_array_value()
            .unwrap(),
        [1, 2, 3]
    );
}

// regression: same but nested — a list of lists of compounds
#[test]
fn list_of_lists_of_compounds_round_trips() {
    let mut inner = fnbt::NbtList::new();
    let mut c = fnbt::NbtCompound::new();
    c.set("x", fnbt::NbtTag::Byte(5));
    inner.add(fnbt::NbtTag::Compound(c));
    let mut outer = fnbt::NbtList::new();
    outer.add(fnbt::NbtTag::List(inner.clone()));
    outer.add(fnbt::NbtTag::List(inner.clone()));
    let mut compound = fnbt::NbtCompound::new();
    compound.set("outer", fnbt::NbtTag::List(outer));
    let file = NbtFile::new("root", NbtTag::Compound(compound), true);
    let buffer = file.save_to_bytes(Compression::None).unwrap();
    let loaded = NbtFile::load_from_bytes(&buffer, Some(Compression::None), true).unwrap();
    let outer_list = loaded
        .root
        .as_compound()
        .unwrap()
        .get("outer")
        .unwrap()
        .as_list()
        .unwrap();
    assert_eq!(outer_list.len(), 2);
    assert_eq!(
        outer_list
            .get(0)
            .unwrap()
            .as_list()
            .unwrap()
            .get(0)
            .unwrap()
            .as_compound()
            .unwrap()
            .get("x")
            .unwrap()
            .byte_value()
            .unwrap(),
        5
    );
}
