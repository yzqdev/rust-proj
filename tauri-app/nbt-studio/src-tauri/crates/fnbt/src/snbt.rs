//! SNBT (stringified NBT) parsing and making.
//! Ports NbtStudio's SnbtParser.cs / SnbtMaker.cs / DataUtils.cs special floats.

use crate::{NbtCompound, NbtError, NbtList, NbtTag, NbtTagType, Result, MAX_DEPTH};
use regex::Regex;
use std::sync::OnceLock;

// ---- special floating point values (DataUtils.cs) ----

fn special_float(value: &str) -> Option<f32> {
    match value.to_ascii_lowercase().as_str() {
        "∞" | "+∞" => Some(f32::INFINITY),
        "-∞" => Some(f32::NEG_INFINITY),
        "infinity" | "+infinity" => Some(f32::INFINITY),
        "-infinity" => Some(f32::NEG_INFINITY),
        "nan" => Some(f32::NAN),
        _ => None,
    }
}

fn special_double(value: &str) -> Option<f64> {
    match value.to_ascii_lowercase().as_str() {
        "∞" | "+∞" => Some(f64::INFINITY),
        "-∞" => Some(f64::NEG_INFINITY),
        "infinity" | "+infinity" => Some(f64::INFINITY),
        "-infinity" => Some(f64::NEG_INFINITY),
        "nan" => Some(f64::NAN),
        _ => None,
    }
}

pub fn parse_special_byte(value: &str) -> Option<i8> {
    if value.eq_ignore_ascii_case("true") {
        Some(1)
    } else if value.eq_ignore_ascii_case("false") {
        Some(0)
    } else {
        None
    }
}

/// Shortest round-trip float formatting without exponent (C# "0.###...").
pub fn float_to_string(f: f32) -> String {
    format!("{f}")
}

pub fn double_to_string(d: f64) -> String {
    format!("{d}")
}

// ---- SnbtOptions (SnbtMaker.cs) ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuoteMode {
    Automatic,
    DoubleQuotes,
    SingleQuotes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuoteRule {
    /// quote when the string is not `^[A-Za-z0-9._+-]+$` (default keys)
    Auto,
    Always,
    Never,
    /// quote unless the value is exactly "null" (JsonLike strings)
    NotNull,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewlineHandling {
    /// emit \n escape sequence inside quoted strings
    Escape,
    /// leave literal newline (expanded output uses it between entries)
    Ignore,
}

#[derive(Debug, Clone)]
pub struct SnbtOptions {
    pub minified: bool,
    pub is_json_like: bool,
    pub key_quoting: QuoteRule,
    pub string_quoting: QuoteRule,
    pub quote_mode: QuoteMode,
    pub number_suffixes: bool,
    pub array_prefixes: bool,
    pub bytes_as_bools: bool,
    pub newline_handling: NewlineHandling,
}

impl SnbtOptions {
    pub fn default_options() -> Self {
        Self {
            minified: true,
            is_json_like: false,
            key_quoting: QuoteRule::Auto,
            string_quoting: QuoteRule::Always,
            quote_mode: QuoteMode::Automatic,
            number_suffixes: true,
            array_prefixes: true,
            bytes_as_bools: false,
            newline_handling: NewlineHandling::Escape,
        }
    }

    pub fn default_expanded() -> Self {
        Self {
            minified: false,
            ..Self::default_options()
        }
    }

    pub fn json_like() -> Self {
        Self {
            minified: true,
            is_json_like: true,
            key_quoting: QuoteRule::Always,
            string_quoting: QuoteRule::NotNull,
            quote_mode: QuoteMode::DoubleQuotes,
            number_suffixes: false,
            array_prefixes: false,
            bytes_as_bools: true,
            newline_handling: NewlineHandling::Escape,
        }
    }

    pub fn preview() -> Self {
        Self {
            minified: true,
            is_json_like: false,
            key_quoting: QuoteRule::Never,
            string_quoting: QuoteRule::Never,
            quote_mode: QuoteMode::Automatic,
            number_suffixes: false,
            array_prefixes: false,
            bytes_as_bools: false,
            newline_handling: NewlineHandling::Escape,
        }
    }

    fn should_quote(&self, rule: QuoteRule, s: &str) -> bool {
        match rule {
            QuoteRule::Auto => !SNBT_KEY_REGEX.get_or_init(|| Regex::new("^[A-Za-z0-9._+-]+$").unwrap()).is_match(s),
            QuoteRule::Always => true,
            QuoteRule::Never => false,
            QuoteRule::NotNull => s != "null",
        }
    }
}

static SNBT_KEY_REGEX: OnceLock<Regex> = OnceLock::new();

// ---- SNBT constants ----

pub const BYTE_SUFFIX: char = 'b';
pub const SHORT_SUFFIX: char = 's';
pub const LONG_SUFFIX: char = 'L';
pub const FLOAT_SUFFIX: char = 'f';
pub const DOUBLE_SUFFIX: char = 'd';
pub const BYTE_ARRAY_PREFIX: char = 'B';
pub const INT_ARRAY_PREFIX: char = 'I';
pub const LONG_ARRAY_PREFIX: char = 'L';
pub const NAME_VALUE_SEPARATOR: char = ':';
pub const VALUE_SEPARATOR: char = ',';
pub const ARRAY_DELIMITER: char = ';';
pub const LIST_OPEN: char = '[';
pub const LIST_CLOSE: char = ']';
pub const COMPOUND_OPEN: char = '{';
pub const COMPOUND_CLOSE: char = '}';
pub const INDENTATION: &str = "    ";

// ---- maker ----

fn optional_suffix(options: &SnbtOptions, suffix: char) -> &'static str {
    if options.number_suffixes {
        // suffix chars are all ASCII; map to static strings
        match suffix {
            BYTE_SUFFIX => "b",
            SHORT_SUFFIX => "s",
            LONG_SUFFIX => "L",
            FLOAT_SUFFIX => "f",
            DOUBLE_SUFFIX => "d",
            _ => "",
        }
    } else {
        ""
    }
}

