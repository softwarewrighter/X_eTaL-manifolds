# X_eTaL-manifolds -- Implementation Plan

Exploring the geometry of machine learning, in X_eTaL (the
eXperimental Extensible Typed Array Language, developed in
`../X_eTaL`). The repository is a small, reproducible laboratory: each
demo takes one machine-learning problem, changes the geometry it is
solved in (the space a representation lives in, the metric a gradient
is measured by, the set a transformation is held to, the vector field
a state follows), and measures what improves, what degrades and what
stays the same, with every number on a page computed by X_eTaL.

The one question every demo serves:

> How does the geometry of a representation, a parameter space or a
> computational transformation influence how a machine-learning model
> learns and performs inference?

Source (archival, not normative): `docs/research.txt`, two parts. The
first is a survey: manifolds, vector fields, metrics, topology and
dynamics as separately controllable things; where mHC
(manifold-constrained hyper-connections) fits; research that changes a
metric, a curvature, a dimension or a topology; learned metrics; the
link to LoRA and shared subspaces. The second is the decision to do
this work in a new repository, X_eTaL-manifolds, with its mission,
its boundary, ten candidate demos, three hypotheses and a first
release of five milestones (M0 to M4). This plan turns it into sagas
and steps. The research's claims about papers are the research's: each
paper is read at its source before anything is built on it (decision
G12).

