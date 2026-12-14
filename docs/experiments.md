# Experiments

The results tables of the hypotheses (`docs/research-questions.md`),
one row per run, every number from a reg-rs baseline of the demo named
(`demos/<slug>/reg/`), with its null results where a geometry cost
more and helped nothing (plan, principle 3). Begun by step
experiment-kit with the baseline row; the explorers add theirs.

## The verdicts at a glance

Each hypothesis's test, what counts for and against it and what is
held equal were written in `docs/research-questions.md` before its
first run; the sections below give the tables. Everything is at toy
scale (tens to hundreds of points, at most a few hundred weights, one
to three seeds): nothing here says what happens in a large model.

| Question | Verdict in plain words | Null results | Reproduce |
| -------- | ---------------------- | ------------ | --------- |
| H1: a geometry matching the data's structure helps a representation | Partly. On the clusters the matching flat space scores higher and the crossed sphere costs (for H1). On the directions the sphere gains one held-out point of 40 under nearest neighbors (within one point) and ties under a network (against, by the rule). On the tree the Poincare disk keeps distances with the least distortion on every start, but within the spread over starts of the plane (against, by the letter of the rule). | the directions under a network; the tree's distortion margin against the plane | `just run baseline-knn`; `just run representation-explorer` and `just run representation-explorer representation-hyperbolic.xtl` (presets `presets/*.txt`) |
| Optimization (the area's question: does the metric of a step change the path and the cost?) | Yes on the path and the step count, on one fixed loss and on a small model with one input badly scaled; no in multiplies on well-scaled data, where the natural step's fewer steps cost more in all. | the natural step and the diagonal on clean data | `just run optimization-explorer` and `... optimization-training.xtl` (`presets/metrics.txt`, `presets/training.txt`) |
| H2: a constraint on a transformation keeps a deep network stable | First half holds: free mixing's gain grows with depth (272 at 32 layers) while doubly stochastic and orthogonal stay within [0.5, 2]. Second half holds against free mixing (which stopped training at 16 and 32 layers) and is open against the plain residual: no constraint differed beyond the seeds' range but the orthogonal stack's accuracy at 8 layers, by one point of 18. | the constraints against the plain residual at this scale | `just run mhc-explorer`; `just run mhc-explorer mhc-depth.xtl` (records `data/`, remade by `just train mhc-explorer`) |
| Dynamics (the area's question: does the kind of field, and how it is stepped, decide whether a state settles?) | Yes for these linear fields and this game: a field from a loss has no curl and a zero loop sum and its plain steps settle; the rotation and the two-player game, stepped plainly, spiral out; taking turns stays bounded, a look-ahead step settles. A learned field held to the sphere keeps every state on it at 1.3 times the multiplies, with the same held-out accuracy as a flat one. | holding a learned flow to the sphere, for accuracy | `just run dynamics-explorer`; `just run dynamics-explorer dynamics-flows.xtl` (records `data/`, remade by `just train dynamics-explorer`) |
| H3: geometry learned with the model | Not tested in this saga. What the explorers suggest for it is in its section. | | |
| H4: independently trained models' keys are related by a rotation and a scale | Against, as written, at toy scale (five seeds). A condition against, written before the run, is met: with three whole answers held out of the fit no map gives back a fact (0 of 25), so the map carries answers, not representations. With six facts held out (their answers in the fit) the rotation gives back 21 of 26 against the controls' 2.2 at most. The two networks' geometry agrees beyond random controls, but no more than the answers alone explain: each fact's nearest fact is its answer's partner in both, and each network's span lies nearer the span of the answers (0.26 to 0.75 for the donor) than the two networks lie to each other (0.80 to 1.23). Ridge gives back as much (22 of 26): no sign that the rotation is the right map rather than one that works. One-hot subjects with two facts per answer may be why; that is not tested. | ridge against the rotation (one fact apart over five seeds); every map with whole answers held out | `just run platos-key` (part 1) and `just run platos-key platos-transfer.xtl` (part 2; records `data/`, remade by `just train platos-key`) |
| H5: a subspace is learned best as a point of the Grassmann manifold | Partly, at toy scale: for it on the exact problem, against it from noisy samples. Exact (part 1): the unrepaired flat step lost its plane on all 15 starts; the steps held to the manifold took fewer steps than the repaired flat step at one rate and at each one's fewest on a grid of four (24 to 33 against 41 to 56 on the middle gap); the exponential map and the QR retraction within one step of each other; but on the narrow gap the Riemannian steps did not all arrive in 200 steps (only conjugate gradient did), and in multiplies the QR retraction and the repaired step overlap. Noisy samples (part 2): Oja's rule, the Riemannian step with no retraction, settled as close as the Riemannian steps, within the smallest spread over seeds on every gap at both rates (a condition against, as written), and the repaired flat step settled nearer than the QR retraction on all 30 pairs. Putting the plane back on the manifold bought fewer steps on the exact gradient and nothing measurable under noise. | part 2: the Riemannian steps against Oja's rule and the repaired flat step | `just run grassmann-pca`; `just run grassmann-pca grassmann-stream.xtl` (records `data/`, remade by `just train grassmann-pca`) |
| H6: what a layer may do to a shape (bend, separate, add a dimension) decides what it can learn | Against its second half; its first half as written not met either way. Part 1 (linked rings): the three-dimensional flow read 97.0 to 99.7 percent of the whole rings, not near the plane alone's two thirds (the condition for, not met), and all of them on no seed (the condition against, not met); the four-dimensional flow and the ReLU network read them all on one seed each (the condition for, "on every seed", not met). The topological argument holds read narrowly (no flow with no fold at a point measured read the rings whole) but at this budget it costs the flow a few points of 1000, and training limits the other two as much. Part 2 (graphs through a ReLU network): the local Ricci-flow coefficient is as negative untrained (a condition against, as written) and moves more with k than with training (open, as written): a null result for it as a measure of learning, with Forman curvature, eight units, six layers and five seeds. What separates trained networks from the controls is the topology of the graphs at k = 5 (each class in about one piece, almost no edge between the classes), not the coefficient. | part 1: the added dimension and the ReLU network against the three-dimensional flow, on accuracy; part 2: the trained network against the untrained and shuffled-label ones, on the coefficient and the graph's pieces | `just run topology-and-dimension` and `just run topology-and-dimension topology-graphs.xtl` (records `data/`, remade by `just train topology-and-dimension` and `... graphs`) |
| H7: a low-rank weight update is a subspace and its coefficients, and the subspace is what is learned | For, at toy scale, by tests that are weak here. Part 1 (a rank-2 update of a frozen 8 by 8 layer, five starts): free factors, the Stiefel basis and the Grassmann step reached the same loss (0.031133, the least of rank 2) and the same plane, within 8e-4 of the closest one's at 400 steps, their factors differing (the balance 1.4 and 4.0 for two free starts in different gauges, 3.06 for the constrained ways; \|B'B - I\| 1.8 and 3.8 against 0); a fixed random plane stayed at the loss its plane allows (3.34): as written for H7. But the closest plane of rank 2 is unique here, so the loss forces the agreement; the two-layer model where it need not was not run. The ways differed in speed (17 to 30 steps to 0.1% of that loss for a growing rank, 64 to 120 for the Grassmann step, 111 to 277 for free factors). Part 2 (30 tasks, ten sharing a plane, five repetitions): the shared-subspace procedure on the trained updates finds the plane from the ten that share (two directions hold 0.9992 to 0.9994 of the variance, 0.016 to 0.023 from the plane) and not from tasks that share nothing or untrained updates, twenty or ten of them (0.40 to 0.56, 1.16 to 1.88 from it, random planes 1.60): as written for H7. Mixed ten among twenty, 0.31 to 0.63 from it, and the paper's rule (tau = 0.9) keeps 5 directions there, not the 2 shared; on the factors B alone the answer moved with a change of gauge (0.09 to 0.69), on the updates it did not. The sharing is exact and built in, in 8 dimensions: the procedure can tell sharing from none, which does not say real adapters share. | part 1: the plane is forced by a unique minimum, so agreement on it does not test the claim where it could fail; part 2: the sharing is exact and built in, in 8 dimensions | `just run geometric-weight-updates` |

Every command reproduces its numbers exactly: the programs are
deterministic (fixed seeds, presets as data), the reg-rs baselines
pin their output, and the three demos with offline trainings check their
records by training again.

## H1: a geometry that matches the data's structure helps a representation

The three data sets of the kit (`libs/Kit`), split the same seeded way
(the held-out quarter, split seed 11), k = 5 nearest neighbors (k = 3
on the tree). Accuracy is held-out accuracy; distortion is Manifold's
(the mean over pairs, the worst pair) against the data's own
distances. All measured.

| Data | Space | Method | Accuracy | Distortion | Cost (operations) | Demo | Note |
| ---- | ----- | ------ | -------- | ---------- | ----------------- | ---- | ---- |
| flat, plane (seed 1) | flat | k-NN, straight line | 0.900 | | 5400 | baseline-knn | the baseline row |
| flat, five dimensions (seed 2) | flat | k-NN, straight line | 0.967 | | 13500 | baseline-knn | |
| directions (seed 5) | flat | k-NN, straight line | 0.750 | | 14400 | baseline-knn | lengths kept, which carry nothing |
| directions (seed 5) | flat, lengths dropped | k-NN, straight line between unit points | 0.775 | | 14400 | baseline-knn | 2.5 points from dropping the lengths; not yet the sphere's own distance |
| tree, depth 4 branching 2 | flat (a plain layout) | k-NN on the layout | 1.000 | 0.179 mean, 0.805 worst | 336 | baseline-knn | the layout's halves give the branch away; its distances are the point |
| flat, plane (seed 1) | flat | k-NN, straight line | 0.900 | 0, 0 (its own distances) | 5400 | representation-explorer | the baseline row again |
| flat, plane (seed 1) | sphere (directions from the origin) | k-NN, the angle | 0.767 | 0.486 mean, 7.491 worst (scale 3.884 fitted) | 5400 | representation-explorer | the sphere costs 0.133: two clusters lie the same way from the origin; counts for H1 |
| flat, plane (seed 1) | flat | network 2-8-3, Adam 0.02, 300 steps | 0.867 | | 2754000 | representation-explorer | loss 1.558 to 0.160; under 0.5 at step 13 |
| flat, plane (seed 1) | sphere | network 2-8-3, the same | 0.767 | | 2754000 | representation-explorer | loss 1.319 to 0.234; under 0.5 at step 28; the sphere costs 0.100; counts for H1 |
| directions (seed 5) | flat | k-NN, straight line | 0.750 | 0.370 mean, 77.975 worst (scale 0.946 fitted) | 14400 | representation-explorer | the baseline row again; the worst pair (94, 152) is two points in nearly the same direction at far-apart lengths: scaled straight-line distance 79 times the angle |
| directions (seed 5) | sphere | k-NN, the angle | 0.775 | 0, 0 (its own distances) | 14400 | representation-explorer | one held-out point of 40 gained; the baseline's lengths-dropped row, since the chord orders unit points as the angle does |
| directions (seed 5) | flat | network 3-8-4, Adam 0.02, 300 steps | 0.750 | | 4896000 | representation-explorer | loss 1.461 to 0.407; under 0.5 at step 203 |
| directions (seed 5) | sphere | network 3-8-4, the same | 0.750 | | 4896000 | representation-explorer | loss 1.452 to 0.507, not under 0.5 in 300 steps; **null result**: a tie, which the rule written before the run counts against H1; why the network tied (a hidden layer can represent a rule that ignores the lengths) and why the flat run's loss fell faster are not measured |

| tree, depth 4 branching 2 | the unit sphere (curvature +1), fitted | k-NN under the angle, k = 3; logistic on the coordinates | 0.429; 0.429 | 0.591 mean, 0.952 worst (fixed scale; 0.602 with the scale forgiven) | 3459600 | representation-explorer, part 2 | 200 steps at rate 50 from seed 31; not under 0.2; the sphere is too small (diameter pi for a tree of diameter 8) and its loss is not fixed by forgiving the scale; three starts 0.591, 0.591, 0.591 |
| tree, depth 4 branching 2 | the plane (0), fitted | the same | 1.000; 0.857 | 0.151 mean, 0.620 worst | 2306400 | representation-explorer, part 2 | under 0.2 at step 24; three starts 0.151, 0.296, 0.151 (spread 0.145: a local minimum) |
| tree, depth 4 branching 2 | the Poincare disk (-1), fitted | the same | 1.000; 0.857 | 0.102 mean, 0.287 worst | 2306400 | representation-explorer, part 2 | under 0.2 at step 29; no step past the rim; three starts 0.102, 0.237, 0.142 (spread 0.135); under the plane on every start, by 0.049, 0.059, 0.009 |
| tree, depth 4 branching 2 | curvature +1/4, +1/16, -1/16, -1/4, -4, fitted | the control | | at step 100: 0.310, 0.175, 0.132, 0.097, 0.337 (the plane's 0.151, the sphere's 0.591, the disk's 0.122 at the same step) | | representation-explorer, part 2 | the lowest row at -1/4 on one start, the rows from -1/16 to -1 within 0.035 (less than the spread over starts); both sides meet at the plane; -4 too much |

What the table says (three geometries by three data sets; part 1 one
run per cell, part 2 three starts): on the clusters the matching space
scores higher and the crossed one costs, under both methods, which
counts for H1; on the directions the sphere gains one point of 40
under nearest neighbors (for H1, within one point) and ties under the
network (against H1, by the rule written before the run); on the tree
the disk keeps the distances with the least distortion and the classifiers tie between the
plane and the disk, which on accuracy is what the rule asks, but on
distortion the plane is within the spread over three starts of the
disk (0.049 against 0.135), which the rule counts against H1: a
**null result** by the letter, with the direction H1 says on every
start. The spread is the fit's local minima (one start of each stopped
far above the others), not the geometry's. The disk on the clusters
and the directions is not run (two cells of nine): a fit of 120 or
160 points would not run in a page.

## Optimization geometry (no hypothesis: the area's question)

Does the metric of a step change the path and the cost? Measured on a
loss whose answer can be seen whole (optimization-explorer, part 1,
step metric-descent; `demos/optimization-explorer/reg/cli-optimization-explorer.out`):
L = (x^2 + 3 y^2) / 2 from (2.3, 1) (loss 4.145), 30 steps, the exact
line search as the step size policy for every ruler.

| ruler G | condition number left | steps to loss under 1e-6 | loss after 1, 5 steps | numbers in G; multiplies per step on P g | note |
| ------- | --------------------- | ------------------------ | --------------------- | ---------------------------------------- | ---- |
| the identity (plain) | 3 | 11 | 0.983; 0.0031 | 0; 0 | first step to (1.282, -0.328), eta 0.4426; every step at right angles to the last |
| diag(a, 1) at a = 1/9, 1/6, 1/3, 1/2, 1, 2, 3, 9 | 3, 2, 1, 1.5, 3, 6, 9, 27 | 9, 7, 1, 5, 11, 18, 22, 29 | after 5: 3.3e-4, 1.3e-5, 0, 4.1e-7, 0.0031, 0.056, 0.121, 0.297 | 1; 2 | the counts fall toward a = 1/3 from both sides; the same condition number (1/9 and 1) does not give the same count (9 and 11) |
| H = diag(1, 3), the bowl's curvature (Newton's direction) | 1 | 1 | 0; 0 | 3; 4 | eta = 1, the floor exactly |

