//! A bridge for Cedar rules: the practical subset a Cedar policy uses, translated into the CEL the
//! policy engine already runs. No Cedar crate is added.
//!
//! A rule is one or more statements of one effect:
//!
//! ```cedar
//! permit(principal, action, resource) when { tool.name == "shell" && command != "rm" };
//! ```
//!
//! The accepted subset is documented in `docs/features/policy-engine.md`. Anything outside it is
//! refused with the line and the construct, never dropped: an unknown attribute, a set or number
//! literal, a function call, a nested block, a template, a specific entity, or `in`.

mod lexer;

use crate::store::PolicyEffect;
use lexer::{Kind, Token, lex};
use std::fmt;

/// Why a Cedar rule can't be used, with the line it starts on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub line: usize,
    pub construct: String,
}

impl Refusal {
    pub(super) fn at(line: usize, construct: impl Into<String>) -> Self {
        Self { line, construct: construct.into() }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.construct)
    }
}

impl std::error::Error for Refusal {}

/// Translates one saved Cedar rule into a CEL expression: the OR of its statements' conditions.
///
/// A rule holds one effect, so every statement must agree with it: `permit` in an `allow` rule and
/// `forbid` in a `deny` rule. Deny rules are tried before allow rules, so a `forbid` beats a
/// `permit`.
pub fn translate(source: &str, effect: PolicyEffect) -> Result<String, Refusal> {
    let statements = parse(&lex(source)?)?;
    if statements.is_empty() {
        return Err(Refusal::at(1, "no `permit` or `forbid` statement"));
    }
    let wanted = match effect {
        PolicyEffect::Allow => StatementEffect::Permit,
        PolicyEffect::Deny => StatementEffect::Forbid,
    };
    for statement in &statements {
        if statement.effect == wanted {
            continue;
        }
        let (written, saved, other) = match statement.effect {
            StatementEffect::Permit => ("permit", "deny", "allow"),
            StatementEffect::Forbid => ("forbid", "allow", "deny"),
        };
        return Err(Refusal::at(
            statement.line,
            format!("`{written}` in a rule saved as {saved}; save it as a {other} rule"),
        ));
    }
    let conditions: Vec<String> = statements
        .iter()
        .map(|statement| {
            statement.condition.as_ref().map_or_else(|| "true".to_owned(), |condition| format!("({})", cel(condition)))
        })
        .collect();
    Ok(conditions.join(" || "))
}

// The statements and conditions.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StatementEffect {
    Permit,
    Forbid,
}

#[derive(Clone, Debug)]
struct Statement {
    effect: StatementEffect,
    condition: Option<Expr>,
    line: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CompareOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    In,
}

impl CompareOp {
    fn as_str(self) -> &'static str {
        match self {
            Self::Eq => "==",
            Self::Ne => "!=",
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Gt => ">",
            Self::Ge => ">=",
            Self::In => "in",
        }
    }
}

#[derive(Clone, Debug)]
enum Operand {
    Attribute(String),
    Text(String),
    Bool(bool),
    Entity(String),
}

#[derive(Clone, Debug)]
enum Expr {
    Compare { left: Operand, op: CompareOp, right: Operand },
    Bool(bool),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
}

fn parse(tokens: Vec<Token>) -> Result<Vec<Statement>, Refusal> {
    let mut parser = Parser { tokens, at: 0 };
    let mut statements = Vec::new();
    while parser.peek().is_some() {
        statements.push(parser.statement()?);
    }
    Ok(statements)
}

struct Parser {
    tokens: Vec<Token>,
    at: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn peek_kind(&self) -> Option<&Kind> {
        self.peek().map(|token| &token.kind)
    }

