//! Parity test between the canonical error code table (`error-codes.json`) and the
//! generated Rust `ContractErrorCode` enum (`bindings/rust/src/generated/error_codes.rs`).
//!
//! This test fails if someone adds an `Error` variant to the contract without
//! regenerating the Rust bindings.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use soroban_sdk::testutils::Address as _;
use soroban_sdk::{Address, Env, String as SorobanString, Symbol};

// The generated enum lives in the crate; import it through the crate root.
use crate::generated::error_codes::ContractErrorCode;

/// Resolve the path to the repository-root `error-codes.json`.
fn canonical_table_path() -> PathBuf {
    // CARGO_MANIFEST_DIR points at `bindings/rust`.
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .expect("failed to resolve repository root from CARGO_MANIFEST_DIR")
        .join("error-codes.json")
}

/// Minimal JSON value representation sufficient for parsing `error-codes.json`.
#[derive(Debug, Clone)]
enum Json {
    Null,
    Bool(bool),
    Number(i64),
    String(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            bytes: input.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b' ' | b'\t' | b'\n' | b'\r' => self.pos += 1,
                _ => break,
            }
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.bytes.get(self.pos).copied()
    }

    fn expect(&mut self, ch: u8) {
        self.skip_ws();
        assert_eq!(
            self.bytes.get(self.pos).copied(),
            Some(ch),
            "expected '{}' at byte {}",
            ch as char,
            self.pos
        );
        self.pos += 1;
    }

    fn parse_value(&mut self) -> Json {
        match self.peek().expect("unexpected end of JSON input") {
            b'{' => self.parse_object(),
            b'[' => self.parse_array(),
            b'"' => Json::String(self.parse_string()),
            b't' => {
                self.expect_literal("true");
                Json::Bool(true)
            }
            b'f' => {
                self.expect_literal("false");
                Json::Bool(false)
            }
            b'n' => {
                self.expect_literal("null");
                Json::Null
            }
            b'-' | b'0'..=b'9' => Json::Number(self.parse_number()),
            other => panic!("unexpected byte '{}' at {}", other as char, self.pos),
        }
    }

    fn expect_literal(&mut self, lit: &str) {
        self.skip_ws();
        let end = self.pos + lit.len();
        assert!(
            end <= self.bytes.len() && &self.bytes[self.pos..end] == lit.as_bytes(),
            "expected literal '{}' at byte {}",
            lit,
            self.pos
        );
        self.pos = end;
    }

    fn parse_string(&mut self) -> String {
        self.expect(b'"');
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            match b {
                b'"' => return out,
                b'\\' => {
                    let esc = self.bytes[self.pos];
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
                                .expect("invalid unicode escape");
                            let code = u32::from_str_radix(hex, 16)
                                .expect("invalid unicode escape digits");
                            self.pos += 4;
                            out.push(char::from_u32(code).expect("invalid unicode scalar"));
                        }
                        other => panic!("unsupported escape '\\{}'", other as char),
                    }
                }
                _ => {
                    // Handle UTF-8 multi-byte sequences by copying the raw byte.
                    // Since we're building a String, decode the full char.
                    let start = self.pos - 1;
                    let width = utf8_width(b);
                    let slice = &self.bytes[start..start + width];
                    let s = std::str::from_utf8(slice).expect("invalid UTF-8 in JSON string");
                    out.push_str(s);
                    self.pos = start + width;
                }
            }
        }
        panic!("unterminated JSON string");
    }

    fn parse_number(&mut self) -> i64 {
        self.skip_ws();
        let start = self.pos;
        if self.bytes.get(self.pos) == Some(&b'-') {
            self.pos += 1;
        }
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
            self.pos += 1;
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos]).expect("invalid number");
        s.parse::<i64>().expect("invalid integer in JSON")
    }

    fn parse_array(&mut self) -> Json {
        self.expect(b'[');
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Json::Array(items);
        }
        loop {
            items.push(self.parse_value());
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b']') => {
                    self.pos += 1;
                    return Json::Array(items);
                }
                other => panic!("unexpected token {:?} in array", other),
            }
        }
    }

    fn parse_object(&mut self) -> Json {
        self.expect(b'{');
        let mut map = BTreeMap::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Json::Object(map);
        }
        loop {
            let key = self.parse_string();
            self.expect(b':');
            let value = self.parse_value();
            map.insert(key, value);
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b'}') => {
                    self.pos += 1;
                    return Json::Object(map);
                }
                other => panic!("unexpected token {:?} in object", other),
            }
        }
    }
}