And on the sphere, the leading eigenvector of A = (4 1 0 / 1 3 1 /
0 1 2) (eigenvalue 4.732) climbed to from (1, -1, 1) / sqrt 3 at rate
0.1, 60 steps:

| step | steps to a distance under 1e-4 | distance at the end | off the sphere before repair, farthest; mean | note |
| ---- | ------------------------------ | ------------------- | -------------------------------------------- | ---- |
| the gradient's tangent part, the exponential map (`s_phereDescend`) | 24 | 2.1e-11 | 1.1e-16; 1.9e-18 | lands on the sphere |
| the tangent part, the cheap retraction (`s_phereRetract`) | 24 | 2.2e-11 | 0.045; 0.0027 | the same count and end distance as the exact step: by the rule written before the run, the exact step bought nothing over the cheap one here (a result) |
| a flat step p + 2 eta A p, scaled back | 49 | 1.1e-5 | 0.946; 0.906 | the power iteration on I + 2 eta A; twice the steps. Analytical contraction per step near the eigenvector: 0.822 (flat) against 0.654 (along the sphere), which predict 48 and 22 steps; one rate measured only |

What the tables say: the ruler changed the path and the count and not
the loss; nothing here counts against "downhill depends on the
ruler" (the rule written before the run: the paths coinciding or the
counts within one). The cost is in the ruler's numbers and multiplies,
which on a model with many weights is what decides; part 2 measures
that on a model.

On a model (optimization-explorer, part 2, step metric-training;
`demos/optimization-explorer/reg/cli-optimization-training.out`, 17
checks): a softmax classifier of six weights on the kit's flat
clusters (seed 1, three clusters of 40, spread 1.6; split seed 11, 90
trained on, 30 held out), from all weights 0, 60 steps, each method at
its own rate set before the run (plain 0.5, diagonal 0.5, natural 1,
damping 0.001), target a training loss of 0.35; once with x1 times 20,
once as it is. The cost is counted for what each step forms
(exponentials, divisions and additions not counted, the same per row
for every method).

