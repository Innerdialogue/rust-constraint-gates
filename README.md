# rust-constraint-gates

[![CI](https://github.com/Innerdialogue/rust-constraint-gates/actions/workflows/ci.yml/badge.svg)](https://github.com/Innerdialogue/rust-constraint-gates/actions/workflows/ci.yml)

A portable AI agent skill (`SKILL.md`) for turning prose rules, team conventions, and recurring Rust review findings into **machine-enforced gates**. It inventories the rules and the checks a crate or workspace already has, then picks the strongest enforcement that can express each rule: type-system invariants (validated newtypes, typestates, sealed traits, private fields, `#[must_use]`, `#[non_exhaustive]`), compiler and Clippy lints in `[lints]` tables, crate and feature boundaries, and executable architecture tests in `tests/`. It ratchets new gates onto existing code without breaking the build, proves each gate fails on a deliberate violation and passes on clean code, and reports every gate as `Passed`, `Failed`, or `Not run`.

## When to use this skill

Use this skill when a rule should be enforced by tools rather than by memory, for example:

- **Recurring review comments:** the same finding keeps coming back ("please don't `unwrap` here", "this should be a newtype") and nothing checks it.
- **Rules that live only in prose:** a convention in `CONTRIBUTING.md`, `AGENTS.md`, a style guide, or review history that no command enforces.
- **Eroding boundaries:** a growing workspace where crate or module boundaries (`domain` must not depend on `http`) are starting to slip.
- **Invalid states:** rules about valid values or legal sequences of operations that can be made unrepresentable with private-field newtypes, typestates, or sealed traits.
- **Unattended agent work:** before handing a crate to autonomous agent work, so the quality bar is enforced mechanically.
- **Weakened gates:** diffs that lower a lint level, add unexplained `#[allow]` attributes, or delete, `#[ignore]`, or loosen an architecture test.

It is not for fixing a specific bug (`rust-systematic-debugging`), restructuring modules (`rust-codebase-architecture`), tidying code without changing what is enforced (`rust-code-simplification`), or proving that one change is done (`rust-verification-before-completion`); this skill creates the gates that verification skill runs.

## What's inside

| Path | Purpose |
| --- | --- |
| [`SKILL.md`](SKILL.md) | Core agent workflow: inventory rules and existing gates, choose the enforcement rung and command, design type-system gates, ratchet onto existing code, prove each gate fails on a violation, and record and wire the gates |
| [`references/rust-gate-catalog.md`](references/rust-gate-catalog.md) | Compiler, lint, rustdoc, boundary, and optional ecosystem gates (`cargo-deny`, `cargo-semver-checks`, `cargo msrv`, `cargo hack`) with the command for each |
| [`references/type-system-gates.md`](references/type-system-gates.md) | Newtypes, typestates, sealed traits, `#[must_use]`, `#[non_exhaustive]`, and the semver impact of changing public types |
| [`references/architecture-tests.md`](references/architecture-tests.md) | Executable invariant tests in `tests/` and how to keep them high-signal |
| [`references/ratchet-and-rollout.md`](references/ratchet-and-rollout.md) | Adopting gates on existing code without breaking the build, and avoiding noisy gates |
| [`fixtures/verify.sh`](fixtures/verify.sh) | Verification runner for the pass/fail fixture crate pairs, including parity, expected-fail checks, Clippy, and rustfmt checks |
| [`fixtures/README.md`](fixtures/README.md) | Individual fixture crates and the gate each pass/fail pair proves |
| [`.github/workflows/ci.yml`](.github/workflows/ci.yml) | Read-only CI (`contents: read`) validating `SKILL.md` frontmatter and running `fixtures/verify.sh` |

## Quick install

Clone or copy this repository as `rust-constraint-gates` into your coding agent's skills directory (keeping `SKILL.md`, `references/`, and `fixtures/` together):

```sh
# Generic / shared agents directory
git clone https://github.com/Innerdialogue/rust-constraint-gates.git .agents/skills/rust-constraint-gates

# Claude Code
git clone https://github.com/Innerdialogue/rust-constraint-gates.git .claude/skills/rust-constraint-gates

# Cursor
git clone https://github.com/Innerdialogue/rust-constraint-gates.git .cursor/skills/rust-constraint-gates
```

Or point your agent directly at [`SKILL.md`](SKILL.md) before it adds or changes enforcement gates in a Rust project.

## Repository layout

```
rust-constraint-gates/
├── SKILL.md                                # the skill instructions
├── references/
│   ├── rust-gate-catalog.md
│   ├── type-system-gates.md
│   ├── architecture-tests.md
│   └── ratchet-and-rollout.md
├── fixtures/                               # pass/fail Cargo crates
│   ├── README.md
│   ├── verify.sh
│   ├── a-lint-gate/                        # pass/ and fail/
│   ├── b-type-gate/                        # pass/ and fail/
│   └── c-architecture-test-gate/           # pass/ and fail/
├── .github/
│   └── workflows/
│       └── ci.yml                          # read-only CI: metadata check + fixtures/verify.sh
├── README.md
├── LICENSE
└── .gitignore
```

## Prerequisites

- `cargo` and `rustdoc` (both ship with a standard Rust toolchain), needed to run the gates and the fixture crates.
- A POSIX shell (`sh`) to run the fixture verification script.
- Code that the user has authorised the agent to execute. When execution is not authorised, the skill reports the relevant gate commands as `Not run`.

Optional tools:

- `cargo-clippy` (`clippy`), for Clippy lint gates (`cargo clippy --all-targets -- -D warnings`).
- `rustfmt` (`cargo fmt`), for formatting checks (`cargo fmt --check`).
- `cargo-deny`, `cargo-semver-checks`, `cargo msrv`, and `cargo hack`, for optional dependency, API, MSRV, and feature-matrix gates.

The fixtures were tested with `rustc 1.85.1` / `cargo 1.85.1` / `rustdoc 1.85.1`. `[lints]` tables need Cargo 1.74 or newer.

## Running the fixture tests

From the repository root:

```sh
sh fixtures/verify.sh
```

The script gives each crate its own target directory inside a private `mktemp -d` root, so an inherited or shared `CARGO_TARGET_DIR` is never used, modified, or cleaned, and it removes that temporary root afterwards. It allows zero compiler warnings on the checks that are expected to pass.

Each fixture is a pass/fail pair of zero-dependency crates (edition 2021) with distinct `[package]` names. The script first checks parity: identical lint manifests in pair A (apart from the package name), a byte-for-byte identical `src/lib.rs` in pair B, and the same architecture test in pair C (apart from the crate name it imports).

- **A, `a-lint-gate`:** both crates set `unsafe_code = "forbid"`, `missing_docs = "deny"`, and `unused_must_use = "deny"` in `[lints.rust]`. `lint_gate_pass` must pass `cargo test` and `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`. `lint_gate_fail` adds an `unsafe` block, a public function without a doc comment, and a discarded `#[must_use]` result, so `cargo check --all-targets` must fail (exit 101) with ``usage of an `unsafe` block``, `missing documentation for a function`, and ``unused return value of `Buffer::<'a>::len` that must be used``.
- **B, `b-type-gate`:** both crates share the same library: a validated newtype `Port` with a private field, a typestate `Order<S>` with private fields, and a sealed trait `ShippingPolicy`. `type_gate_pass` exercises the public API from `tests/contract.rs` and must pass `cargo test` and `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`. `type_gate_fail` holds three downstream integration tests that try to bypass the gates, so `cargo test --no-run` must fail (exit 101) with `E0423` (private tuple-struct field), `E0451` (private field), and `E0277` (sealed supertrait not implemented).
- **C, `c-architecture-test-gate`:** both crates run the same executable architecture test, `tests/architecture.rs`, which bans panicking shortcuts (`.unwrap()`, `.expect(`, `panic!(`, `todo!(`, `unimplemented!(`, `unreachable!(`) and `dbg!(` in production `src/` code. `arch_gate_pass` must pass `cargo test`. `arch_gate_fail` adds a production helper that calls `.expect(`, so `cargo check --all-targets` must still succeed cleanly (the code is valid Rust) while `cargo test` must fail (exit 101) with `architecture gate violated: panicking shortcut in production code` and ``banned `.expect(` ``.

The script treats each `fail/` fixture's failure as an **expected fail** and only succeeds when the command exits non-zero and the output contains every expected diagnostic or assertion string, so a failure for a different reason is still reported as a problem.

When `cargo clippy` is installed, the script runs `cargo clippy --all-targets -- -D warnings` on the three `pass/` crates. The `fail/` crates are deliberately flawed examples of gate violations, so they are not held to the lint gate. When `cargo fmt` is installed, it runs `cargo fmt --check` on all six crates. If either tool is missing, the script prints `SKIP` for those checks.

Running `cargo` in the fixtures generates `Cargo.lock` files. `verify.sh` records any lockfiles that already existed, removes only newly created ones when it exits or is interrupted, and restores any pre-existing `Cargo.lock` byte-for-byte if Cargo rewrote it. `**/Cargo.lock` is also listed in `.gitignore`.

Individual fixtures are described in [`fixtures/README.md`](fixtures/README.md).

## Continuous integration

[`.github/workflows/ci.yml`](.github/workflows/ci.yml) runs on pushes and pull requests to `main` with read-only repository permissions (`contents: read`). It checks that `SKILL.md` has valid frontmatter with non-empty `name` and `description` fields, prints the Rust toolchain, rustdoc, Clippy, and rustfmt versions, runs `sh fixtures/verify.sh`, and confirms that no `Cargo.lock` or `target/` directory is left behind. Because `verify.sh` runs the Clippy and `cargo fmt --check` checks itself whenever those tools are installed, they are covered by that same run on runners that have Clippy and rustfmt.

## Tested Hosts

Cross-host assistant testing: **Not yet tested**.

| Host | Status |
| --- | --- |
| Claude Code | Not yet tested |
| Cursor | Not yet tested |
| Codex | Not yet tested |
| Other `SKILL.md`-compatible agents | Not yet tested |

The fixtures were verified locally with `rustc 1.85.1` / `cargo 1.85.1` / `rustdoc 1.85.1`. `cargo clippy` and `cargo fmt` were not installed locally, so the Clippy and rustfmt checks in `verify.sh` were skipped there. No assistant-level evaluation or A/B benchmark of the skill has been run.

## Attribution

Inspired by [`skills/constraint-driven-development/SKILL.md`](https://github.com/addyosmani/agent-skills/blob/main/skills/constraint-driven-development/SKILL.md) in [addyosmani/agent-skills](https://github.com/addyosmani/agent-skills) (MIT licence, `Copyright (c) 2025 Addy Osmani`). The ideas of a written, mechanically checkable quality bar, ratchets that hold today's baseline, staged placement of checks, and guarding the bar against being weakened come from that skill. All Rust- and Cargo-specific gate guidance, reference documents, and fixtures were written for this repository.

## Licence

[MIT](LICENSE). Copyright (c) 2026 innerdialogue.
