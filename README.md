<h1>
  <img src="images/xetal-logo-orange.png" alt="X_eTaL logo" height="60" align="absmiddle">
  <img src="images/x-etal-manifolds-title.svg" alt="X_eTaL manifolds" height="40" align="absmiddle">
</h1>

Exploring the geometry of machine learning, in
[X_eTaL](https://github.com/softwarewrighter/X_eTaL), the eXperimental
Extensible Typed Array Language: small experiments that change the
shape of the space a model works in and measure what that does, with
every number computed by a short array program you can read.

**Blog series: [Deep Learning](https://blog.softwarewrighter.com/series/#deep-learning)** -- research papers
reproduced and analyzed in X_eTaL.

## Summary

A neural network is usually described with vectors, matrices and
gradients. Each of those is also a piece of geometry: the vectors
live in a space that has a shape, a gradient points "downhill" only
once you have said how distance is measured, and a matrix a network
learns may be held to a set of permitted matrices. These are choices,
and they can be changed one at a time.

This repository asks one question:

> How does the geometry of a representation, a parameter space or a
> computational transformation influence how a machine-learning model
> learns and performs inference?

It is a laboratory, not a gallery and not a geometry library. Every
demo holds to one rule: it compares at least two geometric choices on
the same small machine-learning problem (the same data, split, seeds
and budget), explains why the choice could matter, and measures the
difference. A result that says "this geometry cost more and helped
nothing" is kept and shown.

Five things are kept apart, because each can be changed without the
others:

| Idea | The question it answers |
| ---- | ----------------------- |
| manifold | what space do the data or the representations occupy? |
| vector field | which way does a point move from each place? |
| metric | how are distance, angle and steepness measured? |
| topology | how is the space connected; what holes and loops has it? |
| dynamics | how does a representation move through training or inference? |

What a page promises:

- **One arc.** A question in plain words; the intuition with a
  picture; the mathematics with every symbol explained; an experiment
  you change; an actual small model trained or run; the comparison;
  what it shows, what it does not, and which papers go further.
- **Every number is real.** The points, paths, distances and loss
  figures on a page come from the X_eTaL program it shows; the
  browser's own code draws them and never recomputes them.
- **Words used carefully.** A data manifold, a parameter space and a
  constraint set are different things. The set mHC holds its mixing
  matrices to, the Birkhoff polytope, is a polytope with corners, not
  a smooth manifold, and the pages say so.
- **Nothing oversold.** Figures are marked measured or analytical,
  experiments are small and deterministic, and no geometry is called
  better without the measurement and its limits.

## The X_eTaL repositories

| Repo | What it is |
| ---- | ---------- |
| [X_eTaL](https://github.com/softwarewrighter/X_eTaL) | the language, interpreter, REPL, editor, notebook and browser playground |
| [X_eTaL-demos](https://github.com/softwarewrighter/X_eTaL-demos) | visual array and scientific computing demos |
| [X_eTaL-ML](https://github.com/softwarewrighter/X_eTaL-ML) | machine-learning demos and libraries |
| [X_eTaL-fine-tuning](https://github.com/softwarewrighter/X_eTaL-fine-tuning) | lessons and experiments in fine-tuning, adapters and weight editing |
| **X_eTaL-manifolds** (this repo) | experiments in the geometry of machine learning |
| [X_eTaL-games](https://github.com/softwarewrighter/X_eTaL-games) | interactive games and puzzles |
| [X_eTaL-libraries](https://github.com/softwarewrighter/X_eTaL-libraries) | reusable function and macro libraries |
| [X_eTaL-extensions](https://github.com/softwarewrighter/X_eTaL-extensions) | native Rust extensions and the extension ABI |
| [X_eTaL-gpu](https://github.com/softwarewrighter/X_eTaL-gpu) | X_eTaL programs on GPUs, old ones included (OpenCL) |
| [X_eTaL-fpga](https://github.com/hardwarewrighter/X_eTaL-fpga) | X_eTaL programs as hardware (FPGA circuits) |

## The road

Three hypotheses, each tested with a result that can come out against
it ([`docs/plan.md`](docs/plan.md)):

| # | Hypothesis | The test |
| - | ---------- | -------- |
| H1 | Geometry matching: a space whose geometry matches the structure of the task can improve learning efficiency or generalization | flat, spherical and hyperbolic representations on flat, directional and hierarchical data |
| H2 | Geometric constraints: holding a network's transformations to a constraint set can improve stability and the propagation of information | plain residual, free, doubly stochastic and orthogonal mixing of residual streams at growing depth |
| H3 | Adaptive geometry: learning the geometry together with the model can beat a fixed geometry on mixed tasks | fixed, trainable and mixed curvature on the same data |

The first release is a research foundation and four explorers:

| Explorer | The ML problem | What is compared | The question |
| -------- | -------------- | ---------------- | ------------ |
| Representation | classification and clustering | flat, spherical and hyperbolic space | does it matter what shape of space a model keeps its points in? |
| Optimization | training a small model | Euclidean and metric-aware gradient steps | is "downhill" one direction? |
| mHC | several residual streams mixed at every layer | free, doubly stochastic and orthogonal mixing | what may the mixing be allowed to do? |
| Dynamics | a state that moves step by step | gradient flow and general vector fields; a flow in flat space and one held to a sphere | what decides where a state goes, and must it head downhill? |

Later, each planned when it is reached: learned curvature, the
geometry of attention and generative flows; a laboratory of
constraint sets beyond mHC; topology, dimension and evolving
low-rank subspaces.

## Demos

| Demo | Track | What it shows | Where |
| ---- | ----- | ------------- | ----- |
| [manifold-tour](demos/manifold-tour/) | start | what a manifold is, on five of them: the circle, the sphere, the torus, the Swiss roll and the Poincare disk, each drawn by X_eTaL from its own map and turning in the browser, with its flat view and one measurement each of near and far (the straight line through the space against the distance along it: near pairs agree, far pairs do not); and what each is for in the experiments to come | [live](https://softwarewrighter.github.io/X_eTaL-manifolds/manifold-tour/), `just run manifold-tour` |
| [sphere-hello](demos/sphere-hello/) | start | six points on the unit sphere: pick a pair and read the straight line through the sphere and the great circle along it; the two order every point's neighbors the same way (checked on the numbers); the plain average of the points is inside the sphere, and the mean along it is a different point | [live](https://softwarewrighter.github.io/X_eTaL-manifolds/sphere-hello/), `just run sphere-hello` |
| [baseline-knn](demos/baseline-knn/) | start | k nearest neighbors under the straight-line distance on the kit's three data sets (flat clusters, directions turning, a tree), the same seeded split, the held-out points and the guesses drawn, each run's record: the row every comparison of H1 is set against (`docs/experiments.md`); and how badly a plain layout of the tree keeps its distances | [live](https://softwarewrighter.github.io/X_eTaL-manifolds/baseline-knn/), `just run baseline-knn` |
| [representation-explorer](demos/representation-explorer/) | representation | three data sets of the kit in three spaces. Part 1: the same points kept flat (the straight line) and on the unit sphere (the angle), on the flat clusters and the directions: three distances on the same pairs with one worked in full, a shortest path and a mean in each space, nearest neighbors and the decision boundary under each distance, a small classifier trained on each representation with everything else held equal, the distortion of each. Part 2: the Poincare disk, its distance worked and its shortest path drawn, the room a tree needs counted; the tree fitted in the plane, on the sphere and in the disk from the same start by the same steps, three starts for the spread, a classifier from each embedding, the same fit at eight curvatures; the H1 table, seven cells of nine, with its null results | [live](https://softwarewrighter.github.io/X_eTaL-manifolds/representation-explorer/), `just run representation-explorer` |
| [optimization-explorer](demos/optimization-explorer/) | optimization | is downhill one direction, and does a ruler pay? Part 1: one bowl-shaped loss that does not change, L = (x^2 + 3 y^2) / 2, its contours and its gradient field, and gradient descent on it from the same start with the same step size policy (an exact line search) under three rulers: the plain step, a step under diag(a, 1) with a as the control from 1/9 to 9, and Newton's direction (the loss's own curvature); the path and the steps to a target change, the bowl does not; the steepest direction at the start under two rulers worked in full with each ruler's unit ball; then on the sphere, the leading eigenvector of a small symmetric matrix climbed to by a step that stays on the sphere (Manifold's) against a flat step repaired afterward, how far the flat step leaves the sphere measured; part 2: a softmax model of six weights trained by plain gradient descent, a diagonal preconditioner and the natural-gradient step (the exact Fisher) from the same start, with one input twenty times too large and as it is, the cost of each step counted: with the bad scaling the metric pays, on clean data it does not (a null result), and undamped the natural step ignores any linear rewriting of the inputs | [live](https://softwarewrighter.github.io/X_eTaL-manifolds/optimization-explorer/), `just run optimization-explorer` |
| [mhc-explorer](demos/mhc-explorer/) | constraints | what may the mixing of residual streams do? Part 1, the matrices: one stream's residual block inside a layer over three streams; the doubly stochastic matrices of size 3 (nine entries, four free) and the path from the identity to uniform mixing; Sinkhorn's iteration worked, its errors by sweep; a doubly stochastic, a free and an orthogonal matrix each mixing one signal 1, 10 and 100 times (the mean kept and the differences forgotten; blown up or dying away; the length kept); the Birkhoff polytope and its corners. Part 2, the stack: the plain residual, free, doubly stochastic and orthogonal mixing in a small network of 4 to 32 layers, the signal and the gradient layer by layer at the start, then trained (48 offline runs, the first steps trained again on the page); the H2 table | [live](https://softwarewrighter.github.io/X_eTaL-manifolds/mhc-explorer/), `just run mhc-explorer` |
| [dynamics-explorer](demos/dynamics-explorer/) | dynamics | must a state head downhill? Part 1: five plane vector fields (attractor, rotation, spiral, saddle, expanding spiral) as arrows with their paths beside the exact ones; divergence and curl by differences; the sum round a loop, zero for the fields from a loss and the curl times the area for those that turn, worked on a square; the rest point's stability from trace and determinant; Euler against Runge-Kutta on the rotation at four step sizes and with the same work; gradient descent on a loss beside simultaneous descent and ascent on the game f = x y, which spirals out, with taking turns and the look-ahead step (extragradient); Part 2: a small network as a field carries the directional points on the sphere to their class, followed flat, put back at the end, or held to the sphere (Manifold's `s_phereFlow`), the same held-out accuracy and the held flow on the sphere to rounding; a circle with interleaved classes, the order kept by a flow held to it | [live](https://softwarewrighter.github.io/X_eTaL-manifolds/dynamics-explorer/), `just run dynamics-explorer` |
| [platos-key](demos/platos-key/) | representation | is one model's key for a fact a turned copy of another's? Part 1, the map on constructed keys: centering and the Frobenius norm worked in full; in the plane, the document's closed-form rotation against the SVD fit, the closed form unable to follow a mirror image; Plato's Key (the Procrustes rotation with the ratio of norms) beside the least-squares scale, ridge and no alignment, fitted on 18 facts and measured on 6 held out, on five recipients built from one donor (a turn and a scale, with noise, a mirror image, a general linear map, a donor in a plane), turning in three dimensions; the map in fewer principal directions; maps chained A to B to C against A to C. Built from the literate document `docs/platos-key.org`. Part 2, H4's test: two networks trained apart on the same 24 facts, one damaged, its lost facts read again through the other's keys under each map and control, five seeds; with six facts held out the rotation gives back 21 of 26 (ridge 22, controls at most 2.2), with three whole answers held out every map 0 of 25; the two networks' keys agree as geometry beyond random controls, about as far as the answers alone make them; H4's verdict: against, at this scale | [part 1](https://softwarewrighter.github.io/X_eTaL-manifolds/platos-key/), [part 2](https://softwarewrighter.github.io/X_eTaL-manifolds/platos-key/?part=2), `just run platos-key` |
| [grassmann-pca](demos/grassmann-pca/) | optimization | does it matter how a step moves a subspace? Part 1, the exact problem: the plane of the top two principal directions of a known covariance climbed to on tr(Y'AY) from five starts at one rate on three eigengaps, by the flat step, the flat step repaired, the Riemannian step by the QR retraction and by the exponential map, and conjugate gradient on the Grassmann manifold; one exponential-map step worked in full and the plane tilting toward the answer in three dimensions. Conjugate gradient arrives in 9 to 19 steps but spends the most multiplies, the two Riemannian steps within one step of each other, the repaired flat step slower at the same rate and at its own rate on a grid of four, the unrepaired one losing its plane on every start. Part 2, from noisy samples: the repaired flat step, Oja's rule, the QR retraction and the exponential map on the same samples at two rates (120 runs offline); Oja's rule settles as close as the Riemannian steps, the repaired flat step nearest on every pair (H5: partly, for it on the exact gradient, against it under noise) | [part 1](https://softwarewrighter.github.io/X_eTaL-manifolds/grassmann-pca/), [part 2](https://softwarewrighter.github.io/X_eTaL-manifolds/grassmann-pca/?part=2), `just run grassmann-pca` |
| [topology-and-dimension](demos/topology-and-dimension/) | dynamics | can a flow unlink two rings? Part 1: two linked rings of points in three dimensions read by a plane after no map, a flow in three dimensions, the same flow in four (an added dimension), and a ReLU network, at one budget on five seeds (40 runs, offline); accuracy on held-out points and on the whole rings, and every map's Jacobian determinant. The three-dimensional flow reads 97.0 to 99.7 percent of the whole rings but all of them on no seed, as an invertible map must; the other two all of them on one seed each. The rings drawn after each map, turning. Part 2: a Swiss roll and the linked rings through a ReLU network of six layers of eight units, trained, untrained and on shuffled labels (five seeds, offline); each layer's k-nearest-neighbor graph at k = 5, 10 and 20, its pieces by class, its Forman curvature, and the local Ricci-flow coefficient of Hehl, von Renesse and Weber. At k = 5 the trained networks join each class into one piece and pull the classes apart, the controls do not; the coefficient is as negative untrained (a null result for it as a measure of learning at this scale). Each layer's graph drawn, turning (H6: against its second half; its first half not met as written either way) |
| [geometric-weight-updates](demos/geometric-weight-updates/) | constraints | what does a low-rank weight update learn, two factors or a plane? Part 1, one update: a rank-2 change of a frozen 8 by 8 layer, its true plane known, learned from 32 noisy examples by free factors (X_eTaL-ML's LoRA words), the same from a start in another gauge, a fixed random plane, a Stiefel basis by retraction, the Grassmann step with the coefficients solved, and a rank that grows from 1 at two thresholds, the true plane fixed as the control (40 runs in the browser). Free, Stiefel and Grassmann end at the same loss and plane with different factors, which the unique closest plane here requires; the ways differ in speed; a fixed random plane stays far off; the threshold decides the grown rank. One Grassmann step worked in full, the gauge worked, and a rank-1 update turning in three dimensions. Part 2, a shared subspace: 30 tasks on the same layer, ten sharing a plane (150 trainings offline, five repetitions); the universal weight subspace procedure on the learned updates finds the plane from the ten that share (0.016 to 0.023 from it, two directions holding 0.9992 of the variance) and not from tasks sharing nothing or untrained updates, twenty or ten of them (about as far from it as random planes); mixed ten among twenty, nearer than chance but pulled off it; on the factors B alone its answer moves with the gauge, on the updates B A it does not (H7: for, at toy scale, by tests that are weak here) | [part 1](https://softwarewrighter.github.io/X_eTaL-manifolds/geometric-weight-updates/), [part 2](https://softwarewrighter.github.io/X_eTaL-manifolds/geometric-weight-updates/?part=2), `just run geometric-weight-updates` |

One screenshot each, in the catalog's order:

| | |
| - | - |
| ![Manifold tour](demos/manifold-tour/screenshot.png) Manifold tour | ![Sphere hello](demos/sphere-hello/screenshot.png) Sphere hello |
| ![Baseline kNN](demos/baseline-knn/screenshot.png) Baseline kNN | ![Representation explorer](demos/representation-explorer/screenshot.png) Representation explorer |
| ![Optimization explorer](demos/optimization-explorer/screenshot.png) Optimization explorer | ![mHC explorer](demos/mhc-explorer/screenshot.png) mHC explorer |
| ![Dynamics explorer](demos/dynamics-explorer/screenshot.png) Dynamics explorer | ![Plato's Key](demos/platos-key/screenshot.png) Plato's Key |
| ![Grassmann PCA](demos/grassmann-pca/screenshot.png) Grassmann PCA | ![Topology and dimension](demos/topology-and-dimension/screenshot.png) Topology and dimension |
| ![Geometric weight updates](demos/geometric-weight-updates/screenshot.png) Geometric weight updates | |

The live site is <https://softwarewrighter.github.io/X_eTaL-manifolds/>:
the catalog, every page, and the cross-reference of every program and
library. Start with manifold-tour.

## Libraries

A demo's program is a short composition of library functions, and
each function lives where it belongs:

| What | Where | Examples |
| ---- | ----- | -------- |
| particular to manifolds and the geometry of ML | here, in `libs/` | [Manifold](libs/Manifold/) (`mf:`): the unit sphere (distance along it, projection onto it, tangent vectors, a step that stays on it and the arrow that undoes it, a gradient step that stays on it and the cheap retraction beside the exact step, a mean on it), the Poincare ball by the same verbs (distance, geodesic, projection, tangent vectors, the exponential and logarithmic maps) and the gradients a fit of distances steps against in each space, the pictures of the circle, the sphere, the torus and the Swiss roll from their maps, the distortion of an embedding's distances, the Grassmann and Stiefel manifolds' step, distance and transport, and the local Ricci-flow coefficient of a network's neighborhood graphs. [Kit](libs/Kit/) (`kt:`): the experiment kit's data sets, each with a known structure (flat clusters, directions, a tree with its distances) from its own seed. [Mixing](libs/Mixing/) (`hc:`): residual streams mixed under a constraint, the layer over n streams as mHC writes it, the streams' mean and differences, the path from the identity to uniform mixing, and how far a matrix is from doubly stochastic or orthogonal, with mHC's gain; four kinds of mixing made from trained numbers with their gradients, and a stack of layers carried forward and back |
| general | [X_eTaL-libraries](https://github.com/softwarewrighter/X_eTaL-libraries), asked for | Sinkhorn's iteration, integrators, field and contour pictures; Matrix, Plot, Graphs, Random, Statistics, Trig and Check are used as they are |
| machine learning, not about manifolds | [X_eTaL-ML](https://github.com/softwarewrighter/X_eTaL-ML), asked for | a learning task and its record, a preconditioned optimizer step; NN, Net, Optim, Learn, Embed and Flow are used as they are |

Code a sibling already has is shared, not copied. The pages are built
on X_eTaL-ML's shared shells by path from the pinned clone: `lesson`,
the teaching shell (frames, a glossary opened from the words, library
functions explained from their own source, linked code; asked for as
GM1 and landed), and `microscope` (running X_eTaL in the browser, the
turning view of GM3). This repository adds its own parts in
[`shared/site`](shared/site/) (six frames of the page arc, the marks
measured and analytical, the comparison table) and its glossary rows
in `shared/glossary.tsv`, made from [`docs/glossary.md`](docs/glossary.md)
by `just glossary`. Rust appears only as the pages' presentation:
every algorithm and every number shown is X_eTaL's.

## Status

| | |
| - | - |
| Now | eight live pages on the shared teaching shell, the four explorers among them: the first saga, `geometry-lab`, done (fourteen steps and a pin move), every page read cold a final time at its review, the results in `docs/experiments.md` with a verdict per question: [manifold-tour](https://softwarewrighter.github.io/X_eTaL-manifolds/manifold-tour/), [sphere-hello](https://softwarewrighter.github.io/X_eTaL-manifolds/sphere-hello/), [baseline-knn](https://softwarewrighter.github.io/X_eTaL-manifolds/baseline-knn/), [representation-explorer](https://softwarewrighter.github.io/X_eTaL-manifolds/representation-explorer/) (H1 in two parts, with its null results), [optimization-explorer](https://softwarewrighter.github.io/X_eTaL-manifolds/optimization-explorer/) in two parts (one loss under three rulers; a small model under three metrics with the cost counted), [mhc-explorer](https://softwarewrighter.github.io/X_eTaL-manifolds/mhc-explorer/) in two parts (the mixing matrices one at a time; four kinds of mixing in a stack, measured and trained) and [dynamics-explorer](https://softwarewrighter.github.io/X_eTaL-manifolds/dynamics-explorer/) in two parts (five plane fields, two integrators, descent beside a two-player game; a learned field flat and held to the sphere, and the circle's limit), and [platos-key](https://softwarewrighter.github.io/X_eTaL-manifolds/platos-key/) in two parts (Plato's Key's rotation and scale against ridge and no alignment on constructed keys, built from the literate document `docs/platos-key.org`; memory carried between two trained networks with every control, five seeds), each in the twelve-part arc with every term a glossary entry; the experiment kit; the H1 table, the optimization tables, the H2 table and the dynamics tables; the research foundation; Manifold, Kit and Mixing |
| Done since | Saga 5, platos-key: both parts read cold, H4's verdict in `docs/experiments.md`. Saga 4, topology-and-subspaces (`docs/topology-plan.md`): Manifold's Grassmann and Stiefel words; [grassmann-pca](https://softwarewrighter.github.io/X_eTaL-manifolds/grassmann-pca/), [topology-and-dimension](https://softwarewrighter.github.io/X_eTaL-manifolds/topology-and-dimension/) and [geometric-weight-updates](https://softwarewrighter.github.io/X_eTaL-manifolds/geometric-weight-updates/), two parts each, all six read cold (`docs/review.md`), H5 to H7's verdicts in `docs/experiments.md` |
| Next | Saga 2, adaptive geometry (chosen 2026-12-13): a planning step that reads its papers at source and settles its demos (learned curvature for H3 first), then the demos. Then Saga 3 (a laboratory of constraint sets) |
| Asks | the shared teaching shell (GM1, GF1) and the turning view (GM3) landed in X_eTaL-ML and are at the pin (39f9ebe); wiring them filed GM7 (a dependent's own libraries credited to X_eTaL-libraries), GM8 (a comparison table in the shell) and GM9 (subscripted built-ins in the linker), each with a thin workaround here; GM10 (a parameter linked as a built-in) and GM11 (Mixing's stack overlaps X_eTaL-fine-tuning's ask FM13 for a Hyper-Connections library) since; the function asks GL1 to GL8, GL10 to GL15, GM4 to GM6, GM12, GM13 and GM15 stand (platos-key writes GL1, GL9, GL10, GL11, GM12 and GM13 out in its programs), none a blocker |

## Build

You need Rust (stable), git, [just](https://github.com/casey/just),
[uv](https://docs.astral.sh/uv/) and
[reg-rs](https://github.com/softwarewrighter/reg-rs); for the pages,
[trunk](https://trunkrs.dev/) and the `wasm32-unknown-unknown` target;
for the browser checks and screenshots, Chrome and ImageMagick (or,
on macOS, sips, which `just screenshots` uses when ImageMagick is
absent).

```bash
just xetal               # clone the pinned X_eTaL-ML and X_eTaL-libraries into work/ and build X_eTaL (once, a few minutes)
just xetal-version       # the pins and the binary's own report
just demos               # the demos, in catalog order
just run sphere-hello    # a demo's program
just show sphere-hello   # the same as a notebook: each statement, then its output
just libs                # the libraries of this repository
just demo Manifold       # a library's demos
just test                # every demo and library baseline
just gate                # the pre-commit gate; just gate --full for everything
just glossary            # shared/glossary.tsv, the pages' glossary rows, from docs/glossary.md
just pages               # build the live site into pages/
just serve-pages         # serve it at http://127.0.0.1:3285/X_eTaL-manifolds/
just publish             # pages/ as the gh-pages branch (needs a clean work tree)
```

The repository pins the X_eTaL-ML commit it works with
(`XETAL_ML_COMMIT`, which pins its own X_eTaL) and its own
X_eTaL-libraries commit (`XETAL_LIBRARIES_COMMIT`); `just xetal`
fetches and builds exactly those, into the gitignored `work/`, and
nothing else is installed. `just ml-pin` and `just libs-pin` move a
pin, one at a time. The library search path (`just path`) is this
repository's `libs/*/src`, then X_eTaL-ML's, then X_eTaL-libraries'.

### Layout

- `docs/` -- the plan, the research it came from, and the asks.
- `libs/<Name>/` -- a library of this repository: `src/`, `tests/`
  (reg-rs baselines), `docs/README.md` (the reference), `demos/`.
- `demos/<slug>/` -- one demo per directory: `demo.toml` (what it
  compares, on which problem, for which hypothesis), its `.xtl`
  programs, a README in the page arc, its data and presets, reg-rs
  baselines in `reg/`, and its web page in `web/` when it has one.
- `demos/_template/`, `templates/Library/` -- what `just new-demo`
  and `just new-lib` copy.
- `scripts/` -- the logic behind the `just` recipes, adapted from
  X_eTaL-fine-tuning's (each says where it came from).
- `images/` -- the logo, the favicon and the title.
- `work/`, `pages/`, `target/`, `.venv/` -- gitignored: the clones,
  the built site, the Rust builds, the scripts' Python.

## Documentation

- [`docs/plan.md`](docs/plan.md) -- principles, decisions, the
  hypotheses, the demos and the roadmap
- [`docs/research.txt`](docs/research.txt) -- the survey and the
  design discussion this repository came from (archival; its account
  of papers is checked against the papers before anything is built on
  it)
- [`docs/glossary.md`](docs/glossary.md) -- one name for one thing:
  every term the pages use, in plain words, with what it is not
- [`docs/papers.md`](docs/papers.md) -- the paper catalog: every paper
  the research names, found and read at its source, with the claim
  checked, notes, and what is built from it (links only, no paper is
  tracked)
- [`docs/research-questions.md`](docs/research-questions.md) -- the
  five research areas, H1 to H3 with what counts for and against each
  written before any run, and the experiment schema (presets, a run's
  record, comparisons, baselines)
- [`docs/experiments.md`](docs/experiments.md) -- the results tables
  of the hypotheses, one row per run, null results included
- [`docs/xetal-ML-asks.md`](docs/xetal-ML-asks.md),
  [`docs/xetal-libraries-asks.md`](docs/xetal-libraries-asks.md),
  [`docs/xetal-fine-tuning-asks.md`](docs/xetal-fine-tuning-asks.md)
  -- what is asked of the sibling repositories so that code is shared
  and not copied, and the functions each is asked for
- [`CHANGES.md`](CHANGES.md) -- every commit, newest first
- each library's reference: [`libs/Manifold/docs/README.md`](libs/Manifold/docs/README.md), [`libs/Kit/docs/README.md`](libs/Kit/docs/README.md)

## Development

Development is tracked with agentrail sagas, as in X_eTaL:
`agentrail status` shows the current step, `agentrail next` its
instructions. Every step ends with the gate passing, docs updated, a
commit to `main` and a push. The rules agents follow are in
[`CLAUDE.md`](CLAUDE.md) (`AGENTS.md` is the same file).

## Related Projects

- [X_eTaL-ML](https://github.com/softwarewrighter/X_eTaL-ML) -- the
  ML libraries and demos these experiments are built on.
- [X_eTaL-fine-tuning](https://github.com/softwarewrighter/X_eTaL-fine-tuning)
  -- where geometric ideas are applied to adapting a model (low-rank
  adapters, shared subspaces).
- [sw-mlpl](https://github.com/sw-ml-study/sw-mlpl) -- Software
  Wrighter's Machine Learning Programming Language, a Rust array
  language inspired by APL, APL2, J, and BQN.

## Links

- Blog: [Software Wrighter Lab](https://software-wrighter-lab.github.io/)
- Discord: [Join the community](https://discord.com/invite/Ctzk5uHggZ)
- YouTube: [Software Wrighter](https://www.youtube.com/@SoftwareWrighter)

## Copyright

Copyright (c) 2026 Michael A Wright

## License

MIT. See [`LICENSE`](LICENSE) and [`COPYRIGHT`](COPYRIGHT).
