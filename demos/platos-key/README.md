# Plato's Key: one rotation between two models' keys

Two models trained apart keep the same facts as different lists of
numbers. Plato's Key, a post of the Hazy Research group at Stanford
(2026-11-25), maps one model's lists onto the other's with a single
rotation and a scale, and reports that the recipient can then read
facts it had lost. Part 1, this page: the map itself, fitted on
constructed keys whose answer is known, against the maps it could
have been. It is built from the literate document
[`docs/platos-key.org`](../../docs/platos-key.org) (Plato's Key in
X_eTaL). Live at
[softwarewrighter.github.io/X_eTaL-manifolds/platos-key](https://softwarewrighter.github.io/X_eTaL-manifolds/platos-key/).

## The question

If two models learned the same facts on their own, is what one keeps
for a fact just a turned copy of what the other keeps? Before asking
it of trained networks, part 1 asks what the map recovers where the
answer is known.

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

## The idea

If two key sets differ only by a turn, a mirror and a change of size,
a map with few numbers (one rotation, one scale) fitted on some facts
should carry every other fact over, and a map with many more numbers
(ridge regression, any linear map) should do no more. If they differ
by a stretch that is not a turn, the rotation cannot follow it. Keys
made by formula put each case on the table exactly.

## What this is, and is not

Part 1: exact alignment on constructed keys. No model is trained; the
keys are made by formula and every figure says so. It compares four
maps on five constructed pairs, fitted on 18 facts and measured on 6
held out. It does not establish that trained models' keys are related
by a rotation: that is part 2 (to come), which trains the document's
two small networks for five seeds with the post's controls.

## The intuition

Two maps of one city, drawn apart: one turned, at another size, maybe
drawn from the back of the paper. A turn, a flip and a change of size
found from a few landmarks carry every other landmark across. If one
drawer also squashed the city east to west, no turn undoes that; a
general stretch fitted from the landmarks does. The page draws the
three-dimensional keys turning: the recipient's, where each map sends
the donor's held-out keys, and the line from each to where it belongs.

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

It bears on H4 (`docs/research-questions.md`), whose test is part 2.
Written before the run (`docs/platos-key-plan.md`): every map recovers
an exact turn and scale; the SVD fit finds the mirror image and the
closed form cannot; on the general linear map ridge recovers it and the
rotation cannot, the case against H4's mechanism; on the flat donor the
SVD cut to its numerical rank still maps the held-out facts.

## The run

Nothing is trained: each map is fitted once by formula (an SVD, a
linear solve) on the fitted facts and applied to the held-out ones.
Fixed seeds: 21 to 23 for the three-dimensional keys and noise, 31 to
33 for the six-dimensional pair.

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
facts, which lie in its plane. One prediction did not hold: from the
post, the least-squares scale was to carry less over with noise; here
it misses by 0.0704 against the ratio of norms' 0.0715. In the plane the closed form matches the SVD on the
turned recipient and cannot follow the mirrored one (probe error
1.409). In k of six directions the error falls from 0.694 (k = 1) to
0.0194 (k = 6) as the kept share of spread rises from 0.68 to 1.0.
Composed and applied in turn agree to 3.3e-15; the chain's error
0.1118 against A to C's 0.1122, the two landing 0.001 apart.

H4 is not tested here: these are constructed keys. They are what part
2's trained networks will be read against.

## Beyond this page

The post (Hazy Research, Plato's Key, 2026-11-25) and its prior work,
read at source in `docs/papers.md`: the platonic representation paper
(Huh, Cheung, Wang and Isola, 2024), centered kernel alignment
(Kornblith and others, 2019), the linear map between two languages'
word spaces (Mikolov, Le and Sutskever, 2013, the post's ridge
baseline), Procrustes as U V' between word spaces (Grave, Joulin and
Berthet, 2018). Open: whether trained networks' keys are a rotation of
each other (part 2), and the Grassmann measure of their shared span.

## Run it

```bash
just run platos-key           # the program, its sections and checks
just show platos-key          # as a notebook
just test-demo platos-key     # CLI baseline, web tests, wasm build, browser check
just serve platos-key         # the page on port 3285
```

## Summary

On constructed keys the rotation from the SVD with the ratio of norms
recovers an exact turn and scale, finds a mirror image the closed-form
rotation cannot, and still maps a donor that spans only a plane once
the SVD is cut to its rank. On a stretch that is not a turn, ridge
recovers what the rotation misses. In fewer principal directions the
map loses what those directions held; chained maps land with the map
fitted directly. Whether trained models' keys are in the first case or
the last is part 2's question.

## Next

Part 2 (to come): two networks trained on the same 24 facts, one
damaged, the facts read again through the other's keys under every map
and control, five seeds; H4's result, null or not. Live now:
representation-explorer and mhc-explorer.

## Workarounds

- The SVD cut to its numerical rank is X_eTaL-libraries' by GL10:
  written out as `u:r_ankCut` from `mx:s_vd`.
- Orthogonal Procrustes is X_eTaL-libraries' by GL11: written out as
  `u:p_rocrustes`, U V' from the cut SVD.
- Ridge regression is X_eTaL-ML's by GM12: written out as `u:r_idge`,
  the normal equations solved with `mx:s_olve`.
