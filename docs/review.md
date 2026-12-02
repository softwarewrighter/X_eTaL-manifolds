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
