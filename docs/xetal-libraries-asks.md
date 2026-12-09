# Asks for X_eTaL-libraries

What this repository needs from
[X_eTaL-libraries](https://github.com/softwarewrighter/X_eTaL-libraries)
that is general (plan G3b: mathematics, matrices, integrators,
notation, plotting; what a repository with no interest in manifolds
would want too), reached at this repository's own pin
(`XETAL_LIBRARIES_COMMIT`, cloned into `work/xetal-libraries/`;
`../X_eTaL-libraries` is read only from here: its own plan takes
these). What is particular to manifolds is not asked for: it is
developed here in `libs/` (plan, "The functions the demos need").
Machine learning that is not about manifolds goes to
[`xetal-ML-asks.md`](xetal-ML-asks.md).

Each entry: status, kind, the ask with a minimal example in X_eTaL's
naming style (the signature wanted), which demos and steps here need
it, and the workaround in use (the expression written out in the
program where it is used, named on the demo's page). Status words as
in `xetal-ML-asks.md`: **not yet taken**, **planned**, **in
progress**, **landed**, **declined**, **blocker**.

Written 2026-11-07 (step research-foundation) from reading the
pinned libraries at 3465af3 (`work/xetal-libraries/libs/*/src`, their
export lists and doc comments): Matrix, Geometry, Graphs, Random,
Statistics, Trig, Plot, Lists, Check.

What exists at the pin and is used as it stands (no ask): Matrix's
`i_dentity`, `d_iag`, `t_race`, `m_ul`, `s_olve`, `i_nverse`, `d_et`,
`o_rthonormal`, `r_ank`, `p_roject`, `r_emainder`, `c_oordinates`,
`e_igenvalues`, `e_igenvectors`, `s_vd`, `s_ingular`, `t_runcate`;
Graphs' `w_eighted`, `u_ndirected`, `s_hortest` (the tree's distances
for the experiment kit), `l_evels`, `c_omponents`; Random's
`u_niform!`, `n_ormal!`, `s_huffle!`, `d_eal!` (seeded by `--seed`);
Statistics' `q_uantile`, `s_ummary`, `z_scores`, `c_ovariance`,
`c_orrelation`; Trig's `a_tan2`, `a_sin`, `a_cos`, the hyperbolic
functions, `h_ypot`; Plot's `s_catter`, `l_ine!`, `l_ines!`, `c_hart!`,
`l_inspace`, `f_unction!`; Lists' `r_aze`, `w_indows`, `d_eltas`;
Check.

| # | Status | Kind | Ask | Needed by | Workaround |
| - | ------ | ---- | --- | --------- | ---------- |
| GL1 | not yet taken | feature | Pairwise distances between rows in any dimension (Geometry's `ge:d_istances` takes points of the plane only): `mx:d_istances P`, the straight-line distance between every pair of rows of a matrix, `Num a => a -> Float`, a symmetric matrix with a zero diagonal; `P mx:d_istancesTo Q` for every row of P to every row of Q. Example: `mx:d_istances 3 2 r_eshape 0.0 0.0 3.0 4.0 0.0 4.0` gives `0.0 5.0 4.0 / 5.0 0.0 3.0 / 4.0 3.0 0.0` | sphere-hello (`u:c_hords`), baseline-knn, representation-explorer (`u:c_hords` for the sets' own distances and `u:o_rders`, each row's neighbor order, which `mx:d_istances` should come with; part 2's fit through Manifold's `f_latDistances`), platos-key (part 2, step platos-transfer: the squared distances between 24 keys of 10 and 12 numbers, and mutual k-nearest neighbors, each row's k nearest by `g_rade`), every demo that ranks neighbors | written out: the squared differences summed one coordinate at a time by `p_ower` (`demos/sphere-hello/sphere-hello.xtl`, `u:c_hords`), or `s_qrt '+ r_/ ((f_loat p) - f_loat q) ^ 2.0` for one pair (`u:s_traight`, manifold-tour); since step representation-hyperbolic also exported from Manifold as `mf:f_latDistances` (the same `p_ower` loop, its private `h:d_istPairs`), so that a fit of distances reads the same in the plane, on the sphere and in the ball; it moves here when this lands; in `demos/platos-key/platos-transfer.xtl` (step platos-transfer) as `u:d_istances`, from the Gram matrix (|a|^2 + |b|^2 - 2 a.b, one product in place of a loop), and `u:m_utual`, the platonic representation paper's mutual k-nearest neighbors, which `mx:d_istances` with its neighbor orders would serve |
| GL2 | not yet taken | feature | Small array words every program here rewrites: `a ls:p_airs b` (two vectors side by side as the rows of an n by 2 matrix), `n ls:e_ach v` (every item repeated n times, in order) and `n ls:t_imes v` (v whole, n times), `ls:p_olyLength M` (the length of the polyline through the rows of M, segment by segment). Lists, or a Grid library. Example: `1 2 ls:p_airs 3 4` gives `1 3 / 2 4`; `2 ls:e_ach 1 2` gives `1 1 2 2`; `2 ls:t_imes 1 2` gives `1 2 1 2` | manifold-tour (`u:p_airs`, `u:e_ach`, `u:t_imes`, `u:l_ength`); the experiment kit's data generators; every page that builds a grid of coordinates | written out in `demos/manifold-tour/manifold-tour.xtl` (four one-line functions, named on its page) |
| GL3 | not yet taken | feature | Matrix scaling to doubly stochastic, Sinkhorn's iteration (Sinkhorn 1964; Sinkhorn and Knopp 1967), with its count and its errors: `k mx:s_inkhorn M` (M positive; rows normalized then columns, k sweeps; `Num a => Int -> a -> Float`), `mx:s_inkhornErrors M` (the largest absolute row sum error and column sum error, as a pair), and the nearest orthogonal matrix, the polar factor, `mx:p_olar M` (U times V from the SVD: `(Num a) => a -> Float`; the SVD is at the pin, so this is one line there and a workaround here). Example: `3 mx:s_inkhorn 2 2 r_eshape 1.0 3.0 2.0 1.0` has row and column sums within 0.01 of 1 | mhc-explorer (steps mhc-matrices, mhc-depth): the doubly stochastic and the orthogonal mixing, and the constraint violation measured | written out where it is used, not made a Mixing function (since step mhc-matrices): `u:s_weep` (rows then columns divided by their sums) in `demos/mhc-explorer/mhc-explorer.xtl` and in `libs/Mixing/demos/sinkhorn.xtl`, and the polar factor as `(o_\ U) mx:m_ul V` from `mx:s_vd` in the explorer; Mixing keeps the measures of the constraint (`hc:s_umErrors`, `hc:s_tochasticOff`, `hc:o_rthogonalOff`); since step mhc-depth the sweep and its gradient (the pass back through every half sweep) are also private to Mixing (`h:s_inkhornBack`, used by `hc:m_ix` and `hc:m_ixBack`, which part 2 trains through), to be replaced by `mx:s_inkhorn` when this lands (the gradient would then be asked too); the page names the workaround |
| GL4 | not yet taken | feature | Integrators of dx/dt = v(x, t), one step each, taking the field as a function: `(f, h) it:e_uler (x, t)` (one Euler step of size h), `(f, h) it:r_k4 (x, t)` (one fourth-order Runge-Kutta step), both `(a -> Float -> Float) -> ...` returning the new `(x, t)`, so that `n '{ s -> (f, h) it:r_k4 s } p_ower (x0, 0.0)` is a trajectory; and `(f, h) it:p_ath (x0, n)` giving the n + 1 points as rows. An Integrators library (X_eTaL-ML's `Integrals` is a macro library for definite integrals of one variable, a different thing). Example: `({ x t -> n_eg 1 s_elect x } ... )` on the rotation `(-y, x)` for one turn stays within 1e-3 of the circle with rk4 at h = 0.1 and spirals out with Euler | dynamics-explorer (steps vector-fields and manifold-flows): every trajectory drawn, the error of each integrator | written out in the demo's program, named on its page: since step vector-fields `u:e_uler`, `u:r_k4` and `u:p_ath` in `demos/dynamics-explorer/dynamics-explorer.xtl`, taking a linear field as its matrix (`(A, s) u:r_k4 x`), since every field there is linear; the general form taking the field as a function is still the ask |
| GL5 | not yet taken | feature | A plane vector field's divergence and curl by central differences on a grid: `(f, h) fd:d_ivergence P` and `(f, h) fd:c_url P` for the field f at the rows of P (points of the plane), step h: `(a -> Float) -> Float -> a -> Float`. Example: on the rotation `(-y, x)`, divergence 0 and curl 2 at every point, within 1e-9 for h = 1e-4 | dynamics-explorer (step vector-fields): a gradient field (no curl) told from a rotation (no divergence), measured | written out: four evaluations of the field per point, `u:m_easures` in `demos/dynamics-explorer/dynamics-explorer.xtl` (since step vector-fields), at a 9 by 9 grid, against the exact values of a linear field |
| GL6 | not yet taken | feature | Plot: a vector field as arrows on a grid, `(lo, hi, n) pl:f_ield! f` (an SVG picture as `l_ine!` gives, arrows scaled to the longest), trajectories over it `pl:p_aths! (field, rows...)`, and the contours of a function of two variables `(lo, hi, n, levels) pl:c_ontours! g` (marching squares at the given levels). Example: `(-2.0 2.0, 2.0 2.0, 9) pl:f_ield! { p -> (n_eg 2 s_elect p) c_at 1 s_elect p }` draws the rotation | optimization-explorer (the contours of `(x^2 + 3 y^2) / 2` and the descent paths over them, step metric-descent); dynamics-explorer (step vector-fields) | the page draws the arrows and the contours from the numbers the program prints (the field sampled on the grid; the contours of a general function by a marching-squares function written out in the program when one is needed): presentation from printed numbers, as manifold-tour's maps are; named on the page. Since step metric-descent, optimization-explorer's bowl needs no finder: its contours are ellipses, written from their own formula (`u:c_ontour`, 49 points each) and marked analytical, and the field is the gradient at a 7 by 5 grid, drawn as arrows by the page. Since step vector-fields, dynamics-explorer's arrows (each field at a 9 by 9 grid), paths and distance charts are drawn the same way, from printed numbers; it needs no contours |
| GL7 | not yet taken | feature | The Cholesky factor and the solve by it for a symmetric positive-definite matrix, `mx:c_holesky S` and `b mx:s_olveSpd S`, for the natural-gradient step (the Fisher matrix is SPD; `mx:s_olve` by Gaussian elimination works and is twice the cost, so this is an ask of cost and of a guard, not a blocker) | optimization-explorer (step metric-training) | `mx:s_olve` at the pin (used since step metric-training on the 6 by 6 Fisher plus damping, its cost counted on the page as about 6^3 / 3 + 6^2) |
| GL8 | not yet taken | feature | Random numbers from an explicit seed, pure: `r:u_niformFrom (seed, n)` and `r:n_ormalFrom (seed, n)`, n Floats that depend on the seed and n alone (not on the run's `--seed`, nor on what was drawn before), so a data set is a function of its seed wherever it is made; Park and Miller's minimal standard (16807 modulo 2^31 - 1) or any stated generator, with Box and Muller for the normal ones. Example: `r:u_niformFrom (42, 3)` gives the same three numbers in every run | the experiment kit (every data set of `libs/Kit`), every comparison that holds its data equal across demos | written out in `libs/Kit` (`kt:u_niform`, `kt:n_ormal`, Park-Miller), named in its docs; the kit switches to Random's when it lands |
| GL9 | not yet taken | feature | A reader of labeled presets, data not code: `pr:n_umbers text` or a word in Lists, giving the numbers of a text in order with its words dropped (so `depth 4 / branching 2 / curvatures 1 0.25 0` reads as `4 2 1 0.25 0`), or better a reader that returns a name's numbers, `"rate" pr:o_f text`. `n_umbers` refuses a text with a word in it. Example: `pr:n_umbers "steps 200\nrate 50"` gives `200.0 50.0` | representation-explorer (part 2, `presets/tree.txt`: the fit's seeds, steps, rate, target and curvatures), platos-key (part 2, `presets/transfer.txt`: sizes, training, damage, draws, seeds), every demo with a preset (the schema of `docs/research-questions.md`) | written out in `demos/representation-explorer/representation-hyperbolic.xtl`: the characters of a number kept (`w_here text m_ember? "0123456789.- \n"`), the rest dropped, then `n_umbers`; so no word of a preset may hold a digit, said in the file; the same line again in `demos/optimization-explorer/optimization-explorer.xtl` (`presets/metrics.txt`, step metric-descent), the second demo to need it; and in `demos/platos-key/platos-transfer.xtl` (step platos-transfer) |
| GL10 | not yet taken | feature | A thin SVD cut to the numerical rank, in Matrix: `tol mx:s_vdRank m`, (u, s, v) as `mx:s_vd` gives them but with only the rows whose singular value is above tol times the largest, so a rank-deficient matrix (a centered matrix of fewer facts than coordinates is one) never yields zero rows taken for directions. Example: `1e-10 mx:s_vdRank 3 2 r_eshape 1.0 2.0 2.0 4.0 3.0 6.0` has one singular value and one row in u and v | platos-key (Saga 5; the PCA subspace fit and the Procrustes fit on centered keys) | written out where it is used: the count of singular values above the tolerance, then `t_ake` of that many rows of u, s and v from `mx:s_vd` (`u:r_ankCut` in `demos/platos-key/platos-key.xtl`, named on its page) |
| GL11 | not yet taken | feature | Orthogonal Procrustes, in Matrix: `b mx:p_rocrustes a`, the orthogonal (or, for different widths, semi-orthogonal) R minimizing the Frobenius norm of b - R a for a and b of one column count (R = U V' from the SVD of b a'), reflections allowed; with GL3's polar factor it is `mx:p_olar b mx:m_ul o_\ a`. Example: for a 2 by 4 a and b = a turned a quarter turn, R is that turn to 1e-12 | platos-key (Saga 5: the map between two models' keys, the subspace map, chaining) | written out in the demo's program from `mx:s_vd` (as the user's `docs/platos-key.org` does with its own SVD): `u:p_rocrustes` in `demos/platos-key/platos-key.xtl`, named on its page |
| GL12 | not yet taken | feature | Principal angles between two subspaces, in Matrix: `u mx:a_ngles y`, for u and y with orthonormal columns (n by p and n by q), the min(p, q) angles from 0 to pi/2, smallest first: the arccos of the singular values of u'y for the large angles and the arcsin of the singular values of (I - u u') y for the small ones (the cosine form loses half the digits of an angle near 0; Bjorck and Golub 1973), cosines above 1 from roundoff clamped. With it the Grassmann distance is the norm of the angles, Manifold's. Example: the plane of the first two coordinates against the same plane turned by 0.3 about the first axis in three dimensions gives 0 and 0.3 to 1e-12; against itself, 0 and 0 to 1e-15 | grassmann-pca (the angles to the true subspace, the chance control), geometric-weight-updates (the update's column space against the target's), platos-key part 2 (the spans' angles, its `u:a_ngles`) | Manifold's `g_rassmannAngles` (since step grassmann-library: the cosines from the SVD of Y'Z, the sines from that of (I - Y Y') Z, the angle by Trig's `a_tan2`), named in Manifold's docs and on each page; platos-key keeps its own `u:a_ngles` until this lands |
| GL13 | not yet taken | feature | Forman curvature of an undirected graph's edges, in Graphs: `gr:f_orman adj`, for each edge (u, v) of a 0/1 adjacency matrix 4 - deg u - deg v + 3 t(u, v), t the triangles on the edge (the augmented Forman curvature of an unweighted graph; Hehl, von Renesse and Weber, `docs/papers.md`, use a Forman curvature, whose exact form step topology-graphs checks against the paper before this is relied on), as a matrix with 0 off the edges; and a vertex's curvature as the mean of its edges'. Example: on a 4-cycle every edge is 0; on a triangle every edge is 3 | topology-and-dimension part 2 (each layer's neighborhood graph) | written out in the demo's program from Graphs' `a_djacency`, the degrees as row sums and the triangles on each edge as (adj m_ul adj) * adj (the common neighbors of its two ends), named on the page |

