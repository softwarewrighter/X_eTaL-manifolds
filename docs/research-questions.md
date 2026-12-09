# Research questions

The one question every demo serves (docs/plan.md):

> How does the geometry of a representation, a parameter space or a
> computational transformation influence how a machine-learning model
> learns and performs inference?

Five research areas carve it up; three hypotheses, H1 to H3, are what
the first release tests, a fourth, H4, Saga 5's, and H5 to H7 Saga 4's. For each hypothesis, before any run: the
experiment, the data, the choices compared, the measures, the budget
held equal, and what result counts for it, against it, or leaves it
open (plan, principle 3: a null result is a result). The experiment
schema at the end says what a preset, a run's record, a comparison and
a baseline hold.

## The five research areas

| Area | Question | Track (demo.toml) | Explorer |
| ---- | -------- | ----------------- | -------- |
| the data manifold | does the data lie near a curved thing of low intrinsic dimension, and what does a method that knows it gain? | start, representation | manifold-tour, baseline-knn |
| representation geometry | does the space a model puts its points in (flat, spherical, hyperbolic; its curvature and dimension) change what it learns? | representation | representation-explorer |
| optimization geometry | does the metric of a training step (plain, preconditioned, natural, on a manifold) change the path and the cost of training? | optimization | optimization-explorer |
| constrained transformations | does holding a transformation to a set (doubly stochastic, orthogonal, low rank) keep a deep network stable, and at what cost? | constraints | mhc-explorer |
| dynamics on manifolds | when a network is a flow, what does the field's geometry (gradient or not; flat or held to a manifold) do to where it carries points? | dynamics | dynamics-explorer |

A sixth, adaptive geometry (learning the geometry with the model), is
H3 and Saga 2's.

## H1: a geometry that matches the data's structure helps a representation

**Claim.** Points with a directional structure are better represented
on a sphere, points with a hierarchical (tree) structure in a
hyperbolic space, and flat clusters in a flat space, than in the other
two spaces at the same dimension: distances are kept with less
distortion and a simple classifier on them is at least as accurate.

**Experiment** (representation-explorer, steps representation-sphere
and representation-hyperbolic). Three seeded data sets of the
experiment kit, each built with a known structure: flat clusters (k
Gaussian blobs in the plane, with labels), directions (unit vectors in
three dimensions in cones about a few axes, with labels; their lengths
carry nothing), and a tree (a rooted tree of depth 4 and branching 3,
whose distances are the path lengths). Each set is embedded in three
spaces at the same dimension: the flat plane (dimension 2), the sphere
(the unit sphere in three dimensions, intrinsic dimension 2) and the
Poincare disk (dimension 2). The embedding is fitted by the same
method in each space (gradient descent on the distortion with the
space's own gradient step: Manifold's step for the sphere and the
ball), from the same seeded start, for the same number of steps and
the same learning rate schedule.

**Measures** (G8): distortion (the average over pairs of
|d_space / d_true - 1|, and the worst pair); nearest-neighbor accuracy
under the space's distance (k = 5, a held-out quarter); the accuracy of
a logistic classifier on the embedded coordinates (Learn's, same
steps); the mean of each class on the space and how far the plain mean
is off it; steps to reach a distortion target; cost counted (numbers
trained, operations per step).

**Held equal.** Dimension, data, split, seed, steps, learning rate,
the fitting method, the classifier.

**Counts for H1.** For each data set, the matching space has the
lowest distortion by a margin larger than the spread over three seeds,
and its accuracy is at least the others'.

**Counts against H1.** The flat space is within the seed spread of the
matching space on distortion for the directional or the tree data, or
beats it on accuracy; or the matching space wins on distortion and
loses on accuracy (the deception of H3, seen early).

**Leaves it open.** Mixed results across the three seeds; a win on
distortion with no difference in accuracy (then H1 holds for the
representation and says nothing about the task, and the page says
so).

**The baseline row.** baseline-knn: k nearest neighbors under the
straight-line distance on all three data sets, the row every H1 entry
is set against.

