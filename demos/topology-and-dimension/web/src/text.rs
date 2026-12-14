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
    "A [flow|neural-ode] here is a small network used as a [vector field|vector-field]: at every point an arrow v(z) = W2 tanh(W1 z + b1) + b2, and each point is carried along the arrows by 10 [Euler steps|flow-integrator], z -> z + 0.1 v(z). The exact flow can be run backward, so it bends the rings without cutting them; its 10 Euler steps can be undone only if each is small enough for its field, which the page measures.",
    "Whether a map can be undone near a point is measured by its [Jacobian determinant|jacobian-determinant] there: above 0, it can; at 0 a direction is lost; below 0 space is folded over. A step z + s v(z) is one-to-one everywhere if s times the field's largest stretch is below 1. Write |W| for the square root of the sum of the squares of W's entries, which is at least the most W stretches any direction; tanh stretches by at most 1, so |W1| |W2| is at least the field's largest stretch. The page measures s |W1| |W2|, the bound, which guarantees every step one-to-one only when it is below 1.",
    "The plane at the end is a [logistic classifier|logistic-classifier], trained together with the map on the [cross-entropy|cross-entropy] of the labels. Accuracy is measured on [held-out|held-out] points and on the whole rings. The hypothesis this page bears on, H6, says that what a layer may do to a shape (bend it, separate it, add a dimension) decides what it can learn.",
];

pub const RATIONALE: [&str; 3] = [
    "The argument (Dupont, Doucet and Teh, Augmented Neural ODEs, 2019, read at source) is topological. Suppose an invertible map of three-dimensional space put the rings on opposite sides of a plane. Undoing the map would turn the plane into a smooth sheet with one ring wholly on each side, and linked rings have no such sheet. So a flow in three dimensions whose every step can be undone must misread at least a piece of the whole rings, however it is trained; a step too large for its field can fold space, and then the argument does not hold.",
    "That is a statement about the whole rings, not about finitely many points: a smooth map can carry a finite set of points almost anywhere. So the page measures accuracy on a dense sample standing in for the whole rings too (1000 points evenly spaced round them, no noise), beside the held-out points. Even 0 wrong there would not strictly refute the argument, which is about every point of the rings; but a flow that could be undone and read all 1000 right would have to squeeze its misread piece between two neighboring points of the sample.",
    "The [augmented flow|augmented-flow] gives each point a fourth coordinate, 0 at the start, and in four dimensions linked rings can be lifted apart. The ReLU network's layers can flatten whole regions (determinant 0), so the argument does not bind it at all.",
];

pub const PURPOSE: [&str; 2] = [
    "It tests part 1 of H6 as written before the run, under The experiment below.",
    "It is not a study of how to train any of these: one budget, one optimizer, one rate, nothing tuned per model.",
];

pub const INTUITION: [&str; 2] = [
    "Hold two linked rubber rings. Stretch, twist and squeeze them as you like without cutting: they stay linked, and no flat sheet slides between them. That is the flow in three dimensions.",
    "Now imagine a fourth direction, at right angles to all three. Lifting one ring a little in it carries it clear of the other without touching, as lifting a coin off a drawing of a chain frees the drawn links. That is the augmented flow. The ReLU network does something cruder: it may squash part of space flat, which no rubber can do.",
];

pub const MATHEMATICS: [&str; 5] = [
    "**Notation.** A prime is the transpose (a' is the column a laid on its side, so a'z is the sum of a's entries times z's); I is the identity matrix (1 on the diagonal, 0 elsewhere); diag(v) is the matrix with v on its diagonal and 0 elsewhere; tanh squashes any number into -1 to 1 smoothly, and max(0, u) keeps u where it is above 0 and puts 0 elsewhere.",
    "**The models.** Each is a map followed by the plane: the [logit|logit] is a'z + c for the mapped point z, read as ring 2 when above 0. The plane alone: z = x. The flow in three dimensions: z is the point after 10 steps z -> z + 0.1 v(z), with v of 5 hidden units. The flow in four: x lifted to (x, 0) first, then v in four dimensions with 4 hidden units. The ReLU network: z = max(0, W2 max(0, W1 x + b1) + b2), four units in each layer. The hidden units are chosen so that the three maps train about the same number of weights.",
    "**The loss.** The mean over the training points of log(1 + e^logit) - t logit, with t 1 for ring 2 and 0 for ring 1: the cross-entropy of a logistic classifier. Its gradient is worked back through the plane and every step, last step first, and [checked by central differences|central-differences] on the command line.",
    "**The Jacobian of a step.** For z -> z + s v(z) it is I + s W2 diag(1 - a^2) W1, where a = tanh(W1 z + b1) are the hidden values at the point. Its determinant is measured at every point of the whole rings and at every step; the table gives the smallest. A ReLU layer's Jacobian is diag(on) W, where on is 1 for a unit whose sum is above 0: its determinant is det W times the product of the on values, 0 wherever a unit is off. The first layer goes from three coordinates to four and has no determinant; its volume factor sqrt(det(J'J)) stands in.",
    "**Worked in full (analytical).** A field that turns round the z axis, v(z) = (z2, -z1, 0), stepped with s = 0.1: I + 0.1 A is the table with rows (1, 0.1, 0), (-0.1, 1, 0) and (0, 0, 1). Its determinant is 1 x (1 x 1 - 0.1 x (-0.1)) = 1.01: each step turns a tiny box and swells it by 1 percent, and can be undone.",
];