| data | method | stays under 0.35 from | first under | loss at the end | held-out accuracy | multiplies per step | multiplies to stay under | note |
| ---- | ------ | --------------------- | ----------- | --------------- | ----------------- | ------------------- | ------------------------ | ---- |
| x1 times 20 | plain | not at the end | 54 | 59.6 | 0.533 | 1,080 | | thrashes: updates up to 21.8; at rates 0.05, 0.005, 0.0005 the end losses are 0.731, 0.587, 0.760, none under the target |
| x1 times 20 | diagonal (the Fisher's diagonal) | 4 | 4 | 0.164 | 0.867 | 2,160 | 8,640 | the same as on the data as they are |
| x1 times 20 | natural (the Fisher, solved) | 2 | 2 | 0.163 | 0.900 | 4,428 | 8,856 | the same as on the data as they are |
| as they are | plain | 5 | 5 | 0.211 | 0.767 | 1,080 | 5,400 | |
| as they are | diagonal | 4 | 4 | 0.164 | 0.867 | 2,160 | 8,640 | |
| as they are | natural | 2 | 2 | 0.163 | 0.900 | 4,428 | 8,856 | **null result for the metric**: fewer steps, more multiplies in all |

The Fisher's condition number at the start: 13,906 with x1 times 20,
124 as it is (112 times). Undamped, ten steps from all weights 0, the
largest gap in a predicted probability against the data as they are:
plain 0.96 with x1 rescaled and 0.61 with x1 replaced by x1 + x2;
diagonal 2e-16 and 0.29; natural 2e-16 and 5e-16 (the natural step
ignores any invertible linear rewriting of the inputs, the diagonal
only a rescaling, as the theory says).

What these say, against the rule written before the run (the metric
pays where it stays under the target in fewer multiplies in all than
the plain step): with one input badly scaled the metric paid, since the
plain step did not settle at any of four rates in 60 steps (a rate
between those tried, or more steps, was not run); with the inputs as
they are it did not (8,856 against 5,400 multiplies, under a factor of
two), a null result for it, recorded as one. The accuracies differ by
one or two of 30 held-out points. For softmax regression the Fisher
equals the loss's curvature, so the natural step here is Newton's; in
a network the two differ. A model this small hides the real cost: the
Fisher grows with the square of the weights and its solve with the
cube.

For a metric learned with the model (H3, Saga 2; the research's
G_phi, not built here): the metric that paid here paid by undoing how
the inputs were written, and the cheap fix of writing them to one
scale is the "as they are" rows, where plain gradient descent is the
cheapest in multiplies. A learned metric would have to beat that fix
on a problem where no rescaling of the inputs suffices (a network's
hidden layers, a curvature that changes from point to point), and pay
for its own numbers; that it would start behind is a conjecture, not a
measurement.

## H2: a constraint on a transformation keeps a deep network stable

Part 1, one matrix at a time (mhc-explorer, step mhc-matrices;
`demos/mhc-explorer/reg/cli-mhc-explorer.out`, 20 checks): not yet a
test of H2, which is about a stack and training (step mhc-depth), but
the measurements its first half rests on. One signal of three streams,
(3, -1, 0.5), length 3.20, mean 0.833, spread 2.86, mixed 100 times by
each of four 3 by 3 matrices: Sinkhorn's result from a seeded positive
matrix A (20 sweeps, error 1.3e-15; under 1e-6 at sweep 9), A itself,
A divided by twice its largest singular value, and the orthogonal
matrix nearest A (its polar factor).

| matrix | largest singular value | gain (forward, backward) | after 100 mixes: mean | spread | length | measured rate per mix | note |
| ------ | ---------------------- | ------------------------ | --------------------- | ------ | ------ | --------------------- | ---- |
| doubly stochastic (Sinkhorn) | 1.000 | 1.00, 1.00 | 0.833 | 2.4e-15 | 1.44 | 1.000 | the mean kept, the differences gone: second singular value 0.425 |
| free A (positive) | 5.34 | 6.19, 6.89 | 3.2e71 | 3.6e71 | 6.6e71 | 5.23 | blows up, and turns every signal toward one direction |
| A scaled down | 0.500 | 0.58, 0.65 | 4.4e-32 | 4.9e-32 | 9.1e-32 | 0.490 | dies away |
| orthogonal (polar factor of A) | 1.000 | 1.24, 1.24 | 0.284 | 3.16 | 3.20 | 1.000 | length kept; mean and spread changed; negative entries |

What it says: nothing counts against the doubly stochastic matrix
doing what its definition says (the rule written before the run: a
change of the mean, a larger spread or a singular value above 1); its
cost, the differences between streams forgotten, is the collapse the
Birkhoff-geometry paper's Proposition 3.4 names, and is what H2's
"counts against" watches for in a trained stack. The free matrices were
chosen so that their outcomes follow from their singular values: they
illustrate, they do not test.

Part 2, a stack trained (mhc-explorer, step mhc-depth;
`demos/mhc-explorer/reg/cli-mhc-depth.out`, 5 checks; the 48 offline
runs in `demos/mhc-explorer/data/`, made by `just train mhc-explorer`).
The network: a point of the plane into 4 streams of 4 numbers, L
layers of Mixing's stack (mHC's layer with a 4 by 4 dense layer and
tanh for F, a = 1/4, b = 1 at the start), a read-out to 3 classes;
the kit's flat clusters, 72 points, 54 trained on, 18 held out. Four
kinds of mixing made from each layer's 16 trained numbers T: the plain
residual (the identity), free (I + T), doubly stochastic (20 Sinkhorn
sweeps on exp(4 I + T)), orthogonal (the Cayley transform of T's skew
part). The same seeded start for every kind (T with spread 0.3), 3
seeds, plain gradient descent at rate 0.05, 200 steps, depths 4, 8,
16, 32. Every gradient checked against central differences (largest
relative gap 6e-10). The mixing does not depend on the input.

| kind, depth | signal growth up (start) | gradient growth down (start) | spread kept (start) | composite gain (start) | seeds trained | loss at the end, mean (range) | held-out accuracy, mean (range) | spread kept (end) | multiplications per step |
| ----------- | ------------------------ | ---------------------------- | ------------------- | ---------------------- | ------------- | ----------------------------- | ------------------------------- | ----------------- | ------------------------ |
| plain, 4 | 1.83 | 2.69 | 1.00 | 1.00 | 3 of 3 | 0.175 (0.158 to 0.185) | 0.963 (0.889 to 1.000) | 1.01 | 31,104 |
| plain, 8 | 2.75 | 5.65 | 1.00 | 1.00 | 3 of 3 | 0.114 (0.074 to 0.163) | 0.870 (0.833 to 0.889) | 1.00 | 62,208 |
| plain, 16 | 3.73 | 9.25 | 1.00 | 1.00 | 3 of 3 | 0.111 (0.075 to 0.161) | 0.833 (0.778 to 0.889) | 1.02 | 124,416 |
| plain, 32 | 5.77 | 26.5 | 1.00 | 1.00 | 3 of 3 | 0.206 (0.098 to 0.374) | 0.852 (0.722 to 0.944) | 1.04 | 248,832 |
| free, 4 | 3.14 | 2.85 | 3.12 | 3.78 | 3 of 3 | 0.171 (0.141 to 0.188) | 0.981 (0.944 to 1.000) | 3.78 | 72,576 |
| free, 8 | 8.81 | 6.78 | 10.7 | 11.8 | 3 of 3 | 0.118 (0.075 to 0.161) | 0.889 (0.889 to 0.889) | 8.41 | 145,152 |
| free, 16 | 54.2 | 25.7 | 66.6 | 82.3 | 1 of 3 | 0.142 (one seed) | 0.833 (one seed) | 14.0 | 290,304 |
| free, 32 | 180 | 128 | 238 | 272 | 0 of 3 | no seed finite | no seed finite | no seed finite | 580,608 |
| doubly stochastic, 4 | 1.75 | 2.69 | 0.739 | 1.002 | 3 of 3 | 0.175 (0.157 to 0.185) | 0.963 (0.889 to 1.000) | 0.745 | 82,816 |
| doubly stochastic, 8 | 2.66 | 5.65 | 0.556 | 1.003 | 3 of 3 | 0.114 (0.074 to 0.163) | 0.870 (0.833 to 0.889) | 0.557 | 165,632 |
| doubly stochastic, 16 | 3.64 | 9.25 | 0.310 | 1.006 | 3 of 3 | 0.099 (0.035 to 0.169) | 0.852 (0.833 to 0.889) | 0.313 | 331,264 |
| doubly stochastic, 32 | 5.71 | 26.5 | 0.088 | 1.004 | 3 of 3 | 0.307 (0.095 to 0.723) | 0.833 (0.833 to 0.833) | 0.090 | 662,528 |
| orthogonal, 4 | 1.76 | 1.98 | 1.77 | 1.82 | 3 of 3 | 0.179 (0.164 to 0.188) | 0.963 (0.889 to 1.000) | 1.59 | 73,600 |
| orthogonal, 8 | 2.65 | 3.50 | 2.27 | 1.92 | 3 of 3 | 0.167 (0.132 to 0.192) | 0.944 (0.944 to 0.944) | 2.27 | 147,200 |
| orthogonal, 16 | 3.26 | 5.06 | 2.88 | 1.74 | 3 of 3 | 0.115 (0.079 to 0.141) | 0.889 (0.833 to 0.944) | 3.20 | 294,400 |
| orthogonal, 32 | 4.92 | 10.9 | 5.30 | 1.79 | 3 of 3 | 0.084 (0.072 to 0.101) | 0.907 (0.833 to 0.944) | 6.73 | 588,800 |

