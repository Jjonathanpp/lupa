# Verification Report — lupa (2026-12-15)

## Scope

Local verification of the working tree on branch `fix/explain-prompt-task` (parent `870758a`, 5 commits ahead of `origin/main` at start). All changes are uncommitted; no push or PR was performed.

## Commands and results

| Phase | Command | Result |
|---|---|---|
| Format | `cargo fmt --all -- --check` | PASS (exit 0) |
| Lint | `cargo clippy --all-targets -- -D warnings` | PASS (exit 0) |
| Tests | `cargo test --all-targets` | PASS (exit 0): 239 passed, 0 failed, 47 test binaries/blocks (including 0 tests in main binary) |
| Diff whitespace | `git diff --check` | PASS (exit 0; only Git LF→CRLF warnings) |
| Secret scan | `Select-String` for `sk-[A-Za-z0-9]` over `src/*.rs` and `src/web/*.rs` | PASS: only synthetic fixtures in `src/redaction.rs` (`sk-test-123`, `sk-live-SECRETVALUE`) |

## Targeted contract suites

- `tests/web_contract.rs`: 26 passed, 0 failed
- `tests/web_pages_contract.rs`: 7 passed, 0 failed
- `tests/web_view_contract.rs`: 6 passed, 0 failed
- `tests/cli_export_history_contract.rs`: 4 passed, 0 failed
- Library tests (`--lib`): 52 passed, 0 failed

## What is covered

- Multipage local web without JavaScript: `GET /`, `GET /historial`, `GET /resumen`, `GET /explicar`, `POST /explicar`, strict CSP with `form-action 'self'`, self-contained HTML constraints, Host allowlist, method/route/body-limit errors.
- History renders ledger entries newest-first and redacted; summary builds deterministic Markdown and records `export` only for valid refs; explain preview shows redacted dossier with token/fingerprint, requires explicit consent and rejects stale/tampered submissions without cache/network/ledger side effects.
- CLI `export` prints PR Markdown and records a redacted `export` ledger entry; invalid refs fail with code 2 and no ledger file; `history` lists newest-first, handles empty ledger without creating the file; `--explain --yes` records `explain`.

## Not performed / open items

- Numeric coverage (`cargo llvm-cov`): NOT RUN — tool not installed; 80% threshold not claimed.
- Dependency audit (`cargo audit`): NOT RUN — tool not installed.
- Pull request (`gh`): NOT RUN — tool not installed.
- S-020 remains `Pendiente`.
- TUI with ratatui remains unimplemented/documented as pending.
- Target acceptance: NOT APPLICABLE for local-only verification; no deployment or external environment was touched.

## Security notes

- No hardcoded real secrets found; the only matches are synthetic redaction test fixtures.
- IA remains loopback-only via FreeLLMAPI `127.0.0.1:31415`, strict citation validation is applied on read, consent is mandatory, dossier is redacted/budgeted, cache/ledger stay outside the repo, and the model never writes, commits, or pushes.
- Changes remain uncommitted pending user decision; do not push without explicit authorization.
