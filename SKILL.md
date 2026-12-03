# PaperForge â Doc-Pipe quick reference for LLMs

## Commands

    forge eval [--strict] [--out FILE] < script.pipe   # run a pipeline
    forge inspect FILE                                  # Fase 1.1 (not yet)

## What works today (Fase 1 slice)

- load("file.csv" | "file.tsv" | "file.xlsx" | "file.txt" | "file.md") â always first
- extract_tables() â parse delimited text into a table
- to_csv() / to_markdown() / to_json() â export a table
- pages(...) / sheet(...) â accepted markers; applied per-format later (Fase 1.1/2)

Not yet: .pdf (Fase 2), xlsx writes, named sheet selection.

## Operations

- load("file") â open a document (always first)
- pages("all" | 2 | 3, 5) â select pages/sheets (marker)
- extract_text() â text with layout preserved (text files)
- extract_tables(strategy="lattice" | "stream") â detect tables (delimited files)
- to_csv(header=true) / to_markdown() / to_json() â export

## Examples

    doc = load("report.csv") | to_markdown()
    doc = load("planilha.xlsx") | to_json()
    doc = load("raw.txt") | extract_tables() | to_csv()

## Error format

strict error: <message> (at char N) | fix: <suggestion> â fix and retry once.
