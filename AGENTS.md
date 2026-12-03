# AGENTS.md — PaperForge guidance for AI agents

- Language: Rust 2021, workspace layout; the CLI binary is `forge` (in forge-core).
- Strict mode is the DEFAULT: errors must be deterministic, one line, and end with
  `| fix: <suggestion>` so an LLM can self-correct in one retry.
- Never add heavy runtime dependencies (no poppler, no chrome, no JVM). Pure Rust only.
- Every new Doc-Pipe operation needs: a unit test, a strict-mode error test, and an
  example line in SKILL.md.
- MCP schema budget: under 800 o200k tokens, 4 tools max (load, eval, convert, inspect).
- Benchmarks in tests/labs use real measurements; never invent numbers for the README.