Growth and spread are top over bottom (the gradient's bottom over top),
means over the 3 seeds at the start; the gain is the product of the
layers' H, as mHC measures it (largest absolute row sum); a seed is
trained when every number stayed finite and its end loss is below its
start; the cost is counted (analytical), not timed.

Against what was written before the run (`docs/research-questions.md`, H2):

- Counts for, first half: free mixing's composite gain (forward, of
  the product of the layers' H) grew with depth (3.8, 11.8, 82, 272),
  past 10 at 32 layers; doubly stochastic stayed at 1.00 to 1.01 and
  orthogonal at 1.74 to 1.92, inside 0.5 to 2. The free growth is set
  by the start chosen before the run (T with standard deviation 0.3);
  a smaller start would grow less, and was not tried.
- Second half, against free mixing: at 16 layers two of three free
  seeds stopped being finite, at 32 all three (the loss rose to its
  saturation value, 27.6, within three steps, then the numbers
  overflowed); every doubly stochastic and orthogonal seed trained, at
  a cost per step 1.14 and 1.01 times the free one's. The criterion
  written before the run compared losses and accuracies and did not
  foresee runs that are not finite; counting a non-finite run as not
  trained is a reading made after the run, said here as one. One rate
  (0.05) served every kind; a smaller rate for the free stack was not
  tried.
- Against the plain residual, which has no mixing to hold: at 8 layers
  the orthogonal stack's held-out accuracy (0.944 for every seed) lies
  above the plain residual's range (0.833 to 0.889), by one held-out
  point (1/18) over plain's best seed; at 4, 16 and 32 layers the
  ranges overlap, and at 32 the orthogonal end loss (0.072 to 0.101)
  lies inside the plain residual's range (0.098 to 0.374) at its low
  end. The doubly stochastic stack at 32 layers ended with the highest
  mean loss of the finite stacks (0.307, one seed at 0.723), its
  ranges overlapping the plain residual's. Held-out accuracy fell with
  depth for the plain residual (0.963 at 4 layers, 0.852 at 32), not
  explained here. The second half of H2 is open at this scale against
  the baseline that matters: the task is solved at 4 layers.
- The doubly stochastic stack and the plain residual are the same
  network at the start, exactly: with columns summing to 1 the mixing
  keeps the streams' mean, and with a and the read-out reading the
  mean and b writing to every stream, the loss sees only the mean,
  which then follows the plain residual's path (both start at loss
  0.8297; the gradient's growth is the same to rounding, 15
  digits). Training
  makes a, b and the read-out unequal across streams and the two part,
  slightly (end losses 0.1751 and 0.1753 at 4 layers). This limits
  what the comparison of the two can show.
- The count against, on collapse: the doubly stochastic stack's spread
  fell with depth (0.74, 0.56, 0.31, 0.088 of the start at 4 to 32
  layers), the difference channel fading as the Birkhoff-geometry
  paper predicts, and stayed there after training (0.090); its held-out
  accuracy at 32 layers, 0.833 for every seed, lies inside the plain
  residual's range. The collapse is measured; a loss of accuracy beyond
  the seeds' range is not.
- The research's caution, measured: the mixing in its set did not keep
  the network's size. The plain residual's signal grew 5.8 times up a
  32-layer stack and its gradient 26 times down it, and the doubly
  stochastic stack's by about the same (the gradient to rounding, as
  above). The orthogonal stack's gradient grew less (11 times).
- Found on the way: from the random start, 20 Sinkhorn sweeps leave
  the doubly stochastic constraint approximate (row sums off by up to
  0.0064, at the start and after training; the columns exact), where
  part 1's matrix converged to 1e-15. At T = 0, exp(4 I) is already
  doubly stochastic; the error comes from T's random part on a matrix
  this near the identity, where the sweeps converge slowly.
- Changed from what was written: the mixing starts from the identity
  plus the same seeded numbers for every kind, not from the identity
  (from the identity the four stacks are the same at the start).

## Dynamics (no hypothesis: the area's question)

Does the kind of field, and the way it is stepped, decide whether a
state settles? Measured on five linear plane fields and one
two-player game (dynamics-explorer, part 1, step vector-fields;
`demos/dynamics-explorer/reg/cli-dynamics-explorer.out`). Every
number has an exact value beside it; the expectations were written
into the program's checks before it first ran.

| field, A by rows | divergence; curl | sum round the unit loop (curl times area 3.1365) | eigenvalues' real parts | paths' end over start (4 starts, 40 Runge-Kutta steps of 0.1) |
| ---------------- | ---------------- | ------------------------------------------------ | ----------------------- | ------------------------------------------------------------- |
| attractor (-1 0 / 0 -0.5) | -1.5; 0 | -7.5e-17 (0) | -0.5, -1 | 0.018 to 0.135: all in |
| rotation (0 -1 / 1 0) | 0; 2 | 6.2731 (6.2731) | 0, 0 | 1.0000 to 1.0000 (to 3e-7) |
| spiral (-0.2 -1 / 1 -0.2) | -0.4; 2 | 6.2731 (6.2731) | -0.2, -0.2 | 0.449: all in |
| saddle (1 0 / 0 -1) | 0; 0 | -1.9e-16 (0) | 1, -1 | 0.018 to 54.6: one in, three out |
| expanding spiral (0.2 -1 / 1 0.2) | 0.4; 2 | 6.2731 (6.2731) | 0.2, 0.2 | 2.226: all out |

On the rotation from (1, 0), 200 steps, distance from the circle at
the end (positive outside):

| step size | Euler (factor sqrt(1 + s^2) per step) | fourth-order Runge-Kutta |
| --------- | ------------------------------------- | ------------------------ |
| 0.05 | 0.284 | -2.2e-8 |
| 0.1 | 1.70 | -1.4e-6 |
| 0.2 | 49.5 | -8.8e-5 |
| 0.4 | 2.79e6 | -0.0056 |
| same work: 200 looks over time 20 | 1.70 (step 0.1) | -0.0014 (step 0.4, 50 steps) |

The game f(x, y) = x y from (1, 1) at rate 0.2, 100 steps, and
gradient descent on L = (x^2 + y^2) / 2 at the same rate:

| rule | looks at the slopes per step | factor per step (analytical) | distance from the solution at the end |
| ---- | ---------------------------- | ---------------------------- | ------------------------------------- |
| descent on the loss | 1 | 0.8 | 2.9e-10 |
| simultaneous descent and ascent | 1 | 1.0198 | 10.05 |
| taking turns | 1 | 1 (eigenvalues' size) | 1.30 (between 1.28 and 1.41 throughout) |
| look-ahead (extragradient) | 2 | 0.9806 | 0.200 |

What this shows, and its limits:
- The curl and the loop sum tell a field from a loss from one that
  turns; for linear fields that is a check of the arithmetic, not a
  discovery.
- How a field is stepped changes the path: Euler's step leaves the
  rotation's circles at every step size by exactly its factor.
- The game's simultaneous steps are Euler's step on a rotation and go
  out; taking turns stays bounded without converging, the look-ahead
  step converges at twice the looks, as Gidel et al. 2019 and Bailey,
  Gidel and Piliouras 2019 prove for this bilinear case
  (`docs/papers.md`).
- Linear fields only (one rest point, no attracting closed loops); a
  game of one number per player. Learned fields are part 2.

### Part 2: a field learned from data, flat and held to the sphere

dynamics-explorer, part 2 (step manifold-flows;
`demos/dynamics-explorer/reg/cli-dynamics-flows.out`, the trainings'
records in `demos/dynamics-explorer/data/`). The kit's directional data
(3 classes of 20 points, put on the unit sphere, 45 trained on, 15
held out); a network field v(x) = W2 tanh(W1 x + b1) + b2 of 45
weights from one seeded start; 6 steps of 0.25; class read from the
nearest of three targets (the axes); mean squared distance from the
end to the target; 300 epochs of plain gradient descent at rate 0.2.
The gradient through the unrolled steps checked against central
differences (gaps under 5e-10). What the step's plan set before the
first training: the held flow keeps every point on the sphere at a
higher cost per step; nothing was predicted about accuracy.

| way | training loss; accuracy | held-out loss; accuracy | largest distance from the sphere along the way | multiplies per point per run |
| --- | ----------------------- | ----------------------- | ---------------------------------------------- | ---------------------------- |
| flat (x + s v(x)) | 0.211; 0.911 | 0.239; 0.867 | 0.393 | 234 |
| flat, put back on the sphere at the end | 0.172; 0.933 | 0.236; 0.867 | 2.84 (before the repair) | 240 |
| held to the sphere (tangent part, retraction) | 0.193; 0.933 | 0.203; 0.867 | 2.2e-16 | 306 |

What holding the flow to the sphere bought and cost: every state on
the sphere to rounding, at 1.3 times the multiplies of the flat flow;
the same held-out accuracy (13 of 15 for each way), the lowest
held-out loss of the three by 0.03, within what one seed and one rate
can tell apart: a null result for accuracy at this size. An earlier
trial at rate 0.5 (not in the records) made the flat training diverge;
the rate was lowered to 0.2 for all three ways before the recorded
runs, so the comparison holds the rate equal and does not tune it per
way.

The circle (8 points, alternating classes, 20 steps of 0.1, 300
epochs at rate 0.5): held to the circle the learned flow kept the
points' order round it at all 21 recorded states (with the order
kept, at most 5 of 8 can be read correctly), loss 2.139 before
training and 2.000 after, accuracy 0.500; held to the sphere the learned flow left the circle
(|z| up to 0.958) and ended at loss 2.000, accuracy 0.500: training
did not find a separation. A field written down (the tangent part of
(0, 0, cos 4 theta) on the circle) separates them by the sign of z
(accuracy 1.000), and held to the circle it is zero. Decided after
trial runs: four evenly spaced points stalled training, so eight
points each turned a seeded amount are used; the written field was
added after the learned run on the sphere did not separate the
classes. The limit is
Dupont, Doucet and Teh's (2019): a flow's paths cannot cross.

