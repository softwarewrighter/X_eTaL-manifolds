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
    "A sample x is one data point, 6 numbers, drawn from the [covariance|covariance] A of part 1: x = Q diag(sqrt(lambda)) z with z six standard normal numbers. On average x x' is A, so the sample's share of the objective, tr(Y' x x' Y) / 2, points the same way as the whole on average and differs from it in every single step.",
    "Oja's rule (Oja 1989) learns the plane from such samples: Y + eta (I - Y Y') x x' Y. Its step is exactly the sample's gradient x x'Y with its part inside the plane taken away, the [horizontal part|horizontal-space] of part 1, with nothing after it to put Y's columns back to [orthonormal|orthonormal]: the Riemannian step without the retraction. For small rates its columns stay near orthonormal by themselves.",
    "The distance to the answer is part 1's Grassmann distance, the length of the list of [principal angles|principal-angles]. With noise it does not fall to zero at a constant rate: each step's noise pushes the plane off as the average pulls it on, and the distance settles around a level set by the rate and the gap.",
];

pub const RATIONALE: [&str; 2] = [
    "Every method here takes the same sample's gradient and differs only in what it does with it: the repaired flat step adds all of it and orthonormalizes; Oja's rule adds its horizontal part and stops; the QR retraction adds the horizontal part and orthonormalizes; the exponential map follows the geodesic. Part 1 measured the same choices on the exact gradient; this measures them under noise, on the same samples.",
    "Two rates, 0.01 and 0.05, because under noise the rate decides where the distance settles, and a geometry that only matters at one rate is worth knowing about.",
];

pub const PURPOSE: [&str; 2] = [
    "It tests H5's part 2 as written before the run (docs/research-questions.md): it counts for H5 if the Riemannian step's settled distance is below Oja's by more than the spread over seeds, and against it if Oja's rule is as close.",
    "It is not a streaming PCA library: the budget is 1000 samples, the rate is held fixed, and nothing is tuned.",
];

pub const INTUITION: [&str; 2] = [
    "Picture the sheet of glass of part 1 nudged by a gust with each sample: mostly toward the answer, a little at random. A step that moves the sheet further per gust gets there sooner and is also blown about more.",
    "That is why the rate decides so much here: the noise a method keeps grows with how far it moves per step. The repaired flat step, by part 1's reading of the algebra, moves the plane a little less than the Riemannian steps at the same rate, so it should arrive more slowly and wander less.",
];

pub const MATHEMATICS: [&str; 4] = [
    "**The sample's gradient.** G = x (x'Y), an n by p matrix: the gradient of tr(Y' x x' Y) / 2. Its horizontal part T = (I - Y Y') G = (x - Y Y'x)(x'Y).",
    "**The four steps at the rate eta.** The flat step repaired: Gram-Schmidt on Y + eta G. Oja's rule: Y + eta T. The QR retraction: Gram-Schmidt on Y + eta T. The [exponential map|exponential-map]: Y V cos(S) V' + Q sin(S) V', for the thin SVD eta T = Q S V'. Oja's rule and the QR retraction differ only in the last Gram-Schmidt.",
    "**The settled distance.** The distance is recorded every 25 samples (41 readings, the start included); the settled distance is the mean of the last 10 readings, the last 250 samples, so that no one noisy reading decides. |Y'Y - I| at the end says how far Oja's columns drifted from orthonormal.",
    "**The cost.** Multiplies per sample, counted from the code as part 1's: the sample's gradient 2np, the rate np, the horizontal part 2np^2, Gram-Schmidt 2np(p - 1) + 3np, the SVD by one-sided Jacobi at 3 sweeps (an assumption).",
];

pub const EXPERIMENT: [&str; 3] = [
    "Part 1's covariances (the three gaps, the eigenvectors of seed 41) and starts (seeds 1 to 5). Each seed's 1000 samples are Kit's normals of seed 1000 + the seed, the same for every method. Two rates, 0.01 and 0.05; 120 runs in all.",
    "Written before the run (H5, part 2): counts for, the Riemannian step's settled distance below Oja's by more than the spread over seeds, the exponential map and the QR retraction within it of each other; counts against, Oja's rule as close (it normalizes itself at small rates).",
    "The control: the same 1000 random planes as part 1, whose distance to the answer is what knowing nothing gives.",
];

pub const RUN: [&str; 1] = [
    "The 120 runs take about a minute and a half of one processor, too long for a page, so they were run offline by train/train.sh, by this same program cut after its model, and their records are read back here (data/runs.txt names the commit and the program that made them). The page measures everything from the records in your browser, and any one run can be redone here and set beside its record.",
];

pub const ANALYSIS: [&str; 1] = [
    "The settled distances are measured; why they come out in this order (the repaired step's smaller move per sample) is a reading, not a measurement, and the verdict on H5 is the saga review's (step topology-review), with both parts in view.",
];

pub const EXTENSION: [&str; 3] = [
    "A rate that falls as samples arrive (eta / t, or a schedule) lets every method's distance keep falling instead of settling; with it the methods could be compared by the samples each needs to reach a distance, which this page does not do.",
    "A rate matched by the length each method actually moves the plane per sample would separate the geometry from the step's size: the repaired flat step's shorter move is a reading of the algebra here, not a measurement.",
    "More samples per step (a mini-batch) trade noise for cost; not run.",
];

pub const SUMMARY: [&str; 2] = [
    "The plane was learned from 1000 noisy samples by four steps on the same samples, at two rates, on three gaps, five seeds each. The tables say where each settled, seed by seed and on average, and what a step costs.",
    "What it means for H5 is read against what was written before the run, here and in docs/experiments.md.",
];

pub const NEXT: [&str; 2] = [
    "The saga's next demo, topology-and-dimension, asks what a layer may do to a shape.",
    "The review reads both parts of this demo against H5 and gives the verdict.",
];

pub const CODE: [&str; 2] = [
    "How to read it: X_eTaL evaluates right to left; mf: is Manifold, mx: Matrix, kt: Kit, ch: Check. `[]N_GET` reads the records; the page puts them where it looks.",
    "The page runs the program's core, which reads the records and measures them, with one line per array it shows; the redone run adds one line. The command line runs the same core and then checks that two runs redone equal their records.",
];

pub fn all() -> Vec<&'static str> {
    let mut v = vec![LEDE, HINT];
    for group in [&QUESTION[..], &BACKGROUND[..], &RATIONALE[..], &PURPOSE[..], &INTUITION[..], &MATHEMATICS[..], &EXPERIMENT[..], &RUN[..], &ANALYSIS[..], &EXTENSION[..], &SUMMARY[..], &NEXT[..], &CODE[..]] {
        v.extend_from_slice(group);
    }
    v
}
