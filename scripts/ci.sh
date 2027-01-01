#!/usr/bin/env bash
# Tous les contrôles, sur le poste comme en CI. Usage : scripts/ci.sh [controles|couverture|failles]
# Outils à installer une fois : cargo install --locked cargo-deny cargo-llvm-cov
set -euo pipefail
cd -P "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" RUST_TEST_THREADS="${RUST_TEST_THREADS:-4}"

controles() {
  cargo fmt --all -- --check
  cargo clippy --workspace --all-targets --locked -- -D warnings
  cargo test --workspace --locked
}

# Lignes traversées par les tests, au moins 70 % (niveau 3).
couverture() { cargo llvm-cov --workspace --locked --fail-under-lines 70; }

# Failles, licences et provenance des bibliothèques : deny.toml.
failles() { cargo deny --workspace check; }

if [ $# -eq 0 ]; then controles; couverture; failles; else "$1"; fi
