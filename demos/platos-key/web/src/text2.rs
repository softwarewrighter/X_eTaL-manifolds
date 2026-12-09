//! Part 2's prose, for a reader with new eyes. `[shown|id]` marks a
//! word that opens its plain explanation (docs/glossary.md); `**words**`
//! is bold. The same test as part 1's checks every mark names an idea
//! and no sentence passes a verdict. Measured numbers are put in by the
//! page from the run; the few written here are the settings.

pub const LEDE: &str = "Two small networks learn the same 24 facts on their own. One of them, the recipient (12 numbers per key), is then damaged so that it loses some facts; the other, the donor (10 numbers per key), lends its keys for those facts, carried over through one rotation and a scale. Part 2, this page: how many facts come back, under each map and each control, for five seeds, and whether it still works when the answers themselves were left out of the fit.";

pub const HINT: &str = "New to this? A word with a dotted underline opens a plain explanation when you click it (or press Enter on it); click again to close it. A number such as 4.4e-16 is 4.4 times ten to the power -16: zero but for the computer's rounding. The buttons choose the seed and the split; the three-dimensional picture turns when you drag it, press the arrow keys once it has the focus, or swipe. Choosing and turning change no number. The page runs X_eTaL once per seed, seed 1 first, then the others one after another; the table across the seeds fills as they finish.";

pub const QUESTION: [&str; 3] = [
    "If one model has lost a fact, can another model's memory of it be handed over by a single rotation?",
    "Part 1 fitted the map on keys built by formula, where the right answer was known. Here the keys are learned: two networks trained apart on the same facts, each keeping every fact as its own [key|key]. The Plato's Key post reports that, for language models, one model can be given back facts it could not answer through the other's keys turned by one rotation and a scale. This page tries that on the literate document's small networks, where everything can be measured.",
    "The test that matters is not whether some facts come back. It is whether more come back than when the map is fitted on nonsense (the [controls|control]), whether it holds across [seeds|seed], and whether it holds for facts whose answers the map did not see.",
];

pub const BACKGROUND: [&str; 4] = [
    "**The facts.** 24 facts, each a subject given to the network as a [one-hot|one-hot] list and an answer among 12; each answer belongs to two facts (fact i and fact i + 12). A network has two layers: the first turns a subject into its key (10 numbers in the donor, 12 in the recipient), the second reads an answer out of the key.",
    "**Training.** Each network starts from its own random weights and takes 1,200 steps of plain gradient descent on the [cross-entropy|cross-entropy], at rate 0.35, with [weight decay|weight-decay] 0.0001: the literate document's network and step, unchanged.",
    "**The damage.** In the recipient, the first-layer weights of the held-out facts are replaced by random numbers, so their keys are lost; the second layer, which reads answers out of keys, is left as it was (the page checks it). A fact counts when the recipient answered it right before the damage and wrong after it. The post's dark memories are facts a real model holds but does not say; here they are imitated by damage, and the page says so.",
    "**The map.** Fitted on the other 18 facts, where both networks' keys are whole: centered, the rotation from the [singular value decomposition|svd] (it is [semi-orthogonal|semi-orthogonal], 12 by 10, between the two widths), the scale the recipient's spread over the donor's. The donor's key for a held-out fact goes through it and into the damaged recipient in place of its own key.",
];

pub const RATIONALE: [&str; 2] = [
    "If two networks trained apart arrange their facts the same way up to a turn and a size, the map fitted on 18 facts carries the other 6 across, and the recipient reads them. If they arrange them in ways no turn relates, the rotation carries nothing, and only a map with more numbers ([ridge|ridge]) might. And if the map only learned where each answer sits, it carries facts whose answers it saw and nothing else: the second split holds out three whole answers to tell those apart.",
    "The comparison is held fair: the same two networks, the same damage, the same 18 fitted facts and the same readout for every map and every control; the controls get the same scale and means as the map they stand in for.",
];

pub const PURPOSE: [&str; 3] = [
    "This page is part 2 of the demo: memory transfer between two trained networks, the test of H4, a claim written before any run of this part (docs/research-questions.md): two networks trained apart on the same facts keep them as keys related by one rotation and one scale, closely enough that facts can be carried from one to the other. The networks are trained offline, by the same program, because 1,200 steps for ten networks take about half a minute; the page reads their weights back, trains each seed's first 20 steps again to check the record, and measures everything in your browser.",
    "It is built from the last two blocks of the literate document docs/platos-key.org, with the controls the document asks for: shuffled pairs, random keys, the recipient's own keys, five seeds, and a split that holds out whole answers.",
    "Every figure is [measured|measured-analytical]: the facts are made by formula, the networks are trained, and every key, map, hit and angle comes from the run.",
];

