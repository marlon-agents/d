# Design notes

- Doc-Pipe is single-pass, side-effect-free per stage; strict-mode errors are
  the contract with LLMs (one line + fix suggestion).
- PDF parsing strategy decision happens after the Fase 0 spike: lopdf-based
  custom extraction vs pdfium-render bindings. Bias to pure Rust (no bindings)
  for the WASM story.
- XLSX: calamine for reads, raw XML via zip for writes; formulas limited to a
  curated ~20-function set, everything else gets a strict error.
