# Topology and dimension: can a flow unlink two rings?

Two rings of points in three dimensions, linked like two links of a
chain, one class each. No flat sheet can have one ring on each side.
Part 1 asks whether a learned map can move the points so that one can:
a flow in three dimensions, the same flow given a fourth dimension,
or a ReLU network that may fold space, each followed by the same
plane, at one budget. Live at
[softwarewrighter.github.io/X_eTaL-manifolds/topology-and-dimension](https://softwarewrighter.github.io/X_eTaL-manifolds/topology-and-dimension/).

## The question

Can a network that bends space smoothly, and can be undone, pull two
linked rings apart? A classifier here is a map of the points followed
by a plane. If the map is a flow in the data's own three dimensions,
it is invertible, and topology says it cannot unlink the rings. Give
the flow a fourth dimension, or use a network whose layers may fold,
and that argument no longer applies.

## Background

Ring 1 lies flat round the origin; ring 2 stands up through ring 1's
middle (Kit's `r_ings`). Each training point has a little noise; each
ring is a class. As the easy case, ring 2 is moved away, apart. A
flow here is a small network used as a vector field, v(z) = W2
tanh(W1 z + b1) + b2, and each point is carried along it by 10 Euler
steps z -> z + 0.1 v(z). Whether a map can be undone near a point is
measured by its Jacobian determinant there: above 0 it can, at 0 a
direction is lost, below 0 space is folded over. The plane at the
end is a logistic classifier trained with the map on the
cross-entropy of the labels.

## The idea

The argument is Dupont, Doucet and Teh's (Augmented Neural ODEs,
2019, read at source): if an invertible map of three-dimensional
space put the rings on opposite sides of a plane, undoing it would
give a smooth sheet with one ring wholly on each side, and linked
rings have no such sheet. So a flow in three dimensions whose every
step can be undone must misread at least a piece of the whole rings
(a step too large for its field can fold space, and then the argument
does not hold). That is a statement about the
whole rings, not about finitely many points, which a smooth map can
carry almost anywhere: accuracy is measured on the whole rings too
(1000 points evenly spaced, no noise). An added coordinate (the
augmented flow) gives room to lift one ring off the other; a ReLU
layer can flatten whole regions and is not bound by the argument.

## What this is, and is not

It tests part 1 of H6 (`docs/research-questions.md`), as written
before the run. It is not a study of how to train any of these: one
budget, one optimizer, one rate, nothing tuned per model.

## The intuition

Two linked rubber rings can be stretched, twisted and squeezed without
cutting, and stay linked: that is the flow in three dimensions. A
fourth direction, at right angles to all three, lets one ring be
lifted clear of the other, as lifting a coin off a drawing of a chain
frees the drawn links: the augmented flow. A ReLU layer may squash
part of space flat, which no rubber can do.

## The mathematics

- The logit is a'z + c for the mapped point z, read as ring 2 when
  above 0. The plane alone: z = x (4 numbers). The flow in three
  dimensions: 10 steps z -> z + 0.1 v(z), v of 5 hidden units (42).
  The flow in four: x lifted to (x, 0), then v in four dimensions
  with 4 hidden units (45). The ReLU network: z = max(0, W2 max(0, W1
  x + b1) + b2), four units per layer (41).
- The loss: the mean of log(1 + e^logit) - t logit, t 1 for ring 2.
  Its gradient through the plane and every step, last first, is
  checked against central differences.
- The Jacobian of a step: I + s W2 diag(1 - a^2) W1, a the hidden
  values at the point; its determinant at every point of the whole
  rings and every step. A ReLU layer's: diag(on) W, its determinant
  det W times the product of on (0 wherever a unit is off); the first
  layer, three to four, has the volume factor sqrt(det(J'J)) instead.
- A step is one-to-one everywhere if s times the field's largest
  stretch is below 1; s |W1| |W2| (root sums of squares) is an upper
  limit of that, a guarantee only below 1.
- Worked in full (analytical): v(z) = (z2, -z1, 0), s = 0.1: the
  determinant of I + 0.1 A is 1 x (1 x 1 - 0.1 x (-0.1)) = 1.01.

## What is compared

The same data for every model on a seed: 100 points per ring, noise
0.1, a quarter held out by a seeded order; the whole rings, 500
evenly spaced points per ring with no noise. The same budget: Adam
at the rate 0.05 for 1000 epochs over all the training points, from
seeded starts; five seeds; the rings linked and apart. The control
is the plane alone. The budget was first 300 epochs; at 300 the
losses of the four-dimensional flow and the ReLU network had not
settled (up to 0.13), so it was raised to 1000 for every model before
anything was recorded: chosen after a look at the runs, and said so.

Written before the run (H6): it counts for the hypothesis if the
three-dimensional flow stays near the plane alone while its maps stay
invertible, the augmented flow and the ReLU network separate the
linked rings on every seed, and all three separate the rings apart;
against it if the three-dimensional flow separates the linked rings
while its maps stay invertible.

## The run

The 40 trainings take about four minutes of one processor, so
`train/train.sh` (`just train topology-and-dimension`) runs them
offline, eight jobs at once, by the same program cut after its model,
into `data/rings-lL-mK.txt` (each run's weights and its loss by
epoch); `data/runs.txt` names the commits and the program, and a
test checks the program's model still hashes to it. The page and the
command line read the records back and measure every run from its
weights; the command line trains one run again in full and another
for its first 20 epochs and checks both equal their records, and the
page trains any run again for its first 20 epochs.

## The program

[`topology-and-dimension.xtl`](topology-and-dimension.xtl): the
settings; the data (`u:d_ata`, from Kit's `r_ings`, the split); the
plane (`u:l_ogits`, `u:l_oss`, `u:r_eadoutBack`); the flows
(`u:f_ield`, `u:f_low`, `u:f_ieldBack`, `u:f_lowBack`); the ReLU
network (`u:r_elu`, `u:r_eluBack`); the plane alone; training by
Optim's Adam (`u:t_rain`) and a record (`u:r_ecord`), to the end of
the model. Then the determinants (`u:d_ets`, `u:f_lowDets`,
`u:f_lowBound`, `u:r_eluDets`), the records read back, the measures
(`u:m_easure`, `u:b_lock`, `u:s_ummary`), the rings map by map
(`u:s_tates`) and a run's first epochs again (`u:a_gain`); then the
printed sections and seven checks.

## How it works

The program composes this repository's Kit (`r_ings`, new at this
step, `u_niform`, `n_ormal`) with X_eTaL-ML's Optim (`a_dam`) and
X_eTaL-libraries' Matrix (`m_ul`, `d_et`) and Check; every accuracy,
determinant, point and loss the page shows is printed by it. The page
runs the same core in the browser and lays out what it prints.

## Results

The linked rings, over five seeds (measured):

| model | held-out accuracy | whole rings' accuracy | whole rings' points wrong (of 1000) | smallest determinant |
| ----- | ----------------- | --------------------- | ----------------------------------- | -------------------- |
| the plane alone | 0.644 (0.56 to 0.72) | 0.667 | 333 to 334; none on 0 of 5 seeds | (no map) |
| flow, 3 dimensions | 0.944 (0.88 to 0.98) | 0.986 (0.970 to 0.997) | 3 to 30; none on 0 of 5 | -0.056 (below 0 at 3 percent of the points, one seed) |
| flow, 4 dimensions | 0.972 (0.90 to 1.0) | 0.983 (0.965 to 1.0) | 0 to 35; none on 1 of 5 | 0.142 |
| ReLU network | 0.956 (0.90 to 1.0) | 0.968 (0.950 to 1.0) | 0 to 50; none on 1 of 5 | 0 (at 93 to 100 percent of the points) |

The rings apart: every model reads every held-out point and every
point of the whole rings on every seed.

- The three-dimensional flow reads 97.0 to 99.7 percent of the whole
  linked rings, far from the plane alone's two thirds: by H6's
  written criterion it does not stay near chance. It reads all of
  them on none of the five seeds, which is what topology requires of
  an invertible map; the four-dimensional flow and the ReLU network
  each read all of them on one seed of five.
- On four seeds the three-dimensional flow's determinants are above
  0 at every point of the whole rings and every step; on one, a step
  folds space at 3 percent of the points. Its bound s |W1| |W2| is 5
  to 7 on the linked rings (and about 1.7 on the rings apart), above
  1, so the bound guarantees no step one-to-one everywhere.
- What the counts mean for H6 (the flow separating the samples while
  invertible at them, not the whole rings) is the saga review's to
  read; the measurements are in `docs/experiments.md`.

## Beyond this page

- How short the arc the three-dimensional flow must misread becomes as
  the budget or the field grows: measurable, not measured.
- A field held during training to a stretch below 1/s would make
  every step provably one-to-one everywhere; here the bound is only
  measured.
- Part 2 (step topology-graphs): each layer's neighborhood graph and
  its Forman curvature, trained against untrained and shuffled
  labels.

## Run it

```bash
just run topology-and-dimension       # its sections and checks, from the records
just train topology-and-dimension     # the 40 offline runs, into data/
just show topology-and-dimension      # as a notebook
just test-demo topology-and-dimension # CLI baseline, web tests, wasm build, browser check
just serve topology-and-dimension     # the page on port 3285
```

## Summary

Two linked rings were read by a plane after four kinds of map at one
budget on five seeds. The plane alone read two thirds of them; the
three maps read 95 to 100 percent of the whole rings, the
three-dimensional flow every point on no seed and the other two every
point on one seed each; one three-dimensional flow folded space. What
this means for H6 is the review's.

## Next

Part 2 (step topology-graphs): the rings and a Swiss roll followed
layer by layer as neighborhood graphs, with their curvature.

## Workarounds

- The flow unrolled and its gradient are X_eTaL-ML's by GM6: written
  out in the program, as dynamics-explorer's are.
- Many small determinants at once are X_eTaL-libraries' Matrix's by
  GL14: `u:d_ets`, written out (Matrix's `d_et` one matrix at a time
  takes seconds for the page's thousands).
- The split is X_eTaL-ML's by GM5: written out (`u:s_plit`).

