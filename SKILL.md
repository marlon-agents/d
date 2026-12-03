# PaperForge — Doc-Pipe quick reference for LLMs

## Commands

    forge eval [--strict] [--out FILE] < script.pipe   # run a pipeline
    forge inspect FILE                                  # Fase 1.1 (not yet)

## What works today (Fase 1 slice)

- load("file.csv" | "file.tsv" | "file.xlsx" | "file.txt" | "file.md" | "file.pdf") — always first
- extract_tables() — parse delimited text into a table
- to_csv() / to_markdown() / to_json() — export a table

.pdf loads as a [page, text] table (one row per page, via pdf-extract; scanned PDFs have no embedded text).

Not yet: xlsx writes, pdf table detection, named sheet selection.

## Operations

- load("file") — open a document (always first)
- pages("all" | 2 | 3, 5) — select pages/sheets (marker)
- extract_text() — text with layout preserved (text files)
- extract_tables(strategy="lattice" | "stream") — detect tables (delimited files)
- to_csv(header=true) / to_markdown() / to_json() — export

## Examples

    doc = load("report.csv") | to_markdown()
    doc = load("planilha.xlsx") | to_json()
    doc = load("raw.txt") | extract_tables() | to_csv()

## Error format

strict error: <message> (at char N) | fix: <suggestion> — fix and retry once.