/// Converts a tag to its SNBT string (value only, no name).
pub fn to_snbt(tag: &NbtTag, options: &SnbtOptions) -> String {
    let mut s = String::new();
    write_snbt_value(tag, options, &mut s);
    s
}

/// Converts a named tag, prefixing "name: " as appropriate.
pub fn to_snbt_named(name: &str, tag: &NbtTag, options: &SnbtOptions) -> String {
    let mut s = String::new();
    write_name_before_value(name, options, &mut s);
    write_snbt_value(tag, options, &mut s);
    s
}

fn write_name_before_value(name: &str, options: &SnbtOptions, sb: &mut String) {
    let quoted = quote_if_requested(name, options.should_quote(options.key_quoting, name), options.quote_mode, options.newline_handling);
    sb.push_str(&quoted);
    sb.push(NAME_VALUE_SEPARATOR);
    if !options.minified {
        sb.push(' ');
    }
}

fn write_snbt_value(tag: &NbtTag, options: &SnbtOptions, sb: &mut String) {
    match tag {
        NbtTag::Byte(v) => {
            if options.bytes_as_bools && *v == 0 {
                sb.push_str("false");
            } else if options.bytes_as_bools && *v == 1 {
                sb.push_str("true");
            } else {
                sb.push_str(&v.to_string());
                sb.push_str(optional_suffix(options, BYTE_SUFFIX));
            }
        }
        NbtTag::Short(v) => {
            sb.push_str(&v.to_string());
            sb.push_str(optional_suffix(options, SHORT_SUFFIX));
        }
        NbtTag::Int(v) => sb.push_str(&v.to_string()),
        NbtTag::Long(v) => {
            sb.push_str(&v.to_string());
            sb.push_str(optional_suffix(options, LONG_SUFFIX));
        }
        NbtTag::Float(v) => {
            sb.push_str(&format_float_value(*v as f64, options, FLOAT_SUFFIX));
        }
        NbtTag::Double(v) => {
            sb.push_str(&format_float_value(*v, options, DOUBLE_SUFFIX));
        }
        NbtTag::String(s) => {
            let quoted = quote_if_requested(s, options.should_quote(options.string_quoting, s), options.quote_mode, options.newline_handling);
            sb.push_str(&quoted);
        }
        NbtTag::ByteArray(v) => {
            let prefix = if options.array_prefixes {
                format!("{BYTE_ARRAY_PREFIX}{ARRAY_DELIMITER}")
            } else {
                String::new()
            };
            write_list_string(&prefix, options, v.len(), sb, &mut |i, out| {
                out.push_str(&(v[i] as i8).to_string());
                out.push_str(optional_suffix(options, BYTE_SUFFIX));
            });
        }
        NbtTag::IntArray(v) => {
            let prefix = if options.array_prefixes {
                format!("{INT_ARRAY_PREFIX}{ARRAY_DELIMITER}")
            } else {
                String::new()
            };
            write_list_string(&prefix, options, v.len(), sb, &mut |i, out| {
                out.push_str(&v[i].to_string());
            });
        }
        NbtTag::LongArray(v) => {
            let prefix = if options.array_prefixes {
                format!("{LONG_ARRAY_PREFIX}{ARRAY_DELIMITER}")
            } else {
                String::new()
            };
            write_list_string(&prefix, options, v.len(), sb, &mut |i, out| {
                out.push_str(&v[i].to_string());
                out.push_str(optional_suffix(options, LONG_SUFFIX));
            });
        }
        NbtTag::List(l) => {
            if options.minified {
                write_list_string("", options, l.items.len(), sb, &mut |i, out| {
                    write_snbt_value(&l.items[i], options, out);
                });
            } else {
                write_snbt_list_expanded(l, options, sb, 0, false);
            }
        }
        NbtTag::Compound(c) => {
            if options.minified {
                sb.push(COMPOUND_OPEN);
                for (i, (name, child)) in c.entries.iter().enumerate() {
                    if i > 0 {
                        sb.push(VALUE_SEPARATOR);
                    }
                    write_snbt_named_value(name, child, options, sb);
                }
                sb.push(COMPOUND_CLOSE);
            } else {
                write_snbt_compound_expanded("", c, options, sb, 0, false);
            }
        }
    }
}

