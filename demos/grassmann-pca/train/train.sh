#!/usr/bin/env bash
# The offline runs of grassmann-pca, part 2: grassmann-stream.xtl's
# 120 runs (two rates, three gaps, four methods, five seeds), by the
# program the page runs, cut after its model ("# -- end of the model")
# and followed by one u:r_ecord line per rate and gap, the six jobs at
# once. Each job's 20 runs (method by method, seed by seed; the
# distance to the answer every 25 samples, then |Y'Y - I|) go to
# data/stream-rK-gG.txt, and data/runs.txt says what made them and how
# long each took on this machine. A rerun gives the same records (the
# times in runs.txt differ).
# Adapted from demos/platos-key/train/train.sh (its jobs and records).
#   demos/grassmann-pca/train/train.sh [K-G ...]   (default: every rate K of 1 2 and gap G of 1 2 3)
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
root="$(cd "$here/../.." && pwd)"
xetal="$("$root/scripts/xetal-ml.sh")"
XETAL_PATH="$("$root/scripts/libpath.sh")"
export XETAL_PATH
program="$here/grassmann-stream.xtl"
jobs=("$@")
[ ${#jobs[@]} -gt 0 ] || jobs=(1-1 1-2 1-3 2-1 2-2 2-3)
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
mkdir -p "$here/data"
log="$work/times"
one() {
  local job="$1" k="${1%-*}" g="${1#*-}"
  case "$job" in [12]-[123]) ;; *) echo "train: no job $job (K-G, K in 1 2, G in 1 2 3)" >&2; return 1 ;; esac
  sed -n '1,/^# -- end of the model/p' "$program" > "$work/job$job.xtl"
  echo "r_avel u:r_ecord ($k, $g)" >> "$work/job$job.xtl"
  local start=$SECONDS
  (cd "$work" && "$xetal" run --seed 1 "job$job.xtl") > "$here/data/stream-r$k-g$g.txt"
  echo "r$k-g$g $((SECONDS - start))" >> "$log"
  echo "train: rate $k, gap $g, $((SECONDS - start)) s"
}
for job in "${jobs[@]}"; do one "$job" & done
wait
{
  echo "# The offline runs of grassmann-pca, part 2: train/train.sh, from grassmann-stream.xtl."
  echo "xetal_ml = $(cat "$root/XETAL_ML_COMMIT")"
  echo "xetal_libraries = $(cat "$root/XETAL_LIBRARIES_COMMIT")"
  echo "model = $(sed -n '1,/^# -- end of the model/p' "$program" | git -C "$root" hash-object --stdin)  # grassmann-stream.xtl up to the end of the model"
  echo "# seconds per job on the machine that made them (not a result: all six ran at once)"
  sort "$log" | sed 's/^/# /'
} > "$here/data/runs.txt"
