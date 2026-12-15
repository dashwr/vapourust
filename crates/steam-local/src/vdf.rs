use std::fmt;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug)]
pub enum VdfError {
    UnexpectedEof,
    UnexpectedChar {
        line: usize,
        col: usize,
        ch: char,
    },
    ExpectedToken {
        line: usize,
        col: usize,
        expected: &'static str,
    },
    InvalidEscape {
        line: usize,
        col: usize,
        ch: char,
    },
    InvalidBinary(String),
    Io(std::io::Error),
}

impl fmt::Display for VdfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof => write!(f, "unexpected end of VDF input"),
            Self::UnexpectedChar { line, col, ch } => {
                write!(f, "unexpected character '{ch}' at {line}:{col}")
            }
            Self::ExpectedToken {
                line,
                col,
                expected,
            } => write!(f, "expected {expected} at {line}:{col}"),
            Self::InvalidEscape { line, col, ch } => {
                write!(f, "invalid escape '\\{ch}' at {line}:{col}")
            }
            Self::InvalidBinary(msg) => write!(f, "invalid binary VDF: {msg}"),
            Self::Io(err) => write!(f, "I/O error: {err}"),
        }
    }
}

impl std::error::Error for VdfError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for VdfError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VdfValue {
    String(String),
    Object(Vec<(String, VdfValue)>),
}

