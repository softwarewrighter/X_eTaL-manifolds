# The reviews

Each saga ends with its pages read cold. The first release's review
comes first; Saga 5's, of platos-key, follows it.

# The first release's review

Every live page was read cold: a reviewer was given only the rendered
page's text, none of its sources, and asked what a newcomer would
misread, what a number on the page contradicts, and what claims more
than was measured. This file is the record of what they found and
what became of each finding, so a later reader can tell what was
checked and what was left.

"fix" was a finding to address before the release; "minor" one to
address if cheap. Every finding below is fixed unless it says
otherwise. Findings on the glossary rows (`docs/glossary.md`) were
fixed there and are listed under the glossary.

## Manifold tour

1. fix: the turning view called a stopgap, though it is the shared
   one. Fixed: the sentence is gone.
2. fix: sphere-hello and the explorers described as to come. Fixed:
   the seven live pages are named as live.
3. fix: "the baseline (the next page)" trains something. Fixed: the
   order and what each page learns are said as they are.
4. fix: the baseline's 0.75 against 0.775 misdescribed. Fixed: lengths
   kept against dropped, one held-out point of 40, one seed.
5. fix: intrinsic against ambient dimension called curvature. Fixed:
   "can bend inside its room".
6. fix: "cannot be drawn to scale in any room". Fixed: "in our
   three-dimensional room".
7. fix: the torus's rings called the same row of the map. Fixed: two
   rows of the same length.
8. fix: the disk's 2.02 waved off by an idiom. Fixed: the disk is
   compared by its own ruler against paper, said plainly.
9. to 14. minor: "locally flat" defined (to first order, not
   curvature zero); the circle's 3D view explained; one precision
   figure throughout; overclaims softened ("many methods", "a common
   default"); "a set of its own" for a constraint; jargon (yaw and
   pitch, Mobius addition, gyrovector) glossed or dropped.

## Sphere hello

1. fix: 2 sin(arc / 2) computed by the page. Fixed: the program prints
   it.
2. fix: no calculation worked in full. Fixed: the chord of points 1
   and 2, differences, squares, sum and root, from printed values.
3. fix: "the arrows cancel" not measured. Fixed: the program prints
   the length of the last average arrow.
4. fix: the mean "is not unique". Fixed: "may not be unique".
5. to 9. minor: "about three tenths" for 1.31; the distance from the
   middle said as a comparison at table precision; the later pages
   named as live; atan2, the exponential and logarithmic maps, Frechet
   and Karcher glossed; the pair pick narrated from measured values.
10. minor: no picture beside the intuition. Fixed: the text points to
    the turning figure.

## Baseline: nearest neighbors

1. fix: "the lengths cost a little" from one point on one seed. Fixed:
   said as one point of 40 on one split; the promise of a spread over
   seeds is gone.
2. fix: "all of them here are measured". Fixed: the tree's layout is
   marked analytical.
3. fix: "1 for a pair twice or half as far". Fixed: 1 for twice as
   far, 0.5 for half as far.
4. fix: k named both the class count and the neighbors. Fixed: "the
   number of classes".
5. fix: the cousins sentence said the opposite of what is measured.
   Fixed: near on the page, far in the tree, on this layout.
6. fix: no calculation worked in full. Fixed: one held-out point's
   five nearest distances, their labels and the vote, printed by the
   program.
7. fix: the ringed-point legend contradicted. Fixed: those pictures
   have their own legend.
8. to 15. minor: the plane-to-five-dimensions sentence no longer
   compares two data sets as one control; the worst pair printed by
   the program; legends list only the colors that appear; jargon
   ("experiment schema", "the shell's") in plain words; neutral
   wording; Representation explorer part 2 named; the intuition points
   to the figures. Not changed: the expectations written before the
   run stay as they were written (vague ones included), since
   rewriting them now would be writing them after the run.

Left on the three introductions: two numbers are still computed in
the page's Rust from printed values, the Manifold tour's table ratios
and the Baseline's count of wrong guesses in its captions. Neither
was a finding; both are listed for the next pass.