fn write_snbt_named_value(name: &str, tag: &NbtTag, options: &SnbtOptions, sb: &mut String) {
    write_name_before_value(name, options, sb);
    write_snbt_value(tag, options, sb);
}

fn format_float_value(f: f64, options: &SnbtOptions, suffix: char) -> String {
    let result = if f.is_infinite() && f > 0.0 {
        "Infinity".to_string()
    } else if f.is_infinite() && f < 0.0 {
        "-Infinity".to_string()
    } else if f.is_nan() {
        "NaN".to_string()
    } else {
        double_to_string(f)
    };
    format!("{result}{}", optional_suffix(options, suffix))
}

// single-line list shared by arrays and minified lists
fn write_list_string(
    list_prefix: &str,
    options: &SnbtOptions,
    count: usize,
    sb: &mut String,
    item: &mut dyn FnMut(usize, &mut String),
) {
    let prefix = if options.array_prefixes || list_prefix.is_empty() {
        list_prefix
    } else {
        ""
    };
    let spacing = if options.minified { "" } else { " " };
    let prefix_separator = if !options.minified && !prefix.is_empty() && count > 0 {
        " "
    } else {
        ""
    };
    sb.push(LIST_OPEN);
    sb.push_str(prefix);
    sb.push_str(prefix_separator);
    for i in 0..count {
        if i > 0 {
            sb.push(VALUE_SEPARATOR);
            sb.push_str(spacing);
        }
        item(i, sb);
    }
    sb.push(LIST_CLOSE);
}

fn add_indents(sb: &mut String, indent_level: usize) {
    for _ in 0..indent_level {
        sb.push_str(INDENTATION);
    }
}

