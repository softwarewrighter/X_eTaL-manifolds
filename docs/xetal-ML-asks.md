# Asks for X_eTaL-ML

What this repository needs from
[X_eTaL-ML](https://github.com/softwarewrighter/X_eTaL-ML), reached
at the pinned commit (`XETAL_ML_COMMIT`, cloned into `work/xetal-ml/`
once step foundation has made the pin; `../X_eTaL-ML` is read only
from here: its own plan takes these). General needs are in
`docs/xetal-libraries-asks.md` (written by step research-foundation);
what is asked of X_eTaL-fine-tuning is in
[`xetal-fine-tuning-asks.md`](xetal-fine-tuning-asks.md).

Two kinds of ask live here (`docs/plan.md`, G2 and G3):

- **sharing**: code that exists in a sibling and that this repository
  would otherwise have to copy. The user's rule (2026-11-06): share,
  do not replicate. These are GM1 and GM2, below.
- **functions**: machine learning that is not about manifolds (a
  learning task and its record, a preconditioned optimizer step, a
  network unrolled as a flow). GM4 to GM6, added by step
  research-foundation (2026-11-07) after each was checked at the pin
  (X_eTaL-ML abc1745: Optim, Learn, NN, Net, Flow, Embed). What is
  particular to manifolds is not asked for: it is developed here, in
  `libs/`.

Each entry: status, kind, the ask, which demos or steps here need it,
and the workaround in use. Status: **not yet taken** (filed here, to
be taken to that repository's plan), **planned** or **in progress**,
**landed** (at the pin, the workaround removed), **declined** (with
its reason), **blocker** (no workaround: the step waits, and the user
is told).

Written 2026-11-06 from reading X_eTaL-ML at b1dce11 and
X_eTaL-fine-tuning at d78aca4; the statuses read again 2026-11-07
(step research-foundation) at X_eTaL-ML 2d23a96, whose
`docs/manifolds-asks.md` answers GM1 to GM3, and X_eTaL-fine-tuning
8c3f245. "Landed" means at that HEAD; what this repository uses is at
its pin (abc1745), which step shell-adoption moves (G1).

| # | Status | Kind | Ask | Needed by | Workaround |
| - | ------ | ---- | --- | --------- | ---------- |
| GM1 | **landed and taken** (X_eTaL-ML 501ab15; at this repository's pin 2d23a96 since step shell-adoption, 2026-11-08): `shared/lesson` beside `shared/microscope`, this repository configured by `LESSON_ROOT`, `LESSON_SITE`, `LESSON_GLOSSARY` (`shared/glossary.tsv`, made from `docs/glossary.md`), `LESSON_PINS` and `LESSON_LIBRARIES_PIN` in `.cargo/config.toml`; its six frames and `Frame::Other` for this repository's six; every page here is on it. What wiring taught: GM7, GM9 below | refactoring | The teaching shell, shared: take X_eTaL-fine-tuning's `shared/lesson` in beside `shared/microscope`, configured by the dependent. Details below | every live page here | none needed now |
| GM2 | **waiting on this list** (X_eTaL-ML's `docs/manifolds-asks.md`, 2026-11-06: "taken from that list"): the list is the record below, written by step foundation and amended by step shell-adoption (`browser-check.py` requires twelve frames and looks a subscripted built-in up by its base, `demos.py` requires the twelve README sections; `glossary.py` is new and this repository's own) | refactoring | The scripts, shared: the repository-independent ones runnable from the clone at the pin against a dependent's root; 23 of 33 are unchanged here. Details and the record below | step foundation | adapted copies, each with a note of where it came from, as X_eTaL-fine-tuning holds them |
| GM3 | **landed and taken** (X_eTaL-ML 501ab15; at the pin since step shell-adoption, 2026-11-08): `microscope::turning` turns every three-dimensional picture here (manifold-tour's four spaces, sphere-hello's sphere, baseline-knn's directions); the demo-private projection of step manifold-tour is removed. The view turns about y, so a program that writes z up turns its points a quarter turn about x for drawing, a rotation (noted on each page) | sharing | The turning view, shared: points, segments and a wire surface in three dimensions, turned by yaw and pitch from pointer, keyboard and touch, in `microscope`. Details below | every page with a three-dimensional picture | none needed now |

| GM4 | not yet taken | feature | A gradient step under a metric, in Optim: `(lr, P) op:p_reconditioned (w, g)`, the weights moved against `P` times the gradient, `P` a diagonal (a vector of the gradient's shape) or a matrix over the raveled weights, `Num a => (Float, a) -> (a, a) -> Float` as `s_gd` is shaped; and the Fisher matrix of a small softmax model for the natural-gradient step, `(X, W) ml:f_isher`, the mean over the rows of X of the outer products of the per-example gradients of the log-likelihood (the empirical Fisher, said to be that in its doc), so the natural step is `(lr, mx:i_nverse F) op:p_reconditioned (w, g)`. Example: `(0.5, 1.0 0.25) op:p_reconditioned (1.0 2.0, 0.2 -0.4)` gives `0.9 2.05` | optimization-explorer (steps metric-descent and metric-training): plain, diagonal-preconditioned and natural-gradient steps compared on one model | written out in the demo's program: `w - lr * P mx:m_ul g` (so in `demos/optimization-explorer/optimization-explorer.xtl`, `u:s_tep`, since step metric-descent, with an exact line search for the rate on the quadratic; and since step metric-training the Fisher of a softmax model and the natural step in `optimization-training.xtl`, `u:f_isher` by blocks, the exact Fisher rather than the empirical one, its diagonal alone `u:f_isherDiag`, `u:s_tepNatural` with Matrix's `s_olve` and the damping stated) and the Fisher as `((o_\ G) mx:m_ul G) / n` over the per-example gradient rows G, named on the page |
| GM5 | not yet taken (X_eTaL-fine-tuning asked the same, its FM7, which X_eTaL-ML marked not planned, 2d23a96 `docs/fine-tuning-asks.md`: "judged when your Saga 2 needs the harness"; one answer serves both) | feature | A learning task and its record, as a library (Learn, or a Task library, alias `tk:`): `seed tk:s_plit (n, frac)` (the indices of a held-out fraction, seeded), `tk:r_ecord` (a run's record as a tuple of named arrays: the loss by step, the held-out accuracy, the update sizes, the constraint violation, the cost), `(a, b) tk:c_ompare` (the difference of each measure and its sign), and the data generators with a known structure this repository's kit needs if they turn out general (blobs, directions, a tree) | experiment-kit, baseline-knn, representation-explorer (`u:s_plit`, `u:r_un`, and `u:n_etRecord`: the same record for a trained network, with the steps to a target loss beside it; part 2's `u:s_plit` again, `u:v_ote` and `u:k_nn`, nearest neighbors from a distance matrix rather than from points, which `k_nn` should take, and `u:r_ecord` for a fit: distortion, steps to a target, numbers fitted, operations, the constraint's violation), every explorer; topology-and-dimension (part 1's `u:s_plit`, both parts' `u:r_ecord` of a run's weights and losses, part 2's half held out) | the experiment kit of this repository (step experiment-kit) writes these in the demos' programs and, where they are about manifolds (the directions and the tree), in `libs/`; named on each page. Not a blocker |
| GM6 | not yet taken | feature | A small network as a vector field, unrolled as a flow, in Net or Flow: `(net, n, h) net:u_nroll x` applying the same field `h * f(x)` n times (a residual step, the Euler step of a neural ODE), and its gradient through the steps by Net's `m:g_radient`; so that dynamics-explorer compares the flat flow with Manifold's step held to the sphere on the same field | dynamics-explorer (step manifold-flows); topology-and-dimension (step topology-rings: the flow in three dimensions and in four, the points lifted first) | written out in `demos/topology-and-dimension/topology-and-dimension.xtl` (`u:f_ield`, `u:f_low`, `u:f_ieldBack`, `u:f_lowBack`, in d dimensions, checked against central differences) and in `demos/dynamics-explorer/dynamics-flows.xtl` since step manifold-flows: `u:f_ield` (the network as a field, 45 weights), `u:r_un` (the steps unrolled, flat or held to the sphere by Manifold's `s_phereFlow`), `u:b_ack` (the gradient through the steps by hand, last first, with `u:f_ieldBack` and Manifold's `s_phereFlowBack`), checked against central differences; Net's `m:g_radient` was not used, since the held step's gradient is Manifold's and the unrolled loop is shorter written out; named on the page |
| GM7 | not yet taken | fix | A dependent's own libraries are credited to X_eTaL-libraries: `lesson`'s `build.rs` counts every root in `MICROSCOPE_LIBS` as X_eTaL-libraries' (`origins.rs`), and a dependent's `libs/` is reachable by `microscope` only through `MICROSCOPE_LIBS`, so `explain::home("Manifold")` says X_eTaL-libraries and `Definition::source_url` links to that repository at its pin. Asked: a root under `LESSON_ROOT` credited to the dependent at its commit (or `microscope` embedding `LESSON_ROOT/libs` itself) | every page that explains a function of Manifold or Kit from its source | `shared/site`'s `own_function`, `functions`, `home` and `source_url`: the shell's `Definition` with the right home and link for the libraries under `libs/` (a thin wrapper, no copy of the aside's logic beyond its layout) |
| GM8 | not yet taken | feature | The comparison table of a page in `lesson`: the choices compared as rows, the measures as columns, each cell a number from the run marked measured or analytical, and the narrator's sentences under it (plan G5, principle 1; `docs/research-questions.md`, "How two runs are compared") | every page here that compares (all of them) | `shared/site::comparison` and `Cell`, thin and this repository's |
| GM9 | not yet taken | fix | `lesson::code::Linker` anchors a built-in word with an axis subscript as `r_-2f_2` (`r_/_2`) and `s_elect_2`, which the cross-reference does not have: it has the word itself (`r_-2f`, `s_elect`). Asked: the subscript stripped before anchoring (`xetal doc` documents the word once) | every page whose code uses `r_/_2`, `s_elect_2` and the like (all three here) | `scripts/browser-check.py` looks a subscripted built-in anchor up by its base, so the links count as landing; the link itself goes to the top of the page until this lands |
| GM10 | not yet taken | fix | `lesson::code::Linker` links a function parameter of a definition (the `f_` of `{ f_ (H, a, b) X -> ... f_ r ... }`, X_eTaL's way of taking a function argument, lang-choices F9) as a built-in, to `builtins.html#f_`, which does not exist: a dead link in an aside that shows the definition's source. Asked: a name bound as a parameter of the definition being shown is not linked (or is linked to the definition itself) | mhc-explorer (Mixing's `hc:l_ayer`); any page showing a library function that takes a function | the page shows `hc:l_ayer` in the table of library functions (its doc and its links) without the source aside that would hold the dead link; named on the page's code section |
| GM11 | not yet taken | coordination | X_eTaL-fine-tuning has asked X_eTaL-ML for a Hyper-Connections library (its FM13: `hc:s_inkhorn` with its gradient `hc:s_inkhornBack`, the layer with its backward in two halves, the start, the gains). Mixing, this repository's library, now holds the same pieces for a static H (since step mhc-depth): `hc:m_ix` and `hc:m_ixBack` (plain, free, doubly stochastic by Sinkhorn on exp, orthogonal by the Cayley transform, each with its gradient), `hc:b_lock`, `hc:b_lockBack`, `hc:s_tack`, `hc:s_tackBack`, every gradient checked against central differences (`libs/Mixing/tests/stack.xtl`). Asked: when FM13 is taken, take Mixing's versions as a starting point or say which to keep, so the two do not grow apart; the constraint sets that are particular to this repository (the orthogonal kind, the measures of violation) stay in Mixing | mhc-explorer (part 2), X_eTaL-fine-tuning's training-at-depth and dynamic-training | none needed: Mixing's functions are used; when X_eTaL-ML has a Hyper-Connections library, Mixing's layer and stack are rebased on it at a pin move. 2026-11-29: X_eTaL-ML has it (`libs/HC`, its FM13, dd17b7e), at this repository's pin since 39f9ebe; Mixing is not rebased on it yet |
| GM12 | not yet taken | feature | Ridge regression, in Learn: `lambda lr:r_idge (X, Y)`, the affine map (W, b) minimizing the squared error of Y against X W + b plus lambda times the squared size of W, by the normal equations (Matrix's solve), rows as examples as Learn keeps them. Example: with lambda 0 and Y = X W exactly, W is recovered | platos-key (Saga 5: the post's main rival to the rotation) | written out in the demo's program: the normal equations solved with `mx:s_olve` (`u:r_idge` in `demos/platos-key/platos-key.xtl`, named on its page) |
| GM13 | not yet taken | feature | A network's hidden layer from Net's spec, and a plain step: `"spec" net:l_ayer< k` (the forward function up to layer k, so a two-layer network's keys, its first layer's output, can be read and a replacement fed to the rest) and a training step by plain gradient descent with weight decay beside `net:t_rain<`'s Adam. Example: for `"24 10 tanh 12 softmax"`, layer 1 is tanh(x W1 + b1) | platos-key (Saga 5: the keys of two trained networks and the recipient's frozen readout) | written out in `demos/platos-key/platos-transfer.xtl` (step platos-transfer) as the user's document does: its `u:k_eys` and `u:r_eadout`, its step as `u:s_tep` (unchanged but that it also gives the loss before the step) and `u:t_rain` (the loss by step, for the record the page replays); NN's words are not used, so the code stays the document's, one fact per column; the step's gradient is checked against central differences in the program |
| GM14 | not yet taken | fix | The turning view's point labels run together in a page's text: `microscope::turning` (at this repository's pin 39f9ebe, `turning.rs`, `Mark::Point`) draws each label as an SVG `<text>` with no space between one point's group and the next, so a page's extracted text (what a screen reader's browse mode, a copy, a search or a cold reviewer given only the text sees) reads the labels of a figure as one run of characters, such as "A1A2A3". Asked: the labels kept apart in the text (a space after each label, or the SVG's `<text>` marked `aria-hidden` with the points listed once in words in the figure's accessible text), and the order of the labels the order of the points, not their drawing depth. Example: a scene of points labeled "1", "2" and "3" gives "1 2 3" in the SVG's text, whatever the turn | every page here with a three-dimensional picture (manifold-tour, sphere-hello, baseline-knn, platos-key part 1); found by Saga 5's cold review (`docs/review.md`, part 1, minor) | none here: the numbers each label stands for are in the tables beside every figure (plan G13: the numbers always beside it), so nothing is lost but readability of the extracted text |
| GM15 | not yet taken | feature | The shared subspace of many models' matrices, in Learn (the universal weight subspace procedure, Kaushik et al. 2025, Algorithm 1, for one layer): `lr:s_haredSubspace S`, for S with one row per model (its m by k matrix row by row) and k given, the matrices centered on their mean over the models, stood side by side (m by k T), and its left singular vectors, largest first, with the variance each explains (the eigenvectors and eigenvalues of the sum of Dc Dc', Dc a centered matrix) and their shares. Example: three 2 by 2 matrices diag(1, 0), diag(3, 0), diag(5, 0) give the first direction (1, 0) with share 1 | geometric-weight-updates part 2 (the trained low-rank updates of 20 tasks, and the factors B alone); X_eTaL-fine-tuning's shared subspaces (real adapters) | written out in `demos/geometric-weight-updates/shared-subspace.xtl` (`u:p_rocedure`: C summed over the centered matrices, Matrix's `s_vd` of it), named on the page and in the demo's README |

## GM1: the teaching shell, shared

**What exists.** X_eTaL-ML's `shared/microscope` is the page shell
every dependent already builds on by path, through its pin: it runs a
program, reads back arrays, draws source, and since X_eTaL-fine-tuning's
asks FM1 and FM2 it embeds a dependent's libraries (`MICROSCOPE_LIBS`)
and takes the dependent's site (`chrome::Site`, `header_of`,
`footer_of`). On top of it X_eTaL-fine-tuning wrote the teaching
shell, `shared/lesson` in that repository: about 1,400 lines of Rust
in ten modules (`chrome` frames and asides, `eli5` the glossary and
its marked prose, `explain` a library function from its own source,
`code` linked source, `mode` three depths, `heat`, `stepper`,
`arithmetic`, `narrate`, `predict`), `lesson.css`, `glossary.tsv`,
`builtins.tsv`, and a `build.rs`.

**Why a second repository cannot use it as it is.** Read at d78aca4:

1. Its dependencies are paths through its own repository's clone:
   `microscope = { path = "../../work/xetal-ml/shared/microscope" }`
   and `xetal-play` at
   `../../work/xetal-ml/work/xetal/components/web/crates/xetal-play`.
   Reached from here it would build against X_eTaL-fine-tuning's
   X_eTaL-ML, not the one this repository pins, so a page and the
   command line could run different languages.
2. The site is constant: `chrome::REPO` and `chrome::SITE` name
   X_eTaL-fine-tuning, and `explain` falls back to
   `("X_eTaL-fine-tuning", "main")` for a library of the repository's
   own. A page here would link its footer and its sources there.
3. The glossary is compiled in: `eli5` does
   `include_str!("../glossary.tsv")`, the fine-tuning lessons' terms
   (a weight, an adapter, a rank). A page here needs a manifold, a
   metric, a geodesic.
4. `build.rs` finds the repository as `CARGO_MANIFEST_DIR/../..` and
   reads there `XETAL_ML_COMMIT`, `XETAL_LIBRARIES_COMMIT`,
   `work/xetal-ml/XETAL_COMMIT`, `libs/`, `work/*/libs` and
   `demos/*/demo.toml` (for `lessons.rs` and `origins.rs`), and takes
   the build's commit with `git rev-parse` where the crate lies.
   Inside another repository's clone every one of those is that
   repository's.
5. The frames are a closed set of six (`Frame`: the question, the
   background, the rationale, the purpose, the summary, what is
   next). This repository's page arc keeps those and adds parts of
   its own (`docs/plan.md`, principle 6).

**Asked.** The mechanism moved into X_eTaL-ML as a crate beside
`shared/microscope` (`shared/lesson`, or the name X_eTaL-ML prefers),
so that each dependent reaches it through the X_eTaL-ML pin it
already has, and what is now fixed becomes the dependent's to supply.
The design is X_eTaL-ML's; what a dependent needs to be able to say:

| What | Now | Wanted |
| ---- | --- | ------ |
| dependencies | paths through a dependent's `work/` | `microscope` and `xetal-play` as paths inside X_eTaL-ML (`../microscope`), as microscope itself has them |
| the site | constants naming X_eTaL-fine-tuning | the page passes a `microscope::chrome::Site`, as FM2 gave microscope; the repository of a dependent's own libraries taken from it |
| the glossary | one file compiled in | the mechanism shared; the rows from the dependent: one or more glossary files named at build time in its `.cargo/config.toml` `[env]`, in the manner of `MICROSCOPE_LIBS` (say `LESSON_GLOSSARY`), after an optional shared base of terms every X_eTaL page needs (`builtins.tsv` is shared: it describes the language) |
| the root and the pins | `CARGO_MANIFEST_DIR/../..`, two pin files by name | the dependent's root named at build time (say `LESSON_ROOT`), and the pins shown in the footer taken from what the dependent names, since a dependent may pin other repositories |
| the lessons index | the containing repository's `demos/*/demo.toml` | the dependent's, found from its root |
| the frames | six kinds, closed | the six kept; a dependent may add kinds of its own with their titles, and its browser check names the kinds a page must have |
| the stylesheet | `lesson.css` in X_eTaL-fine-tuning | beside `microscope.css`, linked the same way |

A minimal example of what a page here would then write (names are
illustrations):

```
# demos/<slug>/web/Cargo.toml
lesson     = { path = "../../../work/xetal-ml/shared/lesson" }
microscope = { path = "../../../work/xetal-ml/shared/microscope" }

# .cargo/config.toml
[env]
MICROSCOPE_LIBS = { value = "libs:work/xetal-libraries/libs", relative = true }
LESSON_ROOT     = { value = ".", relative = true }
LESSON_GLOSSARY = { value = "shared/glossary.tsv", relative = true }
```

and in the page, `lesson::chrome::header_of(&SITE, title, lede)`,
`frame(kind, title, body)`, `lesson::eli5::prose(...)` as the
fine-tuning pages call them now.

**How it lands here.** One re-pin (`just ml-pin`, the full gate, the
pin file in its own commit), then step shell-adoption wires it. It
pairs with GF1: the code is X_eTaL-fine-tuning's to offer, and that
repository then depends on the shared crate too. If the two
repositories prefer that the shell stay in X_eTaL-fine-tuning and be
made configurable there, that also answers this ask, at the price of
a third pin here (X_eTaL-fine-tuning's) and of its clone carrying an
X_eTaL-ML of its own; this repository's preference is the move,
because it keeps one X_eTaL-ML under a page.

**The user allows a third pin** (2026-11-06: any sibling may be pinned
and cloned under `work/`), so the alternative above is open to the
two repositories; the preference stays the move.

## GM2: the scripts, shared

**What exists.** Each dependent repository holds its own `scripts/`
adapted from X_eTaL-ML's: the gate, the catalog (`demos.py`), the
browser checks, the pages build, publish and check-live, `new-demo`,
`py`. A rough diff on 2026-11-06 of X_eTaL-fine-tuning's copies against
X_eTaL-ML's found the larger part of `demos.py`, `build-pages.sh`
and `gate.sh` unchanged and about half of `browser-check.sh`: the
same text in two repositories, and step foundation here would make
a third.

**Asked.** The repository-independent scripts runnable from the
clone at the pin against a dependent's root (the root, the site's
name and the port as arguments or environment), so that a dependent's
`justfile` calls them and keeps only what differs: its `demo.toml`
fields and their check, the frames its pages must have, its pins.

**Not a blocker.** Step foundation adapted copies as the siblings did,
noted in each where it came from, and recorded here which scripts it
could have called unchanged and what each of the others needed
changed. That list is the specification of this ask.

**The record (step foundation, 2026-11-06, against X_eTaL-fine-tuning
at d78aca4).** Of 33 scripts, 23 are unchanged but for a comment
naming where they came from; the 10 others changed only in the ways
listed, none of which needs the script's logic.

Unchanged (callable from a clone against this root as they are, if
the root came in as an argument or environment): `py`, `xt`,
`xetal-ml.sh`, `xetal-libraries.sh`, `ml-pin.sh`, `libpath.sh`,
`doc-test.sh`, `run-demo.sh`, `run-lib.sh`, `new-demo.sh`,
`new-lib.sh`, `test-demos.sh`, `test-libs.sh`, `selftest-demos.sh`,
`selftest-libs.sh`, `libs.py`, `check-spelling.py`, `check-rebind.py`,
`check-examples.py`, `doc-site.sh`, `browser-check.sh`,
`browser-check.py` (a comment: a page here marks its own sections
`data-frame` until the shell does), `affected.py` (only its self-test's
names).

Changed, and what:

| Script | What differs | Why |
| ------ | ------------ | --- |
| `check-xetal.sh` | the libraries probed (Embed, Check, Matrix, Trig instead of LoRA, Check, Matrix) | each repository probes what its libraries build on: a list to pass in |
| `demos.py` | the `demo.toml` fields: `problem`, `compares`, `hypothesis`, `intro` and their checks replace `track`'s list and `lesson`; a self-test | each repository's description schema: the shared script would take a schema, or each repository its own `demos.py` and nothing else |
| `gate.sh` | the shared step tests `shared/` only if it holds a Cargo workspace; the pages are built only once a demo has a `web/`; the markdown list is computed (every tracked or new `.md` but `CLAUDE.md` and the saga's) instead of written out | the two guards suit any dependent; the computed list removes a per-repository edit |
| `build-catalog.py` | the repository, the header's texts, the track names, the card's second line (the problem, the choices, the hypothesis) | the texts belong to each repository: a shared builder would take them from a file |
| `build-pages.sh`, `serve-pages.sh`, `publish-pages.sh`, `check-live.sh`, `browser-dom.sh`, `screenshots.sh` | the site's name (`X_eTaL-manifolds`) and, in `serve-pages.sh`, the port (3285) | one name and one port per repository: two parameters |

So the ask, made precise: the 23 take the repository root; the six
page scripts take the site's name and port; `check-xetal.sh` takes
the probes; `build-catalog.py` takes its texts from a file; `gate.sh`
needs nothing further once it computes its markdown list; `demos.py`
stays each repository's own, or takes a schema. The `justfile` would
then be the only copy, and short.

## GM3: the turning view, shared

**What exists.** Read at b1dce11: the embedding explorer turns its
cloud of words with `dots(xyz, yaw, pitch)` in
`demos/embedding-explorer/web/src/view.rs`, about thirty lines
(scale by a typical radius, yaw then pitch, a mild perspective, the
farthest drawn first), private to that demo; `microscope::stageview`
turns a stage's values in three dimensions with its own `Turn`
(pointer drag), for stage values and not for an arbitrary picture.
Neither draws a surface or a path.

**Asked.** One turning view in `microscope`, for any page: points
(with a color, a label and a depth order), segments (a path, a
tangent vector), a wire surface given as lines (a sphere's meridians
and parallels, computed by the page's X_eTaL program, so the Rust
draws and never computes the geometry), yaw and pitch from pointer
drag, arrow keys and touch, a stated projection, and the angle as
page state so that a preset can name a view. The embedding explorer
and stageview could then use it too.

**Why asked, not written** (`docs/plan.md`, G2, G13): the user
prefers three-dimensional views in general, so the sibling demos
want the same part; a second projection here would be a copy of a
thing X_eTaL-ML already has twice. Not a blocker: a page has its flat
reading view and its numbers in any case, and shows the turning view
once this lands.

**The workaround that was** (step manifold-tour, 2026-11-07 to
2026-11-08): the manifold-tour page turned its spaces with a module of
its own, `web/src/turn.rs` (about sixty lines, orthographic), until
the pin moved to 2d23a96 in step shell-adoption; it is removed, and
every turning picture here is `microscope::turning`'s.

## The ledger at the first saga's end

Checked 2026-12-01 (step lab-review) at X_eTaL-ML's HEAD on GitHub,
39f9ebe (the pin since step xetal-bump-bcdd353), and its
`docs/manifolds-asks.md`: GM1 (the teaching shell) and GM3 (the turning
view) landed and are in use; GM2 (shared scripts) is waiting on this
repository's list; GM4 to GM11 are not on its list yet, so none is
adopted. X_eTaL-ML's Hyper-Connections library (`libs/HC`, for
X_eTaL-fine-tuning's FM13) is at the pin: GM11's overlap with Mixing's
stack is for the next saga to settle (rebase Mixing's stack on HC, or
say why not). All stand, none a blocker.
