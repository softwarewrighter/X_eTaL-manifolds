//! Part 2's prose, for a reader with new eyes, as part 1's: `[shown|id]`
//! opens a plain explanation, `**words**` is bold; the tests check every
//! mark and that no sentence passes a verdict. Measured numbers are put
//! in by the page from the run.

pub const LEDE: &str = "Part 2: the same plane, the top two principal directions of the same covariances, learned from samples that arrive one at a time, so that every step sees one noisy sample and no covariance is ever formed. Four steps on the same samples, from the same starts, at the same rate.";

pub const HINT: &str = "New to this? A word with a dotted underline opens a plain explanation when you click it (or press Enter on it). Part 1, the exact problem, is the page before this one; this page assumes its words (the plane, the Grassmann manifold, the horizontal part, the retraction, the exponential map) and opens them again where they are used.";

pub const QUESTION: [&str; 2] = [
    "When each step sees only one noisy sample, does stepping on the space of planes help more than on the exact problem?",
    "On the exact problem (part 1) the steps held to the manifold took fewer steps than the repaired flat step. With noise each step is partly wrong, and how far a method moves per step decides both how fast it learns and how much noise it keeps: the geometry might matter more, or the noise might drown it.",
];

pub const BACKGROUND: [&str; 3] = [
    "**Notation**, as in part 1: n = 6 numbers per sample, p = 2 directions in the plane; a prime is the transpose (x' is the column x laid on its side, so x x' is a 6 by 6 table); tr adds a table's diagonal; I is the identity; eta is the rate; |M| is the square root of the sum of the squares of M's numbers. A sample x is one data point, drawn from the [covariance|covariance] A of part 1: x = E diag(sqrt(lambda)) z, where E holds A's eigenvectors, lambda its eigenvalues, diag(v) the table with v on its diagonal, and z six standard normal numbers. On average x x' is A, so the sample's share of the objective, tr(Y' x x' Y) / 2, points the same way as the whole on average and differs from it in every single step.",
    "Oja's rule (Oja 1989) learns the plane from such samples: Y + eta (I - Y Y') x x' Y. Its step is exactly the sample's gradient x x'Y with its part inside the plane taken away, the [horizontal part|horizontal-space] of part 1, with nothing after it to put Y's columns back to [orthonormal|orthonormal]: the Riemannian step without the retraction. Its columns drift from orthonormal, by how much the analysis measures at each rate.",
    "The distance to the answer is part 1's Grassmann distance, the square root of the sum of the squared [principal angles|principal-angles]. With noise it does not fall to zero at a constant rate: each step's noise pushes the plane off as the average pulls it on, and the distance settles around a level set by the rate and the gap.",
];

pub const RATIONALE: [&str; 2] = [
    "Every method here takes the same sample's gradient and differs only in what it does with it: the repaired flat step adds all of it and orthonormalizes; Oja's rule adds its horizontal part and stops; the QR retraction adds the horizontal part and orthonormalizes; the exponential map follows the geodesic. Part 1 measured the same choices on the exact gradient; this measures them under noise, on the same samples.",
    "Two rates, 0.01 and 0.05, because under noise the rate decides where the distance settles, and a geometry that only matters at one rate is worth knowing about.",
];

pub const PURPOSE: [&str; 2] = [
    "It tests the second part of H5, the hypothesis that a subspace is learned in fewer steps and more reliably as a point of the Grassmann manifold than as a matrix, as written before the run: it counts for H5 if the Riemannian step's settled distance is below Oja's by more than the spread over seeds, and against it if Oja's rule is as close.",
    "It is not a streaming PCA library: the budget is 1000 samples, the rate is held fixed, and nothing is tuned.",
];

pub const INTUITION: [&str; 2] = [
    "Picture the sheet of glass of part 1 nudged by a gust with each sample: mostly toward the answer, a little at random. A step that moves the sheet further per gust gets there sooner and is also blown about more.",
    "That is why the rate decides so much here: the noise a method keeps grows with how far it moves per step. The repaired flat step, by part 1's reading of the algebra, moves the plane a little less than the Riemannian steps at the same rate, so it should arrive more slowly and wander less (the wandering is measured below; how fast each arrives is seen in the curves, not counted).",
];