## H3: geometry learned with the model

No rows yet: no geometry was learned with a model in the first
saga. What the explorers suggest for a test of it (a conjecture, not
a measurement): the optimization explorer's model paid for its metric
only when the data were badly scaled, so a learned metric is to be
judged against a fixed rescaling of the inputs first; representation
explorer's control of curvature (the tree's distortion lowest near
-1/4, within the spread of starts from -1/16 to -1) gives a learned
curvature its baseline: it should land in that band, and its accuracy
be compared, since a matching distortion did not decide accuracy
there.

## H4: independently trained models' keys are related by a rotation and a scale

### Part 1: constructed keys

No verdict: part 1 (`demos/platos-key`, step platos-alignment) maps
constructed keys, whose relation is set by formula, to show what each
map can recover before part 2 measures trained networks. Errors on the
6 held-out facts, |mapped - recipient|_F over |recipient - mean|_F
(baseline `demos/platos-key/reg/cli-platos-key.out`, seed 1):

| recipient | Plato's Key | least-squares scale | ridge (lambda 1) | no alignment |
| --------- | ----------- | ------------------- | ---------------- | ------------ |
| a turn and a scale of 2.5 | 5e-16 | 5e-16 | 0.0231 | 1.374 |
| the same, noise 0.3 | 0.0715 | 0.0704 | 0.0668 | 1.387 |
| a mirror image | 4e-16 | 7e-16 | 0.0231 | 1.387 |
| a general linear map (2.5, 1, 0.3) | 0.5228 | 0.4994 | 0.0351 | 1.282 |
| a donor in a plane | 4e-16 | 2e-16 | 0.0091 | 1.503 |

Against what was written before the run (`docs/platos-key-plan.md`):
each map recovers an exact turn and scale (ridge to 0.023, its penalty
shrinking the map); the SVD fit finds the mirror image and the
two-dimensional closed form cannot (probe error 1.409); on the general
linear map ridge recovers it and the rotation cannot, the constructed
form of the case against H4's mechanism; on the flat donor the SVD cut
to rank 2 maps the held-out facts exactly, its rotation semi-orthogonal
(|R'R - I| = 1.0). The same map uncut (step platos-followup, after
the review) misses by the same (3.0e-16 against 3.6e-16): the
held-out facts lie in the plane, and the two maps differ only off it,
their W 2.5 apart, the scale times the direction the donor never
spans. One prediction was not observed: from the post, the
least-squares scale was to carry less over with noise; here it misses
by 0.0704 against the ratio of spreads' 0.0715, a small gap on one
draw of the noise and six facts. The scales themselves (step
platos-followup): the least-squares scale is 2.5535 against the ratio
of spreads' 2.5582, smaller, as the post reports, but both above the
true 2.5 (noise adds spread to the recipient), so the smaller is the
nearer. In the top k of six principal directions the
error falls from 0.6940 to 0.0194; a chain A to B to C lands 0.001 from
A to C fitted directly. Part 2 reads trained networks against these
cases.

### Part 2: two trained networks, five seeds

Step platos-transfer, `demos/platos-key/platos-transfer.xtl`, against
what H4 wrote before this part's first run
(`docs/research-questions.md`). Two networks of the literate
document's form (`docs/platos-key.org`), hidden widths 10 and 12,
trained apart on the same 24 facts (one-hot subjects, 12 answers, each
answer two facts) for 1,200 steps of plain gradient descent at rate
0.35 with weight decay 0.0001, offline for `--seed 1` to `5`
(`data/transfer-seedS.txt`; the command line trains every record again
and seed 1's starts are that run's own draws: the document's run). The
recipient's first-layer weights for 6 held-out facts replaced by random
numbers (scale 3.5), its readout checked unchanged; every map fitted on
the other 18 facts; a fact counts when the recipient answered it right
before the damage and wrong after. Controls drawn 5 times each.
Baseline `demos/platos-key/reg/cli-platos-transfer.out`.

Both networks answer all 24 facts in every seed; the training step's
gradient agrees with central differences to 2.8e-11.

Hits over the count, pooled over the five seeds:

| map or control | six facts held out | three whole answers held out |
| -------------- | ------------------ | ---------------------------- |
| Plato's Key (rotation, ratio of spreads) | 21 / 26 = 0.808 | 0 / 25 |
| rotation, least-squares scale | 21 / 26 = 0.808 | 0 / 25 |
| ridge (lambda 1) | 22 / 26 = 0.846 | 0 / 25 |
| ridge rescaled | 22 / 26 = 0.846 | 0 / 25 |
| no alignment | 0 / 26 | 0 / 25 |
| the recipient's own key (reference) | 26 / 26 | 25 / 25 |
| random rotations (control) | 2.0 / 26 = 0.077 | 1.0 / 25 = 0.040 |
| shuffled pairs (control) | 2.2 / 26 = 0.085 | 1.4 / 25 = 0.056 |
| random keys (control) | 1.6 / 26 = 0.062 | 1.6 / 25 = 0.064 |

Per seed, six facts held out (count 5, 5, 6, 5, 5): Plato's Key 5, 4,
6, 2, 4; ridge 5, 5, 6, 2, 4; each control at most 1 in any seed. The
rotation in the top k principal components with six facts held out
rises to the full rotation's hits by k = 10 (seed 1: 0, 0, 0, 1, 1, 2,
1, 3, 5, 5 for k = 1 to 10); with whole answers held out it gives 0 for
every k and seed but seed 4 at k = 10 (2 of 6). Plato's Key's residual
on the held-out pairs is 0.61 to 1.10 of the recipient's spread
(against 0.49 to 0.65 on the fitted pairs), its scale 0.996 to 1.040,
its rotation orthogonal to 5e-15: facts come back because their mapped
keys land nearer the right answer than any other, not on their places.

The keys as geometry, before any damage (no map): every fact has the
same nearest fact in both networks (mutual nearest neighbors at k = 1:
1.0 in every seed, against 0 to 0.083 shuffled, chance 0.043); at
k = 5, 0.27 to 0.43 against 0.20 to 0.24 shuffled (chance 0.217). The
principal angles between the two key spans over all 24 facts: cosines
from 0.9999 down to between 0.51 and 0.80, Grassmann distances 0.80,
1.23, 0.83, 0.88 and 0.87, against 2.70 to 2.82 for random keys of the
same widths and 2.59 to 2.75 with one network's facts shuffled.

Added at the review (step platos-review), after a cold reading found
that the answers alone could explain this agreement; a control
measured after the run, and said so. Each answer belongs to two facts,
so any network that separates the answers is likely to put a fact's
partner nearest it: mutual neighbors at k = 1 say little. And each
network's span lies near the span of the answers alone (the 24 facts'
answers as one-hot lists, centered, 11 dimensions): Grassmann distance
0.26, 0.75, 0.50, 0.61 and 0.32 for the donor, against 0.80 to 1.23
between the two networks. The two spans are close because both are
close to what the labels force, not by a measured agreement beyond it.
Baseline `cli-platos-transfer.out`, "The spans against the answers'
span"; the same section prints one fact carried over in full.

Against the conditions written before the run:

- For H4: the rotation's recovery on held-out facts stands above every
  control's by far more than their spread, in every seed (met); and it
  holds, possibly lower, with whole answers held out (not met: 0 of
  25).
- Against H4: it holds only for facts whose answers were in the fit,
  "then the map carries answers, not representations" (met). Within
  the controls' spread (not met). Needs ridge while the rotation fails
  (not met: ridge gives back one fact more over five seeds). The spans
  agree no more than random keys' (not met: they agree far more; but see the answers' span, added at the review).
- Leaves it open: ridge clearly above the rotation (not seen: one fact
  in 26); recovery too varied over seeds to settle (seed 4 gives back
  2 of 5, the others 4 to 6); every map recovering everything (not
  seen).

What these networks allow, written after the run: their subjects are
one-hot, so a key carries nothing about a fact but what training put
there, and each answer has only two facts, so a network learns where
each answer's facts go and nothing that would place an answer it has
not been fitted on. The two networks share their geometry (same
nearest fact, near spans) and a rotation carries a fact whose answer's
region the map has seen; it cannot place a region it has not. Whether
that holds for networks whose subjects have features, or for the
post's language models, is not measured here.

**Verdict** (stated at the demo's review, step platos-review, from the
conditions written before the run): against H4 as written, at toy
scale. The claim is that a rotation and a scale relate the two
networks' keys closely enough to carry facts across; they carry a
fact only when the map was fitted on other facts with its answer, the
condition H4 named as "the map carries answers, not representations".
The geometry H4 predicts is there against random controls (the same
nearest fact in all 24 facts and seeds, spans far nearer than random
keys'), but no more than the answers alone would give it, by the
control added at the review. With the answers in the fit the
rotation's recovery stands far above every control in every seed (the
controls' range over seeds, at most 1 fact, is how this review reads
"their spread", which H4 did not define), but ridge does as well, so
nothing here singles out the rotation. Not established: anything about networks whose subjects
have features, with more facts per answer, or about language models.