## Notes on the sorting

By plan G3 and CLAUDE.md rule 3: a function went here when a
repository with no interest in manifolds would want it. The three
borderline needs the plan's settled questions name keep their sorting
(the plan, "Settled questions"): Sinkhorn is general (GL3: optimal
transport and matrix scaling want it), the step that stays on a
manifold is this repository's (Manifold), and the preconditioned
optimizer step is X_eTaL-ML's (xetal-ML-asks GM4).

What was expected to be an ask and is not: Matrix's SVD, eigenvalues
and best rank-k approximation (at the pin since 3465af3, which is why
the pin was taken at HEAD: the polar factor, the singular values of a
mixing matrix and the spectral measures of H2 are one call each);
Graphs' shortest paths (the tree's distances); Trig's hyperbolic
functions (the Poincare ball).

## The ledger at the first saga's end

Checked 2026-12-01 (step lab-review) at X_eTaL-libraries' HEAD on
GitHub, 1973e9b (fetched read-only into `work/xetal-libraries`): no
function of GL1 to GL9 exists there (no `d_istances` beyond Geometry's
plane points, no Sinkhorn, integrator, field measure, field picture,
Cholesky, seeded generator or preset reader), so none is adopted and
the pin stays at 3465af3. All nine stand for the next saga, none a
blocker; the workarounds named above stay. What turned out general in
this repository's own libraries is already asked here: Mixing's
private Sinkhorn sweep (GL3), Manifold's `f_latDistances` (GL1), Kit's
seeded generator (GL8); nothing else in Manifold, Mixing or Kit would
be wanted by a repository with no interest in manifolds (the flow held
to the sphere, `s_phereFlow`, is a step on a manifold and stays).
