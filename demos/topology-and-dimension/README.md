# Topology and dimension: can a flow unlink two rings?

Two rings of points in three dimensions, linked like two links of a
chain, one class each. No flat sheet can have one ring on each side.
Part 1 asks whether a learned map can move the points so that one can:
a flow in three dimensions, the same flow given a fourth dimension,
or a ReLU network that may fold space, each followed by the same
plane, at one budget. Part 2 follows a Swiss roll and the same rings
through a small ReLU network layer by layer, as neighborhood graphs,
and asks whether their change looks like Ricci flow and is the
learning's. Live at
[softwarewrighter.github.io/X_eTaL-manifolds/topology-and-dimension](https://softwarewrighter.github.io/X_eTaL-manifolds/topology-and-dimension/)
(part 2 at `?part=2`).

## The question

Can a network that bends space smoothly, and can be undone, pull two
linked rings apart? A classifier here is a map of the points followed
by a plane. If the map is a flow in the data's own three dimensions,
it is invertible, and topology says it cannot unlink the rings. Give
the flow a fourth dimension, or use a network whose layers may fold,
and that argument no longer applies.

Part 2: as a trained network carries its data through its layers,
does the shape of the data change in a way we can name, and is that
change the learning's or would any network make it?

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

Part 2: after each layer the 100 training points are joined to their
k nearest (a k-nearest-neighbor graph, built in all eight of the
layer's coordinates). Each graph gives the pieces each class makes,
the share of edges between the classes, and each edge's Forman
curvature 4 - deg u - deg v + 3 t (t the triangles on the edge), a
point's curvature the mean of its edges'. Hehl, von Renesse and Weber
(Neural Feature Geometry Evolves as Discrete Ricci Flow, 2025, read
at source with their code) correlate, point by point over the layers,
that curvature with how many hops its neighbors move away at the next
layer: negative is what Ricci flow would give.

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

Part 2's idea is a measure beside its controls: any network that
separates two classes pulls each together, so a contraction could
follow the labels alone. The same networks untrained, and trained to
the same budget on shuffled labels, say what the coefficient is
without learning the data's shape.

## What this is, and is not

It tests part 1 of H6 (`docs/research-questions.md`), as written
before the run. It is not a study of how to train any of these: one
budget, one optimizer, one rate, nothing tuned per model. Part 2
tests part 2 of H6 as written before the run; it is a toy, 100 points
and eight units per layer, and a result about this scale.

## The intuition

Two linked rubber rings can be stretched, twisted and squeezed without
cutting, and stay linked: that is the flow in three dimensions. A
fourth direction, at right angles to all three, lets one ring be
lifted clear of the other, as lifting a coin off a drawing of a chain
frees the drawn links: the augmented flow. A ReLU layer may squash
part of space flat, which no rubber can do.

Part 2: each point holds hands with its nearest neighbors; a crowd
whose neighbors also hold hands with each other is tightly knit
(positive curvature), a chain or a bridge between crowds loosely knit
(negative). Ricci flow pulls the tightly knit crowds in closer.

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
- Part 2's network: H_i = max(0, H_(i-1) W_i + b_i) for six layers
  of 8 units (the input padded to 8 with zeros), the plane on H_6;
  401 numbers trained; its gradient checked against central
  differences.
- The expansion eta_l(x): the mean over x's neighbors y at layer l of
  d_(l+1)(x, y) - 1, d the hops in the next layer's graph. The
  coefficient of x: the correlation of K_l(x) and eta_l(x) over l = 0
  to 5. A point with a neighbor out of reach at the next layer is left
  out, as in the paper's code.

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

Part 2: a Swiss roll of 200 points (scaled by 1/7, noise 0.05) cut
into its inner and outer half, and the linked rings (noise 0.1), half
trained on; trained (Adam, rate 0.01, 1500 epochs), untrained (the
same seeded start), and trained on shuffled labels; five seeds; each
network's seven graphs at k = 5 (the paper's five percent), 10 and
20. Written before the run: it counts for H6 if the coefficient is
negative after training on most points and clearly below both
controls; against it if it is as negative for the untrained or
shuffled networks; a coefficient that depends on k more than on
training leaves it open.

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

Part 2's 20 trainings take about two minutes with four jobs at once,
and the 90 networks' graphs half a minute with eighteen:
`train/graphs.sh` (`just train topology-and-dimension graphs`) runs
the program cut after its model, then after its measures, into
`data/nets-dD-cC.txt` (weights and the loss every 50 epochs) and
`data/graphs-dD-cC-kK.txt` (37 numbers per network and k);
`data/graphs-runs.txt` names the commits and the two parts of the
program, and a test checks both still hash to it. The command line
trains one network again for 50 epochs and measures one network's
graphs again, both equal to their records; the page draws any layer
from the recorded weights and measures any network's graphs again.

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

[`topology-graphs.xtl`](topology-graphs.xtl), part 2: the settings;
the data (`u:r_oll`, `u:d_ata`, `u:s_huffle`); the network
(`u:f_orward`, `u:b_ack`, `u:s_tart`, `u:t_rain`) and its record, to
the end of the model; the graph (`u:k_nn`), its curvature
(`u:f_orman`), the pieces and the cut, `u:g_raphs` and `u:m_easure`,
to the end of the measures; then the records read back
(`u:b_lock`, `u:s_ummaries`), a layer for the picture (`u:p_icture`)
and one network measured again (`u:a_gain`); nine checks.

## How it works

The program composes this repository's Kit (`r_ings`, new at this
step, `u_niform`, `n_ormal`) with X_eTaL-ML's Optim (`a_dam`) and
X_eTaL-libraries' Matrix (`m_ul`, `d_et`) and Check; every accuracy,
determinant, point and loss the page shows is printed by it. The page
runs the same core in the browser and lays out what it prints.
Part 2 adds Manifold's `r_icciExpansion` and `r_icciCoefficient` (new
at this step), Graphs' `s_hortest` and `c_omponents`, Learn's `p_ca`
(for drawing only) and Manifold's `r_ollPoints`.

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
- Against what was written before the run, neither condition held:
  not the one for H6 (the three-dimensional flow is not near the plane
  alone, and the other two do not read the rings whole on every seed),
  nor the one against (the flow reads them whole on no seed). The
  argument holds read narrowly, at a cost of a few points of 1000 at
  this budget. On seed 1 the four-dimensional flow's smallest
  determinant is 1.0000: none of its steps shrank volume at a point
  measured (over the five seeds, 0.14). The verdict, with part 2, is in `docs/experiments.md`.