## Representation explorer

1. fix: a page that is live called "metric-descent", to come. Fixed:
   the live pages named.
2. fix: three spaces from one start called "three starts". Fixed.
3. fix: the chord computed by the page. Fixed: the program prints
   `chordFromAngle`, and checks it.
4. fix: "all of them here are measured". Fixed: the wire sphere, the
   disk's rings and the two counting figures are marked analytical.
5. fix: the nearest-neighbor multiply count. Fixed: per coordinate.
6. fix: which start the baseline's layout beats. Fixed: the second
   (seed 32).
7. fix: verdict words ("best"). Fixed.
8. fix: process words on the page. Fixed: "the rule in the research
   questions, written before this work began".
9. fix: the spread's cause misstated. Fixed: one start of the disk
   stopped high, one was still falling.
10. fix: the one-point-of-40 clause. Fixed: the smallest difference
    one split can show, not told from chance.
11. to 22. minor: "nearly kept"; an unmeasured cause marked possible;
    "consistent with a local minimum"; "of the three spaces here";
    G, lr and atan2 named; narrations at table precision (four
    digits); the map's buttons narrated from cell counts the program
    prints (`mapDiffer`); the intuition points to the figures; H1
    stated before it is tested; the pre-run rule in short sentences;
    unit-sphere embeddings called background; the baseline page and
    the asks named plainly.

Found by the symbol lists, and fixed: z in the worked example was
defined only in a code aside; its formula is now on the worked line.

Left: two pieces of arithmetic stay in the page's Rust, the worst-pair
factor written as 1 + worst and the sphere's radius 1 / sqrt K in a
control's caption. Both restate a printed number in another form;
they are listed for the next pass.

## Optimization explorer

1. fix: the preset values of a misdescribed. Fixed: the eight values
   as they are.
2. fix: pairs said to share a condition number that do not. Fixed:
   only 1/9 and 1 (3 each; 9 against 11 steps).
3. fix: mHC and Dynamics explorer described as to come. Fixed.
4. fix: "ignored any linear rewriting". Fixed: both rewritings tried,
   and what the theory says of any invertible change.
5. fix: two loss curves said to lie on each other. Fixed: they end
   close together.
6. fix: predicted step counts never printed. Fixed: the program prints
   48.43 and 22.32 beside the measured 49 and 24.
7. fix: diag(a, 1) called the third ruler. Fixed.
8. to 18. minor: a metric as a ruler; the loss's curvature (its
   Hessian) kept apart from a space's; "counts 1/6 as heavily"; the
   diagonal's cost on clean data; an estimate marked as one; the rate
   sweep reported as an added check; 11 multiplies rounded to 12
   said; "singular" and Newton's direction glossed; the cluster
   figures labeled the inputs' space; the wide picture's caption; H3
   explained where it appears.
19. Added in review: a sentence true only for a below 1 is now
    conditional on a.
20. Found by the symbol lists, and fixed: lambda1 and lambda2 (the
    two largest eigenvalues of A), n (the number of training rows)
    and W (the weights) were used without being named.

## mHC explorer

1. fix: Dynamics explorer described as to come; "saga" on the page.
   Fixed.
2. fix: the mixing's cost at width four. Fixed: four times the layer.
3. fix: doubly stochastic mixing said to shrink differences always.
   Fixed: unless it is a permutation (second singular value 1).
4. fix: a gloss of a symbol not shown (A^-T). Fixed.
5. fix: the orthogonal rule said to keep the total. Fixed: it keeps
   the length.
6. fix: the two sum rules hard to parse. Fixed in plain words.
7. fix: the written-before comparator not named. Fixed, with the
   later comparison labeled as added.
8. fix: two stacks called the same network at the start. Fixed: the
   same loss and gradient; the read-out's starting weights stated.
9. to 16. minor: H2 stated in a sentence; the orthogonal loss against
   the plain residual's range; the accuracy by depth as measured; a
   reading marked as one, "at convergence" added; the entrywise
   exponential; a polytope's crease (not smooth); ask IDs out of the
   prose, Matrix introduced; "a caution worth measuring".

