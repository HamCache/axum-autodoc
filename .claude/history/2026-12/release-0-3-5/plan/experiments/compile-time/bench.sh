#!/bin/bash
S=/tmp/claude-0/-home-user/b729df2c-e57a-5478-a166-115a6baac997/scratchpad/compile-time
t() { local s=$(date +%s.%N); "$@" >/dev/null 2>&1; local rc=$?; local e=$(date +%s.%N); printf "%.2f(rc%d)" $(echo "$e - $s"|bc) $rc; }
for v in "$@"; do
  name=${v%%:*}; env=${v#*:}; [ "$env" = "$v" ] && env=""
  dir=$S/down/$name; tgt=$S/td-$name${env:+-dis}
  cd $dir
  for rep in 1 2; do
    rm -rf $tgt
    echo "$name${env:+ $env} clean-release rep$rep $(t env $env CARGO_TARGET_DIR=$tgt cargo build --release --timings)"
  done
  for rep in 1 2 3; do
    sed -i "s/Item3 { id, name: \"x[0-9]*\"/Item3 { id, name: \"x$rep$RANDOM\"/" src/main.rs
    echo "$name${env:+ $env} incr-release rep$rep $(t env $env CARGO_TARGET_DIR=$tgt cargo build --release)"
  done
  env $env CARGO_TARGET_DIR=$tgt cargo build -q 2>/dev/null
  for rep in 1 2 3; do
    sed -i "s/Item3 { id, name: \"x[0-9]*\"/Item3 { id, name: \"x$rep$RANDOM\"/" src/main.rs
    echo "$name${env:+ $env} incr-debug rep$rep $(t env $env CARGO_TARGET_DIR=$tgt cargo build)"
  done
  bin=$tgt/release/$name; strip -o $tgt/stripped $bin
  echo "$name${env:+ $env} size release=$(stat -c %s $bin) stripped=$(stat -c %s $tgt/stripped)"
done
