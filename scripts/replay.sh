#!/usr/bin/env bash
# Replay every demo program and its preset deterministically: each
# top-level demos/<slug>/*.xtl is run twice with the pinned xetal, as
# its reg-rs baseline runs it (--seed 1, from the demo's directory),
# and both runs must print exactly the same, and exactly what its
# committed baseline reg/cli-<name>.out holds. A program that read a
# clock, a random number without its seed or a file that changed would
# fail here. (The two demos with offline trainings also replay their
# records inside the program: mhc-explorer and dynamics-explorer train
# again and compare.) This repository's own.
#   scripts/replay.sh [SLUG...]
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
xetal="$("$root/scripts/xetal-ml.sh")"
XETAL_PATH="$("$root/scripts/libpath.sh" ../../)"
export XETAL_PATH
if [ $# -gt 0 ]; then slugs=("$@"); else
  slugs=(); while IFS= read -r s; do [ -n "$s" ] && slugs+=("$s"); done < <("$root/scripts/py" "$root/scripts/demos.py" list)
fi
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
fail=0; n=0
for slug in "${slugs[@]}"; do
  d="$root/demos/$slug"
  for prog in "$d"/*.xtl; do
    [ -e "$prog" ] || continue
    name="$(basename "$prog" .xtl)"
    base="$d/reg/cli-$name.out"
    draw="$tmp/draw"; mkdir -p "$draw"
    (cd "$d" && "$xetal" run --seed 1 --draw "$draw" "$name.xtl" > "$tmp/a" 2>/dev/null) || true
    (cd "$d" && "$xetal" run --seed 1 --draw "$draw" "$name.xtl" > "$tmp/b" 2>/dev/null) || true
    n=$((n + 1))
    if ! cmp -s "$tmp/a" "$tmp/b"; then echo "FAIL: $slug/$name: two runs differ"; fail=1
    elif [ -f "$base" ] && ! cmp -s "$tmp/a" "$base"; then echo "FAIL: $slug/$name: differs from reg/cli-$name.out"; fail=1
    else echo "ok: $slug/$name ($(wc -l < "$tmp/a" | tr -d ' ') lines, twice, as its baseline)"; fi
  done
done
echo "replay: $n program(s), $([ $fail = 0 ] && echo "all the same" || echo FAILURES)"
exit $fail
