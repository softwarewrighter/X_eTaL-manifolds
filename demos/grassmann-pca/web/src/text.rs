//! The page's prose, for a reader with new eyes. `[shown|id]` marks a
//! word that opens its plain explanation (docs/glossary.md); `**words**`
//! is bold. A test checks every mark names an idea and no sentence
//! passes a verdict. Measured numbers are put in by the page from the
//! run; the few written here are the settings of the construction.

pub const LEDE: &str = "Principal component analysis finds the few directions along which data spreads most. Its answer is not a list of numbers but a flat piece of the space, a subspace, and the set of all such pieces is a curved space of its own, the Grassmann manifold. This page climbs to the answer five ways, from the same starts at the same rate, and counts the steps.";

pub const HINT: &str = "New to this? A word with a dotted underline opens a plain explanation when you click it (or press Enter on it); click again to close it. A number such as 3.1e-16 is 3.1 times ten to the power -16: zero but for the computer's rounding. The three-dimensional picture turns when you drag it, press the arrow keys once it has the focus, or swipe; the buttons choose the step, the gap and the start. Turning and choosing change no number.";

pub const QUESTION: [&str; 3] = [
    "When what a model learns is a direction, or a plane of directions, does it matter how a step moves it?",
    "Finding the top principal directions of data is the oldest such problem: the answer is a plane, not a point, and any two perpendicular arrows in that plane describe it equally well. A step that changes the arrows but not the plane has done nothing.",
    "So should a step be taken on the plane itself, as a point of the space of planes, or on the arrows, mending them afterward? And does it matter which of the ways of stepping on the space of planes is used?",
];

pub const BACKGROUND: [&str; 4] = [
    "The data's spread is summed up by its [covariance|covariance] A, a symmetric 6 by 6 table. Its [eigenvectors|eigenvector] are the [principal components|principal-components], and the plane of the two with the largest eigenvalues is the answer. Here A is built from chosen eigenvalues, so the answer is known before any step.",
    "A plane through the origin in 6 dimensions is held by a 6 by 2 matrix Y whose two columns are [orthonormal|orthonormal]: unit length, at right angles. Any other such pair in the same plane is another Y for the same plane. The set of all these planes is the [Grassmann manifold|stiefel-grassmann] Gr(6, 2), of p(n - p) = 2 times 4 = 8 dimensions (each of the plane's 2 directions can tilt toward each of the 4 it leaves out); the set of the pairs themselves is the Stiefel manifold.",
    "The answer makes tr(Y'AY), the spread of the data within the plane, as large as it can be: 4 + 3 = 7 here. A [gradient|riemannian-gradient] step climbs it. How far two planes are apart is measured by their [principal angles|principal-angles], the angles at which they meet, and the distance is the square root of the sum of their squares. It does not change when the arrows inside a plane are turned, which is why it is the measure used throughout.",
    "How hard the problem is depends on the [eigengap|eigengap]: how far the third eigenvalue is below the second. Three are tried, the third eigenvalue 2.7, 2 or 1 under the second's 3: the gaps 0.3 (narrow), 1 (middle) and 2 (wide).",
];

pub const RATIONALE: [&str; 2] = [
    "If a step works on the arrows, part of it turns the arrows inside their own plane and moves nothing, and nothing keeps them orthonormal unless something mends them. If it works on the plane, it keeps only the part of the gradient that tilts the plane (the [horizontal part|horizontal-space]) and moves along the space of planes.",
    "Edelman, Arias and Smith (1998) wrote down the steps on the Grassmann manifold, and Bendokat, Zimmermann and Absil's handbook (2023) the formulas used here. The first paper also reports, on its own small example, that a flat method whose directions are mended by re-orthonormalizing converges about as fast as one that follows the manifold. This page measures the same question on a covariance whose answer is known.",
];

pub const PURPOSE: [&str; 3] = [
    "It tests a hypothesis written before the run (H5): when what is learned is a subspace, a step that moves the subspace learns it in fewer steps and more reliably than a flat step on the matrix, and which step keeps it on the manifold matters little.",
    "It is part 1 of two: the exact problem, the covariance known and the gradient exact. Part 2 learns the same plane from samples, one at a time, where noise may change the picture. Nothing is trained here but the climb itself.",
    "It is not a fast PCA: a library computes the answer directly from the eigenvectors, as the program does to measure each method against it.",
];

pub const INTUITION: [&str; 2] = [
    "In three dimensions a plane through the origin is a sheet of glass pinned at its center. Tilting it toward the plane that holds the most spread is the climb; spinning it about its own perpendicular changes the arrows drawn on it but not the sheet. The picture below shows the sheet tilting toward the answer, step by step.",
    "A flat step pushes the two arrows uphill separately. Both lean toward the one direction of greatest spread, so left alone they grow and close up like scissors until the computer can no longer tell them apart: the plane they span is lost to rounding. Mending them after each step (making them orthonormal again) prevents that; stepping on the space of planes does not let it start.",
];

