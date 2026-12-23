#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# README: "Without the feature `safeimage::wire` does not exist and a use of it fails with E0433".
# Builds a throwaway crate outside the repository that uses `safeimage::wire`, once without the
# feature (must fail with E0433) and once with it (the control: must compile).
set -eu
root="$(pwd -W 2>/dev/null || pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/a/src" "$tmp/b/src"
for k in a b; do
  if [ "$k" = a ]; then dep="safeimage = { path = \"$root\" }"; else dep="safeimage = { path = \"$root\", features = [\"wire\"] }"; fi
  printf '[package]\nname = "nowire"\nversion = "0.0.0"\nedition = "2021"\n[workspace]\n[dependencies]\n%s\n' "$dep" > "$tmp/$k/Cargo.toml"
  echo 'fn main() { let _ = safeimage::wire::codec::VERSION; }' > "$tmp/$k/src/main.rs"
done
if cargo check --manifest-path "$tmp/a/Cargo.toml" 2> "$tmp/a.err"; then
  echo "FAIL: compiled without the wire feature"; exit 1
fi
grep -q 'E0433' "$tmp/a.err" || { echo "FAIL: no E0433 in:"; cat "$tmp/a.err"; exit 1; }
cargo check --manifest-path "$tmp/b/Cargo.toml" 2> "$tmp/b.err" || { echo "FAIL: control did not compile:"; cat "$tmp/b.err"; exit 1; }
echo "ok: E0433 without the feature, compiles with it"
