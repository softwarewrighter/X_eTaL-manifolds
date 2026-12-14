//! Part 2's prose, for a reader with new eyes, as part 1's: `[shown|id]`
//! opens a plain explanation, `**words**` is bold; the tests check every
//! mark and that no sentence passes a verdict. Measured numbers are put
//! in by the page from the run; the few written here are the settings of
//! the construction.

pub const LEDE: &str = "Part 2: do many updates share a plane, and can we tell? Thirty tasks learn their own low-rank change to the same frozen layer (its weights held fixed); ten of them were made to share a plane. The procedure that looks for a shared subspace is run on what they learned, beside tasks that share nothing and untrained updates.";

pub const HINT: &str = "New to this? A word with a dotted underline opens a plain explanation when you click it (or press Enter on it). Part 1, one update learned seven ways, is the page before this one. The three-dimensional picture turns when you drag it, press the arrow keys once it has the focus, or swipe; the buttons choose the repetition and the set. The code sits at the bottom, for those who want it.";

pub const QUESTION: [&str; 3] = [
    "When many tasks each learn their own low-rank change to the same frozen weights, do the changes share directions, and can a procedure that looks for shared directions tell when they do from when they do not?",
    "Kaushik and others (2025, The Universal Weight Subspace Hypothesis, read at source) stack the weights of many models, subtract their mean, and keep the few directions in which they spread most; for LoRA adapters (small trained low-rank changes added to a frozen network's weights, part 1's B A) they do the same to the two factors apart. They report that a few directions hold most of the spread. Two things were not found in the text read: a [control|control] (models that share nothing, or were not trained, put through the same procedure), and the object the [gauge|gauge] leaves alone, the update B A itself rather than B and A apart.",
    "This page asks their question where the answer is known before the run: ten tasks are made to share a plane, and twenty are not.",
];

pub const BACKGROUND: [&str; 4] = [
    "Each task is part 1's problem with its own true update: the same frozen 8 by 8 W0, its own Delta* = U diag(2, 1) V' of [rank|matrix-rank] 2 (diag(2, 1) the 2 by 2 matrix with 2 and 1 on its diagonal; a prime is the transpose, V' the matrix V laid on its side, rows for columns), its own 32 examples and 32 [held out|held-out]. Tasks 1 to 10 share one plane U (the same [column space|column-space] for all ten; V differs, so their updates differ); tasks 11 to 30 each have their own random plane. Each task's [low-rank update|low-rank-update] is learned by free factors, as in part 1.",
    "The procedure: write each task's update as an 8 by 8 matrix, subtract the mean of them ([centering|centering]), stand them side by side in one wide matrix, and find its [principal components|principal-components], the directions in which its columns spread most. Each direction's [share of the variance|explained-variance] says how much of the spread it holds. If the updates share a plane, two directions should hold nearly all of it, and span the shared plane.",
    "How near the top two directions' plane lies to the shared plane is measured by the [principal angles|principal-angles], as in part 1: 0 for the same plane; the distance, the square root of the sum of the squared angles, is about 1.6 for a random plane in 8 dimensions. The paper's own rule keeps the fewest directions that explain a fraction tau of the variance; here tau = 0.9.",
    "The controls: tasks that share nothing, trained the same way; and untrained updates; each both twenty strong, the mixed set's size, and ten strong, the sharing set's. An update that starts at 0 (A = 0, as in part 1 and in LoRA) gives the procedure nothing to find, so the untrained updates are the same starting B with A drawn at random too. What the procedure finds in the controls is the procedure's, not the tasks'.",
];

pub const RATIONALE: [&str; 2] = [
    "A procedure that finds a few strong directions in any stack of matrices would say nothing about what the models share: eight directions in 8 dimensions explain all of the spread, and the first few explain at least their number's part of it whatever the matrices are, because they are the largest. The controls say how much the top two explain when nothing is shared, at the size of each set compared.",
    "The factors are not the update. B R and R^-1 A (R^-1 the matrix that undoes R) make the same B A, so a result about the B's alone can change when R does, though no task's update has changed. The paper's appendix says so for LoRA and analyzes the factors anyway; this page runs the procedure both ways, and once more after a random change of gauge.",
];

