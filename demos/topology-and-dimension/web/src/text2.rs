//! Part 2's prose, for a reader with new eyes, as part 1's: `[shown|id]`
//! opens a plain explanation, `**words**` is bold; the tests check every
//! mark and that no sentence passes a verdict. Measured numbers are put
//! in by the page from the run.

pub const LEDE: &str = "Part 2: what a network does to the shape of its data, layer by layer. A Swiss roll and the two linked rings of part 1 go through a small ReLU network; after each layer the page draws the points' neighborhood graph and measures its pieces, its curvature, and whether it changes the way Ricci flow would.";

pub const HINT: &str = "New to this? A word with a dotted underline opens a plain explanation when you click it (or press Enter on it). Part 1, the rings and the flows, is the page before this one. The code sits at the bottom, for those who want it.";

pub const QUESTION: [&str; 2] = [
    "As a trained network carries its data through its layers, does the shape of the data change in a way we can name, and is that change the learning's or would any network make it?",
    "Hehl, von Renesse and Weber (2025, read at source) report that, layer by layer, a trained network's data changes the way Ricci flow changes a space: where the points' neighborhood was more positively curved, it is pulled closer together at the next layer. They found it on real data with networks of 15 to 50 units per layer. This page asks the same question at a scale every number of which can be shown, and asks it beside two networks that have learned nothing about the data's shape.",
];

pub const BACKGROUND: [&str; 4] = [
    "A network's layer moves every point: the 100 training points go in as 100 points in three dimensions and come out of each layer as 100 points in eight (the layer's eight [ReLU|relu-network] units). To see the shape they make there, the page joins each point to its k nearest, a [k-nearest-neighbor graph|knn-graph], one per layer, built in all eight coordinates.",
    "Three things are read off each graph. How many [pieces|connected-component] each class's points make, which says whether a layer keeps a class whole. The share of edges that join a point of one class to one of the other, which says how far the classes are apart at that scale. And the [Forman curvature|forman-curvature] of each edge, 4 - deg u - deg v + 3 t, from the number of edges at its two ends and the triangles it is in, averaged over a point's edges to give the point's curvature.",
    "The [Ricci-flow coefficient|ricci-coefficient] ties two layers together. For each point x and each layer, eta is the mean number of hops by which x's neighbors at that layer have moved away from it in the next layer's graph (they were one hop away; 0 means they still are). The coefficient of x is the [correlation|correlation] of x's curvature with its eta over the layers. Under [Ricci flow|ricci-flow], more positive curvature goes with more contraction, so a negative coefficient is what the flow would give.",
    "A [control|control] says what the coefficient would be without learning the data's shape: the same networks untrained (their seeded starting weights), and the same networks trained to the same budget on [shuffled labels|shuffled-labels], which they learn by heart.",
];

pub const RATIONALE: [&str; 2] = [
    "A trained classifier must end with each class gathered and the classes apart: that is what reading them with one plane needs. Any network that separates classes pulls each class together, so a measure of contraction could follow the labels alone, not the data's shape. The controls are the lesson of the Plato's Key page on this site: a number that moves as much without the thing it is said to measure is not yet a measure of it.",
    "The paper used Ollivier-Ricci curvature, which needs a transport problem solved for each edge, and Forman curvature, which needs only counting; this page uses Forman's augmented form, the one the paper's coefficients are computed with in its tables, exactly from degrees and triangles (the form was checked against the paper's Sec. 2.2 and its code before it was used).",
];

pub const PURPOSE: [&str; 2] = [
    "It tests the second part of H6, the hypothesis that what a layer may do to a shape decides what it can learn, as written before any run: it counts for H6 if the coefficient is negative after training on most vertices and clearly below both controls over the seeds, and against it if it is as negative for the untrained or shuffled networks; a coefficient that depends on k more than on training leaves it open.",
    "It is a toy: 100 points, eight units per layer, six layers. The paper's networks were up to six times wider and two and a half times as deep, on real images. A result here is a result about this scale, said as one.",
];

