# Papers

The catalog (plan G12): every paper `docs/research.txt` names or
leans on, and the standard sources the first four explorers need.
No paper is tracked in this repository (the user, 2026-11-06): each
row keeps the link and the notes made from reading it. Nothing is
built on a paper known only through the research text; a row says how
the paper was read: **at source** (the full text, from the publisher
or arXiv), **abstract** (the abstract and whatever front matter was
open), or **not found**.

Read 2026-11-07 (step research-foundation), each on the web that day
by an agent given the research's description and told to report
where it was wrong; nothing here is from memory. Where the research's
account differs from the paper, the correction is in the row and
collected at the end. Today's date matters: several of these are from
2026 and may still change (a camera-ready differing from an arXiv
version is noted where seen).

Columns: the paper; the claim `docs/research.txt` makes of it and
whether it held when read; the setting and assumptions; the notes;
what this repository plans to build from it.

## Hyper-connections and mHC (track: constraints)

### Hyper-Connections

- Defa Zhu, Hongzhi Huang, Zihao Huang, Yutao Zeng, Yunyao Mao, Banggu
  Wu, Qiyang Min, Xun Zhou (ByteDance Seed). arXiv 2409.19606 (v1 29
  Sep 2024, v3 18 Mar 2025); ICLR 2025.
  <https://arxiv.org/abs/2409.19606>. Read at source (the main text
  and appendices through K).
- The research: several residual streams with learned mixing, which
  mHC constrains. **Holds.** The hidden vector is copied n times (the
  "hyper hidden matrix"); an (n + 1) by (n + 1) learned matrix per
  layer holds the write-back weights, the read weights and the n by n
  stream mixing; mHC's own abstract describes itself as a constrained
  HC.
- Setting: no constraint on the mixing at all (static, SHC, or
  input-dependent through a small tanh term, DHC), initialized so the
  network equals Pre-Norm. OLMo 1B and 7B and an MoE, 500B tokens
  each; ViT and DiT for vision.
- Notes: the motivation is the Pre-Norm/Post-Norm seesaw between
  gradient vanishing and representation collapse; collapse is measured
  as the cosine similarity of adjacent layers' inputs (gradient
  vanishing is not measured). OLMo-1B loss 2.811 to 2.781 (DHC, n =
  4); n = 1 is worse than the baseline; 7B loss 2.581 to 2.559; memory
  +26 to 28 percent for dense DHC at n = 4. No limitations section.
- Here: the "free" mixing of H2 (mhc-explorer), the control against
  mHC; its n = 1 result is why the experiment keeps n = 4.

### mHC: Manifold-Constrained Hyper-Connections

- Zhenda Xie, Yixuan Wei, Huanqi Cao, Chenggang Zhao, Chengqi Deng,
  Jiashi Li, Damai Dai, Huazuo Gao, Jiang Chang, Kuai Yu, Liang Zhao,
  Shangyan Zhou, Zhean Xu, Zhengyan Zhang, Wangding Zeng, Shengding
  Hu, Yuqing Wang, Jingyang Yuan, Lean Wang, Wenfeng Liang
  (DeepSeek-AI; the ICML listing differs in one name). arXiv
  2512.24880 (v1 31 Dec 2025, v2 5 Jan 2026); ICML 2026 (poster).
  <https://arxiv.org/abs/2512.24880>. Read at source.
- The research: the mixing matrices constrained to be doubly
  stochastic (the Birkhoff polytope) by a Sinkhorn projection;
  stability of signal and gradient through depth. **Holds, with one
  nuance:** the Sinkhorn-Knopp projection is stopped at 20 iterations,
  so the constraint is approximate; the paper's own measured composite
  gain is about 1.6, not 1.
- Setting: n = 4 streams; x_{l+1} = H_res x_l + H_post^T F(H_pre x_l);
  only H_res (n by n) is constrained (nonnegative, rows and columns
  summing to 1); H_pre = sigmoid in (0, 1)^n and H_post = 2 sigmoid in
  (0, 2)^n are not stochastic; each is a static bias plus a dynamic
  projection of the normalized stream, gated by a scalar starting at
  0.01. MoE models of 3B, 9B, 27B on 39B, 105B, 262B tokens.
- Notes: unrolling HC gives a product of unconstrained H_res; the
  "Amax gain" (largest absolute row sum forward, column sum backward)
  of the composite reaches about 3000 in the 27B HC model against about
  1.6 for mHC; HC shows a loss surge near step 12k, mHC does not.
  Sinkhorn as used: exp of the logits, then alternate row and column
  normalization, 20 sweeps. Stated theory: a doubly stochastic matrix
  has spectral norm at most 1; products of doubly stochastic matrices
  are doubly stochastic; the polytope is the convex hull of the
  permutations. 27B: BBH 43.8 / 48.9 / 51.0 (baseline / HC / mHC),
  MMLU 59.0 / 63.0 / 63.4, loss 0.021 below the baseline; mHC beats HC
  on every benchmark but MATH; 6.7 percent time overhead at n = 4.
  No limitations section.
- Here: H2's doubly stochastic mixing, the gain measure, the Sinkhorn
  sweep count as a control and the row and column sum errors measured
  (mhc-explorer, steps mhc-matrices and mhc-depth). The glossary calls
  the set a polytope, as the paper's own footnote allows.

### KromHC: Manifold-Constrained Hyper-Connections with Kronecker-Product Residual Matrices

- Wuyang Zhou, Yuxuan Gu, Giorgos Iacovides, Danilo Mandic (Imperial
  College London). arXiv 2601.21579 (v1 29 Jan 2026, v2 1 Jun 2026);
  ICML 2026 (poster); code <https://github.com/wz1119/KromHC>.
  <https://arxiv.org/abs/2601.21579>. Read at source.
- The research: Kronecker products of smaller doubly stochastic
  matrices cut parameters while keeping the constraint exact.
  **Holds.**
- Setting: the n by C stream reshaped to a tensor with n = product of
  i_k; H_res = U^K kron ... kron U^1, each factor an i_k by i_k doubly
  stochastic matrix written as a softmax-weighted convex combination
  of its i_k! permutations (Birkhoff-von Neumann), so exact; the
  Kronecker product of doubly stochastic matrices is doubly stochastic
  (their Theorem 4.2). Parameters O(n^2 C) against mHC's O(n^3 C).
  Models of 60M and 186M parameters on FineWeb-Edu, single runs.
- Notes: their critique of mHC: 20 sweeps are inexact, the column-sum
  error of a 24-layer product about 0.05 against zero for KromHC. At
  12 blocks: loss 2.971 (residual), 2.964 (mHC), 2.972 (mHC-lite),
  2.966 (KromHC) with added parameters 1844K, 2433K, 959K: "on par"
  with half the parameters. Limitation stated: n with a large prime
  factor.
- Here: the exact alternative to Sinkhorn for H2 (a convex combination
  of permutations, which Mixing can write for n = 3 or 4 directly) and
  the measure of Sinkhorn's inexactness; constraint-lab (Saga 3) for
  the Kronecker form itself.

### The Birkhoff Geometry of Manifold-Constrained Hyper-Connections: Two Channels, Vertex Viscosity, and Sinkhorn as a Retraction

- Xiaoyu Li (UNSW), Zhizhou Sha (UT Austin), Chiwun Yang (City
  University of Hong Kong). arXiv 2610.06653 (5 Oct 2026); no venue.
  <https://arxiv.org/abs/2610.06653>. Read at source (the HTML ends in
  Appendix F).
- The research: "mean/difference channels, contraction, and Sinkhorn
  geometry; information retention". **Partly.** The channels, the
  contraction and Sinkhorn as a retraction are the paper; "information
  retention" is not a quantity in it (no entropy or mutual
  information): the notion is a fading-memory horizon, tau = 1 / (1 -
  sigma_2) layers, for the difference channel, the mean channel being
  kept exactly.
- Setting: theory only, no model trained (n = 4, a laptop). The
  stream split into its mean across streams and the differences
  (x = 1 xbar^T + x_perp).
- Notes: Theorem 3.1, on the mean channel mHC is an ordinary residual
  network with gain exactly 1 for every doubly stochastic mixer.
  Theorem 3.2, the second singular value of a mixer is at most 1 - n
  times its smallest entry, so composites contract the differences
  toward the uniform average. Proposition 3.4, among nonnegative
  mixers only permutations avoid the collapse. Lemma 4.1 to Theorem
  4.3: Sinkhorn of exp of the logits is a global chart; the logit
  gradient is the Fisher-Rao gradient; the straight-through update is
  a Fisher-Rao (entropic mirror) flow and its step is Sinkhorn as a
  retraction. Vertex viscosity: logit gradient flow approaches or
  escapes a permutation at rate 1/t, mirror flow exponentially.
  Proposition 6.1: Sinkhorn's local convergence factor is sigma_2^2,
  about 1.5 sweeps per unit of horizon (error 1e-3 at horizon 5 needs
  13 sweeps). Section 7: isometric mean-preserving mixers keep the
  differences at the price of negative entries, "an empirical question
  if worth its cost". Limitations: no training; constants not sharp.
  Carries an AI-use statement.
