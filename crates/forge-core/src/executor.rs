//! Doc-Pipe executor: values, file loading, delimited parsing and renderers.

use crate::{parse, unquote, PipeError, Pipeline, KNOWN_OPS};
use std::fmt;

fn err(position: usize, message: impl Into<String>, suggestion: impl Into<String>) -> PipeError {
    PipeError {
        position,
        message: message.into(),
        suggestion: suggestion.into(),
    }
}

// ---------------------------------------------------------------------------
// Values flowing through the pipe
// ---------------------------------------------------------------------------

/// A table: header row + data rows (shared shape with forge-sheet).
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

enum Value {
    Text(String),
    Frame(Frame),
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Text(t) => write!(f, "Text({} bytes)", t.len()),
            Value::Frame(fr) => write!(f, "Frame({} rows)", fr.rows.len()),
        }
    }
}

// ---------------------------------------------------------------------------
// Executor
// ---------------------------------------------------------------------------

/// Execute a Doc-Pipe script and return the rendered output.
///
/// Supported today (Fase 1 slice):
///   load("f.csv|.tsv|.txt|.md") | extract_tables() | to_csv()/to_markdown()/to_json()
///   load("f.xlsx") | to_csv()/to_markdown()/to_json()
/// PDF writes and table detection land in Fase 2 (forge-pdf); reads are in.
pub fn execute(script: &str) -> Result<String, PipeError> {
    let p = parse(script)?;
    let mut value: Option<Value> = None;

    for stage in &p.stages {
        let pos = 0; // stage-level errors; per-char position arrives with the real lexer
        let v = match stage.op.as_str() {
            "load" => {
                let arg = stage
                    .args
                    .first()
                    .ok_or_else(|| err(pos, "load needs a file path", "load(\"file.csv\")"))?;
                let path = unquote(arg);
                load_file(path)?
            }
            "pages" | "sheet" => {
                // Selection markers: accepted and validated, applied per-format
                // (page slicing in Fase 2, named sheets in Fase 1.1).
                value.take().ok_or_else(|| {
                    err(
                        pos,
                        format!("{} used before load", stage.op),
                        "start the pipeline with load(\"file\")",
                    )
                })?
            }
            "extract_text" => match value.take() {
                Some(Value::Text(t)) => Value::Text(t),
                Some(Value::Frame(_)) => {
                    return Err(err(
                        pos,
                        "extract_text on a table",
                        "remove extract_text or load a text file (.txt, .md)",
                    ))
                }
                None => {
                    return Err(err(
                        pos,
                        "extract_text used before load",
                        "start the pipeline with load(\"file\")",
                    ))
                }
            },
            "extract_tables" => match value.take() {
                Some(Value::Text(t)) => Value::Frame(parse_delimited(&t)?),
                Some(Value::Frame(f)) => Value::Frame(f),
                None => {
                    return Err(err(
                        pos,
                        "extract_tables used before load",
                        "start the pipeline with load(\"file\")",
                    ))
                }
            },
            "to_csv" | "to_markdown" | "to_json" => match (value.take(), stage.op.as_str()) {
                (Some(Value::Frame(f)), "to_csv") => Value::Text(render_csv(&f)),
                (Some(Value::Frame(f)), "to_markdown") => Value::Text(render_markdown(&f)),
                (Some(Value::Frame(f)), "to_json") => Value::Text(render_json(&f)),
                (Some(Value::Frame(_f)), _) => unreachable!(),
                (Some(Value::Text(_t)), _) => {
                    return Err(err(
                        pos,
                        format!("{op} needs a table", op = stage.op),
                        "add extract_tables() before the export",
                    ))
                }
                (None, _) => {
                    return Err(err(
                        pos,
                        format!("{op} used before load", op = stage.op),
                        "start the pipeline with load(\"file\")",
                    ))
                }
            },
            other => {
                return Err(err(
                    pos,
                    format!("unknown operation '{other}'"),
                    format!("known operations: {KNOWN_OPS}"),
                ));
            }
        };
        value = Some(v);
    }

    match value {
        Some(Value::Text(t)) => Ok(t),
        Some(Value::Frame(f)) => Ok(render_csv(&f)), // default output is CSV
        None => Err(err(0, "empty pipeline", "start with load(\"file\")")),
    }
}