Part 2, over five seeds (measured; the coefficient's mean over the
points kept, then its mean over the seeds, smallest to largest):

| data, k | trained | untrained | shuffled labels | trained below untrained, below shuffled (seeds of 5) |
| ------- | ------- | --------- | --------------- | ---------------------------------------------------- |
| roll, 5 | -0.374 (-0.451 to -0.254) | -0.363 (-0.442 to -0.259) | -0.259 (-0.354 to -0.143) | 2, 5 |
| roll, 10 | -0.424 (-0.576 to -0.327) | -0.421 (-0.556 to -0.289) | -0.255 (-0.323 to -0.180) | 2, 5 |
| roll, 20 | -0.501 (-0.582 to -0.444) | -0.499 (-0.660 to -0.321) | -0.229 (-0.370 to -0.107) | 3, 5 |
| rings, 5 | -0.303 (-0.422 to -0.153) | -0.236 (-0.308 to -0.142) | -0.138 (-0.403 to 0.588) | 4, 2 |
| rings, 10 | -0.350 (-0.460 to -0.253) | -0.304 (-0.362 to -0.259) | -0.106 (-0.397 to 0.671) | 2, 4 |
| rings, 20 | -0.514 (-0.640 to -0.245) | -0.447 (-0.658 to -0.274) | -0.077 (-0.408 to 0.652) | 3, 5 |

At the last layer (k = 5, mean of five seeds), the pieces of the two
classes added and the share of edges between them: roll trained 2.2
and 0.002, untrained 11.2 and 0.392, shuffled 11.2 and 0.402; rings
trained 2.4 and 0.001, untrained 7.2 and 0.223, shuffled 8.0 and
0.347. Every trained network reads all its training points; held out
0.88 to 1.0.

- Against H6 as written: the untrained networks' coefficient is
  about as negative as the trained ones' (the trained below it on 2
  to 4 seeds of 5, the ranges overlapping), so at this scale it does
  not tell learning from none. It is less negative after shuffled
  labels.
- Open as well: it moves more from k = 5 to 20 (by 0.13 to 0.21)
  than from untrained to trained (by at most 0.07).
- The topology does separate the conditions at k = 5: trained
  networks end with each class in about one piece and almost no edge
  between the classes; the controls leave the classes in many pieces
  and mixed. At k = 20 every condition keeps each class nearly whole.

## Beyond this page

- How short the arc the three-dimensional flow must misread becomes as
  the budget or the field grows: measurable, not measured.
- A field held during training to a stretch below 1/s would make
  every step provably one-to-one everywhere; here the bound is only
  measured.
- Wider and deeper networks, toward the paper's, would say whether
  the untrained coefficient comes near 0 there, as the paper reports.
- A coefficient with the vertex's degree taken out would test the
  first suspect for a negative coefficient without learning.
- Ollivier-Ricci curvature, the paper's main one, is not measured.

## Run it

```bash
just run topology-and-dimension       # its sections and checks, from the records
just train topology-and-dimension     # the 40 offline runs, into data/
just train topology-and-dimension graphs  # part 2's offline runs
just show topology-and-dimension      # as a notebook
just test-demo topology-and-dimension # CLI baseline, web tests, wasm build, browser check
just serve topology-and-dimension     # the page on port 3285
```

## Summary

Two linked rings were read by a plane after four kinds of map at one
budget on five seeds. The plane alone read two thirds of them; the
three maps read 95 to 100 percent of the whole rings, the
three-dimensional flow every point on no seed and the other two every
point on one seed each; one three-dimensional flow folded space. A
Swiss roll and the rings were then followed through a ReLU network
layer by layer: trained networks join each class into one piece and
pull the classes apart, untrained and shuffled-label ones do not, and
the Ricci-flow coefficient is as negative untrained as trained: a
null result for it as a measure of learning at this scale.

## Next

The verdict on H6, both parts read together, is in
`docs/experiments.md`: against its second half, its first half not met
as written either way. Then low-rank weight updates as subspaces (H7).

## Workarounds

- The flow unrolled and its gradient are X_eTaL-ML's by GM6: written
  out in the program, as dynamics-explorer's are.
- Many small determinants at once are X_eTaL-libraries' Matrix's by
  GL14: `u:d_ets`, written out (Matrix's `d_et` one matrix at a time
  takes seconds for the page's thousands).
- The split is X_eTaL-ML's by GM5: written out (`u:s_plit`).
- A graph's Forman curvature is X_eTaL-libraries' Graphs' by GL13:
  written out (`u:f_orman`).
- The training record is X_eTaL-ML's by GM5: written out
  (`u:r_ecord` in both programs).
- The k-nearest-neighbor graph is X_eTaL-libraries' Graphs' by GL15:
  written out (`u:k_nn`).
