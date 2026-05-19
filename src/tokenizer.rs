//! Byte level JSON scanner that hands back source slices instead of values.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    ObjectOpen,
    ObjectClose,
    ArrayOpen,
    ArrayClose,
    Colon,
    Comma,
    String,
    Number,
    Literal,
}

impl TokenKind {
    pub fn is_container(self) -> bool {
        matches!(self, TokenKind::ObjectOpen | TokenKind::ArrayOpen)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub start: usize,
    pub end: usize,
}

impl Token {
    pub fn text<'a>(&self, input: &'a [u8]) -> &'a [u8] {
        &input[self.start..self.end]
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanError {
    pub offset: usize,
    pub message: &'static str,
}

impl fmt::Display for ScanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at byte {}", self.message, self.offset)
    }
}

impl std::error::Error for ScanError {}

/// Split `input` into tokens, skipping whitespace between them.
pub fn scan(input: &[u8]) -> Result<Vec<Token>, ScanError> {
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < input.len() {
        let token = match input[i] {
            b' ' | b'\t' | b'\n' | b'\r' => {
                i += 1;
                continue;
            }
            b'{' => single(TokenKind::ObjectOpen, i),
            b'}' => single(TokenKind::ObjectClose, i),
            b'[' => single(TokenKind::ArrayOpen, i),
            b']' => single(TokenKind::ArrayClose, i),
            b':' => single(TokenKind::Colon, i),
            b',' => single(TokenKind::Comma, i),
            b'"' => {
                let end = scan_string(input, i)?;
                Token { kind: TokenKind::String, start: i, end }
            }
            b'-' | b'0'..=b'9' => {
                let end = scan_number(input, i)?;
                Token { kind: TokenKind::Number, start: i, end }
            }
            b't' => scan_literal(input, i, b"true")?,
            b'f' => scan_literal(input, i, b"false")?,
            b'n' => scan_literal(input, i, b"null")?,
            _ => return Err(ScanError { offset: i, message: "unexpected byte" }),
        };
        i = token.end;
        tokens.push(token);
    }
    Ok(tokens)
}

fn single(kind: TokenKind, at: usize) -> Token {
    Token { kind, start: at, end: at + 1 }
}

fn scan_literal(input: &[u8], start: usize, word: &[u8]) -> Result<Token, ScanError> {
    if input[start..].starts_with(word) {
        Ok(Token { kind: TokenKind::Literal, start, end: start + word.len() })
    } else {
        Err(ScanError { offset: start, message: "unknown literal" })
    }
}

fn scan_string(input: &[u8], start: usize) -> Result<usize, ScanError> {
    let mut i = start + 1;
    while i < input.len() {
        match input[i] {
            b'"' => return Ok(i + 1),
            b'\\' => {
                let escape = *input
                    .get(i + 1)
                    .ok_or(ScanError { offset: i, message: "truncated escape" })?;
                match escape {
                    b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => i += 2,
                    b'u' => {
                        if i + 6 > input.len() {
                            return Err(ScanError { offset: i, message: "truncated unicode escape" });
                        }
                        for slot in i + 2..i + 6 {
                            if !input[slot].is_ascii_hexdigit() {
                                return Err(ScanError { offset: slot, message: "invalid unicode escape" });
                            }
                        }
                        i += 6;
                    }
                    _ => return Err(ScanError { offset: i + 1, message: "unknown escape" }),
                }
            }
            0x00..=0x1f => return Err(ScanError { offset: i, message: "control character in string" }),
            _ => i += 1,
        }
    }
    Err(ScanError { offset: start, message: "unterminated string" })
}

fn scan_number(input: &[u8], start: usize) -> Result<usize, ScanError> {
    let mut i = start;
    if input[i] == b'-' {
        i += 1;
    }
    match input.get(i).copied() {
        Some(b'0') => i += 1,
        Some(b'1'..=b'9') => {
            i += 1;
            while matches!(input.get(i).copied(), Some(b'0'..=b'9')) {
                i += 1;
            }
        }
        _ => return Err(ScanError { offset: start, message: "invalid number" }),
    }
    if input.get(i).copied() == Some(b'.') {
        i += 1;
        let first = i;
        while matches!(input.get(i).copied(), Some(b'0'..=b'9')) {
            i += 1;
        }
        if i == first {
            return Err(ScanError { offset: start, message: "missing fraction digits" });
        }
    }
    if matches!(input.get(i).copied(), Some(b'e') | Some(b'E')) {
        i += 1;
        if matches!(input.get(i).copied(), Some(b'+') | Some(b'-')) {
            i += 1;
        }
        let first = i;
        while matches!(input.get(i).copied(), Some(b'0'..=b'9')) {
            i += 1;
        }
        if i == first {
            return Err(ScanError { offset: start, message: "missing exponent digits" });
        }
    }
    Ok(i)
}
