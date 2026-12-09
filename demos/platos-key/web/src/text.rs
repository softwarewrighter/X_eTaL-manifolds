//! The page's prose, for a reader with new eyes. `[shown|id]` marks a
//! word that opens its plain explanation (docs/glossary.md); `**words**`
//! is bold. A test checks every mark names an idea and no sentence
//! passes a verdict. Measured numbers are put in by the page from the
//! run; the few written here are the constructions' own settings.

pub const LEDE: &str = "Two models trained apart keep the same facts as different lists of numbers. Plato's Key, a post of the Hazy Research group at Stanford (2026-11-25), maps one model's lists onto the other's with a single rotation and a scale, and reports that the recipient can then read facts it had lost. Part 1, this page: the map itself, fitted on constructed keys whose answer is known, against the maps it could have been.";

pub const HINT: &str = "New to this? A word with a dotted underline opens a plain explanation when you click it (or press Enter on it); click again to close it. A number such as 5.2e-16 is 5.2 times ten to the power -16: zero but for the computer's rounding. The three-dimensional pictures turn when you drag them, press the arrow keys once they have the focus, or swipe; the buttons choose the case and the map. Turning and choosing change no number.";

pub const QUESTION: [&str; 3] = [
    "If two models learned the same facts on their own, is what one keeps for a fact just a turned copy of what the other keeps?",
    "A language model holds a fact (a city's country, a person's employer) as a list of numbers inside it, its [key|key] for that fact. Two models trained apart, even of different sizes, hold the same fact as different keys. The Plato's Key post asks whether one rotation, with a scale, carries every key of one model onto the other's, and finds that through such a map a model can be given back facts it could not answer, from a model that could.",
    "Before trusting that on real models, the map should be understood where the answer is known. This page builds pairs of key sets that are, by construction, a rotation of each other, or a rotation with noise, or a mirror image, or a stretch that no rotation makes, and measures what the map recovers in each, beside the maps that could replace it.",
];

pub const BACKGROUND: [&str; 4] = [
    "**Keys as columns.** Here a set of keys is a table of numbers with one column per fact and one row per coordinate: 24 facts kept as 3 numbers each is a 3 by 24 table. The donor is the model whose keys are mapped; the recipient is the model that reads the mapped keys.",
    "**Centering and size.** [Centering|centering] takes each row's mean away, so a cloud of keys sits about zero. The size of a whole table is its [Frobenius norm|frobenius-norm]: the square root of the sum of the squares of all its numbers.",
    "**Turning and mirroring.** A [rotation or a reflection|rotation-reflection] moves points without changing any length or angle between them; together they are the [orthogonal group|orthogonal-group]. The one that carries one centered cloud nearest onto another is found by the [orthogonal Procrustes|procrustes] method, from the [singular value decomposition|svd] of the two clouds' cross product.",
    "**Fitted and held out.** Each map is fitted on 18 of the 24 facts and measured on the other 6, [held out|held-out] of the fit, so what is measured is what the map carries over, not what it memorized.",
];

pub const RATIONALE: [&str; 2] = [
    "If two models' keys differ only by a turn, a mirror and a change of size, then a map with few numbers (a rotation and one scale) should carry every key over, held-out ones included, and a map with many more numbers ([ridge regression|ridge], any linear map) should do no more. If they differ by a stretch that is not a turn, the rotation cannot follow it and ridge can. Constructed keys make each of those cases exactly, so the page can show which map recovers which case before part 2 asks which case two trained networks are in.",
    "The comparison is held fair: the same donor, the same 18 facts to fit, the same 6 to measure, the same error for every map. The rotation's restriction is the point of the method, so the page shows where it costs something as plainly as where it costs nothing.",
];

pub const PURPOSE: [&str; 3] = [
    "The demo tests H4, a claim written before any run: two networks trained apart on the same facts keep them as keys related by one rotation and one scale, closely enough that facts can be carried from one to the other. This page is part 1: exact alignment, on keys made by a formula with a known answer. It trains no model; the keys are constructed, not learned, which the figures say. Every key, every map and every error is computed by the X_eTaL program at the bottom, run in your browser when the page opened.",
    "It is built from the literate document docs/platos-key.org (Plato's Key in X_eTaL), whose blocks on centering, the two-dimensional rotation, the subspace of the top principal components (PCA) and the composition of maps are the program here, with X_eTaL-libraries' Matrix doing the singular value decomposition in place of the document's own. Part 2 trains two small networks, as the document's last two blocks do, and measures memory transfer between them with controls.",
    "The figures are marked [measured or analytical|measured-analytical]: a figure that shows only constructed points (made by formula, with no map applied) is analytical; one that shows where a map lands them, or an error, is measured, and its caption says which keys were constructed.",
];

