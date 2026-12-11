# Manifold

The unit sphere, the Poincare ball, and the pictures of the circle,
the sphere, the torus and the Swiss roll: the distance measured along
the space, putting a point onto it, the tangent part of a vector at a
point, a step from a point along a tangent vector that stays on the
space and the arrow that undoes it, a mean that stays on the space,
how far off it a point is; the points of each space at given
coordinates of its map, for drawing it; the distortion of an
embedding's distances against the distances they should keep; and the
Grassmann manifold of subspaces (with the Stiefel manifold of their
orthonormal bases): its step, retraction, arrow, distance, principal
angles and parallel transport.

```
"mf:" u_se< "Manifold"
```

Put each library's `src/` directory on `XETAL_PATH` (`just path`
prints them; see the [README](../../../README.md)); `mf:` is the
recommended alias. Manifold uses Trig (X_eTaL-libraries) for
`tr:a_tan2`, `tr:a_sinh`, `tr:a_tanh` and `tr:a_sin`, and Matrix for
the Grassmann words (`mx:s_vd`, `mx:o_rthonormal`, `mx:m_ul`).

## How things are named

A point is a vector of Floats, in any number of dimensions; a set of
points is a matrix, one point per row. Each space has a name that
starts its functions (`s_phere`, `b_all` the Poincare ball, `c_ircle`,
`t_orus`, `r_oll` the Swiss roll), and the word after it is the same
verb for every space, so a program written for the sphere reads the
same on the ball:

| Verb | What it does |
| ---- | ------------ |
| Project | a vector put onto the space |
| Distance | the distance between two points, measured along the space |
| Distances | the same for every pair of rows of a set |
| Tangent | the part of a vector that lies along the space at a point |
| Step | from a point, along a tangent vector, staying on the space (the exponential map) |
| Arrow | the tangent vector a Step would take from one point to another (the logarithmic map) |
| Mean | the mean of a set, on the space (the Frechet or Karcher mean) |
| Off | how far a point is from the space, as a size: 0 when it is on it |
| DistancesGradient | the gradient along the space, with respect to every point of a set, of a weighted sum of the distances between its pairs: what a fit of distances steps against |
| Distortion | how badly a set on the space keeps given distances (the mean and the worst pair) |

The flat space has Distances, DistancesGradient and Distortion too
(`f_lat...`), so a fit reads the same in all three.
| Points | the points of the space at rows of coordinates of its map (for drawing it) |
| Arc, Geodesic | points along the shortest path between two points of the space (Arc on the sphere, Geodesic on the ball) |

Every result is a Float.

## The unit sphere

| Function | Type | What |
| -------- | ---- | ---- |
| `mf:s_phereProject v` | `Num a => a -> Float` | v scaled to length 1; the zero vector is refused |
| `p mf:s_phereDistance q` | `(Num a, Num b) => a -> b -> Float` | the great-circle distance, the angle between p and q in radians (0 to pi) |
| `mf:s_phereDistances P` | `Num a => a -> Float` | the great-circle distance between every pair of rows, a matrix |
| `p mf:s_phereTangent v` | `(Num a, Num b) => a -> b -> Float` | v less its part along p; two sets row by row |
| `p mf:s_phereStep v` | `(Num a, Num b) => a -> b -> Float` | the point reached from p along the tangent vector v, for v's length; two sets row by row |
| `p mf:s_phereArrow q` | `(Num a, Num b) => a -> b -> Float` | the tangent vector at p that steps to q; zero for q = p and for the opposite point |
| `p mf:s_phereRetract v` | `(Num a, Num b) => a -> b -> Float` | the cheap step (a retraction): p + v scaled back to length 1, within \|v\|^3 / 3 of Step for a small v; two sets row by row |
| `lr mf:s_phereDescend (p, g)` | `(Num a, Num b, Num c) => a -> (b, c) -> Float` | one gradient step that stays on the sphere: from p, against the plain gradient g's part along the sphere (the Riemannian gradient on the unit sphere), by Step at the rate lr; nothing repaired afterward; sets row by row |
| `s mf:s_phereFlow (p, v)` | `(Num a, Num b, Num c) => a -> (b, c) -> Float` | one step of size s of a flow held to the sphere: v cut to its tangent part at p, then Retract along s times it; sets row by row (a row of v per point) |
| `s mf:s_phereFlowBack (p, v, g)` | `(Num a, Num b, Num c, Num d) => a -> (b, c, d) -> (Float, Float)` | the gradient through one Flow step, given g at the point reached: the pair (at p, at v), row by row |
| `y mf:s_phereProjectBack g` | `(Num a, Num b) => a -> b -> Float` | the gradient through putting y onto the sphere, given g at y / \|y\|: g's part at right angles to it, over \|y\|; row by row |
| `mf:s_phereMean P` | `Num a => a -> Float` | the mean of the rows on the sphere; rows whose plain mean is zero are refused |
| `mf:s_phereOff p` | `Num a => a -> Float` | the difference between the length of p and 1, as a size |

