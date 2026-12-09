# Plato's Key: one rotation between two models' keys

Two models trained apart keep the same facts as different lists of
numbers. Plato's Key, a post of the Hazy Research group at Stanford
(2026-11-25), maps one model's lists onto the other's with a single
rotation and a scale, and reports that the recipient can then read
facts it had lost. Part 1: the map itself, fitted on constructed
keys whose answer is known, against the maps it could have been. Part
2: two small networks trained apart on the same 24 facts, one damaged,
its lost facts read again through the other's keys under each map and
control, for five seeds. It is built from the literate document
[`docs/platos-key.org`](../../docs/platos-key.org) (Plato's Key in
X_eTaL). Live at
[softwarewrighter.github.io/X_eTaL-manifolds/platos-key](https://softwarewrighter.github.io/X_eTaL-manifolds/platos-key/)
(part 1) and
[.../platos-key/?part=2](https://softwarewrighter.github.io/X_eTaL-manifolds/platos-key/?part=2)
(part 2).

## The question

If two models learned the same facts on their own, is what one keeps
for a fact just a turned copy of what the other keeps? Before asking
it of trained networks, part 1 asks what the map recovers where the
answer is known. Part 2 asks it of two trained networks: if one has
lost a fact, can the other's memory of it be handed over by a single
rotation, more often than by a map fitted on nonsense, across seeds,
and for facts whose answers the map did not see?

## Background

A model keeps a fact (a city's country, a person's employer) as a list
of numbers inside it, its key for that fact. A set of keys is a table
with one column per fact. The donor is the model whose keys are
mapped; the recipient reads them. Centering takes each row's mean
away; the Frobenius norm is the square root of the sum of the squares
of a whole table. A rotation or a reflection keeps every length and
angle (together, the orthogonal group); the one that carries one
centered cloud nearest onto another is the orthogonal Procrustes
solution, from the singular value decomposition (SVD) of the two
clouds' cross product.

Part 2: 24 facts, each a one-hot subject and one of 12 answers (each
answer belongs to two facts, i and i + 12). A network of two layers:
the first gives a fact's key (10 numbers in the donor, 12 in the
recipient), the second reads the answer out of it. Each trains 1,200
steps of plain gradient descent on the cross-entropy, rate 0.35,
weight decay 0.0001: the literate document's network and step. The
damage replaces the recipient's first-layer weights for the held-out
facts with random numbers, its second layer kept; a fact counts when
the recipient answered it right before the damage and wrong after. A
control is a run made so the effect cannot be there; a seed fixes
every random draw.

## The idea

If two key sets differ only by a turn, a mirror and a change of size,
a map with few numbers (one rotation, one scale) fitted on some facts
should carry every other fact over, and a map with many more numbers
(ridge regression, any linear map) should do no more. If they differ
by a stretch that is not a turn, the rotation cannot follow it. Keys
made by formula put each case on the table exactly. In part 2, a map
that only learned where each answer sits carries facts whose answers
it saw and nothing else: the second split holds out three whole
answers to tell those apart.

## What this is, and is not

Part 1: exact alignment on constructed keys. No model is trained; the
keys are made by formula and every figure says so. It compares four
maps on five constructed pairs, fitted on 18 facts and measured on 6
held out. It does not establish that trained models' keys are related
by a rotation: that is part 2, which trains the document's two small
networks for five seeds with the post's controls (offline, by
`train/train.sh`: the page reads the trained weights back, trains each
seed's first 20 steps again to check them, and measures everything in
the browser, one seed after another). Part 2 imitates the post's dark
memories by damage, and its networks are tiny, with featureless
subjects: it says nothing about language models.

## The intuition

Two maps of one city, drawn apart: one turned, at another size, maybe
drawn from the back of the paper. A turn, a flip and a change of size
found from a few landmarks carry every other landmark across. If one
drawer also squashed the city east to west, no turn undoes that; a
general stretch fitted from the landmarks does. The page draws the
three-dimensional keys turning: the recipient's, where each map sends
the donor's held-out keys, and the line from each to where it belongs.
Part 2: two people learn the same 24 capitals, each on a mental map of
their own; a capital one forgot can be read off the other's map if the
maps differ only by a turn and a size, but if the second person only
remembered which country a capital is in, landmarks from other
countries tell nothing about it.

## The mathematics

- X, Y: the donor's and recipient's centered keys over the fitted
  facts (one column per fact); mu_A, mu_B their means.
- Y X' = U S V' (the SVD); the rotation R = U V' (a rotation or a
  reflection, whichever fits: the Procrustes solution); the scale
  s = |Y|_F / |X|_F, recipient over donor, as the post writes it.
- A donor key z maps to mu_B + s R (z - mu_A): the affine map W z + b
  with W = s R, b = mu_B - W mu_A. Two compose as
  W_bc W_ab z + (W_bc b_ab + b_bc).