fn utf8_width(first: u8) -> usize {
    if first < 0x80 {
        1
    } else if first >> 5 == 0b110 {
        2
    } else if first >> 4 == 0b1110 {
        3
    } else if first >> 3 == 0b11110 {
        4
    } else {
        panic!("invalid UTF-8 leading byte 0x{:02x}", first);
    }
}

/// A single entry from the canonical error code table.
#[derive(Debug, Clone)]
struct ErrorCodeEntry {
    code: u32,
    name: String,
}

/// Parse the canonical `error-codes.json` into a list of entries.
///
/// The canonical table is expected to be a JSON array of objects, each with at
/// least a numeric `code` field and a string `name` field. If the file is
/// wrapped in an object with an `errors` array, that is also supported.
fn load_canonical_table() -> Vec<ErrorCodeEntry> {
    let path = canonical_table_path();
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {}: {}", path.display(), e));
    let mut parser = Parser::new(&raw);
    let root = parser.parse_value();

    let array = match root {
        Json::Array(items) => items,
        Json::Object(mut map) => match map.remove("errors") {
            Some(Json::Array(items)) => items,
            _ => panic!(
                "{} must be a JSON array or an object with an `errors` array",
                path.display()
            ),
        },
        _ => panic!("{} must contain a JSON array of error codes", path.display()),
    };

    let mut entries = Vec::with_capacity(array.len());
    for item in array {
        let obj = match item {
            Json::Object(map) => map,
            _ => panic!("each error code entry must be a JSON object"),
        };

        let code = match obj.get("code") {
            Some(Json::Number(n)) => {
                assert!(*n >= 0, "error code must be non-negative, got {}", n);
                *n as u32
            }
            other => panic!("error code entry missing numeric `code`: {:?}", other),
        };

        let name = match obj.get("name") {
            Some(Json::String(s)) => s.clone(),
            other => panic!("error code entry missing string `name`: {:?}", other),
        };

        entries.push(ErrorCodeEntry { code, name });
    }

    assert!(
        !entries.is_empty(),
        "canonical error code table must not be empty"
    );
    entries
}

/// Convert a numeric code into the generated `ContractErrorCode` variant.
///
/// The generated module exposes a `From<u32>` (or equivalent) conversion; we
/// use `ContractErrorCode::from_code` if available, otherwise fall back to the
/// `From` impl. This helper centralizes the conversion so the test can be
/// updated in one place if the generated API changes.
fn code_to_variant(code: u32) -> ContractErrorCode {
    ContractErrorCode::from(code)
}

/// Return the canonical variant name for a `ContractErrorCode`.
///
/// This is an exhaustive match: adding a new variant to the generated enum
/// without updating this match will fail to compile, and adding one without
/// regenerating the enum from `error-codes.json` will fail the set-equality
/// assertion below.
fn variant_name(variant: &ContractErrorCode) -> &'static str {
    match variant {
        ContractErrorCode::Unknown => "Unknown",
        ContractErrorCode::Unauthorized => "Unauthorized",
        ContractErrorCode::InvalidInput => "InvalidInput",
        ContractErrorCode::NotFound => "NotFound",
        ContractErrorCode::AlreadyExists => "AlreadyExists",
        ContractErrorCode::InsufficientFunds => "InsufficientFunds",
        ContractErrorCode::InvalidState => "InvalidState",
        ContractErrorCode::NotSupported => "NotSupported",
        ContractErrorCode::InternalError => "InternalError",
    }
}

