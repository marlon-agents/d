//! PDF kernel (Fase 2 spike: per-page text extraction via pdf-extract).
//! Scope rule: pure Rust, zero external runtimes (no poppler, no pdfium, no chrome).
//!
//! Table detection (lattice/stream) and PDF writes land later in Fase 2.

/// Error in the same strict contract as forge-core/forge-sheet: one line + fix suggestion.
#[derive(Debug, Clone)]
pub struct PdfError {
    pub message: String,
    pub suggestion: String,
}

impl std::fmt::Display for PdfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} | fix: {}", self.message, self.suggestion)
    }
}

impl std::error::Error for PdfError {}

/// Extract the text of each page of a .pdf file, in page order.
///
/// Scanned PDFs (images without an embedded text layer) return empty strings,
/// because there is no text to extract; OCR is explicitly out of scope here.
pub fn read_pdf_pages(path: &str) -> Result<Vec<String>, PdfError> {
    pdf_extract::extract_text_by_pages(path).map_err(|e| PdfError {
        message: format!("cannot read pdf: {e}"),
        suggestion: "check the path and that the file is a valid, text-based .pdf \
                     (scanned images carry no embedded text)"
            .into(),
    })
}

/// Extract the whole text of a .pdf file, pages joined by a blank line.
pub fn read_pdf_text(path: &str) -> Result<String, PdfError> {
    Ok(read_pdf_pages(path)?.join("\n\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> String {
        format!(
            "{}/../../tests/fixtures/minimal.pdf",
            env!("CARGO_MANIFEST_DIR")
        )
    }

    #[test]
    fn extracts_text_from_a_minimal_pdf() {
        let pages = read_pdf_pages(&fixture()).unwrap();
        assert_eq!(pages.len(), 1);
        assert!(
            pages[0].contains("Hello PaperForge Fase 2"),
            "unexpected text: {:?}",
            pages[0]
        );
    }

    #[test]
    fn missing_file_is_a_strict_error_with_fix() {
        let e = read_pdf_pages("/tmp/forge-no-such-file.pdf").unwrap_err();
        assert!(e.message.contains("cannot read pdf"));
        assert!(e.suggestion.contains(".pdf"));
        assert_eq!(
            format!("{e}"),
            format!("{} | fix: {}", e.message, e.suggestion)
        );
    }
}