- Here: H2's two-channel measure (the mean kept, the differences
  shrunk) and the sweeps-against-horizon table (mhc-explorer, step
  mhc-matrices); what counts against H2 (the collapse of the
  differences) is taken from its Proposition 3.4.

### xHC: Expanded Hyper-Connections

- Xiangdong Zhang, Xiaohan Qin, Sunan Zou, Tuo Dai, Xiaoming Shi,
  Huaijin Wu, Yebin Yang, Zhuo Xia, Shaofeng Zhang, Lin Yao, Yuliang
  Liu, Yu Cheng, Junchi Yan (SJTU and others; the NeurIPS listing
  differs). arXiv 2607.14530 (16 Jul 2026); NeurIPS 2026 (poster; the
  camera-ready adds a 69B result the arXiv version lacks).
  <https://arxiv.org/abs/2607.14530>. Read at source.
- The research: expanded residual streams and sparse updates.
  **Holds.**
- Setting: N = 16 streams, k = 4 written per sublayer (2 fixed, 2
  chosen by a router), every stream read; the residual map keeps mHC's
  20 Sinkhorn sweeps; the write-back enriched by three causal
  depthwise convolutions, orthogonalized (not on attention, which was
  unstable). MoE models of 18B and 28B total parameters.
- Notes: cost O(k^3 C) against O(N^3 C). 18B: 40.6 / 44.8 / 48.8
  (vanilla / mHC / xHC) at +4.1 percent FLOPs. 10B ablations (val
  loss): vanilla 2.029, mHC N = 4 2.004, N = 16 1.998, xHC 1.983.
  Their mHC reimplementation costs about 15 percent wall-clock, not
  DeepSeek's 6.7.
- Here: constraint-lab (Saga 3), stream count against cost; not in
  Saga 1.

### Manifold-Constrained Hyper-Connections for Parameter-Efficient Finetuning

- Valentijn Oldenburg, Floris de Kam, Bente Zuijdam, Lieve Eberson,
  Nicky van Zutphen, Stef de Wildt, Ivo Verhoeven, Cees Snoek
  (University of Amsterdam). arXiv 2607.18130 (v1 20 Jul 2026, v2 7
  Oct 2026); NeurIPS 2026 AXIOM workshop (a workshop paper, not the
  main track); code <https://github.com/valentijn7/mHC_PEFT>.
  <https://arxiv.org/abs/2607.18130>. Read at source.
- The research: residual routing for fine-tuning with LoRA; mHC alone
  does not consistently beat LoRA. **Holds:** "As a standalone PEFT
  method, mHC does not consistently outperform LoRA."
- Setting: frozen OLMo-2 1B and 7B, every sublayer wrapped; Tulu-3 SFT
  mixture, 20k steps; LoRA, VeRA, (IA)^3 and prompt tuning as
  baselines; no full fine-tuning baseline.
- Notes: 1B test loss: frozen 2.00, static Sinkhorn mHC with 772
  parameters 1.79, LoRA r = 8 1.28, mHC n = 16 plus LoRA 1.21. The
  key finding: an identity mixing beat a learned one at every stream
  count (n = 16: 1.27 against 1.32). At 7B the combination gains 0.001
  over LoRA alone. The last layer's Sinkhorn mixing collapses to the
  uniform average. Limitations stated: one model family, one mixture,
  few seeds.
- Here: geometric-weight-updates (Saga 4, with X_eTaL-fine-tuning);
  its identity-beats-learned finding is a null result H2's page cites
  as a caution.

## Geometry of representations and dynamics (tracks: representation, dynamics, adaptive)

### Neural Feature Geometry Evolves as Discrete Ricci Flow

- Moritz Hehl, Max von Renesse, Melanie Weber. arXiv 2509.22362 (26
  Sep 2025); ICML 2026 (poster); code
  <https://github.com/Weber-GeoML/Ricci-Flow_Feature-Geometry>.
  <https://arxiv.org/abs/2509.22362>. Read at source (the main text
  and part of the appendix), and its code's `ricci_curvatures.py` and
  `ricci_coefficients.py` (2026-12-10, for the exact forms: the
  augmented Forman curvature 4 - deg u - deg v + 3 t on the union of
  the k-nearest-neighbor relations, unweighted; a vertex's curvature
  the mean of its edges'; eta the mean change of hop distance to the
  layer's neighbors; Pearson over the layers; k = 5 percent of the
  points, App. A.5.1).
- The research: feature geometry through the layers resembles discrete
  Ricci flow; graph-geometry changes relate to class separability.
  **Holds.** The test is a per-vertex correlation between the change
  of neighborhood distances across a layer and the neighborhood's
  Ollivier-Ricci curvature, negative meaning Ricci-flow-like; negative
  on every real data set (MNIST 1 vs 7: -0.58, 88.7 percent of
  vertices; CIFAR cars vs planes: -0.76). Class separability
  corresponds to community structure (modularity up, normalized cut
  down).
- Setting: binary classification by feedforward ReLU networks; the
  data manifold approximated by k-NN graphs on each layer's features;
  Ollivier-Ricci (a linear-time approximation) and Forman curvature;
  the authors say there is no canonical discrete Ricci flow on graphs.
  Over 20,000 networks, 50 seeds, widths 15 to 50, depths 7 to 15.
- Notes: the local coefficient is near 0 at initialization and
  negative after training (a global coefficient from earlier work is
  negative already at initialization, which they attribute to degree
  correlation). An early-stopping heuristic from the coefficient's
  reversal is motivated, not benchmarked. Theorems: a random Gaussian
  layer preserves the k-NN graph with high probability; ReLU can
  rewire it. Limitations: small data, feedforward only.
- Here: Saga 4 (topology-and-dimension part 2): the local coefficient
  with augmented Forman curvature on a ReLU network of six layers of
  eight units, beside the same network untrained and on shuffled
  labels; at that scale it is as negative untrained as trained
  (`docs/experiments.md`, H6 part 2), unlike the paper's near-0 at
  initialization. Not in Saga 1.

### Geometric Neural Ordinary Differential Equations: From Manifolds to Lie Groups

- Yannik P. Wotte, Federico Califano, Stefano Stramigioli (Twente).
  Entropy 27(8):878, 19 Aug 2025; DOI 10.3390/e27080878; PMC12385718.
  <https://doi.org/10.3390/e27080878>. Read at source.
- The research: a framework for neural ODEs on manifolds and Lie
  groups, intrinsic and extrinsic. **Holds**, but note: the paper has
  no experiments and no numbers; it is a unified derivation that
  "doubles as a tutorial", and most of the Lie-group content
  reorganizes prior work (its Table 1 marks what is new).
- Setting: a neural ODE on a smooth manifold (charts, a Riemannian
  metric for gradients) or a matrix Lie group; the adjoint method,
  optimize-then-discretize only.
- Notes: extrinsic (embed the manifold, a tangent vector field)
  against intrinsic (charts, or the Lie algebra); the adjoint with a
  running cost by an augmented state (new); the adjoint on a matrix
  Lie group in Hamiltonian form, left-trivialized, with a co-state in
  the dual Lie algebra, for which no off-the-shelf integrator exists.
  Limitations: chart validity, stiff adjoints, implementation left to
  future work.
- Here: the words for dynamics-explorer's two settings (a flow in the
  room against one held to the sphere by Manifold's tangent step:
  the extrinsic formulation); nothing numerical is reproduced.

### ODE-based learning on manifold and its expressive power

- Hirotada Honda (Toyo University). Advances in Continuous and
  Discrete Models 2026:25, 29 Jan 2026; DOI
  10.1186/s13662-026-04057-4; open access; no arXiv version.
  <https://link.springer.com/article/10.1186/s13662-026-04057-4>.
  Read at source.
- The research: which smooth transformations flows on manifolds
  represent, and when they are learnable. **Holds, narrower than it
  sounds:** the paper poses both questions but answers the
  "unrestricted" one (a flow on a larger space: a principal bundle
  with a compact structure group and a trivial homotopy set, or any
  closed manifold after embedding in one more dimension) and leaves
  flows on the same closed manifold open. No experiments.
- Setting: time-dependent C^r vector fields, r at least 3; learnability
  in the Shalev-Shwartz and Ben-David sense (Glivenko-Cantelli
  classes).
- Notes: every equivariant diffeomorphism is a time-1 map when the
  homotopy set is trivial and the class is non-uniformly learnable;
  every diffeomorphism of a closed manifold embedded in R^d is the
  restriction of a flow on R^{d+1}, orientation-reversing ones with a
  half turn; x + Psi(x) with a one-hidden-layer Psi is exactly an
  autonomous neural ODE on R^{2d}. Limitations stated: compact Lie
  groups, diffeomorphisms only, no cost constraints.
- Here: the fact manifold-flows teaches (a flow run backward cannot
  tear one piece into two; adding a dimension lets it do what it could
  not), cited for the statement, not reproduced.

