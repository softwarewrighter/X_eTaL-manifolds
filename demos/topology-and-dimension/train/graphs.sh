#!/usr/bin/env bash
# The offline runs of topology-and-dimension, part 2 (topology-graphs.xtl),
# in two phases, each by the program the page runs:
#   1. the twenty trainings (two data sets; trained and on shuffled
#      labels; five seeds): the program cut after its model ("# -- end
#      of the model") and one u:r_ecord line per data set and condition,
#      the four jobs at once, into data/nets-dD-cC.txt;
#   2. every network's graphs (two data sets, three conditions, the
#      three k): the program cut after its measures ("# -- end of the
#      measures") and one u:m_easure line per data set, condition and k,
#      the eighteen jobs at once, into data/graphs-dD-cC-kK.txt.
# data/graphs-runs.txt says what made them and how long each job took
# on this machine. A rerun gives the same records (the times differ).
# Adapted from train/train.sh (part 1's offline runs).
#   demos/topology-and-dimension/train/graphs.sh [nets|graphs]   (default: both)
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
root="$(cd "$here/../.." && pwd)"
xetal="$("$root/scripts/xetal-ml.sh")"
XETAL_PATH="$("$root/scripts/libpath.sh")"
export XETAL_PATH
program="$here/topology-graphs.xtl"
phase="${1:-both}"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
mkdir -p "$here/data" "$work/data"
log="$work/times"
job() {  # name, cut marker, last line, output file
  local name="$1" marker="$2" line="$3" out="$4"
  sed -n "1,/^# -- end of the $marker/p" "$program" > "$work/$name.xtl"
  echo "$line" >> "$work/$name.xtl"
  local start=$SECONDS
  (cd "$work" && "$xetal" run --seed 1 "$name.xtl") > "$out.tmp" && mv "$out.tmp" "$out"
  echo "$name $((SECONDS - start))" >> "$log"
  echo "graphs: $name, $((SECONDS - start)) s"
}
if [ "$phase" != graphs ]; then
  for d in 1 2; do for c in 1 3; do
    job "nets-d$d-c$c" model "r_avel u:r_ecord ($d, $c)" "$here/data/nets-d$d-c$c.txt" &
  done; done
  wait
fi
if [ "$phase" != nets ]; then
  cp "$here"/data/nets-d*-c*.txt "$work/data/"
  for d in 1 2; do for c in 1 2 3; do for k in 1 2 3; do
    job "graphs-d$d-c$c-k$k" measures "r_avel u:m_easure ($d, $c, $k)" "$here/data/graphs-d$d-c$c-k$k.txt" &
  done; done; done
  wait
fi
{
  echo "# The offline runs of topology-and-dimension, part 2: train/graphs.sh, from topology-graphs.xtl."
  echo "xetal_ml = $(cat "$root/XETAL_ML_COMMIT")"
  echo "xetal_libraries = $(cat "$root/XETAL_LIBRARIES_COMMIT")"
  echo "model = $(sed -n '1,/^# -- end of the model/p' "$program" | git -C "$root" hash-object --stdin)  # topology-graphs.xtl up to the end of the model"
  echo "measures = $(sed -n '1,/^# -- end of the measures/p' "$program" | git -C "$root" hash-object --stdin)  # topology-graphs.xtl up to the end of the measures"
  echo "# seconds per job on the machine that made them (not a result: the jobs ran at once)"
  sort "$log" | sed 's/^/# /'
} > "$here/data/graphs-runs.txt"