fn load_file(path: &str) -> Result<Value, PipeError> {
    let lower = path.to_lowercase();
    if lower.ends_with(".xlsx") {
        let f = forge_sheet::read_xlsx_first_sheet(path).map_err(|e| PipeError {
            position: 0,
            message: e.message,
            suggestion: e.suggestion,
        })?;
        return Ok(Value::Frame(Frame {
            header: f.header,
            rows: f.rows,
        }));
    }
    if lower.ends_with(".pdf") {
        let pages = forge_pdf::read_pdf_pages(path).map_err(|e| PipeError {
            position: 0,
            message: e.message,
            suggestion: e.suggestion,
        })?;
        let rows = pages
            .into_iter()
            .enumerate()
            .map(|(i, text)| vec![(i + 1).to_string(), text])
            .collect();
        return Ok(Value::Frame(Frame {
            header: vec!["page".into(), "text".into()],
            rows,
        }));
    }
    let content = std::fs::read_to_string(path).map_err(|e| {
        err(
            0,
            format!("cannot open '{path}': {e}"),
            "check the path and file permissions",
        )
    })?;
    if lower.ends_with(".csv") || lower.ends_with(".tsv") {
        Ok(Value::Frame(parse_delimited(&content)?))
    } else {
        Ok(Value::Text(content))
    }
}

fn parse_delimited(content: &str) -> Result<Frame, PipeError> {
    let delim = if content.lines().next().unwrap_or("").matches('\t').count()
        > content.lines().next().unwrap_or("").matches(',').count()
    {
        '\t'
    } else {
        ','
    };
    let mut rows = Vec::new();
    let mut field = String::new();
    let mut row: Vec<String> = Vec::new();
    let mut in_quotes = false;
    let mut chars = content.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' if in_quotes => {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            }
            '"' => in_quotes = true,
            c if c == delim && !in_quotes => {
                row.push(std::mem::take(&mut field));
            }
            '\n' if !in_quotes => {
                row.push(std::mem::take(&mut field));
                if row.iter().any(|c| !c.is_empty()) {
                    rows.push(std::mem::take(&mut row));
                } else {
                    row.clear();
                }
            }
            '\r' if !in_quotes => {}
            c => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        if row.iter().any(|c| !c.is_empty()) {
            rows.push(row);
        }
    }
    if rows.is_empty() {
        return Err(err(
            0,
            "no non-empty rows found",
            "check the delimiter (comma or tab) and the file content",
        ));
    }
    let mut grid = rows;
    let header = grid.remove(0);
    Ok(Frame { header, rows: grid })
}