### When task performance deceives: Task-geometry decoupling in learnable-curvature hyperbolic GNNs

- Lixian Chen, Jingchao Wang, Zhaorong Dai, Hanqian Liu, Danxiang Ai,
  Yang Shi. Neural Networks 203:109172 (November 2026 issue; online 29
  May 2026; SSRN preprint 13 Oct 2025); DOI
  10.1016/j.neunet.2026.109172; code
  <https://github.com/JAC4861/adaptive-k-controller>.
  <https://doi.org/10.1016/j.neunet.2026.109172>. **Abstract** and the
  open front matter only (the full text is paywalled; the SSRN PDF did
  not open).
- The research: task performance does not optimize geometric fidelity;
  a curvature control from distortion feedback. **Holds as far as
  visible:** "task-geometry decoupling" (their Definition 1: after the
  task saturates, the curvature and the distortion keep drifting) and
  a "Distortion-Aware Adaptive Controller" using stress as feedback on
  one global curvature.
- Setting: hyperbolic GCN on the Poincare ball, one global curvature
  (the authors stress the restriction); link prediction on Cora,
  PubMed, Airport, Disease.
- Notes: their Figure 1: task saturates near 400 epochs while
  distortion rises after the "decoupling point". The preprint's "up to
  95 percent" reduction of curvature variance is softened to
  "substantially" in the journal abstract. Builds on Pei et al.
  (NeurIPS 2020) curvature regularization. The theory and the tables
  could not be checked.
- Here: H3's second half (the deception) is this paper's claim, tested
  at toy scale in Saga 2 (learned-curvature) with distortion measured
  beside the loss; until then the page calls it a claim read in
  abstract.

### "Adaptive manifold curvature regularization"

- **Not found** as a distinct paper. The research names no title; no
  ScienceDirect article carries the phrase. The most plausible reading
  (confidence about half) is that it is the task-geometry paper above
  counted twice. Candidates seen and not the one described: Pei, Wei,
  Chang, Zhang, Yang, "Curvature Regularization to Prevent Distortion
  in Graph Embedding", NeurIPS 2020, arXiv 2011.14211 (a fixed
  regularizer, not adaptive; abstract read); Fu et al., "ACE-HGNN:
  Adaptive Curvature Exploration Hyperbolic Graph Neural Network",
  ICDM 2021, arXiv 2110.07888 (adaptive by reinforcement learning, not
  a regularizer; abstract read).
- Nothing in the plan rests on it: H3 stands on Gu et al. and on the
  task-geometry paper.

### Learning Mixed-Curvature Representations in Product Spaces

- Albert Gu, Frederic Sala, Beliz Gunel, Christopher Re (Stanford).
  ICLR 2019 (poster); OpenReview HJxeWnCcF7; the camera-ready PDF's
  title reads "...in Products of Model Spaces".
  <https://openreview.net/forum?id=HJxeWnCcF7>. Read at source (the
  forum in full; the PDF's method and results pages).
- The research names "mixed-curvature geometric learning" without a
  title; this is the foundational paper. **Holds.** Correction: the
  research's author list elsewhere ("Ganea") is wrong; it is Gunel.
- Setting: embed a finite metric (graph shortest paths; word
  co-occurrence) in a product of spherical, hyperbolic and flat
  factors, the curvature of each factor learned (through its radius);
  a distortion loss in squared distances; Riemannian SGD per factor
  (the Euclidean gradient projected to the tangent space, corrected by
  the metric, an exponential map). The signature (which factors) is
  chosen by a discrete sectional-curvature heuristic from triangles,
  not learned. Total dimension 10 for graphs.
- Notes: at dimension 3, a cycle embeds best in S^3, a tree in H^3, a
  ring of trees in H^2 x S^1. At dimension 10: Facebook best in H^5 x
  S^5 (distortion 0.0402, 32.6 percent better than the best single
  space); CS PhDs best in (H^2)^5. Word analogies: the flat space wins
  at dimension 100. The Karcher mean converges at a linear rate under
  a hemisphere condition. Reviewers flagged notation; the signature is
  not learned end to end.
- Here: H1's three spaces at equal dimension and its distortion
  measure (representation-explorer); H3's mixed-curvature arm (Saga
  2). The sectional-curvature heuristic from triangles is a candidate
  measure for the experiment kit.
- A counterpoint, abstract only: Haitz Saez de Ocariz Borde, "On the
  Expressive Power of Mixed-Curvature Representations in Product
  Manifolds", ICLR 2026 workshop GRaM (OpenReview WGDhHJKyll): generic
  Riemannian manifolds cannot be locally isometrically represented by
  products of constant-curvature factors.

## Standard sources

### Poincare Embeddings for Learning Hierarchical Representations

- Maximilian Nickel, Douwe Kiela (Facebook AI Research). NIPS 2017;
  arXiv 1705.08039 (22 May 2017). <https://arxiv.org/abs/1705.08039>.
  Read at source.
- Leaned on for: hyperbolic embeddings of hierarchies and Riemannian
  SGD on the Poincare ball. **Partly:** the hierarchy embedding and
  link prediction hold (WordNet reconstruction MAP 0.823 at dimension
  5 against 0.024 flat); **the paper reports no distortion**, only
  mean rank and MAP; and its optimizer is the additive retraction with
  a projection back into the ball (the gradient scaled by (1 -
  |x|^2)^2 / 4, which the paper itself calls the natural gradient),
  not the exponential map: "a full Riemannian optimization approach"
  is left to future work.
- Setting: the open unit ball with metric 2 / (1 - |x|^2) times the
  flat one; distance arcosh(1 + 2 |u - v|^2 / ((1 - |u|^2)(1 -
  |v|^2))); a softmax ranking loss with sampled negatives.
- Notes: a tree of branching b has exponentially many nodes per level,
  and in H^2 a circle's length 2 pi sinh r grows exponentially, so
  trees embed in two dimensions; hierarchy read from the norm, similarity
  from distance.
- Here: the tree data set and its embedding in the disk (H1,
  representation-explorer part 2, step representation-hyperbolic: the
  fit keeps points under radius 1 - 1e-5 as the paper does, by
  Manifold's `b_allProject`, and its distance is the paper's, in the
  asinh form, `b_allDistances`); the distortion measure is this
  repository's addition, after Gu et al.

### Hyperbolic Neural Networks

- Octavian-Eugen Ganea, Gary Becigneul, Thomas Hofmann (ETH Zurich).
  NeurIPS 2018; arXiv 1805.09112. <https://arxiv.org/abs/1805.09112>.
  Read at source.
- Leaned on for: Mobius addition, the exponential and logarithmic maps
  on the Poincare ball. **Holds** (their equations 6, 7, 8, 12, 13,
  15): x (+) y = ((1 + 2 c x.y + c |y|^2) x + (1 - c |x|^2) y) / (1 +
  2 c x.y + c^2 |x|^2 |y|^2); d(x, y) = (2 / sqrt c) atanh(sqrt c
  |(-x) (+) y|); exp_x(v) = x (+) tanh(sqrt c lambda_x |v| / 2) v /
  (sqrt c |v|) with lambda_x = 2 / (1 - c |x|^2); the geodesic x (+)
  ((-x) (+) y) (x) t.
- Notes: Mobius addition is neither commutative nor associative;
  parallel transport from the origin is a scaling by lambda_0 /
  lambda_x. Numerical cautions: points projected to radius 1 - 1e-5,
  tanh arguments clipped. The gyrovector sources cited are Ungar's
  2008 book and lectures, not the 2005 book.
- Here: Manifold's `b_allDistance` and `b_allGeodesic` are these
  formulas at c = 1 (step manifold-tour); the ball's `b_allStep`
  (equation 12), `b_allArrow` (13) and `b_allTangent` (the metric's
  scaling of a gradient) follow them, at c = 1, with curvature as a
  scaling of lengths in the demo (step representation-hyperbolic); no
  Mean yet.

### Natural Gradient Works Efficiently in Learning

- Shun-ichi Amari (RIKEN). Neural Computation 10(2):251-276, 1998;
  DOI 10.1162/089976698300017746.
  <https://doi.org/10.1162/089976698300017746>. **Abstract** (no open
  full text); corroborated by reading at source its predecessor,
  "Neural Learning in Structured Parameter Spaces: Natural Riemannian
  Gradient", NIPS 1996.
- Leaned on for: the natural gradient as the gradient under the Fisher
  metric. **Holds, with a qualification:** the natural gradient is the
  steepest direction under the Riemannian metric of the parameter
  space, G^{-1} times the gradient; for a space of probability
  distributions that metric is the Fisher information (1996, Lemma 1
  and equation 11); the 1998 paper also treats matrix spaces and
  linear systems, where the metric is their own invariant one.
- Notes: natural-gradient online learning with rate 1/t is Fisher
  efficient (attains the Cramer-Rao bound); the 1998 abstract suggests
  the plateaus of backpropagation might disappear.
