# PCA as descent on the Grassmann manifold

Principal component analysis finds the few directions along which data
spreads most. Its answer is a plane, not a list of numbers, and the
set of all planes is a curved space of its own, the Grassmann
manifold. Part 1, the exact problem: the plane of the top two
principal directions of a known covariance, climbed to five ways from
the same starts at the same rate, the steps and their multiplies
counted. Part 2, from samples: the same plane learned from noisy
samples one at a time by four steps on the same samples. Live at
[softwarewrighter.github.io/X_eTaL-manifolds/grassmann-pca](https://softwarewrighter.github.io/X_eTaL-manifolds/grassmann-pca/)
(part 1) and
[.../grassmann-pca/?part=2](https://softwarewrighter.github.io/X_eTaL-manifolds/grassmann-pca/?part=2)
(part 2).

## The question

When what a model learns is a direction, or a plane of directions,
does it matter how a step moves it? Should a step be taken on the
plane itself, as a point of the space of planes, or on two arrows that
span it, mending them afterward? And does it matter which way of
stepping on the space of planes is used? And when each step sees only
one noisy sample (part 2), does the geometry help more or less?

## Background

A covariance A, a symmetric 6 by 6 table, sums up how data spreads;
its eigenvectors are the principal components, and the plane of the
two with the largest eigenvalues is the answer. A plane through the
origin is held by a 6 by 2 matrix Y with orthonormal columns; any
other orthonormal pair in the same plane is another Y for it. The set
of such planes is the Grassmann manifold Gr(6, 2), 8-dimensional; the
set of the pairs is the Stiefel manifold. The answer makes tr(Y'AY),
the spread within the plane, largest: 4 + 3 = 7 here. Two planes are
compared by their principal angles, the distance being the length of
the list of angles, which does not change when the arrows inside a
plane turn. The eigengap, how far the third eigenvalue is below the
second, decides how hard the climb is.

## The idea

A step on the arrows spends part of itself turning them inside their
own plane, which moves nothing, and nothing keeps them orthonormal
unless something mends them. A step on the plane keeps only the part
of the gradient that tilts it, the horizontal part, and moves along
the manifold. Edelman, Arias and Smith (1998) wrote down these steps;
Bendokat, Zimmermann and Absil's handbook (2023) gives the formulas
used here (both read at source, `docs/papers.md`). Edelman et al. also
report that a flat method mended by re-orthonormalizing converges
about as fast as one following the manifold, on their own example;
this demo measures the question on a covariance whose answer is known.

## What this is, and is not

It tests hypothesis H5 (`docs/research-questions.md`): when what is
learned is a subspace, a step that moves the subspace learns it in
fewer steps and more reliably than a flat step on the matrix, and
which step keeps it on the manifold matters little. It is part 1 of
two: the covariance known, the gradient exact. Part 2 learns the same
plane from samples. It is not a fast PCA: the program computes the
answer from the eigenvectors directly to measure each method against
it.

## The intuition

In three dimensions a plane through the origin is a sheet of glass
pinned at its center: tilting it toward the plane of most spread is
the climb; spinning it about its perpendicular changes the arrows on
it, not the sheet. A flat step pushes the two arrows uphill
separately; both lean toward the one direction of greatest spread,
grow and close up like scissors until the computer cannot tell them
apart, and the plane they span is lost to rounding. Mending them after
each step prevents that; stepping on the space of planes does not let
it start. The page shows the sheet tilting toward the answer in three
dimensions, turning.

## The mathematics

f(Y) = tr(Y'AY), its plain gradient G = 2AY, its Riemannian gradient
the horizontal part (I - Y Y') G. At the rate lr = 0.1:

1. the flat step: Y + lr G;
2. the flat step repaired: Y + lr G, then Gram-Schmidt;
3. the Riemannian step with the QR retraction: Y + D, D = lr (I - Y
   Y') G, then Gram-Schmidt;
4. the Riemannian step by the exponential map: with the thin SVD D =
   Q S V', Y V cos(S) V' + Q sin(S) V' (the handbook's equation 3.10);
5. conjugate gradient on the manifold (Edelman et al. section 3.3):
   an exact line search along the geodesic (golden section on the
   closed-form objective along it), the last direction carried by
   parallel transport (their equation 68), Polak-Ribiere's gamma, a
   restart every p(n - p) = 8 steps.

The measure: the principal angles from the cosines (the singular
values of Y'Z) and the sines (those of (I - Y Y') Z), each angle by
atan2; arrived means a distance under 1e-6. A flat step's plane is read
from an orthonormalized copy; when the smaller of its columns'
singular values falls under 1e-9 of the larger, the plane is counted
lost.

## What is compared

- The five methods above, from the same five random starts (seeds 1
  to 5), at the same rate, with a budget of 200 steps.
- Three eigengaps: eigenvalues 4, 3, then c times 1, 0.6, 0.4, 0.2
  with c = 2.7 (narrow), 2 (middle) or 1 (wide); the eigenvectors a
  seeded rotation (seed 41).
- The rate tried per method: the repaired flat step and the QR
  retraction again on the middle gap at 0.05, 0.2 and 0.4.
- The cost: the multiplies of one step of each method, counted from
  the code as written (analytical; Matrix's SVD counted at 3 Jacobi
  sweeps, an assumption), and to 1e-6 (the measured steps times it).
- The control: 1000 random planes (seeds 101 to 1100), the distance
  knowing nothing gives.
- Part 2: the samples x = Q diag(sqrt(lambda)) z of each seed (Kit's
  normals, seed 1000 + the seed), 1000 per run, the same for every
  method: the repaired flat step (Gram-Schmidt on Y + eta x x'Y),
  Oja's rule (Y + eta (I - Y Y') x x'Y: the Riemannian step with no
  retraction), the QR retraction and the exponential map of that step;
  rates 0.01 and 0.05; the three gaps; five seeds; the settled
  distance (the mean of the last 10 of 41 readings, the last 250
  samples).
- Written before the run: counts for H5, every step held to the
  manifold reaches the plane and the unrepaired flat step does not or
  takes clearly more steps, the exponential map and the QR retraction
  within the seeds' spread of each other; counts against, the repaired
  flat step reaching the plane in as few steps as the Riemannian ones.
  Part 2: for, the Riemannian step's settled distance below Oja's by
  more than the seeds' spread; against, Oja's rule as close.

## The run

Nothing is trained but the climbs: 75 of them of up to 200 steps. The
page runs one exponential-map step worked in full and the climb in
three dimensions first (a 3 by 3 covariance, eigenvalues 3, 2 and 1,
15 steps), then each gap's 25 climbs and the three more rates after
the page is drawn, a few seconds each in the browser. Part 2's 120
runs take about a minute and a half of one processor, so they are run
offline by `train/train.sh` (`just train grassmann-pca`), by the same
program cut after its model, into `data/stream-rK-gG.txt`
(`data/runs.txt` names the commits and the program); the page and the
command line read the records back, the command line redoes two runs
and checks they equal their records, and the page redoes any run on
request.

## The program

[`grassmann-pca.xtl`](grassmann-pca.xtl): the settings; the
covariance (`u:e_igen`, `u:c_ovariance`) and the answer; the
objective and gradient; the measure (`u:s_pread`, `u:m_iss`); the four
steps (`u:s_tep`); conjugate gradient (`u:a_long`, `u:l_ine`, `u:c_g`,
`u:r_unCg`); a run (`u:r_un`) and a gap's 25 (`u:g_apRuns`); the steps
to 1e-6 and to a lost plane (`u:r_eached`, `u:l_ostAt`) and a gap's
summary (`u:s_ummary`); the chance level (`u:c_hance`); the worked
step (`u:w_orked`); the plane in three dimensions (`planes`,
`u:c_orners`); the rate sweep (`u:r_ateRuns`, `u:r_ateSummary`);
the multiplies (`u:g_s`, `u:s_vdCost`, `u:c_ost`, `u:w_ork`). Then
the printed sections and six checks.

[`grassmann-stream.xtl`](grassmann-stream.xtl): the settings; the
samples (`u:s_amples`); the four stochastic steps (`u:s_tep`); a run
(`u:r_un`) and a record (`u:r_ecord`); the multiplies (`u:c_ost`), up
to the end of the model; then the records read back, the settled
distances and the summaries (`u:s_ummary`), the chance level; then the
printed sections and three checks.

## How it works

The program composes this repository's Manifold (the Grassmann words:
`g_rassmannTangent`, `g_rassmannStep`, `g_rassmannRetract`,
`g_rassmannTransport`, `g_rassmannAngles`, `g_rassmannDistance`,
`g_rassmannProject`) and Kit (`s_ubspace`, `n_ormals`) with
X_eTaL-libraries' Matrix (`mx:s_vd`); every distance, plane and count
the page shows is printed by it. The page runs the same core in the
browser and lays out what it prints.

## Results

Steps to 1e-6, the fewest to the most over the five starts (201: not
within the budget of 200):

| method | narrow gap | middle gap | wide gap |
|---|---|---|---|
| flat step, not repaired | over 200 (plane lost) | 83 to 113 | 40 to 53 |
| flat step, repaired | over 200 | 83 to 113 | 40 to 53 |
| Riemannian, QR retraction | 181 to over 200 | 51 to 70 | 24 to 32 |
| Riemannian, exponential map | 180 to over 200 | 51 to 70 | 24 to 32 |
| conjugate gradient | 15 to 19 | 12 to 14 | 9 to 11 |

- The unrepaired flat step's plane is the repaired one's until its
  columns close up: it was lost on all five starts of every gap, its
  |Y'Y - I| past 1e100; on the middle and wide gaps it came within
  1e-6 before that.
- At the same rate the repaired flat step took more steps than the
  Riemannian ones on every gap; the exponential map and the QR
  retraction differed by at most one step on any start. Every method
  held to the manifold ended with |Y'Y - I| under 5e-16.
- Conjugate gradient levels off around 1e-8 (wandering at times up
  toward 1e-6 after its first arrival), not at rounding: its line
  search compares values of f, which near the top change with the
  square of the distance, so past about 1e-8 they differ by rounding
  only (a reading of the curves; a slope-based search would not stop
  there).
- Random planes lie 1.4568 from the answer on average and 0.4705 at
  the nearest of 1000.
- The rate tried per method (middle gap, steps to 1e-6):

  | method | 0.05 | 0.1 | 0.2 | 0.4 |
  |---|---|---|---|---|
  | flat step, repaired | 138 to 188 | 83 to 113 | 55 to 75 | 41 to 56 |
  | Riemannian, QR retraction | 106 to 145 | 51 to 70 | 24 to 33 | over 200 |

  Each at its own rate on this grid, the QR retraction still took
  fewer steps (24 to 33 at 0.2) than the repaired flat step (41 to 56
  at 0.4); at 0.4 the QR retraction no longer arrives, as the
  repaired step's shorter move at the same rate (a reading of the
  algebra) would let it take larger rates. A grid of four rates on one
  gap, not a search.
- Multiplies per step (analytical): flat 96, repaired 156, QR
  retraction 204, exponential map 538, conjugate gradient 4,148. To
  1e-6 on the middle gap (measured steps times that): QR retraction
  10,404 to 14,280, repaired 12,948 to 17,628, exponential map 27,438
  to 37,660, conjugate gradient 49,776 to 58,072: the fewest steps are
  not the fewest multiplies.

Part 2, the settled distance, the mean of five seeds:

| method | rate 0.01: narrow | middle | wide | rate 0.05: narrow | middle | wide |
|---|---|---|---|---|---|---|
| flat step, repaired | 0.383 | 0.247 | 0.140 | 0.792 | 0.575 | 0.307 |
| Oja's rule | 0.417 | 0.264 | 0.149 | 1.010 | 0.796 | 0.427 |
| QR retraction | 0.416 | 0.264 | 0.149 | 1.005 | 0.747 | 0.410 |
| exponential map | 0.416 | 0.264 | 0.149 | 1.024 | 0.797 | 0.428 |

- On the same samples the repaired flat step settled nearer than the
  QR retraction on all 30 rate, gap and seed pairs, and the QR
  retraction nearer than Oja's rule on 29 of 30, but by at most 0.0021
  at rate 0.01 and 0.077 at 0.05, against a spread over seeds of at
  least 0.051 at 0.01 and 0.069 at 0.05 and up to 0.54: gap by gap,
  below that gap's smallest spread on every gap at both rates. Oja's columns drift
  from orthonormal by up to 0.056 at 0.01 and 0.46 at 0.05.
- Multiplies per sample: repaired 96, Oja 84, QR retraction 144,
  exponential map 478.
- Against what was written before the run: part 1 counts for H5 on
  the middle and wide gaps (on the narrow gap the fixed-rate
  Riemannian steps did not all arrive in 200 steps), the condition
  against not met; part 2 meets the condition against, Oja's rule as
  close as the Riemannian steps. The verdict, both parts together, is
  in `docs/experiments.md`: partly, for it on the exact gradient,
  against it under noise.

## Beyond this page

- A finer search of each method's rate, on every gap.
- Newton's method on the Grassmann manifold (Edelman et al. section
  4.8) is not run.