pub const MATHEMATICS: [&str; 6] = [
    "**Notation.** Y' is the transpose of Y (rows and columns swapped); Y'Y = I says the columns are orthonormal, I the identity; tr(M), the trace, is the sum of M's diagonal; |M| is the Frobenius norm, the square root of the sum of the squares of M's numbers. A is the covariance, n = 6 its size, p = 2 the plane's dimension.",
    "**The objective and its gradient.** f(Y) = tr(Y'AY), whose plain gradient is G = 2AY. On the Grassmann manifold the gradient is its horizontal part, (I - Y Y') G: what is left of G after its part inside the plane, which would only turn the arrows (Edelman et al. equation 70; the handbook's section 3.3).",
    "**The five steps, at the rate lr = 0.1.** The flat step: Y + lr G, nothing more. The flat step repaired: Y + lr G, then Gram-Schmidt on its columns (each column made unit length and at right angles to those before it). The Riemannian step with the QR retraction: Y + D with D = lr times the horizontal part, then Gram-Schmidt (QR is the name of that factoring, Q the orthonormal columns it gives). The Riemannian step by the [exponential map|exponential-map]: with the thin [SVD|svd] D = Q S V' (thin: Q has only as many columns as D), the new Y is Y V cos(S) V' + Q sin(S) V' (the handbook's equation 3.10), the exact step along the [geodesic|geodesic]; the library orthonormalizes the result afterward, which removes only rounding.",
    "**[Conjugate gradient|conjugate-gradient] on the manifold** (Edelman et al. section 3.3). Each direction mixes in the one before, so a step does not undo the progress of the last. Each step goes along a direction H as far as a line search says (the [line search|line-search] maximizes f along the geodesic). The next direction is the new gradient plus gamma times the old direction carried to the new point by [parallel transport|parallel-transport]; gamma = <G_new - tG_old, G_new> / <G_old, G_old>, where <M, N> is the sum of the products of matching entries, with tG_old the old gradient carried along (the rule of Polak and Ribiere, after its authors). It starts afresh every p(n - p) = 8 steps.",
    "**The measure.** The principal angles between Y's plane and the answer's: the angle whose cosine is a singular value of Y'Z and whose sine is the matching one of (I - Y Y') Z; the distance is the square root of the sum of the squared angles, 0 for the same plane, at most sqrt(2) pi / 2 = 2.22 for planes at right angles. A run counts as arrived when the distance is under 1e-6.",
    "**What can be lost.** The flat step's columns are not kept orthonormal, so to measure its plane the program orthonormalizes a copy. When the smaller of the columns' two singular values falls under 1e-9 of the larger (their column ratio), the second direction is lost to rounding and the distance is not read: the page then says the plane was lost. |Y'Y - I| at the end says how far each method's columns are from orthonormal.",
];

pub const EXPERIMENT: [&str; 4] = [
    "The covariance: eigenvalues 4 and 3, then c times 1, 0.6, 0.4 and 0.2 with c = 2.7, 2 or 1 (the three gaps), its eigenvectors a seeded rotation (seed 41). The starts: five random planes (seeds 1 to 5, drawn by the repository's own Kit library). The budget: 200 steps. The rate, 0.1, a round value set before the run at which every method was stable on the middle gap, not tuned, and kept for all; then, because the same rate is not the same step, the repaired flat step and the QR retraction run again on the middle gap at 0.05, 0.2 and 0.4.",
    "Written before the run (H5): counts for, every step held to the manifold reaches the plane and the flat step with no repair does not or takes clearly more steps, the exponential map and the QR retraction within the seeds' spread of each other; counts against, the flat step repaired reaches the plane in as few steps as the Riemannian ones (then the manifold's machinery adds cost and nothing else).",
    "The control: 1000 random planes (seeds 101 to 1100), whose distance to the answer is what knowing nothing gives, so no distance is read without it.",
    "The cost: the multiplies of one step of each method, counted from the code as written (analytical, not timed): a product of an a by b and a b by c matrix costs abc; Matrix's Gram-Schmidt, run twice on the columns, 2np(p - 1) + 3np; its SVD by one-sided Jacobi (a method that turns pairs of columns until they are at right angles; one sweep turns every pair once), counted at 3 sweeps (an assumption: Jacobi stops when the columns are orthogonal, and the program does not count its sweeps). Divisions are counted with the multiplies; additions, square roots, cosines and sines are not. The measurement of the distance is not counted.",
];