pub const INTUITION: [&str; 2] = [
    "Picture two maps of the same city drawn by two people working apart: one drew north up, the other drew it turned and at a different size, and one may have drawn it mirrored, from the back of the paper. If those are the only differences, then a turn, a flip and a change of size, found from a few landmarks both maps show, carry every other landmark across. If one drawer also squashed the city east to west, no turn will undo that, though a general stretch fitted from the landmarks will.",
    "The pictures below show it in three dimensions: the recipient's keys, where each map sends the donor's held-out keys, and the lines from where they land to where they belong. With no alignment the donor's keys sit wherever the donor put them; Plato's Key lands them on the recipient's own when the recipient is a turn and a scale of the donor.",
];

pub const MATHEMATICS: [&str; 6] = [
    "**Notation.** X' is X transposed, its rows made columns; |X| is the Frobenius norm; trace adds a square matrix's diagonal; I is the identity matrix and M^-1 the inverse of M; an orthogonal matrix has orthonormal columns (each of length 1, each at right angles to the others).",
    "**The map.** With X the donor's centered keys and Y the recipient's (one fact per column, fitted facts only), and the singular value decomposition Y X' = U S V', the rotation is R = U V' and the scale is s = |Y| / |X|, the recipient's Frobenius norm over the donor's: the ratio of spreads. A donor key z then maps to mu_B + s R (z - mu_A), with mu_A and mu_B the two sides' means over the fitted facts. This is the post's map (it writes the scale with the same norms, recipient over donor).",
    "**Why U V'.** Among all orthogonal matrices, U V' makes the sum of squared distances from R X to Y least: the Procrustes problem. It is a rotation or a reflection, whichever fits; a fit restricted to rotations (the two-dimensional closed form below) cannot produce a reflection.",
    "**The other maps.** The least-squares scale keeps R and takes s = trace(R' Y X') / |X|^2, the scale that makes the fitted error least (least squares: the smallest sum of squared differences). Ridge takes any linear W = Y X' (X X' + lambda I)^-1, with lambda = 1 a penalty on the size of W, which shrinks it a little even when the fit could be exact. No alignment uses the donor's keys as they are.",
    "**The error.** For the 6 held-out facts, the Frobenius norm of the mapped keys less the recipient's own, over the norm of the recipient's own less its fitted mean: 0 is exact, 1 is as far off as guessing the mean, and more than 1 farther than that (no alignment, whose keys sit where the donor put them).",
    "**Subspace and chain.** In the top k [principal directions|principal-components] P_A and P_B of each side, the map is P_B s R P_A', with R fitted between the projected keys; the recipient's other directions stay at its mean. A map is [affine|affine-map], W z + b with W = s R and b = mu_B - W mu_A; two compose as W_bc W_ab z + (W_bc b_ab + b_bc), whatever the intermediate mean.",
];

pub const EXPERIMENT: [&str; 3] = [
    "The donor: 24 facts kept in three dimensions, spread 3, 1.5 and 0.7 along its axes (seed 21), its mean at (1, -2, 0.5). Five recipients made from it: a turn and a scale of 2.5; the same plus noise of spread 0.3 (seed 22); a mirror image turned and scaled; a general linear map with stretches 2.5, 1 and 0.3 (not a turn and one scale); and the turn and scale of a donor whose third coordinate is a mix of the other two, so its centered keys lie in a plane. Four maps fitted to each on facts 1 to 18, measured on 19 to 24.",
    "In the plane, the document's own example: four points, a recipient a quarter turn of them scaled by 2.5 and moved to (10, -4), two probe points not fitted; the closed-form rotation against the SVD fit, on that recipient and on a mirrored one. Then six dimensions with spreads from 3 down to 0.1 (40 facts, 30 fitted), a turn, a scale of 1.8 and noise of 0.05, the map in the top k directions for k from 1 to 6. Then three key sets A, B, C, each a turned, scaled, noisy copy of the one before with a different mean, the chain A to B to C against A to C.",
    "Written before the run (docs/research-questions.md, H4, and docs/platos-key-plan.md): every map recovers an exact turn and scale; with noise, the rotation and ridge come close and the least-squares scale carries less over, as the post reports for real models, where it underestimates the scale; the SVD fit finds the mirror image and the closed form cannot; on the general linear map, ridge recovers it and the rotation cannot, the case against H4's mechanism; on the flat donor, the SVD cut to its numerical rank still maps the held-out facts, its rotation then [semi-orthogonal|semi-orthogonal].",
];