## H5: a subspace is learned best as a point of the Grassmann manifold

### Part 1: the exact problem

`demos/grassmann-pca` (step grassmann-descent; baseline
`demos/grassmann-pca/reg/cli-grassmann-pca.out`). The plane of the top
two eigenvectors of a 6 by 6 covariance with eigenvalues 4, 3, then c
times 1, 0.6, 0.4, 0.2 (c = 2.7, 2, 1: the narrow, middle and wide
gaps), climbed to on tr(Y'AY) from five random starts (seeds 1 to 5)
at the rate 0.1 (chosen on the middle gap and kept), budget 200 steps.
Steps to a Grassmann distance of 1e-6, the fewest to the most over the
five starts (over 200: not within the budget):

| method | narrow gap | middle gap | wide gap | largest \|Y'Y - I\| (middle) | plane lost |
| ------ | ---------- | ---------- | -------- | ------------------------------ | ---------- |
| flat step, not repaired | over 200 | 83 to 113 | 40 to 53 | 3.7e101 | 15 of 15 |
| flat step, repaired (Gram-Schmidt) | over 200 | 83 to 113 | 40 to 53 | 3.1e-16 | 0 |
| Riemannian step, QR retraction | 181 to over 200 | 51 to 70 | 24 to 32 | 3.2e-16 | 0 |
| Riemannian step, exponential map | 180 to over 200 | 51 to 70 | 24 to 32 | 5.0e-16 | 0 |
| conjugate gradient on the manifold | 15 to 19 | 12 to 14 | 9 to 11 | 3.3e-16 | 0 |

The control: 1000 random planes lie 1.4568 from the answer on average,
0.4705 at the nearest.

Against what was written before the run (`docs/research-questions.md`,
H5):

- For: the unrepaired flat step lost its plane (its columns' smaller
  singular value under 1e-9 of the larger) on all 15 starts, though on
  the middle and wide gaps it came within 1e-6 first, its plane the
  repaired one's until then. The exponential map and the QR retraction
  differed by at most one step on any start.
- Not against, as measured: the repaired flat step took more steps
  than the Riemannian ones on every gap, not as few. At one rate for
  all, that could be the step's size: by a reading of the algebra, the
  repaired step moves the plane by the Riemannian step shrunk by about
  (I + 2 lr Y'AY)^-1. So the two were run again on the middle gap at
  0.05, 0.2 and 0.4 (step grassmann-streaming): steps to 1e-6

  | method | 0.05 | 0.1 | 0.2 | 0.4 |
  | ------ | ---- | --- | --- | --- |
  | flat step, repaired | 138 to 188 | 83 to 113 | 55 to 75 | 41 to 56 |
  | Riemannian step, QR retraction | 106 to 145 | 51 to 70 | 24 to 33 | over 200 |

  Each at its own rate on this grid, the QR retraction took 24 to 33
  steps and the repaired step 41 to 56; at 0.4 the QR retraction no
  longer arrives, and the repaired step takes larger rates, as its
  shorter move would let it. A grid of four rates on one gap, not a
  search: Edelman et al.'s finding (a flat method with QR about as
  fast) is not reproduced here, and not refuted beyond this grid.
- Open: on the narrow gap the fixed-rate steps, Riemannian or not, ran
  out of the budget on some starts, and only conjugate gradient
  arrived everywhere: the gap sets the pace of the plain steps.
- Conjugate gradient levels off around 1e-8, wandering at times up to
  1e-6 after arriving: its line search compares values of f, which
  near the top differ only by rounding past about 1e-8 (a reading of
  the curves).
- Operations (counted at step grassmann-streaming, analytical, from
  the code as written; Matrix's SVD at 3 Jacobi sweeps, an
  assumption): multiplies per step 96 (flat), 156 (repaired), 204 (QR
  retraction), 538 (exponential map), 4,148 (conjugate gradient, 2,280
  of them its 60-round line search). To 1e-6 on the middle gap, the
  measured steps times these: QR retraction 10,404 to 14,280, repaired
  12,948 to 17,628, exponential map 27,438 to 37,660, conjugate
  gradient 49,776 to 58,072. On the narrow gap only conjugate gradient
  arrives on every start (62,220 to 78,812).

### Part 2: from noisy samples

`demos/grassmann-pca`, `grassmann-stream.xtl` (step grassmann-streaming;
baseline `demos/grassmann-pca/reg/cli-grassmann-stream.out`; the 120
runs offline, `data/stream-rK-gG.txt` by `just train grassmann-pca`,
two redone by the command line and checked equal). The same
covariances and starts as part 1; 1000 samples per run, x = Q
diag(sqrt(lambda)) z (Kit's normals, seed 1000 + the seed), the same
for every method; four steps on the sample's gradient x x'Y: the
repaired flat step, Oja's rule (Y + eta (I - Y Y') x x'Y, the
Riemannian step with no retraction), the QR retraction and the
exponential map of that step. The settled distance: the mean of the
last 10 of 41 readings (the last 250 samples). Mean of five seeds:

| method | 0.01 narrow | 0.01 middle | 0.01 wide | 0.05 narrow | 0.05 middle | 0.05 wide |
| ------ | ----------- | ----------- | --------- | ----------- | ----------- | --------- |
| flat step, repaired | 0.383 | 0.247 | 0.140 | 0.792 | 0.575 | 0.307 |
| Oja's rule | 0.417 | 0.264 | 0.149 | 1.010 | 0.796 | 0.427 |
| Riemannian step, QR retraction | 0.416 | 0.264 | 0.149 | 1.005 | 0.747 | 0.410 |
| Riemannian step, exponential map | 0.416 | 0.264 | 0.149 | 1.024 | 0.797 | 0.428 |

Multiplies per sample (analytical): repaired 96, Oja 84, QR
retraction 144, exponential map 478. Random planes: 1.4568 on average.

Against what was written before the run (H5, part 2):

- Against, as written: Oja's rule is as close as the Riemannian steps.
  Seed by seed the QR retraction settled nearer than Oja's rule on 29
  of 30 pairs, but by at most 0.0021 at rate 0.01 and 0.077 at 0.05,
  while the spread over seeds of one method is at least 0.051 at 0.01
  and 0.069 at 0.05, and up to 0.54; gap by gap, the difference is
  below that gap's smallest spread on all three gaps at both rates
  (counted by the program since step topology-review; before, the
  page compared the largest difference with each gap's largest
  spread, and called it the smallest). The exponential map and the QR retraction within 0.0031 at
  0.01 and 0.10 at 0.05.
- Not foreseen: the repaired flat step settled nearer than the QR
  retraction on all 30 pairs (by up to 0.077 at 0.01 and 0.43 at
  0.05): within the spread over seeds at 0.01 and on the narrow and
  middle gaps at 0.05, beyond it on the wide gap at 0.05 (0.14 against
  0.12). The reading (not measured): at the same rate it moves the
  plane less per sample, so it keeps less of each sample's noise; its
  curves fall a little more slowly at the start (seen in the curves,
  not counted). A rate matched by the move per sample would
  separate the geometry from the step's size; not run.
- Oja's columns drift from orthonormal by up to 0.056 at rate 0.01
  and 0.46 at 0.05, with no effect on its plane's distance beyond the
  QR retraction's at this budget.

### The verdict on H5 (step topology-review)