## Dynamics explorer

The findings were fixed: "neither player can gain by moving alone"
for the game's rest point; dh named as the difference step; the
fields named where the intuition's pond cases are drawn; the limits
said to be part 1's; what the curl and the loop sum decide said of the
field's paths, not of plain steps; "held steps" for the held flow; the
pages before and after named as live, with what each is; the choices
made after trial runs (the rate, the circle's points, the written
field) stated on the page as decided after the runs.

## The glossary

Fixed in `docs/glossary.md`: gradient field against general field;
the exponential map's formula with t named; the metric's example
(0.33 near the rim); the chord; a local minimum "not the lowest";
curvature's example (a triangle with three right angles); topology's
example and first demo; the preconditioner ("Adam does something
similar"); ambient ("lets it bend"); loop sum and two-player game.

## Checked and found sound

The readers checked, and found right: every figure carries a measured
or analytical mark (after the fixes above); null results are stated;
one name for one thing (no polytope or stratified set called a smooth
manifold); what was written before each run is kept apart from what
was decided after; the worked calculations match the printed values;
every footer has the copyright, license, pins and build.

## The libraries

Eight exports of this repository's libraries are called by no demo:
`s_phereArrow` (Manifold), `b_allTangent`, `b_allArrow`,
`b_allDistortion` (Manifold), `d_ifferences`, `n_egativity`,
`m_ixBack`, `b_lockBack` (Mixing). Each has a documented example the
gate runs; the first six are also used by their library's tests, and
the two backward steps by Mixing's own `d_epthBack`. They stay.

## What the release's checks now cover

- every page's symbols, each with the words that explain it
  (`web/symbols.txt`, checked by `scripts/browser-check.py`);
- every control listed, and walked by keyboard (Tab, Enter, the arrow
  keys on a turning view) and by touch (`scripts/browser-walk.py`);
- every program run twice and compared with its baseline
  (`scripts/replay.sh`, in `just gate --full`).

# Saga 5's review: platos-key

Step platos-review, 2026-12-08. Both parts were read cold, each by a
reviewer given only the rendered text (part 2 after all five seeds
had run), as in the first release's review. "fix" and "minor" as
above; every finding is fixed unless it says otherwise.

## Part 1: the map on constructed keys

1. fix: a glossary mark shown raw ("[held out|held-out]"): a mark in
   bold text is not rendered by the shell. Fixed, and a test now finds
   any mark in bold on either page.
2. fix: "that prediction did not hold" from a gap of 0.0704 against
   0.0715 on one draw of noise and six facts. Fixed: "not observed on
   this constructed case", with the gap's limits said. The
   least-squares scale itself, left open here, is printed since step
   platos-followup beside the ratio of spreads: 2.5535 against 2.5582
   with noise, smaller as the post reports, both above the true 2.5.
3. fix: ridge's small miss on exact cases unexplained. Fixed: its
   penalty, lambda = 1, shrinks the map; no alignment fits nothing.
4. fix: the flat donor "works once the SVD is cut", though the uncut
   map was not run. Fixed: "with the SVD cut to its rank, maps a donor
   that spans only a plane". The uncut map, left unmeasured
   here, is run since step platos-followup: it misses the held-out
   facts by as little, and differs from the cut one only off the plane
   (their W 2.5 apart); the page and summary say so.
5. fix: "semi-orthogonal" used of a square 3 by 3 matrix of rank 2,
   against its own glossary row. Fixed: orthogonal on the plane the
   donor spans, its factor of two columns semi-orthogonal; the
   glossary's example is now part 2's 12 by 10 rotation.
6. fix: H4 never stated on the page. Fixed: one sentence where the
   purpose is said (both parts).
7. fix: the transpose, the norm, trace, the inverse and orthonormal
   unexplained. Fixed: a notation paragraph opens the mathematics
   (both parts).
8. fix: "spread kept" a share of variance, compared by the prose with
   an error. Fixed: "share of variance kept", and the error is not
   expected to equal the share lost.
9. fix: one scale under three names. Fixed: "the ratio of spreads"
   throughout (part 1's sentences and the demo README).
10. fix: the SVD's glossary row said a symmetric matrix of positive
    values has the same SVD and eigendecomposition. Fixed: positive
    semidefinite.
11. fix: the figure marks' rule unclear (constructed points analytical
    in one figure, measured in another). Fixed: the page says a figure
    of constructed points alone is analytical, one of where a map
    lands them measured.
12. fix: "each missing by about the noise" not shown. Fixed: dropped.
13. fix: one row of the chain table absolute among relative ones.
    Fixed: marked "(absolute)".
14. to 25. minor: the precision of 0.694 against 0.6940 (fixed in
    step platos-followup: the sentence now uses the table's precision,
    as do the README and `docs/experiments.md`); "C half of B turned" (left); part 2 spoken of as to
    come, fixed; "a self-swap" against "the recipient's own key",
    fixed; different widths not covered here, now said; an error above
    1 explained; PCA expanded at first use; Kit's role said (its
    seeded draws); GL and GM explained; the e-notation explained in
    the hint; the orthogonal group's row is the shared one (left); the
    3D figures' labels run their numbers together in extracted text
    (left: the shared turning view's labels; asked of X_eTaL-ML as
    GM14).

