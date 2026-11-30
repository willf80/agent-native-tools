#!/usr/bin/env bash
# bench-setup.sh — make this clone able to run the benchmark: build gx and fetch the corpora at
# the commits the runs used.
# usage: scripts/bench-setup.sh [corpus ...]     (no argument: all ten; about 800 MB)
# Corpora go to bench/.work/src/<name>, which git ignores. Then see bench/RUNNING.md.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
SRC="$ROOT/bench/.work/src"; mkdir -p "$SRC"
# name | repository | commit | sparse path (or -)
CORPORA='ripgrep|https://github.com/BurntSushi/ripgrep|3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f|-
helix|https://github.com/helix-editor/helix|1a3fdfda6dfdda4567af6093a6249bb2bb422fc6|-
nushell|https://github.com/nushell/nushell|85a3d9a9ed5c0abd81238cbe08a63d8794d5cb14|-
zed|https://github.com/zed-industries/zed|a36d4850f3c087bfef8a3552e2e15d72d97efdf4|-
angular|https://github.com/angular/angular|63fa515ec74cb3690c2c48587d627c0c3120d0f0|-
jellyfin|https://github.com/jellyfin/jellyfin|ce2884c0efbe3e973d757504a418900fc83671b5|-
k8s-website|https://github.com/kubernetes/website|1d3e64d31f7f2fa48cfef7be690bc5d0bfd7e44f|content/en/docs
helm-charts|https://github.com/prometheus-community/helm-charts|b765d34c5afb32f79ab8bba5e846b76c76f8a380|-
immich|https://github.com/immich-app/immich|b4b0f78a5955200a0cbb0c210abed17579f74695|-
bitwarden-server|https://github.com/bitwarden/server|fd1e5d70b23712950bd5602cbe18299bbb3849b2|-'
echo "== building gx"
( cd "$ROOT/gx" && cargo build --release --quiet )
echo "   $ROOT/gx/target/release/gx"
echo "$CORPORA" | while IFS='|' read -r name url sha sparse; do
  if [ $# -gt 0 ] && ! printf '%s\n' "$@" | grep -qx "$name"; then continue; fi
  dir="$SRC/$name"
  if [ -d "$dir/.git" ] && [ "$(git -C "$dir" rev-parse HEAD 2>/dev/null)" = "$sha" ]; then echo "== $name: already at ${sha:0:7}"; continue; fi
  echo "== $name at ${sha:0:7}"
  mkdir -p "$dir"; git -C "$dir" init -q
  git -C "$dir" remote add origin "$url" 2>/dev/null || git -C "$dir" remote set-url origin "$url"
  if [ "$sparse" != "-" ]; then
    git -C "$dir" sparse-checkout set "$sparse"
    git -C "$dir" fetch -q --depth 1 --filter=blob:none origin "$sha"
  else
    git -C "$dir" fetch -q --depth 1 origin "$sha"
  fi
  git -C "$dir" checkout -q FETCH_HEAD
done
echo "done. Corpora are under bench/.work/src; next: bench/RUNNING.md"
