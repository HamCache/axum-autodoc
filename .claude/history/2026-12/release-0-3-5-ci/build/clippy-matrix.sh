#!/usr/bin/env bash
# CI's matrix (.github/workflows/ci.yml jobs check and disabled): clippy, or cargo test with "test" as $1.
set -u
mode="${1:-clippy}"
export CARGO_PROFILE_DEV_DEBUG=0 RUSTFLAGS="-D warnings"
fail=0
run() {
  if [ "$mode" = test ]; then cmd="cargo test -q --workspace $2"; else cmd="cargo clippy -q --workspace --all-targets $2 -- -D warnings"; fi
  if ! env AXUM_AUTODOC_ENABLED="$1" $cmd; then
    echo "$mode failed: AXUM_AUTODOC_ENABLED=$1 $2"; fail=1
  fi
}
for f in "" "--no-default-features" "--no-default-features --features garde" "--no-default-features --features jwt" "--no-default-features --features macros" "--no-default-features --features ts" "--no-default-features --features extra" "--no-default-features --features sse" "--no-default-features --features ws" "--no-default-features --features multipart" "--no-default-features --features test-client" "--all-features"; do run true "$f"; done
for f in "--all-features" "--no-default-features"; do run false "$f"; done
[ "$fail" = 0 ] && echo "$mode matrix: 14 of 14 clean"
exit $fail