pub const PURPOSE: [&str; 2] = [
    "It tests the second part of H7, the hypothesis that a low-rank update is a subspace and its coefficients and that several tasks' updates share directions beyond chance only when their targets do, as written before the run: it counts for H7 if the sharing tasks' top directions lie near the shared plane and explain clearly more than the controls' do; against it if the tasks that share nothing or the untrained updates show top directions as strong.",
    "It is a toy: 30 tasks on an 8 by 8 layer, the sharing built in and exact. A result here says whether the procedure can tell sharing from its absence when the answer is known; it says nothing of whether real adapters share, which is X_eTaL-fine-tuning's to study.",
];

pub const INTUITION: [&str; 2] = [
    "Picture each update's columns as arrows from the origin. The sharing tasks' arrows all lie flat on one sheet through the origin; the other tasks' arrows point every which way. Look along the directions in which the arrows spread most, and the sheet stands out, if the sharing arrows are enough of the crowd.",
    "A crowd of arrows pointing every which way still spreads more in some directions than in others, by chance. The controls show how flat a sheet chance alone draws.",
];

pub const MATHEMATICS: [&str; 4] = [
    "Task t's update is D_t = B_t A_t (8 by 8), learned as in part 1: B and A step against their gradients from B = a random plane and A = 0, at the rate 0.1 for 400 steps.",
    "**The procedure** (Kaushik et al., Algorithm 1, one layer). With T updates and their mean Dbar, M = [D_1 - Dbar, ..., D_T - Dbar] is 8 by 8T. Its left [singular vectors|svd] are the [eigenvectors|eigenvector] of C = M M', the sum over t of (D_t - Dbar)(D_t - Dbar)', an 8 by 8 matrix, and the variance along the i-th is C's eigenvalue lambda_i. Its share is lambda_i / (lambda_1 + ... + lambda_8).",
    "**The angles.** The top two directions make a plane P (two [orthonormal|orthonormal] columns); its angles to the shared plane U are the arcsines of the singular values of (I - P P') U, and the distance is sqrt(theta_1^2 + theta_2^2).",
    "**The factors.** The same with B_t alone: each is 8 by 2, so M is 8 by 2T. After a change of gauge, B_t R_t with R_t a random 2 by 2 (seeded), each update (B_t R_t)(R_t^-1 A_t) is unchanged, and so is everything the procedure finds in the updates (checked on the command line to agree to 1e-9; the check is not shown here); what it finds in the B's need not be.",
];

pub const EXPERIMENT: [&str; 4] = [
    "Five repetitions, each with its own shared plane ([seed|seed] 1000 x s for repetition s) and its own 30 tasks. Task t of repetition s draws from the seeds b + 1 to b + 9, b = 1000 x s + 10 x t: its plane (b + 1, tasks 11 to 30 only), V (b + 2), its examples (b + 3 to b + 6), the start B (b + 7), the untrained A (b + 8), the change of gauge R (b + 9). W0 is part 1's (seed 53).",
    "Nine sets per repetition: (1) the trained updates of tasks 1 to 20, ten sharing and ten not, the case the paper is about, some models sharing; (2) the ten that share; (3) the control: the trained updates of tasks 11 to 30, which share nothing; (4) the control: tasks 1 to 20 untrained; (5) tasks 1 to 20's true updates, what their examples hold; (6) tasks 1 to 20's factors B alone, the paper's way for adapters; (7) the same B after a random change of gauge; (8) and (9), the controls at the sharing set's size: the trained updates of the ten tasks 11 to 20, and tasks 1 to 10 untrained.",
    "The measures: each direction's share of the variance, the top two's together, the angles and distance from the shared plane, the fewest directions that explain 0.9; and per task, the loss and whether training came near the closest update of rank 2 (part 1's fit). The chance level: 1000 random planes against repetition 1's shared plane.",
    "Written before the run (H7): counts for, the sharing tasks' top directions near the shared plane and explaining clearly more than the controls'; counts against, the controls' as strong.",
];

pub const RUN: [&str; 2] = [
    "Training the 150 updates (30 tasks, five repetitions) takes about 12 seconds per repetition on the command line, the five run side by side: a script ran the program offline, and the page reads the records back. Everything after training runs here, in X_eTaL: the procedure on all 45 sets, the chance level, the worked example and the pictures.",
    "What made the records, and how long each job took:",
];