pub const RUN: [&str; 1] = [
    "Nothing is trained but the climbs: 75 of them (5 methods, 3 gaps, 5 starts) of up to 200 steps, then 30 more for the rates, run by X_eTaL in this page, one gap or rate at a time after the page is drawn. One step is worked in full first, and the plane in three dimensions shows the exponential map's climb on a 3 by 3 covariance (eigenvalues 3, 2 and 1).",
];

pub const ANALYSIS: [&str; 3] = [
    "Read the table by method: the fewest and the most steps over the five starts for each gap (over 200 means the budget ran out), the largest |Y'Y - I| at the end and the starts on which the plane was lost; the table after it, what the steps cost.",
    "Conjugate gradient's curves level off around 1e-8, wandering at times up toward 1e-6 (steps to 1e-6 counts the first arrival), rather than going on down to rounding. Its line search compares values of f, and near the top f changes with the square of the distance: once the distance is about 1e-8, the changes are about 1e-16 of f, the computer's rounding, and the search can no longer tell which way is up. This is a reading of the curves, not a separate measurement; a line search that compares slopes instead of values might not stop there (not tried here).",
    "Against what was written before the run. For: the unrepaired flat step lost its plane on all 15 starts (on the middle and wide gaps after first coming within 1e-6, its plane the repaired one's until then), and the exponential map and the QR retraction were within one step of each other on every start. Not as written: on the narrow gap the two Riemannian steps did not arrive on every start within the 200 steps (only conjugate gradient did), so the clause that every step held to the manifold reaches the plane holds on the middle and wide gaps only. Not against: the repaired flat step took more steps than the Riemannian ones on every gap (83 to 113 against 51 to 70 on the middle), and still did with each at its fewest on the rate grid (41 to 56 at 0.4 against 24 to 33 at 0.2). Counted in multiplies, the QR retraction and the repaired step overlap on the middle gap, and the exponential map costs more than either.",
];

pub const EXTENSION: [&str; 3] = [
    "The same rate does not mean the same step: the repaired flat step's move of the plane is the Riemannian step's shrunk by about (I + 2 lr Y'AY)^-1 (this page's reading of the algebra, not measured as such). It would let the repaired step take larger rates, as the rate table shows it does at 0.4, where the QR retraction no longer arrives. The table is a grid of four rates on one gap, not a search for each method's own rate: the repaired step was still taking fewer steps at 0.4, the grid's edge, so a larger rate might narrow the difference.",
    "Newton's method on the Grassmann manifold (Edelman et al. section 4.8) converges faster still near the answer, at the cost of a linear solve each step; it is not run here.",
    "Part 2 asks the same question with noise: the plane learned from samples streamed one at a time, Oja's rule (which turns out to be the Riemannian step with nothing to put it back on the manifold) against the same step retracted, by the QR retraction and by the exponential map, and the repaired flat step. It is a second page: part 2.",
];

pub const SUMMARY: [&str; 2] = [
    "The plane of the top two principal directions was climbed to five ways. The table and the per-start curves above say how many steps each took on each gap, whether its columns stayed orthonormal, whether its plane survived, and what the steps cost in multiplies; the rate table says how the repaired flat step and the QR retraction fare at other rates.",
    "On the exact problem, stepping on the space of planes took fewer steps than mending the arrows, at one rate and at each one's fewest on a grid of four; the two ways of stepping on it differed by at most one step; the arrows left unmended lost their plane every time; on the narrow gap only conjugate gradient arrived on every start. In multiplies the cheapest Riemannian step and the mended flat step overlap. Part 2 asks whether that holds with noise.",
];

pub const NEXT: [&str; 3] = [
    "Part 2: the same plane learned from samples, where the step's geometry meets noise.",
    "The verdict on H5, both parts read together, is in the repository's record of experiments.",
    "The pages after these use the same words of the Manifold library for networks' layers (topology-and-dimension) and for low-rank weight updates (geometric-weight-updates).",
];

pub const CODE: [&str; 2] = [
    "How to read it: X_eTaL evaluates right to left; a name with a colon is a library's: mx: Matrix and ch: Check, X_eTaL-libraries'; mf: Manifold and kt: Kit, this repository's. The g_rassmann words are Manifold's, after the handbook and Edelman et al.; principal angles are asked of the general Matrix library, and written in Manifold until it has them.",
    "The page runs the program's core with one line per array it shows; the command line runs the same core and then its checks.",
];

pub fn all() -> Vec<&'static str> {
    let mut v = vec![LEDE, HINT];
    for group in [&QUESTION[..], &BACKGROUND[..], &RATIONALE[..], &PURPOSE[..], &INTUITION[..], &MATHEMATICS[..], &EXPERIMENT[..], &RUN[..], &ANALYSIS[..], &EXTENSION[..], &SUMMARY[..], &NEXT[..], &CODE[..]] {
        v.extend_from_slice(group);
    }
    v
}