pub const INTUITION: [&str; 2] = [
    "Picture each point holding hands with its nearest neighbors. A crowd where everyone's neighbors also hold hands with each other is tightly knit (many triangles: positive curvature); a long thin chain, or a bridge between two crowds, is loosely knit (negative). Each layer of the network moves everyone, and some held hands end up far apart.",
    "Ricci flow says: the tightly knit crowds should pull in closer and the loose chains stretch. The coefficient asks, for each person, whether in the layers where their circle was most tightly knit, their friends moved closest to them. The controls ask whether people standing in a random crowd, or sorted into teams at random, would answer the same.",
];

pub const MATHEMATICS: [&str; 4] = [
    "The network: H_0 is the points (three coordinates, padded with five zeros), and H_i = max(0, H_(i-1) W_i + b_i) for i = 1 to 6, each W_i 8 by 8 and b_i 8 numbers; the class is read from H_6 a + c by a plane (a its eight weights, c its offset), trained by the [cross-entropy|cross-entropy]. Of the 441 numbers, 401 are trained: the first layer's five rows that meet only the padded zeros are left as they start.",
    "The graph at layer l: points i and j are joined when either is among the other's k nearest in H_l. A vertex's degree deg is its number of edges; t(u, v) is the number of vertices joined to both u and v. The edge's Forman curvature is F(u, v) = 4 - deg u - deg v + 3 t(u, v), and the vertex's curvature K_l(x) is the mean of F over its edges.",
    "With d_l(x, y) the number of hops from x to y in layer l's graph, the expansion is eta_l(x) = the mean over x's neighbors y at layer l of d_(l+1)(x, y) - d_l(x, y), and d_l(x, y) = 1 for a neighbor. The coefficient of x is the correlation of K_l(x) and eta_l(x) over l = 0 to 5: the sum over l of (K_l - K mean)(eta_l - eta mean), divided by the square roots of the two sums of squares.",
    "A point some of whose neighbors cannot be reached at the next layer (the next graph in pieces) has no eta there; as in the paper's code, it is left out of the coefficient, and the page counts how many points are kept.",
];

pub const EXPERIMENT: [&str; 4] = [
    "Two data sets of 200 points: a [Swiss roll|swiss-roll] (scaled by 1/7, noise 0.05), cut into its inner and outer half; the linked rings of part 1 (noise 0.1). Half the points trained on, half [held out|held-out], by a seeded order.",
    "Three conditions for each data set and seed: trained ([Adam|adam], rate 0.01, 1500 [epochs|epoch], all points at once); untrained (the same seeded start, its weights drawn at He's scale, the spread that keeps a ReLU layer's output about the size of its input); trained the same way on shuffled labels. Five [seeds|seed]; each seed fixes the data, the split, the start and the shuffle.",
    "Each network's seven graphs (the input and six layers) built at k = 5 (the paper's five percent of the points), 10 and 20, and measured: pieces per class, edges between the classes, mean curvature, mean expansion, and the coefficient. The classes are the true ones in every condition.",
    "What counts for and against was written before the run (Purpose). The coefficient's mean is over the points kept, which differ by network and condition, so each mean is over its own set of points; the summary over seeds gives the mean, the smallest and the largest.",
];

pub const RUN: [&str; 2] = [
    "Training the twenty networks (ten on true labels, ten on shuffled ones; the ten untrained need no training) takes about two minutes and measuring the 90 sets of graphs half a minute more (all at once on the machine that made them), too long for a page: a script ran the program offline, and the page reads the records back below. Anything it shows can be redone here: the picture is drawn from the recorded weights, and one network's graphs can be measured again in your browser and set beside the record.",
    "What made the records, and how long each job took:",
];

