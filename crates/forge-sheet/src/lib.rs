//! Spreadsheet kernel (Fase 0 spike: XLSX reads via calamine).
//! Scope rule: ~20 formula functions (SUM, AVERAGE, IF...) covering 95% of
//! real cases; everything else gets a clear strict-mode error.
//!
//! Writes (styles, formulas) land in Fase 2 via raw XML + zip.

use calamine::{open_workbook, Data, Reader, Xlsx};

/// Error in the same strict contract as forge-core: one line + fix suggestion.
#[derive(Debug, Clone)]
pub struct SheetError {
    pub message: String,
    pub suggestion: String,
}

impl std::fmt::Display for SheetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} | fix: {}", self.message, self.suggestion)
    }
}

/// A table: header row + data rows, ready to feed the Doc-Pipe executor.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// Read the first worksheet of an .xlsx file into a Frame.
///
/// Dates/percent/currency arrive as serial numbers until Fase 1 adds a
/// num-format-aware converter; numbers are printed without trailing zeros.
pub fn read_xlsx_first_sheet(path: &str) -> Result<Frame, SheetError> {
    let mut workbook: Xlsx<_> = open_workbook(path).map_err(|e| SheetError {
        message: format!("cannot open xlsx: {e}"),
        suggestion: "check the path and that the file is a valid .xlsx".into(),
    })?;
    let names = workbook.sheet_names();
    let name = names.first().ok_or(SheetError {
        message: "workbook has no sheets".into(),
        suggestion: "load a workbook that contains at least one sheet".into(),
    })?;
    let range = workbook
        .worksheet_range(name)
        .map_err(|e| SheetError {
            message: format!("cannot read sheet '{name}': {e}"),
            suggestion: "check that the sheet is a plain grid (no external links)".into(),
        })?;
    if range.width() == 0 || range.height() == 0 {
        return Err(SheetError {
            message: format!("sheet '{name}' is empty or unreadable"),
            suggestion: "load a sheet that contains data".into(),
        });
    }

    let mut grid: Vec<Vec<String>> = range
        .rows()
        .map(|row| row.iter().map(cell_to_string).collect::<Vec<String>>())
        .filter(|row: &Vec<String>| row.iter().any(|c| !c.is_empty()))
        .collect();

    if grid.is_empty() {
        return Err(SheetError {
            message: format!("sheet '{name}' has no non-empty rows"),
            suggestion: "load a sheet that contains data".into(),
        });
    }

    let header = grid.remove(0);
    Ok(Frame { header, rows: grid })
}

/// List sheet names (for forge inspect / sheet() selection in Fase 1.1).
pub fn sheet_names(path: &str) -> Result<Vec<String>, SheetError> {
    let workbook: Xlsx<_> = open_workbook(path).map_err(|e| SheetError {
        message: format!("cannot open xlsx: {e}"),
        suggestion: "check the path and that the file is a valid .xlsx".into(),
    })?;
    Ok(workbook.sheet_names().to_vec())
}

fn cell_to_string(c: &Data) -> String {
    match c {
        Data::Empty => String::new(),
        Data::String(s) => s.clone(),
        Data::Int(i) => i.to_string(),
        Data::Float(f) => {
            if f.fract() == 0.0 && f.is_finite() && f.abs() < 1e15 {
                format!("{}", *f as i64)
            } else {
                f.to_string()
            }
        }
        Data::Bool(b) => b.to_string(),
        other => format!("{other:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_is_a_clean_error() {
        let e = read_xlsx_first_sheet("/tmp/definitely-missing-forge-test.xlsx").unwrap_err();
        assert!(e.message.contains("cannot open xlsx"));
        assert!(e.suggestion.contains(".xlsx"));
    }
}
