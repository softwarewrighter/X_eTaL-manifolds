# Geometric weight updates

A common way to adapt a trained model is to leave its weights frozen
and learn a small change of low rank on top of them, written as a
product B A of two thin matrices. Such a change is a subspace (the
plane B's columns span) and coefficients in it, and the factors hold
more than that: B A = (B R)(R^-1 A) for any invertible R, a freedom
(the gauge) that changes nothing the model computes. Part 1, one
update: a rank-2 change of a frozen 8 by 8 layer, its true plane known
by construction, learned seven ways from the same starts, beside a
control that knows the plane. Part 2, a shared subspace: 30 tasks on
the same layer, ten made to share a plane, and the procedure that
looks for a shared subspace run on what they learned, beside tasks
that share nothing and untrained updates. Live at
[softwarewrighter.github.io/X_eTaL-manifolds/geometric-weight-updates](https://softwarewrighter.github.io/X_eTaL-manifolds/geometric-weight-updates/)
(part 2 at `?part=2`).

## The question

When a model learns a change to its weights of low rank, what is it
learning: two factor matrices, or a subspace and the coefficients in
it? Does it matter whether the change is learned as free factors, as
an orthonormal basis, or as a plane on the Grassmann manifold? Do the
ways find the same plane?

Part 2: when many tasks each learn their own low-rank change to the
same frozen weights, do the changes share directions, and can the
procedure that looks for shared directions tell when they do from
when they do not?

## Background

One layer: an 8 by 8 weight W0, frozen, maps 8 inputs to 8 outputs. A
change Delta of rank 2 is learned so that (W0 + Delta) x fits 32
examples, 32 more held out; the loss is half the mean squared length
of the error. The examples were made from a known change Delta* = U*
diag(2, 1) V*' plus noise, so the plane U* is known before any step.
A plane through the origin in 8 dimensions is a point of the Grassmann
manifold Gr(8, 2); two orthonormal columns spanning it are a point of
the Stiefel manifold. Planes are compared by their principal angles,
the distance being the length of the list of angles. With noise, the
plane that fits the examples closest (the least-squares fit of rank 2,
solved directly) is not exactly U*. The gauge is measured by the
balance |B'B - A A'|, which R changes and B A does not.

Part 2: the universal weight subspace paper (Kaushik et al., 2025,
read at source, `docs/papers.md`) stacks many models' weights,
subtracts their mean and keeps the top directions (the principal
components of the stack, each with its share of the variance); for
LoRA adapters it does so to the factors A and B apart. Here each of 30
tasks has its own true update of rank 2 on part 1's frozen W0, its
own 32 examples and 32 held out; tasks 1 to 10 share one plane, tasks
11 to 30 have their own. The procedure is run on the learned updates
B A, and the top two directions' plane is set against the shared
plane by the principal angles.

## The idea

If the plane is what is learned, the ways should agree on it whatever
they do with the factors, their factors differing; a way that cannot
move its plane should be stuck at the loss its plane allows. If the
factors' own path decides where the plane ends, free factors and the
constrained ways would reach different planes at the same loss. The
Stiefel and Grassmann steps are Absil, Mahony and Sepulchre's and
Boumal's (read at source, `docs/papers.md`), through this repository's
Manifold library.

Part 2's idea is a procedure beside its controls, on the update itself.
A procedure that finds a few strong directions in any stack of
matrices says nothing about what the models share; twenty tasks that
share nothing and twenty untrained updates (an update that starts at 0
gives it nothing, so these have A drawn too) say what it finds by
itself. And B R, R^-1 A make the same update, so a result about B
alone can move with R; the procedure is run on B A, on B alone, and on
B after a random change of gauge.

## What this is, and is not

It tests hypothesis H7, part 1 (`docs/research-questions.md`, written
before the run): an update of rank r is fixed, up to the gauge, by its
column space and its coefficients; free, Stiefel and Grassmann ways
reach the same column space at the same loss, their factors
differing; a fixed random column space stays at the loss its
projection allows. Part 2 will learn about 20 tasks' updates and ask
whether their planes share directions beyond chance. It is not about
adapters of real models: LoRA on real networks is
X_eTaL-fine-tuning's; the geometry of one small update is studied
here.

Part 2 tests H7's part 2 as written before the run; it is a toy, 30
tasks on an 8 by 8 layer with the sharing exact and built in, and says
whether the procedure can tell sharing from its absence, not whether
real adapters share (X_eTaL-fine-tuning's to study).

## The intuition

In three dimensions an update of rank 1 is an arrow b times a row a;
its column space is the line along b. Doubling b and halving a changes
the arrow, not the line nor the update. The page shows a free arrow b
and a unit arrow u, stepped on the line itself, turning toward the
true line in three dimensions: the free arrow grows as it turns, the
unit one only turns.

Part 2: each update's columns are arrows from the origin; the sharing
tasks' all lie on one sheet, the others' point every which way. The
directions of largest spread find the sheet if the sharing arrows are
enough of the crowd; the controls show how flat a sheet chance draws.

## The mathematics

- X: the 8 by 32 inputs; Y the outputs; R = Y - W0 X; both divided by
  sqrt 32. The loss L = (1/2)|(W0 + B A) X - Y|^2.
- The gradients (X_eTaL-ML's LoRA `g_rads`): with E = (W0 + B A) X - Y
  and G = E X', dL/dB = G A' and dL/dA = B' G.
- Free factors: B - lr G A', A - lr B' G at lr = 0.1. One step changes
  the balance B'B - A A' only by lr^2 (A G'G A' - B'G G'B).
- A fixed column space: B = U0 kept, A stepped.
- The Stiefel basis: B along G A' - B sym(B' G A'), then Gram-Schmidt
  (the QR retraction); A stepped.
- The Grassmann step: the coefficients solved, C = U' Dls with Dls =
  R X' (X X')^-1; U along the horizontal part (I - U U') G C' by the
  exponential map. dL/dC = 0 at the solved C, so G C' is the gradient
  of the loss as a function of the plane alone.
- A rank that grows: Grassmann steps from one column; when the loss
  falls by less than 1e-4 of itself in a step, the top left singular
  vector of G is tried as a new column and kept if it lowers the loss
  by at least a threshold of itself (0.25 or 0.01); the first refused
  ends the growing; at most 4. A change of rank is a jump between
  manifolds, not a step along one.
- The fit: the top two eigenvectors of R X' Dls' (the Grassmann
  problem here is the PCA of that matrix), its coefficients U' Dls.

- Part 2's procedure (Kaushik et al., Algorithm 1, one layer): with T
  updates D_t and their mean Dbar, M = [D_1 - Dbar, ..., D_T - Dbar]
  is 8 by 8T; its left singular vectors are the eigenvectors of C = M
  M' (8 by 8), the variance along each its eigenvalue, the share that
  over the sum. The top two directions' plane P is set against the
  shared plane U by the arcsines of the singular values of (I - P P')
  U. With B_t alone M is 8 by 2T; after B_t R_t (R_t a seeded random 2
  by 2) the updates are unchanged.

## What is compared

Eight ways, each from the same five starts (U0 = Kit's random plane of
seed 1 to 5, the update 0), 400 steps at the rate 0.1:

1. free factors, B = U0, A = 0;
2. free factors, B = U0 diag(2, 0.5), A = 0 (the gauge changed);
3. a fixed random column space, U0;
4. a Stiefel basis;
5. the Grassmann step, coefficients solved;
6. and 7. a rank that grows from U0's first column, thresholds 0.25
   and 0.01;
8. the control: U* fixed, its coefficients trained.

And the chance level: 1000 random planes' distance from U*. Measured:
the loss trained on and held out; the distance from U* at each step;
the distance from the fit's plane at the end; the steps to 0.1% of the
fit's loss; the balance at the start and the end; |B'B - I|; the rank;
the numbers each way trains.

Part 2, five repetitions (each its own shared plane and 30 tasks, all
seeded), nine sets each: (1) tasks 1 to 20 trained, ten sharing; (2)
the ten that share; (3) the control, tasks 11 to 30, sharing nothing;
(4) the control, tasks 1 to 20 untrained; (5) tasks 1 to 20's true
updates; (6) their factors B alone; (7) the same B after a change of
gauge; (8) and (9) the two controls at the sharing set's size, ten:
tasks 11 to 20 trained, tasks 1 to 10 untrained. Measured: each direction's share, the top two's, the angles and
distance from the shared plane, the fewest directions that explain
0.9 (the paper's rule); per task, the losses and the distance from its
closest plane of rank 2. Written before the run: for H7 if the sharing
tasks' top directions lie near the shared plane and explain clearly
more than the controls'; against if the controls' are as strong.

## The run

Nothing is trained in advance: 40 runs of 400 steps, run by X_eTaL in
the page one way at a time after it is drawn (a few seconds each), and
by the command line with its checks (about 45 seconds). One Grassmann
step is worked in full, the gauge worked, and a rank-1 update in three
dimensions (a 3 by 3 layer, 12 examples, 60 steps) drawn turning.

Part 2's 150 trainings take about 12 seconds per repetition on the
command line, the five at once (`just train geometric-weight-updates`,
`train/train.sh`, into `data/tasks-s1.txt` to `tasks-s5.txt`, with
`data/shared-runs.txt` saying what made them); the page and the
command line read the records back and run the procedure on all 35
sets, the chance level, the worked example and the pictures (a few
seconds).

## The program

[`geometric-weight-updates.xtl`](geometric-weight-updates.xtl): the
settings; the layer (W0, the true update, the examples); the fit
(`Dls`, `fit`, `lossFit`); the loss, held-out loss, gradients and
solved coefficients (`u:l_oss`, `u:h_eld`, `u:g_rad`, `u:s_olved`,
from LoRA's words); the measure (`u:a_ngles`, `u:m_iss`); the ways'
starts and steps (`u:s_tart`, `u:s_tep`, `u:w_ider`, `u:a_dvance`); a
run (`u:t_rain`, `u:r_un`, `u:b_alance`) and a way's five
(`u:w_ay`); the steps to 0.1% and a way's summary (`u:r_eached`,
`u:s_ummary`); the numbers trained (`counts`); the chance level
(`u:c_hance`); the worked step (`u:w_orked`); the gauge (`u:g_auged`,
`u:p_air`); the picture in three dimensions (`toy`). Then the printed
sections and nine checks: the angles against Manifold's, the fit's
rank, three gradients against central differences, orthonormal
columns kept, no trained update under the fit's loss, the control's
plane, the gauge's same update.

[`shared-subspace.xtl`](shared-subspace.xtl), part 2: the settings;
the tasks (`u:s_hared`, `u:p_lane`, `u:t_arget`, `u:d_ata`); the loss,
gradient and training (`u:l_oss`, `u:g_rad`, `u:t_rain`, from LoRA's
words), the starts (`u:s_tart`, `u:u_ntrained`), the measure and the
fit (`u:a_ngles`, `u:m_iss`, `u:f_it`), a task's record (`u:r_ecord`,
`u:r_ecords`) up to `# -- end of the model`; then the records read
back (`u:r_ead`), the procedure (`u:p_rocedure`, `u:m_easure`), the
sets (`u:r_ow`, `u:s_tack`, `u:s_ets`), the summaries (`u:t_asks`,
`u:t_rained`, `u:a_ll`, `u:o_vers`), the chance level, the worked
example and the picture (`u:w_orked`, `u:p_icture`). Five checks:
every task within 0.01 of its closest plane of rank 2, two gradients
against central differences, the shares adding up to 1, and the
procedure on the updates unchanged by a change of gauge.

## How it works

The program composes X_eTaL-ML's LoRA (`l_oss`, `g_rads`,
`f_orward`), this repository's Manifold (`s_tiefelTangent`,
`s_tiefelRetract`, `g_rassmannTangent`, `g_rassmannStep`,
`g_rassmannProject`, `g_rassmannAngles`, `g_rassmannDistance`,
`g_rassmannOff`) and Kit (`s_ubspace`, `n_ormals`), and
X_eTaL-libraries' Matrix and Trig; every number the page shows is
printed by it. The page runs the same core in the browser and lays out
what it prints.

Part 2's page reads the records, runs the core of `shared-subspace.xtl`
and lays out what it prints, as part 1's does; its procedure is
written out in the program until X_eTaL-ML's Learn has it (GM15).

## Results

Means over the five starts for the losses; the fewest to the most for
the rest (401: not within 400 steps). The fit's loss is 0.031133, its
plane 0.0394 from U*; 1000 random planes lie 1.60 from U* on average.

| way | loss | held out | from U* | from the fit's plane | steps to 0.1% | balance, start to end | rank |
| --- | ---- | -------- | ------- | -------------------- | ------------- | --------------------- | ---- |
| free factors | 0.031133 | 0.04634 | 0.0394 | 3.1e-6 | 111 to 236 | 1.414 to 1.41-1.53 | 2 |
| free, gauge changed | 0.031133 | 0.04634 | 0.0392 to 0.0394 | 8.0e-4 | 118 to 277 | 4.008 to 3.96-4.10 | 2 |
| fixed random plane | 3.34 | 2.47 | 1.59 to 1.88 | 1.88 | over 400 | 1.414 to 0.99-1.19 | 2 |
| Stiefel basis | 0.031133 | 0.04634 | 0.0394 | 2.1e-6 | 143 to 210 | 1.414 to 3.056 | 2 |
| Grassmann step | 0.031133 | 0.04634 | 0.0394 | 3.4e-13 | 64 to 120 | 0.99-1.19 to 3.057 | 2 |
| grows, 0.25 | 0.031133 | 0.04634 | 0.0394 | 9.0e-16 | 17 to 30 | 0.28-0.74 to 3.057 | 2 |
| grows, 0.01 | 0.02853 | 0.04943 | 0.0310 | 7.1e-16 | 17 to 30 | 0.28-0.74 to 3.366 | 4 |
| control: U* fixed | 0.03225 | 0.04525 | 0 (2.7e-16) | 0.0394 | over 400 | 1.414 to 3.056 | 2 |

Free factors, the Stiefel basis and the Grassmann step reached the
same loss and the same plane, the fit's, within 8e-4 at 400 steps
(still closing for the slower ways); their factors differ: |B'B - I|
1.78 and 3.81 for the two free starts, 0 for the constrained ways, and
the balance kept near where each free start began. The two free
starts, the same update and plane at the start in two gauges, ended
at the same update within 8e-4, the gauge-changed one taking more
steps: the gauge changed the path, not the end. The Grassmann step,
which steps only the 12 numbers of the plane and solves the 16
coefficients, came within 0.1% of the fit's loss in 64 to 120 steps,
free factors in 111 to 277 and the Stiefel basis in 143 to 210 (the
ranges overlap); the rank that grows, from one column, in 17 to 30. The fixed random plane stayed at a loss of
3.34, about 100 times the fit's. With the threshold 0.25 the grown
rank stopped at 2; with 0.01 it went on to 4, the loss trained on
falling below the fit's and the held-out loss rising: the threshold
decided the rank. The control, which knew U*, had a higher loss on the
examples than the fit and a lower held-out loss.

Here the closest plane of rank 2 is unique, so reaching the fit's loss
requires reaching its plane: agreement on the plane is forced by the
problem, not found separately. What was measured is that each way did
reach it, how fast, and how different its factors are when it has.
Against what was written before the run, part 1 counts for H7, by a test that is weak here for that reason; the verdict, both parts together, is in `docs/experiments.md`.

Part 2, over the five repetitions (smallest to largest; measured):

| set | top two's share of the variance | distance from the shared plane | directions for 0.9 |
| --- | ------------------------------- | ------------------------------ | ------------------ |
| tasks 1 to 20 trained (10 share) | 0.628 to 0.713 | 0.307 to 0.625 | 5 |
| the 10 that share | 0.9992 to 0.9994 | 0.016 to 0.023 | 2 |
| control: 20 sharing nothing | 0.411 to 0.476 | 1.50 to 1.80 | 6 |
| control: 20 untrained | 0.402 to 0.473 | 1.53 to 1.87 | 6 to 7 |
| tasks 1 to 20's true updates | 0.627 to 0.712 | 0.301 to 0.625 | 5 |
| their factors B alone | 0.615 to 0.685 | 0.148 to 0.198 | 5 |
| B after a change of gauge | 0.660 to 0.725 | 0.091 to 0.686 | 4 to 5 |
| control at ten: tasks 11 to 20, sharing nothing | 0.464 to 0.558 | 1.16 to 1.83 | 5 to 6 |
| control at ten: tasks 1 to 10 untrained | 0.446 to 0.520 | 1.45 to 1.88 | 5 to 6 |

1000 random planes lie 1.60 from the shared plane on average, 0.70 at
the nearest. The ten that share give the shared plane and nearly all
the variance in two directions; the controls spread theirs over five
to seven and lie about as far from it as random planes, at twenty
updates (the mixed set's size) and at ten (the sharing set's). That counts for H7,
part 2, as written. Mixed with ten that share nothing, the top two
still lie nearer than chance and explain more than the controls' but
are pulled off the shared plane, by different amounts per repetition,
and agree with the true updates' to a few hundredths: training
reproduced what the examples hold (every task within 0.0046 of its
closest plane of rank 2, the updates within 7.1% of the true ones).
B alone lay nearer the shared plane than the updates in every
repetition, but a random change of gauge moved its distance (nearer
in one repetition, farther in four) while the updates' numbers stayed
the same to 1e-9: a result about the factors alone is partly about
their gauge. The sharing here is exact and built in: the procedure
can tell it from its absence; whether real adapters share is not
measured.

## Beyond this page

- A two-layer model, where the closest plane need not be unique, would
  test the claim where it could fail.
- Real adapters' scale alpha / r and their starts: X_eTaL-fine-tuning's.
- Part 2: how many sharing tasks among others the procedure needs;
  planes near one another rather than equal; the Grassmann mean of the
  tasks' planes (equal weights) against the procedure (weighted by
  size); real adapters, X_eTaL-fine-tuning's.

## Run it

```bash
just run geometric-weight-updates        # its sections and checks
just show geometric-weight-updates       # as a notebook
just train geometric-weight-updates      # part 2's offline runs (about 15 s)
just test-demo geometric-weight-updates  # CLI baselines, web tests, wasm build, browser check
just serve geometric-weight-updates      # the page on port 3285
```

## Summary

One rank-2 update was learned seven ways from the same starts. Free
factors, the Stiefel basis and the Grassmann step ended at the same
loss and the same plane with different factors; the ways differed in
speed (from 17 to 30 steps for the growing rank to 118 to 277 for the
gauge-changed free start, the ranges of the others overlapping); a
fixed random plane stayed far off;
the growing rank's threshold decided where it stopped. On this
problem the same plane is what the minimum loss requires, which the
page says.

Part 2 learned 30 tasks' updates, ten made to share a plane. The
procedure found that plane from the ten (0.016 to 0.023 from it, two
directions holding all but 0.0008 of the variance), not from the
controls, and less nearly from the ten mixed with ten that share
nothing; run on the factors alone, its answer moved with the gauge.

## Next

The newest pages read cold, and the verdicts on H5 to H7 gathered in
one place.

## Workarounds

- Principal angles are X_eTaL-libraries' Matrix's by GL12: written in
  the program (`u:a_ngles`, the arcsines of the singular values of
  (I - Q Q') Z, which also serve a column space of another rank) and
  in Manifold's `g_rassmannAngles` until it lands.
- The shared-subspace procedure (the stacked matrices centered on
  their mean, their top directions and each one's share) is
  X_eTaL-ML's Learn's by GM15: written in `shared-subspace.xtl`
  (`u:p_rocedure`, from Matrix's `s_vd` of C) until it lands.
