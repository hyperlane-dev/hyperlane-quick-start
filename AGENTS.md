# AGENTS.md — hyperlane-quick-start Architecture & Standards

Mandatory architectural, formatting, coverage, verification, and documentation rules for `hyperlane-quick-start`.

---

## 1. Project Architecture

`hyperlane-quick-start` is a Rust 2024 Cargo workspace (`Cargo.toml`, resolver `3`) providing a layered starter HTTP service built on `hyperlane`, `sea-orm`, `redis`, and Tokio, shipped with static musl release builds and Docker Compose orchestration (`compose.yaml`).

- **Root-Cause Redesign Over Patchwork**: Fix architectural, lifecycle, middleware, and infrastructure flaws at their source layer rather than adding workarounds downstream.

| Layer          | Path           | Architectural Responsibility                                                                 |
| :------------- | :------------- | :------------------------------------------------------------------------------------------- |
| Executable     | `src/`         | Binary entry point orchestrating environment, logger, runtime, database, process, and server |
| Resources      | `resources/`   | Environment templates, Dockerfiles, Compose manifests, SQL scripts, and static templates     |
| Configuration  | `config/`      | Static application and framework constants with zero database or HTTP business logic         |
| Infrastructure | `plugin/`      | Runtime infrastructure adapters (database, env, logger, process, shutdown) without routes    |
| Application    | `application/` | HTTP controllers, middleware, views, exceptions, models, services, repositories, and helpers |
| Bootstrap      | `bootstrap/`   | Startup orchestration wiring application hooks, configuration, runtime, and server lifecycle |

---

## 2. Core Engineering Standards

### 2.1 Layering, Wire Contracts & Release Hygiene

- **Acyclic Layering**: Keep dependencies strictly one-way (`resources/` -> `config/` -> `plugin/` -> `application/` -> `bootstrap/` -> `src/`); keep `config/` static-only and `plugin/` route-agnostic.
- **Hyperlane Lifecycle Contracts**: Register routes, middleware, and exception hooks via Hyperlane attributes, wire graceful shutdown before awaiting server exit, and preserve low-memory static musl release builds (`lto = "off"`).
- **Clean Repository Hygiene**: Never commit secrets, credentials, or runtime outputs (`data/`, `dist/`, `target/`, `*.log`, `*.pid`).

### 2.2 Quality, Coverage & Hygiene Standards

- **Rust & Testing Standards**: Follow `~/.agents/skills/rust-standards` and `~/.agents/skills/unit-testing-standards` without exception; keep unit tests under each crate's `tests/` directory and reclaim all test listeners and temporary resources.
- **Coverage Gate & Lowercase CI**: Enforce full and incremental line and branch coverage (`78%`/`58%` full, `90%`/`70%` incremental via `crate-cli` installed uncached with `cargo install --force crate-cli`) in CI and `.githooks/pre-commit`, keep `crate fmt` / `hyperlane fmt` / `cargo fmt` double-run idempotent, and keep all GitHub Actions workflow, job, and step names lowercase.
- **Pure English & Hook Parity**: Keep code, docs, commits, and PR text pure English per `~/.agents/skills/git-standards`, and never bypass `.githooks/`.

---

## 3. Governance, Skills & Verification

Keep human-facing `README.md` files strictly free of AI/agent governance per `~/.agents/skills/agents-standards`, and apply required global skills under `~/.agents/skills/`:

| Skill                    | Directory                                 | Domain                                                          |
| :----------------------- | :---------------------------------------- | :-------------------------------------------------------------- |
| `hyperlane`              | `~/.agents/skills/hyperlane`              | Hyperlane server, hook, middleware, and formatting contracts    |
| `agents-standards`       | `~/.agents/skills/agents-standards`       | `AGENTS.md`, global skill, and `README.md` governance standards |
| `rust-standards`         | `~/.agents/skills/rust-standards`         | Mandatory Rust module layout, typing, linting, and safety gates |
| `unit-testing-standards` | `~/.agents/skills/unit-testing-standards` | Test-first delivery and evidence-based correctness gates        |
| `git-standards`          | `~/.agents/skills/git-standards`          | Pure-English commits, hooks, PR lifecycle, and merge gates      |

### Mandatory Pre-Merge Gate Sequence

1. **README & Benchmark Freshness**: Before every commit, update all root and sub-package `README.md` code examples to the latest syntax, keep content current, and re-run release benchmarks to refresh any published performance figures.
2. **Formatting**: Run `crate fmt` and `hyperlane fmt` twice, then pass `crate fmt --check`, `hyperlane fmt --check`, and `cargo fmt --all -- --check`.
3. **Static Analysis, Tests & Coverage**: Pass `cargo clippy --workspace --all-features --all-targets -- -D warnings`, `cargo test --workspace --all-features`, `cargo check --release --workspace --all-features`, `crate coverage --profile coverage --line-threshold 78 --branch-threshold 58 --inc-line-threshold 90 --inc-branch-threshold 70 --base-ref origin/master --show-missed`, plus `~/.agents/skills/rust-standards` and `~/.agents/skills/unit-testing-standards` gates.
4. **Version Bump & PR Delivery**: Bump root `[package].version`, `[workspace.dependencies]` pins, and member `Cargo.toml` versions together, validate Compose/Docker changes when touched, and deliver via PR per `~/.agents/skills/git-standards`.
