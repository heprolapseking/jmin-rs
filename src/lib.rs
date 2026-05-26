//! Order preserving JSON minification built on the std tokenizer.

pub mod tokenizer;

use tokenizer::{scan, ScanError, Token, TokenKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Report {
    pub input_bytes: usize,
    pub output_bytes: usize,
    pub tokens: usize,
}

impl Report {
    pub fn saved_bytes(&self) -> usize {
        self.input_bytes.saturating_sub(self.output_bytes)
    }
}

/// Minify a document and report the byte and token counts.
pub fn minify_report(input: &[u8]) -> Result<(Vec<u8>, Report), ScanError> {
    let tokens = scan(input)?;
    validate(&tokens)?;
    let mut out = Vec::with_capacity(input.len());
    for token in &tokens {
        out.extend_from_slice(token.text(input));
    }
    let report = Report {
        input_bytes: input.len(),
        output_bytes: out.len(),
        tokens: tokens.len(),
    };
    Ok((out, report))
}

pub fn minify_bytes(input: &[u8]) -> Result<Vec<u8>, ScanError> {
    minify_report(input).map(|(out, _)| out)
}

pub fn minify(input: &str) -> Result<String, ScanError> {
    let bytes = minify_bytes(input.as_bytes())?;
    String::from_utf8(bytes).map_err(|_| ScanError {
        offset: 0,
        message: "output is not valid utf-8",
    })
}

fn validate(tokens: &[Token]) -> Result<(), ScanError> {
    let mut open: Vec<TokenKind> = Vec::new();
    for token in tokens {
        match token.kind {
            TokenKind::ObjectOpen | TokenKind::ArrayOpen => open.push(token.kind),
            TokenKind::ObjectClose => match open.pop() {
                Some(TokenKind::ObjectOpen) => {}
                _ => {
                    return Err(ScanError {
                        offset: token.start,
                        message: "unmatched closing brace",
                    })
                }
            },
            TokenKind::ArrayClose => match open.pop() {
                Some(TokenKind::ArrayOpen) => {}
                _ => {
                    return Err(ScanError {
                        offset: token.start,
                        message: "unmatched closing bracket",
                    })
                }
            },
            _ => {}
        }
    }
    if open.is_empty() {
        return Ok(());
    }
    Err(ScanError {
        offset: tokens.last().map(|token| token.end).unwrap_or(0),
        message: "unclosed container",
    })
}