## H2: a constraint on a transformation keeps a deep network stable

**Claim.** Mixing residual streams by doubly stochastic matrices
(mHC) or orthogonal matrices keeps the size of the signal forward and
of the gradient backward within a fixed range through any depth, where
free mixing (hyper-connections) lets them grow or shrink by a factor
that increases with depth; and a small model so constrained trains as
well or better at depth, at a cost that is measured.

**Experiment** (mhc-explorer, steps mhc-matrices and mhc-depth).
Mixing's stack: n = 4 streams of width 8, a block per layer (a small
dense layer with a nonlinearity, as a stand-in for a transformer
block), and a mixing matrix per layer that is one of: plain residual
(the identity), free (hyper-connections: a learned n by n matrix),
doubly stochastic (Sinkhorn's iteration on exp of learned logits, k
sweeps, k a control), orthogonal (the nearest orthogonal matrix by the
SVD of a learned matrix). Depths 4, 8, 16, 32. First untrained (the
matrices seeded), measuring the gain through the stack; then trained
on one small task (the flat-clusters classification of the kit) at
each depth.

**Measures.** The size of the signal after each layer and of the
gradient before it (the largest and the mean over a batch); the
composite gain (the largest absolute row sum forward, column sum
backward, as the mHC paper measures it) by depth; the row and column
sum errors of each doubly stochastic matrix after k sweeps; the
singular values of each mixing matrix and of the composite; the mean
of the streams kept and their differences shrunk (the two channels of
the Birkhoff-geometry paper); training loss by step and held-out
accuracy at each depth; numbers trained and operations per step.

**Held equal.** Data, split, seed, width, depth, block, steps,
learning rate, initialization (the free matrices start at the identity
too).

**Counts for H2.** The composite gain of free mixing grows with depth
(by more than 10 at depth 32) and the constrained ones stay within [0.5,
2]; and at depth 32 the constrained models reach a lower loss or an
accuracy higher by more than the seed spread, at a cost per step
within 2x of the free one.

**Counts against H2.** Free mixing's gain stays bounded at these
depths (then the instability needs a depth or a width this repository
does not build, and the page says so); or the constrained models train
worse at every depth; or doubly stochastic mixing collapses the
streams to their mean (the difference channel fading, as the
Birkhoff-geometry paper predicts) and loses accuracy to the plain
residual.

**Leaves it open.** Stability shown (the gain bounded) with no
difference in training at the depths tried: H2's first half holds and
its second half is untested at this scale, which the page says in
those words.

**What the papers say, for the record.** mHC (DeepSeek, 2025) reports
the gain reduced from about 3000 to about 1.6 at 27B parameters and a
loss lower by 0.021; KromHC (2026) and the Birkhoff-geometry paper
(2026) both note the twenty Sinkhorn sweeps leave the constraint
approximate; the PEFT paper (2026) found that in fine-tuning the
identity mixing beat a learned one. None of these is reproduced at
toy scale by this repository until it is; docs/papers.md says which
claims were read and how.

## H3: geometry learned with the model can beat geometry chosen for it, and can also deceive

**Claim.** On a data set that mixes structures (part flat, part
hierarchical), a curvature learned with the model reaches a lower
loss than any one fixed curvature; and the learned curvature can
improve the task loss while making the geometry less faithful (the
distortion worse), so task loss alone does not validate a geometry.