## Part 2: memory carried between two trained networks

1. fix: "every fact has the same nearest fact in both networks" read
   as shared geometry, though each answer has two facts and any
   network that separates the answers puts a fact's partner nearest.
   Fixed on the page, in the README and in `docs/experiments.md`, and
   a control added, measured after the run and said so: the Grassmann
   distance from each network's span to the span of the answers alone
   (0.26 to 0.75 for the donor). The spans' agreement is about what
   the answers give; the verdict on H4 says so.
2. fix: "their spread", in the conditions written before the run, not
   defined. Fixed: the page and the verdict say the review reads it
   as the controls' range over the seeds, after the run.
3. fix: the seed's glossary example ("five facts damaged"). Fixed: six
   damaged, five counted, five recovered.
4. fix: no calculation worked in full. Fixed: one fact carried over in
   full, every number printed by the program (`u:w_orked`): the
   donor's key, its mean, centered, the scale, the turned key, the
   recipient's mean, the mapped key, the 12 scores, the answer picked.
5. fix: |Y|, mu_A, mu_B, lambda I, P_A and P_B and the layout of X and
   Y undefined. Fixed: the notation paragraph and the maps' paragraph.
6. fix: the controls' fractional hits read as facts. Fixed: "on
   average, over their 5 draws", in the sentence and the mathematics.
7. fix: "carries most damaged facts back" hid the spread over seeds.
   Fixed: the summary points to the per-seed columns, and the analysis
   lists Plato's Key seed by seed.
8. fix: the SVD's glossary row (as part 1, 10).
9. to 22. minor: the principal components' example (0.88 for 0.87,
   with the variances now shown), fixed; the control's and the
   angles' examples now say which split and seed, fixed; the
   semi-orthogonal example, fixed; "(n)" in the seed columns, now
   "(count n)"; "count" as verb and noun (left: "count" is defined
   where it is first used); the pooled cells' decimals (left: a whole
   number is written whole); the sweep's split, now in its heading;
   donor and recipient defined in the opening; "Plato's Key" for the
   post and the map (left: the tables name the map in full); H4,
   e-notation, now explained; the caution on spans spelled out; the
   steps of recovery reworded; with whole answers held out, the page
   now says every map gives back fewer than the controls' average.

## Checked and found sound, Saga 5

The readers checked, and found right: every pooled cell is the sum of
its seeds; the seed 1 grid matches its table; the sweep, the angles
and the worked centering match their sentences; the parameter counts;
what was written before each run is kept apart from what was found;
the limits (one-hot subjects, damage for dark memories, nothing about
language models) are said; no verdict word.
