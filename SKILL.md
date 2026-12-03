# PaperForge — Doc-Pipe quick reference for LLMs

## Commands

    forge eval --strict --out FILE < script.pipe   # run a pipeline
    forge inspect FILE.pdf                          # report structure (pages, tables, forms)

## Operations (Fase 1 set)

- load("file.pdf" | "file.xlsx" | "file.csv") — open a document (always first)
- pages("all" | 2 | 3, 5) — select pages/sheets
- extract_text() — text with layout preserved
- extract_tables(strategy="lattice" | "stream") — detect tables
- to_csv(header=true) / to_markdown() / to_json() — export

## Examples

    doc = load("report.pdf") | pages(2, 4) | extract_tables() | to_csv(header=true)
    doc = load("planilha.xlsx") | sheet("Resumo") | to_markdown()

## Error format

strict error: <message> (at char N) | fix: <suggestion> — fix and retry once.