- Here: the natural-gradient arm of optimization-explorer (step
  metric-training): the exact Fisher of a softmax model of six weights
  (the expected one under the model's own predictions, not the
  empirical one, so it is the 1996 paper's Fisher metric), damped by
  0.001 times the identity; written out as xetal-ML-asks GM4 says.
  Reproduced at toy scale: the natural step's predictions do not
  depend on an invertible linear rewriting of the inputs (undamped,
  to 5e-16), which is the coordinate independence the paper's
  definition implies; for softmax regression the Fisher is also the
  loss's Hessian, so this arm is Newton's method there. The paper's
  efficiency claim (online learning at rate 1/t) is not tested.

### Optimization Algorithms on Matrix Manifolds; An Introduction to Optimization on Smooth Manifolds

- P.-A. Absil, R. Mahony, R. Sepulchre, Princeton University Press,
  2008 (published Dec 2007; the free-chapter landing page misprints
  the year); <https://press.princeton.edu/absil>. Read at source
  (chapters 3 and 4 in full; the rest by contents).
- Nicolas Boumal, Cambridge University Press, 2023; DOI
  10.1017/9781009166164; free PDF at
  <https://www.nicolasboumal.net/book/>. Read at source (sections 3.6,
  3.8, 10.2; the contents).
- Leaned on for: retractions, the Riemannian gradient, the exponential
  map, the sphere, Stiefel and Grassmann. **Holds.** A retraction is a
  smooth map from the tangent bundle with R_x(0) = x and derivative
  the identity (Absil Definition 4.1.1; Boumal Definition 3.47); the
  sphere's cheap retraction is (x + v) / |x + v| (Absil Example 4.1.1);
  the Riemannian gradient is defined against the metric and, on an
  embedded submanifold, is the tangent projection of the ambient
  gradient (Boumal equation 3.40 for the sphere: (I - x x^T) times the
  flat gradient); the exponential map is the geodesic's endpoint
  (Boumal Definition 10.16). Stiefel and Grassmann: Absil 3.3.2,
  3.4.4, 4.8, 4.9; Boumal 2.4, 7.3, 9.16.
- Notes: smooth manifolds only; nothing on polytopes or stochastic
  optimization. Boumal follows Absil's conventions and cites it as
  2008.
- Here: Manifold's sphere (already: the formulas of step foundation
  cite Absil chapter 3); its step as the exponential map and the
  cheap retraction (Absil Example 4.1.1) compared, `s_phereDescend`
  and `s_phereRetract`, on the Rayleigh quotient (Absil section 4.6's
  example) in optimization-explorer part 1 (step metric-descent: the
  two take the same number of steps to 1e-4 and the flat step
  repaired twice as many); the Stiefel and Grassmann rows of the
  glossary (Saga 4).

### Sinkhorn 1964; Sinkhorn and Knopp 1967; Cuturi 2013

- Richard Sinkhorn, "A Relationship Between Arbitrary Positive
  Matrices and Doubly Stochastic Matrices", Annals of Mathematical
  Statistics 35(2):876-879, 1964; DOI 10.1214/aoms/1177703591.
  **Metadata only** (Project Euclid refused the fetch); its theorem is
  taken from Sinkhorn and Knopp's summary.
- Richard Sinkhorn, Paul Knopp, "Concerning nonnegative matrices and
  doubly stochastic matrices", Pacific Journal of Mathematics
  21(2):343-348, 1967; DOI 10.2140/pjm.1967.21.343;
  <https://msp.org/pjm/1967/21-2/p14.xhtml>. Read at source.
- Marco Cuturi, "Sinkhorn Distances: Lightspeed Computation of Optimal
  Transport", NIPS 2013 (the arXiv title ends "...Optimal
  Transportation Distances"); arXiv 1306.0895.
  <https://arxiv.org/abs/1306.0895>. Read at source.
- Leaned on for: alternating row and column normalization converging to
  a doubly stochastic matrix, with its conditions. **Holds.** For a
  strictly positive matrix there is a unique doubly stochastic D1 A D2
  and the alternating normalization converges to it (1964, as
  summarized in 1967). For a nonnegative matrix (1967, their theorem):
  the scaling D1 A D2 exists if and only if A has total support (every
  positive entry lies on a positive diagonal); the iteration converges
  if and only if A has support (some positive diagonal); with support
  but not total support the limit is doubly stochastic but not of the
  form D1 A D2. Cuturi: the entropic optimal-transport plan is the
  unique matrix with the prescribed marginals of the form diag(u) exp(-
  lambda M) diag(v), found by the same iteration (his Algorithm 1),
  with speedups over exact transport of orders of magnitude; the
  iteration count grows with lambda.
- Notes: the 1967 necessity proof uses Birkhoff's theorem. mHC's
  matrices are exp of logits, strictly positive, so the 1964 case
  applies and the limit exists; the only question is how many sweeps
  (the Birkhoff-geometry paper's bound).
- Here: GL3 (xetal-libraries-asks) and Mixing's private iteration
  until it lands; the row and column sum errors by sweep (step
  mhc-matrices).

### Neural Ordinary Differential Equations

- Ricky T. Q. Chen, Yulia Rubanova, Jesse Bettencourt, David Duvenaud
  (Toronto, Vector Institute). arXiv 1806.07366 (v1 19 Jun 2018, v6 9
  Oct 2026); NeurIPS 2018 per later citations (the arXiv pages read do
  not name the venue). <https://arxiv.org/abs/1806.07366>. Read
  2026-11-28 (step manifold-flows) by an agent: the HTML version (v6)
  **at source** for Sections 1 to 4; Sections 5 to 9 and the
  appendices only through a summary.
- Leaned on for: a residual network's layers read as Euler steps of
  an ODE. **Holds:** Section 1, equation (1), h_{t+1} = h_t + f(h_t,
  theta_t), "can be seen as an Euler discretization", and equation
  (2), the limit dh/dt = f(h(t), t, theta). The paper's contribution
  is the adjoint method for the gradient through a black-box solver
  (Section 2); Section 4 notes the map is bijective when solutions are
  unique (Theorem 1 assumes f uniformly Lipschitz in z).
- Here: dynamics-explorer part 2 (step manifold-flows) is the
  discretize-then-optimize form: a fixed number of Euler steps of a
  network field (held to the sphere or not), its gradient carried back
  through the unrolled steps by hand, not the adjoint. Nothing
  numerical of the paper is reproduced.

### Augmented Neural ODEs

- Emilien Dupont, Arnaud Doucet, Yee Whye Teh (Oxford). arXiv
  1904.01681 (v1 2 Apr 2019, v3 26 Oct 2019, "NeurIPS camera ready").
  <https://arxiv.org/abs/1904.01681>. Read 2026-11-28 (step
  manifold-flows) by an agent: the HTML version (v3) **at source** for
  Sections 1 to 7 (Propositions 1 to 3, the augmentation of Section 5);
  the appendices (the proofs and their assumptions) only through a
  summary.
- Leaned on for: what a flow cannot represent, and that an added
  dimension escapes it. **Holds, with a difference of example:**
  Proposition 1 (Section 3): in one dimension a flow cannot map -1 to
  1 and 1 to -1, since ODE trajectories cannot cross; Proposition 2
  (Section 4): in d dimensions a flow cannot map a ball to -1 and a
  surrounding annulus to +1; Proposition 3: the flow's map is a
  homeomorphism, so it keeps the topology of the input space. Section
  5 concatenates zeros to the state so the flow can lift points into
  the extra dimensions. The paper has no circle with interleaved
  classes; that example here is this repository's, an instance of
  the same argument (a flow on the circle keeps the points' cyclic
  order). Caveats it states (Section 6): augmentation changes the
  input's dimension and is a hyperparameter.
- Here: dynamics-explorer part 2's circle (step manifold-flows): held
  to the circle, the learned flow kept the order round it at every
  recorded step (a measurement of these discrete steps, which a large
  step could break); on the sphere, one more direction, a written
  field separates the classes and the trained one did not find a
  separation. Changing a space's topology is Saga 4's subject.

### A Variational Inequality Perspective on Generative Adversarial Networks

- Gauthier Gidel, Hugo Berard, Gaetan Vignoud, Pascal Vincent, Simon
  Lacoste-Julien. arXiv 1802.10551 (v1 28 Feb 2018, v5 28 Aug 2020);
  ICLR 2019. <https://arxiv.org/abs/1802.10551>. Read 2026-11-27
  (step vector-fields) by an agent: the abstract page, and the HTML
  version (v5) **at source** for its first part (the introduction and
  Section 3 through Proposition 1); the rest of the HTML (Proposition 2
  and Appendix B) only through a summary the agent made, marked as
  such here.
