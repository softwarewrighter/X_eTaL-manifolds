#!/usr/bin/env bash
# The offline runs of dynamics-explorer, part 2: the five trainings of
# dynamics-flows.xtl (flat, repaired, sphere; and on the circle's
# points, circle and lift), each by the program the page runs, cut
# after its model ("# -- end of the model") and followed by one
# u:r_ecord line. Each run's record (its weights at the end, then its
# loss by epoch) goes to data/flows-NAME.txt, and data/runs.txt says
# what made them and how long each took on this machine. Nothing is
# random: a rerun gives the same records (the times in runs.txt
# differ).
# Adapted from demos/mhc-explorer/train/train.sh (its jobs and records).
#   demos/dynamics-explorer/train/train.sh [NAME ...]   (default: all)
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
root="$(cd "$here/../.." && pwd)"
xetal="$("$root/scripts/xetal-ml.sh")"
XETAL_PATH="$("$root/scripts/libpath.sh")"
export XETAL_PATH
preset="$here/presets/flows.txt"
names=(flat repaired sphere circle lift)
runs=("$@")
[ ${#runs[@]} -gt 0 ] || runs=("${names[@]}")
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
mkdir -p "$work/presets" "$here/data"
cp "$preset" "$work/presets/"
log="$work/times"
one() {
  local name="$1" r=0 i
  for i in "${!names[@]}"; do [ "${names[$i]}" = "$name" ] && r=$((i + 1)); done
  [ "$r" -gt 0 ] || { echo "train: no run $name" >&2; return 1; }
  sed -n '1,/^# -- end of the model/p' "$here/dynamics-flows.xtl" > "$work/$name.xtl"
  echo "r_avel u:r_ecord $r" >> "$work/$name.xtl"
  local start=$SECONDS
  (cd "$work" && "$xetal" run --seed 1 "$name.xtl") > "$here/data/flows-$name.txt"
  echo "$name $((SECONDS - start))" >> "$log"
  echo "train: $name, $((SECONDS - start)) s"
}
for run in "${runs[@]}"; do one "$run" & done
wait
{
  echo "# The offline runs of dynamics-explorer, part 2: train/train.sh, from dynamics-flows.xtl."
  echo "xetal_ml = $(cat "$root/XETAL_ML_COMMIT")"
  echo "xetal_libraries = $(cat "$root/XETAL_LIBRARIES_COMMIT")"
  echo "model = $(sed -n '1,/^# -- end of the model/p' "$here/dynamics-flows.xtl" | git -C "$root" hash-object --stdin)  # dynamics-flows.xtl up to the end of the model"
  echo "manifold = $(git -C "$root" hash-object "$root/libs/Manifold/src/Manifold.xtl")"
  echo "kit = $(git -C "$root" hash-object "$root/libs/Kit/src/Kit.xtl")"
  echo "preset = $(git -C "$root" hash-object "$preset")"
  echo "# seconds per run on the machine that made them (not a result: all five ran at once)"
  sort "$log" | sed 's/^/# /'
} > "$here/data/runs.txt"
