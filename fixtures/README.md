# Fixtures

Minimal, zero-dependency Cargo crates (edition 2021, offline, Rust 1.85.1) showing three kinds of Rust constraint gate. Each gate has a `pass/` crate that satisfies it and a `fail/` crate that violates it. Every crate has a distinct `[package] name`.

| Pair | Pass package | Fail package | Gate proved |
|------|--------------|--------------|-------------|
| `a-lint-gate` | `lint_gate_pass` | `lint_gate_fail` | Compiler lints configured in `[lints.rust]`: `unsafe_code = "forbid"`, `missing_docs = "deny"`, `unused_must_use = "deny"`. |
| `b-type-gate` | `type_gate_pass` | `type_gate_fail` | Type-system gates: validated newtype `Port` with a private field, typestate `Order<S>` with private fields, sealed trait `ShippingPolicy`. Both sides share a byte-for-byte identical `src/lib.rs`. |
| `c-architecture-test-gate` | `arch_gate_pass` | `arch_gate_fail` | Executable architecture test `tests/architecture.rs` banning panicking shortcuts (`.unwrap()`, `.expect(`, `panic!(`, `todo!(`, `unimplemented!(`, `unreachable!(`) and `dbg!(` in production `src/` code. Both sides share the same test, differing only in the crate name it imports. |

## What each pair demonstrates

### A: compiler / `[lints.rust]` gate

- `pass/` is fully documented, safe, and uses every `#[must_use]` result. `cargo test` and `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` pass with no warnings.
- `fail/` has the same lint table but introduces three violations: an `unsafe` block, a public function without a doc comment, and a discarded `#[must_use]` result. `cargo check --all-targets` fails (exit 101) with:
  - `usage of an `unsafe` block`
  - `missing documentation for a function`
  - `unused return value of `Buffer::<'a>::len` that must be used`

### B: type-system gate

- `pass/` exercises the public API from `tests/contract.rs`: `Port::new(0)` is `None`, an empty draft cannot be submitted, a submitted order ships, and the sealed policies decide shipping. `cargo test` passes.
- `fail/` is downstream code in three integration tests, each compiled as its own crate so every diagnostic is reported:
  - `tests/bypass_newtype.rs` writes `Port(0)`: `error[E0423]: cannot initialize a tuple struct which contains private fields`.
  - `tests/bypass_typestate.rs` builds `Order<Submitted>` with a struct literal: `error[E0451]: field `id` of struct `Order` is private` (also `lines` and `_state`).
  - `tests/bypass_sealed.rs` implements `ShippingPolicy` for a foreign type: `the trait `type_gate_fail::sealed::Sealed` is not implemented for `AlwaysShips``.
- `cargo test --no-run` fails with exit 101.

### C: executable architecture/contract test gate

- `pass/` reports errors with `Result` and falls back with `unwrap_or`. `cargo test` passes, including `production_code_has_no_panicking_shortcuts`.
- `fail/` adds a production helper `require_setting` that calls `.expect("setting must exist")`. The crate compiles cleanly (`cargo check --all-targets` exits 0, no warnings), so the failure is not a syntax or type error. `cargo test` then fails (exit 101) with:
  - `architecture gate violated: panicking shortcut in production code`
  - `banned `.expect(``

## Verification

```sh
sh fixtures/verify.sh
```

`verify.sh` (POSIX `sh` + `cargo`):

- Uses `set -eu` and a private `mktemp -d` root as `CARGO_TARGET_DIR` for every Cargo command, so neither a caller's shared `CARGO_TARGET_DIR` nor the repository receives build output.
- Records pre-existing `Cargo.lock` files and, via a trap on `EXIT`, `INT`, and `TERM`, deletes only `Cargo.lock` files generated during the run, restores any pre-existing `Cargo.lock` byte-for-byte if Cargo rewrote it, then removes the temporary target directory.
- Checks parity: identical `src/lib.rs` in pair B, identical architecture test in pair C (apart from crate name), and identical lint manifests in pair A (apart from package name).
- Counts an expected failure only when the command exits non-zero **and** the output contains every expected diagnostic or assertion string listed above. A failure for a different reason is reported as `BAD`.
- Treats compiler warnings on expected-pass commands as failures.
- Runs `cargo clippy --all-targets -- -D warnings` on passing crates and `cargo fmt --check` on all crates only if installed; otherwise prints `SKIP`.