- Leaned on for: simultaneous gradient descent-ascent on the bilinear
  game min over x, max over y of x y diverges, alternating steps stay
  bounded, the extrapolation (extragradient) step converges.
  **Holds:** Section 3.1, equation (10) is this game; equation (11)
  the simultaneous and alternating updates; Proposition 1 (equation
  12): the simultaneous iterates' squared norm grows by (1 + eta^2)
  per step, and the alternating iterates are bounded but do not
  converge. Section 3.2 credits the extragradient method to Korpelevich
  (1976; Matecon 12) and its idea to Polyak (1963). Through the
  summary only: Proposition 2 (equation 19), the extrapolation's
  squared norm shrinks by (1 - eta^2 + eta^4) per step for eta < 1.
- Notes: the paper's setting is unconstrained and one-dimensional in
  Section 3, generalized to bilinear games in an appendix; its main
  results are for monotone operators, which a bilinear objective is
  but not strongly; averaging the alternating iterates converges
  (equation 13).
- Here: dynamics-explorer's game (step vector-fields). Reproduced at
  toy scale: from (1, 1) at rate 0.2 the simultaneous steps' distance
  grows by sqrt(1 + 0.04) per step, the look-ahead step's shrinks by
  sqrt(1 - 0.04 + 0.0016) per step (both to rounding, so the summary's
  Proposition 2 is confirmed by the run, not by reading), and the
  alternating steps stay between 1.28 and 1.42 (the start) from the
  solution. Averaging is not
  measured.

### Finite Regret and Cycles with Fixed Step-Size via Alternating Gradient Descent-Ascent

- James P. Bailey, Gauthier Gidel, Georgios Piliouras. arXiv
  1907.04392 (v1 9 Jul 2019); the arXiv pages read do not name a venue
  (COLT 2020 is recalled, not verified). <https://arxiv.org/abs/1907.04392>.
  Read 2026-11-27 (step vector-fields) by an agent: the abstract page
  and the HTML version **at source** for its first half (through
  Section 2.4); the rest through a summary.
- Leaned on for: alternating steps on a zero-sum bilinear game keep a
  quantity fixed and cycle. **Holds:** Section 2.2 (AltGD) is the
  alternating update; Section 2.4 states that with both players
  alternating the quantity |x1|^2 / eta1 + |x2|^2 / eta2 + <x1, A x2>
  is preserved and the strategies cycle for sqrt(eta1 eta2) <= 2 /
  |A|; the abstract says simultaneous updates diverge.
- Notes: unconstrained two-agent zero-sum games with fixed step sizes;
  the paper's main result is bounded regret for the alternating
  player (Theorem 2).
- Here: dynamics-explorer's "taking turns" (step vector-fields): with
  one number each, A = -1 in the paper's sign convention and eta1 =
  eta2 = eta, the preserved quantity times eta is x^2 + y^2 - eta x y,
  which the program finds fixed to rounding over 100 steps.

### Birkhoff's theorem (the Birkhoff polytope)

- G. Birkhoff, "Tres observaciones sobre el algebra lineal", Univ.
  Nac. Tucuman Rev. Ser. A 5 (1946), 147-151 (or 147-150: sources
  differ). **Not found** online; the statement is taken at source from
  Sinkhorn and Knopp 1967, p. 344 ("the set of doubly stochastic
  matrices of order N is the convex hull of the N x N permutation
  matrices") and from the standard reference pages (the polytope's
  dimension is (n - 1)^2; equivalent results in Steinitz 1894 and
  Konig 1916). Von Neumann's 1953 share of the name was not verified
  from any page fetched; the glossary names the theorem for Birkhoff.
- Here: the words of the mhc-explorer page (a polytope, not a
  manifold) and the n = 3 picture of step mhc-matrices (nine entries,
  four free, six corners).

### A Global Geometric Framework for Nonlinear Dimensionality Reduction (Isomap)

- Joshua B. Tenenbaum, Vin de Silva, John C. Langford. Science
  290(5500):2319-2323, 22 Dec 2000; DOI 10.1126/science.290.5500.2319.
  <https://doi.org/10.1126/science.290.5500.2319> (read at source from
  an open reprint).
- Leaned on for: Isomap and the Swiss roll. **Holds.** Neighborhood
  graph (epsilon or k nearest), geodesic distances estimated by graph
  shortest paths, classical MDS on them; the Swiss roll is its Figure
  3, with the residual variance bottoming at dimension 2. The guarantee
  is asymptotic and for manifolds whose intrinsic geometry is a convex
  region of a flat space; for a hemisphere or a torus Isomap returns
  the best flat embedding, not an isometry.
- Here: the Swiss roll of manifold-tour (its words "the nearest point
  through the air is the wrong neighbor" are this paper's Figure 3);
  the experiment kit's data manifolds.

### Mobius addition (gyrovector spaces)

- Abraham A. Ungar, "Analytic Hyperbolic Geometry: Mathematical
  Foundations and Applications", World Scientific, 2005; DOI
  10.1142/5914 (**metadata only**). The formula read at source in
  Ungar, "Hyperbolic Barycentric Coordinates", Australian Journal of
  Mathematical Analysis and Applications 6(1), article 18, 2009,
  Definition 6.1, <https://ajmaa.org/searchroot/files/pdf/v6n1/v6i1p18.pdf>:
  u (+) v = ((1 + 2 u.v / s^2 + |v|^2 / s^2) u + (1 - |u|^2 / s^2) v)
  / (1 + 2 u.v / s^2 + |u|^2 |v|^2 / s^4), the unit ball at s = 1.
  **Holds.** Ganea et al. cite the 2008 book, not this one.
- Here: Manifold's `h:m_obius` (step manifold-tour); the library's
  docs cite Ungar 2005 and should also name the 2009 paper as the open
  source (done in this step).

### Testing the manifold hypothesis

- Charles Fefferman, Sanjoy Mitter, Hariharan Narayanan. Journal of
  the AMS 29(4):983-1049, 2016; arXiv 1310.0425 (2013).
  <https://arxiv.org/abs/1310.0425>. Read at source (the abstract,
  introduction and conclusion; the proofs skimmed).
- Leaned on for: the manifold hypothesis stated as an assumption.
  **Holds:** "The hypothesis that high dimensional data tend to lie in
  the vicinity of a low dimensional manifold is the basis of manifold
  learning"; the paper makes it a testable statistical hypothesis,
  with a sample complexity depending on the intrinsic dimension, the
  volume and the reach, not on the ambient dimension.
- Here: the glossary's "the manifold assumption" row and the
  manifold-tour page's wording.

### Oja's rule (cited for its name, not read at source)

