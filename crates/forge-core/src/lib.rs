//! Doc-Pipe language core: lexer, parser, AST and executor.
//!
//! Design rules (see docs/DESIGN.md):
//! - `--strict` is the default: every error is deterministic, one line, and
//!   ends with `| fix: <suggestion>` so an LLM can self-correct in one retry.
//! - Selectors are semantic (`pages("all")`, `header`), never magic indices.

use std::fmt;

mod executor;
pub use executor::{execute, Frame};

/// A parsed Doc-Pipe pipeline: `load("a.csv") | to_csv()`.
#[derive(Debug, Clone)]
pub struct Pipeline {
    pub stages: Vec<Stage>,
}

#[derive(Debug, Clone)]
pub struct Stage {
    pub op: String,
    pub args: Vec<String>,
}

/// Parse error optimized for LLM consumption: short, deterministic, with fix.
#[derive(Debug, Clone)]
pub struct PipeError {
    pub position: usize,
    pub message: String,
    pub suggestion: String,
}

impl fmt::Display for PipeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (at char {}) | fix: {}",
            self.message, self.position, self.suggestion
        )
    }
}

pub(crate) const KNOWN_OPS: &str =
    "load, pages, sheet, extract_text, extract_tables, to_csv, to_markdown, to_json";

fn err(position: usize, message: impl Into<String>, suggestion: impl Into<String>) -> PipeError {
    PipeError {
        position,
        message: message.into(),
        suggestion: suggestion.into(),
    }
}

/// Parse a single-line pipe expression. Multi-line blocks are joined by the
/// caller before reaching here.
pub fn parse(input: &str) -> Result<Pipeline, PipeError> {
    let input = input.trim();
    if input.is_empty() {
        return Err(err(
            0,
            "empty pipeline",
            "start with load(\"file.csv\") or sheet(\"name\")",
        ));
    }
    let mut stages = Vec::new();
    let mut offset = 0usize;
    for raw in input.split('|') {
        let s = raw.trim();
        if s.is_empty() {
            return Err(err(
                offset,
                "empty stage in pipe",
                "remove the stray '|' or add an operation after it",
            ));
        }
        let (op, args) = match s.split_once('(') {
            Some((op, rest)) => {
                if !rest.ends_with(')') {
                    return Err(err(
                        offset + s.find('(').unwrap_or(0),
                        "unbalanced parenthesis",
                        format!("close with ')': {op}(...)"),
                    ));
                }
                let inner = &rest[..rest.len() - 1];
                (
                    op.trim().to_string(),
                    if inner.trim().is_empty() {
                        Vec::new()
                    } else {
                        split_args(inner)
                    },
                )
            }
            None => (s.to_string(), Vec::new()),
        };
        if !KNOWN_OPS.split(", ").any(|k| k == op) {
            return Err(err(
                offset,
                format!("unknown operation '{op}'"),
                format!("use one of: {KNOWN_OPS}"),
            ));
        }
        stages.push(Stage { op, args });
        offset += raw.len() + 1;
    }
    Ok(Pipeline { stages })
}

/// Split top-level comma-separated args, respecting double quotes.
fn split_args(inner: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in inner.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                cur.push(ch);
            }
            ',' if !in_quotes => {
                args.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        args.push(cur.trim().to_string());
    }
    args
}

/// Strip surrounding quotes from an argument, if present.
pub(crate) fn unquote(arg: &str) -> &str {
    let t = arg.trim();
    if t.len() >= 2
        && ((t.starts_with('"') && t.ends_with('"')) || (t.starts_with('\'') && t.ends_with('\'')))
    {
        &t[1..t.len() - 1]
    } else {
        t
    }
}
