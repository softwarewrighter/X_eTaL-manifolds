# Plato's Key: the plan of Saga 5

Written at step platos-planning (2026-12-02). The saga makes the
user's literate experiment `docs/platos-key.org` a live demo of this
repository, `demos/platos-key`, after the Hazy Research post "Plato's
Key" (Cheng, Liu, Yau and Re, 2026-11-25). The post and the prior
work it links are read at source (`docs/papers.md`); the hypothesis
the demo tests, H4, is written in `docs/research-questions.md` before
any run of the demo.

## What is settled

- **The code to start from** is `docs/platos-key.org`, the user's
  corrected document. Tangled into one program it runs at this
  repository's pin (X_eTaL bcdd353, through X_eTaL-ML 39f9ebe) with
  `--seed 1`, passes `xetal lint`, and prints what the document says
  (the 2D scale 2.5, every alignment error 0, both networks at
  accuracy 1.0, the readout check 1, (count, hits) = (5, 5)), in 6
  seconds on the release build. No pin move is needed. The code of
  the Gemini transcript the document began from is not used.
- **The scale** is the recipient's spread over the donor's, |Z~_B| /
  |Z~_A| (Frobenius norms of the centered keys), in the post as in
  the document.
- **The networks** are the document's own two-layer network and its
  training step (plain gradient descent with weight decay: the
  user's choice, 2026-12-02), not X_eTaL-ML's Net, which trains by
  Adam and cannot yet return a hidden layer (ask GM13); NN's words
  are used where they fit, and the page names the workaround.
- **The scale of part 2** is the document's (the user's choice,
  2026-12-02): 24 facts with one-hot subjects and 12 answers, hidden
  widths 10 and 12, 18 facts to fit the map and 6 to damage, 1200
  epochs at rate 0.35 and weight decay 0.0001; run for five seeds
  (`--seed 1` to `5`, so seed 1 is the document's own run), plus a
  split that holds out whole answers. Recovery then comes in steps
  of one fact in six, which the page says.
- **Training is offline** (plan G10): `train/train.sh` runs the
  program for each seed and writes `data/`; the page replays the
  records, and the CLI baselines replay every record whole, as
  dynamics-explorer's part 2 does.
- **The page links `docs/platos-key.org`** as the literate document
  the demo is built from (on GitHub, which renders Org), from its
  first live version.

## Where each function goes (rule 3)

| What | Where | At the pin | Ask, and the workaround meanwhile |
| ---- | ----- | ---------- | --------------------------------- |
| the SVD | X_eTaL-libraries, Matrix | `mx:s_vd` (one-sided Jacobi, largest first, zero rows for zero singular values) | GL10, the SVD cut to the numerical rank: the count above a tolerance and `t_ake`, written in the program. The document's own Jacobi SVD is replaced by `mx:s_vd` |
| centering, the Frobenius norm, the affine map and its composition | the program | built-in words | none: each is one line |
| orthogonal Procrustes | X_eTaL-libraries, Matrix | no | GL11 (with GL3's polar factor it is one line): U V' from `mx:s_vd`, written in the program |
| ridge regression | X_eTaL-ML, Learn | no | GM12: the normal equations by `mx:s_olve`, written in the program |
| the PCA basis | Matrix | `mx:s_vd`, `mx:t_runcate` | GL10 again; Learn's `ml:p_ca` (power iteration) is not used, to keep one SVD throughout |
| the two-layer network, its keys and its step | X_eTaL-ML, Net and NN | NN's `d_ense`, `s_oftmax`, `c_rossEntropy`, `a_ccuracy` | GM13; the document's `u:k_eys`, `u:r_eadout`, `u:t_rainStep` |
| mutual k-nearest neighbors (the platonic representation paper's measure) | X_eTaL-ML, Learn | `ml:k_nn` classifies, it does not return neighbor sets | written in the program from pairwise distances (GL1's workaround), and asked with GL1 if a second demo needs it |

Nothing here is particular to manifolds in the sense of rule 3a: a
repository with no interest in manifolds would want each of these.
The orthogonal group the rotation lives in is the geometric
content, and it is taught on the page, not made a library here.

## The demo: demos/platos-key

Track representation, hypothesis H4. Two parts, one page each, on the
shared teaching shell with the twelve frames.

### Part 1, exact alignment (step platos-alignment)

The fitting itself, on constructed keys with known answers, from the
document's blocks 2 to 5:

- centering and the Frobenius norm, one calculation worked in full;
- the 2D rotation in closed form against the SVD fit, on the
  document's four points (scale 2.5, a quarter turn);
- the comparison (rule 4) on constructed recipients that are, in
  turn: a rotation and a scale of the donor (every map recovers it);
  the same with noise (the rotation and ridge close, the least-squares
  scale lower, as the post reports for real models); a reflection
  (the SVD fit finds it, the 2D closed form, which excludes
  reflections, does not); a general linear map that is not a rotation
  (ridge recovers it, the rotation cannot: the case against H4's
  mechanism, shown before part 2 measures which case two trained
  networks are in); and a rank-deficient donor (the reference SVD
  refuses it, the SVD cut to the rank does not);
- the PCA subspace fit swept in rank k, the recipient's other
  components set to its training mean;
- the affine composition and chaining A to B to C against A to C,
  with differing intermediate means;
- pictures: the donor's and recipient's points before and after the
  map, turning (G13) where three-dimensional, the map's residual by
  rank, the chain beside the direct map; every picture marked
  measured or analytical.

### Part 2, memory transfer (step platos-transfer)

The document's experiment with H4's comparison and controls:

- two networks trained on the 24 facts; their keys; the fit on 18;
- the recipient damaged on the other 6 as the document does it; its
  readout checked unchanged;
- recovery through the donor's keys under each map (rotation and
  scale; ridge, plain and rescaled; the rotation with a least-squares
  scale; the rotation in the top k components; no alignment) and each
  control (the self-swap reference; random rotations; shuffled pairs;
  random keys), per fact and as hits over count, for five seeds;
- the split that holds out whole answers, and what H4 says of it;
- mutual k-nearest neighbors between the two networks' keys, beside
  the recovery (alignment as geometry, beside alignment by function);
- pictures: a fact-by-map grid of recovered and missed facts per seed,
  recovery against rank, the keys of both networks in a common view
  after the map; the null results stated (rule 5).

Before this step: the displacement-geometry and
structure-over-geometry papers are read at source (`docs/papers.md`,
"Candidates for Sagas 4 and 5"). Added to H4 2026-12-02 (the user):
the Grassmann measure, principal angles between the two networks' key
spans over all 24 facts, for each seed and each control, shown beside
recovery and mutual k-nearest neighbors (a picture: the cosines of
each pair against the random-key control's).

### Review (step platos-review)

The page read cold, `docs/experiments.md`'s H4 section with the
verdict, the asks ledger, and the next saga (Saga 4,
topology-and-subspaces) planned with the user.

## What is not done here

Real models' activations, the post's 8,800 facts and 20 model pairs,
the post's dark memories as it defines them (facts a model holds but
does not say, found by three probes), and an accelerated backend:
the toy imitates a dark memory by damage, and says so. Those belong to
a repository of their own, with X_eTaL-gpu, if this demo earns it.
