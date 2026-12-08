#!/usr/bin/env bash
# The offline runs of platos-key, part 2: the two networks of
# platos-transfer.xtl (the donor, width 10, and the recipient, width
# 12) trained for each seed, by the program the page runs, cut after
# its model ("# -- end of the model") and followed by one u:r_ecord!
# line, run with --seed S (S from 1 to 5; seed 1 is the document's own
# run, docs/platos-key.org). Each run's record (both starts, both
# damages, both trained models, both losses by epoch) goes to
# data/transfer-seedS.txt, and data/runs.txt says what made them and
# how long each took on this machine. A rerun gives the same records
# (the times in runs.txt differ).
# Adapted from demos/dynamics-explorer/train/train.sh (its jobs and records).
#   demos/platos-key/train/train.sh [SEED ...]   (default: 1 to 5)
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
root="$(cd "$here/../.." && pwd)"
xetal="$("$root/scripts/xetal-ml.sh")"
XETAL_PATH="$("$root/scripts/libpath.sh")"
export XETAL_PATH
preset="$here/presets/transfer.txt"
program="$here/platos-transfer.xtl"
runs=("$@")
[ ${#runs[@]} -gt 0 ] || runs=(1 2 3 4 5)
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
mkdir -p "$work/presets" "$here/data"
cp "$preset" "$work/presets/"
log="$work/times"
one() {
  local seed="$1"
  case "$seed" in [1-5]) ;; *) echo "train: no seed $seed (1 to 5)" >&2; return 1 ;; esac
  sed -n '1,/^# -- end of the model/p' "$program" > "$work/seed$seed.xtl"
  echo "r_avel u:r_ecord! (ha, hb)" >> "$work/seed$seed.xtl"
  local start=$SECONDS
  (cd "$work" && "$xetal" run --seed "$seed" "seed$seed.xtl") > "$here/data/transfer-seed$seed.txt"
  echo "seed$seed $((SECONDS - start))" >> "$log"
  echo "train: seed $seed, $((SECONDS - start)) s"
}
for run in "${runs[@]}"; do one "$run" & done
wait
{
  echo "# The offline runs of platos-key, part 2: train/train.sh, from platos-transfer.xtl."
  echo "xetal_ml = $(cat "$root/XETAL_ML_COMMIT")"
  echo "xetal_libraries = $(cat "$root/XETAL_LIBRARIES_COMMIT")"
  echo "model = $(sed -n '1,/^# -- end of the model/p' "$program" | git -C "$root" hash-object --stdin)  # platos-transfer.xtl up to the end of the model"
  echo "preset = $(git -C "$root" hash-object "$preset")"
  echo "# seconds per run on the machine that made them (not a result: all five ran at once)"
  sort "$log" | sed 's/^/# /'
} > "$here/data/runs.txt"