pub const INTUITION: [&str; 2] = [
    "Two people learn the same list of 24 capitals, each keeping them as places on their own mental map. Plato's Key asks whether one person's map is the other's turned and resized. If it is, a few shared landmarks give the turn, and a capital one person forgot can be read off the other's map. If the second person only remembered which country a capital belongs to, landmarks from other countries tell nothing about it.",
    "The pictures show the recipient's keys and the donor's keys carried over, in the recipient's top three [principal directions|principal-components]; a grid of facts against maps, a filled square for each fact that came back; and the two networks' keys compared without any map, as which facts are near which ([mutual nearest neighbors|mutual-neighbors]) and as the [angles between their spans|principal-angles].",
];

pub const MATHEMATICS: [&str; 6] = [
    "**Notation.** X' is X transposed; |X| is the Frobenius norm, the square root of the sum of the squares of all its numbers; I is the identity matrix and M^-1 the inverse of M. X and Y are the donor's and the recipient's keys of the 18 fitted facts, one row per coordinate and one column per fact, each centered on its own mean over those facts, mu_A and mu_B.",
    "**Recovery.** Of the held-out facts that count (right before the damage, wrong after), the share the recipient answers right through the mapped key: hits over count, reported as such, and undefined when the count is 0. The recipient's own undamaged key is the reference: by construction it gives every fact that counts.",
    "**The maps.** Plato's Key: z goes to mu_B + s R (z - mu_A), R = U V' from Y X' = U S V' and s = |Y| / |X|, with X and Y the donor's and the recipient's centered keys of the 18 fitted facts. The least-squares scale keeps R and takes trace(R' Y X') / |X|^2. Ridge takes W = Y X' (X X' + lambda I)^-1, lambda = 1 a penalty on the size of W; ridge rescaled multiplies that W by |Y| / |W X|. No alignment puts the donor's 10 numbers in the recipient's first 10 coordinates. In the top k components, P_A and P_B hold each side's top k principal directions as columns, and the map, P_B s R P_A', is fitted between the two sides' keys projected on them.",
    "**The controls.** Random rotations: R replaced by a random 12 by 10 matrix with orthonormal columns, same scale and means. Shuffled pairs: the map fitted with the donor's 18 keys paired to the wrong facts. Random keys: the recipient's mean plus random numbers of its spread, no donor at all. Each is drawn 5 times; a control's hit for a fact is the share of its draws that hit, so its hits summed over facts are an average count, such as 2.2.",
    "**Mutual k-nearest neighbors.** For each fact, its k nearest facts by the donor's keys and by the recipient's: the share in common, averaged over the 24 facts; chance is k / 23. The control shuffles the recipient's facts.",
    "**Principal angles.** Each network's centered keys over all 24 facts give each fact one number per hidden unit; read the other way, each hidden unit is a list of 24 numbers, a direction in the space of facts, and the units together span a subspace of it (at most 10 and 12 dimensions). Orthonormal bases Q_A and Q_B (the SVD cut to its numerical rank); the cosines of the angles between the spans are the singular values of Q_A Q_B'; the Grassmann distance is the length of the list of angles. Two cautions, written before the run: centered keys of n facts span at most n - 1 dimensions, so over the 18 fitted facts (17) spans of 10 and 12 dimensions would have to share at least 5 directions whatever the networks did; all 24 facts are used; and random spans of these sizes are far from orthogonal, so only agreement beyond random keys' counts.",
];

pub const EXPERIMENT: [&str; 3] = [
    "Five seeds, each a whole new run: both networks' starts, the damage, and the facts held out. Seed 1 is the literate document's own run, its held-out facts the document's (19 to 24); for the others 6 facts are drawn by the seed. The second split holds out three whole answers, drawn by the seed, so the 6 facts with those answers: no fact with a held-out answer is among the 18 the map is fitted on.",
    "Written before the run (H4, docs/research-questions.md): it counts for H4 if the rotation's recovery stands above every control's by more than their spread, on held-out facts, and holds, possibly lower, when whole answers are held out. It counts against H4 if it is within the controls' spread; or if it holds only for facts whose answers were in the fit (then the map carries answers, not representations); or if it needs ridge while the rotation fails; or if the spans agree no more than random keys'.",
    "Each seed has at most 6 facts that count, so a seed's recovery moves in steps of at least one sixth, and five seeds give a count of facts, not a smooth share; the page reports counts. The conditions above do not say over what the spread is taken; read after the run, this page takes it as the controls' range over the seeds, and says so.",
];

