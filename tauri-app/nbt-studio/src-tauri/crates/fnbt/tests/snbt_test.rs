//! Port of nbt-studio-tests/Snbt.cs and SnbtInvalid.cs.

use fnbt::{NbtCompound, NbtTag, NbtTagType, SnbtOptions, SnbtParser};

fn roundtrip(tags: Vec<(String, NbtTag)>) {
    let mut compound1 = NbtCompound::new();
    for (name, tag) in &tags {
        compound1.set(name, tag.clone());
    }
    let snbt1 = fnbt::to_snbt(&NbtTag::Compound(compound1.clone()), &SnbtOptions::default_options());

    let parsed = SnbtParser::parse(&snbt1, false).unwrap();
    let snbt2 = fnbt::to_snbt(&parsed, &SnbtOptions::default_options());

    assert_eq!(snbt1, snbt2);
}

#[test]
fn round_trip_nan() {
    roundtrip(vec![
        ("double".into(), NbtTag::Double(f64::NAN)),
        ("float".into(), NbtTag::Float(f32::NAN)),
    ]);
}

#[test]
fn round_trip_infinity() {
    roundtrip(vec![
        ("double_plus".into(), NbtTag::Double(f64::INFINITY)),
        ("double_minus".into(), NbtTag::Double(f64::NEG_INFINITY)),
        ("float_plus".into(), NbtTag::Float(f32::INFINITY)),
        ("float_minus".into(), NbtTag::Float(f32::NEG_INFINITY)),
    ]);
}

#[test]
fn round_trip_escapes() {
    roundtrip(vec![
        ("simple_name".into(), NbtTag::String("simple_value".into())),
        ("name with spaces".into(), NbtTag::String("simple_value".into())),
        ("simple_name_2".into(), NbtTag::String("value with spaces".into())),
        ("name with spaces 2".into(), NbtTag::String("value with spaces".into())),
        (
            "name with \"double quotes\"".into(),
            NbtTag::String("value with 'single quotes'".into()),
        ),
        (
            "name with 'single quotes'".into(),
            NbtTag::String("value with \"double quotes\"".into()),
        ),
        (
            "name with\nnewline".into(),
            NbtTag::String("value with\nnewline".into()),
        ),
    ]);
}

fn parse_compound(snbt: &str) -> NbtCompound {
    match SnbtParser::parse(snbt, false).unwrap() {
        NbtTag::Compound(c) => c,
        other => panic!("expected compound, got {other:?}"),
    }
}

#[test]
fn special_float_strings_suffixed() {
    let parsed = parse_compound("{test1:infinityf,test2:-infinityf,test3:+∞f,test4:∞f,test5:-∞f,test6:nanf}");
    assert!(parsed.iter().all(|(_, t)| t.tag_type() == NbtTagType::Float));
}

#[test]
fn special_double_strings_suffixed() {
    let parsed = parse_compound("{test1:infinityd,test2:-infinityd,test3:+∞d,test4:∞d,test5:-∞d,test6:nand}");
    assert!(parsed.iter().all(|(_, t)| t.tag_type() == NbtTagType::Double));
}

#[test]
fn special_double_strings() {
    let parsed = parse_compound("{test1:infinity,test2:-infinity,test3:+∞,test4:∞,test5:-∞,test6:nan}");
    assert!(parsed.iter().all(|(_, t)| t.tag_type() == NbtTagType::Double));
}

#[test]
fn special_byte_strings() {
    let parsed = parse_compound("{test1:true,test2:false}");
    assert!(parsed.iter().all(|(_, t)| t.tag_type() == NbtTagType::Byte));
}

#[test]
fn non_special_strings() {
    let parsed = parse_compound("{test1:infinitydd,test2:trueb,test3:falseb,test4:--infinity}");
    assert!(parsed.iter().all(|(_, t)| t.tag_type() == NbtTagType::String));
}

// ---- SnbtInvalid.cs ----

fn assert_invalid(snbt: &str, named: bool) {
    let result = SnbtParser::parse(snbt, named);
    assert!(
        matches!(result, Err(fnbt::NbtError::Format(_))),
        "expected '{snbt}' to be rejected, got {result:?}"
    );
}

#[test]
fn trailing_comma_in_lists_is_rejected() {
    for snbt in ["[1,", "[1,2,", "[B; 1,", "[I; 1, 2,", "[L; 1,"] {
        assert_invalid(snbt, false);
    }
}

#[test]
fn truncated_input_is_rejected() {
    for snbt in ["{a:", "{a:1,", "{", "[", ""] {
        assert_invalid(snbt, false);
    }
}

#[test]
fn malformed_input_is_rejected() {
    for snbt in [
        "[1 2]",
        "[B; 1 2]",
        "[B; 1, 2]",
        "[I; 1s, 2]",
        "[X; 1, 2]",
        "{a:1} trailing",
        "{a",
        "{a:}",
    ] {
        assert_invalid(snbt, false);
    }
}

#[test]
fn unmatched_quote_is_rejected() {
    assert_invalid("{a: \"unterminated}", false);
}

#[test]
fn invalid_escape_is_rejected() {
    let result = SnbtParser::parse("{a: \"bad \\x escape\"}", false);
    assert!(matches!(result, Err(fnbt::NbtError::Format(_))), "got {result:?}");
}

// regression: deep nesting used to overflow the stack and kill the process
#[test]
fn deeply_nested_lists_are_rejected() {
    big_stack(|| {
        let snbt: String = "[".repeat(10000);
        assert_invalid(&snbt, false);
    });
}

#[test]
fn deeply_nested_compounds_are_rejected() {
    big_stack(|| {
        // {a:{a:{a:{ ...
        let snbt: String = "{a:".repeat(10000);
        assert_invalid(&snbt, false);
    });
}

fn big_stack(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn moderate_nesting_still_parses() {
    let snbt = "[".repeat(100) + &"]".repeat(100);
    let tag = SnbtParser::parse(&snbt, false).unwrap();
    assert!(tag.as_list().is_some());
}

#[test]
fn valid_snbt_still_parses() {
    let tag = SnbtParser::parse("{a:1b,b:[I;1,2,3],c:\"x\\\"y\",d:1.5f,e:NaNf}", false).unwrap();
    let compound = tag.as_compound().unwrap();
    assert_eq!(compound.get("a").unwrap().byte_value().unwrap(), 1);
    assert_eq!(compound.get("b").unwrap().int_array_value().unwrap(), [1, 2, 3]);
    assert_eq!(
        compound.get("c").unwrap().string_value().unwrap(),
        "x\"y"
    );
    assert_eq!(compound.get("d").unwrap().float_value().unwrap(), 1.5);
    assert!(compound.get("e").unwrap().float_value().unwrap().is_nan());
}