- Erkki Oja. "Simplified neuron model as a principal component
  analyzer", Journal of Mathematical Biology 15, 267-273 (1982); the
  rule for p directions, Y + eta (I - Y Y') x x'Y, in "Neural
  networks, principal components, and subspaces", International
  Journal of Neural Systems 1(1), 61-68 (1989). **Not read at source
  here** (added at step topology-review, when the cold reading of
  grassmann-pca part 2 found the citation without a row): the page
  names the rule after its author and claims nothing from the papers.
  The rule as run is written from its formula; that it is the
  Riemannian step on the Grassmann manifold with no retraction follows
  from the horizontal gradient of Edelman et al. and the handbook,
  both read at source. What it does at the page's rates is measured
  there (its columns drift from orthonormal by up to 0.056 at 0.01 and
  0.46 at 0.05).

## Papers that appeared during the first saga

Found 2026-12-01 (step lab-review) by an agent searching arXiv's
advanced search for papers whose first version is dated 2026-11-06 to
2026-12-01 on the four tracks' topics; each date checked on its
abstract page. **Abstract** only: nothing here is built on them, and
each is a candidate for the next saga's reading at source. Keyword
search on arXiv only: others may have been missed.

- **cmHC: Balancing Stream Mixing in Hyper-Connections via Geometric
  Contraction.** He, Zhao, Pan, Lin, Yang, Wang, Liu, Yu, Gao, Li,
  Yang, Song, Li. arXiv 2611.27193 (v1 2026-11-20). The abstract:
  hyper-connections can under-mix or over-mix their streams; cmHC
  contracts the doubly stochastic mixing matrices into the interior of
  the Birkhoff polytope, with no new parameters. Bears on H2 and on
  mhc-explorer's finding that doubly stochastic mixing forgets the
  streams' differences.
- **TPHC: Improving Hyper-Connections with Tensor-Parallel Grouped
  Updates.** Hu, Wu, Wu, Tan, Zhang, Xie, Tu. arXiv 2611.23026 (v1
  2026-11-17). The abstract: a stream per tensor-parallel shard, each
  with its own mix of updates; better validation loss than mHC on a
  1.1B model.
- **Objective-Specialized Residual Streams in Manifold-Constrained
  Hyper-Connections.** Agarwal, Maitri, Huang, Datla, Samuel. arXiv
  2611.24567 (v1 2026-11-18). The abstract: the gain of giving streams
  different objectives comes from objective-specific read and write
  routing, not from learned mixing between streams, which bears on
  whether the mixing matrix matters (H2's open half).
- **GHC: Expanding Residual Interfaces in Hyper-Connections.** Li,
  Zhang, Han, Liu, Wang, Jiang, Huang, Chen, He, Zhang, Huang. arXiv
  2611.31350 (v1 2026-11-23). The abstract: grouped hyper-connections,
  an input mixture per group, at little added cost.
- **How Hyperbolic Are Hyperbolic Vision-Language Models?** Byrman,
  Das, Verdenius, Mettes. arXiv 2611.13384 (v1 2026-11-10). The
  abstract: the exponential map acts almost as the identity, and
  Euclidean models trained the same way match the hyperbolic ones: a
  null result for hyperbolic geometry at scale, beside H1's null
  results here.
- **Elastic Representations via Hyperbolic Geometry.** Kaushik,
  Chakraborty, Ratha, Govindaraju. arXiv 2611.11001 (v1 2026-11-07).
  The abstract: an adaptor into the Lorentz model so embeddings can
  shrink or grow without retraining the encoder.
- **Natural Gradient Learning in Predictive Coding through Lateral
  Circuits.** Beumer, de Haan, Pokel, Vilimelis Aceituno, Grewe. arXiv
  2611.16666 (v1 2026-11-12). The abstract: local natural-gradient
  learning in predictive coding by a lateral circuit.
- **Learning Morse Lyapunov functions through invertible neural
  networks.** Jongeneel. arXiv 2611.21030 (v1 2026-11-16). The
  abstract: neural ODEs to approximate diffeomorphisms on compact sets;
  it does not discuss the topological limits dynamics-explorer shows.

## Sources for Saga 5, platos-key

Named by the user's literate experiment `docs/platos-key.org`
(2026-12-02). The post and the prior work it links are read at source
(rule 7), each at the depth its row says.

- **Plato's Key.** Cheng, Liu, Yau, Re. Hazy Research blog,
  2026-11-25, https://hazyresearch.stanford.edu/blog/2026-11-25-platos-key.
  **Read at source** (2026-12-02, the whole post, by an agent; no paper
  or code is linked). The question: can one language model use
  another's representation in place of its own, with no gradient
  step? Factual recall read as a key-value lookup: the key is the
  hidden state at the last subject token at an early-to-middle layer,
  the value is retrieved by later layers. The map is a rotation and
  one global scale fitted in closed form on centered keys, R = U V'
  from the thin SVD of the recipient's centered keys times the
  donor's turned (reflections and semi-orthogonal maps between widths
  allowed), on under 5,000 training facts both models recall; the
  split is by subject into train, validation (which picks the two
  layers) and test. The mapped donor key replaces the recipient's
  hidden state at its own subject token; success is the share of
  swaps after which the recipient gives the donor's answer, against
  the self-swap (the recipient's own key for the other subject) as
  the reference. Scope: 20 pairs of 12 base models from eight
  families (1.5B to 27B), 8,800 facts, 16 relations. Results (medians
  over pairs): 41% transferred (34 to 46%) against 55% for the
  self-swap, 73% of it kept (60 to 93%); chained maps A to B to C keep
  99% of the direct map (47 chains, none under 92%); the top 256
  principal components keep 74% (16: 4%, 64: 35%, 512: 87%, 1,024:
  90%); transfer peaks at 22 to 38% of the recipient's depth. Controls:
  random and shuffled rotations at most 2.2%. Other maps against the
  rotation over 20 pairs: ridge regression, ridge rescaled, a
  whitened rotation and a trained MLP rarely better (7% of
  comparisons), a least-squares scale never better, Wasserstein
  Procrustes (no pairs) at 87% of the rotation. Dark memories: a fact
  the donor recalls and the recipient misses directly but gets under
  three in-context examples, a paraphrase, or a ranking within its
  relation; 1,463 of 2,600 misses qualify, rotated donor keys recover
  267 (18%), no control more than 1.1%. The claim is hedged as
  functional evidence for the platonic representation hypothesis, the
  dark-memory result a proof of concept, factual recall only. The
  scale is the recipient's spread over the donor's, s = |Z~_B|_F /
  |Z~_A|_F (checked in the equation's layout and its label, step
  platos-planning: a plain text scrape reads the fraction upside down),
  as in the user's document; the post adds that rescaling makes ridge
  competitive while a least-squares scale never helps, since
  "least-squares fits underestimate" the recipient's usual scale.

Prior work the post links, read 2026-12-02 (step platos-planning, by
an agent, at the depth each row says):

- **The Platonic Representation Hypothesis.** Huh, Cheung, Wang,
  Isola. arXiv 2405.07987 (2024). **Paper read** (main text and
  appendix A). The claim: networks trained on different objectives,
  data and modalities converge toward a shared statistical model of
  reality in their representations. Measured by mutual k-nearest
  neighbors (the share of each item's k nearest neighbors, k = 10,
  that two models agree on), not by a map; stronger models align more.
  Stated limits: scores stay low (about 0.16 across modalities), the
  formal argument covers only bijective observations, the metrics are
  debated. It fits no rotation: the post tests the hypothesis by
  function, H4 here at toy scale.
- **Similarity of Neural Network Representations Revisited.**
  Kornblith, Norouzi, Lee, Hinton. arXiv 1905.00414 (ICML 2019).
  **Paper read.** A similarity index should be unchanged by rotations
  and one scale but not by every invertible linear map (exactly the
  rotation and scale's freedom); linear CKA; networks differing only
  in their start match layer for layer by CKA 99.3% of the time.
- **Transformer Feed-Forward Layers Are Key-Value Memories.** Geva,
  Schuster, Berant, Levy. arXiv 2012.14913 (EMNLP 2021). **Abstract
  only.** Why the transported vector is called a key.
- **Locating and Editing Factual Associations in GPT.** Meng, Bau,
  Andonian, Belinkov. arXiv 2202.05262 (NeurIPS 2022). **Abstract
  only.** Middle-layer MLPs at the subject's last token carry the
  fact: where the post takes its keys.
- **Dissecting Recall of Factual Associations in Auto-Regressive
  Language Models.** Geva, Bastings, Filippova, Globerson. arXiv
  2304.14767 (EMNLP 2023). **Abstract only.** Recall in three
  stages, the later layers reading the attribute out of the subject's
  state: why a swapped key brings the recipient's own answer.
- **Exploiting Similarities among Languages for Machine Translation.**
  Mikolov, Le, Sutskever. arXiv 1309.4168 (2013). **Paper read.** A
  plain linear map between word spaces fitted on a seed dictionary;
  the post's ridge baseline.
- **Unsupervised Alignment of Embeddings with Wasserstein
  Procrustes.** Grave, Joulin, Berthet. arXiv 1805.11222. **Paper
  read.** Procrustes in closed form (U V' from the SVD), and its
  version without pairs, the matching found with the rotation; the
  post's no-pairs baseline (87% of the rotation). Not planned here.
- **Inside-Out: Hidden Factual Knowledge in LLMs.** Gekhman, Ben
  David, Orgad, et al. arXiv 2503.15299 (COLM 2025). **Abstract
  only.** Models hold more facts than they say (about 40% more by
  probes): the post's dark memories.
- **Activation Space Interventions Can Be Transferred Between Large
  Language Models.** Oozeer, Nathawani, Prakash, et al. arXiv
  2503.04429 (ICML 2025). **Main text partly read.** A trained
  autoencoder map between models' activations, reported better than
  an affine one: the opposite of the post's finding for rotations.
- **Plato's Key Verification** (a Google Gemini conversation, the
  user's PDF of 2026-12-01, 32 pages; not tracked here). **Read in
  full** (2026-12-02): not a source but the starting point of
  `docs/platos-key.org`. It relays the post's results (41% against
  55% for the recipient's own keys; 99% kept by chaining; 74% at 256
  components; 18% of dark memories rescued) without quoting the post,
  proposes the closed-form Procrustes fit, the rank sweep with mean
  padding, chaining, and the two-MLP dark-memory toy, and writes them
  first in a syntax that is not X_eTaL (as the user pointed out in
  it), then sketches X_eTaL it says is unverified; none of its code
  is used (the user, 2026-12-02: the corrected `docs/platos-key.org`
  is the valid code). Its numbers are to
  be checked against the post before any is repeated as the post's.

## Candidates for Sagas 4 and 5: subspaces and shared representations

Found 2026-12-02 by an agent asked which paper about Grassmann
manifolds is closest to this repository, starting from a chatbot's
list the user pasted (chatbot citations are unverified until each is
looked up: two of its machine-learning papers were confirmed, the
rest not checked). Each row was checked on the web that day, from the
search results and the paper's abstract or publisher page only:
**abstract** in the catalog's terms. Nothing is built on them until
they are read at source (rule 7); each row says which step read it, or
which step will. Since step topology-planning (2026-12-09), the
Grassmann handbook, Edelman, Arias and Smith, the Grassmann-flows paper
and the universal weight subspace are read at source (their rows say
how); three papers on shared representations were read at step
platos-transfer.

### Grassmann geometry, for Saga 4

Read at source 2026-12-09 (step topology-planning), each by an agent
given the questions Saga 4 needs answered and told to report "not
found" for anything not in the text; the formulas below are as the
agents transcribed them, in ASCII, ' for the transpose. Nothing is
built on a formula until the step using it checks it against the
paper again.

- **A Grassmann manifold handbook: basic geometry and computational
  aspects.** Thomas Bendokat, Ralf Zimmermann, P.-A. Absil. arXiv
  2011.13699 (v1 2020-11-27, v3 2023-11-02, read); the arXiv page
  links doi 10.1007/s10444-023-10090-8 (Advances in Computational
  Mathematics, not named on the arXiv page). <https://arxiv.org/abs/2011.13699>.
  **Read at source** (the HTML of v3: sections 1 to 5 and the opening
  of 6 word for word; sections 6 to 8 and the appendices not read).
  Gr(n, p), the p-dimensional subspaces of R^n, as orthogonal
  projectors P = U U' (equation 2.1) or as classes [U] = {U R : R in
  O(p)} of Stiefel points U'U = I (2.10); dimension (n - p) p. The
  horizontal space at U, where the Grassmann tangent vectors are
  represented: {D : U'D = 0} (2.13), the projection onto it Z -> (I -
  U U') Z (3.4). The metric (3.1, 3.2): (1/2) tr(Delta1 Delta2) on
  projectors, tr(D1' D2) on horizontal lifts. The Riemannian gradient
  (section 3.3, unnumbered): the horizontal projection (I - U U') G of
  the Euclidean gradient G of fbar(U) = f(U U'). The exponential map,
  with the compact SVD D = Q S V' (3.9, 3.10): Exp_U(t D) = U V cos(t
  S) V' + Q sin(t S) V'; re-orthonormalizing after it is not
  discussed. The logarithm, Algorithm 3 (section 5.2), for all pairs
  of points: the SVD Y'U = Q~ S~ R~', the Procrustes-aligned Y* = Y Q~
  R~', the compact SVD (I - U U') Y* = Q^ S^ R', Sigma = arcsin(S^)
  elementwise, Log = Q^ Sigma R'; Theorem 4 (off the cut locus, rank
  U'Y = p (5.1)) and Theorem 5 (on it, a family of minimizers).
  Principal angles (section 5.1): theta_k = arccos of the singular
  values of U'Y, 0 <= theta <= pi/2; the distance, the 2-norm of the
  angles (5.3), at most sqrt(p) pi / 2; the injectivity radius pi/2;
  roundoff can push a cosine above 1 (section 5.3, handled by the real
  part). Not found: a retraction other than the exponential map, the
  Rayleigh quotient or PCA as an example, any small-angle remark. The
  abstract calls the work mostly expository. Here: the formulas of
  Manifold's Grassmann words (topology-plan, "Where each function
  goes") and grassmann-pca; the Stiefel point and the horizontal lift
  are what the program stores, the projector is what the page draws
  for p = 1, 2 in three dimensions.
- **The Geometry of Algorithms with Orthogonality Constraints.** Alan
  Edelman, Tomas A. Arias, Steven T. Smith. SIAM Journal on Matrix
  Analysis and Applications 20(2):303-353, 1998 (the arXiv page says
  "to appear"; the SIAM numbering not checked); arXiv physics/9806030
  v1 (1998-06-19). <https://arxiv.org/abs/physics/9806030>. **Read at
  source** (arXiv's HTML rendering of v1, sections 1 to 5 word for
  word; the figures' captions but not their images; equation numbers
  are the HTML's). The Grassmann geodesic (Theorem 3, equation 65):
  Y(t) = Y V cos(S t) V' + U sin(S t) V' with H = U S V' the compact
  SVD of the tangent; parallel transport (Theorem 4, 68); the
  gradient grad F = F_Y - Y Y' F_Y (70); the Hessian (71) and the
  Newton equation (72). For F(Y) = (1/2) tr(Y'AY), which they minimize
  (the p smallest eigenvalues; the dominant subspace maximizes tr(Y'AY),
  as their figure 5 does): grad F = AY - Y(Y'AY) (section 4.4);
  Newton's solution Delta = -Y + Z (Y'Z)^-1 with A Z - Z (Y'AY) = Y
  (section 4.8), Rayleigh quotient iteration's cubic convergence
  (section 4.1). Conjugate gradient on the Grassmann manifold (section
  3.3): an exact line search along the geodesic, the previous
  direction and gradient transported (82, 83), Polak-Ribiere's gamma,
  a reset every p(n - p) steps. No steepest-descent algorithm is
  given. Their only eigenvalue example, G(5, 3) (section 3.5.1,
  figure 5, variable precision): CG superlinear (the caption says
  quadratic), Newton cubic, and flat CG with directions projected and
  a QR re-orthonormalization (their CG-3, the method of Bradbury and
  Fletcher) also superlinear. No timing comparison of geodesics
  against projection; following a geodesic costs O(n p^2), as the
  classical eigenvalue algorithms do (section 3.1). Here: the
  algorithms grassmann-pca compares; their own finding that the
  projected flat method with QR converges as the geodesic one does is
  the null result H5 must be ready for.
- **Attention Is Not What You Need: Grassmann Flows as an
  Attention-Free Alternative for Sequence Modeling.** Zhang Chong.
  arXiv 2512.19428 v1 (2025-12-22). <https://arxiv.org/abs/2512.19428>.
  **Read at source** (the HTML of v1, abstract to references; the PDF
  not read). The layer (section 3.2, unnumbered): reduce each token
  to z_t in R^r (r = 32); for offsets D in a fixed set, the Plucker
  coordinates of the pair (z_t, z_{t+D}), p_ij = z_{t,i} z_{t+D,j} -
  z_{t,j} z_{t+D,i} (C(r, 2) = 496 numbers), divided by their norm,
  projected back to width d and averaged over offsets; a sigmoid gate
  mixes the result with h_t; then LayerNorm and a feed-forward block.
  The Plucker relations are not imposed; no orthonormalization, SVD,
  geodesic or principal angle is used: the subspace is only the span
  of two vectors, read through its 2 by 2 minors. The text pairs t
  with later positions ("strictly to its right") in a next-token
  model and does not discuss whether that leaks the target (the
  agent's flag, not checked further). Wikitext-2 validation
  perplexity, single runs: 6 layers, 13.00M parameters against the
  Transformer's 12.59M, 275.7 to 282.3 against 248.4 to 253.6 (table
  and text disagree); 12 layers, 261.1 against 235.2. An SNLI head
  differs by 0.0005 and 0.0027. No ablation removes the Grassmann
  structure; no code; the author calls it a proof of concept, slower
  than the Transformer at these lengths. Here: **cataloged only** (the
  user, 2026-12-09, at step topology-planning): the model uses none
  of the geometry this saga teaches, and without a control that keeps
  everything but the Plucker map, a toy could not attribute anything
  to the subspace.
- **On the Latent Information Geometry of the Grassmann Manifold.**
  Lorenzo Cazzella, Soren Hauberg, Georgios Arvanitidis, Matteo
  Matteucci. AISTATS 2026, PMLR 300:1306-1314.
  <https://proceedings.mlr.press/v300/cazzella26a.html>. **Abstract.**
  Generative models whose outputs are subspaces, with a matrix Bingham
  likelihood; the Fisher-Rao metric pulled back to the latent space;
  tested on vehicular wireless channels. Here: background only.

### Shared representations and shared subspaces, for Saga 5 and beyond

- **Displacement Geometry Captures Platonic Shared Reality Across
  Models and Modalities.** Chenming Shang, Yujin Tang, Jun Jie Ou
  Yang, Ruize Xu, Adam Breuer, Nikhil Singh (Dartmouth). arXiv
  2609.24209, v1 2026-09-21, v2 2026-11-09 (read); no venue on the
  arXiv page (the earlier "NeurIPS 2026" here, from a search result,
  is not confirmed). <https://arxiv.org/abs/2609.24209>; code at
  github.com/BreuerLabs/Platonic_Representation_Displacement. **Read
  at source** (2026-12-08, step platos-transfer, by an agent: the
  HTML of v2, sections 1 to 4.3 and the method's equations word for
  word; sections 4.4 to 6 and the appendices only in summary, so the
  limitations below are the summary's). Representations f_m(i), the
  displacement d_m(i, j) = f_m(i) - f_m(j). Each model centered,
  reduced by PCA to a common 500 dimensions and whitened (appendix
  C); one rigid map, R = U V' from the SVD of X_a' X_b (equation 3),
  "rotation and reflection only, with no scaling", fitted on 10,000
  matched items and measured on a disjoint 10,000; each model's mean
  restored after. Three cosines over 10,000 pairs: pointwise cos(a_i,
  b_i), cross-model cos(a_i - a_j, b_i - b_j) (the displacement's),
  and a control cos(a_i - b_i, a_j - b_j). Over 44 encoders (25
  vision, 19 language): at the concept level cross-model 0.73, 0.91,
  0.49 (vision-vision, language-language, vision-language) against
  pointwise 0.41, 0.36, 0.25; at the sample level 0.45, 0.73, 0.31
  against 0.31, 0.36, 0.19; near 0 for randomly initialized networks;
  the control 0.87 to 0.96 even for random networks, so not taken as
  evidence. Fine-tuning keeps pointwise and lowers cross-model
  similarity (abstract and section 1; the section 4.5 numbers only in
  summary). Limitations (summary): 44 models; mutual k-nearest
  neighbors and CKA not measured; one global orthogonal map may miss
  local structure; training data may overlap. Here: its map is H4's
  rotation without the scale and with whitening, which is not
  invariant under a rotation unless the two covariances are related by
  it; part 2 keeps the post's unwhitened map. A worked note (the
  agent's and checked here, not the paper's): if b_i = s R a_i + t
  exactly, both the displacement cosine and the pointwise cosine of
  centered keys are 1, so on centered keys the two say the same thing
  and differ only through the means, which H4's map centers away; part
  2 therefore measures centered keys and does not add the displacement
  cosine.
- **What Converges in the Platonic Representation Hypothesis?
  Structure over Geometry.** Junwon You, Mihyun Jang, Sangwoo Mo,
  Jae-Hun Jung. arXiv 2609.27252, v1 2026-09-23 (the only version; no
  venue). <https://arxiv.org/abs/2609.27252>. **Read at source**
  (2026-12-08, step platos-transfer, by an agent: the HTML, sections 1
  to 5 word for word; the appendices only in summary). Mutual
  k-nearest neighbors, S = (1/n) sum_i |N_k^X(i) and N_k^Y(i)| / k
  (equation 1), k = 10 on n = 1,024, k not justified; the overlap of
  the two minimum spanning trees over n - 1 (equation 2, the H0
  skeleton of the Vietoris-Rips filtration); distance-aware versions
  that weight each shared neighbor or edge by exp(-|log D~_X - log
  D~_Y| / tau), distances over their 90th percentile (equations 3 to
  5). Calibration (equations 7 and 8): the maximum over layer pairs
  against the same maximum after 500 random permutations of one
  model's samples, T_cal = max((T - c) / (1 - c), 0) with c the 95%
  quantile. Over 204 language-vision pairs: calibrated neighbor and
  tree overlaps agree (Spearman 0.968); as tau shrinks, 85.6% (local)
  and 83.0% (global) of the overlap is left at tau = 1, 5.8% and 5.5%
  at 0.01: which items are near converges, their distances much less.
  Limitations (section 5): one kind of global structure (H0), a fixed
  form of metric agreement, one Riemannian approximation.
- **From Plato to Aristotle: Toward a General Theory of
  Representation Hypotheses.** Dai Shi, Andi Han, Xiaoyu Li, Luke
  Thompson, Jose Miguel Hernandez-Lobato (Cambridge, Sydney, UNSW).
  arXiv 2610.20286, v1 2026-10-14, a preprint under review.
  <https://arxiv.org/abs/2610.20286>. **Read at source** (2026-12-08,
  step platos-transfer: the PDF's pages 1 to 6 read here, the
  abstract, the introduction, sections 2 and 3.1 to 3.2; its proofs
  and experiments not read). The measures of the four studies (the
  platonic representation hypothesis, its calibrated "Aristotelian"
  reading, "Back into Plato's Cave", Structure over Geometry) are
  criteria on a lattice ordered by strength, all distances at the top
  and neighbor sets near the bottom, so the studies disagree because
  they test different criteria (the Lattice Representation Hypothesis).
  Proposition 2: every minimum spanning tree contains the
  nearest-neighbor forest, which is at least half its edges, so the
  tree overlap is bounded below by the one-nearest-neighbor overlap
  (about 88% of the shared tree edges on the studied pairs); theorem
  1: neighbor overlap counts the items pushed across the k-th
  neighbor's boundary, so it depends on k against the number of items
  (k/m), and a fixed k on more items compares at a finer scale.
  Here, with the structure-over-geometry paper: part 2 reports mutual
  k-nearest neighbors at several k beside the chance level k / (n - 1)
  (with n = 24, k = 1, 3, 5 give 0.043, 0.130, 0.217; the agent's
  derivation, checked here) and a permutation control, and does not
  add the spanning-tree overlap, which on these readings mostly
  repeats k = 1.
- **The Universal Weight Subspace Hypothesis.** Prakhar Kaushik,
  Shravan Chaudhari, Ankit Vaidya, Rama Chellappa, Alan Yuille. arXiv
  2512.05117 (v3 read). <https://arxiv.org/abs/2512.05117>. **Read at
  source** (2026-12-09, step topology-planning, by an agent: the HTML
  of v3, sections 1 to 5 and appendices B.2 to B.6 in part word for
  word; appendices A, B.1 and C, the limitations among them, not
  returned, so not read; the PDF too large to fetch). The hypothesis
  (section 1): an "architecture-specific, layer-wise similar, low-rank
  joint subspace"; the ideal universal subspace is postulated and "not
  formally verified" (section 2). The method (Algorithm 1): per layer,
  the models' weights stacked, centered on their mean over models, a
  truncated SVD of the unfolding (PCA when one mode), keeping the
  fewest directions that explain a fraction tau of the variance; for
  LoRA (B.5) the factors A and B separately, about 500 rank-16 adapters
  of Mistral-7B-Instruct, not their product. Results: adapters and
  weights projected onto the top directions (often 16) keep most of
  their performance (ViT 94.4 to 94.1 in distribution, 91.3 to 87.8
  out of it; ResNet-50 on five models 90.89 to 87.58 on average, Pets
  93.48 to 83.81); "in distribution" includes the target model in the
  basis (B.3). **No control** was found in the text read: no random
  subspace of the same size, no subspace from untrained or unrelated
  models; the paper says controlled experiments "remain future work".
  B.5 concedes that analyzing A and B is not invariant under the
  factorization's gauge (B A = (B R)(R^-1 A)) and that Delta W = B A
  would be. No principal angles or Grassmann distances between groups
  of models. Here: geometric-weight-updates part 2 asks its question
  at toy scale with the two things found missing, the control (tasks
  whose updates share nothing, and untrained updates) and the
  gauge-invariant object (the update's column space, a point on the
  Grassmann manifold, compared by principal angles). Real adapters
  stay X_eTaL-fine-tuning's (plan, Saga 4). Its follow-up, **EigenLoRAx**
  (Kaushik et al., arXiv 2502.04700, **abstract**), was not found in
  the text read. At toy scale (geometric-weight-updates part 2, step weight-shared;
  read cold at step topology-review): the procedure on the updates B A
  finds a built-in shared plane from the ten tasks that share it and
  not from tasks that share nothing or untrained updates, at twenty
  and at ten; mixed among unrelated tasks the plane is found only
  partly, and the tau = 0.9 rule keeps five directions, not the two
  shared; on B alone the answer moves with the gauge, as B.5 concedes.
  The paper's claim about real models is not tested here.
- **Similarity of Neural Network Models: A Survey of Functional and
  Representational Measures.** Klabunde et al. ACM Computing Surveys
  (2025), doi 10.1145/3728458.
  <https://dl.acm.org/doi/10.1145/3728458>. **Abstract.** The measures
  compared, angle-based and CKA among them; where a measure for H4 is
  chosen.

## Corrections to docs/research.txt and docs/plan.md, collected

1. "Birkhoff Geometry of mHC": no "information retention" quantity;
   the paper's notion is a fading-memory horizon. The plan's row for
   constraint-lab and the research's table are read with that word.
2. "Adaptive manifold curvature regularization": no such distinct
   paper found; most likely the task-geometry paper twice. H3 does not
   rest on it.
3. "Mixed-curvature": the foundational paper is Gu, Sala, Gunel and Re
   (ICLR 2019), not Ganea.
4. "ODE-based learning on manifold": the results are for a larger
   space (a bundle, or one more dimension); flows on the same closed
   manifold are left open; no experiments.
5. "Geometric neural ODEs": a tutorial and unification with no
   experiments.
6. mHC for PEFT is a NeurIPS 2026 workshop paper (AXIOM), not a main
   conference paper; xHC is a NeurIPS 2026 poster, which the research
   does not say.
7. Nickel and Kiela report no distortion and use the additive
   retraction, not the exponential map; the research's "Riemannian SGD"
   is right in form only.
8. Dates and venues the research gives all checked out otherwise (HC
   ICLR 2025; mHC Dec 2025 and ICML 2026; KromHC ICML 2026; Birkhoff
   geometry Oct 2026; xHC and PEFT Jul 2026; Ricci flow ICML 2026;
   geometric neural ODEs 2025; ODE-based learning Jan 2026;
   task-geometry Nov 2026).

Not found, for the user: Birkhoff's 1946 original (its statement is
taken from Sinkhorn and Knopp), Sinkhorn's 1964 full text (its theorem
likewise), the full text of the task-geometry paper (paywalled;
abstract and front matter read), and the "adaptive manifold curvature
regularization" paper (no such title). Nothing in the plan rests on
any of these beyond what the open sources state.