pub const RUN: [&str; 2] = [
    "Trained offline (train/train.sh runs the program for --seed 1 to 5, about 7 seconds each): both networks for 1,200 steps, their losses by step, the damages. The page reads those records, trains each seed's first 20 steps again from the recorded starts and checks they match, and checks the training step's gradient against central differences.",
    "Then, for each seed and split: the damage, the maps fitted on 18 facts, every map and control applied to the 6 held out, the rank sweep, the neighbors and the angles. About 5 seconds per seed on a laptop's command line, longer in a browser.",
];

pub const ANALYSIS: [&str; 2] = [
    "The record over the seeds run so far: for each map and control, hits over the count, pooled over the seeds, and each seed's hits. The sentences under each table are written from the measured numbers.",
    "What these networks can and cannot say: they are tiny, their subjects carry no features (each is one-hot), and each answer belongs to just two facts, so a network can only learn where each answer's facts go, not why. A map that carries facts only when it saw their answers is what such a network allows; whether larger models with real features behave differently is the post's question, not this page's.",
];

pub const EXTENSION: [&str; 3] = [
    "Read at source for this part (docs/papers.md): the displacement-geometry paper (Shang and others, 2026), which fits one rotation with no scale on whitened representations and compares the directions between items; on centered keys and an exact rotation and scale, its measure and this page's agree, so the page keeps the post's map. The structure-over-geometry paper (You and others, 2026), which reports that which items are near each other agrees across models far more than distances do; and its critique (Shi and others, 2026), which shows its spanning-tree overlap mostly repeats the one-nearest-neighbor overlap, which is why the page reports mutual neighbors at several k and no tree.",
    "What would come next: facts whose subjects have features (so a network can generalize to an answer it has not seen), more facts per answer, wider networks, a map fitted with whole answers held out from the start, the post's split by subject, and a control that keeps the answers but nothing else, to tell shared structure from what the labels force.",
    "What this page does not establish: anything about language models. The post's keys, 8,800 facts and 20 model pairs are out of reach here, and the dark memories it rescues are imitated by damage.",
];

pub const SUMMARY: [&str; 2] = [
    "With six facts held out and their answers among the fitted facts, the rotation carries most damaged facts back over the five seeds, far above the controls, with ridge close by; how many varies from seed to seed (the per-seed columns). With three whole answers held out, it carries none, nor does any map. The two networks' keys agree as geometry beyond the random controls, but about as far as the answers alone would make them: a fact's nearest fact is its answer's partner, and each span lies near the span of the answers. The exact counts are in the tables above, as measured.",
    "Against H4 as written before the run, the second split meets one of its conditions against: the map carries facts only when their answers were in the fit. The demo's verdict on H4 is therefore against it, at this scale (docs/experiments.md).",
];

pub const NEXT: [&str; 3] = [
    "H4's verdict and the record of both parts: docs/experiments.md, H4.",
    "Part 1, the map on constructed keys, is the other page of this demo; the link is at the top.",
    "The literate document this demo is built from, docs/platos-key.org, on GitHub; the link is in the code section below.",
];

pub const CODE: [&str; 2] = [
    "Everything the page runs, in your browser, once per seed: the core of platos-transfer.xtl, then the lines that give the page that seed's row (shown here for seed 1; the page changes the 1 in the last two lines). The command-line program is the same core followed by its printed sections and checks, for all five seeds, and the whole of every training again.",
    "How to read it: X_eTaL evaluates right to left; a name with a colon is a library's: mx: Matrix, tr: Trig and ch: Check, X_eTaL-libraries'; kt: the Kit library, this repository's. The network and its step are the document's, written out because X_eTaL-ML's Net cannot yet give a hidden layer (ask GM13); the SVD cut to its rank (GL10), the Procrustes rotation (GL11) and ridge (GM12) are written out as in part 1; mutual nearest neighbors are written out from the distances (GL1's workaround).",
];

pub fn all() -> Vec<&'static str> {
    let mut v = vec![LEDE, HINT];
    for group in [&QUESTION[..], &BACKGROUND[..], &RATIONALE[..], &PURPOSE[..], &INTUITION[..], &MATHEMATICS[..], &EXPERIMENT[..], &RUN[..], &ANALYSIS[..], &EXTENSION[..], &SUMMARY[..], &NEXT[..], &CODE[..]] {
        v.extend_from_slice(group);
    }
    v
}