pub const RUN: [&str; 1] = [
    "Nothing is trained on this page: each map is fitted once by formula (an SVD, a linear solve) on the 18 fitted facts and applied to the 6 held out. The pictures and the table below are that run.",
];

pub const ANALYSIS: [&str; 2] = [
    "The record of every case, every cell measured: the error of each map on the six held-out facts. The sentences under it are written from the measured numbers; they compare, with no verdict.",
    "What a constructed case can and cannot say: it shows what each map can recover when the relation between two key sets is known. It says nothing yet about which relation two trained models have; that is part 2's measurement, with controls (the recipient's own key, random rotations, shuffled pairs, random keys) and five seeds.",
];

pub const EXTENSION: [&str; 3] = [
    "The post's claim is about language models: keys at the last subject token, 20 model pairs, 8,800 facts, a fact counted as transferred when the recipient answers it through the mapped key. Its prior work is read at source in docs/papers.md: the platonic representation paper (Huh, Cheung, Wang and Isola, 2024), which measures agreement by shared nearest neighbors and fits no map; centered kernel alignment (Kornblith and others, 2019); the plain linear map between two languages' word spaces (Mikolov, Le and Sutskever, 2013), the post's ridge baseline; and Procrustes in closed form, U V' from the SVD, as Grave, Joulin and Berthet (2018) use it between word spaces.",
    "Part 2 trains the document's two small networks on 24 facts for five seeds, damages one network's keys for 6 facts, and measures how many it reads again through the other's keys under each map and each control: H4's test.",
    "What this page does not establish: that trained models' keys are related by a rotation, nor how the map behaves between keys of different widths (every case here is three dimensions to three; part 2's networks have 10 and 12). The general linear case shows what the rotation misses when they are not.",
];

pub const SUMMARY: [&str; 2] = [
    "On constructed keys, the rotation from the SVD with the ratio of spreads recovers an exact turn and scale, finds a mirror image the closed-form rotation cannot, and maps a donor that spans only a plane, with the SVD cut to its numerical rank or not: the cut decides only what a key off the plane is sent to. On a stretch that is not a turn, ridge, with many more numbers, recovers what the rotation misses. In fewer principal directions the map loses what those directions held, and maps chained through an intermediate model land with the map fitted directly.",
    "These are the cases part 2's trained networks are read against; there, with whole answers held out of the fit, no map carries a fact over.",
];

pub const NEXT: [&str; 3] = [
    "Part 2, the other page of this demo (its link is at the top): two networks trained on the same 24 facts, one damaged, the facts read again through the other's keys; every map against the recipient's own key, random rotations, shuffled pairs and random keys, for five seeds. Its result: with six facts held out the rotation gives most of them back, far above the controls; with whole answers held out no map gives any back, which H4 named in advance as a result against it.",
    "The literate document this demo is built from, docs/platos-key.org (Plato's Key in X_eTaL), on GitHub; the link is in the code section below.",
    "The other pages: representation-explorer (flat, the sphere and the disk as spaces for a representation), mhc-explorer (orthogonal and doubly stochastic mixing), and the rest in the catalog.",
];

pub const CODE: [&str; 2] = [
    "Everything the page runs, in your browser, once: the core of platos-key.xtl, then the lines that give the page each array, raveled. The command-line program is the same core followed by its printed sections and checks.",
    "How to read it: X_eTaL evaluates right to left; a name with a colon is a library's: mx: Matrix and ch: Check, X_eTaL-libraries'; kt: the Kit library, this repository's (its seeded draws). The functions written out at the top are the document's, with three workarounds for asks: the SVD cut to its rank (GL10), the Procrustes rotation (GL11), ridge regression (GM12); GL and GM name open requests to the sibling libraries X_eTaL-libraries and X_eTaL-ML.",
];

pub fn all() -> Vec<&'static str> {
    let mut v = vec![LEDE, HINT];
    for group in [&QUESTION[..], &BACKGROUND[..], &RATIONALE[..], &PURPOSE[..], &INTUITION[..], &MATHEMATICS[..], &EXPERIMENT[..], &RUN[..], &ANALYSIS[..], &EXTENSION[..], &SUMMARY[..], &NEXT[..], &CODE[..]] {
        v.extend_from_slice(group);
    }
    v
}