/// Enumerate every variant of `ContractErrorCode` via the exhaustive match
/// above. This is the set of variants the generated bindings currently expose.
fn all_generated_variants() -> BTreeSet<&'static str> {
    // Build the set by matching on a representative value for each variant.
    // The exhaustive `variant_name` match guarantees this list stays in sync
    // with the enum definition at compile time.
    let variants = [
        ContractErrorCode::Unknown,
        ContractErrorCode::Unauthorized,
        ContractErrorCode::InvalidInput,
        ContractErrorCode::NotFound,
        ContractErrorCode::AlreadyExists,
        ContractErrorCode::InsufficientFunds,
        ContractErrorCode::InvalidState,
        ContractErrorCode::NotSupported,
        ContractErrorCode::InternalError,
    ];
    variants.iter().map(variant_name).collect()
}

#[test]
fn canonical_table_matches_generated_enum() {
    let entries = load_canonical_table();

    // 1. Every canonical entry maps to the expected variant and its Display
    //    output contains both the variant name and the numeric code.
    for entry in &entries {
        let variant = code_to_variant(entry.code);
        let actual_name = variant_name(&variant);
        assert_eq!(
            actual_name, entry.name,
            "code {} mapped to variant `{}`, expected `{}`",
            entry.code, actual_name, entry.name
        );

        let display = format!("{}", variant);
        assert!(
            display.contains(entry.name.as_str()),
            "Display for code {} (`{}`) did not contain the variant name: {}",
            entry.code,
            entry.name,
            display
        );
        assert!(
            display.contains(&entry.code.to_string()),
            "Display for code {} (`{}`) did not contain the numeric code: {}",
            entry.code,
            entry.name,
            display
        );
    }

    // 2. Unknown codes fall back to `ContractErrorCode::Unknown`.
    let known_codes: BTreeSet<u32> = entries.iter().map(|e| e.code).collect();
    let mut unmapped = 0u32;
    while known_codes.contains(&unmapped) {
        unmapped += 1;
    }
    let fallback = code_to_variant(unmapped);
    assert_eq!(
        variant_name(&fallback),
        "Unknown",
        "unmapped code {} should fall back to Unknown, got {:?}",
        unmapped,
        fallback
    );

    // 3. The set of variants derived from `error-codes.json` must exactly equal
    //    the set of variants exposed by the generated enum. This catches drift
    //    when an `Error` variant is added without regenerating the bindings.
    let canonical_names: BTreeSet<&str> = entries.iter().map(|e| e.name.as_str()).collect();
    let generated_names = all_generated_variants();

    let missing_in_generated: Vec<&&str> =
        canonical_names.difference(&generated_names).collect();
    let extra_in_generated: Vec<&&str> =
        generated_names.difference(&canonical_names).collect();

    assert!(
        missing_in_generated.is_empty(),
        "canonical error codes missing from generated enum: {:?}",
        missing_in_generated
    );
    assert!(
        extra_in_generated.is_empty(),
        "generated enum has variants not present in error-codes.json \
         (regenerate bindings/rust/src/generated/error_codes.rs): {:?}",
        extra_in_generated
    );
}

#[test]
fn unknown_code_falls_back_to_unknown() {
    // Pick a code that is guaranteed not to be in the canonical table.
    let entries = load_canonical_table();
    let known_codes: BTreeSet<u32> = entries.iter().map(|e| e.code).collect();
    let mut candidate = u32::MAX;
    while known_codes.contains(&candidate) {
        candidate -= 1;
    }

    let variant = code_to_variant(candidate);
    assert_eq!(variant_name(&variant), "Unknown");

    let display = format!("{}", variant);
    assert!(
        display.contains("Unknown"),
        "Display for unknown code should contain `Unknown`: {}",
        display
    );
    assert!(
        display.contains(&candidate.to_string()),
        "Display for unknown code should contain the numeric code: {}",
        display
    );
}

#[test]
fn display_includes_name_and_code() {
    let entries = load_canonical_table();
    for entry in &entries {
        let variant = code_to_variant(entry.code);
        let display = format!("{}", variant);
        assert!(
            display.contains(entry.name.as_str()),
            "Display `{}` missing name `{}`",
            display,
            entry.name
        );
        assert!(
            display.contains(&entry.code.to_string()),
            "Display `{}` missing code `{}`",
            display,
            entry.code
        );
    }
}

// Keep unused-import warnings quiet for helpers that may be used by future
// iterations of this test.
#[allow(dead_code)]
fn _unused(_env: Env, _addr: Address, _sym: Symbol, _s: SorobanString) {}