//! The page's prose, for a reader with new eyes: `[shown|id]` opens a
//! plain explanation, `**words**` is bold; the tests check every mark
//! and that no sentence passes a verdict. Measured numbers are put in
//! by the page from the run.

pub const LEDE: &str = "Two rings of points in three dimensions, linked like two links of a chain, one class each. No flat sheet can have one ring on each side. Can a learned map move the points so that one can, if the map is a flow in three dimensions, the same flow given a fourth dimension, or a network that may fold space?";

pub const HINT: &str = "New to this? A word with a dotted underline opens a plain explanation when you click it (or press Enter on it). The code sits at the bottom, for those who want it.";

pub const QUESTION: [&str; 2] = [
    "Can a network that bends space smoothly, and can be undone, pull two linked rings apart?",
    "A classifier here is a map of the points followed by a plane: the plane says which side of it each mapped point is on, and so which ring. If the map is a [flow|neural-ode] in the data's own three dimensions it is an [invertible map|invertible-map], and [topology|topology] says it cannot unlink the rings. Give the flow a fourth dimension, or use a [ReLU network|relu-network] that may fold space, and that argument no longer applies. This page measures what each does at one budget.",
];

pub const BACKGROUND: [&str; 4] = [
    "[Linked rings|linked-rings]: ring 1 lies flat round the origin; ring 2 stands up through ring 1's middle. Each training point has a little noise added, and each ring is a class. As the easy case, the same rings with ring 2 moved away, apart, where a plane separates them with no map at all.",
    "A [flow|neural-ode] here is a small network used as a [vector field|vector-field]: at every point an arrow v(z) = W2 tanh(W1 z + b1) + b2, and each point is carried along the arrows by 10 [Euler steps|flow-integrator], z -> z + 0.1 v(z). A flow's map can be run backward, so it bends the rings without cutting them.",
    "Whether a map can be undone near a point is measured by its [Jacobian determinant|jacobian-determinant] there: above 0, it can; at 0 a direction is lost; below 0 space is folded over. A step z + s v(z) is one-to-one everywhere if s times the field's largest stretch is below 1. The page measures an upper limit of that stretch, s |W1| |W2|, which guarantees it only when it is below 1.",
    "The plane at the end is a [logistic classifier|logistic-classifier], trained together with the map on the [cross-entropy|cross-entropy] of the labels. Accuracy is measured on [held-out|held-out] points and on the whole rings.",
];

pub const RATIONALE: [&str; 3] = [
    "The argument (Dupont, Doucet and Teh, Augmented Neural ODEs, 2019, read at source) is topological. Suppose an invertible map of three-dimensional space put the rings on opposite sides of a plane. Undoing the map would turn the plane into a smooth sheet with one ring wholly on each side, and linked rings have no such sheet. So a flow in three dimensions whose every step can be undone must misread at least a piece of the whole rings, however it is trained; a step too large for its field can fold space, and then the argument does not hold.",
    "That is a statement about the whole rings, not about finitely many points: a smooth map can carry a finite set of points almost anywhere. So the page measures accuracy on the whole rings too (1000 points evenly spaced round them, no noise), beside the held-out points.",
    "The [augmented flow|augmented-flow] gives each point a fourth coordinate, 0 at the start, and in four dimensions linked rings can be lifted apart. The ReLU network's layers can flatten whole regions (determinant 0), so the argument does not bind it at all.",
];

pub const PURPOSE: [&str; 2] = [
    "It tests part 1 of H6 as written before the run (docs/research-questions.md). It counts for H6 if the flow in three dimensions stays near what a plane alone does on the input while its maps stay invertible, and the other two separate the linked rings on every seed. It counts against H6 if the three-dimensional flow separates the linked rings while its maps stay invertible.",
    "It is not a study of how to train any of these: one budget, one optimizer, one rate, nothing tuned per model.",
];

pub const INTUITION: [&str; 2] = [
    "Hold two linked rubber rings. Stretch, twist and squeeze them as you like without cutting: they stay linked, and no flat sheet slides between them. That is the flow in three dimensions.",
    "Now imagine a fourth direction, at right angles to all three. Lifting one ring a little in it carries it clear of the other without touching, as lifting a coin off a drawing of a chain frees the drawn links. That is the augmented flow. The ReLU network does something cruder: it may squash part of space flat, which no rubber can do.",
];