The distance is computed as 2 atan2(|p - q|, |p + q|), which keeps its
digits near 0 and near pi, where acos of the product p.q does not; the
set's distances sum each coordinate's differences for the same reason.
The step is cos t p + sin t v / t with t the length of v, put back
onto the sphere so rounding never leaves it. The mean starts from the
plain mean put onto the sphere and takes 30 steps along the average
of the arrows to the rows; points spread over less than a hemisphere
have one mean, which the steps reach.

A gradient step on the sphere, `lr mf:s_phereDescend (p, g)`, is
`p mf:s_phereStep -lr (p mf:s_phereTangent g)`: the gradient's part
along the sphere is the Riemannian gradient (the unit sphere's metric
is the room's, restricted), and the step along it is the exponential
map, so the point never leaves the sphere. The retraction is the
cheaper step a large program might use instead; `tests/descent.xtl`
checks it agrees with Step to |v|^3 / 3, that Descend goes nowhere
along the normal and lands on the sphere, and that descent on a
Rayleigh quotient reaches the leading eigenvector Matrix finds, the
gradient checked against central differences.

A flow held to the sphere, `s mf:s_phereFlow (p, v)`, is
`p mf:s_phereRetract s * p mf:s_phereTangent v`: the step a vector
field v (say a small network's output, an arrow in the room at each
point) takes when only its part along the sphere is followed, Euler's
step and then the retraction. Training such a field needs the
gradient back through each step, `s_phereFlowBack`, and through a
final repair onto the sphere, `s_phereProjectBack`;
`tests/flow.xtl` checks both against central differences (to about
1e-10), that the tangent part is at right angles to the point, that a
step lands on the sphere and that a field along the point goes
nowhere. dynamics-explorer, part 2, trains a learned field through
them.

## The sphere, drawn, and the circle

| Function | Type | What |
| -------- | ---- | ---- |
| `mf:s_pherePoints LL` | `Num a => a -> Float` | the point of the unit sphere at each (longitude, latitude) row of LL, radians: one row (x, y, z) per row; the sphere's map |
| `(p, q) mf:s_phereArc n` | `(Num a, Num b) => (a, b) -> Int -> Float` | n + 1 points along the great circle from p to q, p first, evenly spaced; all p when q is p or its opposite |
| `mf:s_phereWires (p, m, n)` | `(Int, Int, Int) -> (Float, Float)` | the wire lines of a picture of the sphere: p parallels (the poles left out) and m meridians, each n + 1 points; (parallels, meridians), one line after another |
| `mf:c_irclePoints A` | `Num a => a -> Float` | the point of the unit circle at each angle of A, radians from the x axis: one row (x, y) per angle |

Longitude goes round the z axis from the x axis, latitude up from the
equator: a parallel is rows of one latitude, a meridian rows of one
longitude. The circle is the sphere of one dimension (the unit sphere
in two): `s_phereProject`, `s_phereDistance` and `s_phereArc` work on
its points as they stand.

## The torus

| Function | Type | What |
| -------- | ---- | ---- |
| `radii mf:t_orusPoints UV` | `(Num a, Num b) => a -> b -> Float` | the point of the torus of radii R r (`radii` is the vector `R r`: R from the middle of the hole to the middle of the tube, r the tube's) at each (u, v) row of UV, radians, u round the hole and v round the tube: ((R + r cos v) cos u, (R + r cos v) sin u, r sin v) |
| `radii mf:t_orusOff p` | `(Num a, Num b) => a -> b -> Float` | the distance from p to the circle through the middle of the tube, less r, as a size: 0 on the torus; one per row of a set |

The torus's map is the (u, v) rectangle, 0 to 2 pi each way, each
pair of opposite edges joined.

## The Swiss roll

| Function | Type | What |
| -------- | ---- | ---- |
| `mf:r_ollPoints TH` | `Num a => a -> Float` | the point of the roll at each (t, h) row of TH: (t cos t, h, t sin t); a flat sheet rolled round the y axis, t winding out, h up |
| `mf:r_ollAlong t` | `Num a => a -> Float` | the length of the spiral from its middle (t = 0) out to t, (t sqrt(1 + t^2) + asinh t) / 2: how far along the unrolled sheet the points at t lie |
| `a mf:r_ollDistance b` | `(Num a, Num b) => a -> b -> Float` | the distance along the sheet between the points at (t, h) a and b: the sheet is flat, so sqrt((along a - along b)^2 + (h_a - h_b)^2) |

The roll's map is the sheet itself, the rectangle of (`r_ollAlong t`,
h). Two points a turn apart are 2 pi apart in three dimensions and far
apart along the sheet: the classic data manifold, on which the nearest
point through the air is the wrong neighbor.

## The Poincare ball

| Function | Type | What |
| -------- | ---- | ---- |
| `mf:b_allProject p` | `Num a => a -> Float` | p kept inside the ball: as it is under the rim's radius 1 - 1e-5, else scaled to that radius (the source papers' clamp); a set row by row |
| `mf:b_allOff p` | `Num a => a -> Float` | how far p is past the rim's radius, 0 inside: what Project repairs and a test of the constraint reports; a set row by row |
| `p mf:b_allDistance q` | `(Num a, Num b) => a -> b -> Float` | the hyperbolic distance between two points inside the unit ball (the disk in two dimensions), 2 atanh of the length of q seen from p; two sets row by row |
| `mf:b_allDistances P` | `Num a => a -> Float` | the distance along the ball between every pair of rows of P, a matrix, 0 on the diagonal: 2 asinh(\|u - v\| / sqrt((1 - \|u\|^2) (1 - \|v\|^2))) |
| `p mf:b_allTangent v` | `(Num a, Num b) => a -> b -> Float` | the vector along the ball at p that stands for the plain gradient v: v (1 - \|p\|^2)^2 / 4, the gradient under the ball's metric; two sets row by row |
| `p mf:b_allStep v` | `(Num a, Num b) => a -> b -> Float` | the point reached from p along the ball in the direction of v for v's length under the ball's metric (the exponential map, Ganea et al.'s equation 12): p (+) tanh(lambda \|v\| / 2) v / \|v\|; two sets row by row; not clamped (a long step can land on the rim by rounding: Project brings it back) |
| `p mf:b_allArrow q` | `(Num a, Num b) => a -> b -> Float` | the vector at p that Step carries to q (the logarithmic map, equation 13): (2 / lambda) atanh \|w\| w / \|w\|, w = (-p) (+) q; two sets row by row |
| `(p, q) mf:b_allGeodesic n` | `(Num a, Num b) => (a, b) -> Int -> Float` | n + 1 points along the geodesic from p to q, p first, evenly spaced by the ball's distance; all p when q is p |
| `W mf:b_allDistancesGradient P` | `(Num a, Num b) => a -> b -> Float` | the gradient along the ball, with respect to each row of P, of the sum over pairs of W_ij d(P_i, P_j), a matrix the shape of P |
| `D mf:b_allDistortion P` | `(Num a, Num b) => a -> b -> Float` | the distortion of a set P inside the ball, its distances along the ball against D: the mean and the worst pair |

The ball is the inside of the unit sphere with the hyperbolic metric:
at p a vector is lambda = 2 / (1 - \|p\|^2) times as long as it looks,
so lengths grow without bound toward the rim, which is never reached;
its curvature is -1 everywhere. The formulas are Ganea, Becigneul and
Hofmann's (2018) at c = 1 with Nickel and Kiela's (2017) distance
(`docs/papers.md`). q seen from p is Mobius addition, (-p) (+) q =
((1 + 2 u.v + |v|^2) u + (1 - |u|^2) v) / (1 + 2 u.v + |u|^2 |v|^2)
with u = -p and v = q; the geodesic is p (+) (the fraction s of that
arrow, scaled the ball's way: tanh(s atanh |w|) w / |w|). Near the
middle the distance is twice the plain one; toward the rim it grows
without bound: a point at the rim's radius is about 12.2 from the
middle, as far as any can be. Drawn flat, a geodesic is an arc of a
circle meeting the rim at right angles, or a diameter. Points are kept
to the radius 1 - 1e-5 as both papers do (Project); at that radius
1 - |p|^2 is 2e-5 and keeps about eleven of sixteen digits. The ball
has no Mean yet: nothing has needed one.

## Distortion

| Function | Type | What |
| -------- | ---- | ---- |
| `D mf:d_istortion E` | `(Num a, Num b) => a -> b -> Float` | how badly the distances E of an embedding (every pair, a matrix) keep the distances D they should have: over the pairs of different points with D > 0, the mean and the worst of the fraction by which each pair is too long or too short, as a pair of Floats; 0 0 when every distance is kept |
| `D mf:d_istortionPairs E` | `(Num a, Num b) => a -> b -> Float` | the distortion of every pair, \|E / D - 1\|, as a matrix the shape of D: which pairs are stretched and which squeezed; 0 on the diagonal and where D is 0 |
| `D mf:f_itScale E` | `(Num a, Num b) => a -> b -> Float` | the one factor s that makes the mean of s E over the pairs (D > 0) equal the mean of D: for distances in different units (an angle against a length), measure the distortion of s E |
| `D mf:s_phereDistortion P` | `(Num a, Num b) => a -> b -> Float` | the distortion of a set P on the sphere (one point per row): its great-circle distances against D, the mean and the worst pair |
| `D mf:f_latDistortion P` | `(Num a, Num b) => a -> b -> Float` | the distortion of a set P in a flat space: its straight-line distances against D, the mean and the worst pair |

## Fitting an embedding

| Function | Type | What |
| -------- | ---- | ---- |
| `mf:f_latDistances P` | `Num a => a -> Float` | the straight-line distance between every pair of rows of P, a matrix, 0 on the diagonal (general: X_eTaL-libraries' by GL1, here until it lands so a fit reads the same in every space) |
| `W mf:f_latDistancesGradient P` | `(Num a, Num b) => a -> b -> Float` | the gradient with respect to each row of P of the sum over pairs of W_ij \|P_i - P_j\|: a matrix the shape of P |
| `W mf:s_phereDistancesGradient P` | `(Num a, Num b) => a -> b -> Float` | the gradient along the sphere (the tangent part at each point) of the sum over pairs of W_ij times the angle between P_i and P_j |
| `W mf:b_allDistancesGradient P` | `(Num a, Num b) => a -> b -> Float` | the gradient along the ball (the plain gradient scaled by the metric at each point) of the sum over pairs of W_ij d(P_i, P_j) |

A fit moves a set of points so that their distances along a space come
to the distances they should have: a loss of the pairwise distances,
its gradient with respect to the distances a matrix W (read as
symmetric, each pair once, the diagonal ignored), then a step along
the space against the gradient of the weighted sum of the distances:
P - lr G in the flat space, `P mf:s_phereStep -lr G` on the sphere,
`P mf:b_allStep -lr G` in the ball (then `b_allProject`). Each gradient
is checked against central differences in `tests/fit.xtl`, the ball's
at the middle and near the rim.

The measure of H1 (`docs/research-questions.md`), the same whatever
space E was measured along: a tree's distances against the
straight-line distances of a layout, or the great-circle distances
of a set on the sphere, or the ball's. Multiplying every distance by
2 gives 1 1; halving gives 0.5 0.5.

## The Grassmann manifold and the Stiefel manifold

A point of Gr(n, p), a p-dimensional subspace of n dimensions, is held
as an n by p matrix Y with orthonormal columns that span it (a point
of the Stiefel manifold); Y R for an orthogonal R holds the same
subspace, and every word gives the same subspace whichever basis it is
given. A tangent vector at Y is an n by p matrix D with Y'D = 0 (the
horizontal space). The formulas: Bendokat, Zimmermann and Absil, "A
Grassmann manifold handbook" (arXiv 2011.13699 v3), and Edelman, Arias
and Smith (SIAM J. Matrix Anal. Appl., 1998), both rows of
`docs/papers.md`.

| Function | Type | What |
| -------- | ---- | ---- |
| `mf:g_rassmannProject Y` | `Num a => a -> Float` | an orthonormal basis of the span of Y's columns (Gram-Schmidt, Matrix's `o_rthonormal`: the Q of a QR with a positive diagonal); dependent columns refused |
| `mf:g_rassmannOff Y` | `Num a => a -> Float` | the Frobenius norm of Y'Y - I: how far from orthonormal |
| `Y mf:g_rassmannTangent G` | `Float -> Float -> Float` | (I - Y Y') G, the part of G that moves the subspace (handbook 3.4): the Riemannian gradient of a function of the subspace from its plain gradient |
| `Y mf:g_rassmannStep D` | `Num a => Float -> a -> Float` | the exponential map (handbook 3.10; Edelman et al. 65): with D = Q S V', Y V cos(S) V' + Q sin(S) V', orthonormalized again |
| `Y mf:g_rassmannRetract D` | `(Num a, Num b) => a -> b -> Float` | the QR retraction: Y + D orthonormalized; agrees with the step to first order |
| `Y mf:g_rassmannAngles Z` | `Float -> Float -> Float` | the principal angles, smallest first, each from its cosine (a singular value of Y'Z) and its sine (one of (I - Y Y') Z) by the arctangent, so a small angle keeps its digits; GL12's workaround |
| `Y mf:g_rassmannDistance Z` | `Float -> Float -> Float` | the length of the vector of principal angles (handbook 5.3) |
| `Y mf:g_rassmannArrow Z` | `Float -> Float -> Float` | the logarithm (handbook Algorithm 3), the tangent vector at Y the step carries to Z; at the cut locus (an angle of pi/2) one of the shortest |
| `(Y, H, t) mf:g_rassmannTransport D` | `(Num a, Num b) => (Float, a, b) -> Float -> Float` | D carried along the geodesic from Y in the direction H for a time t (Edelman et al. 68) |
| `lr mf:g_rassmannDescend (Y, G)` | `Num a => a -> (Float, Float) -> Float` | a gradient step on the manifold: against the tangent part of G, by the step |
| `Y mf:s_tiefelTangent G` | `Float -> Float -> Float` | G - Y sym(Y'G), the Stiefel tangent part, which keeps the turns of the basis |
| `Y mf:s_tiefelRetract D` | `(Num a, Num b) => a -> b -> Float` | the QR retraction, the same map as `g_rassmannRetract` read as a basis |

Matrix's SVD gives a zero row for a singular value of 0; the logarithm
completes that factor to an orthonormal basis (Gram-Schmidt on the
identity's rows), which the alignment at the cut locus needs.

## Ricci flow on a network's neighborhood graphs

The local Ricci-flow coefficient of Hehl, von Renesse and Weber
(Neural Feature Geometry Evolves as Discrete Ricci Flow, 2025, Sec.
3.2; read at source, `docs/papers.md`): for each data point, the
correlation over a network's layers of its neighborhood's curvature
and how far its neighbors move apart at the next layer. The graphs,
their hop distances (Graphs' `s_hortest`) and the curvature (Forman's,
asked of Graphs as GL13) come from elsewhere; these two words are the
coefficient's own.

| Call | Type | What it gives |
| ---- | ---- | ------------- |
| `A mf:r_icciExpansion H` | `(Num a, Num b, Truthy c) => a -> b -> (Float, c)` | for a layer's graph A (0/1, symmetric) and the next layer's hop distances H (-1 where there is no path): each vertex's mean, over its neighbors in A, of the next layer's hops to them less 1, the paper's eta; and 1 where every neighbor was reached, 0 where one was not (the paper leaves such a vertex out) |
| `K mf:r_icciCoefficient E` | `Float -> Float -> Float` | the Pearson correlation of each column of K (a vertex's curvature, one row per layer) with the same column of E (its expansion at the next layer): negative where more positive curvature goes with more contraction, as under Ricci flow; 0 where either column does not vary |

## Examples

From `../demos/sphere.xtl` (`P` is the three axes, one per row;
`p` and `q` its first two rows):

```
      p mf:s_phereDistance q
1.5707963267948966
      v := p mf:s_phereArrow q
      v
0.0 1.5707963267948966 0.0
      p mf:s_phereStep v
0.00000000000000006123233995736766 1.0 0.0
      m := ('+ r_/ P) / 3.0
      mf:s_phereOff m
0.42264973081037427
      mf:s_phereMean P
0.5773502691896257 0.5773502691896257 0.5773502691896257
```

The plain mean of three points on the sphere lies well inside it (0.42
short of the surface); the mean on the sphere is their common
direction.

From `../demos/tour.xtl`: two points of the sphere a tenth of a radian
apart along the equator, then two a quarter turn apart; for each, the
straight line through the sphere and the great circle along it:

```
      near := mf:s_pherePoints 2 2 r_eshape 0.0 0.0 0.1 0.0
      (s_qrt '+ r_/ ((1 s_elect near) - 2 s_elect near) ^ 2.0) c_at (1 s_elect near) mf:s_phereDistance 2 s_elect near
0.09995833854135666 0.1
      far := mf:s_pherePoints (Pi / 2.0) * 2 2 r_eshape 0.0 0.0 1.0 0.0
      (s_qrt '+ r_/ ((1 s_elect far) - 2 s_elect far) ^ 2.0) c_at (1 s_elect far) mf:s_phereDistance 2 s_elect far
1.414213562373095 1.5707963267948966
```

Near, the two agree to four digits: the sphere is locally flat. Far,
they do not. The roll and the disk in the same demo: two points of the
roll one turn apart are 6.28 apart through the air and 57.8 along the
sheet; two points of the disk 0.2 apart in the plane are 0.41 apart by
the disk's distance near the middle and 2.50 near the rim.

## Tests

`../tests/sphere.xtl`: the easy cases and the hard ones (the same
point, opposite points, a zero tangent vector, a point a millionth of
a radian from its neighbor), checked with Check: a step stays on the
sphere and goes the distance; an arrow is tangent, as long as the
distance, and undone by a step; the arrows from the mean cancel.

`../tests/tour.xtl`: a point of each drawn space lies where its
definition says (circle points have length 1, the map's poles are the
poles, torus points are at the two radii and `t_orusOff` says so, the
roll's points are t from the axis and h up, `r_ollAlong`'s rate is the
spiral's speed by a central difference); an arc or a geodesic runs
from its first point to its last, on the space, evenly spaced by the
space's distance; the ball's distance agrees with the acosh form, is
symmetric, about twice the plain distance near the middle and large
near the rim; a diameter is straight and another geodesic bows toward
the middle; the distortion of kept, doubled and halved distances, a
pair left out at D = 0.

`../tests/flow.xtl`: the flow held to the sphere and its gradients,
as above.

`../tests/grassmann.xtl`: every result that is a subspace checked as a
subspace (its distance to the expected one): projecting keeps the
span; tangent vectors are horizontal and a turn of the basis has no
tangent part; the step lands on the manifold, goes as far as D is
long and does not depend on the basis; the arrow undoes the step
inside pi/2 and is right at the cut locus; a small angle (1e-8) is
found to full precision; the retraction is within |D|^2 of the step;
transport keeps vectors tangent, their lengths and inner products,
and carries the geodesic's velocity to its velocity (by central
differences); the gradient of tr(Y'AY) agrees with central
differences; descent reaches the span of the two leading eigenvectors
on the manifold; a Stiefel tangent vector has Y'D skew.

`../tests/ricci.xtl`: the expansion on a path whose next layer is a
cycle (the extra hops counted by hand), on a graph against itself (no
expansion), and with the next layer in two pieces (the vertices that
lose a neighbor marked); the coefficient against the correlation
computed term by term, -1 for a curvature that rises as the expansion
falls, 0 for a vertex whose curvature does not vary, and every value
between -1 and 1.

## Demos

- [`demos/sphere.xtl`](../demos/sphere.xtl): three points, their
  distances, a step and its arrow, the two means.
- [`demos/tour.xtl`](../demos/tour.xtl): a point of each drawn space
  from its map, and one distance along each against the straight line.

## Provenance

Written for X_eTaL-manifolds, to X_eTaL's style guide and
X_eTaL-libraries' layout, so that a part that turns out general can
move there unchanged. The formulas are the standard ones for the
sphere as a Riemannian manifold (the exponential and logarithmic maps,
the Frechet mean by fixed-point iteration), as in Absil, Mahony and
Sepulchre, Optimization Algorithms on Matrix Manifolds (2008), chapter
3. The ball's Mobius addition and its geodesic are the gyrovector
forms (Ungar, Analytic Hyperbolic Geometry, 2005; the formula read at
source in Ungar, Hyperbolic Barycentric Coordinates, AJMAA 2009,
Definition 6.1), as the hyperbolic neural networks of Ganea,
Becigneul and Hofmann (NeurIPS 2018, their equations 6 to 15) write
them at c = 1; the Swiss roll is the data manifold of Tenenbaum, de
Silva and Langford's Isomap (Science 2000, their Figure 3), in the
coordinates everyone uses. The Grassmann and Stiefel words follow
Bendokat, Zimmermann and Absil's handbook (arXiv 2011.13699 v3) and
Edelman, Arias and Smith (1998), read at source; the arctangent form
of the principal angles is this library's (the handbook takes the
arccos). Each is a row of `docs/papers.md`.
