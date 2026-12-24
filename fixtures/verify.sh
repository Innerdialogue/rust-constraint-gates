#!/bin/sh
# Verifies the rust-constraint-gates fixtures. POSIX sh + cargo only.
# Exit 0 if every expected-pass and expected-fail check matches expectations, 1 otherwise.
# - Uses a private mktemp -d root as CARGO_TARGET_DIR for every cargo invocation,
#   so neither a caller's shared CARGO_TARGET_DIR nor the repo receives build output.
# - Records and snapshots pre-existing Cargo.lock files; on exit/interrupt/
#   termination removes ONLY newly generated Cargo.lock files and restores any
#   pre-existing one that Cargo rewrote, byte-for-byte.
# - An expected failure counts only if the command exits non-zero AND its output
#   contains every expected diagnostic / assertion string.
set -eu
cd "$(dirname "$0")" || exit 1
fails=0

CRATE_DIRS="
a-lint-gate/pass
a-lint-gate/fail
b-type-gate/pass
b-type-gate/fail
c-architecture-test-gate/pass
c-architecture-test-gate/fail
"
PASSING_DIRS="
a-lint-gate/pass
b-type-gate/pass
c-architecture-test-gate/pass
"

tmp_root=$(mktemp -d "${TMPDIR:-/tmp}/rcg-verify.XXXXXX") || exit 1
preexisting_locks="$tmp_root/preexisting_locks"
: > "$preexisting_locks"
mkdir -p "$tmp_root/locks"

for dir in $CRATE_DIRS; do
  if [ -f "$dir/Cargo.lock" ]; then
    printf '%s\n' "$dir/Cargo.lock" >> "$preexisting_locks"
    # Snapshot the user's lockfile so it can be restored byte-for-byte if Cargo rewrites it.
    cp "$dir/Cargo.lock" "$tmp_root/locks/$(printf '%s' "$dir" | tr '/: ' '___').lock"
  fi
done

cleanup() {
  for dir in $CRATE_DIRS; do
    lock="$dir/Cargo.lock"
    if grep -qxF "$lock" "$preexisting_locks" 2>/dev/null; then
      saved="$tmp_root/locks/$(printf '%s' "$dir" | tr '/: ' '___').lock"
      if [ -f "$saved" ] && ! cmp -s "$saved" "$lock"; then
        cp "$saved" "$lock"
      fi
    elif [ -f "$lock" ]; then
      rm -f "$lock"
    fi
  done
  rm -rf "$tmp_root"
}

trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

has_clippy=0
if cargo clippy --version >/dev/null 2>&1; then
  has_clippy=1
fi

has_fmt=0
if cargo fmt --version >/dev/null 2>&1; then
  has_fmt=1
fi

target_for() {
  printf '%s/%s' "$tmp_root" "$(printf '%s' "$1" | tr '/: ' '___')"
}

# run_gate DIR LABEL EXPECT(pass|fail) [EXPECTED_TEXT...] -- CARGO_ARGS...
run_gate() {
  dir=$1
  label=$2
  expect=$3
  shift 3
  texts=""
  while [ "$#" -gt 0 ] && [ "$1" != "--" ]; do
    texts="$texts
$1"
    shift
  done
  shift
  crate_target=$(target_for "$dir")
  set +e
  out=$(cd "$dir" && CARGO_TARGET_DIR="$crate_target" "$@" 2>&1)
  code=$?
  set -e

  ok=1
  if [ "$expect" = "pass" ]; then
    [ "$code" -eq 0 ] || ok=0
  else
    [ "$code" -ne 0 ] || ok=0
  fi
  missing=""
  old_ifs=$IFS
  IFS='
'
  for t in $texts; do
    if ! printf '%s\n' "$out" | grep -qF -- "$t"; then
      ok=0
      missing="$missing [$t]"
    fi
  done
  IFS=$old_ifs

  if [ "$ok" -eq 1 ]; then
    if [ "$expect" = "pass" ]; then
      echo "OK    $label (expected pass, exit $code)"
    else
      echo "OK    $label (expected fail, exit $code, diagnostic matched)"
    fi
  else
    echo "BAD   $label (unexpected result: exit $code, expected $expect)${missing:+; missing text:$missing}"
    printf '%s\n' "$out" | sed 's/^/      /'
    fails=$((fails + 1))
  fi

  if [ "$expect" = "pass" ] && printf '%s\n' "$out" | grep -q '^warning'; then
    echo "WARN  $label produced compiler warnings"
    fails=$((fails + 1))
  fi
}