    fn peek_line(&self) -> usize {
        self.peek().map_or(1, |token| token.line)
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.at).cloned();
        if token.is_some() {
            self.at += 1;
        }
        token
    }

    fn eat(&mut self, wanted: &Kind) -> bool {
        if self.peek_kind() == Some(wanted) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, wanted: &Kind, what: &str) -> Result<Token, Refusal> {
        let line = self.peek_line();
        match self.next() {
            Some(token) if &token.kind == wanted => Ok(token),
            _ => Err(Refusal::at(line, format!("expected {what}"))),
        }
    }

    fn statement(&mut self) -> Result<Statement, Refusal> {
        let line = self.peek_line();
        let keyword = match self.next() {
            Some(Token { kind: Kind::Word(word), .. }) => word,
            Some(token) => return Err(Refusal::at(token.line, "expected `permit` or `forbid`")),
            None => return Err(Refusal::at(line, "expected `permit` or `forbid`")),
        };
        let effect = match keyword.as_str() {
            "permit" => StatementEffect::Permit,
            "forbid" => StatementEffect::Forbid,
            other => return Err(Refusal::at(line, format!("expected `permit` or `forbid`, not `{other}`"))),
        };
        self.expect(&Kind::Open, "`(` after the effect")?;
        self.scope("principal")?;
        self.expect(&Kind::Comma, "`,` between principal and action")?;
        self.scope("action")?;
        self.expect(&Kind::Comma, "`,` between action and resource")?;
        self.scope("resource")?;
        self.expect(&Kind::Close, "`)` after resource")?;
        let mut condition: Option<Expr> = None;
        loop {
            let negate = match self.peek_kind() {
                Some(Kind::Word(word)) if word.as_str() == "when" => false,
                Some(Kind::Word(word)) if word.as_str() == "unless" => true,
                _ => break,
            };
            self.next();
            self.expect(&Kind::Brace, "`{` after `when`/`unless`")?;
            if matches!(self.peek_kind(), Some(Kind::EndBrace)) {
                return Err(Refusal::at(self.peek_line(), "an empty `when`/`unless` block"));
            }
            let mut clause = self.or()?;
            if negate {
                clause = Expr::Not(Box::new(clause));
            }
            self.expect(&Kind::EndBrace, "`}` after the condition")?;
            condition = Some(match condition {
                Some(previous) => Expr::And(Box::new(previous), Box::new(clause)),
                None => clause,
            });
        }
        self.expect(&Kind::Semi, "`;` after the statement")?;
        Ok(Statement { effect, condition, line })
    }

    /// `principal`, `action` or `resource` on its own: a specific entity is outside the subset.
    fn scope(&mut self, name: &str) -> Result<(), Refusal> {
        let line = self.peek_line();
        match self.next() {
            Some(Token { kind: Kind::Word(word), .. }) if word.as_str() == name => {}
            Some(Token { kind: Kind::Question, line }) => {
                return Err(Refusal::at(line, format!("a template slot (`?{name}`) is not supported")));
            }
            Some(token) => return Err(Refusal::at(token.line, format!("expected `{name}`"))),
            None => return Err(Refusal::at(line, format!("expected `{name}`"))),
        }
        match self.peek_kind() {
            Some(Kind::Comma | Kind::Close) => Ok(()),
            Some(Kind::Word(word)) if word.as_str() == "is" => Err(Refusal::at(
                self.peek_line(),
                format!("`{name} is` a specific entity is not supported; write `{name}`"),
            )),
            Some(Kind::Eq) => Err(Refusal::at(
                self.peek_line(),
                format!("`{name} ==` a specific entity is not supported; write `{name}`"),
            )),
            Some(Kind::In) => Err(Refusal::at(
                self.peek_line(),
                format!("`{name} in` a specific entity is not supported; write `{name}`"),
            )),
            Some(_) => Err(Refusal::at(self.peek_line(), format!("anything after `{name}` is not supported"))),
            None => Err(Refusal::at(line, format!("`{name}` is missing its `,` or `)`"))),
        }
    }

    fn or(&mut self) -> Result<Expr, Refusal> {
        let mut expr = self.and()?;
        while self.eat(&Kind::Or) {
            let right = self.and()?;
            expr = Expr::Or(Box::new(expr), Box::new(right));
        }
        Ok(expr)
    }

    fn and(&mut self) -> Result<Expr, Refusal> {
        let mut expr = self.unary()?;
        while self.eat(&Kind::And) {
            let right = self.unary()?;
            expr = Expr::And(Box::new(expr), Box::new(right));
        }
        Ok(expr)
    }

    fn unary(&mut self) -> Result<Expr, Refusal> {
        if self.eat(&Kind::Not) {
            return Ok(Expr::Not(Box::new(self.unary()?)));
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Expr, Refusal> {
        if self.eat(&Kind::Open) {
            let expr = self.or()?;
            self.expect(&Kind::Close, "`)` after the condition")?;
            return Ok(expr);
        }
        if matches!(self.peek_kind(), Some(Kind::Brace)) {
            return Err(Refusal::at(self.peek_line(), "nested blocks are not supported"));
        }
        let line = self.peek_line();
        let left = self.operand()?;
        let op = match self.peek_kind() {
            Some(Kind::Eq) => Some(CompareOp::Eq),
            Some(Kind::Ne) => Some(CompareOp::Ne),
            Some(Kind::Lt) => Some(CompareOp::Lt),
            Some(Kind::Le) => Some(CompareOp::Le),
            Some(Kind::Gt) => Some(CompareOp::Gt),
            Some(Kind::Ge) => Some(CompareOp::Ge),
            Some(Kind::In) => Some(CompareOp::In),
            _ => None,
        };
        let Some(op) = op else {
            return match left {
                Operand::Bool(flag) => Ok(Expr::Bool(flag)),
                Operand::Attribute(name) => Err(Refusal::at(
                    line,
                    format!("`{name}` alone is not true or false; compare it (==, !=, <, <=, >, >=)"),
                )),
                Operand::Text(text) => {
                    Err(Refusal::at(line, format!("the string {text:?} alone is not true or false")))
                }
                Operand::Entity(name) => {
                    Err(Refusal::at(line, format!("`{name}` is an entity; this bridge compares attributes")))
                }
            };
        };
        self.next();
        let right = self.operand()?;
        if let Operand::Entity(name) = &left {
            return Err(Refusal::at(line, format!("`{name}` is an entity; this bridge compares attributes")));
        }
        if let Operand::Entity(name) = &right {
            return Err(Refusal::at(line, format!("`{name}` is an entity; this bridge compares attributes")));
        }
        if op == CompareOp::In {
            return Err(Refusal::at(line, "`in` compares entities; this bridge does not support it, use == instead"));
        }
        Ok(Expr::Compare { left, op, right })
    }

    fn operand(&mut self) -> Result<Operand, Refusal> {
        let line = self.peek_line();
        let Some(Token { kind, .. }) = self.next() else {
            return Err(Refusal::at(line, "a value is missing"));
        };
        match kind {
            Kind::Text(text) => Ok(Operand::Text(text)),
            Kind::Word(word) => match word.as_str() {
                "true" => Ok(Operand::Bool(true)),
                "false" => Ok(Operand::Bool(false)),
                "principal" | "action" | "resource" => Ok(Operand::Entity(word)),
                _ => {
                    let mut name = word;
                    while self.eat(&Kind::Dot) {
                        match self.next() {
                            Some(Token { kind: Kind::Word(field), .. }) => {
                                name.push('.');
                                name.push_str(&field);
                            }
                            _ => return Err(Refusal::at(line, "expected a field name after `.`")),
                        }
                    }
                    if matches!(self.peek_kind(), Some(Kind::Colon)) {
                        return Err(Refusal::at(
                            line,
                            "`::` entity references are not supported; compare an attribute",
                        ));
                    }
                    if matches!(self.peek_kind(), Some(Kind::Open)) {
                        return Err(Refusal::at(line, format!("the function `{name}` is not supported")));
                    }
                    if !super::variables::VARIABLES.iter().any(|(known, _)| *known == name.as_str()) {
                        return Err(Refusal::at(line, format!("unknown attribute `{name}`")));
                    }
                    Ok(Operand::Attribute(name))
                }
            },
            Kind::Bracket => Err(Refusal::at(line, "set literals are not supported")),
            Kind::Brace => Err(Refusal::at(line, "nested blocks are not supported")),
            Kind::Question => Err(Refusal::at(line, "templates (`?principal`) are not supported")),
            Kind::Colon => Err(Refusal::at(line, "`::` entity references are not supported")),
            _ => Err(Refusal::at(line, "expected an attribute or a string")),
        }
    }
}

fn cel(expr: &Expr) -> String {
    match expr {
        Expr::Bool(flag) => flag.to_string(),
        Expr::Compare { left, op, right } => format!("{} {} {}", operand(left), op.as_str(), operand(right)),
        Expr::And(left, right) => format!("({}) && ({})", cel(left), cel(right)),
        Expr::Or(left, right) => format!("({}) || ({})", cel(left), cel(right)),
        Expr::Not(inner) => format!("!({})", cel(inner)),
    }
}

fn operand(value: &Operand) -> String {
    match value {
        Operand::Attribute(name) => name.clone(),
        Operand::Text(text) => quote(text),
        Operand::Bool(flag) => flag.to_string(),
        // A specific entity is refused while parsing, so it never reaches a translation.
        Operand::Entity(name) => name.clone(),
    }
}

/// A CEL string literal for `text`: the same escapes Cedar wrote, re-quoted.
fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests;