pub const ANALYSIS: [&str; 4] = [
    "Read the tables against the rules written before the run. The ten tasks that share a plane give two directions that hold nearly all the variance and lie within a few hundredths of the shared plane. The tasks that share nothing and the untrained updates spread theirs over five to seven directions, and their top two lie about as far from the shared plane as random planes do, at twenty and at ten. That counts for H7, part 2, at this scale.",
    "The set like the paper's, ten sharing among twenty, lies between: its top two hold more than the controls' and lie nearer the shared plane than chance, but the tasks that share nothing pull its plane away from the shared one, by different amounts in different repetitions. Its numbers are those of the true updates to a few hundredths: training reproduced what the examples hold, and the procedure reports that. The paper's rule keeps 5 directions in the mixed set, against 5 to 7 in the controls and 2 in the sharing set alone: mixed, it does not recover the two shared directions.",
    "The factors: B alone lies nearer the shared plane than the updates do, in every repetition here. After a random change of gauge, which changes no update, the B's distance moves, nearer in one repetition of five and farther in the other four (the gauge table), while the updates' numbers stay as they were. A result about B alone is partly a result about the gauge the factors happen to be in.",
    "The limits: the sharing is exact and built in, the planes are found among only 8 dimensions, and the controls are run at the two sizes compared. That the procedure tells sharing from its absence here says it can; it does not say real adapters share.",
];

pub const EXTENSION: [&str; 4] = [
    "Fewer sharing tasks among more that share nothing would say how many the procedure needs to find the shared plane; here ten of twenty brought the top two nearer the shared plane than every one of 1000 random planes, but not onto it.",
    "Tasks whose planes are near one another, not equal, are what real adapters would give if they share at all; the angles would then say how near.",
    "The plane nearest all the tasks' planes on the Grassmann manifold (a [Frechet mean|frechet-mean]) weighs each task's plane equally, whatever the size of its update, where the procedure weighs each by its size; the two could disagree on the mixed set.",
    "The same procedure with the same controls on adapters of a real model is X_eTaL-fine-tuning's (shared subspaces).",
];

pub const SUMMARY: [&str; 2] = [
    "The question was whether many tasks' low-rank updates share directions, and whether the procedure can tell when they do. Here it can: the ten sharing tasks give the shared plane and nearly all the variance in two directions; tasks that share nothing and untrained updates, twenty or ten, do not.",
    "Mixed with tasks that share nothing, the shared plane is found less nearly; and the procedure on the factors alone moves with the gauge, which the update does not. H7's part 2 counts for, at this scale, where the sharing was built in.",
];

pub const NEXT: [&str; 2] = [
    "Part 1, one update learned seven ways: free factors, a Stiefel basis and the Grassmann step reach the same plane.",
    "The verdicts on this page's hypothesis and the two before it are in the repository's record of experiments.",
];

pub const CODE: [&str; 2] = [
    "The program, shared-subspace.xtl, is the same on the command line and here: its model (the tasks, their examples, the training) up to `# -- end of the model`, then the records read back, the procedure and its measures up to `# -- end of the core`. The offline script runs the model; the page and the command line run the rest.",
    "The procedure is written out in the program (u:p_rocedure, from Matrix's s_vd of C), asked of X_eTaL-ML's Learn library, since a repository with no interest in manifolds (X_eTaL-fine-tuning's shared subspaces) needs it too. The angles are part 1's u:a_ngles (principal angles, asked of X_eTaL-libraries' Matrix); the training is X_eTaL-ML's LoRA (l_oss, g_rads, f_orward); the projections Manifold's (g_rassmannProject, g_rassmannTangent).",
];

pub fn all() -> Vec<&'static str> {
    let mut v = vec![LEDE, HINT];
    for part in [&QUESTION[..], &BACKGROUND, &RATIONALE, &PURPOSE, &INTUITION, &MATHEMATICS, &EXPERIMENT, &RUN, &ANALYSIS, &EXTENSION, &SUMMARY, &NEXT, &CODE] {
        v.extend_from_slice(part);
    }
    v
}
