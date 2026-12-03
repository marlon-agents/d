//! Spreadsheet kernel. Scope rule: ~20 formula functions (SUM, AVERAGE, IF...)
//! covering 95% of real cases; clear strict-mode error for the rest.

pub fn version_marker() -> &'static str { "forge-sheet 0.1 (skeleton)" }
