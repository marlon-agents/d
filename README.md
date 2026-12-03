# PaperForge

**A compact pure-Rust engine to read, transform and generate PDFs and spreadsheets, built for AI agents — CLI, WASM and MCP server.**

> Status: skeleton (Fase 0). Do not publish comparative benchmark tables until
> the baseline in tests/labs is measured for real.

## Quickstart (after Fase 1)

    forge eval --strict --out tabela.csv <<'EOF'
    doc = load("relatorio.pdf") | pages("all") | extract_tables(strategy="lattice") | to_csv(header=true)
    EOF

## Crates

| Crate | Role |
|---|---|
| forge-core | Doc-Pipe language: lexer, parser, AST, executor |
| forge-pdf | PDF read/write kernel |
| forge-sheet | XLSX/ODS/CSV/TSV kernel |
| forge-mcp | MCP server (4 tools, schema under 800 tokens) |
| forge-server | Opt-in HTTP worker |

## Development

    cargo build --release
    echo 'load("a.pdf") | to_csv()' | cargo run --release --bin forge eval
    cargo test

License: MIT OR Apache-2.0.
