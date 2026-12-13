#!/usr/bin/env bash
# The offline runs of geometric-weight-updates, part 2
# (shared-subspace.xtl): the 30 tasks of each of the five repetitions
# trained, by the program the page runs cut after its model ("# -- end
# of the model") and one u:r_ecords line per repetition, the five jobs
# at once, into data/tasks-sS.txt. data/shared-runs.txt says what made
# them and how long each job took on this machine. A rerun gives the
# same records (the times differ).
# Adapted from demos/topology-and-dimension/train/graphs.sh.
#   just train geometric-weight-updates   (demos/geometric-weight-updates/train/train.sh)
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
root="$(cd "$here/../.." && pwd)"
xetal="$("$root/scripts/xetal-ml.sh")"
XETAL_PATH="$("$root/scripts/libpath.sh")"
export XETAL_PATH
program="$here/shared-subspace.xtl"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
mkdir -p "$here/data"
log="$work/times"
job() {  # repetition
  local s="$1" name="tasks-s$1"
  sed -n "1,/^# -- end of the model/p" "$program" > "$work/$name.xtl"
  echo "r_avel u:r_ecords $s" >> "$work/$name.xtl"
  local start=$SECONDS
  (cd "$work" && "$xetal" run --seed 1 "$name.xtl") > "$here/data/$name.txt.tmp" && mv "$here/data/$name.txt.tmp" "$here/data/$name.txt"
  echo "$name $((SECONDS - start))" >> "$log"
  echo "train: $name, $((SECONDS - start)) s"
}
for s in 1 2 3 4 5; do job "$s" & done
wait
{
  echo "# The offline runs of geometric-weight-updates, part 2: train/train.sh, from shared-subspace.xtl."
  echo "xetal_ml = $(cat "$root/XETAL_ML_COMMIT")"
  echo "xetal_libraries = $(cat "$root/XETAL_LIBRARIES_COMMIT")"
  echo "model = $(sed -n '1,/^# -- end of the model/p' "$program" | git -C "$root" hash-object --stdin)  # shared-subspace.xtl up to the end of the model"
  echo "# seconds per job on the machine that made them (not a result: the jobs ran at once)"
  sort "$log" | sed 's/^/# /'
} > "$here/data/shared-runs.txt"