- Part 2 with a rate that falls as samples arrive, or matched by the
  length each method moves the plane per sample; mini-batches.

## Run it

```bash
just run grassmann-pca           # part 1, its sections and checks
just run grassmann-pca grassmann-stream.xtl   # part 2, from the records
just train grassmann-pca         # part 2's 120 offline runs, into data/
just show grassmann-pca          # as a notebook
just test-demo grassmann-pca     # CLI baseline, web tests, wasm build, browser check
just serve grassmann-pca         # the page on port 3285
```

## Summary

The plane of the top two principal directions was climbed to by five
methods on three eigengaps. Conjugate gradient on the manifold came
within 1e-6 in 9 to 19 steps everywhere; the two Riemannian steps did
the same work at the same pace as each other; the repaired flat step
took more steps at the same rate, and still more at its own rate on
a grid of four; the unrepaired flat step lost its plane every time;
conjugate gradient's few steps cost the most multiplies. From noisy
samples Oja's rule settled as close as the Riemannian steps, within
the spread over seeds; the repaired flat step settled nearest on
every pair, beyond the spread only at rate 0.05 on the wide gap. For H5 that is partly: putting the plane back on the manifold bought fewer steps on the exact gradient, and nothing measurable under noise at a fixed rate.

## Next

The next demo, topology-and-dimension (H6). The verdict on H5, both
parts read together, is in `docs/experiments.md`.

## Workarounds

- Principal angles are X_eTaL-libraries' Matrix's by GL12: written in
  Manifold's `g_rassmannAngles` until it lands.
