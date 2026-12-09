# Topology and subspaces: the plan of Saga 4

Written at step topology-planning (2026-12-09). The saga builds three
demos, in the order the user set (2026-12-08): PCA as descent on the
Grassmann manifold, topology and dimension, geometric weight updates.
The papers are read at source first (`docs/papers.md`, "Grassmann
geometry, for Saga 4" and the Ricci-flow row); the hypotheses the
demos test, H5 to H7, are written in `docs/research-questions.md`
before any run.

## What is settled

- **Three demos, seven steps**: a library step first (Manifold's
  Grassmann and Stiefel words, since all three demos use them), then
  two parts per demo, then topology-review.
- **The boundary with X_eTaL-fine-tuning** (the user, 2026-12-08): the
  geometry here, the adapters there. Here: Stiefel and Grassmann steps
  on a toy low-rank update of a small model trained in X_eTaL, the
  update's column space measured by principal angles, and the shared
  subspace of many such toy updates with its controls. There: LoRA on
  real models, adapter training, the universal weight subspace's own
  adapters and EigenLoRAx, X_eTaL-fine-tuning's Saga 3 (shared
  subspaces). A function both need (principal angles, the rank cut,
  Procrustes) is asked of X_eTaL-libraries, not written twice.
- **The Grassmann-flows sequence model** (arXiv 2512.19428) is
  cataloged only (the user, 2026-12-09): read at source, it uses no
  manifold operation (Plucker coordinates of pairs of token vectors,
  not imposed to lie on the Grassmannian) and has no control that
  removes the Grassmann structure.
- **The graph curvature** is Forman's only (the user, 2026-12-09):
  exact from degrees and triangles, cheap enough for the browser.
  Ollivier-Ricci, which the Ricci-flow paper also uses, needs an
  optimal-transport solve per edge and is not measured; the page says
  so.
- **grassmann-pca has a streaming part 2** (the user, 2026-12-09):
  learning the subspace from samples, where noise may make the step's
  geometry matter more than on the exact problem.
- **Scale** (plan G10): n = 6 to 8, p and r = 2, networks of at most a
  few hundred weights, five seeds. A part whose runs take more than a
  few seconds in the browser is trained offline (`train/`), its
  records replayed on the page and in the CLI baselines, as
  platos-key part 2 does.
- **Controls that keep the labels and nothing else**, platos-key's
  lesson (`docs/review.md`, Saga 5): wherever agreement could be what
  the labels or the procedure force, a control keeps them and removes
  the rest: shuffled labels and untrained networks for the curvature;
  tasks that share nothing and untrained updates for the shared
  subspace; a random subspace for every principal angle.

## Where each function goes (rule 3)

Checked at the pins (X_eTaL-libraries 3465af3; X_eTaL-ML 39f9ebe).