fn write_snbt_compound_expanded(
    name: &str,
    tag: &NbtCompound,
    options: &SnbtOptions,
    sb: &mut String,
    indent_level: usize,
    include_name: bool,
) {
    add_indents(sb, indent_level);
    if include_name {
        write_name_before_value(name, options, sb);
    }
    sb.push(COMPOUND_OPEN);
    if !tag.entries.is_empty() {
        sb.push('\n');
        let n = tag.entries.len();
        for (i, (child_name, child)) in tag.entries.iter().enumerate() {
            write_snbt_entry(child_name, child, options, sb, indent_level + 1, true);
            if i < n - 1 {
                sb.push(VALUE_SEPARATOR);
            }
            sb.push('\n');
        }
        add_indents(sb, indent_level);
    }
    sb.push(COMPOUND_CLOSE);
}

fn write_snbt_list_expanded(
    tag: &NbtList,
    options: &SnbtOptions,
    sb: &mut String,
    indent_level: usize,
    include_name: bool,
) {
    add_indents(sb, indent_level);
    if include_name && false {
        unreachable!("lists are nameless");
    }
    let _ = include_name;
    let compressed = should_compress_list_of(tag.list_type);
    if compressed {
        write_list_string("", options, tag.items.len(), sb, &mut |i, out| {
            write_snbt_value(&tag.items[i], options, out);
        });
    } else {
        sb.push(LIST_OPEN);
        if !tag.items.is_empty() {
            sb.push('\n');
            let n = tag.items.len();
            for i in 0..n {
                write_snbt_entry("", &tag.items[i], options, sb, indent_level + 1, false);
                if i < n - 1 {
                    sb.push(VALUE_SEPARATOR);
                }
                sb.push('\n');
            }
            add_indents(sb, indent_level);
        }
        sb.push(LIST_CLOSE);
    }
}

// dispatch that indents entries of expanded containers
fn write_snbt_entry(
    name: &str,
    tag: &NbtTag,
    options: &SnbtOptions,
    sb: &mut String,
    indent_level: usize,
    include_name: bool,
) {
    match tag {
        NbtTag::Compound(c) => {
            write_snbt_compound_expanded(name, c, options, sb, indent_level, include_name)
        }
        NbtTag::List(l) => {
            if !name.is_empty() {
                // named list inside a compound: print name then expanded list body
                add_indents(sb, indent_level);
                write_name_before_value(name, options, sb);
                write_list_or_expanded_body(l, options, sb, indent_level);
            } else {
                write_snbt_list_expanded(l, options, sb, indent_level, include_name);
            }
        }
        _ => {
            add_indents(sb, indent_level);
            if include_name && !name.is_empty() {
                write_name_before_value(name, options, sb);
            }
            write_snbt_value(tag, options, sb);
        }
    }
}

fn write_list_or_expanded_body(l: &NbtList, options: &SnbtOptions, sb: &mut String, indent_level: usize) {
    let compressed = should_compress_list_of(l.list_type);
    if compressed {
        write_list_string("", options, l.items.len(), sb, &mut |i, out| {
            write_snbt_value(&l.items[i], options, out);
        });
    } else {
        sb.push(LIST_OPEN);
        if !l.items.is_empty() {
            sb.push('\n');
            let n = l.items.len();
            for i in 0..n {
                write_snbt_entry("", &l.items[i], options, sb, indent_level + 1, false);
                if i < n - 1 {
                    sb.push(VALUE_SEPARATOR);
                }
                sb.push('\n');
            }
            add_indents(sb, indent_level);
        }
        sb.push(LIST_CLOSE);
    }
}

// when a multiline list contains this type, keep all values on one line anyway?
fn should_compress_list_of(ty: NbtTagType) -> bool {
    !matches!(
        ty,
        NbtTagType::String
            | NbtTagType::List
            | NbtTagType::Compound
            | NbtTagType::IntArray
            | NbtTagType::ByteArray
            | NbtTagType::LongArray
    )
}

