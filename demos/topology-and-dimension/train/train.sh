#!/usr/bin/env bash
# The offline runs of topology-and-dimension, part 1:
# topology-and-dimension.xtl's 40 trainings (the rings linked and
# apart, four models, five seeds), by the program the page runs, cut
# after its model ("# -- end of the model") and followed by one
# u:r_ecord line per job, the eight jobs at once. Each job's five runs
# (seed by seed: the weights at the end, then the loss before each
# epoch and after the last) go to data/rings-lL-mK.txt, and
# data/runs.txt says what made them and how long each took on this
# machine. A rerun gives the same records (the times in runs.txt
# differ).
# Adapted from demos/grassmann-pca/train/train.sh (its jobs and records).
#   demos/topology-and-dimension/train/train.sh [L-K ...]   (default: every L of 0 1 and model K of 1 2 3 4)
#   demos/topology-and-dimension/train/train.sh graphs [nets|graphs]   (part 2: train/graphs.sh)
set -euo pipefail
[ "${1:-}" = graphs ] && { shift; exec "$(dirname "${BASH_SOURCE[0]}")/graphs.sh" "$@"; }
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
root="$(cd "$here/../.." && pwd)"
xetal="$("$root/scripts/xetal-ml.sh")"
XETAL_PATH="$("$root/scripts/libpath.sh")"
export XETAL_PATH
program="$here/topology-and-dimension.xtl"
jobs=("$@")
[ ${#jobs[@]} -gt 0 ] || jobs=(0-1 0-2 0-3 0-4 1-1 1-2 1-3 1-4)
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
mkdir -p "$here/data"
log="$work/times"
one() {
  local job="$1" l="${1%-*}" k="${1#*-}"
  case "$job" in [01]-[1234]) ;; *) echo "train: no job $job (L-K, L in 0 1, K in 1 2 3 4)" >&2; return 1 ;; esac
  sed -n '1,/^# -- end of the model/p' "$program" > "$work/job$job.xtl"
  echo "r_avel u:r_ecord ($l, $k)" >> "$work/job$job.xtl"
  local start=$SECONDS
  (cd "$work" && "$xetal" run --seed 1 "job$job.xtl") > "$here/data/rings-l$l-m$k.txt"
  echo "l$l-m$k $((SECONDS - start))" >> "$log"
  echo "train: linked $l, model $k, $((SECONDS - start)) s"
}
for job in "${jobs[@]}"; do one "$job" & done
wait
{
  echo "# The offline runs of topology-and-dimension, part 1: train/train.sh, from topology-and-dimension.xtl."
  echo "xetal_ml = $(cat "$root/XETAL_ML_COMMIT")"
  echo "xetal_libraries = $(cat "$root/XETAL_LIBRARIES_COMMIT")"
  echo "model = $(sed -n '1,/^# -- end of the model/p' "$program" | git -C "$root" hash-object --stdin)  # topology-and-dimension.xtl up to the end of the model"
  echo "# seconds per job on the machine that made them (not a result: all eight ran at once)"
  sort "$log" | sed 's/^/# /'
} > "$here/data/runs.txt"