Development is driven by agentrail sagas (one active saga in
`.agentrail/`, finished sagas archived to `.agentrail-archive/`), as
in the sibling repositories. Every step ends with the gate (`just
gate`), docs updated (`README.md`, `CHANGES.md`, this plan, the asks
files, the demo's pages), a sane `.gitignore`, a detailed commit to
`main` (with the `.agentrail/` changes), `agentrail complete`, and a
push.

`.agentrail/plan.md` is a copy of this file, refreshed with
`agentrail plan --update docs/plan.md` whenever it changes.

## Where this repository sits

| Repo | Answers |
| ---- | ------- |
| X_eTaL | what the language is |
| X_eTaL-libraries | language-level extensibility (`.xtl`, `.xtlm`): Matrix, Geometry, Plot, Equations, Graphs, Random, Statistics, Trig, Check; where reusable geometry and plotting primitives belong |
| X_eTaL-ML | why array languages fit machine learning: the ML libraries (NN, Net, Optim, Learn, Embed, Flow, Norm, LoRA) and focused demos; where general ML algorithms belong |
| X_eTaL-fine-tuning | how a model is adapted, taught step by step and measured; where geometric techniques are applied to parameter adaptation (LoRA subspaces, shared bases) |
| **X_eTaL-manifolds** | **how geometry changes ML behavior**: experiments that compare geometries, metrics, constraints and dynamics on the same small problem, and pages that explain them |
| X_eTaL-extensions | optional native (Rust) numerical code, should a demo ever need it |

What is in scope: small reproducible ML experiments that compare
geometries, metrics, constraints or geometric dynamics, and the
interactive pages that explain the equations and show what changes
during training or inference.

What is out of scope: a comprehensive differential-geometry package,
a geometry textbook, production LLM training, general plotting
infrastructure, another LoRA implementation, a numerical backend of
its own, and a gallery of 3-D surfaces that measures nothing.

## Guiding principles

1. **Compare, explain, measure.** The research's guiding rule: every
   major demo compares at least two geometric choices on the same ML
   problem (same data, split, seeds, comparable parameter budgets),
   explains why the choice could matter, and measures the difference.
   A demo that only draws a surface is not a demo of this repository.
2. **ML questions, not mathematical objects.** Demos are organized by
   the ML behavior investigated (a representation, an optimization, a
   constraint, a flow), not by sphere, torus and hyperbolic space. The
   objects are the primitives; the questions are the demos.
3. **A null result is a result.** Each hypothesis is written with what
   would count against it before the run. Where geometric machinery
   adds cost without improving ML behavior, the page and the results
   table say so. No claim that a geometry is always better; learning
   the geometry is not automatically better than choosing it, and a
   task loss going down does not show the geometry is faithful.
4. **One name for one thing.** The words are used loosely in the
   literature; here the glossary keeps them apart: the data manifold,
   a parameter space, a constraint set; a smooth manifold, a polytope
   (the Birkhoff polytope is one, with faces and corners, not a smooth
   manifold), a stratified set (matrices of rank at most r); a metric,
   a curvature, a dimension (ambient and intrinsic), a topology; a
   gradient field (from a potential) and a general vector field (a
   rotation has no potential). The manifold hypothesis is called an
   assumption, not a fact.
5. **Every number is real.** Values, shapes, trajectories, loss
   figures and the sentences that quote them come from the X_eTaL run;
   the browser code lays them out, draws and animates them, and never
   recomputes the mathematics. Drawing a sphere or a disk is
   presentation; the coordinates drawn are X_eTaL's.
6. **One arc for every page** (the research, "a standard educational
   format"): intuition (the ML problem in plain language, with a
   simple geometric picture); the mathematics (every variable
   explained and tied to the picture); the interactive experiment
   (change the geometry, curvature, dimension, metric or constraint);
   an actual ML run (a small reproducible model, not only an
   animation); analysis and comparison (accuracy, convergence,
   distortion, stability, cost); the research extension (what this
   establishes, what remains unknown, which papers motivate more).
   Framed as the sibling lessons are: the question in a newcomer's
   words, background, rationale and purpose first; a summary against
   the question and what is next last.
7. **New eyes.** The reader may know neither differential geometry
   nor machine learning nor X_eTaL. Every term opens a plain
   explanation; one calculation is worked in full; code sits in
   asides; nothing is over-claimed.
8. **Teach X_eTaL too.** The equation, the picture and the X_eTaL
   expression that computed it are linked. The research's synchronized
   equation, tensor and geometry view (select an operation in a
   pipeline and its vectors, tangent space or matrix light up) is the
   aim the pages work toward.

## Architecture decisions

Decisions G1 to G12. Those marked "carried over" are the sibling
X_eTaL-fine-tuning's (its F numbers), taken here as they stand; G2,
G3 and the port in G11 are the user's for this repository
(2026-11-06).

| # | Decision | Why |
| - | -------- | --- |
| G1 | **A pin for each repository asked of, moved one at a time** (carried over, F1). `XETAL_ML_COMMIT` holds the known-good X_eTaL-ML commit: `just xetal` clones it into the gitignored `work/xetal-ml/` and runs that clone's own script, which builds the X_eTaL it pins; `bin/xetal` links to that binary. `XETAL_LIBRARIES_COMMIT` holds this repository's own X_eTaL-libraries commit, cloned into `work/xetal-libraries/`. X_eTaL has no pin here: it is X_eTaL-ML's. One pin moves at a time, `just gate --full` runs, the pin file is committed alone. Nothing under `work/` is edited. | Asks land in several repositories separately; each is taken and tested alone, so a failure names the change that caused it. |
| G2 | **Share, do not replicate** (the user, 2026-11-06). `XETAL_PATH` is this repository's `libs/*/src`, then X_eTaL-ML's, then X_eTaL-libraries'. The pages are built on X_eTaL-ML's page shell (`shared/microscope`) by path. The teaching shell the sibling lessons use (X_eTaL-fine-tuning's `shared/lesson`: frames, glossary, depths, stepper, heat maps, the narrator of changes) is not copied here: the refactoring that lets a second repository use it is asked for, of X_eTaL-ML (ask GM1, `docs/xetal-ML-asks.md`) and of X_eTaL-fine-tuning (ask GF1, `docs/xetal-fine-tuning-asks.md`). The same for the scripts every dependent now holds as adapted copies (GM2, not a blocker). No page built on the teaching shell is built here until GM1 has landed; command-line programs, libraries and documents do not wait. Amended 2026-11-06 (the user: a live page with visualizations of manifolds, soon): one page before the shell, manifold-tour, built on `shared/microscope` alone by path from the pinned clone, as X_eTaL-ML's own demos are, with its own plain sections; the shell re-frames it when GM1 lands. | Code has one home; a second copy of the shell would drift from the first within a week. |
| G3 | **Each function in the library where it belongs; language last** (the user, 2026-11-06). A demo's program stays a short composition of library functions and built-in words. A function it needs goes: (a) into a library **of this repository**, `libs/<Name>/`, when it is particular to manifolds and the geometry of ML (a manifold's distances and maps, a step that stays on a manifold, distortion, constrained mixing of residual streams, a flow held to a manifold); (b) to **X_eTaL-libraries**, as an ask, when it is general (matrix scaling, integrators, the divergence and curl of a field, field and contour pictures); (c) to **X_eTaL-ML**, as an ask, when it is machine learning and not about manifolds (a learning task and its record, a preconditioned optimizer step, a network unrolled as a flow); (d) native code to X_eTaL-extensions; (e) the language last. While an ask is open the expression is written out where it is used, named in the ask and on the page. Rust is for the pages' presentation only, never for an algorithm or a number shown. | The research: "reusable primitives in existing libraries", "X_eTaL-first", "Rust acceleration belongs in X_eTaL-extensions"; and an experimental repository must be able to build what only it needs without waiting on another. |
| G4 | **Layout as in the sibling demo repositories.** Each demo is `demos/<slug>/` with `demo.toml`, `README.md`, `*.xtl`, `data/`, `presets/`, `reg/` reg-rs baselines, `web/`. Each library is `libs/<Name>/` with `src/`, `tests/`, `docs/README.md`, `demos/`, written to X_eTaL's style guide as X_eTaL-libraries' are, so that one that turns out general can move there unchanged. The research's tree (`experiments/`, `tests/`, `site/`) is conceptual, as it says itself: datasets are a demo's `data/`, configurations its `presets/`, results and regression tests its `reg/` baselines, the site is `pages/`. | One convention across the X_eTaL repositories; the tooling already reads it. |
| G5 | **A demo declares what it compares.** `demo.toml` names the `problem`, the geometric choices compared (`compares`, two or more), its `track`, the hypothesis it bears on (`hypothesis`: H1, H2, H3 or none) and its `order`; `scripts/demos.py check` refuses a demo with fewer than two choices unless it is marked an introduction. | Principle 1, checked by the gate and not by memory. |
| G6 | **A trace, not a re-implementation** (carried over, F6). A page's experiment is an X_eTaL program whose pipelines are Flow pipelines; the page replays the recorded stages and states. A training loop keeps what it shows in its state tuple. | Principle 5. |
| G7 | **Deterministic and regression-tested.** Fixed seeds, the same data and split for every choice compared, presets stored as data, tolerances written down. reg-rs baselines pin each program's output and each page's trace, so a later X_eTaL is tested against today's results. Every gradient is checked against central differences; every constraint has its violation measured (row and column sums, orthogonality, distance from the manifold). | The research: "fixed random seeds, identical datasets and data splits, comparable parameter budgets, recorded numerical tolerances", "machine-readable files". |
| G8 | **A common set of diagnostics.** Every experiment reports, where it applies: training loss, held-out accuracy, the size of an update, numerical stability, constraint violation, geometric distortion, and cost counted (numbers trained, operations, iterations). Runtime is measured apart and is never in a baseline. For mHC: singular values and row and column sum errors. | Comparisons across demos need the same account. |
| G9 | **Measured or analytical, always said** (carried over, F8). A figure from a run and a figure from a formula are marked apart; an illustration that is not a measurement says so. | The research's own captions: "a 2D Euclidean illustration, not a learned neural field". |
| G10 | **Small first.** Small vectors and matrices, tiny networks trained in X_eTaL, in the browser, no GPU. Large models, topology-changing networks and production-scale geometric networks are deferred until the first experiments have produced measurements. | The research: "for the first few phases, all the mathematics can be implemented with small vectors and matrices". |
| G11 | **Same process as the siblings** (carried over, F9): `just` is the entry point (recipes call `scripts/*.sh`), adapted from X_eTaL-fine-tuning's scripts; the gate; `CHANGES.md` a line per commit; American spellings; ASCII-only markdown (`sw-markdown-checker`); Python only through uv (`scripts/py`); `pages/` built locally and published as the `gh-pages` branch; port 3285 for the locally served demos (the user, 2026-11-06). The scripts are adapted copies until ask GM2 lands. | One process to learn. |
| G12 | **Papers are read at source.** `docs/papers.md` is the catalog: for each paper its authors, date, venue and link, (no paper is tracked here: links and notes only, the user, 2026-11-06), the claim used, its mathematical assumptions, how it was read (source, abstract, or only through `docs/research.txt`), what is implemented here and whether the result was reproduced at toy scale. Nothing is built on a paper known only through the research text. | Several papers the research names are from 2026 and are known here only through it; the area is fast-moving and its terms are used loosely. |
| G13 | **Three-dimensional views first** (the user, 2026-11-06). Where the object is a surface or a cloud in three dimensions (a sphere, its tangent planes, a path on it, a point cloud, later a Swiss roll) the page shows it turning, by pointer, keyboard and touch, from coordinates X_eTaL computed; beside it, always, a flat reading view (a map of the sphere, a chart of the quantities drawn) and the numbers, since a turned picture cannot be read off exactly and a browser baseline cannot pin an angle. The Poincare disk is flat by nature and stays so. The turning view is shared presentation: X_eTaL-ML's (ask GM3), not written here. | Intuition for curvature, tangency and a mean leaving the sphere comes from turning the thing; reading and testing come from the flat view and the numbers. |

## Layout

```
demos/<slug>/            an experiment and its page (G4)
  demo.toml README.md *.xtl data/ presets/ reg/ web/
demos/_template/         what just new-demo copies
libs/<Name>/             a library of this repository (G3, G4)
shared/                  this repository's own page parts on the shared shells
                         (shared/site: the six frames it adds to the arc, the
                         marks measured and analytical, the comparison table, the
                         aside for its own libraries' functions) and its glossary
                         rows (shared/glossary.tsv, made from docs/glossary.md);
                         the shells themselves are X_eTaL-ML's lesson and
                         microscope, by path (GM1, GM3)
scripts/                 the logic behind the just recipes
docs/plan.md            this plan
docs/research.txt        the research it came from (archival)
docs/glossary.md         the words, kept apart (principle 4)
docs/papers.md           the paper catalog (G12)
docs/research-questions.md  the hypotheses, their tests and what counts against them
docs/experiments.md      the results, hypothesis by hypothesis, null results included
docs/xetal-*-asks.md     what is asked of the sibling repositories (G3)
XETAL_ML_COMMIT          the X_eTaL-ML commit this repo is known to work with
XETAL_LIBRARIES_COMMIT   the X_eTaL-libraries commit
work/                    the clones (gitignored)
pages/                   the built site (not tracked; just publish)
```

As of step mhc-matrices (2026-11-22) the machinery, `libs/Manifold`
(the sphere with its gradient step and retraction, the drawn spaces,
the ball, the fitting of an embedding, distortion), `libs/Kit` (the
three data sets), `libs/Mixing` (residual streams and the measures of
mixing constraints), `shared/site` and `shared/glossary.tsv`, and six
live pages on the shared teaching shell (`demos/manifold-tour`,
`demos/sphere-hello`, `demos/baseline-knn`,
`demos/representation-explorer`, `demos/optimization-explorer`, both
parts, `demos/mhc-explorer` part 1)
exist, with `docs/glossary.md`,
`docs/papers.md`, `docs/research-questions.md` and
`docs/experiments.md`; the other demos are made by the steps of Saga 1
that name them.

## Research areas and tracks

A demo's `track` in its `demo.toml` is one of these.

| Track | Central question | Example |
| ----- | ---------------- | ------- |
| start | what is this repository, and how do I read a page? | the first small demo |
| representation | where do learned representations live? | Euclidean, spherical and hyperbolic embeddings |
| optimization | how does geometry affect learning? | Euclidean and metric-aware gradient steps |
| constraints | which transformations are permitted? | mHC; doubly stochastic, orthogonal and unconstrained mixing |
| dynamics | how do representations move? | gradient flow, general vector fields, flows held to a manifold |
| adaptive | can a model learn or change its geometry? | learned curvature, metric or subspace (after the others have baselines) |

## Hypotheses

Stated in full, with measures and what would count against each, in
`docs/research-questions.md` (Saga 1, step research-foundation).

| # | Hypothesis | Test | Saga |
| - | ---------- | ---- | ---- |
| H1 | Geometry matching: a representation space whose geometry matches the structure of the task can improve learning efficiency or generalization | Euclidean, spherical and hyperbolic embeddings on flat, directional and hierarchical data, at equal dimension and budget | 1 |
| H2 | Geometric constraints: constraining a network's transformations can improve numerical stability and the propagation of information | plain residual, unconstrained, doubly stochastic and orthogonal mixing in small residual networks of growing depth | 1 |
| H3 | Adaptive geometry: learning geometric properties jointly with the model's parameters can beat a fixed geometry on heterogeneous tasks | fixed, trainable and mixed curvature on the same data; task loss set against geometric distortion | 2 |
| H4 | Shared geometry: independently trained models build representations related by a rotation and a scale closely enough to carry facts across (the Plato's Key post, at toy scale) | Procrustes against ridge, a least-squares scale, a PCA subspace and no alignment, with self-swap, random and shuffled controls, five seeds, held-out facts and answers | 5 |

## The demo portfolio

From the research's ten candidates. Only the first four (P0) are
built in Saga 1; the rest are a roadmap.

| # | Demo (slug) | ML problem | Geometric comparison | Priority | Saga |
| - | ----------- | ---------- | -------------------- | -------- | ---- |
| | manifold-tour | none: an introduction to what a manifold is, the kinds used here and what each is for (live since 2026-11-07) | the circle, the sphere, the torus, a Swiss roll, the Poincare disk: one measurement each of local flatness | first | 1 |
| | sphere-hello | nearest neighbors and an average of unit vectors | straight-line and great-circle distance; a plain mean and one put back on the sphere | first | 1 |
| | baseline-knn | classification by nearest neighbors | none yet: straight-line distance on the three data sets, the row every later comparison is set against (built, step experiment-kit: `docs/experiments.md`) | first | 1 |
| 01 | representation-explorer | classification and clustering | flat, spherical, hyperbolic | P0 | 1 |
| 02 | optimization-explorer | training a small model | Euclidean and metric-aware updates | P0 | 1 |
| 04 | mhc-explorer | stability of residual streams | plain residual, unconstrained, doubly stochastic, orthogonal mixing | P0 | 1 |
| 03 | dynamics-explorer | evolving hidden states | gradient flow and general vector fields; a flow in flat space and one held to a sphere (part 1 live since 2026-11-27: five plane fields, Euler against Runge-Kutta, descent beside a two-player game and two repairs; part 2 since 2026-11-30: a learned field flat, put back and held to the sphere, and the circle's limit) | P0 | 1 |
| 05 | learned-curvature | hierarchical classification | fixed and learned curvature | P1 | 2 |
| 06 | attention-geometry | similarity and retrieval | dot product, angular, geodesic | P1 | 2 |
| 07 | generative-flows | transport of a distribution | Euclidean and manifold-constrained flows | P1 | 2 |
| | constraint-lab | residual mixing beyond mHC | Kronecker-factored, sparse, expanded-stream and other constraint sets | P1 | 3 |
| 08 | adaptive-manifold | representation learning | fixed and mixed or adaptive geometry | P2 | 4 |
| 09 | topology-and-dimension | separability of representations | fixed and augmented latent dimensions | P2 | 4 |
| 10 | geometric-weight-updates | fine-tuning | fixed and evolving low-rank subspaces | P2 | 4 (with X_eTaL-fine-tuning) |
| | platos-key | memory transfer between two independently trained models | a rotation and a scale (Procrustes) against an affine map, a PCA subspace and no alignment, with shuffled, random and oracle controls (from the user's `docs/platos-key.org`, 2026-12-02) | P1 | 5 |

The research numbers dynamics 03 and mHC 04 but orders its milestones
representation, optimization, mHC, dynamics; the saga follows the
milestones. Representation comes first though mHC prompted the work:
it is the easiest to teach by eye and the others stand on it.

## The functions the demos need, and where each belongs

By decision G3 (the user, 2026-11-06): particular to manifolds and
the geometry of ML, a library here; general, X_eTaL-libraries;
machine learning that is not about manifolds, X_eTaL-ML. Sorted on
2026-11-06 from the siblings' export lists and checked on 2026-11-07
(step research-foundation) at the pins, reading each library's source
and doc comments (X_eTaL-libraries 3465af3, X_eTaL-ML abc1745); the
asks are written: `docs/xetal-libraries-asks.md` (GL1 to GL7) and the
function asks GM4 to GM6 in `docs/xetal-ML-asks.md`, each with its
status, kind, the demos that need it, a minimal example with the
signature wanted, and the workaround in use. None is a blocker.

What is there at the pins, read in the source: Matrix (`m_ul`,
`s_olve`, `i_nverse`, `d_et`, `o_rthonormal`, `r_ank`, `p_roject`,
`r_emainder`, `c_oordinates`, `e_igenvalues`, `e_igenvectors`,
`s_vd`, `s_ingular`, `t_runcate`: so the polar factor, the singular
values of a mixing matrix and a spectral measure are one call each;
no Sinkhorn), Graphs (`w_eighted`, `s_hortest`: the tree's distances;
`l_evels`, `c_omponents`), Random (seeded `u_niform!`, `n_ormal!`,
`s_huffle!`, `d_eal!`), Statistics, Trig (`a_tan2`, `a_sin`, `a_cos`,
`s_inh`, `c_osh`, `a_sinh`, `a_cosh`, `a_tanh`, `h_ypot`), Plot
(`s_catter`, `l_ine!`, `l_ines!`, `c_hart!`, `f_unction!`,
`l_inspace`; no field or contour picture), Geometry (plane geometry
only: `d_istances` takes points of the plane), Lists (`r_aze`,
`w_indows`, `d_eltas`), Check; Learn (`k_means`, `a_ssign`,
`f_arthest`, `k_nn`, `p_ca`, `p_roject`, `l_ogistic`, `p_redict`),
Embed (`u_nit`, `c_osines`, `n_earest`), Optim (`s_gd`, `a_dam`,
`a_damWith`: no preconditioned step), NN (`d_ense`, `s_oftmax`,
`c_rossEntropy`, `m_se`, `a_ccuracy`, `o_neHot`, `a_rgmax`), Net (a
macro library: `m:n_etwork`, `m:m_odel`, `m:g_radient`, `m:t_rain`,
`m:p_arams`, a network and its gradient from one line), Flow (a macro
library: `m:p_ipe`, `m:s_tages`, `m:t_ext`, `m:m_ath`: pipelines and
their trace), Integrals (a macro library for definite integrals of one
variable, not an integrator of a field), Norm, Activations.

Libraries of this repository (names and aliases proposed; settled by
the step that first builds each, against the aliases the siblings
use):

| Library | What | Built by |
| ------- | ---- | -------- |
| Manifold (`mf:`) | the sphere (`s_phereProject`, `s_phereDistance`, `s_phereDistances`, `s_phereTangent`, `s_phereStep`, `s_phereArrow`, `s_phereMean`, `s_phereOff`: built, step foundation) and the pictures of the circle, the sphere, the torus and the Swiss roll from their maps with the ball's `b_allDistance` and `b_allGeodesic` (built, step manifold-tour); then the ball's `b_allProject`, `b_allOff`, `b_allDistances`, `b_allTangent`, `b_allStep`, `b_allArrow` by the same verbs, no Mean yet (nothing has needed one), and `b_allDistortion` (built, step representation-hyperbolic); `d_istortionPairs`, `f_itScale`, `s_phereDistortion` and `f_latDistortion` of a set of points against given distances, and `s_phereWires` for the pictures (built, step representation-sphere); for fitting an embedding, `f_latDistances` (GL1's, here until it lands) and the gradient along each space of a weighted sum of pairwise distances, `f_latDistancesGradient`, `s_phereDistancesGradient`, `b_allDistancesGradient`, each checked against central differences, with `s_phereTangent` and `s_phereStep` taking a set row by row (built, step representation-hyperbolic); the cheap retraction `s_phereRetract` beside the step, and a gradient step that stays on the space, `lr s_phereDescend (p, g)`, the retraction checked against the step to |v|^3 and the descent against Matrix's eigenvector (built, step metric-descent); a flow held to the sphere, `s mf:s_phereFlow (p, v)`, one step (the tangent part of a field, then the retraction), with its gradient `s_phereFlowBack` and the gradient through a repair `s_phereProjectBack`, both checked against central differences (built, step manifold-flows). The flat torus when a demo needs it | foundation, manifold-tour, representation-sphere, representation-hyperbolic, metric-descent, manifold-flows |
| Mixing (`hc:`) | residual streams and their mixing: `hc:e_xpand (n, x)` (n copies), `(H, a, b) 'f hc:l_ayer X` (one layer over n streams as mHC's equation 3 writes it), `hc:m_ean`, `hc:d_ifferences`, `hc:s_pread` (the two channels of the Birkhoff-geometry paper), `hc:b_lend (t, n)` (the path from the identity to uniform mixing), `hc:s_umErrors`, `hc:n_egativity`, `hc:s_tochasticOff`, `hc:o_rthogonalOff` (the constraint's violation), `hc:g_ain` (mHC's gain) (built, step mhc-matrices; Sinkhorn's iteration and the polar factor written out in the demos while GL3 is open, not made Mixing functions); then (built, step mhc-depth) four kinds of mixing made from trained numbers with their gradients, `(kind, k, c) hc:m_ix T` and `hc:m_ixBack` (plain residual, free I + T, doubly stochastic by Sinkhorn on exp(c I + T), orthogonal by the Cayley transform; the sweep and its gradient private while GL3 is open), a layer and a stack carried forward and back (`hc:p_arts`, `hc:b_lock`, `hc:b_lockBack`, `hc:s_tack`, `hc:s_tackBack`), and the sizes and spreads by state (`hc:s_izes`, `hc:s_preads`), every gradient checked against central differences; overlapping X_eTaL-fine-tuning's ask FM13 of X_eTaL-ML (GM11); `hc:p_ermutations w` (an exact convex combination of the permutations, after KromHC) left to Saga 3 | mhc-matrices, mhc-depth |
| Kit (`kt:`) | the three data sets, each a function of its own seed and sizes: `f_lat` (Gaussian clusters), `d_irections` (classes by direction, lengths varied, on Manifold's sphere), `t_ree`, `t_reeDistances` (Graphs' shortest paths), `t_reeClasses`, `t_reeLayout`; and the seeded numbers they are made of (`u_niform`, `n_ormal`, Park-Miller, until GL8). Functions, not files, because the explorers vary the sizes, the spread and the seed; here, because what they make is a geometric structure (built, step experiment-kit) | experiment-kit |

Asked of the siblings:

| Need | Asked of | What | First needed |
| ---- | -------- | ---- | ------------ |
| the teaching shell, shared | X_eTaL-ML (GM1), X_eTaL-fine-tuning (GF1) | **landed and taken** (X_eTaL-ML 501ab15; the pin at 2d23a96 since step shell-adoption, 2026-11-08): every page is on `shared/lesson` | done |
| the turning view, shared | X_eTaL-ML (GM3) | **landed and taken**: `microscope::turning` turns every picture; the demo-private projection is gone | done |
| the shell's gaps found in wiring | X_eTaL-ML (GM7, GM8, GM9) | a dependent's own libraries credited to X_eTaL-libraries (GM7); a comparison table of choices against measures (GM8); the linker's anchors for subscripted built-ins (GM9) | thin workarounds in `shared/site` and `scripts/browser-check.py`; not blockers |
| the scripts, shared | X_eTaL-ML (GM2) | waiting on this repository's list, which is GM2's record (step foundation) | not a blocker: adapted copies meanwhile |
| the new-eyes checklist, one copy | X_eTaL-fine-tuning (GF2) | not yet taken | not a blocker: cited at a commit meanwhile |
| pairwise distances in any dimension; small array words | X_eTaL-libraries (GL1, GL2) | the straight-line distance between every pair of rows; pairs, repeats, a polyline's length | every demo; written out meanwhile |
| matrix scaling | X_eTaL-libraries (GL3) | Sinkhorn's alternating row and column normalization, its sweep count and the row and column sum errors; the polar factor (one line on `mx:s_vd`, which is at the pin) | mhc-explorer |
| integrators and field measures | X_eTaL-libraries (GL4, GL5) | Euler and Runge-Kutta steps of dx/dt = v(x, t); the divergence and curl of a plane field by differences | dynamics-explorer (written out since step vector-fields, for linear fields given as their matrix; step manifold-flows needed a learned, not linear, field; it wrote its Euler step out with the network in the demo's program and the held step as Manifold's `s_phereFlow`, so GL4's general form is still the ask) |
| field and contour pictures | X_eTaL-libraries (GL6) | a vector field drawn as arrows, trajectories over it, the contours of a function of two variables; the pages draw from printed numbers meanwhile | optimization-explorer; dynamics-explorer |
| a Cholesky solve | X_eTaL-libraries (GL7) | for the Fisher matrix; `mx:s_olve` meanwhile (step metric-training: a 6 by 6 system, cost not a concern at this size) | optimization-explorer |
| a step under a metric | X_eTaL-ML (GM4) | a gradient step preconditioned by a diagonal or a matrix (Optim); the empirical Fisher matrix of a small softmax model | optimization-explorer |
| a learning task and its record | X_eTaL-ML (GM5) | the split, the run's record and the comparison; X_eTaL-fine-tuning asked the same (its FM7, which X_eTaL-ML marked not planned), so one answer serves both | step experiment-kit; written here meanwhile |
| a network as a flow | X_eTaL-ML (GM6) | a small network as a vector field, unrolled for a fixed number of steps, its gradient through the steps (Net's) | dynamics-explorer |

## Saga 1 -- geometry-lab  [ACTIVE]

The research's first release, M0 to M4: the research foundation, then
four explorers, each a live page comparing geometric choices on one
small ML problem. An explorer is built in two steps so that each step
ends with something measured and live. Step manifold-tour makes the
first live page on the page shell alone (G2 as amended), an
introduction to manifolds; the steps after it until shell-adoption
need no page, which gives ask GM1 (the shared teaching shell) time to
land; step shell-adoption waits for it, and no step copies the shell
to get around it.

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | foundation | the machinery, adapted from X_eTaL-fine-tuning's (what must differ noted for ask GM2): the two pins (G1), `just xetal`, the search path, `scripts/py`, the gate, the catalog and the site build (port 3285), `demos/_template` with the `demo.toml` fields of G5, the library tooling (`just new-lib`, `just test-lib`), `.gitignore`, `CHANGES.md`, the logo and title; the first library of this repository, Manifold, with the sphere; and a first demo on it, sphere-hello (command line only): straight-line and great-circle distance between unit vectors rank neighbors the same, a plain mean leaves the sphere, proving the chain from the pins to a tested library and program |
| 2 | manifold-tour | the first live page (G2 as amended, G13; the user, 2026-11-06): an introduction to what a manifold is, the kinds these pages use (the circle, the sphere, the torus, a Swiss roll, the Poincare disk, each with its intrinsic and ambient dimension and one measurement that shows it is locally flat) and what each is for in the experiments to come; every coordinate from Manifold; each surface turning, with a flat view and the numbers beside it, by the shared view of GM3 if landed, else a demo-private projection noted as the workaround; built on `shared/microscope` by path, published, `just check-live` |
| 3 | research-foundation | M0: `docs/glossary.md` (principle 4); `docs/papers.md`, every paper the research names read at its source or marked as not found (G12); `docs/research-questions.md`, H1 to H3 each with its test, its measures and what would count against it; the experiment schema (a preset, a run's record, the diagnostics of G8); the function needs sorted by G3 and checked at the pin, `docs/xetal-libraries-asks.md` written and the function asks added to `docs/xetal-ML-asks.md` |
| 4 | experiment-kit | what every comparison shares, at the command line: three seeded data sets with a known structure (flat clusters, directions on a sphere, a tree), the split, the run's record and the diagnostics as the schema says, the `compares` check of G5 in the gate; proven by baseline-knn: k nearest neighbors under straight-line distance on all three, the baseline row of the H1 table |
| 5 | shell-adoption | once asks GM1 and GF1 have landed: the X_eTaL-ML pin moved (alone, the full gate), the shared teaching shell wired to this repository (its site, its glossary rows from `docs/glossary.md`, the parts of its page arc, the browser check that requires them), the comparison table of a page (each figure measured or analytical), and the first live pages, sphere-hello and baseline-knn, published. If the asks have not landed the step is blocked and the user is told; the shell is not copied |
| 6 | representation-sphere | representation-explorer, live, part 1 (M1): flat against spherical on the flat and the directional data at equal dimension: distances and shortest paths, nearest neighbors and decision boundaries, a mean on each space, a small classifier on raw and on unit-length representations; accuracy, convergence and distortion measured (distortion joins Manifold) |
| 7 | representation-hyperbolic | representation-explorer, part 2: the Poincare ball joins Manifold; the tree; an embedding fitted in each of the three spaces at equal dimension, its distortion and the accuracy from it; curvature as a control; the H1 table, three data sets by three geometries, with where the matching geometry did not help |
| 8 | metric-descent | optimization-explorer, live, part 1 (M2): one fixed loss, `L = (x^2 + 3 y^2) / 2`, its contours, and the paths of gradient descent under different metrics: the objective does not change, the path and the number of steps do; the steepest direction depends on the metric; a step on a sphere (Manifold's: project, step, put back) against a flat step followed by renormalizing |
| 9 | metric-training | optimization-explorer, part 2: a small model trained with plain gradient descent, a diagonal preconditioner and a natural-gradient approximation on the same data and seeds: loss by step, steps to a target, the cost of each step counted, and whether the metric paid for itself |
| 10 | mhc-matrices | mhc-explorer, live, part 1 (M3): the library Mixing begun; residual streams and their mixing matrix; the doubly stochastic matrices of size 3 (nine entries, four free) and the path from the identity to uniform mixing; Sinkhorn's iteration from a free matrix, its row and column sum errors by iteration; singular values, the mean of the streams kept and their differences shrunk; the Birkhoff polytope taught as a polytope |
| 11 | mhc-depth | mhc-explorer, part 2: Mixing's stack; the size of the signal forward and of the gradient backward through a growing stack, with plain residual, free, doubly stochastic and orthogonal mixing; then the same four trained on one small task at several depths; the H2 table, with what each constraint cost and where it did not help |
| 12 | vector-fields | dynamics-explorer, live, part 1 (M4): a field as a direction at every point; attractor, rotation, spiral, saddle, expanding spiral; Euler and Runge-Kutta paths and their error; divergence and curl; a gradient field against one with no potential, as ML meets it: gradient descent on a loss beside simultaneous descent and ascent on a two-player objective, which circles |
| 13 | manifold-flows | dynamics-explorer, part 2: a small learned field carrying one set of points to another, in flat space and held to a sphere (Manifold's tangent field and a step that stays on it), on the directional data: where the points end, how far they leave the sphere, the cost; what a flow that can be run backward cannot do (it cannot tear one piece into two) |
| 14 | lab-review | the release's acceptance pass: `docs/experiments.md` with the H1 and H2 results and their null results; every page read cold against the new-eyes checklist; every visible symbol and control explained (a test lists them against the glossary); a replay test for each preset; the libraries' docs and tests complete, and what in them has turned out general offered to X_eTaL-libraries; the catalog, the README and the paper catalog true; the next saga planned with the user (Saga 4 considered before 2 and 3, the user, 2026-11-24) |

Acceptance for the saga: four explorers live, each comparing at
least two geometric choices on the same problem with measured
results; H1 and H2 each have a results table that includes where
geometry did not help; every number shown comes from the X_eTaL run;
the glossary keeps a manifold, a polytope, a metric, a curvature and
a topology apart and the pages keep to it; the paper catalog says how
each paper was read.

## Saga 2 -- adaptive-geometry  [NEXT: chosen by the user 2026-12-13]

Chosen at step topology-review (the user, 2026-12-13), over Saga 3,
a saga of Saga 4's follow-ups and one of asks and pins. Its first step
is its planning step: the papers read at source, H3 written in full
with what counts against it before any run (it stands in
`docs/research-questions.md` from the first saga), the demos settled
with the user and `docs/adaptive-plan.md` written, the steps added.
What the sagas before it give it: representation-explorer's tree and
its curvature control (the Poincare disk at fixed curvature, the
baseline a learned curvature is set against), Manifold's Poincare
ball, and the lesson of Sagas 4 and 5 that a measure is read beside
controls that lack the thing measured (untrained, shuffled, random)
and at the sizes compared.

The research's P1 demos and its third hypothesis. Opens with a
planning step that reads the papers at source, settles the demos with
the user and writes `docs/adaptive-plan.md`.

- learned-curvature (H3): curvature trained with the representation
  on hierarchical data; task loss set against geometric distortion,
  since the one can improve while the other gets worse (the research's
  reading of a November 2026 paper on learnable-curvature hyperbolic
  networks, to be read at source); fixed, trainable and mixed
  curvature.
- attention-geometry: similarity and retrieval by dot product, by
  angle and by distance along the space, on X_eTaL-ML's Attention
  library.
- generative-flows: a distribution carried to another by a learned
  flow, in flat space and held to a manifold.

## Saga 3 -- constraint-lab  [PLANNED, to be planned]

mHC as a research track of its own, after mhc-explorer has a
baseline: a laboratory of constraint sets for residual mixing. Opens
with a planning step (`docs/constraints-plan.md`). What mhc-explorer's
part 2 (step mhc-depth) changes for it: the flat clusters are solved
at 4 layers, so a task that needs its depth comes first, or no
constraint can show it helps; the doubly stochastic stack equals the
plain residual at the start when the read, the write and the read-out
all take the mean, so the reads and writes should start unequal (as
mHC's H_pre and H_post do) or be input-dependent; free mixing's
failure is set by its starting spread and the rate, which a fair lab
sweeps; twenty Sinkhorn sweeps near the identity leave the rows off by
about 6e-3, so the number of sweeps is a control; orthogonal mixing
(Cayley) trained at every depth and kept the streams' differences, a
candidate in its own right; and the mixing that depends on the input,
mHC's own, was not afforded and is the first candidate. Candidates,
each known so far only through the research text: Kronecker products of
small doubly stochastic matrices (KromHC), expanded streams with
sparse updates (xHC), residual routing as a fine-tuning method beside
LoRA (reported there as not consistently better alone), the Birkhoff
geometry of what mHC keeps (mean and difference channels,
contraction), and other sets with other meanings: Stiefel, symmetric
positive definite, symplectic, sparse stochastic. They are not
interchangeable: an orthogonal matrix may have negative entries, a
doubly stochastic one may not.

## Saga 4 -- topology-and-subspaces  [DONE: the third saga run, archived 2026-12-13]

Settled with the user at step platos-review (2026-12-08), for its
planning step: all three demos below are built, in this order: PCA as
descent on the Grassmann manifold first, then topology-and-dimension,
then geometric-weight-updates. The boundary with X_eTaL-fine-tuning:
the geometry here, the adapters there (Stiefel and Grassmann steps on
a toy low-rank update, measured as geometry, are this repository's;
real adapters, LoRA training and the universal weight subspace's
adapters stay in X_eTaL-fine-tuning). The Grassmann-flow sequence
model (arXiv 2512.19428) is read and cataloged only; a demo of it only
if the planning step finds a toy version cheap enough for the browser,
brought back to the user. Steps: topology-planning (the papers read at
source, the hypotheses written before any run, the asks,
`docs/topology-plan.md`, the demos' steps added), then one step per
demo part, then topology-review.

Planned at step topology-planning (2026-12-09): `docs/topology-plan.md`
(the demos, their parts, where each function goes, the boundary with
X_eTaL-fine-tuning written out), H5 to H7 in
`docs/research-questions.md` before any run, the four papers read at
source (`docs/papers.md`), GL12 (principal angles) and GL13 (Forman
curvature) asked. Settled with the user that day: the Grassmann-flows
model cataloged only (it uses no manifold operation and has no control
removing its Grassmann structure); Forman curvature only; a streaming
part 2 for grassmann-pca. Steps: grassmann-library (Manifold's
Grassmann and Stiefel words), grassmann-descent and
grassmann-streaming (grassmann-pca, H5), topology-rings and
topology-graphs (topology-and-dimension, H6), weight-subspaces and
weight-shared (geometric-weight-updates, H7), topology-review.

- Done at step grassmann-library (2026-12-09): Manifold's Grassmann and
  Stiefel words (`g_rassmannProject`, `Off`, `Tangent`, `Step`,
  `Retract`, `Angles`, `Distance`, `Arrow`, `Transport`, `Descend`;
  `s_tiefelTangent`, `s_tiefelRetract`), from the handbook and Edelman
  et al., 34 checks in `libs/Manifold/tests/grassmann.xtl` (the
  gradient of tr(Y'AY) against central differences; the logarithm
  needed Matrix's SVD factor completed at the cut locus); Kit's
  `s_ubspace`, the chance control; glossary rows for the horizontal
  space and parallel transport.
- Done at step grassmann-descent (2026-12-09): grassmann-pca part 1,
  live. Five methods (flat, flat repaired, Riemannian by the QR
  retraction and by the exponential map, conjugate gradient on the
  manifold) on three eigengaps from five starts at one rate: conjugate
  gradient 9 to 19 steps to 1e-6, the two Riemannian steps within one
  step of each other (51 to 70 on the middle gap), the repaired flat
  step 83 to 113, the unrepaired one losing its plane on all 15
  starts; on the narrow gap the fixed-rate steps run out of the 200
  steps on some starts (`docs/experiments.md`, H5 part 1). The page
  runs each gap after it is drawn (a few seconds each). Not
  counted: operations per step, moved to step grassmann-streaming with
  a per-method rate. `scripts/demos.py` accepts H5 to H7; glossary rows
  covariance, eigengap, step size, conjugate gradient, orthonormal.
- Done at step grassmann-streaming (2026-12-09): grassmann-pca part 2,
  live at `?part=2`: the plane from 1000 noisy samples by the repaired
  flat step, Oja's rule (the Riemannian step with no retraction), the
  QR retraction and the exponential map, on the same samples, two
  rates, three gaps, five seeds; 120 runs offline (`train/train.sh`,
  records in `data/`), read back by the page and the command line, two
  redone by the command line and any one by the page. Oja's rule
  settled as close as the Riemannian steps (against H5's part 2 as
  written); the repaired flat step nearest on all 30 pairs. Carried
  from part 1 and done here: the multiplies of every step (analytical,
  from the code; conjugate gradient fewest in steps, most in
  multiplies) and a grid of four rates for the repaired step and the
  QR retraction (the QR retraction still fewer steps, 24 to 33 against
  41 to 56). H5's verdict is topology-review's.
- Done at step topology-rings (2026-12-10): topology-and-dimension part
  1, live: two linked rings (Kit's new `r_ings`) read by a plane after
  no map, a flow in three dimensions, the same flow in four, and a
  ReLU network (41 to 45 numbers trained), Adam for 1000 epochs (first
  300, raised before recording, said on the page), five seeds, the
  rings apart as the easy case; 40 runs offline (`train/train.sh`),
  measured by the program on held-out points and on the whole rings
  (1000 points), with every map's Jacobian determinant at every point
  (many at once, `u:d_ets`, ask GL14) and the flows' bound s |W1|
  |W2|. The three-dimensional flow read 97.0 to 99.7 percent of the
  whole linked rings (against H6's "near chance" as written), all of
  them on no seed; the other two all of them on one seed each. The
  rings after each map turn in three dimensions, the fourth
  coordinate as the shade. H6's verdict is topology-review's.
- Done at step topology-graphs (2026-12-10): topology-and-dimension
  part 2, live at `?part=2` (a second program, `topology-graphs.xtl`):
  a Swiss roll (inner half against outer) and the linked rings through
  a ReLU network of six layers of eight units (401 numbers trained),
  trained, untrained and on shuffled labels, five seeds; 20 trainings
  and 90 networks' graphs offline (`train/graphs.sh`); each layer's
  k-nearest-neighbor graph at k = 5, 10, 20: pieces by class (Graphs'
  `c_omponents`), the share of edges between the classes, the
  augmented Forman curvature (written out, GL13, its form checked
  against the paper and its code first), and the local Ricci-flow
  coefficient (Manifold's new `r_icciExpansion`, `r_icciCoefficient`,
  tested). The coefficient is as negative untrained as trained, less
  so after shuffled labels, and moves more with k: against H6 part 2
  as written, a null result for it at this scale; the trained networks
  join each class and pull the classes apart, the controls mix them.
  Each layer's graph drawn turning, any network measured again in the
  browser. H6's verdict is topology-review's.
- Done at step weight-subspaces (2026-12-12): geometric-weight-updates
  part 1, live in the browser (40 runs of 400 steps, one way at a time
  after the page is drawn): a rank-2 update of a frozen 8 by 8 layer,
  its true plane known by construction, learned from 32 noisy examples
  by free factors (X_eTaL-ML's LoRA `l_oss` and `g_rads`), the same
  from a gauge-changed start, a fixed random plane, a Stiefel basis
  (Manifold's `s_tiefelTangent`, `s_tiefelRetract`), the Grassmann step
  with the coefficients solved, and a rank that grows at two
  thresholds; the true plane fixed as the control; three gradients
  against central differences. Free, Stiefel and Grassmann end at the
  same loss and plane with different factors, as H7 says, but the
  closest plane of rank 2 is unique here, so the agreement is forced
  (the page says so; a two-layer model is not run); the ways differ in
  speed; the threshold decides the grown rank. Six glossary rows (low-rank
  update, rank, column space, gauge, retraction, least squares). H7's
  verdict is topology-review's, with part 2 (step weight-shared).
- Done at step screenshots (2026-12-13, inserted at the user's
  request): screenshots for grassmann-pca, topology-and-dimension and
  geometric-weight-updates; `just screenshots` resizes with sips when
  ImageMagick is absent and takes SHOT_SECONDS.
- Done at step weight-shared (2026-12-13): geometric-weight-updates
  part 2 (`?part=2`, `shared-subspace.xtl`, 150 trainings offline by
  `just train geometric-weight-updates`, read back): 30 tasks on part
  1's layer, ten sharing a plane, five repetitions; the universal
  weight subspace procedure on the trained updates B A, against 20
  tasks that share nothing, 20 untrained updates (A drawn: an update
  starting at 0 gives it nothing), the true updates, and the factors B
  alone before and after a change of gauge. For H7's part 2 as
  written: the ten that share give the plane (0.016 to 0.023 from it,
  0.9992 of the variance in two directions), the controls do not (1.50
  to 1.87, random 1.60); mixed ten among twenty, 0.31 to 0.63; B alone
  moves with the gauge, B A does not. Asked: GM15 (the procedure, in
  Learn). One glossary row (share of the variance). H7's verdict is
  topology-review's.
- Done at step topology-review (2026-12-13): the six pages read cold
  from their live text (`docs/review.md`, Saga 4's section, about 120
  findings, every "fix" fixed but two listed). What the readings
  changed: each page now reads its result against what was written
  before the run; geometric-weight-updates part 2 gained controls at
  the sharing set's own size (ten updates: 0.45 to 0.56 of the
  variance, 1.16 to 1.88 from the plane), from the same records;
  grassmann-pca part 2's spread over seeds was misstated (the smallest
  is 0.051 at 0.01 and 0.069 at 0.05, not 0.052), and the page took a
  minimum of measured numbers in Rust: the program now gives those
  figures; grassmann-pca's worked step prints Y'G, Q and V; and the
  glossary's geodesic example exposed a slip in manifold-tour's
  program, older than this saga (the far pair's chord and great
  circle are 1.6042 and 1.8617, not 0.5176 and 0.8727: the sphere's
  far ratio is 1.16, short of the third written before the run, said
  on the page). Six glossary rows changed, four added (Adam, an
  epoch, a logit, the check by central differences). The verdicts
  (`docs/experiments.md`): H5 partly, for it on the exact gradient,
  against it under noise; H6 against its second half, its first half
  not met as written either way; H7 for, at toy scale, by tests that
  are weak here. Next saga (the user, 2026-12-13): Saga 2,
  adaptive-geometry.

Order (the user, 2026-11-24): consider this saga before Sagas 2 and
3. Decided at step lab-review (the user, 2026-12-01), from the first
saga's results: this saga is run before Sagas 2 and 3 (and, since
the user's decision of 2026-12-02, after Saga 5, platos-key),
and it keeps the first saga's scale rule (G10: toy problems,
everything in X_eTaL in the browser, a training offline with its
records replayed on the page only when a page would take more than a
few seconds). Why it comes next, from what the explorers measured:
optimization-explorer's climb to the leading eigenvector on the sphere
is the one-vector case of a subspace (the Grassmann manifold), and
dynamics-explorer's circle showed the limit a flow keeps (it cannot
change topology), which this saga's topology-and-dimension demo takes
up; and Saga 3's question about mixing against the plain residual
needs a task that needs depth first, Saga 2's H3 a baseline its first
saga now has (the tree's curvature control). Its planning step writes
`docs/topology-plan.md` and the saga's steps. Its smallest
first demo would be PCA as descent on the Grassmann manifold of
subspaces (the leading eigenvector's climb of optimization-explorer,
part 1, from one vector to r), a step that stays on the manifold
against a flat step repaired by orthonormalizing, measured by the
principal angles to the true subspace. Its planning step reads
at source (2026-12-02 candidates, `docs/papers.md`): Bendokat,
Zimmermann and Absil's Grassmann manifold handbook (the exponential
and logarithm maps, geodesics, principal angles, in Absil's
conventions) and Edelman, Arias and Smith (1998, Newton and conjugate
gradient on Grassmann and Stiefel, the algorithms of "PCA as
descent"); it considers, at toy scale, a sequence model whose hidden
state is a moving subspace (arXiv 2512.19428), and for
geometric-weight-updates the universal weight subspace hypothesis
(arXiv 2512.05117: shared principal directions across about 500 LoRA
adapters), whose boundary with X_eTaL-fine-tuning is settled then.

The research's P2 demos, the most exploratory. Opens with a planning
step (`docs/topology-plan.md`).

- topology-and-dimension: two interlocking circles and a Swiss roll;
  the representation and its neighborhood graph at each layer; a
  fixed flat embedding, a learned-curvature one and a flow with added
  dimensions: bending, separating and changing topology told apart.
  Feature geometry over training as a graph and its curvature (the
  research's reading of a paper on discrete Ricci flow).
- adaptive-manifold: a fixed geometry against a mixed or adaptive one.
- geometric-weight-updates: fixed, rotating and rank-changing
  low-rank subspaces (Stiefel and Grassmann geometry; a change of
  rank changes the dimension, it is not a smooth deformation). The
  geometry is shown here at toy scale; its use for adapters is
  X_eTaL-fine-tuning's (its Saga 3, shared subspaces): the boundary
  is settled with the user when this saga is planned.

Deferred beyond these: networks that change topology while training,
fine-tuning of large models, production-scale geometric networks,
geometry-aware search without gradients (X_eTaL-fine-tuning's Saga 4
is its home).

## Saga 5 -- platos-key  [DONE: the second saga run, archived 2026-12-08]

Added by the user (2026-12-02) from their literate experiment
`docs/platos-key.org` ("Plato's Key in X_eTaL": activation geometry
and memory transfer, every block run at X_eTaL 095b39d8 with seed 1,
four corrections marked in it), with the recommendation that it be a
demo of this repository, beside representation-explorer, rather than
a document of X_eTaL's `docs/literate` (a research experiment, whose
training would slow every pages build there), a demo of X_eTaL-ML
(whose demos show how one technique works; this one compares
geometries) or a repository of its own (too early: that is for when
real models' activations and an accelerated backend are needed, and
it can be split out then with its history). Run next, before Saga 4
(the user, 2026-12-02), at the first saga's toy scale. Its first live
part links `docs/platos-key.org` as the literate document the demo
is built from (the user asked for both: the experiment shown
visually, and the document reachable from the live page).

The question, in the representation track: are the representations
of two independently trained models related by a rotation and a scale
closely enough that facts can be carried from one to the other across
that map? It bears on a new hypothesis, H4, written before the runs
in `docs/research-questions.md` by the planning step (the shared
geometry of independently trained representations, the "Plato's Key"
reading of the platonic representation hypothesis). What the document
already shows, on one seed and one small construction: two MLPs (24
facts, hidden widths 10 and 12) both reach accuracy 1.0; with five
probe facts broken in model B by damaged first-layer weights, all
five are recovered through model A's keys mapped by a rotation and a
scale fitted on 18 other facts. The document says this is not
evidence for the general claim until its controls are run; this saga
runs them.

- The source (rule 7): the Hazy Research post "Plato's Key"
  (Cheng, Liu, Yau and Re, 2026-11-25), read at source on 2026-12-02
  (`docs/papers.md`): a rotation and one scale, fitted in closed form
  on centered keys at the last subject token, carry facts between 20
  pairs of language models (median 41% of swaps transferred against
  55% for the recipient's own keys; chains keep 99% of the direct
  map; the top 256 principal components keep 74%; 18% of dark
  memories rescued; random and shuffled rotations at most 2.2%). The
  prior work it links (the platonic representation hypothesis first)
  is read at source by the planning step. The Gemini transcript the
  user's document started from relayed these four numbers correctly;
  its code is not used (below).
- What the demo takes from the post, at toy scale: the self-swap
  (the recipient's own key for the other fact) as the reference, not
  100%; the split by fact into train, validation and test; the
  controls (random and shuffled rotations); the other maps it
  compares (ridge regression, plain and rescaled, a whitened rotation,
  a least-squares scale), of which ridge and the least-squares scale
  are cheap enough here; the rank sweep; chaining across three
  models; and the dark memory's definition, which the toy can only
  imitate.
- The code to start from is the corrected `docs/platos-key.org` (the
  user, 2026-12-02: it is valid X_eTaL, every block run and linted at
  095b39d8); the transcript's code is not used, since it is not
  necessarily valid or proper X_eTaL (its first programs are in
  another syntax altogether), and only its ideas are taken.
- What the toy changes from the post, said on the page: a dark memory
  here is made by damaging B's first-layer weights for chosen facts
  (a construction), not found in a trained model; the facts are
  one-hot subjects, so the keys are the first layer's columns.
- The comparison (rule 4), on the same facts, splits, seeds and
  budgets: the orthogonal map with a scale (Procrustes, by the SVD)
  against ridge regression (an affine least-squares map) and a
  least-squares scale, the map restricted to a PCA
  subspace of rank k (swept), and the unaligned map (identity, or the
  readout of B on A's keys as they are); the controls the document
  lists: shuffled donor pairs, random keys, the oracle (B's own clean
  keys), several seeds, and held-out classes as well as held-out
  facts; recovery reported as hits over count, undefined when the
  count is 0, and per fact.
- Exact cases before learned ones: the two-dimensional rotation in
  closed form, the SVD fit, the PCA subspace fit and the affine
  composition (sequential against composed maps, with differing
  intermediate means), each with a known answer; then chaining across
  three trained models (A to B to C against A to C, the transcript's
  first claim at toy scale) and the rank sweep with the recipient's
  other components set to its training mean; reflections and rank
  deficiency tested (the document's reference SVD refuses a
  rank-deficient matrix; Matrix's `mx:s_vd` at the pin returns zero
  rows for zero singular values, which the alignment must not use as
  directions: a rank-aware thin SVD that returns the numerical rank is
  the first ask of X_eTaL-libraries, and the workaround is written out
  in the program).
- The gradients of the MLP checked against central differences; the
  frozen readout's equality checked (the document's check returns 1).
- Where the functions go (rule 3): the document's own SVD, centering
  and Frobenius norm are replaced by Matrix's at the pin; the
  alignment routines (fit, transform, affine maps and their
  composition) are general linear algebra, asked of X_eTaL-libraries
  and written out here meanwhile; the MLP and its training step are
  X_eTaL-ML's (its Net and Learn libraries at the pin, or an ask). The
  document ran at X_eTaL 095b39d8, 38 commits past the X_eTaL this
  repository's X_eTaL-ML pin builds (bcdd353): the planning step
  checks each word it uses at the pin, and a needed one waits for the
  pin to move (rule 2), never a newer interpreter.
- Scale (G10): toy, as in the document; the two models' training (1200
  epochs each, about 50 seconds on a debug build) is done offline and
  replayed on the page, as dynamics-explorer's part 2 does; the page
  shows the actual matrices and measurements, never simulated ones.
- Planned at step platos-planning (2026-12-02), in
  `docs/platos-key-plan.md`: the document runs and lints at the pin
  unchanged (no pin move); the post's scale is the recipient's spread
  over the donor's, as in the document; the user chose the document's
  own network and training step over Net, and the document's size
  run for five seeds; H4 written before any run; asks GL10, GL11 (the
  SVD cut to its rank, Procrustes), GM12 (ridge) and GM13 (Net's
  hidden layer and a plain step).
- Steps, settled by the planning step with the user: a planning step
  (the sources read, H4 and what would count against it written, the
  asks, `docs/platos-key-plan.md`); the demo's part 1, exact alignment
  on constructed data; part 2, memory transfer between two trained
  models with every control; a review step.
- Done at step platos-alignment (2026-12-04): part 1 live,
  `demos/platos-key`, built from the document's centering, 2D rotation,
  PCA subspace and composition blocks with `mx:s_vd` in place of its
  Jacobi SVD (GL10, GL11 and GM12 written out). On five constructed
  recipients the rotation recovers a turn and scale and a mirror image
  to rounding, ridge comes within 0.035 of a general linear map that
  the rotation misses by 0.52, and the SVD cut to rank 2 maps a flat
  donor exactly (semi-orthogonal); the closed form cannot follow a
  mirror image; chained maps land 0.001 from the direct one. One
  prediction did not hold: with noise the least-squares scale misses by
  0.0704 against the ratio of norms' 0.0715 (the post: it carries less). No H4
  verdict: the keys are constructed (`docs/experiments.md`, H4).

- Found 2026-12-02 (`docs/papers.md`, "Candidates for Sagas 4 and 5",
  abstracts only): two recent papers on what independently trained
  models share are read at source before step platos-transfer.
  "Displacement Geometry Captures Platonic Shared Reality" (arXiv
  2609.24209, NeurIPS 2026) finds the directions between samples
  shared after one orthogonal alignment, H4's kind of map, and
  suggests comparing differences of keys as well as keys; "What
  Converges in the Platonic Representation Hypothesis? Structure over
  Geometry" (arXiv 2609.27252, with its critique 2610.20286) bears on
  part 2's mutual k-nearest neighbors.
- Decided 2026-12-02 (the user approved it, before part 2 runs; H4's
  measures in `docs/research-questions.md` now include it): a
  Grassmann measure beside the rotation. Each
  network's centered keys, one column per hidden unit, span a subspace
  of the space of facts (24 dimensions here), whatever the hidden
  width; the principal angles between the two spans are the
  canonical correlations CCA reports, one SVD by `mx:s_vd`. Three
  nested levels then tell the cases apart: the same span (necessary
  for H4, and also what any invertible linear map between the
  networks gives), the same span with matching bases (the rotation
  H4 claims), and a single scale on top (what transfers facts in the
  post). Spans that agree while Procrustes fails would mean a general
  linear relation, part 1's constructed case, measured on trained
  networks. Measured over all 24 facts' undamaged keys (over the 18
  fitted, spans of 10 and 12 dimensions would be forced to share at
  least 5), against the random-key control's angles as chance.
- Done at step platos-transfer (2026-12-08): the three papers read at
  source first (`docs/papers.md`; the displacement paper's venue is
  not confirmed, and its whitened map without a scale agrees with the
  post's on centered keys, so part 2 keeps the post's map; the critique
  shows the spanning-tree overlap mostly repeats one-nearest-neighbor
  overlap, so part 2 reports mutual neighbors at several k and no
  tree). Part 2 live at `platos-key/?part=2` (the same app as part 1,
  its own twelve frames: the build makes one app per demo):
  `platos-transfer.xtl`, trained offline by `train/train.sh` for
  `--seed 1` to `5` (seed 1 the document's run, checked by its own
  draws; every record trained again on the command line, the first 20
  steps on the page, which runs one seed after another, about 7
  seconds each in a browser, since the five together take half a
  minute). Results (`docs/experiments.md`, H4, part 2): with six facts
  held out the rotation gives back 21 of 26, ridge 22, no alignment 0,
  the controls 1.6 to 2.2; with three whole answers held out every map
  0 of 25, which meets a condition against H4 written before the run;
  every fact has the same nearest fact in both networks, and the
  spans' Grassmann distance is 0.80 to 1.23 against about 2.7 for
  random keys. The verdict is the review's. Asks GL1, GL9 and GM13
  name part 2's workarounds.
- Done at step platos-review (2026-12-08): both pages read cold
  (`docs/review.md`, Saga 5's review; every "fix" fixed or listed). One
  finding changed the record: each answer has two facts, so the
  networks' agreement at k = 1 is what the answers alone give, and a
  control added after the run, said so, finds each network's span near
  the span of the answers alone. Part 2 gained one fact carried over in
  full, printed by the program. H4's verdict (`docs/experiments.md`):
  against H4 as written, at toy scale: the map carries facts only when
  their answers were in the fit, and the geometry the networks share is
  about what the labels force. Saga 4 settled with the user (above).
- Done at step platos-followup (2026-12-09, inserted at Saga 4's start
  for the review's open items): part 1 prints the least-squares scale
  beside the ratio of spreads (with noise 2.5535 against 2.5582, both
  above the true 2.5) and runs the flat donor's map uncut (the same on
  the held-out facts; it differs from the cut map only off the plane).
  GM14 asked of X_eTaL-ML (the turning view's labels in a page's text).

Deferred, and the reason a repository of its own may follow: real
models' activations (paired subject-token activations exported with
model revision, layer, token index, fact, shape and dtype, mapped keys
injected into the frozen recipient), and an accelerated backend
(Accelerate LAPACK and Metal, cuBLAS and cuSOLVER), which belong with
X_eTaL-gpu, not here.

## Open questions (for the user)

None at the moment (Saga 2 chosen 2026-12-13, at step
topology-review; its demos are settled at its planning step). Each saga's planning step and step lab-review put new ones here. Carried from the first saga's review (step lab-review,
for the next saga's planning, not questions yet): Mixing's stack
against X_eTaL-ML's Hyper-Connections library (GM11; rebase on it or
say why not, before Saga 3); the cold readings' findings listed but not
fixed (`docs/review.md`); the function asks GL1 to GL9 and GM2, GM4 to
GM11, none landed at the siblings' heads.

## Cross-cutting

- Move a pin (`just ml-pin`, `just libs-pin`) when an ask has landed
  upstream, or at the start of a saga; never in the middle of a step,
  and one pin at a time, in its own commit, after `just gate --full`.
- When an ask lands, the step that moves the pin removes its
  workaround and marks it landed.
- Every comparison: the same data, split and seeds for every choice;
  budgets stated; each figure marked measured or analytical; what the
  run does not show, said.
- Every page: the six-part arc, every symbol and control explained,
  reachable by keyboard and touch; the flat illustration and the
  learned or trained thing never confused.
- `docs/papers.md` gains a row before a step builds on a paper, not
  after.

## Settled questions

- The repository's name and scope (the research, its second part):
  X_eTaL-manifolds, an experimental and educational repository on the
  intersection of manifolds and ML, not a general mathematical
  library.
- Three hypotheses (H1 to H3), four first demos (representation,
  optimization, mHC, dynamics), one page format, X_eTaL first with
  reusable primitives in the existing libraries (the research's final
  recommendation).
- Representation is the first explorer, though mHC prompted the work.
- mHC is a major track, not the whole project.
- Topology-changing networks, large-model fine-tuning and
  production-scale geometric networks are deferred.
- Share, do not replicate (the user, 2026-11-06): the teaching shell
  is not copied from X_eTaL-fine-tuning; the refactoring that lets
  both repositories use one copy is asked of X_eTaL-ML and
  X_eTaL-fine-tuning (GM1, GF1), and live pages wait for it (G2).
- Where a library lives (the user, 2026-11-06): particular to
  manifolds and the geometry of ML, developed here; general,
  X_eTaL-libraries; machine learning not about manifolds, X_eTaL-ML
  (G3).
- Port 3285 for this repository's locally served demos (the user,
  2026-11-06).
- The plan is `docs/plan.md`, as in every sibling (the user,
  2026-11-06).
- How asks reach the siblings (the user, 2026-11-06): the user points
  the other repositories' agents at this repository's
  `docs/xetal-<repo>-asks.md` files; this repository reads their
  answers at their HEADs and takes what lands by moving a pin. A pin
  and a gitignored clone of any sibling are allowed when needed (G1).
- Papers (the user, 2026-11-06): none is tracked in this repository;
  `docs/papers.md` keeps the link to each and the notes made from
  reading it (G12).
- Views (the user, 2026-11-06): three-dimensional views first, a flat
  reading view and the numbers beside them (G13); the turning view is
  asked of X_eTaL-ML (GM3).
- The sorting of three borderline needs stands as the plan has it
  (2026-11-06): a preconditioned step and the Fisher matrix are
  X_eTaL-ML's, Sinkhorn's iteration is X_eTaL-libraries', the data
  sets with a geometric structure are this repository's. Confirmed at
  the pins 2026-11-07 (GM4, GL3; the data sets in the experiment kit).
- The papers (2026-11-07, step research-foundation, `docs/papers.md`):
  every paper the research names was found and read, all but one at
  source (the task-geometry paper is paywalled: abstract and front
  matter); "adaptive manifold curvature regularization" is no distinct
  paper and nothing rests on it; the mixed-curvature paper is Gu,
  Sala, Gunel and Re; the Birkhoff-geometry paper's notion is a
  fading-memory horizon, not "information retention". H1 to H3 are
  written with what counts for and against each before any run
  (`docs/research-questions.md`).
- GM1 and GM3 landed in X_eTaL-ML 501ab15 (2026-11-07) and were
  taken by step shell-adoption (2026-11-08, the pin at 2d23a96): every
  page is on the shared teaching shell and turns with the shared view;
  GF1 is answered through GM1; GM2 waits on nothing from here. Wiring
  the shell filed GM7, GM8 and GM9, each with a thin workaround here.
  The page arc is twelve frames (the shell's six and this
  repository's six), required of every page by the browser check and
  of every README by the demos check. No ask is a blocker.
