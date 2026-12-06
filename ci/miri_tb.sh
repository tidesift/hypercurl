#!/bin/bash
set -euo pipefail

# Miri under Tree Borrows, on one target.
#
# This script and `ci/miri_sb.sh` are deliberate near-duplicates: they differ in `MIRIFLAGS` and in
# nothing else, and are two files so that each workflow runs exactly one aliasing model.
#
# Usage: ci/miri_tb.sh <TARGET>

if [ -z "${1:-}" ]; then
  echo "Error: TARGET is not provided" >&2
  exit 1
fi

TARGET="$1"

rustup toolchain install nightly --profile minimal --component miri --component rust-src
rustup override set nightly
cargo miri setup

# Miri targets the workspace crates that actually contain `unsafe` code:
# - `hypercurl-types`: `ImmutableSlice<T>` pointer-tagging (`ThinArc::into_raw`/`from_raw`,
#   `NonNull::without_provenance`, `unsafe impl Send/Sync`) and `from_utf8_unchecked`.
# - `hypercurl-proto`: `#[repr(transparent)]` `ref_cast` in `http::body`.
#
# Exclusions:
# - `hypercurl` has zero `unsafe` code and its HTTP/TLS stack (`reqwest`, `ureq`, `aws-lc-sys`)
#   pulls C/assembly FFI and OS sockets that cannot cross-compile or run meaningfully under Miri.
# - `hypercurl-proto`'s `sonic-rs` feature uses arch-specific SIMD (`sonic-simd`, fails on i686)
#   and `signing` (`k256`/`keccak`) has no `unsafe` in our crate while being very slow under Miri.
# - `serde_json` error reporting uses `memchr`, whose SWAR fallback triggers a known
#   `-Zmiri-symbolic-alignment-check` false positive on non-SIMD targets (`s390x`, `riscv64gc`,
#   `powerpc64`, `i686`); omit symbolic alignment checks whenever `serde_json` is exercised while
#   retaining Miri's default real-alignment and strict-provenance checks everywhere.
MIRIFLAGS="-Zmiri-strict-provenance -Zmiri-disable-isolation -Zmiri-tree-borrows" \
  cargo miri test -p hypercurl-types --target "$TARGET" --all-features
MIRIFLAGS="-Zmiri-strict-provenance -Zmiri-disable-isolation -Zmiri-symbolic-alignment-check -Zmiri-tree-borrows" \
  cargo miri test -p hypercurl-types --target "$TARGET" --no-default-features

MIRIFLAGS="-Zmiri-strict-provenance -Zmiri-disable-isolation -Zmiri-tree-borrows" \
  cargo miri test -p hypercurl-proto --target "$TARGET" --no-default-features --features strict-serde
MIRIFLAGS="-Zmiri-strict-provenance -Zmiri-disable-isolation -Zmiri-tree-borrows" \
  cargo miri test -p hypercurl-proto --target "$TARGET" --no-default-features