// adapted directly from minecraft's (decompiled) source via SnbtMaker.cs
fn quote_and_escape(input: &str, mode: QuoteMode, newlines: NewlineHandling) -> String {
    const PLACEHOLDER_QUOTE: char = '\0';
    let mut builder = String::new();
    let mut preferred_quote = match mode {
        QuoteMode::DoubleQuotes => '"',
        QuoteMode::SingleQuotes => '\'',
        QuoteMode::Automatic => PLACEHOLDER_QUOTE,
    };
    for c in input.chars() {
        if c == '\\' {
            builder.push(STRING_ESCAPE);
        } else if c == '"' || c == '\'' {
            if preferred_quote == PLACEHOLDER_QUOTE {
                preferred_quote = if c == '"' { '\'' } else { '"' };
            }
            if c == preferred_quote {
                builder.push(STRING_ESCAPE);
            }
        }
        if c == '\n' {
            match newlines {
                NewlineHandling::Escape => builder.push_str("\\n"),
                NewlineHandling::Ignore => builder.push('\n'),
            }
        } else {
            builder.push(c);
        }
    }
    if preferred_quote == PLACEHOLDER_QUOTE {
        preferred_quote = '"';
    }
    format!("{preferred_quote}{builder}{preferred_quote}")
}

const STRING_ESCAPE: char = '\\';

fn quote_if_requested(s: &str, should_quote: bool, mode: QuoteMode, newlines: NewlineHandling) -> String {
    if should_quote {
        quote_and_escape(s, mode, newlines)
    } else {
        s.replace('\n', &match newlines {
            NewlineHandling::Escape => "\\n".to_string(),
            NewlineHandling::Ignore => "\n".to_string(),
        })
    }
}

// ---- parser ----

