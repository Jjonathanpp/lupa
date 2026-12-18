# Verification Report — lupa (2026-12-18)

## Scope

Local verification of branch `chore/web-embed-ci-hardening` before opening the PR to `main` (base `origin/main` at `870758a`). Scope includes the layered backend refactor, feature-based React/Vite SPA embedded in the binary, TUI characterization tests, in-process API/server tests, portable test fixtures, CI workflow and documentation.

## Commands and results

| Phase | Command | Result |
|---|---|---|
| Format | `cargo fmt --all -- --check` | PASS (exit 0) |
| Lint (Rust) | `cargo clippy --all-targets -- -D warnings` | PASS (exit 0) |
| Tests (Rust) | `cargo test --all-targets` | PASS (exit 0): **252 passed, 0 failed** across 47 test binaries/blocks (61 library tests) |
| Coverage | `cargo llvm-cov --all-targets --summary-only` | PASS: **87.46 % lines** (6317 lines, 792 missed), 89.40 % functions (613, 65 missed), 86.43 % regions; threshold 80 % satisfied |
| Dependency audit | `cargo audit` | PASS (exit 0): 3 allowed warnings, 0 vulnerabilities |
| Frontend lint | `npm run lint` | PASS (exit 0) |
| Frontend typecheck | `npm run typecheck` | PASS (exit 0) |
| Frontend tests | `npm run test` | PASS: 5 test files, **13 passed**, 0 failed (Vitest + Testing Library + jsdom) |
| Frontend build | `npm run build` | PASS (exit 0): Vite 8.4.4 emits SPA into `src/interfaces/web/static` |
| Frontend audit | `npm audit --audit-level=high` | PASS: 0 vulnerabilities |
| Diff whitespace | `git diff --check` | PASS (exit 0; only Git LF/CRLF notices) |
| Secret scan | Regex scan over `src`, `tests`, `frontend`, `docs`, `README.md` for `sk-…`, `ghp_…`, `AKIA…`, private-key blocks | PASS: only synthetic redaction fixtures in tests/docs, no real credentials |

### Backend audit warnings (accepted, transitive)

- `paste 1.0.15` — unmaintained (RUSTSEC-2024-0436), dependency of `ratatui 0.28.1`.
- `lru 0.12.5` — unsound `IterMut` (RUSTSEC-2026-0002) and panic-safety in `LruCache::pop()` (RUSTSEC-2026-0253), dependency of `ratatui 0.28.1`.
- No vulnerability advisories. `serde`, `serde_core` and `serde_derive` were updated from yanked 1.0.229 to 1.0.230; `serde_json` is 1.0.157.

## Targeted contract suites

- `tests/web_contract.rs`: 27 passed, 0 failed
- `tests/web_pages_contract.rs`: 7 passed, 0 failed
- `tests/web_view_contract.rs`: 6 passed, 0 failed
- `tests/cli_export_history_contract.rs`: 4 passed, 0 failed
- `tests/readme_contract.rs`: 1 passed, 0 failed
- `cargo test --lib`: 61 passed, 0 failed (includes 5 TUI tests in `src/interfaces/tui/app.rs` and 2 in-process server tests in `src/interfaces/web/server.rs`)

## What is covered

- Layered backend (`domain`, `application`, `infrastructure`, `interfaces`) with compatibility re-exports; no behavior regression in existing contracts.
- Embedded React SPA: strict CSP, local fonts, History API routing, JSON API (`/api/health`, `/api/radar`, `/api/history`, `/api/explain` GET/POST, `/api/summary`), secure headers, Host allowlist, body/header limits and error status codes (400/403/404/405/409/413/415/431).
- Anti-forgery consent flow for `POST /api/explain`: `consent=yes`, preview token and fingerprint must match; stale state returns 409 before cache, network or ledger effects.
- TUI flows: menu navigation [1]..[9], help/settings, quit keys, refresh, ref editing, compare/diff/checks/export/history, explain preview/cancel, consent denial without model call, and error rendering.
- CLI export/history, ledger redaction and deterministic PR summary; cache/ledger outside repo; strict citation validation turning unsupported claims into `no lo sé`.
- CI workflow `.github/workflows/ci.yml`: backend on `windows-latest` (fmt, clippy, tests, coverage >= 80 %, audit) and frontend on `ubuntu-latest` (npm ci, lint, typecheck, test, build, npm audit) on PRs to `main` and pushes to `main`.

## Not performed / open items

- GitHub Actions run for the PR: NOT YET EXECUTED at the time of this local report; it is triggered by opening the PR and must pass before merge.
- Target acceptance: NOT APPLICABLE for local-only verification; no deployment or external environment was touched.
- Coverage gaps: `src/interfaces/tui/events.rs` (0 %), `src/interfaces/tui/mod.rs` (0 %), `src/main.rs` (66.67 %), `src/interfaces/web/config.rs` (68.66 %), `src/interfaces/web/api.rs` (73.49 %), `src/infrastructure/facts/license.rs` (50 %). The 80 % gate is measured over `--all-targets`, so in-file tests count toward total lines.
- Audit warnings from transitive `ratatui 0.28` dependencies remain open; no fixed upgrade was applied to avoid an unrelated major upgrade.
- Known accepted debt: local TOCTOU window, snapshot helpers swallowing read errors, non-exhaustive stopword heuristic, and TUI/server tests added as characterization tests (not original RED/GREEN pairs).

## Security notes

- IA remains loopback-only via FreeLLMAPI `127.0.0.1:31415`; API key only from `LUPA_FREELLMAPI_KEY`; dossier redacted and budgeted; explicit consent required; model never writes, commits or pushes.
- No hardcoded real secrets found; test fixtures use synthetic `sk-…` values.
- Cached Radar and explanation entries reject links/junctions and are written atomically; ledger and cache stay outside the analyzed repo.
