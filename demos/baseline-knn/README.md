# Baseline: nearest neighbors

The row every comparison of the first hypothesis is set against: k
nearest neighbors under the straight-line distance, the distance a
model uses when no geometry has been chosen, on the three data sets of
the experiment kit, each split the same seeded way, each run's
accuracy and cost recorded in the same short record for every run.
Live at <https://softwarewrighter.github.io/X_eTaL-manifolds/baseline-knn/>.

## The question

Before any geometry is chosen: how well does the plainest method, the
nearest neighbors by the straight line through the room, classify
three data sets built with a known structure (flat clusters,
directions, a tree)? And for the tree, how badly does a plain picture
of it keep its distances? Every later comparison is set against these
numbers, on the same data, split and seeds, and says how far it moved
from them.

## Background

A data set here is a matrix of points, one per row, and a label per
row. The experiment kit (the Kit library) makes three from explicit
seeds: flat Gaussian clusters, in the plane and in five dimensions;
classes that differ by direction and not by length; and a tree of 31
nodes, with the distance between any two nodes along the tree and a
plain layout of it in the plane. k nearest neighbors (Learn's) guesses
a held-out point's label from the labels of its k nearest training
points. A run's record is the held-out accuracy, how many points were
held out, how many numbers were trained (none, here) and the
operations counted (one distance per held-out point per training
point, each of d coordinates); runtime is never recorded.

## The idea

Before comparing geometries, fix everything else: the data (three sets
with a known structure, from explicit seeds), the split (a seeded
held-out quarter), the method (k nearest neighbors) and the record
(accuracy, what was held out, numbers trained, operations). Then run
the plainest geometry, the straight line, and write its numbers down.
A later comparison whose accuracy does not rise above this row on the
same data has a null result, and says so.

## What this is, and is not

An introduction (`intro = true`): the baseline row, one choice of
geometry. It is a small machine-learning run (nearest neighbors
classifies held-out points), not a trained model; the geometries it is
set against are representation-explorer's. The points, guesses and
numbers are measured; the tree's layout is analytical (placed by a
formula, not fitted).

## The intuition

Three kinds of structure a data set can have: blobs (the flat
clusters), directions (points that point the same way but are near or
far from the middle), and a family tree (where two cousins in
different branches can sit side by side on a flat page the tree is
drawn on and still be far apart in the tree). The straight line
through the room follows the blobs, mixes the lengths into the
directions, and on the tree's page disagrees with the tree: this page
measures each.

## The mathematics