fn patterns() -> &'static Patterns {
    static P: OnceLock<Patterns> = OnceLock::new();
    P.get_or_init(|| Patterns {
        double_nosuffix: Regex::new(r#"^([-+]?(?:[0-9]+[.]|[0-9]*[.][0-9]+)(?:e[-+]?[0-9]+)?)$"#).unwrap(),
        double: Regex::new(r#"^([-+]?(?:[0-9]+[.]?|[0-9]*[.][0-9]+)(?:e[-+]?[0-9]+)?d)$"#).unwrap(),
        float: Regex::new(r#"^([-+]?(?:[0-9]+[.]?|[0-9]*[.][0-9]+)(?:e[-+]?[0-9]+)?f)$"#).unwrap(),
        byte: Regex::new(r#"^([-+]?(?:0|[1-9][0-9]*)b)$"#).unwrap(),
        long: Regex::new(r#"^([-+]?(?:0|[1-9][0-9]*)l)$"#).unwrap(),
        short: Regex::new(r#"^([-+]?(?:0|[1-9][0-9]*)s)$"#).unwrap(),
        int: Regex::new(r#"^([-+]?(?:0|[1-9][0-9]*))$"#).unwrap(),
    })
}

struct Patterns {
    double_nosuffix: Regex,
    double: Regex,
    float: Regex,
    byte: Regex,
    long: Regex,
    short: Regex,
    int: Regex,
}

pub struct SnbtParser;

impl SnbtParser {
    /// Parses SNBT text. `named` reads "key: value" pairs at the top level.
    pub fn parse(snbt: &str, named: bool) -> Result<NbtTag> {
        let mut parser = Parser::new(snbt);
        let value = if named {
            parser.read_named_value()?.1
        } else {
            parser.read_value()?
        };
        parser.finish()?;
        Ok(value)
    }

    /// Parses SNBT text and also returns the top-level key (named mode).
    pub fn parse_named(snbt: &str) -> Result<(String, NbtTag)> {
        let mut parser = Parser::new(snbt);
        let (name, value) = parser.read_named_value()?;
        parser.finish()?;
        Ok((name, value))
    }
}

struct Parser {
    chars: Vec<char>,
    cursor: usize,
    depth: usize,
}

impl Parser {
    fn new(snbt: &str) -> Self {
        Self {
            chars: snbt.trim_start().chars().collect(),
            cursor: 0,
            depth: 0,
        }
    }

    fn enter_value(&mut self) -> Result<()> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(NbtError::Format(format!(
                "Maximum SNBT nesting depth of {MAX_DEPTH} exceeded"
            )));
        }
        Ok(())
    }

    fn exit_value(&mut self) {
        self.depth -= 1;
    }

    fn can_read(&self, length: usize) -> bool {
        self.cursor + length <= self.chars.len()
    }

    fn peek(&self, offset: usize) -> Result<char> {
        self.chars
            .get(self.cursor + offset)
            .copied()
            .ok_or(NbtError::EndOfStream)
    }

    fn read(&mut self) -> Result<char> {
        let c = self.peek(0)?;
        self.cursor += 1;
        Ok(c)
    }

    fn skip_whitespace(&mut self) {
        while self.can_read(1) && self.peek(0).unwrap().is_whitespace() {
            self.cursor += 1;
        }
    }

    fn expect(&mut self, c: char) -> Result<()> {
        self.skip_whitespace();
        if !self.can_read(1) {
            return Err(NbtError::Format(format!(
                "Expected '{c}' at position {}, but reached end of data",
                self.cursor
            )));
        }
        let read = self.read()?;
        if read != c {
            return Err(NbtError::Format(format!(
                "Expected '{c}' at position {}, but got '{read}'",
                self.cursor
            )));
        }
        Ok(())
    }

    fn read_named_value(&mut self) -> Result<(String, NbtTag)> {
        let key = self.read_key()?;
        self.expect(NAME_VALUE_SEPARATOR)?;
        let value = self.read_value()?;
        Ok((key, value))
    }

    fn read_value(&mut self) -> Result<NbtTag> {
        self.skip_whitespace();
        if !self.can_read(1) {
            return Err(NbtError::Format("Expected a value, but reached end of data".into()));
        }
        let next = self.peek(0)?;
        if next == COMPOUND_OPEN {
            self.read_compound()
        } else if next == LIST_OPEN {
            self.read_list_like()
        } else {
            self.read_typed_value()
        }
    }

    fn finish(&mut self) -> Result<()> {
        self.skip_whitespace();
        if self.can_read(1) {
            return Err(NbtError::Format(format!(
                "Trailing data found after position {}",
                self.cursor
            )));
        }
        Ok(())
    }

    fn read_compound(&mut self) -> Result<NbtTag> {
        self.expect(COMPOUND_OPEN)?;
        self.skip_whitespace();
        let mut compound = NbtCompound::new();
        self.enter_value()?;
        let result = (|| -> Result<()> {
            while self.can_read(1) && self.peek(0)? != COMPOUND_CLOSE {
                let (key, value) = self.read_named_value()?;
                if compound.contains(&key) {
                    return Err(NbtError::Format(format!("Duplicate key in compound: '{key}'")));
                }
                compound.entries.push((key, value));
                if !self.read_separator()? {
                    break;
                }
            }
            Ok(())
        })();
        self.exit_value();
        result?;
        self.expect(COMPOUND_CLOSE)?;
        Ok(NbtTag::Compound(compound))
    }

    fn read_separator(&mut self) -> Result<bool> {
        self.skip_whitespace();
        if self.can_read(1) && self.peek(0)? == VALUE_SEPARATOR {
            self.read()?;
            self.skip_whitespace();
            return Ok(true);
        }
        Ok(false)
    }

    fn read_key(&mut self) -> Result<String> {
        self.skip_whitespace();
        if !self.can_read(1) {
            return Err(NbtError::Format("Expected a key, but reached end of data".into()));
        }
        self.read_string()
    }

    fn read_list_like(&mut self) -> Result<NbtTag> {
        if self.can_read(3)
            && !is_quote(self.peek(1)?)
            && self.peek(2)? == ARRAY_DELIMITER
        {
            self.read_array()
        } else {
            self.read_list()
        }
    }

    fn read_array(&mut self) -> Result<NbtTag> {
        self.expect(LIST_OPEN)?;
        let array_type = self.read()?;
        self.expect(ARRAY_DELIMITER)?;
        self.skip_whitespace();
        if !self.can_read(1) {
            return Err(NbtError::Format("Expected array to end, but reached end of data".into()));
        }
        match array_type {
            BYTE_ARRAY_PREFIX => self.read_array_values(NbtTagType::ByteArray),
            LONG_ARRAY_PREFIX => self.read_array_values(NbtTagType::LongArray),
            INT_ARRAY_PREFIX => self.read_array_values(NbtTagType::IntArray),
            _ => Err(NbtError::Format(format!(
                "'{array_type}' is not a valid array type ({BYTE_ARRAY_PREFIX}, {LONG_ARRAY_PREFIX}, or {INT_ARRAY_PREFIX})"
            ))),
        }
    }

    fn read_array_values(&mut self, array_type: NbtTagType) -> Result<NbtTag> {
        let mut bytes: Vec<u8> = Vec::new();
        let mut ints: Vec<i32> = Vec::new();
        let mut longs: Vec<i64> = Vec::new();
        while self.can_read(1) && self.peek(0)? != LIST_CLOSE {
            let tag = self.read_value()?;
            let actual = tag.tag_type();
            let expected = match array_type {
                NbtTagType::ByteArray => NbtTagType::Byte,
                NbtTagType::IntArray => NbtTagType::Int,
                NbtTagType::LongArray => NbtTagType::Long,
                _ => unreachable!(),
            };
            if actual != expected {
                return Err(NbtError::Format(format!(
                    "Array of type {array_type:?} cannot contain tags of type {actual:?}"
                )));
            }
            match array_type {
                NbtTagType::ByteArray => bytes.push(tag.byte_value()?),
                NbtTagType::LongArray => longs.push(tag.long_value()?),
                _ => ints.push(tag.int_value()?),
            }
            if !self.read_separator()? {
                break;
            }
        }
        self.expect(LIST_CLOSE)?;
        Ok(match array_type {
            NbtTagType::ByteArray => NbtTag::ByteArray(bytes),
            NbtTagType::LongArray => NbtTag::LongArray(longs),
            _ => NbtTag::IntArray(ints),
        })
    }

    fn read_list(&mut self) -> Result<NbtTag> {
        self.expect(LIST_OPEN)?;
        self.skip_whitespace();
        if !self.can_read(1) {
            return Err(NbtError::Format("Expected list to end, but reached end of data".into()));
        }
        let mut list = NbtList::new();
        self.enter_value()?;
        let result = (|| -> Result<()> {
            while self.can_read(1) && self.peek(0)? != LIST_CLOSE {
                let tag = self.read_value()?;
                // C# NbtList.Add throws ArgumentException on type mismatch;
                // from the parser it surfaces as a parse failure either way
                if !list.items.is_empty()
                    && list.list_type != NbtTagType::Unknown
                    && list.list_type != tag.tag_type()
                {
                    return Err(NbtError::Format(format!(
                        "Items must be of type {:?}",
                        list.list_type
                    )));
                }
                list.add(tag);
                if !self.read_separator()? {
                    break;
                }
            }
            Ok(())
        })();
        self.exit_value();
        result?;
        self.expect(LIST_CLOSE)?;
        Ok(NbtTag::List(list))
    }

    fn read_typed_value(&mut self) -> Result<NbtTag> {
        self.skip_whitespace();
        if self.can_read(1) && is_quote(self.peek(0)?) {
            return Ok(NbtTag::String(self.read_quoted_string()?));
        }
        let s = self.read_unquoted_string();
        if s.is_empty() {
            return Err(NbtError::Format("Expected typed value to be non-empty".into()));
        }
        self.type_tag(&s)
    }

    fn type_tag(&self, s: &str) -> Result<NbtTag> {
        let p = patterns();
        // C# catches FormatException/OverflowException and falls through to
        // special cases, then to a plain string; parse() errors replicate that
        let result = (|| -> Option<NbtTag> {
            if p.float.is_match(s) {
                let sub = &s[..s.len() - 1];
                return sub.parse::<f64>().ok().map(|v| NbtTag::Float(v as f32));
            }
            if p.byte.is_match(s) {
                let sub = &s[..s.len() - 1];
                return sub.parse::<i8>().ok().map(NbtTag::Byte);
            }
            if p.long.is_match(s) {
                let sub = &s[..s.len() - 1];
                return sub.parse::<i64>().ok().map(NbtTag::Long);
            }
            if p.short.is_match(s) {
                let sub = &s[..s.len() - 1];
                return sub.parse::<i16>().ok().map(NbtTag::Short);
            }
            if p.int.is_match(s) {
                return s.parse::<i32>().ok().map(NbtTag::Int);
            }
            if p.double.is_match(s) {
                let sub = &s[..s.len() - 1];
                return sub.parse::<f64>().ok().map(NbtTag::Double);
            }
            if p.double_nosuffix.is_match(s) {
                return s.parse::<f64>().ok().map(NbtTag::Double);
            }
            self.special_case(s)
        })();
        Ok(result.unwrap_or_else(|| NbtTag::String(s.to_string())))
    }

    fn special_case(&self, text: &str) -> Option<NbtTag> {
        if text.is_empty() {
            return None;
        }
        let last = text.chars().last().unwrap();
        let chars: Vec<char> = text.chars().collect();
        let without_last: String = chars[..chars.len() - 1].iter().collect();
        if last == FLOAT_SUFFIX {
            if let Some(v) = special_float(&without_last) {
                return Some(NbtTag::Float(v));
            }
        }
        if last == DOUBLE_SUFFIX {
            if let Some(v) = special_float(&without_last) {
                return Some(NbtTag::Double(v as f64));
            }
        }
        if let Some(v) = special_double(text) {
            return Some(NbtTag::Double(v));
        }
        if let Some(v) = parse_special_byte(text) {
            return Some(NbtTag::Byte(v));
        }
        None
    }

    // ---- StringReader pieces ----

    fn read_string(&mut self) -> Result<String> {
        if !self.can_read(1) {
            return Ok(String::new());
        }
        let next = self.peek(0)?;
        if is_quote(next) {
            self.read()?;
            return self.read_string_until(next);
        }
        Ok(self.read_unquoted_string())
    }

    fn read_string_until(&mut self, end: char) -> Result<String> {
        let mut result = String::new();
        let mut escaped = false;
        while self.can_read(1) {
            let c = self.read()?;
            if escaped {
                if c == end || c == '\\' {
                    result.push(c);
                    escaped = false;
                } else if c == 'n' {
                    result.push('\n');
                    escaped = false;
                } else {
                    return Err(NbtError::Format(format!(
                        "Tried to escape '{c}' at position {}, which is not allowed",
                        self.cursor
                    )));
                }
            } else if c == '\\' {
                escaped = true;
            } else if c == end {
                return Ok(result);
            } else {
                result.push(c);
            }
        }
        Err(NbtError::Format(format!(
            "Expected the string to end with '{end}', but reached end of data"
        )))
    }

    fn read_unquoted_string(&mut self) -> String {
        let start = self.cursor;
        while self.can_read(1) && unquoted_allowed(self.peek(0).unwrap()) {
            self.cursor += 1;
        }
        self.chars[start..self.cursor].iter().collect()
    }

    fn read_quoted_string(&mut self) -> Result<String> {
        if !self.can_read(1) {
            return Ok(String::new());
        }
        let next = self.peek(0)?;
        if !is_quote(next) {
            return Err(NbtError::Format(format!(
                "Expected the string to at position {} to be quoted, but got '{next}'",
                self.cursor
            )));
        }
        self.read()?;
        self.read_string_until(next)
    }
}

pub fn is_quote(c: char) -> bool {
    c == '"' || c == '\''
}

fn unquoted_allowed(c: char) -> bool {
    c.is_ascii_digit()
        || c.is_ascii_uppercase()
        || c.is_ascii_lowercase()
        || c == '_'
        || c == '-'
        || c == '.'
        || c == '+'
        || c == '∞'
}