impl VdfValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s.as_str()),
            Self::Object(_) => None,
        }
    }

    pub fn as_object(&self) -> Option<&[(String, VdfValue)]> {
        match self {
            Self::Object(entries) => Some(entries.as_slice()),
            Self::String(_) => None,
        }
    }

    pub fn as_object_mut(&mut self) -> Option<&mut Vec<(String, VdfValue)>> {
        match self {
            Self::Object(entries) => Some(entries),
            Self::String(_) => None,
        }
    }

    pub fn get(&self, key: &str) -> Option<&VdfValue> {
        self.as_object()?
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut VdfValue> {
        self.as_object_mut()?
            .iter_mut()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.get(key).and_then(Self::as_str)
    }

    pub fn set_str(&mut self, key: impl Into<String>, value: impl Into<String>) -> bool {
        let Some(entries) = self.as_object_mut() else {
            return false;
        };
        let key = key.into();
        let value = VdfValue::String(value.into());
        if let Some(existing) = entries.iter_mut().find(|(k, _)| k == &key) {
            existing.1 = value;
        } else {
            entries.push((key, value));
        }
        true
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VdfDocument {
    pub entries: Vec<(String, VdfValue)>,
}

impl VdfDocument {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn get(&self, key: &str) -> Option<&VdfValue> {
        self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut VdfValue> {
        self.entries
            .iter_mut()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.get(key).and_then(VdfValue::as_str)
    }

    pub fn set_str(&mut self, key: impl Into<String>, value: impl Into<String>) {
        let key = key.into();
        let value = VdfValue::String(value.into());
        if let Some(existing) = self.entries.iter_mut().find(|(k, _)| k == &key) {
            existing.1 = value;
        } else {
            self.entries.push((key, value));
        }
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    line: usize,
    col: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            bytes: input.as_bytes(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<u8> {
        self.bytes.get(self.pos + offset).copied()
    }

    fn advance(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        if b == b'\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(b)
    }

    fn skip_ws_and_comments(&mut self) {
        loop {
            while let Some(b) = self.peek() {
                if b.is_ascii_whitespace() {
                    self.advance();
                } else {
                    break;
                }
            }
            if self.peek() == Some(b'/') && self.peek_at(1) == Some(b'/') {
                while let Some(b) = self.advance() {
                    if b == b'\n' {
                        break;
                    }
                }
                continue;
            }
            break;
        }
    }

    fn parse_quoted_string(&mut self) -> Result<String, VdfError> {
        if self.advance() != Some(b'"') {
            return Err(VdfError::ExpectedToken {
                line: self.line,
                col: self.col,
                expected: "'\"'",
            });
        }
        let mut out = Vec::new();
        loop {
            let b = self.advance().ok_or(VdfError::UnexpectedEof)?;
            match b {
                b'"' => {
                    return String::from_utf8(out).map_err(|_| VdfError::ExpectedToken {
                        line: self.line,
                        col: self.col,
                        expected: "valid UTF-8 string",
                    });
                }
                b'\\' => {
                    let esc = self.advance().ok_or(VdfError::UnexpectedEof)?;
                    match esc {
                        b'"' => out.push(b'"'),
                        b'\\' => out.push(b'\\'),
                        b'n' => out.push(b'\n'),
                        b't' => out.push(b'\t'),
                        b'r' => out.push(b'\r'),
                        other => {
                            return Err(VdfError::InvalidEscape {
                                line: self.line,
                                col: self.col,
                                ch: other as char,
                            });
                        }
                    }
                }
                other => out.push(other),
            }
        }
    }

    fn parse_unquoted_string(&mut self) -> Result<String, VdfError> {
        let mut out = Vec::new();
        while let Some(b) = self.peek() {
            if b.is_ascii_whitespace() || b == b'{' || b == b'}' || b == b'"' {
                break;
            }
            out.push(b);
            self.advance();
        }
        if out.is_empty() {
            return Err(VdfError::ExpectedToken {
                line: self.line,
                col: self.col,
                expected: "key or value",
            });
        }
        String::from_utf8(out).map_err(|_| VdfError::ExpectedToken {
            line: self.line,
            col: self.col,
            expected: "valid UTF-8 string",
        })
    }

    fn parse_string(&mut self) -> Result<String, VdfError> {
        self.skip_ws_and_comments();
        match self.peek() {
            Some(b'"') => self.parse_quoted_string(),
            Some(_) => self.parse_unquoted_string(),
            None => Err(VdfError::UnexpectedEof),
        }
    }

    fn parse_object_body(&mut self) -> Result<Vec<(String, VdfValue)>, VdfError> {
        let mut entries = Vec::new();
        loop {
            self.skip_ws_and_comments();
            match self.peek() {
                Some(b'}') => {
                    self.advance();
                    return Ok(entries);
                }
                None => return Err(VdfError::UnexpectedEof),
                Some(_) => {
                    let key = self.parse_string()?;
                    self.skip_ws_and_comments();
                    let val = match self.peek() {
                        Some(b'{') => {
                            self.advance();
                            VdfValue::Object(self.parse_object_body()?)
                        }
                        Some(_) => VdfValue::String(self.parse_string()?),
                        None => return Err(VdfError::UnexpectedEof),
                    };
                    entries.push((key, val));
                }
            }
        }
    }

    fn parse_document(&mut self) -> Result<VdfDocument, VdfError> {
        let mut entries = Vec::new();
        loop {
            self.skip_ws_and_comments();
            if self.peek().is_none() {
                break;
            }
            if self.peek() == Some(b'}') {
                return Err(VdfError::UnexpectedChar {
                    line: self.line,
                    col: self.col,
                    ch: '}',
                });
            }
            let key = self.parse_string()?;
            self.skip_ws_and_comments();
            let val = match self.peek() {
                Some(b'{') => {
                    self.advance();
                    VdfValue::Object(self.parse_object_body()?)
                }
                Some(_) => VdfValue::String(self.parse_string()?),
                None => return Err(VdfError::UnexpectedEof),
            };
            entries.push((key, val));
        }
        Ok(VdfDocument { entries })
    }
}

pub fn parse_vdf(input: &str) -> Result<VdfDocument, VdfError> {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    let mut parser = Parser::new(input);
    parser.parse_document()
}

fn escape_vdf_string(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
    out.push('"');
}

fn serialize_entries(entries: &[(String, VdfValue)], indent: usize, out: &mut String) {
    for (key, val) in entries {
        for _ in 0..indent {
            out.push('\t');
        }
        escape_vdf_string(key, out);
        match val {
            VdfValue::String(s) => {
                out.push_str("\t\t");
                escape_vdf_string(s, out);
                out.push('\n');
            }
            VdfValue::Object(children) => {
                out.push('\n');
                for _ in 0..indent {
                    out.push('\t');
                }
                out.push_str("{\n");
                serialize_entries(children, indent + 1, out);
                for _ in 0..indent {
                    out.push('\t');
                }
                out.push_str("}\n");
            }
        }
    }
}

pub fn serialize_vdf(doc: &VdfDocument) -> String {
    let mut out = String::new();
    serialize_entries(&doc.entries, 0, &mut out);
    out
}

pub fn write_vdf_atomic(path: &Path, doc: &VdfDocument) -> Result<(), VdfError> {
    let content = serialize_vdf(doc);
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("vdf");
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_path = parent.join(format!(".{file_name}.{}.{nanos}.tmp", std::process::id()));

    let write_res = (|| -> Result<(), std::io::Error> {
        let mut file = File::create(&tmp_path)?;
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(VdfError::Io(err));
    }

    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(VdfError::Io(err));
    }

    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NonSteamShortcut {
    pub app_id: Option<u32>,
    pub app_name: String,
    pub exe: String,
    pub start_dir: String,
    pub icon: String,
    pub launch_options: String,
    pub is_hidden: bool,
    pub allow_desktop_config: bool,
    pub allow_overlay: bool,
    pub openvr: bool,
    pub tags: Vec<String>,
}

struct BinaryReader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> BinaryReader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn read_u8(&mut self) -> Result<u8, VdfError> {
        let b =
            self.bytes.get(self.pos).copied().ok_or_else(|| {
                VdfError::InvalidBinary("unexpected end of binary VDF".to_string())
            })?;
        self.pos += 1;
        Ok(b)
    }

    fn read_u32_le(&mut self) -> Result<u32, VdfError> {
        let end = self.pos + 4;
        let slice = self
            .bytes
            .get(self.pos..end)
            .ok_or_else(|| VdfError::InvalidBinary("unexpected end reading u32".to_string()))?;
        self.pos = end;
        Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }

    fn skip(&mut self, len: usize) -> Result<(), VdfError> {
        let end = self.pos + len;
        if end > self.bytes.len() {
            return Err(VdfError::InvalidBinary(
                "unexpected end skipping binary field".to_string(),
            ));
        }
        self.pos = end;
        Ok(())
    }

    fn read_cstr(&mut self) -> Result<String, VdfError> {
        let start = self.pos;
        while let Some(&b) = self.bytes.get(self.pos) {
            self.pos += 1;
            if b == 0 {
                return String::from_utf8(self.bytes[start..self.pos - 1].to_vec()).map_err(|_| {
                    VdfError::InvalidBinary("invalid UTF-8 in binary VDF string".to_string())
                });
            }
        }
        Err(VdfError::InvalidBinary(
            "unterminated string in binary VDF".to_string(),
        ))
    }

    fn skip_object(&mut self) -> Result<(), VdfError> {
        loop {
            let tag = self.read_u8()?;
            if tag == 0x08 {
                return Ok(());
            }
            let _ = self.read_cstr()?;
            match tag {
                0x00 => self.skip_object()?,
                0x01 => {
                    let _ = self.read_cstr()?;
                }
                0x02 | 0x03 | 0x04 | 0x06 => self.skip(4)?,
                0x07 => self.skip(8)?,
                other => {
                    return Err(VdfError::InvalidBinary(format!(
                        "unsupported binary VDF type tag 0x{other:02x}"
                    )));
                }
            }
        }
    }

    fn read_tags_object(&mut self) -> Result<Vec<String>, VdfError> {
        let mut tags = Vec::new();
        loop {
            let tag = self.read_u8()?;
            if tag == 0x08 {
                return Ok(tags);
            }
            let _ = self.read_cstr()?;
            match tag {
                0x01 => tags.push(self.read_cstr()?),
                0x00 => self.skip_object()?,
                0x02 | 0x03 | 0x04 | 0x06 => self.skip(4)?,
                0x07 => self.skip(8)?,
                other => {
                    return Err(VdfError::InvalidBinary(format!(
                        "unsupported binary VDF tag in tags: 0x{other:02x}"
                    )));
                }
            }
        }
    }

    fn read_shortcut(&mut self) -> Result<NonSteamShortcut, VdfError> {
        let mut shortcut = NonSteamShortcut::default();
        loop {
            let tag = self.read_u8()?;
            if tag == 0x08 {
                return Ok(shortcut);
            }
            let key = self.read_cstr()?;
            let key_lower = key.to_ascii_lowercase();
            match tag {
                0x00 => {
                    if key_lower == "tags" {
                        shortcut.tags = self.read_tags_object()?;
                    } else {
                        self.skip_object()?;
                    }
                }
                0x01 => {
                    let val = self.read_cstr()?;
                    match key_lower.as_str() {
                        "appname" => shortcut.app_name = val,
                        "exe" => shortcut.exe = val,
                        "startdir" => shortcut.start_dir = val,
                        "icon" => shortcut.icon = val,
                        "launchoptions" => shortcut.launch_options = val,
                        _ => {}
                    }
                }
                0x02 => {
                    let val = self.read_u32_le()?;
                    match key_lower.as_str() {
                        "appid" => shortcut.app_id = Some(val),
                        "ishidden" => shortcut.is_hidden = val != 0,
                        "allowdesktopconfig" => shortcut.allow_desktop_config = val != 0,
                        "allowoverlay" => shortcut.allow_overlay = val != 0,
                        "openvr" => shortcut.openvr = val != 0,
                        _ => {}
                    }
                }
                0x03 | 0x04 | 0x06 => self.skip(4)?,
                0x07 => self.skip(8)?,
                other => {
                    return Err(VdfError::InvalidBinary(format!(
                        "unsupported binary VDF type tag 0x{other:02x}"
                    )));
                }
            }
        }
    }
}

pub fn parse_binary_shortcuts(bytes: &[u8]) -> Result<Vec<NonSteamShortcut>, VdfError> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    let mut reader = BinaryReader::new(bytes);
    let root_tag = reader.read_u8()?;
    if root_tag != 0x00 {
        return Err(VdfError::InvalidBinary(format!(
            "expected root object tag 0x00, got 0x{root_tag:02x}"
        )));
    }
    let root_key = reader.read_cstr()?;
    if !root_key.eq_ignore_ascii_case("shortcuts") {
        return Err(VdfError::InvalidBinary(format!(
            "expected 'shortcuts' root key, got '{root_key}'"
        )));
    }

    let mut shortcuts = Vec::new();
    loop {
        let tag = reader.read_u8()?;
        if tag == 0x08 {
            break;
        }
        let _index_key = reader.read_cstr()?;
        match tag {
            0x00 => shortcuts.push(reader.read_shortcut()?),
            0x01 => {
                let _ = reader.read_cstr()?;
            }
            0x02 | 0x03 | 0x04 | 0x06 => reader.skip(4)?,
            0x07 => reader.skip(8)?,
            other => {
                return Err(VdfError::InvalidBinary(format!(
                    "unsupported binary VDF type tag 0x{other:02x}"
                )));
            }
        }
    }
    Ok(shortcuts)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIBRARYFOLDERS_FIXTURE: &str =
        include_str!("../../../tests/fixtures/steam/libraryfolders.vdf");
    const APPMANIFEST_FIXTURE: &str =
        include_str!("../../../tests/fixtures/steam/appmanifest_400.acf");

    #[test]
    fn round_trip_libraryfolders_preserves_order_and_keys() {
        let doc = parse_vdf(LIBRARYFOLDERS_FIXTURE).expect("parse libraryfolders");
        let serialized = serialize_vdf(&doc);
        let reparsed = parse_vdf(&serialized).expect("reparse libraryfolders");
        assert_eq!(doc, reparsed);

        let root = doc.get("libraryfolders").expect("libraryfolders root");
        let lib0 = root.get("0").expect("library 0");
        assert_eq!(
            lib0.get_str("path"),
            Some("/home/dasher/.local/share/Steam")
        );
        let apps = lib0.get("apps").expect("apps");
        assert_eq!(apps.get_str("400"), Some("1234567890"));
    }

    #[test]
    fn round_trip_appmanifest_preserves_order_and_keys() {
        let doc = parse_vdf(APPMANIFEST_FIXTURE).expect("parse appmanifest");
        let serialized = serialize_vdf(&doc);
        let reparsed = parse_vdf(&serialized).expect("reparse appmanifest");
        assert_eq!(doc, reparsed);

        let app = doc.get("AppState").expect("AppState");
        assert_eq!(app.get_str("appid"), Some("400"));
        assert_eq!(app.get_str("name"), Some("Portal"));
    }

    #[test]
    fn parses_escapes_and_comments() {
        let input = r#"
// top comment
"Root"
{
	// inner comment
	"escaped"		"line1\nline2\t\"quoted\"\\slash"
	"unknown_key"		"preserved"
}
"#;
        let doc = parse_vdf(input).expect("parse escapes and comments");
        let root = doc.get("Root").expect("Root");
        assert_eq!(
            root.get_str("escaped"),
            Some("line1\nline2\t\"quoted\"\\slash")
        );
        assert_eq!(root.get_str("unknown_key"), Some("preserved"));

        let serialized = serialize_vdf(&doc);
        let reparsed = parse_vdf(&serialized).expect("reparse escapes");
        assert_eq!(doc, reparsed);
    }

    #[test]
    fn set_str_updates_existing_and_appends_new() {
        let mut doc = parse_vdf("\"AppState\"\n{\n\t\"appid\"\t\t\"400\"\n}\n").unwrap();
        let app = doc.get_mut("AppState").unwrap();
        assert!(app.set_str("appid", "401"));
        assert!(app.set_str("custom", "value"));
        assert_eq!(app.get_str("appid"), Some("401"));
        assert_eq!(app.get_str("custom"), Some("value"));
    }

    #[test]
    fn parses_binary_shortcuts_vdf() {
        let mut data = Vec::new();
        // root: 0x00 "shortcuts" \0
        data.push(0x00);
        data.extend_from_slice(b"shortcuts\0");
        // entry 0: 0x00 "0" \0
        data.push(0x00);
        data.extend_from_slice(b"0\0");
        // appid: 0x02 "appid" \0 + u32 LE
        data.push(0x02);
        data.extend_from_slice(b"appid\0");
        data.extend_from_slice(&0x12345678u32.to_le_bytes());
        // AppName: 0x01 "AppName" \0 "Test Game" \0
        data.push(0x01);
        data.extend_from_slice(b"AppName\0");
        data.extend_from_slice(b"Test Game\0");
        // Exe: 0x01 "Exe" \0 "\"/usr/bin/test\"" \0
        data.push(0x01);
        data.extend_from_slice(b"Exe\0");
        data.extend_from_slice(b"\"/usr/bin/test\"\0");
        // IsHidden: 0x02 "IsHidden" \0 1
        data.push(0x02);
        data.extend_from_slice(b"IsHidden\0");
        data.extend_from_slice(&1u32.to_le_bytes());
        // tags: 0x00 "tags" \0 0x01 "0" \0 "favorite" \0 0x08
        data.push(0x00);
        data.extend_from_slice(b"tags\0");
        data.push(0x01);
        data.extend_from_slice(b"0\0");
        data.extend_from_slice(b"favorite\0");
        data.push(0x08);
        // end entry 0
        data.push(0x08);
        // end shortcuts
        data.push(0x08);
        // end root
        data.push(0x08);

        let shortcuts = parse_binary_shortcuts(&data).expect("parse binary shortcuts");
        assert_eq!(shortcuts.len(), 1);
        assert_eq!(shortcuts[0].app_id, Some(0x12345678));
        assert_eq!(shortcuts[0].app_name, "Test Game");
        assert_eq!(shortcuts[0].exe, "\"/usr/bin/test\"");
        assert!(shortcuts[0].is_hidden);
        assert_eq!(shortcuts[0].tags, vec!["favorite".to_string()]);
    }
}