k nearest neighbors: for a held-out point x, the k training points
with the smallest straight-line distance sqrt(sum (x_i - y_i)^2); the
label most of them have is the guess; accuracy is the share of
held-out points guessed right. The record also counts the operations:
one distance per held-out point per training point, each of d
coordinates. Distortion of a layout against the tree's distances: over
the pairs of nodes, the mean and the worst of |d_layout / d_tree - 1|
(this repository's Manifold library, `d_istortion`): 0 when every
distance is kept, 1 for a pair twice as far as it should be, 0.5 for
one half as far. One held-out point is worked in full: the first of
the flat clusters in the plane, its five nearest training points
(distances, rows, labels), the votes and the guess, all printed.

## What is compared

An introduction (`intro = true`): one method, the straight line, on
three sets. The only comparison made here is on the directional set:
the same points with their lengths dropped (put onto the unit sphere),
still under the straight line, against the points as they are. The
record rows (accuracy, held out, numbers trained, operations), all
measured:

| Set | Points | Accuracy | Held out | Trained | Operations |
| --- | ------ | -------- | -------- | ------- | ---------- |
| flat, plane (3 clusters of 40, spread 1.6, seed 1) | 120 | 0.900 | 30 | 0 | 5400 |
| flat, five dimensions (4 of 30, spread 1.6, seed 2) | 120 | 0.967 | 30 | 0 | 13500 |
| directions (4 of 40, cone 0.6, lengths 0.5 to 2, seed 5) | 160 | 0.750 | 40 | 0 | 14400 |
| the same, lengths dropped | 160 | 0.775 | 40 | 0 | 14400 |
| the tree's layout (depth 4, branching 2; k = 3) | 31 | 1.000 | 7 | 0 | 336 |

The tree's layout keeps the tree's distances badly: distortion 0.179
on average over the pairs and 0.805 for the worst pair, nodes 16 and
31: 1.561 apart on the page and 8 steps apart along the tree, near on
the page and far in the tree (printed by the program): the numbers
the hyperbolic disk is set against. Its
nearest-neighbor accuracy is 1.0 because the layout puts each branch
in its own half of the plane, which says nothing about distances.

## The run

Five runs of nearest neighbors, one per row of the table above, each
on the held-out quarter of its set under the same split seed (11),
k = 5 (k = 3 on the tree's 31 nodes). Nothing is trained: nearest
neighbors keeps the training points and learns no number, which the
record says (numbers trained: 0).

## The program

`baseline-knn.xtl`: the kit written out (`u:s_plit`, a seeded
held-out quarter; `u:r_un`, one run and its record; `u:c_ompare`, two
records and their difference; `u:c_hords`, pairwise distances), then
the runs, each checked with Check against what the data's structure
promises, and the record of every run as one table at the end.

## How it works

The split: the grade of n seeded uniform numbers is a seeded order of
the rows; the first quarter is held out. The run: Learn's `k_nn` on
the training rows, applied to the held-out rows; accuracy is the
share guessed right. The record is a vector of four Floats; the
comparison is three rows (a, b, b less a). The distortion: the
straight-line distances between the layout's points, against the
tree's distances, by Manifold.

## Results

The table above, from `reg/cli-baseline-knn.out`: 0.900 and 0.967 on
the flat sets, 0.750 on the directions and 0.775 with their lengths
dropped (one held-out point of 40 apart, on one split seed: within
what one point can move, so nothing is read from it), 1.000 on
the tree's layout whose distortion is 0.179 on average and 0.805 at
worst. These are the first row of the H1 table
(`docs/experiments.md`); nothing is compared across geometries yet,
so nothing counts for or against H1 here.

## Beyond this page

The directional set's one-point difference is not yet the sphere's own
distance (the angle), only the straight line between unit points;
representation-explorer measures the angle (H1's first test). The
tree's layout is a picture, not an embedding fitted to its distances;
fitting one in the plane, on the sphere and in the Poincare disk at
the same dimension, and measuring each distortion, is
representation-explorer, part 2 (after Nickel and Kiela 2017 and Gu et al.
2019, `docs/papers.md`).

## Run it

```bash
just run baseline-knn       # the runs, with their checks
just test-demo baseline-knn # the baseline
```

## Summary

Nearest neighbors by the straight line gets 90 and 97 percent of the
flat clusters (two different data sets, not compared with each other),
75 percent of the directions (77.5 with the lengths dropped, one
held-out point apart on one seed), and every
node of the tree's layout; the layout keeps the tree's distances to
within 18 percent on average and 80 percent at worst. These are the
H1 table's first row (`docs/experiments.md`). What it does not show:
anything about a chosen geometry; representation-explorer runs the
same sets, split and seeds on the sphere and in the Poincare disk.

## Next

All live: representation-explorer, part 1, the sphere's distance
against the straight line on the directional and the flat sets, with
this page's rows as the baseline, and part 2, the plane, the sphere
and the Poincare disk fitted to the tree; optimization-explorer,
mhc-explorer and dynamics-explorer, each in two parts; manifold-tour
and sphere-hello, the introductions.

## Workarounds

- The split, the run's record and the comparison are X_eTaL-ML's by
  the plan's G3 (ask GM5, `docs/xetal-ML-asks.md`, beside
  X_eTaL-fine-tuning's FM7) and are written out in the program, three
  short functions, until it lands.
- Pairwise straight-line distances (`u:c_hords`) are X_eTaL-libraries'
  (GL1), written out as in sphere-hello.