pub const ANALYSIS: [&str; 2] = [
    "Read the tables against the rules written before the run. On the Swiss roll the untrained networks' coefficient is about as negative as the trained ones'; on the rings the trained mean is lower at every k, but below the untrained one on only 2 to 4 seeds of 5 (the counts above): on neither is it clearly below both controls, as the rule for H6 asked, and by the rule against, the untrained networks' coefficient is as negative. So, with Forman curvature, eight units, six layers and five seeds, it does not tell a network that has learned the data from one that has not. It is less negative after shuffled labels (on the rings with a wide spread over seeds, some above 0), so learning by heart does change it, in the other direction. And it moves more from k = 5 to k = 20 than from untrained to trained, so even that reading holds only at these k.",
    "What does separate the conditions is the topology: trained networks end with each class in about one piece and almost no edge between the classes; untrained and shuffled ones end with a larger share of edges between the classes than the input has (the input's share is the first row of the layer table), and at k = 5 break the classes into many pieces: their layers mix the classes. At k = 20 every condition keeps each class nearly whole. The first suspect for a negative coefficient without learning is the one Hehl et al. name for a global coefficient: degree, which enters both the curvature and how far a busy vertex's many neighbors can move. This page does not test that.",
];

pub const EXTENSION: [&str; 3] = [
    "Wider and deeper networks, toward the paper's 15 to 50 units and 7 to 15 layers, would say whether the untrained coefficient comes near 0 there as the paper reports; this page's networks of eight units often send many points to the same place (a ReLU unit that is 0 for all of them), which changes their graphs in ways a wide network's would not.",
    "Ollivier-Ricci curvature, the paper's main one, needs a transport problem solved for each edge; Forman and Ollivier could disagree here, which this page does not measure (the hypothesis as written leaves it open).",
    "A coefficient with degree taken out (the correlation of curvature and expansion after each is corrected for the vertex's degree) would test the suspect named above.",
];

pub const SUMMARY: [&str; 2] = [
    "The question was whether a network's change of its data's shape can be named, and whether it is the learning's. The topology can be: trained networks join each class into one piece and pull the classes apart; at k = 5 the controls leave the classes in many pieces and mixed (at k = 20 every condition keeps each class nearly whole). The Ricci-flow coefficient, with Forman curvature, eight units, six layers and five seeds, does not separate trained from untrained: it is about as negative before training.",
    "That is a null result for the coefficient as a measure of learning here: by the rule written before the run it counts against H6, and because k moves it more than training does, even that reading is limited to these k. It is a reason to read the paper's controls closely before building on it.",
];

pub const NEXT: [&str; 2] = [
    "Part 1, the rings and the flows: what an invertible map cannot do with them.",
    "Next on this site: low-rank weight updates as subspaces (H7), on the Stiefel and Grassmann manifolds.",
];

pub const CODE: [&str; 2] = [
    "The program, topology-graphs.xtl, is the same on the command line and here: its model (the data, the network, its gradient and its training) up to `# -- end of the model`, its measures (the graphs, the curvature, the coefficient) up to `# -- end of the measures`, then the records read back. The offline script runs those two parts, and the page and the command line run the rest.",
    "The Forman curvature is written out in the program (u:f_orman), until the general Graphs library of X_eTaL-libraries has it, and so is the k-nearest-neighbor graph (u:k_nn); the graph's hop distances and pieces are Graphs' s_hortest and c_omponents; the expansion and the coefficient are this repository's Manifold library (r_icciExpansion, r_icciCoefficient); the [principal directions|principal-components] for drawing are X_eTaL-ML's Learn (p_ca). The split and the training record are written out until X_eTaL-ML has them.",
];

pub fn all() -> Vec<&'static str> {
    let mut v = vec![LEDE, HINT];
    for part in [&QUESTION[..], &BACKGROUND, &RATIONALE, &PURPOSE, &INTUITION, &MATHEMATICS, &EXPERIMENT, &RUN, &ANALYSIS, &EXTENSION, &SUMMARY, &NEXT, &CODE] {
        v.extend_from_slice(part);
    }
    v
}