pub const MATHEMATICS: [&str; 4] = [
    "**The models.** Each is a map followed by the plane: the logit is a'z + c for the mapped point z, read as ring 2 when above 0. The plane alone: z = x. The flow in three dimensions: z is the point after 10 steps z -> z + 0.1 v(z), with v of 5 hidden units. The flow in four: x lifted to (x, 0) first, then v in four dimensions with 4 hidden units. The ReLU network: z = max(0, W2 max(0, W1 x + b1) + b2), four units in each layer. The hidden units are chosen so that the three maps train about the same number of weights.",
    "**The loss.** The mean over the training points of log(1 + e^logit) - t logit, with t 1 for ring 2 and 0 for ring 1: the cross-entropy of a logistic classifier. Its gradient is worked back through the plane and every step, last step first, and checked against central differences on the command line.",
    "**The Jacobian of a step.** For z -> z + s v(z) it is I + s W2 diag(1 - a^2) W1, where a = tanh(W1 z + b1) are the hidden values at the point. Its determinant is measured at every point of the whole rings and at every step; the table gives the smallest. A ReLU layer's Jacobian is diag(on) W, where on is 1 for a unit whose sum is above 0: its determinant is det W times the product of the on values, 0 wherever a unit is off. The first layer goes from three coordinates to four and has no determinant; its volume factor sqrt(det(J'J)) stands in.",
    "**Worked in full (analytical).** A field that turns round the z axis, v(z) = (z2, -z1, 0), stepped with s = 0.1: I + 0.1 A is the table with rows (1, 0.1, 0), (-0.1, 1, 0) and (0, 0, 1). Its determinant is 1 x (1 x 1 - 0.1 x (-0.1)) = 1.01: each step turns a tiny box and swells it by 1 percent, and can be undone.",
];

pub const EXPERIMENT: [&str; 4] = [
    "The same data for every model on a seed: 100 points per ring, noise 0.1, a quarter of them held out by a seeded order; the whole rings, 500 evenly spaced points per ring with no noise. The same budget: Adam at the rate 0.05 for 1000 epochs over all the training points, from seeded starts. Five seeds. The rings apart run the same way.",
    "The budget was first 300 epochs. At 300 the losses of the four-dimensional flow and of the ReLU network had not settled (up to 0.13), so it was raised to 1000 for every model before anything was recorded here. It is written down because it was chosen after a look at the runs.",
    "The [control|control]: the plane alone, which says how much of each set a plane can read with no map.",
    "Written before the run (H6). It counts for the hypothesis if the three-dimensional flow stays near the plane alone's accuracy while its maps stay invertible, the augmented flow and the ReLU network separate the linked rings on every seed, and all three separate the rings apart. It counts against if the three-dimensional flow separates the linked rings while its maps stay invertible.",
];

pub const RUN: [&str; 1] = [
    "The 40 trainings take about four minutes of one processor (the flows most of it), too long for a page, so train/train.sh ran them offline with this same program, cut after its model. Their records (each run's weights and its loss by epoch) are read back here, and data/runs.txt names the commits and the program that made them. The page measures every run from its weights in your browser, and can train any run again for its first 20 epochs to set the losses beside the record.",
];

pub const ANALYSIS: [&str; 1] = [
    "The accuracies, the points read wrongly and the determinants are measured. That the three-dimensional flow's errors fall where topology forces some is a reading of the pictures, not a measurement. The verdict on H6 is the saga review's (step topology-review).",
];

pub const EXTENSION: [&str; 3] = [
    "The argument forbids the three-dimensional flow from reading the whole rings without error, not from reading nearly all of them: a flow can squeeze the part it must misread into a short arc. How short that arc becomes as the budget or the field grows is measurable, and not measured here.",
    "A smaller step, or a field held during training to a stretch below 1/s (a limit on |W1| |W2|), would make every step provably one-to-one everywhere. Here the bound is only measured.",
    "Part 2 (step topology-graphs) follows the rings and a Swiss roll through a network layer by layer as neighborhood graphs, with their curvature: the second half of H6.",
];

pub const SUMMARY: [&str; 2] = [
    "Two linked rings were classified by a plane after four kinds of map, at one budget, on five seeds. The tables give each model's accuracy on held-out points and on the whole rings, the points it read wrongly, and how near its maps came to losing a direction.",
    "What it means for H6 is read against what was written before the run, here and in docs/experiments.md.",
];

pub const NEXT: [&str; 2] = [
    "Part 2, the page after this one: a Swiss roll and these rings through a small ReLU network, each layer's neighborhood graph, its curvature, and whether it changes the way Ricci flow would, beside untrained and shuffled-label networks.",
    "Both parts are then read together against H6 in docs/experiments.md.",
];

pub const CODE: [&str; 2] = [
    "How to read it: X_eTaL evaluates right to left; kt: is Kit, mx: Matrix, op: Optim, ch: Check. `[]N_GET` reads the records; the page puts them where it looks.",
    "The page runs the program's core with one line per array it shows; a picture adds one line for the chosen run, and training again one more. The command line runs the same core, then checks each model's gradient against central differences, the determinants against Matrix's one at a time, and two runs against their records.",
];

pub fn all() -> Vec<&'static str> {
    let mut v = vec![LEDE, HINT];
    for group in [&QUESTION[..], &BACKGROUND[..], &RATIONALE[..], &PURPOSE[..], &INTUITION[..], &MATHEMATICS[..], &EXPERIMENT[..], &RUN[..], &ANALYSIS[..], &EXTENSION[..], &SUMMARY[..], &NEXT[..], &CODE[..]] {
        v.extend_from_slice(group);
    }
    v
}