Partly, at toy scale. On the exact problem the conditions for H5 hold
on the middle and wide gaps and the one against does not: the
unrepaired flat step lost its plane on every start, the steps held to
the manifold took fewer steps than the repaired flat step (at one rate
and at each one's fewest on a grid of four), and the exponential map
and the QR retraction were within one step. Two limits: on the narrow
gap the fixed-rate Riemannian steps did not all arrive within the
budget, so "every step held to the manifold reaches the subspace" holds
on two gaps of three; and counted in multiplies, the QR retraction and
the repaired step overlap, the exponential map costing more than
either. From noisy samples the condition against holds as written:
Oja's rule settled as close as the Riemannian steps, the differences
below the spread over seeds on every gap at both rates, and the
repaired flat step settled nearest. What the manifold's machinery
bought here is fewer steps on the exact gradient; under noise, at a
fixed rate, nothing measurable. A rate matched by the move per sample,
and a falling rate, are not run.

## H6: what a layer may do to a shape (bend, separate, add a dimension) decides what it can learn

### Part 1: linked rings

`demos/topology-and-dimension` (step topology-rings; baseline
`demos/topology-and-dimension/reg/cli-topology-and-dimension.out`).
Two rings of radius 1 in three dimensions (Kit's `r_ings`): ring 1
round the origin in the plane z = 0, ring 2 in the plane y = 0 round
(1, 0, 0), linked; and the same with ring 2 round (3, 0, 0), apart.
100 points per ring with noise 0.1, a quarter held out by a seeded
order; the whole rings, 500 evenly spaced points per ring with no
noise. Four models, each a map followed by a plane (a logistic
classifier) trained together on the cross-entropy: the plane alone
(4 numbers, the control); a flow in three dimensions, 10 Euler steps
of size 0.1 of v(z) = W2 tanh(W1 z + b1) + b2 with 5 hidden units
(42); the same flow in four dimensions, the points lifted with a
fourth coordinate 0, 4 hidden units (45); a ReLU network of two
layers of four units (41). Adam at the rate 0.05 for 1000 epochs, full
batch, seeds 1 to 5; the 40 runs offline (`train/train.sh`), read back
and measured by the program. The budget was first 300 epochs; at 300
the four-dimensional flow's and the ReLU network's losses had not
settled (up to 0.13), and it was raised to 1000 for every model before
the runs recorded here: chosen after a look at the runs.

The linked rings, over the five seeds:

| model | held-out accuracy, mean (range) | whole rings' accuracy, mean (range) | whole rings' points wrong, of 1000 | seeds with none wrong | smallest Jacobian determinant | largest bound s \|W1\| \|W2\| |
| ----- | ------------------------------- | ----------------------------------- | ---------------------------------- | --------------------- | ----------------------------- | ------------------------------ |
| the plane alone | 0.644 (0.56 to 0.72) | 0.667 (0.666 to 0.667) | 333 to 334 | 0 | (no map) | (no flow) |
| flow, three dimensions | 0.944 (0.88 to 0.98) | 0.986 (0.970 to 0.997) | 3 to 30 | 0 | -0.056 (at or below 0 at 3 percent of the points, seed 1) | 6.83 |
| flow, four dimensions | 0.972 (0.90 to 1.0) | 0.983 (0.965 to 1.0) | 0 to 35 | 1 | 0.142 | 6.98 |
| ReLU network | 0.956 (0.90 to 1.0) | 0.968 (0.950 to 1.0) | 0 to 50 | 1 | 0 (at 93 to 100 percent of the points) | (no flow) |

The rings apart: every model reads every held-out point and every
point of the whole rings on every seed; the flows' bounds there are
about 1.7, their determinants above 0.92.

Against what was written before the run (H6, part 1):

- Against, as written: the three-dimensional flow does not stay near
  chance or near the plane alone; it reads 97.0 to 99.7 percent of the
  whole linked rings and 88 to 98 percent of the held-out points. On
  four seeds its determinants are above 0 at every point of the whole
  rings and every step, so it is invertible at the points measured
  (not shown to be one-to-one everywhere: its bound, 5 to 7, is above
  1).
- For the topological argument, read narrowly: the three-dimensional
  flow reads the whole rings without error on none of the five seeds;
  on seed 1 its errors fall where the rings pass through each other
  (seen in the picture, not counted). The argument forbids reading all of the
  whole rings, not reading nearly all.
- Against, as written: the four-dimensional flow and the ReLU network
  do not separate the linked rings on every seed: each reads all of
  the whole rings on one seed of five, and on the others errs on up to
  35 and 50 points of 1000, more than the three-dimensional flow's
  most. Their training losses are not all small (the ReLU network's up
  to 0.12): at this budget, training rather than topology limits them.
- Leaves it open: one three-dimensional flow (seed 1) folded, a step's
  determinant below 0 at 3 percent of the points, and still erred on
  13 points.

### Part 2: neighborhood graphs through a ReLU network

`demos/topology-and-dimension` at `?part=2`, `topology-graphs.xtl`;
the offline records in `data/nets-*` and `data/graphs-*`, remade by
`just train topology-and-dimension graphs`. A Swiss roll (inner half
against outer) and the linked rings, 200 points each, half trained
on; a ReLU network of six layers of eight units (401 numbers
trained), Adam at 0.01 for 1500 epochs; trained, untrained (the same
seeded start) and trained on shuffled labels; five seeds; each
network's seven graphs (the input and six layers) at k = 5, 10 and
20. The curvature is the augmented Forman curvature, 4 - deg u -
deg v + 3 t, a vertex's the mean of its edges' (Hehl, von Renesse and
Weber, Sec. 2.2 and 3.2, and their code); the coefficient their local
one, over layers 0 to 5, points with a neighbor out of reach left out
as in their code (82 to 100 of 100 kept on average).

The coefficient, mean over the five seeds (smallest to largest), and
the seeds on which the trained network's is below the untrained one's
and below the shuffled one's (measured):

| data, k | trained | untrained | shuffled labels | below untrained, below shuffled |
| ------- | ------- | --------- | --------------- | ------------------------------- |
| roll, 5 | -0.374 (-0.451 to -0.254) | -0.363 (-0.442 to -0.259) | -0.259 (-0.354 to -0.143) | 2, 5 |
| roll, 10 | -0.424 (-0.576 to -0.327) | -0.421 (-0.556 to -0.289) | -0.255 (-0.323 to -0.180) | 2, 5 |
| roll, 20 | -0.501 (-0.582 to -0.444) | -0.499 (-0.660 to -0.321) | -0.229 (-0.370 to -0.107) | 3, 5 |
| rings, 5 | -0.303 (-0.422 to -0.153) | -0.236 (-0.308 to -0.142) | -0.138 (-0.403 to 0.588) | 4, 2 |
| rings, 10 | -0.350 (-0.460 to -0.253) | -0.304 (-0.362 to -0.259) | -0.106 (-0.397 to 0.671) | 2, 4 |
| rings, 20 | -0.514 (-0.640 to -0.245) | -0.447 (-0.658 to -0.274) | -0.077 (-0.408 to 0.652) | 3, 5 |

The share of points below 0: trained 0.74 to 0.92, untrained 0.70 to
0.88, shuffled 0.59 to 0.72. The shape at the last layer (k = 5, mean
of five seeds; the pieces of the two classes added, then the share of
edges between the classes): roll trained 2.2 and 0.002, untrained 11.2
and 0.392, shuffled 11.2 and 0.402; rings trained 2.4 and 0.001,
untrained 7.2 and 0.223, shuffled 8.0 and 0.347. Every trained
network reads all its training points, 0.88 to 1.0 of the held-out
ones; the shuffled ones learn 0.60 to 1.0 of their shuffled labels.

Against what was written before the run (H6, part 2):

- Against, as written: the coefficient is negative after training on
  most points (74 to 92 percent), but as negative for the same
  networks untrained: the trained one is below the untrained one on 2
  to 4 seeds of 5 and the ranges overlap at every k. At this scale it
  does not tell a network that has learned the data from one that has
  not. A null result for the coefficient as a measure of learning,
  here; the paper's networks were up to six times wider and more than
  twice as deep, and it reports the local coefficient near 0 at initialization.
- It is less negative after shuffled labels than after true ones (on
  15 of the 15 seeds and k on the roll and 11 of 15 on the rings):
  learning by heart moves it the other way.
- Leaves it open as well: it moves more with k (by 0.13 to 0.21 from
  k = 5 to 20, trained) than from untrained to trained (by at most
  0.07).
- What does separate the conditions is the topology: trained networks
  end with each class in about one piece and almost no edge between
  the classes; the untrained and shuffled ones end with more edges
  between the classes than the input has (the roll 0.15 at the input,
  0.39 and 0.40 at the end; the rings 0 at the input, where the 5
  nearest never join the two rings, 0.22 and 0.35), and at k = 5 break
  them into many pieces: their layers mix the classes.
- The first suspect for a negative coefficient without learning is
  degree, which Hehl et al. name for a global coefficient: it enters
  both the curvature and how far a busy vertex's many neighbors can
  move. Not tested here. Forman against Ollivier-Ricci is not
  measured.

### The verdict on H6 (step topology-review)

Against its second half; its first half not met as written, either
way. Part 1: the three-dimensional flow read 97.0 to 99.7 percent of
the whole rings, far from the plane alone's two thirds, so the
condition for ("stays near chance") is not met; it read them whole on
no seed, so the condition against ("separates the linked rings while
its maps stay invertible") is not met either; and the four-dimensional
flow and the ReLU network did not separate them on every seed. The
argument holds read narrowly: the flows with no fold at a point
measured (four seeds of five) still misread 3 to 30 of 1000 points.
It decides little of the accuracy at this budget, where training
limits the other two as much: a statement about whole sets, measured
on samples, that a flow can almost meet. Part 2: the local Ricci-flow
coefficient is as negative for untrained networks as for trained
ones, the condition against as written, and moves more with k than
with training: a null result for it as a measure of learning at this
scale (Forman curvature, eight units, six layers, five seeds). What
does separate trained networks from both controls is the graphs'
topology at k = 5: each class in about one piece and almost no edge
between the classes. Degree, the first suspect, and Ollivier-Ricci
curvature are not tested.

## H7: a low-rank weight update is a subspace and its coefficients, and the subspace is what is learned

### Part 1: one update

`demos/geometric-weight-updates`, `geometric-weight-updates.xtl`, run
in the page and by the command line. An 8 by 8 linear layer, W0 frozen
(seeded), its true update U* diag(2, 1) V*' (U* and V* seeded random
planes), 32 examples with noise 0.1 to train on and 32 held out (all
divided by sqrt 32, so LoRA's squared error is half the mean). Eight
ways from the same five starts (the plane U0 of seed 1 to 5, the
update 0), 400 steps at the rate 0.1: free factors (LoRA's `g_rads`,
B = U0, A = 0); the same with B's columns scaled by 2 and 0.5 (the
gauge changed, the update and plane not); a fixed random plane (U0);
a Stiefel basis (Manifold's `s_tiefelTangent` and `s_tiefelRetract`,
A stepped beside it); the Grassmann step (`g_rassmannStep` along the
horizontal part of G C', the coefficients solved, C = U' Dls); a rank
that grows from U0's first column at the thresholds 0.25 and 0.01;
the control, U* fixed. The fit: the least-squares update of rank 2,
solved directly (loss 0.031133, its plane 0.0394 from U*); 1000
random planes lie 1.60 from U* on average, 0.65 at the nearest.

Measured, the means over the five starts for the losses, the fewest
to the most for the rest (401: not within 400 steps):

| way | loss | held out | from U* | from the fit's plane | steps to 0.1% of the fit's loss | balance, start to end | \|B'B - I\| | rank |
| --- | ---- | -------- | ------- | -------------------- | ------------------------------- | --------------------- | ------------ | ---- |
| free factors | 0.031133 | 0.04634 | 0.0394 | 3.1e-6 | 111 to 236 | 1.414 to 1.41-1.53 | 1.78 | 2 |
| free, gauge changed | 0.031133 | 0.04634 | 0.0392 to 0.0394 | 8.0e-4 | 118 to 277 | 4.008 to 3.96-4.10 | 3.81 | 2 |
| fixed random plane | 3.34 | 2.47 | 1.59 to 1.88 | 1.88 | 401 | 1.414 to 0.99-1.19 | 3e-16 | 2 |
| Stiefel basis | 0.031133 | 0.04634 | 0.0394 | 2.1e-6 | 143 to 210 | 1.414 to 3.056 | 3e-16 | 2 |
| Grassmann step | 0.031133 | 0.04634 | 0.0394 | 3.4e-13 | 64 to 120 | 0.99-1.19 to 3.057 | 5e-16 | 2 |
| grows, 0.25 | 0.031133 | 0.04634 | 0.0394 | 9.0e-16 | 17 to 30 | 0.28-0.74 to 3.057 | 4e-16 | 2 |
| grows, 0.01 | 0.02853 | 0.04943 | 0.0310 | 7.1e-16 | 17 to 30 | 0.28-0.74 to 3.366 | 8e-16 | 4 |
| control: U* fixed | 0.03225 | 0.04525 | 2.7e-16 | 0.0394 | 401 | 1.414 to 3.056 | 3e-16 | 2 |

The two free starts per seed, at the end: their updates 1.7e-6 to
8.1e-4 apart, their planes 5.2e-8 to 8.0e-4, their B's 0.64 to 1.25
and their A's 0.33 to 0.90. Three gradients agree with central
differences to 1e-8 (LoRA's dL/dB and dL/dA, and G C' for the loss as a
function of the plane, the coefficients solved).

Against what was written before the run (H7, part 1):

- For, as written: free factors, the Stiefel basis and the Grassmann
  step reach the same column space (0.0392 to 0.0394 from U*, within
  8e-4 of the fit's plane) at the same loss, their factors differing;
  the fixed random plane stays at the loss its projection allows (3.34
  against 0.031).
- But the test is weak here, and the page says so: the closest update
  of rank 2 is unique for this layer (a least-squares problem in the
  update), so any way that reaches its loss must reach its plane. The
  agreement is what the loss requires, not a separate finding. A
  two-layer model, where it need not be, was named in H7 ("a small
  linear (then two-layer) model") and is not run.
- Left open, as written: the ways differ in speed, not in the end
  (17 to 30 steps for the growing rank, 64 to 120 for the Grassmann
  step, 111 to 277 for the free factors, 143 to 210 for the Stiefel
  basis; the ranges of the last three overlap); the gauge changes the
  free factors' path (the gauge-changed start slower and, at 400
  steps, 8e-4 short of the end), not their end; and the growing rank
  lands on 2 with the threshold 0.25 and on 4 with 0.01, there fitting
  the examples more closely than any update of rank 2 (0.02853) and
  the held-out ones less (0.04943 against 0.04634): the threshold
  decides.
- The free factors keep the balance they start with to within 0.12
  (the change of a step is of size lr^2): the gauge a free update ends
  in is the one it began in, not one the data chose.
- The control, which knew U*, fits the examples less closely than the
  fit (0.03225) and the held-out ones more (0.04525): with 32 noisy
  examples the fit's plane leans 0.039 toward the noise.

### Part 2: a shared subspace

`demos/geometric-weight-updates`, `shared-subspace.xtl`, trained
offline (`just train geometric-weight-updates`, five jobs of about 12
seconds at once), read back by the page and the command line. Part
1's frozen W0; five repetitions, each with its own shared plane (seed
1000 s) and 30 tasks, each task its own true update U diag(2, 1) V'
(U the shared plane for tasks 1 to 10, its own random plane for 11 to
30; V its own), 32 examples with noise 0.1 and 32 held out, learned by
free factors (LoRA's words; B a random plane, A = 0; 400 steps at the
rate 0.1). The procedure (Kaushik et al., Algorithm 1, one layer):
the matrices centered on their mean, the eigenvectors of C = the sum
of Dc Dc', each eigenvalue's share of the sum; the top two directions'
plane against the shared plane by the principal angles; the fewest
directions that explain 0.9. Seven sets per repetition. The untrained
control is the same start with A drawn too (seed b + 8): an update
that starts at 0 gives the procedure nothing to find. Training: every
task within 0.0046 of its closest plane of rank 2, every update within
7.1% of its true one, the mean loss 0.034 to 0.036 (held out 0.044
to 0.046).

Measured over the five repetitions (smallest to largest):

| set | top two's share | distance from the shared plane | directions for 0.9 |
| --- | --------------- | ------------------------------ | ------------------ |
| tasks 1 to 20 trained (10 share) | 0.628 to 0.713 | 0.307 to 0.625 | 5 |
| the 10 that share | 0.9992 to 0.9994 | 0.016 to 0.023 | 2 |
| control: 20 sharing nothing | 0.411 to 0.476 | 1.50 to 1.80 | 6 |
| control: 20 untrained | 0.402 to 0.473 | 1.53 to 1.87 | 6 to 7 |
| tasks 1 to 20's true updates | 0.627 to 0.712 | 0.301 to 0.625 | 5 |
| their factors B alone | 0.615 to 0.685 | 0.148 to 0.198 | 5 |
| B after a change of gauge | 0.660 to 0.725 | 0.091 to 0.686 | 4 to 5 |
| control at ten: tasks 11 to 20, sharing nothing | 0.464 to 0.558 | 1.16 to 1.83 | 5 to 6 |
| control at ten: tasks 1 to 10 untrained | 0.446 to 0.520 | 1.45 to 1.88 | 5 to 6 |

1000 random planes lie 1.60 from repetition 1's shared plane on
average, 0.70 at the nearest. Two gradients agree with central
differences to 1e-8; the procedure on the updates after a change of
gauge gives the same 13 numbers to 1e-9.

Against what was written before the run (H7, part 2):

- For, as written: the sharing tasks' top two directions lie within
  0.023 of the shared plane and explain 0.9992 or more of the
  variance; the controls' explain 0.40 to 0.48 and lie 1.50 to 1.87
  from it, about where random planes lie. Neither control shows top
  directions as strong. The two controls at the sharing set's own
  size, ten updates (added at step topology-review, after the cold
  reading noticed the controls stacked twenty against the sharing
  set's ten, computed from the same records): 0.45 to 0.56, 1.16 to
  1.88 from the plane. Fewer updates leave the top two a larger share
  by chance, and still far below the sharing set's.
- The set like the paper's, ten sharing among twenty, sits between
  (0.63 to 0.71; 0.31 to 0.63 from the plane, by repetition): the
  tasks that share nothing pull the top two off the shared plane. Its
  numbers are its true updates' to a few hundredths: the procedure
  reports what the examples hold.
- The gauge: on B alone the procedure lay nearer the shared plane than
  on the updates in all five repetitions, and after a random change of
  gauge, which changes no update, B's distance moved (nearer in one
  repetition, farther in four). The paper's way for adapters, the
  factors apart, gives an answer that depends on their gauge.
- The paper's rule (the fewest directions for tau = 0.9) keeps 5 in
  the mixed set, against 5 to 7 in the controls and 2 in the sharing
  set alone: mixed, it does not recover the two shared directions.
- Limits: the sharing is exact and built in, in 8 dimensions, with
  controls at both sizes compared; the procedure telling sharing from
  its absence here does not say real adapters share.

### The verdict on H7 (step topology-review)

For, at toy scale, by tests that are weak here. Part 1: free factors,
the Stiefel basis and the Grassmann step reached the same loss and the
same plane with different factors, and a fixed random plane stayed at
the loss its plane allows, as written for H7; but for this layer the
closest update of rank 2 is unique, so the loss alone forces the
agreement, and the two-layer model where it would not was named in H7
and not run. Part 2: the shared-subspace procedure, on the updates B A,
finds the shared plane from the ten tasks that share it, and not from
tasks that share nothing or from untrained updates, at twenty and at
ten: as written for H7. Two findings beyond the conditions: mixed
among tasks that share nothing, the shared plane is found only
partly, and the paper's rule keeps five directions, not the two
shared; and on the factors B alone, the paper's way for adapters, the
answer moves with a change of gauge that changes no update. The
sharing was exact and built in, in 8 dimensions: the procedure can
tell sharing from its absence when it is there to find; whether real
adapters share is X_eTaL-fine-tuning's question.
