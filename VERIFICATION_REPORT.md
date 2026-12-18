# Verification Report — lupa (2026-12-18)

## Scope

Local verification of the work merged to `main` via PRs #1 (layered architecture, embedded React/Vite SPA, TUI tests, CI/CD and docs), #2 (Node 24 GitHub Actions and run record), and #3 (ratatui 0.30 / crossterm 0.29 dependency upgrade). Base before this work: `870758a` (`origin/main`).

## Commands and results

| Phase | Command | Result |
|---|---|---|
| Format | `cargo fmt --all -- --check` | PASS (exit 0) |
| Lint (Rust) | `cargo clippy --all-targets -- -D warnings` | PASS (exit 0) |
| Tests (Rust) | `cargo test --all-targets` | PASS (exit 0): **252 passed, 0 failed** across 47 test blocks (61 library tests) |
| Coverage | `cargo llvm-cov --all-targets --summary-only --fail-under-lines 80` | PASS: **87.46 % lines** (6316 lines, 792 missed), 89.40 % functions (613, 65 missed), 86.43 % regions; 80 % gate satisfied |
| Dependency audit | `cargo audit` | PASS (exit 0): **0 warnings, 0 vulnerabilities** |
| Frontend lint | `npm run lint` | PASS (exit 0) |
| Frontend typecheck | `npm run typecheck` | PASS (exit 0) |
| Frontend tests | `npm run test` | PASS: 5 test files, **13 passed**, 0 failed (Vitest + Testing Library + jsdom) |
| Frontend build | `npm run build` | PASS (exit 0): Vite 8.4.4 emits SPA into `src/interfaces/web/static` |
| Frontend audit | `npm audit --audit-level=high` | PASS: 0 vulnerabilities |
| Diff whitespace | `git diff --check` | PASS (exit 0; only Git LF/CRLF notices) |
| Secret scan | Regex scan over `src`, `tests`, `frontend`, `docs`, `README.md` for `sk-…`, `ghp_…`, `AKIA…`, private-key blocks | PASS: only synthetic redaction fixtures in tests/docs, no real credentials |

### Dependency upgrade (PR #3)

- `ratatui` 0.28.1 → **0.30.2**, `crossterm` 0.28 → **0.29**. The TUI compiled and all tests passed without code changes.
- Transitive `lru` moved from 0.12.5 to **0.18.5** and `paste` is no longer in the dependency graph.
- Before the upgrade `cargo audit` exited 0 with 3 allowed warnings (`paste` unmaintained, two `unsound` advisories on `lru 0.12.5`) and GitHub Dependabot reported one low alert (RUSTSEC-2026-0002). After the upgrade `cargo audit` is completely clean and the alert is resolved.
- Earlier in the branch, `serde`/`serde_core`/`serde_derive` were updated from yanked 1.0.229 to 1.0.230 and `serde_json` to 1.0.157; unused `clap` was removed.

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
- CI workflow `.github/workflows/ci.yml`: backend on `windows-latest` (fmt, clippy, tests, coverage >= 80 %, audit) and frontend on `ubuntu-latest` (`npm ci`, lint, typecheck, test, build, npm audit) on PRs to `main` and pushes to `main`, using `actions/checkout@v7` and `actions/setup-node@v7` (Node 24 runtime).

## GitHub CI results

- **PR #1** (layered architecture, SPA, TUI, CI/CD, docs) merged to `main` as `4921bc15e5985b01bae36b29f3282ed1ce3eb536` on 2026-12-18.
  - First run `50364598122` failed Clippy on Rust stable 1.100.0 (`useless_borrows_in_formatting` in `src/interfaces/tui/panels.rs`); fixed in `94215d1`.
  - Passing PR CI: [run 50365003360](https://github.com/Jjonathanpp/lupa/actions/runs/50365003360) — Backend PASS (3m22s), Frontend PASS (19s).
  - Push to `main`: [run 50365675619](https://github.com/Jjonathanpp/lupa/actions/runs/50365675619) — success.
- **PR #2** (Node 24 actions, verification report) merged as `9112c12` (commit `4f72bf9`).
  - PR CI: [run 50366530535](https://github.com/Jjonathanpp/lupa/actions/runs/50366530535) — success (Backend 3m50s, Frontend 17s).
  - Push to `main`: [run 50367308254](https://github.com/Jjonathanpp/lupa/actions/runs/50367308254) — success.
- **PR #3** (ratatui 0.30.2 / crossterm 0.29): PR CI [run 50368224870](https://github.com/Jjonathanpp/lupa/actions/runs/50368224870) — success (Backend 4m17s, Frontend 25s); local fmt, clippy, tests, coverage and audit also green.

## Not performed / open items

- Deployment/target environment verification: NOT APPLICABLE for this local-first tool; no deployment or external environment was touched.
- Coverage gaps: `src/interfaces/tui/events.rs` (0 %), `src/interfaces/tui/mod.rs` (0 %), `src/main.rs` (66.67 %), `src/interfaces/web/config.rs` (68.66 %), `src/interfaces/web/api.rs` (73.49 %), `src/infrastructure/facts/license.rs` (50 %). The 80 % gate is measured over `--all-targets`, so in-file tests count toward total lines.
- Known accepted debt: local TOCTOU window, snapshot helpers swallowing read errors, non-exhaustive stopword heuristic, and TUI/server tests added as characterization tests (not original RED/GREEN pairs).

## Security notes

- IA remains loopback-only via FreeLLMAPI `127.0.0.1:31415`; API key only from `LUPA_FREELLMAPI_KEY`; dossier redacted and budgeted; explicit consent required; model never writes, commits or pushes.
- No hardcoded real secrets found; test fixtures use synthetic `sk-…` values.
- Cached Radar and explanation entries reject links/junctions and are written atomically; ledger and cache stay outside the analyzed repo.