pub const EXPERIMENT: [&str; 4] = [
    "The same data for every model on a seed: 100 points per ring, noise 0.1, a quarter of them held out by a seeded order; the whole rings, 500 evenly spaced points per ring with no noise. The same budget: [Adam|adam] at the [rate|step-size] 0.05 for 1000 [epochs|epoch] over all the training points, from seeded starts. Five [seeds|seed]. The rings apart run the same way.",
    "The budget was first 300 epochs. At 300 the losses of the four-dimensional flow and of the ReLU network had not settled (their last losses up to 0.13, still falling), so it was raised to 1000 for every model before anything was recorded here. It is written down because it was chosen after a look at the runs.",
    "The [control|control]: the plane alone, which says how much of each set a plane can read with no map.",
    "Written before the run (H6, part 1). It counts for the hypothesis if the three-dimensional flow stays near the plane alone's accuracy while its maps stay invertible, the augmented flow and the ReLU network separate the linked rings on every seed, and all three separate the rings apart. It counts against if the three-dimensional flow separates the linked rings while its maps stay invertible. The word near was given no margin before the run; the reading below takes the plane alone's two thirds against the flow's 97 percent or more as not near.",
];

pub const RUN: [&str; 1] = [
    "The 40 trainings take several minutes (the flows most of it; the record gives each job's seconds), too long for a page, so a script ran them offline with this same program, up to the line that ends its model. Their records (each run's weights and its loss by epoch) are read back here, and the record names the versions of the program and the libraries that made them. The page measures every run from its weights in your browser, and can train any run again for its first 20 epochs to set the losses beside the record.",
];

pub const ANALYSIS: [&str; 1] = [
    "The accuracies, the points read wrongly and the determinants are measured. Against what was written before the run, neither condition held. For H6 needed the three-dimensional flow near the plane alone, and it read 97 percent or more of the whole rings against the plane's two thirds; it also needed the other two to separate the linked rings on every seed, and each read them all on one seed of five. Against H6 needed the three-dimensional flow to read the linked rings whole while its maps stay invertible, and it did so on no seed (3 to 30 points of 1000 wrong). What holds is the argument read narrowly: the flows in three dimensions with no fold at any point measured (four seeds of five) still misread a few points, as an invertible map must; the one that folded (seed 1, a determinant below 0 at 3 percent of the points) is not bound by the argument, and it misread 13. Where the misread points lie is a reading of the pictures, not a measurement.",
];

pub const EXTENSION: [&str; 3] = [
    "The argument forbids the three-dimensional flow from reading the whole rings without error, not from reading nearly all of them: a flow can squeeze the part it must misread into a short arc. How short that arc becomes as the budget or the field grows is measurable, and not measured here.",
    "A smaller step, or a field held during training to a stretch below 1/s (a limit on |W1| |W2|), would make every step provably one-to-one everywhere. Here the bound is only measured.",
    "Part 2, the next page, follows the rings and a Swiss roll through a network layer by layer as neighborhood graphs, with their curvature: the second half of H6.",
];

pub const SUMMARY: [&str; 2] = [
    "Two linked rings were classified by a plane after four kinds of map, at one budget, on five seeds. The tables give each model's accuracy on held-out points and on the whole rings, the points it read wrongly, and how near its maps came to losing a direction.",
    "Read against what was written before the run, neither the condition for H6 nor the one against it held: the three-dimensional flow read nearly all of the rings, but all of them on no seed; the other two read them all on one seed each. At this budget the topological limit costs the flow a few points of 1000, and training limits the other two as much.",
];

pub const NEXT: [&str; 2] = [
    "Part 2, the page after this one: a Swiss roll and these rings through a small ReLU network, each layer's neighborhood graph, its curvature, and whether it changes the way Ricci flow would, beside untrained and shuffled-label networks.",
    "Both parts are read together against H6 in the repository's record of experiments.",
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
