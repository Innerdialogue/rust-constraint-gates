# rust-constraint-gates: agent instructions

## Purpose

This repository packages the `rust-constraint-gates` agent skill: it turns prose rules, team conventions, and recurring Rust review findings into machine-enforced gates (type invariants, lints, crate boundaries, architecture tests), ratchets them onto existing code, and proves each gate fails on a violation and passes on clean code.

## Repository layout

```
rust-constraint-gates/
├── SKILL.md                  # the skill instructions (YAML frontmatter + workflow)
├── README.md                 # usage, install, prerequisites, fixture commands, attribution
├── AGENTS.md                 # this file
├── llms.txt                  # machine-readable index of the skill and reference files
├── references/               # supporting guides loaded by SKILL.md
│   ├── rust-gate-catalog.md
│   ├── type-system-gates.md
│   ├── architecture-tests.md
│   └── ratchet-and-rollout.md
├── fixtures/                 # pass/fail Cargo crates
│   ├── README.md             # what each fixture models
│   ├── verify.sh             # verification runner
│   ├── a-lint-gate/                # pass/ and fail/
│   ├── b-type-gate/                # pass/ and fail/
│   └── c-architecture-test-gate/   # pass/ and fail/
├── .github/workflows/ci.yml  # read-only CI: SKILL.md frontmatter check + fixtures/verify.sh
├── LICENSE                   # MIT licence
└── .gitignore
```

## Verifying changes

```sh
sh fixtures/verify.sh
```

The script gives every Cargo invocation its own isolated temporary `CARGO_TARGET_DIR` inside a private `mktemp -d` root, so an inherited or shared `CARGO_TARGET_DIR` is never used, and removes that temporary directory afterwards. Cargo may generate `Cargo.lock` files; the script removes only the lockfiles newly created by the run and leaves pre-existing ones alone. Do not commit `target/` or `Cargo.lock`. Some fixtures are designed to fail, and the script passes only when those expected failures happen exactly as designed (see [`fixtures/README.md`](fixtures/README.md)).

## Rules for agents editing this repository

- Keep the `SKILL.md` YAML frontmatter valid: `name` must stay `rust-constraint-gates` (matching the folder and repository), and `description` must stay non-empty and trigger-focused (when an agent should use the skill).
- Preserve expected-fail versus expected-pass fixture semantics:
  - Every `pass/` crate must pass its gates (`cargo test`, plus rustdoc `-D warnings` where checked).
  - Every `fail/` crate is an expected fail that must be rejected by its gate for the expected reason: lint denials (A), the bypass tests `bypass_newtype`, `bypass_typestate`, and `bypass_sealed` (B, each run as its own `--test` target), and the architecture test (C).
- Do not weaken `fixtures/verify.sh` checks to make a run pass; fix the cause instead.
- Keep CI read-only: [`.github/workflows/ci.yml`](.github/workflows/ci.yml) must keep `permissions: contents: read`, with no deploy steps or secrets.
- Preserve the licence and attribution notices in `LICENSE` and the README Attribution section.
- Use `Innerdialogue` / `innerdialogue` only for the owner or author; never add personal names, emails, or private URLs.
