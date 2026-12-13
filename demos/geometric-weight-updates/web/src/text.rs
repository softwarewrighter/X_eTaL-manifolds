//! The page's prose, for a reader with new eyes. `[shown|id]` marks a
//! word that opens its plain explanation (docs/glossary.md); `**words**`
//! is bold. A test checks every mark names an idea and no sentence
//! passes a verdict. Measured numbers are put in by the page from the
//! run; the few written here are the settings of the construction.

pub const LEDE: &str = "A common way to adapt a trained model is to leave its weights frozen and learn a small change of low rank on top of them. Such a change is a flat piece of the space of directions, a subspace, together with coefficients inside it, and the factors it is usually written with hold more than that: a freedom that changes nothing the model computes. This page learns one such change seven ways, from the same starts, and measures what each way finds.";

pub const HINT: &str = "New to this? A word with a dotted underline opens a plain explanation when you click it (or press Enter on it); click again to close it. A number such as 3.1e-16 is 3.1 times ten to the power -16: zero but for the computer's rounding. The three-dimensional picture turns when you drag it, press the arrow keys once it has the focus, or swipe; the buttons choose the step, the way and the start. Turning and choosing change no number.";

pub const QUESTION: [&str; 3] = [
    "When a model learns a change to its weights of low rank, what is it learning: two factor matrices, or a subspace and the coefficients in it?",
    "A [low-rank update|low-rank-update] is written B A: B a tall thin matrix, A a short wide one. But B A = (B R)(R^-1 A) for any invertible R, so many pairs of factors give the same change. Its [column space|column-space], the plane B's columns span, is one thing they all share.",
    "So does it matter whether the update is learned as free factors, as an orthonormal basis, or as a plane on the Grassmann manifold? Do the ways find the same plane, and is that plane what is learned?",
];

pub const BACKGROUND: [&str; 4] = [
    "The model is one layer: an 8 by 8 weight matrix W0, frozen, maps an input x of 8 numbers to an output y. A change Delta of [rank|matrix-rank] 2 is learned so that (W0 + Delta) x fits 32 example pairs, with 32 more [held out|held-out] to test it. The loss is half the mean, over the examples, of the squared length of the error.",
    "The examples were made from a known change, Delta* = U* diag(2, 1) V*', plus a little noise, so the plane the change ought to find, U*'s two columns, is known before any step. A plane through the origin in 8 dimensions is a point of the [Grassmann manifold|stiefel-grassmann] Gr(8, 2); two orthonormal columns spanning it are a point of the Stiefel manifold.",
    "How far two planes are apart is measured by their [principal angles|principal-angles]; the distance is the length of the list of angles, 0 for the same plane whatever arrows span it. With noise in the examples, the plane that fits them closest (the [least-squares|least-squares] fit of rank 2, solved directly) is not exactly U*: a way that learns well reaches the fit's plane, and from U* is as far as the fit is.",
    "The freedom in the factors is the [gauge|gauge]: B R and R^-1 A make the same B A for every invertible 2 by 2 R. Something about the factors that R changes is not something the model computes. The balance, the [Frobenius norm|frobenius-norm] of B'B - A A', is one: it says how the size is shared between B and A.",
];

pub const RATIONALE: [&str; 3] = [
    "If the plane is what is learned, the ways should agree on it whatever they do with the factors: free factors, an orthonormal basis, or the plane itself should end in the same place, their factors differing. And a way that cannot move its plane should be stuck at the loss its plane allows.",
    "If instead the factors' own path decides where the plane ends, free factors and the constrained ways would reach different planes at the same loss, and the subspace would not be what is learned.",
    "Absil, Mahony and Sepulchre's book and Boumal's (both read at source, docs/papers.md) give the Stiefel and Grassmann steps used here; the hypothesis and what would count against it were written before the run (H7, docs/research-questions.md).",
];