| What | Where | At the pin | Ask, and the workaround meanwhile |
| ---- | ----- | ---------- | --------------------------------- |
| the horizontal projection (I - Y Y') G, the Riemannian gradient of a function of a subspace | Manifold (rule 3a: a step on a manifold) | no | new in Manifold, step grassmann-library |
| the exponential map (handbook 3.10), the logarithm (handbook Algorithm 3), the geodesic | Manifold | no | new, from `mx:s_vd` and Trig's `a_sin` |
| the QR retraction, and the Stiefel retraction for weight updates | Manifold | Matrix's `mx:o_rthonormal` (modified Gram-Schmidt on rows, twice: the Q of a QR with a positive diagonal) | new in Manifold, a line on `o_rthonormal` of the transpose |
| parallel transport of a direction along the geodesic (Edelman et al. 68), for conjugate gradient | Manifold | no | new |
| the Grassmann distance | Manifold | no | new, from the principal angles |
| principal angles between two subspaces | X_eTaL-libraries, Matrix (general linear algebra: a repository with no interest in manifolds computes canonical correlations) | no | **GL12**, asked at this step; meanwhile Manifold's `g_rassmannAngles` (step grassmann-library), each angle from its cosine and its sine by the arctangent, so a small angle keeps its digits (the handbook warns only of cosines above 1) |
| the SVD cut to its rank | Matrix | no | GL10 (open), written where used |
| a random subspace (the chance control) | Kit | Kit's `n_ormals` | new in Kit: seeded normals orthonormalized |
| linked and unlinked rings | Kit (this repository's data with known structure) | no | new in Kit, step topology-rings; the Swiss roll is Manifold's `r_ollPoints` |
| a flow unrolled, plain and augmented | X_eTaL-ML, Net or Flow | no | GM6 (open): written out in the program as dynamics-explorer's is (a demo never reaches into another) |
| the k-nearest-neighbor graph of a layer | X_eTaL-libraries | Graphs' `a_djacency`, `c_omponents`; no distances in n dimensions | GL1 (open) for the distances, written in the program |
| Forman curvature of a graph's edges | X_eTaL-libraries, Graphs (network science uses it with no interest in manifolds) | no | **GL13**, asked at this step; written in the program meanwhile |
| the Ricci-flow coefficient (Hehl et al.: per vertex, the correlation of the change of neighborhood distances with curvature) | Manifold (a measure of feature geometry, wanted only here) | no | new in Manifold, step topology-graphs |
| Oja's rule | the program | one line | none: it is the control |
| the low-rank model, its factors and their steps | the program | NN's `d_ense` | none beyond GM13 (open) for a hidden layer's output |

Every gradient a library word gives is checked against central
differences, and every constraint's violation is tested (rule 3b):
the retraction's |Y'Y - I|, the horizontal projection's |Y'D|, the
logarithm inverting the exponential within its injectivity radius
(pi/2), the transport keeping a direction horizontal.

## The demos

### grassmann-pca (track optimization; H5)

`compares`: the flat step, the flat step repaired, the Riemannian step
with a QR retraction, the Riemannian step by the exponential map,
conjugate gradient on the manifold. `problem`: the top 2 principal
directions in 6 dimensions.

- **Part 1, descent on a known covariance** (step grassmann-descent).
  A covariance with its eigenvalues set (three gaps between the
  second and third), five seeded starts, a rate chosen on one gap and
  kept; the angles to the answer by step, steps to 1e-6, |Y'Y - I|,
  operations. The picture: for n = 3 and p = 2, the subspace a plane
  through the origin, turning toward the answer (the shared turning
  view), and the case p = 1 as optimization-explorer's sphere. In the
  browser.
- **Part 2, learning from samples** (step grassmann-streaming).
  Samples drawn one at a time from the same covariances; Oja's rule
  against the Riemannian stochastic step with a retraction, the same
  samples and rates; the distance after the budget, by seed. In the
  browser if the budget allows, else trained offline.

### topology-and-dimension (track dynamics; H6)

`compares`: a flow in the data's dimension, the flow with an added
dimension, a plain ReLU network. `problem`: two linked rings in three
dimensions; a Swiss roll.

- **Part 1, the rings** (step topology-rings). Linked and unlinked
  rings; the three models at the same budget; accuracy, each map's
  smallest Jacobian determinant, the rings drawn after each layer
  turning in three dimensions (the augmented flow's fourth coordinate
  shown as color). In the browser.
- **Part 2, the neighborhood graph** (step topology-graphs). Each
  layer's k-nearest-neighbor graph, its components by class, Forman
  curvature, the Ricci-flow coefficient, trained against untrained
  and shuffled labels, k swept, five seeds; trained offline, replayed.

### geometric-weight-updates (track constraints; H7)

`compares`: free factors, a fixed random subspace, a Stiefel basis, a
Grassmann step, a growing rank. `problem`: a rank-2 update of a
frozen 8 by 8 weight.

- **Part 1, one update** (step weight-subspaces). The five ways of
  learning a constructed update; loss, the column space's angles to
  the target's, the factors' gauge drift, numbers trained. In the
  browser.
- **Part 2, a shared subspace** (step weight-shared). About 20 tasks,
  half sharing a subspace; the paper's procedure applied to Delta W
  (the gauge-invariant update), against tasks that share nothing and
  untrained updates; trained offline, replayed.

### Review (step topology-review)

Every page read cold from its text alone (as `docs/review.md`); H5 to
H7's verdicts in `docs/experiments.md`; `just gate --full`; publish;
the next saga planned with the user.

## What is not done here

A demo of the Grassmann-flows sequence model; Ollivier-Ricci
curvature; adapters of real models; the universal subspace of real
weights; Newton's method on the Grassmann manifold (Edelman et al.
4.8: its linear solve per step is shown by its equation on the page,
not run, unless part 1 finds room); networks whose topology changes as
they train.