pub const MATHEMATICS: [&str; 4] = [
    "**The sample's gradient.** G = x (x'Y), an n by p matrix: the gradient of tr(Y' x x' Y) / 2. Its horizontal part T = (I - Y Y') G = (x - Y Y'x)(x'Y).",
    "**The four steps at the rate eta.** The flat step repaired: Gram-Schmidt on Y + eta G. Oja's rule: Y + eta T. The QR retraction: Gram-Schmidt on Y + eta T. The [exponential map|exponential-map]: Y V cos(S) V' + U sin(S) V', for the thin [SVD|svd] eta T = U S V' (S the diagonal of the singular values), along the [geodesic|geodesic]. Oja's rule and the QR retraction differ only in the last Gram-Schmidt.",
    "**The settled distance.** The distance is recorded every 25 samples (41 readings, the start included); the settled distance is the mean of the last 10 readings, those at samples 775 to 1000, so that no one noisy reading decides. |Y'Y - I| at the end says how far Oja's columns drifted from orthonormal.",
    "**The cost.** Multiplies per sample, counted from the code as part 1's: the sample's gradient 2np, the rate np, the horizontal part 2np^2, Gram-Schmidt 2np(p - 1) + 3np, the SVD by one-sided Jacobi at 3 sweeps (an assumption), and the exponential map's step itself, 2np^2 + 2np. Worked for the repaired flat step at n = 6, p = 2: the gradient 2np = 24, the rate np = 12, Gram-Schmidt 2np(p - 1) + 3np = 24 + 36 = 60, in all 96, the analysis's figure.",
];

pub const EXPERIMENT: [&str; 3] = [
    "Part 1's covariances (the three gaps, the eigenvectors of seed 41) and starts (seeds 1 to 5). Each seed's 1000 samples are standard normal numbers drawn from the seed 1000 + the start's seed, the same for every method. Two rates, 0.01 and 0.05; 120 runs in all.",
    "Written before the run (H5, part 2): counts for, the Riemannian step's settled distance below Oja's by more than the spread over seeds, the exponential map and the QR retraction within it of each other; counts against, Oja's rule as close (it normalizes itself at small rates).",
    "The control: the same 1000 random planes as part 1, whose distance to the answer is what knowing nothing gives.",
];

pub const RUN: [&str; 1] = [
    "The 120 runs take about a minute and a half of one processor, too long for a page, so a script ran them offline with this same program, up to the line that ends its model, and their records are read back here (the record names the versions of the program and the libraries that made them). The page measures everything from the records in your browser, and any one run can be redone here and set beside its record.",
];

pub const ANALYSIS: [&str; 1] = [
    "Against what was written before the run: this counts against H5. Oja's rule settled as close as the Riemannian steps: on every gap, at both rates, Oja's rule and the QR retraction differed by less than the smallest spread over the starts. The exponential map and the QR retraction were within that spread of each other at 0.01; at 0.05 the exponential map settled a little farther than the QR retraction on every gap, by less than either one's own spread. Not foreseen: the repaired flat step settled nearest. The settled distances are measured; why they come out in this order (the repaired step's smaller move per sample) is a reading, not a measurement. At 0.05 on the narrow gap the farthest runs settled at about four fifths of the random planes' distance: at that rate the noise leaves little of the plane learned.",
];

pub const EXTENSION: [&str; 3] = [
    "A rate that falls as samples arrive (eta / t, or a schedule) lets every method's distance keep falling instead of settling; with it the methods could be compared by the samples each needs to reach a distance, which this page does not do.",
    "A rate matched by the length each method actually moves the plane per sample would separate the geometry from the step's size: the repaired flat step's shorter move is a reading of the algebra here, not a measurement.",
    "More samples per step (a mini-batch) trade noise for cost; not run.",
];

pub const SUMMARY: [&str; 2] = [
    "The plane was learned from 1000 noisy samples by four steps on the same samples, at two rates, on three gaps, five seeds each. Under noise, stepping on the space of planes and putting the result back on it settled no closer than Oja's rule, which does not put it back: the differences were smaller than the differences between starts. The repaired flat step settled nearer than the QR retraction on all 15 starts and gaps at both rates.",
    "By the test written before the run, this part counts against H5; part 1 counted for it on the exact problem. The two are read together in the repository's record of experiments.",
];

pub const NEXT: [&str; 2] = [
    "The next page, topology-and-dimension, asks what a layer may do to a shape.",
    "The verdict on H5, both parts read together, is in the repository's record of experiments.",
];

pub const CODE: [&str; 2] = [
    "How to read it: X_eTaL evaluates right to left; mf: is Manifold, mx: Matrix, kt: Kit, ch: Check. the word that reads a file of numbers (N_GET, with the quad sign before it) reads the records; the page puts them where it looks.",
    "The page runs the program's core, which reads the records and measures them, with one line per array it shows; the redone run adds one line. The command line runs the same core and then checks that two runs redone equal their records.",
];

pub fn all() -> Vec<&'static str> {
    let mut v = vec![LEDE, HINT];
    for group in [&QUESTION[..], &BACKGROUND[..], &RATIONALE[..], &PURPOSE[..], &INTUITION[..], &MATHEMATICS[..], &EXPERIMENT[..], &RUN[..], &ANALYSIS[..], &EXTENSION[..], &SUMMARY[..], &NEXT[..], &CODE[..]] {
        v.extend_from_slice(group);
    }
    v
}
