#!/usr/bin/env bash
set -uo pipefail
cd "$(dirname "$0")"
command=$(head -n 1 axum-autodoc/examples/readme.rs | sed 's/^\/\/ Run: `\([^`]*\)`.*/\1/')
env -u API_KEY CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 timeout 120 bash -c "$command" & runner=$!
for i in $(seq 1 300); do curl -sf http://127.0.0.1:3001/openapi > /dev/null && { echo ok; kill $runner; pkill -f examples/readme; exit 0; }; kill -0 $runner 2>/dev/null || break; sleep 0.2; done
wait $runner; echo "FAIL: '$command' exited ($?) before serving http://127.0.0.1:3001/openapi"; exit 1
