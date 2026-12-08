//! The Cedar subset's tokens: words, strings, operators and punctuation, with the line each starts on.

use super::Refusal;

// The tokens.

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Word(String),
    Text(String),
    And,
    Or,
    Not,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    In,
    Open,
    Close,
    Brace,
    EndBrace,
    Bracket,
    Comma,
    Semi,
    Dot,
    Colon,
    Question,
}

#[derive(Clone, Debug)]
pub(super) struct Token {
    pub(super) kind: Kind,
    pub(super) line: usize,
}

pub(super) fn lex(source: &str) -> Result<Vec<Token>, Refusal> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut at = 0;
    let mut line = 1;
    while at < chars.len() {
        let c = chars[at];
        let next = chars.get(at + 1).copied();
        match c {
            '\n' => {
                line += 1;
                at += 1;
            }
            c if c.is_whitespace() => at += 1,
            '/' if next == Some('/') => {
                while at < chars.len() && chars[at] != '\n' {
                    at += 1;
                }
            }
            '"' => {
                let (text, after) = text(&chars, at, line)?;
                tokens.push(Token { kind: Kind::Text(text), line });
                at = after;
            }
            '&' if next == Some('&') => {
                tokens.push(Token { kind: Kind::And, line });
                at += 2;
            }
            '|' if next == Some('|') => {
                tokens.push(Token { kind: Kind::Or, line });
                at += 2;
            }
            '=' if next == Some('=') => {
                tokens.push(Token { kind: Kind::Eq, line });
                at += 2;
            }
            '=' => return Err(Refusal::at(line, "`=` alone; a comparison is `==`")),
            '!' if next == Some('=') => {
                tokens.push(Token { kind: Kind::Ne, line });
                at += 2;
            }
            '!' => {
                tokens.push(Token { kind: Kind::Not, line });
                at += 1;
            }
            '<' if next == Some('=') => {
                tokens.push(Token { kind: Kind::Le, line });
                at += 2;
            }
            '<' => {
                tokens.push(Token { kind: Kind::Lt, line });
                at += 1;
            }
            '>' if next == Some('=') => {
                tokens.push(Token { kind: Kind::Ge, line });
                at += 2;
            }
            '>' => {
                tokens.push(Token { kind: Kind::Gt, line });
                at += 1;
            }
            '(' => {
                tokens.push(Token { kind: Kind::Open, line });
                at += 1;
            }
            ')' => {
                tokens.push(Token { kind: Kind::Close, line });
                at += 1;
            }
            '{' => {
                tokens.push(Token { kind: Kind::Brace, line });
                at += 1;
            }
            '}' => {
                tokens.push(Token { kind: Kind::EndBrace, line });
                at += 1;
            }
            '[' => {
                tokens.push(Token { kind: Kind::Bracket, line });
                at += 1;
            }
            ',' => {
                tokens.push(Token { kind: Kind::Comma, line });
                at += 1;
            }
            ';' => {
                tokens.push(Token { kind: Kind::Semi, line });
                at += 1;
            }
            '.' => {
                tokens.push(Token { kind: Kind::Dot, line });
                at += 1;
            }
            ':' => {
                tokens.push(Token { kind: Kind::Colon, line });
                at += 1;
            }
            '?' => {
                tokens.push(Token { kind: Kind::Question, line });
                at += 1;
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let start = at;
                while at < chars.len() && (chars[at].is_ascii_alphanumeric() || chars[at] == '_') {
                    at += 1;
                }
                tokens.push(Token { kind: Kind::Word(chars[start..at].iter().copied().collect()), line });
            }
            c if c.is_ascii_digit() => return Err(Refusal::at(line, "number literals are not supported")),
            other => return Err(Refusal::at(line, format!("unexpected `{other}`"))),
        }
    }
    Ok(tokens)
}

/// One string literal: Cedar's escapes, ending after the closing quote.
fn text(chars: &[char], start: usize, line: usize) -> Result<(String, usize), Refusal> {
    let mut out = String::new();
    let mut at = start + 1;
    while at < chars.len() {
        match chars[at] {
            '"' => return Ok((out, at + 1)),
            '\\' => {
                let Some(escaped) = chars.get(at + 1).copied() else {
                    return Err(Refusal::at(line, "a string is missing its closing quote"));
                };
                match escaped {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    other => return Err(Refusal::at(line, format!("the string escape `\\{other}` is not supported"))),
                }
                at += 2;
            }
            '\n' => return Err(Refusal::at(line, "a string can't span lines")),
            c if c.is_control() => {
                return Err(Refusal::at(line, "a control character in a string is not supported; escape it"));
            }
            c => {
                out.push(c);
                at += 1;
            }
        }
    }
    Err(Refusal::at(line, "a string is missing its closing quote"))
}
