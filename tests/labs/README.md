# Benchmark labs (Fase 0 + Fase 5)

10 labs x 12 LLMs. Each lab: same task via Python baseline (pdfplumber/openpyxl)
vs PaperForge. Measure: completion tokens, wall time, pass/fail.

## Labs
1. Extract all text from a 20-page PDF to markdown
2. Extract a lattice table from a bank statement PDF to CSV
3. Extract a stream (borderless) table to CSV
4. Extract text from page ranges only
5. Fill a PDF form (AcroForm) programmatically
6. Generate a clean A4 PDF report from markdown
7. Read an xlsx with dates/styles into CSV
8. Write an xlsx with formulas (SUM, AVERAGE) and styling
9. Convert pdf -> xlsx table round-trip
10. Detect and report document structure (pages, tables, forms) via inspect

## Baseline script (Fase 0)
baseline.py measures Python stack timing/token usage; run before any README claim.