fn csv_field(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn render_csv(f: &Frame) -> String {
    let mut out = String::new();
    out.push_str(
        &f.header
            .iter()
            .map(|c| csv_field(c))
            .collect::<Vec<_>>()
            .join(","),
    );
    out.push('\n');
    for row in &f.rows {
        out.push_str(
            &row.iter()
                .map(|c| csv_field(c))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push('\n');
    }
    out
}

fn md_cell(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', " ")
}

fn render_markdown(f: &Frame) -> String {
    let mut out = String::new();
    out.push_str("| ");
    out.push_str(
        &f.header
            .iter()
            .map(|c| md_cell(c))
            .collect::<Vec<_>>()
            .join(" | "),
    );
    out.push_str(" |\n|");
    for _ in &f.header {
        out.push_str(" --- |");
    }
    out.push('\n');
    for row in &f.rows {
        out.push_str("| ");
        out.push_str(
            &row.iter()
                .map(|c| md_cell(c))
                .collect::<Vec<_>>()
                .join(" | "),
        );
        out.push_str(" |\n");
    }
    out
}

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn render_json(f: &Frame) -> String {
    let mut out = String::from("[\n");
    for (i, row) in f.rows.iter().enumerate() {
        out.push_str("  {");
        for (j, col) in f.header.iter().enumerate() {
            if j > 0 {
                out.push_str(", ");
            }
            let cell = row.get(j).map(String::as_str).unwrap_or("");
            out.push_str(&format!(
                "\"{}\": \"{}\"",
                json_escape(col),
                json_escape(cell)
            ));
        }
        out.push('}');
        if i + 1 < f.rows.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("]\n");
    out
}

/// Placeholder plan printer (used by `forge eval` before execution and tests).
#[allow(dead_code)]
pub fn plan(p: &Pipeline) -> String {
    p.stages
        .iter()
        .map(|s| s.op.clone())
        .collect::<Vec<_>>()
        .join(" -> ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_file(name: &str, content: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(name);
        std::fs::write(&p, content).unwrap();
        p
    }

    #[test]
    fn parses_basic_pipe() {
        let p = parse(r#"load("a.csv") | pages(2) | to_csv(header=true)"#).unwrap();
        assert_eq!(p.stages.len(), 3);
        assert_eq!(p.stages[0].op, "load");
        assert_eq!(plan(&p), "load -> pages -> to_csv");
    }

    #[test]
    fn strict_error_has_fix() {
        let e = parse("load(\"a.csv\") |").unwrap_err();
        assert!(e.suggestion.contains("remove the stray '|'"));
    }

    #[test]
    fn unbalanced_paren_is_caught() {
        let e = parse("load(\"a.csv\"").unwrap_err();
        assert!(e.message.contains("unbalanced"));
    }

    #[test]
    fn unknown_op_lists_known_ops() {
        let e = parse("load(\"a.csv\") | frobnicate()").unwrap_err();
        assert!(e.suggestion.contains("to_csv"));
    }

    #[test]
    fn csv_round_trip_with_quotes() {
        let p = tmp_file(
            "forge-csv-quote.csv",
            "name,note\n\"Doe, John\",\"said \"\"hi\"\"\"\n",
        );
        let out = execute(&format!("load(\"{}\") | to_csv()", p.display())).unwrap();
        assert_eq!(out, "name,note\n\"Doe, John\",\"said \"\"hi\"\"\"\n");
    }

    #[test]
    fn to_markdown_renders_table() {
        let p = tmp_file("forge-csv-md.csv", "Item,Qtd\nWidget,2\n");
        let out = execute(&format!("load(\"{}\") | to_markdown()", p.display())).unwrap();
        assert!(out.starts_with("| Item | Qtd |"));
        assert!(out.contains("| --- | --- |"));
        assert!(out.contains("| Widget | 2 |"));
    }

    #[test]
    fn to_json_renders_objects() {
        let p = tmp_file("forge-csv-json.csv", "Item,Qtd\nWidget,2\n");
        let out = execute(&format!("load(\"{}\") | to_json()", p.display())).unwrap();
        assert!(out.contains("\"Item\": \"Widget\""));
        assert!(out.contains("\"Qtd\": \"2\""));
    }

    #[test]
    fn tsv_is_detected() {
        let p = tmp_file("forge-tsv.tsv", "Item\tQtd\nWidget\t2\n");
        let out = execute(&format!("load(\"{}\") | to_csv()", p.display())).unwrap();
        assert_eq!(out, "Item,Qtd\nWidget,2\n");
    }

    #[test]
    fn extract_tables_on_text() {
        let p = tmp_file("forge-raw.csv", "Item,Qtd\nWidget,2\n");
        let out = execute(&format!(
            "load(\"{}\") | extract_tables() | to_csv()",
            p.display()
        ))
        .unwrap();
        assert!(out.contains("Widget"));
    }

    #[test]
    fn pdf_loads_pages_as_a_table() {
        let path = format!(
            "{}/../../tests/fixtures/minimal.pdf",
            env!("CARGO_MANIFEST_DIR")
        );
        let out = execute(&format!("load(\"{path}\") | to_markdown()")).unwrap();
        assert!(out.contains("page"));
        assert!(out.contains("Hello PaperForge Fase 2"));
    }

    #[test]
    fn missing_pdf_is_a_clean_error() {
        let e = execute("load(\"/tmp/forge-no-such.pdf\") | to_csv()").unwrap_err();
        assert!(e.message.contains("cannot read pdf"));
        assert!(e.suggestion.contains(".pdf"));
    }

    #[test]
    fn missing_file_is_a_clean_error() {
        let e = execute("load(\"/tmp/forge-no-such-file.csv\") | to_csv()").unwrap_err();
        assert!(e.message.contains("cannot open"));
        assert!(e.suggestion.contains("permissions"));
    }
}
