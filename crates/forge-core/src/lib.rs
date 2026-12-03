//! Doc-Pipe language core: lexer, parser, AST and executor.
//!
//! Design rules (see docs/DESIGN.md):
//! - `--strict` is the default: every error is deterministic, short, and
//!   includes position + a suggested fix, so LLMs can self-correct.
//! - Selectors are semantic (`pages("all")`, `header`), never magic indices.

/// A parsed Doc-Pipe pipeline: `load("a.pdf") | pages(2) | to_csv()`.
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

impl std::fmt::Display for PipeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} (at char {}) | fix: {}", self.message, self.position, self.suggestion)
    }
}

/// Parse a single-line pipe expression. Multi-line `load(...) | ...` blocks
/// are joined by the caller before reaching here.
pub fn parse(input: &str) -> Result<Pipeline, PipeError> {
    let input = input.trim();
    if input.is_empty() {
        return Err(PipeError {
            position: 0,
            message: "empty pipeline".into(),
            suggestion: "start with load(\"file.pdf\") or sheet(\"name\")".into(),
        });
    }
    let mut stages = Vec::new();
    for raw in input.split('|') {
        let s = raw.trim();
        if s.is_empty() {
            return Err(PipeError {
                position: raw.as_ptr() as usize - input.as_ptr() as usize,
                message: "empty stage in pipe".into(),
                suggestion: "remove the stray '|' or add an operation after it".into(),
            });
        }
        let (op, args) = match s.split_once('(') {
            Some((op, rest)) => {
                if !rest.ends_with(')') {
                    return Err(PipeError {
                        position: s.find('(').unwrap_or(0),
                        message: "unbalanced parenthesis".into(),
                        suggestion: format!("close with ')': {op}(...)"),
                    });
                }
                (op.trim().to_string(), rest[..rest.len() - 1].split(',').map(|a| a.trim().to_string()).collect())
            }
            None => (s.to_string(), Vec::new()),
        };
        stages.push(Stage { op, args });
    }
    Ok(Pipeline { stages })
}

/// Placeholder executor: prints the plan. Real ops land in Fase 1.
pub fn plan(p: &Pipeline) -> String {
    p.stages.iter().map(|s| s.op.clone()).collect::<Vec<_>>().join(" -> ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_basic_pipe() {
        let p = parse(r#"load("a.pdf") | pages(2) | to_csv(header=true)"#).unwrap();
        assert_eq!(p.stages.len(), 3);
        assert_eq!(p.stages[0].op, "load");
        assert_eq!(plan(&p), "load -> pages -> to_csv");
    }

    #[test]
    fn strict_error_has_fix() {
        let e = parse("load(\"a.pdf\") |").unwrap_err();
        assert!(e.suggestion.contains("remove the stray '|'"));
    }

    #[test]
    fn unbalanced_paren_is_caught() {
        let e = parse("load(\"a.pdf\"").unwrap_err();
        assert!(e.message.contains("unbalanced"));
    }
}