pub const PURPOSE: [&str; 3] = [
    "It tests H7, part 1: an update of rank r is fixed, up to the gauge, by its column space and its coefficients; free, Stiefel and Grassmann ways reach the same column space at the same loss, their factors differing; a fixed random column space stays at the loss its projection allows.",
    "It is part 1 of two. Part 2 learns 30 such updates for different tasks, ten of them made to share a plane, and asks whether the procedure that looks for a shared subspace finds it, beside tasks that share nothing and untrained updates.",
    "It is not about adapters of real models: those, LoRA on real networks and their training, are X_eTaL-fine-tuning's. The geometry of one small update is studied here.",
];

pub const INTUITION: [&str; 2] = [
    "In three dimensions an update of rank 1 is an arrow b times a row a, and its column space is the line through the origin along b. Doubling b and halving a changes the arrow but not the line nor the update: that is the gauge. The picture below shows a free arrow b and a unit arrow u, stepped on the line itself, both turning toward the line the examples were made from.",
    "The free arrow's length changes as it learns, since nothing holds it; the unit arrow keeps length 1, all of its change being a turn. If both end on the same line, it is the line, not the arrow, that was learned.",
];

pub const MATHEMATICS: [&str; 6] = [
    "**Notation.** M' is M's transpose; M'M = I says M's columns are [orthonormal|orthonormal]; |M| is the Frobenius norm. X is the 8 by 32 matrix of inputs (one per column), Y the outputs, R = Y - W0 X what W0 leaves; the loss of the update B A is L = (1/2)|(W0 + B A) X - Y|^2 with X and Y divided by sqrt 32.",
    "**The gradients** (X_eTaL-ML's LoRA library). With the output error E = (W0 + B A) X - Y and G = E X', the gradient of the whole update: dL/dB = G A' and dL/dA = B' G. Checked against central differences on the command line.",
    "**Free factors.** B and A both step against their gradients at the rate lr = 0.1: B - lr G A', A - lr B' G. Multiplying out, one step changes the balance B'B - A A' only by lr^2 (A G'G A' - B'G G'B): the parts of size lr cancel, so plain gradient descent leaves the gauge the factors start in nearly where it was.",
    "**A fixed column space** keeps B = U0 and steps A only. **The Stiefel basis** steps B along the part of its gradient tangent to the Stiefel manifold, dL/dB - B sym(B' dL/dB), sym(M) = (M + M')/2, then makes its columns orthonormal again by Gram-Schmidt (the QR [retraction|retraction]); A steps as before.",
    "**The Grassmann step** holds only the plane U. For a given U the coefficients are solved, C = U' Dls with Dls = R X' (X X')^-1 (least squares: the C that makes L smallest for that plane), and U moves along the [horizontal part|horizontal-space] of dL/dU = G C', (I - U U') G C', by the [exponential map|exponential-map] at the rate lr. Since dL/dC = 0 at the solved C, G C' is the gradient of the loss as a function of the plane alone (checked against central differences too).",
    "**A rank that grows** starts with one column and takes Grassmann steps. When the loss stalls (falls by less than 1e-4 of itself in a step), it tries adding a column: the top left [singular vector|svd] of G, the direction the whole update's gradient points most. It keeps the column if that lowers the loss by at least a threshold of itself, 0.25 or 0.01; the first column refused ends the growing; at most 4. A change of rank is a jump to another, larger manifold, not a step along one.",
];