**Experiment** (Saga 2, learned-curvature; the measures are fixed
now so Saga 1's experiment kit records them). The tree data and the
flat clusters mixed; a representation in a space of curvature c, c
fixed at -1, 0, +1 and c learned by gradient descent with the model
(the mixed-curvature and adaptive-curvature literature, docs/papers.md);
the same classifier, steps and seeds.

**Measures.** Loss and accuracy by step; distortion against the data's
true distances by step; the learned c by step; cost.

**Held equal.** As H1, plus the parameterization of c.

**Counts for H3.** Learned c reaches a loss lower than every fixed c by
more than the seed spread, on the mixed data; and in at least one run
the distortion worsens while the loss improves.

**Counts against H3.** A fixed c matches or beats the learned one;
or the learned c settles at one of the fixed values (then learning
bought nothing a choice would not have).

**Leaves it open.** The learned c wins on loss and the distortion also
improves: H3's first half holds and its second (the deception) is not
seen on this data.

## H4: independently trained models share a representation up to a rotation and a scale

Written 2026-12-02, before any run of the demo (step platos-planning
of Saga 5), from the Hazy Research post "Plato's Key" (read at
source, `docs/papers.md`) and the user's literate experiment
`docs/platos-key.org`, whose one run (seed 1: five damaged facts,
five recovered) is the starting point and is not counted for or
against H4: it was seen before this was written.

**Claim.** Two small networks trained independently on the same facts
(different seeds, different hidden widths) build hidden
representations (keys: the first layer's output for each fact) that
are related, closely enough to carry facts across, by a rotation and
one scale fitted on paired training facts (orthogonal Procrustes on
centered keys). A fact the recipient answers correctly whose key has
been damaged is answered correctly again when the donor's key for it,
mapped by that rotation and scale, is put in its place, with the
recipient's later weights unchanged. This is the post's claim at toy
scale; the toy tests the mechanism, not the post's numbers.

**Experiment** (Saga 5, demos/platos-key, part 2; part 1 checks the
fitting itself on constructed data with known answers). The
document's facts (one-hot subjects, 12 answers), two two-layer
networks of hidden widths 10 and 12, trained to the same budget;
facts split by fact into train (the pairs the map is fitted on),
validation and test, and a second split holding out whole answers
(classes) as well; the recipient's keys damaged for the test facts as
the document does it (its first-layer weights for those facts
replaced by random values, the later weights kept).

**Compared, on the same keys, splits, seeds and budget.** The rotation
and scale (Procrustes, by the SVD); ridge regression, an affine map
(plain and rescaled to the recipient's spread); the rotation with a
least-squares scale; the rotation inside the top k principal
components, k swept; no alignment (the donor's keys as they are,
where the widths allow, and otherwise padded).

**Controls.** The self-swap, the recipient's own undamaged key, as the
reference (the most the map could restore); random rotations and
shuffled pairs (the map fitted on mismatched facts); random keys of
the recipient's spread; five seeds of the whole pipeline (data split,
both initializations, the damage).

**Measures.** Recovery: of the test facts the recipient answered
correctly before the damage and wrongly after it, the share answered
correctly through the mapped key (hits over count; undefined when the
count is 0, reported as such); per fact; the fit's residual on the
training pairs and on held-out pairs; the orthogonality error of the
map; for the rank sweep, recovery against k; cost (multiplies to fit
and to apply).

**The Grassmann measure** (added 2026-12-02 by the user's decision,
before any run of part 2: `plan.md`, Saga 5). Each network's centered
keys for all 24 facts, before the damage, one column per hidden unit,
span a subspace of the space of facts (of dimension at most 23 once
centered: at most 10 and 12 here, whatever the widths). The principal
angles between the two spans are measured: orthonormal bases of each
(left singular vectors by `mx:s_vd`, cut to the numerical rank, ask
GL10's workaround) and the singular values of one basis turned onto
the other, which are the angles' cosines and the canonical
correlations CCA reports; reported whole, with the Grassmann distance
(the norm of the angles), for each seed, the same for each control
(random keys of the same widths, shuffled pairs: the facts of one
network permuted). It reads three nested levels: the same span
(necessary for the claim, and what any invertible linear map between
the networks also gives), matching bases (the rotation claimed) and
one scale (what carries facts). Two cautions written before the run:
spans of dimensions p and q in n dimensions always share p + q - n
directions, which is why all 24 facts are used and not the 18 fitted
(10 + 12 dimensions in 17 would share at least 5); and two random
spans of these sizes are far from orthogonal, so only agreement
beyond the random-key control's counts, never a cosine near 1 by
itself.

**Counts for H4.** Across the seeds, the rotation's recovery is above
every control's by more than the controls' spread (random rotations,
shuffled pairs and random keys at chance or near 0), on held-out
facts; and it holds, possibly lower, when whole answers are held out
of the fit.

**Counts against H4.** The rotation's recovery is within the controls'
spread on held-out facts; or it holds only for facts whose answers
were in the fit (then the map carries answers, not representations);
or it needs the affine map, ridge, while the rotation fails (then
the relation is linear but not a rotation and a scale; the Grassmann
measure then shows the spans agreeing beyond the controls while the
rotation does not carry facts); or the spans agree no better than the
random-key control's (then no linear map carries the representation,
and any recovery the rotation shows is the construction's, not
shared geometry).

**Leaves it open.** The rotation recovers some facts but ridge or the
least-squares scale recovers clearly more (the post's finding was the
reverse); recovery varies so much over seeds that five cannot settle
it; or every map recovers everything (the toy is too easy to tell the
maps apart, and a harder construction is the next step).

## H5: a subspace is learned best as a point of the Grassmann manifold

Written 2026-12-09, before any run (step topology-planning of Saga 4),
from Bendokat, Zimmermann and Absil's handbook and Edelman, Arias and
Smith (both read at source, `docs/papers.md`) and optimization-explorer
part 1, whose sphere is the case p = 1 (there the exponential map and
the cheap retraction took the same number of steps, and the flat step
repaired twice as many: seen before this was written, not counted).

**Claim.** When what is learned is a subspace (the top p principal
directions of data), its answer is a point of the Grassmann manifold
Gr(n, p), not a matrix: a step that moves the subspace (the gradient's
horizontal part, (I - Y Y') G, then a step that keeps the columns
orthonormal) learns it in fewer steps and more reliably than a flat
step on the matrix, and which step keeps it there (the exponential
map along the geodesic, or a QR retraction) matters little.

**Experiment** (demos/grassmann-pca). Part 1: a known covariance A
(n = 6, p = 2; the gap between the p-th and (p+1)-th eigenvalues swept
over three values), the top-p subspace found by ascent on tr(Y'AY)
from the same starts: the flat gradient step with no repair; the flat
step repaired by orthonormalizing (Matrix's Gram-Schmidt); the
Riemannian step with a QR retraction; the Riemannian step by the
exponential map (handbook 3.10); conjugate gradient on the manifold
(Edelman et al. section 3.3, the line search along the geodesic). The
same rate for the first four, chosen on one gap and kept. Part 2: the
same subspace learned from samples streamed one at a time (no A
formed): Oja's flat rule against the Riemannian stochastic step with
a retraction, the same samples, rates and budget.

**Controls.** The answer itself, from Matrix's eigenvectors (the
reference every angle is measured to); a random p-dimensional subspace
(the chance level of the principal angles, so no angle is read without
it); five seeds of the starting point and, in part 2, of the samples.

**Measures.** The principal angles to the true subspace and the
Grassmann distance (their norm), by step: the measure that does not
change when the basis turns, so a flat method is not charged for
rotating its basis inside the right subspace; steps to a distance of
1e-6 (part 1) and the distance after a budget (part 2); the columns'
departure from orthonormal, |Y'Y - I|; operations counted per step.

**Counts for H5.** Across the seeds and gaps, every step held to the
manifold reaches the subspace, and the flat step with no repair does
not or takes clearly more steps; in part 2, the Riemannian step's
distance after the budget is below Oja's by more than the seeds'
spread; the exponential map and the QR retraction within that spread
of each other.

**Counts against H5.** The flat step repaired reaches the subspace in
as few steps as the Riemannian ones (Edelman et al. found their flat
CG with QR as fast: then the manifold's machinery adds cost and
nothing else, and the page says so); or in part 2 Oja's rule is as
close after the budget (it normalizes implicitly at small rates).

**Leaves it open.** The exponential map and the retraction differ by
more than the seeds' spread (then the choice of step matters, against
the claim's last clause, which is worth its own measurement); the
gap decides everything (every method fast on a wide gap, all slow on
a narrow one: then the problem, not the geometry, sets the rate).

## H6: what a layer may do to a shape (bend, separate, add a dimension) decides what it can learn

Written 2026-12-09, before any run (step topology-planning), from the
Ricci-flow paper of Hehl, von Renesse and Weber and Augmented Neural
ODEs (both read at source, `docs/papers.md`) and dynamics-explorer,
whose flow on the circle could not change the circle's topology (seen
before this was written, not counted).

**Claim.** A flow in the data's own dimension is a smooth invertible
map, so it can bend a shape but not cut, join or unlink it: on two
linked rings in three dimensions it cannot make the classes separable
by a plane, while the same flow with added dimensions, or a plain
network whose layers may fold, can. And as a trained network
separates the classes, its layers' neighborhood graphs change as a
discrete Ricci flow does (Hehl et al.): edges in negatively curved
regions stretch, positively curved ones contract, which an untrained
network and one trained on shuffled labels do not show.

**Experiment** (demos/topology-and-dimension). Part 1: two linked
rings (and, as the easy case, two unlinked ones) in three dimensions,
each class a ring; the classifier a linear read-out after: a flow in
three dimensions (Euler steps of a small field, dynamics-explorer's,
with the step small enough that each map stays invertible, checked);
the same flow in four dimensions (Augmented Neural ODEs' added
dimension, zero at the start); a plain two-layer ReLU network; the
same budget of numbers trained and of steps. Part 2: a Swiss roll and
the rings through a small ReLU network, each layer's k-nearest-neighbor
graph, its Forman curvature (exact from degrees and triangles: the
user's choice, 2026-12-09) and the paper's local coefficient, the
correlation per vertex between the change of neighborhood distances
across a layer and the neighborhood's curvature (negative meaning
Ricci-flow-like); before and after training.

**Controls.** Part 1: the unlinked rings (every method should
separate them, so a failure on the linked ones is the topology's);
each map's invertibility measured (the smallest Jacobian determinant
over the points, its sign). Part 2, the lesson of platos-key: the
same network untrained, and trained on shuffled labels to the same
budget, so a curvature change that the labels alone force (any network
that separates classes pulls each class together) is told apart from
one the geometry shows; k swept (the graph's scale); five seeds.

**Measures.** Accuracy, train and held out; the linking of the rings
after each map (the classes' separability by a plane: the read-out's
accuracy; and, for the picture, the rings drawn after each layer);
the per-class connected components of each layer's graph (topology
kept or changed); the Forman curvature's distribution by layer; the
Ricci-flow coefficient, trained against the controls.

**Counts for H6.** The three-dimensional flow stays near chance (or at
the best a plane can do on linked rings, measured on the input) while
remaining invertible, and the augmented flow and the ReLU network
separate them, on every seed; the unlinked rings separated by all
three. The coefficient is negative after training on most vertices
and clearly below both controls' over the seeds.

**Counts against H6.** The three-dimensional flow separates the linked
rings while its maps stay invertible (then our discretization or our
reading of "linked" is wrong, and the page says so); or the
coefficient is as negative for shuffled labels or untrained networks
(then at toy scale it measures something other than learning: degree
correlation, which Hehl et al. name for a global coefficient, is the
first suspect).

**Leaves it open.** The flow separates only by losing invertibility
(a large step), which the measure shows; the coefficient depends on k
more than on training; Forman and the paper's Ollivier-Ricci could
disagree, which this saga does not measure.

## H7: a low-rank weight update is a subspace and its coefficients, and the subspace is what is learned

Written 2026-12-09, before any run (step topology-planning), from the
universal weight subspace paper (read at source, `docs/papers.md`),
Absil's and Boumal's Stiefel and Grassmann chapters, and the boundary
the user set (2026-12-08): the geometry here, the adapters in
X_eTaL-fine-tuning.

**Claim.** An update Delta W = B A of rank r is fixed, up to the
factorization's gauge (B A = (B R)(R^-1 A)), by its column space, a
point of Gr(m, r), and its coefficients in it: two factorizations that
fit equally well reach the same subspace whatever their bases;
holding the basis orthonormal (Stiefel) or stepping on the subspace
(Grassmann) learns it as well as free factors, and keeping a fixed
subspace learns only what lies in it. And the updates of several tasks
share principal directions beyond chance only when their targets do.

**Experiment** (demos/geometric-weight-updates). Part 1: a small
linear (then two-layer) model, a frozen weight W0 and a target update
of rank r = 2 in m = 8 (constructed, so its subspace is known);
trained: free factors (B, A by plain gradient); a fixed random column
space with trained coefficients; an orthonormal basis held to the
Stiefel manifold by a retraction with free coefficients; the column
space stepped on the Grassmann manifold with the coefficients solved;
a rank that grows from 1 (a change of dimension, not a smooth
deformation, said on the page). Part 2: about 20 tasks, half whose
target updates share a 2-dimensional subspace and half that share
nothing; each update trained; the shared subspace found as the paper
does (the stacked updates centered, their top directions), but of
Delta W, the gauge-invariant object.

**Controls.** Part 1: the target's own subspace (the best a fixed
subspace can do) and a random one; five seeds. Part 2: the same
procedure on the tasks that share nothing, and on untrained updates
(the initialization alone), which the paper does not run: shared
directions found there are the procedure's, not the tasks'.

**Measures.** Loss, train and held out; the principal angles from the
learned column space to the target's; the factors' gauge (how far B
and A drift while B A does not); numbers trained; steps to a loss.
Part 2: the explained variance of the top directions and the angles
to the true shared subspace, for sharing tasks against both controls.

**Counts for H7.** Free, Stiefel and Grassmann updates reach the same
column space (angles within the seeds' spread) at the same loss,
their factors differing; the fixed random subspace stays at the loss
its projection allows; in part 2 the sharing tasks' top directions lie
near the true shared subspace and explain clearly more than the
controls' do.

**Counts against H7.** The free factors' column space differs from
the constrained ones' at equal loss (then the subspace is not what is
learned); or the non-sharing tasks and untrained updates show top
directions as strong (then a shared subspace by this procedure says
nothing about the tasks, and the page says what that means for the
universal subspace claim at toy scale only).

**Leaves it open.** The constrained steps differ in speed but not in
the end point (the geometry changes the path, not the answer: worth
saying, not a verdict); the rank that grows lands on r only with a
threshold that decides the answer.

## The experiment schema

What every comparison shares (step experiment-kit builds it; the
kinds here are fixed now).

**A preset** (`demos/<slug>/presets/<name>.xtl` or `.txt`, data not
code): the seed; the data set (its name and the parameters it was
generated with: sizes, noise, depth and branching for the tree); the
split (the held-out fraction and the seed of the split); the choices
compared, as a list of names the program understands (`flat`,
`sphere`, `ball`; `identity`, `free`, `stochastic`, `orthogonal`);
the budgets (steps, learning rate and its schedule, the number of
Sinkhorn sweeps, the dimension); the tolerances (what counts as on the
manifold, what counts as converged); the measures to record.

**A run's record** (what the program prints, and what a page replays):
for each choice compared, the diagnostics of G8 that apply, each
marked measured or analytical: training loss by step; held-out
accuracy; the size of the update by step; numerical stability (the
largest value seen, whether any step was rejected); constraint
violation (off the manifold, row and column sum errors, distance from
orthogonal, by step); geometric distortion; cost counted (numbers
trained, operations, iterations). Every number from the X_eTaL run;
the record is deterministic from the preset.

**How two runs are compared.** Same preset but for the choice; the
difference of each measure, and the spread of the measure over the
three seeds of the preset family, so a difference smaller than the
spread is reported as none. A comparison table on a page names the
measure, the two values, the difference and the spread; it says
"better" only for a measure with a direction, and never for the
geometry.

**What goes into a reg-rs baseline.** The record as printed: every
measured number at the printed precision, so a later X_eTaL or a
later library is tested against today's results (G7). What never
does: runtime (measured apart, on the page's "cost" line as a count
of operations, never as seconds), the build host, dates, anything
from the browser's own state (an angle, a mode).