check_parity() { # left right label
  if [ -f "$1" ] && [ -f "$2" ] && cmp -s "$1" "$2"; then
    echo "OK    $3 (identical files)"
  else
    echo "BAD   $3 (files differ or missing: $1 vs $2)"
    fails=$((fails + 1))
  fi
}

echo "== Fixture parity"
check_parity b-type-gate/pass/src/lib.rs b-type-gate/fail/src/lib.rs \
  "B type-gate library parity"
# The two architecture test files differ only in the crate name they import.
if [ "$(sed 's/arch_gate_pass/CRATE/g' c-architecture-test-gate/pass/tests/architecture.rs)" = \
     "$(sed 's/arch_gate_fail/CRATE/g' c-architecture-test-gate/fail/tests/architecture.rs)" ]; then
  echo "OK    C architecture-gate test parity (identical apart from crate name)"
else
  echo "BAD   C architecture-gate test parity (architecture.rs differs beyond crate name)"
  fails=$((fails + 1))
fi
if cmp -s a-lint-gate/pass/Cargo.toml a-lint-gate/fail/Cargo.toml; then
  echo "BAD   A lint-gate manifests (identical; package names must differ)"
  fails=$((fails + 1))
elif diff a-lint-gate/pass/Cargo.toml a-lint-gate/fail/Cargo.toml | grep -v '^[<>] name = ' | grep -q '^[<>]'; then
  echo "BAD   A lint-gate manifests differ beyond the package name"
  fails=$((fails + 1))
else
  echo "OK    A lint-gate manifests identical apart from package name"
fi

echo "== A: compiler / [lints.rust] gate"
run_gate a-lint-gate/pass "A pass: cargo test" pass -- cargo test
run_gate a-lint-gate/pass "A pass: RUSTDOCFLAGS=-D warnings cargo doc --no-deps" pass -- \
  env RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
run_gate a-lint-gate/fail "A fail: cargo check --all-targets" fail \
  'usage of an `unsafe` block' \
  'missing documentation for a function' \
  'unused return value of `Buffer::<'"'"'a>::len` that must be used' \
  -- cargo check --all-targets

echo "== B: type-system gate"
run_gate b-type-gate/pass "B pass: cargo test" pass -- cargo test
run_gate b-type-gate/pass "B pass: RUSTDOCFLAGS=-D warnings cargo doc --no-deps" pass -- \
  env RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
run_gate b-type-gate/fail "B fail: cargo test --no-run --test bypass_newtype" fail \
  'error[E0423]: cannot initialize a tuple struct which contains private fields' \
  -- cargo test --no-run --test bypass_newtype
run_gate b-type-gate/fail "B fail: cargo test --no-run --test bypass_typestate" fail \
  'error[E0451]:' \
  'of struct `Order`' \
  'private field' \
  -- cargo test --no-run --test bypass_typestate
run_gate b-type-gate/fail "B fail: cargo test --no-run --test bypass_sealed" fail \
  'the trait `type_gate_fail::sealed::Sealed` is not implemented for `AlwaysShips`' \
  -- cargo test --no-run --test bypass_sealed

echo "== C: executable architecture/contract test gate"
run_gate c-architecture-test-gate/pass "C pass: cargo test" pass -- cargo test
run_gate c-architecture-test-gate/fail "C fail: cargo check --all-targets (must compile cleanly)" pass -- \
  cargo check --all-targets
run_gate c-architecture-test-gate/fail "C fail: cargo test" fail \
  'architecture gate violated: panicking shortcut in production code' \
  'banned `.expect(`' \
  -- cargo test

echo "== Optional tools"
for dir in $PASSING_DIRS; do
  if [ "$has_clippy" -eq 1 ]; then
    run_gate "$dir" "$dir clippy --all-targets -- -D warnings" pass -- \
      cargo clippy --all-targets -- -D warnings
  else
    echo "SKIP  $dir clippy (cargo clippy not installed)"
  fi
done
for dir in $CRATE_DIRS; do
  if [ "$has_fmt" -eq 1 ]; then
    set +e
    out=$(cd "$dir" && cargo fmt --check 2>&1)
    code=$?
    set -e
    if [ "$code" -eq 0 ]; then
      echo "OK    $dir fmt (expected pass, exit 0)"
    else
      echo "BAD   $dir fmt (unexpected exit $code)"
      printf '%s\n' "$out" | sed 's/^/      /'
      fails=$((fails + 1))
    fi
  else
    echo "SKIP  $dir fmt (cargo fmt not installed)"
  fi
done

echo
if [ "$fails" -eq 0 ]; then
  echo "All fixture checks matched expectations."
  exit 0
fi
echo "$fails fixture check(s) did not match expectations."
exit 1