pub const EXPERIMENT: [&str; 4] = [
    "The layer: W0 seeded normal numbers over sqrt 8 (seed 53); U* (seed 54) and V* (seed 55) seeded random planes; inputs seeded normal numbers (seed 51 to train on, 52 held out); noise 0.1 times normal numbers (seeds 56 and 57). The starts: five random planes U0 ([seeds|seed] 1 to 5) and the update 0. Every way starts from the same U0: free factors with B = U0 and A = 0; the second free start with B's columns scaled by 2 and 0.5 (the same update and plane, another gauge); the growing rank from U0's first column. Budget: 400 steps at the rate 0.1.",
    "The [controls|control]: the true plane U* held fixed with its coefficients trained (what a way that knew the plane would reach), and 1000 random planes, whose distance from U* is what knowing nothing gives.",
    "Written before the run (H7): counts for, free, Stiefel and Grassmann ways reach the same column space (angles within the starts' spread) at the same loss, their factors differing, and the fixed random column space stays at the loss its projection allows; counts against, free factors reach a different column space from the constrained ways at equal loss. Left open: the ways may differ in speed but not in the end, and a rank that grows lands on 2 only with a threshold that decides it.",
    "The measures: the loss trained on and held out; the distance from U* to the column space at each step; the distance from the fit's plane at the end; the steps to come within 0.1% of the fit's loss; the balance at the start and the end; |B'B - I|; the numbers each way trains.",
];

pub const RUN: [&str; 1] = [
    "Nothing is trained in advance: 40 runs (8 ways, 5 starts) of 400 steps, run by X_eTaL in this page, one way at a time after the page is drawn. One Grassmann step is worked in full first, then the gauge, and the picture in three dimensions shows a rank-1 update learned by free factors and by the Grassmann step.",
];

pub const ANALYSIS: [&str; 3] = [
    "Read the table by way: the losses are means over the five starts; the distances, steps and balances the smallest and largest of the five. A distance from U* of about the fit's own is where a way that learned the fit's plane ends.",
    "Here the closest plane of rank 2 is unique, so any way that reaches the fit's loss must reach its plane: agreement on the plane is what the loss requires on this problem, not a separate finding. What the measurement adds is that each way did reach it, how fast, and how different the factors are when it has.",
    "Whatever the hypothesis's verdict, it is the review's (with part 2 measured): this page reports what part 1 found.",
];

pub const EXTENSION: [&str; 3] = [
    "A two-layer model, where the loss is not a least-squares problem in the update and the closest plane need not be unique, would test the claim where it could fail; it is not run here.",
    "Real adapters scale B A by alpha / r and start with B or A at 0, as the free start here does with A; how the gauge and the start's scale change the speed of real adapters is X_eTaL-fine-tuning's to measure.",
    "Part 2 asks the shared-subspace question: 30 tasks, ten of whose true updates share a plane; the learned updates stacked and their top directions found, beside tasks that share nothing and untrained updates.",
];

pub const SUMMARY: [&str; 2] = [
    "One update of rank 2 was learned seven ways from the same starts, beside a control that knew the true plane. The table above says the loss each reached, how near the true plane and the fit's plane each ended, how many steps each took, and how the factors' gauge moved.",
    "What the numbers mean for the question, whether the subspace is what is learned, is read against what was written before the run, in the analysis above and in docs/experiments.md.",
];

pub const NEXT: [&str; 2] = [
    "Part 2: many tasks' updates, and whether their planes share directions beyond what chance and the procedure give.",
    "The review reads H5 to H7 against both parts of each demo and gives the verdicts.",
];

pub const CODE: [&str; 2] = [
    "How to read it: X_eTaL evaluates right to left; a name with a colon is a library's: mx: Matrix, tr: Trig and ch: Check, X_eTaL-libraries'; lo: LoRA, X_eTaL-ML's; mf: Manifold and kt: Kit, this repository's. The loss and the gradients are LoRA's l_oss and g_rads; the steps on the manifolds are Manifold's g_rassmann and s_tiefel words.",
    "The page runs the program's core with one line per array it shows; the command line runs the same core and then its checks.",
];

pub fn all() -> Vec<&'static str> {
    let mut v = vec![LEDE, HINT];
    for group in [&QUESTION[..], &BACKGROUND[..], &RATIONALE[..], &PURPOSE[..], &INTUITION[..], &MATHEMATICS[..], &EXPERIMENT[..], &RUN[..], &ANALYSIS[..], &EXTENSION[..], &SUMMARY[..], &NEXT[..], &CODE[..]] {
        v.extend_from_slice(group);
    }
    v
}