- The least-squares scale: s = trace(R' Y X') / |X|^2. Ridge:
  W = Y X' (X X' + lambda I)^-1, lambda = 1. No alignment: z itself.
- The error on the held-out facts: |mapped - recipient|_F over
  |recipient - mu_B|_F (0 exact, 1 as far as the mean).
- In k principal directions P_A, P_B (the top rows of each side's SVD):
  P_B s R P_A', R fitted between the projected keys.
- Worked in full on the page: centering a 2 by 4 table and its
  Frobenius norm (22.4722).
- Part 2, recovery: of the held-out facts that count, the share the
  damaged recipient answers right through the mapped donor key (hits
  over count; undefined when the count is 0). Ridge rescaled: ridge's
  W times |Y| / |W X|. No alignment: the donor's 10 numbers in the
  recipient's first 10 coordinates.
- The controls: random rotations (a random 12 by 10 matrix with
  orthonormal columns in place of R, same scale and means); shuffled
  pairs (the map fitted on wrongly paired facts); random keys (the
  recipient's mean plus random numbers of its spread); 5 draws each.
  The reference: the recipient's own undamaged key.
- Mutual k-nearest neighbors: for each fact, the share of its k nearest
  facts that the two networks' keys agree on, averaged; chance
  k / 23.
- Principal angles: each network's centered keys over all 24 facts
  span a subspace of the space of facts (one direction per hidden
  unit); with orthonormal bases Q_A, Q_B (the SVD cut to its rank) the
  cosines are the singular values of Q_A Q_B', and the Grassmann
  distance is the length of the list of angles.

## What is compared

The problem: mapping one model's keys for facts onto another's, a map
fitted on 18 facts and measured on 6 it was not fitted on. The choices,
on the same donor, split and error: Plato's Key (the Procrustes
rotation with the ratio of norms), the same rotation with the
least-squares scale, ridge (lambda 1), no alignment. Five recipients
made from one donor (24 facts in three dimensions, seed 21): a turn
and a scale of 2.5; the same with noise of spread 0.3; a mirror image;
a general linear map (stretches 2.5, 1, 0.3); the turn and scale of a
donor whose keys lie in a plane. In the plane: the closed-form
rotation of the document against the SVD fit, on a turned and a
mirrored recipient. Then the map in the top k of six directions, and
the chain A to B to C against A to C.

Part 2's problem: carrying a damaged network's lost facts back from
another network trained apart. The choices, on the same two networks,
damage, fitted facts and readout: Plato's Key, the least-squares
scale, ridge (plain and rescaled), no alignment, and the rotation in
the top k principal components (k from 1 to 10); against the
recipient's own key (the reference), random rotations, shuffled pairs
and random keys. Five seeds (seed 1 the document's run), two splits
each: six facts held out (the document's 19 to 24 for seed 1, drawn
for the others), and three whole answers held out (the six facts with
them). Beside recovery: mutual k-nearest neighbors and the principal
angles between the two networks' key spans, against random keys and
shuffled facts.

It bears on H4 (`docs/research-questions.md`), whose test is part 2.
Written before the run (`docs/platos-key-plan.md`): every map recovers
an exact turn and scale; the SVD fit finds the mirror image and the
closed form cannot; on the general linear map ridge recovers it and the
rotation cannot, the case against H4's mechanism; on the flat donor the
SVD cut to its numerical rank still maps the held-out facts. Part 2's
for and against are H4's, written before its run: for, if the
rotation's recovery stands above every control's by more than their
spread on held-out facts, and holds, possibly lower, with whole answers
held out; against, if it is within the controls' spread, or holds only
for facts whose answers were in the fit, or needs ridge while the
rotation fails, or the spans agree no more than random keys'.

## The run

Nothing is trained: each map is fitted once by formula (an SVD, a
linear solve) on the fitted facts and applied to the held-out ones.
Fixed seeds: 21 to 23 for the three-dimensional keys and noise, 31 to
33 for the six-dimensional pair.

Part 2: `just train platos-key` (`train/train.sh`) runs
[`platos-transfer.xtl`](platos-transfer.xtl) up to its model for
`--seed 1` to `5` (about 7 seconds each), writing both networks' starts,
damages, trained weights and losses to `data/transfer-seedS.txt` and
what made them to `data/runs.txt`. The command line replays every
record whole (about half a minute; seed 1's starts are checked to be
that run's own draws); the page trains each seed's first 20 steps
again. The controls' draws are seeded by `kt:u_niform` and
`kt:n_ormals` from the seed, split and draw.

## The program

[`platos-key.xtl`](platos-key.xtl): the document's helpers (matmul,
Frobenius norm, centering); the SVD cut to its rank (`u:r_ankCut`,
GL10) and the Procrustes rotation (`u:p_rocrustes`, GL11); the affine
form, its application and composition; the four maps (`u:k_ey`,
`u:k_eyLeastSquares`, `u:r_idge` written out for GM12, `u:n_one`) and
the error; centering worked; the plane (the closed form `u:f_it2`
against the SVD); the five cases (`u:c_ase`); the rank sweep
(`u:f_itSubspace`); the chain. Then the printed sections and the
checks.

[`platos-transfer.xtl`](platos-transfer.xtl): the preset; the facts;
the document's network (`u:k_eys`, `u:r_eadout`), its step with the
loss (`u:s_tep`) and training (`u:t_rain`); the record (`u:r_ecord!`)
up to the end of the model; then the records read back, the maps again
(with ridge rescaled), the splits (`u:p_robe`), a trial (`u:t_rial`:
the damage, every map and control, the rank sweep), mutual neighbors
(`u:m_utual`), the spans and their angles (`u:s_pan`, `u:a_ngles`), a
seed's row (`u:s_eedRow`), the gradient check and the page's replay
(`u:p_ageGap`); then the printed sections and checks.

## How it works

The program composes X_eTaL-libraries' Matrix (`mx:s_vd`,
`mx:s_olve`) with this repository's Kit for the seeded draws; every
key, map, mapped point and error the page shows is printed by it. The
page runs the same core in the browser and lays out what it prints.

## Results

Errors on the 6 held-out facts (rows: the recipients; columns: Plato's
Key, least-squares scale, ridge, no alignment):

| recipient | key | least-squares | ridge | none |
|---|---|---|---|---|
| a turn and a scale | 5e-16 | 5e-16 | 0.0231 | 1.374 |
| the same, with noise | 0.0715 | 0.0704 | 0.0668 | 1.387 |
| a mirror image | 4e-16 | 7e-16 | 0.0231 | 1.387 |
| a general linear map | 0.5228 | 0.4994 | 0.0351 | 1.282 |
| a rank-deficient donor | 4e-16 | 2e-16 | 0.0091 | 1.503 |

As written before the run: the rotation recovers an exact turn and
scale and the mirror image to rounding; with noise all three maps
land within 0.07 of each other; on the general linear map ridge's error
is 0.035 and the rotation's 0.52, the case the rotation cannot follow;
on the flat donor (singular values 390.95, 143.68, 4.9e-15) the cut
map is semi-orthogonal (|R'R - I| = 1.0) and exact on the held-out
facts, which lie in its plane; uncut, the map misses by as little
(3.0e-16) and differs from the cut one only off the plane (their W 2.5
apart, the scale times the direction the donor never spans). One
prediction was not observed: from the post, the least-squares scale
was to carry less over with noise; here it misses by 0.0704 against
the ratio of spreads' 0.0715, a small gap on one draw of the noise.
The scales themselves: the least-squares scale is 2.5535, the ratio of
spreads 2.5582, smaller as the post reports, but both above the true
2.5, so the smaller is the nearer. In the plane the closed form matches the SVD on the
turned recipient and cannot follow the mirrored one (probe error
1.409). In k of six directions the error falls from 0.6940 (k = 1) to
0.0194 (k = 6) as the kept share of spread rises from 0.68 to 1.0.
Composed and applied in turn agree to 3.3e-15; the chain's error
0.1118 against A to C's 0.1122, the two landing 0.001 apart.

Part 1 does not test H4: these are constructed keys. They are what
part 2's trained networks are read against.

Part 2, pooled over the five seeds (hits over the count; each seed's
hits in the table on the page). Six facts held out (count 26: 5, 5, 6,
5, 5):

| map or control | hits / count |
|---|---|
| Plato's Key | 21 / 26 = 0.808 |
| rotation, least-squares scale | 21 / 26 = 0.808 |
| ridge | 22 / 26 = 0.846 |
| ridge rescaled | 22 / 26 = 0.846 |
| no alignment | 0 / 26 |
| the recipient's own key (reference) | 26 / 26 |
| random rotations (control) | 2.0 / 26 = 0.077 |
| shuffled pairs (control) | 2.2 / 26 = 0.085 |
| random keys (control) | 1.6 / 26 = 0.062 |

Three whole answers held out (count 25: 5, 4, 6, 6, 4): every map
gives back 0 of 25; the controls 1.0, 1.4 and 1.6 (0.040, 0.056,
0.064); the rotation in the top k components 0 for every k and seed
but seed 4 at k = 10 (2). Plato's Key per seed with six facts held
out: 5, 4, 6, 2, 4; its residual on the held-out pairs 0.71, 0.87,
0.61, 1.10, 1.01 of the recipient's spread (a fact comes back when its
key lands nearer the right answer than any other, not on its place),
its rotation orthogonal to 5e-15, its scale 0.996 to 1.040. Both
networks answer all 24 facts in every seed; the damage leaves the
readout unchanged everywhere; the step's gradient agrees with central
differences to 3e-11; every record is the program's own training.

The keys as geometry, before any damage: mutual nearest neighbors with
k = 1 are 1.0 in every seed (every fact has the same nearest fact in
both networks), against 0 to 0.083 shuffled (chance 0.043); with
k = 5, 0.27 to 0.43 against 0.20 to 0.24 shuffled (chance 0.217). The
principal angles between the spans (10 cosines): 0.9999 down to 0.51
to 0.80 for the smallest; Grassmann distances 0.80, 1.23, 0.83, 0.88,
0.87 against 2.70 to 2.82 for random keys and 2.59 to 2.75 shuffled.
Added at the review, a control measured after the run: each answer
belongs to two facts, so agreement at k = 1 is what the answers alone
would give; and each network's span lies near the span of the answers
alone (the donor's 0.26 to 0.75 from it), nearer than the two networks
lie to each other. One fact is carried over in full on the page and in
the baseline (seed 1, fact 19: answer 10 through the map, 6 through
the damaged key, 10 true).

Against H4 as written before the run: with six facts held out the
rotation stands far above every control in every seed, and ridge
recovers about as much (one fact more over the five seeds), so the
relation is not shown to need more than a rotation; but with whole
answers held out no map recovers anything, which meets the condition
against: the map carries facts only when their answers were in the
fit. The spans agree well beyond random keys, but no more than the
answers' span explains. The verdict, stated at the demo's review
(`docs/experiments.md`, H4): against H4 as written, at this scale.
These networks'
subjects are one-hot and each answer has two facts, so a network
can only learn where each answer's facts go; that limit is named on
the page.

## Beyond this page

The post (Hazy Research, Plato's Key, 2026-11-25) and its prior work,
read at source in `docs/papers.md`: the platonic representation paper
(Huh, Cheung, Wang and Isola, 2024), centered kernel alignment
(Kornblith and others, 2019), the linear map between two languages'
word spaces (Mikolov, Le and Sutskever, 2013, the post's ridge
baseline), Procrustes as U V' between word spaces (Grave, Joulin and
Berthet, 2018). Open: whether trained networks' keys are a rotation of
each other (part 2, above), and the Grassmann measure of their shared
span (above). Read at source for part 2: the displacement-geometry
paper (Shang and others, 2026: one rotation, no scale, whitened; on
centered keys its measure and the post's agree, so part 2 keeps the
post's map), the structure-over-geometry paper (You and others, 2026:
neighbor sets agree across models far more than distances) and its
critique (Shi and others, 2026: the spanning-tree overlap mostly
repeats the one-nearest-neighbor overlap, so part 2 reports mutual
neighbors at several k and no tree). Next for part 2: subjects with
features, more facts per answer, wider networks, and a control that
keeps the answers but nothing else.

## Run it

```bash
just run platos-key           # the programs, their sections and checks
just train platos-key         # part 2's offline trainings, into data/
just show platos-key          # as a notebook
just test-demo platos-key     # CLI baseline, web tests, wasm build, browser check
just serve platos-key         # the page on port 3285
```

## Summary

On constructed keys the rotation from the SVD with the ratio of spreads
recovers an exact turn and scale, finds a mirror image the closed-form
rotation cannot, and maps a donor that spans only a plane, the SVD
cut to its rank or not: the cut decides only what a key off the plane
is sent to. On a stretch that is not a turn, ridge
recovers what the rotation misses. In fewer principal directions the
map loses what those directions held; chained maps land with the map
fitted directly. On two trained networks (part 2), the rotation
carries most damaged facts back when their answers were among the
fitted facts, far above the controls and with ridge about level, and
none when whole answers are held out; the two networks' keys agree as
geometry (nearest neighbors, spans) beyond random controls, about as
far as the answers alone make them. Against H4, at this scale.

## Next

H4's verdict and the record of both parts: `docs/experiments.md`, H4.
The cold readings of both pages: `docs/review.md`. Next for the
repository: topology and subspaces (PCA as descent on the Grassmann
manifold first).

## Workarounds

- The SVD cut to its numerical rank is X_eTaL-libraries' by GL10:
  written out as `u:r_ankCut` from `mx:s_vd`.
- Orthogonal Procrustes is X_eTaL-libraries' by GL11: written out as
  `u:p_rocrustes`, U V' from the cut SVD.
- Ridge regression is X_eTaL-ML's by GM12: written out as `u:r_idge`,
  the normal equations solved with `mx:s_olve`.
- The network and its step are X_eTaL-ML's by GM13 (Net trains by Adam
  and cannot yet give a hidden layer): the document's, written out.
- Mutual k-nearest neighbors from distances (GL1's workaround):
  written out as `u:m_utual`.
- The preset reader is GL9's: written out at the top of
  `platos-transfer.xtl`.
