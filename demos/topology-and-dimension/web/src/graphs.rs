//! The model of part 2: the demo's second X_eTaL program
//! (topology-graphs.xtl), its core followed by one `r_avel` line per
//! array the page shows, with the offline runs' records (data/, written
//! by train/graphs.sh from the same program) put where the program's
//! `[]N_GET` reads them. One network's graphs can be measured again in
//! the browser and set beside its record. Nothing here computes a
//! number.

use microscope::run::{numbers, output_with, section};

pub const SOURCE: &str = include_str!("../../topology-graphs.xtl");
pub const RUNS: &str = include_str!("../../data/graphs-runs.txt");

macro_rules! records {
    ($($name:literal),* $(,)?) => { [$(($name, include_str!(concat!("../../", $name)))),*] };
}

/// The offline runs' records, as the program reads them.
pub const RECORDS: [(&str, &str); 22] = records![
    "data/nets-d1-c1.txt", "data/nets-d1-c3.txt", "data/nets-d2-c1.txt", "data/nets-d2-c3.txt",
    "data/graphs-d1-c1-k1.txt", "data/graphs-d1-c1-k2.txt", "data/graphs-d1-c1-k3.txt",
    "data/graphs-d1-c2-k1.txt", "data/graphs-d1-c2-k2.txt", "data/graphs-d1-c2-k3.txt",
    "data/graphs-d1-c3-k1.txt", "data/graphs-d1-c3-k2.txt", "data/graphs-d1-c3-k3.txt",
    "data/graphs-d2-c1-k1.txt", "data/graphs-d2-c1-k2.txt", "data/graphs-d2-c1-k3.txt",
    "data/graphs-d2-c2-k1.txt", "data/graphs-d2-c2-k2.txt", "data/graphs-d2-c2-k3.txt",
    "data/graphs-d2-c3-k1.txt", "data/graphs-d2-c3-k2.txt", "data/graphs-d2-c3-k3.txt",
];

/// The two data sets, the three conditions and the three k, in the program's order.
pub const DATA: [&str; 2] = ["the Swiss roll", "the linked rings"];
pub const CONDITIONS: [&str; 3] = ["trained", "untrained", "shuffled labels"];
pub const KS: [usize; 3] = [5, 10, 20];
pub const SEEDS: usize = 5;
/// The points of a graph, and its layers: the input and six.
pub const POINTS: usize = 100;
pub const LAYERS: usize = 7;
/// Numbers per network's graphs (u:g_raphs).
pub const PER: usize = 37;

pub fn core() -> &'static str {
    section(SOURCE, "\"kt:\" u_se< \"Kit\"", "# -- end of the core")
}

fn files() -> Vec<(String, String)> {
    RECORDS.iter().map(|(p, t)| (p.to_string(), t.to_string())).collect()
}

/// The program that reads data set d's block (d from 1).
pub fn block_program(d: usize) -> String {
    format!("{}# -- data set {d}'s records, accuracies and summaries\n(G, A) := u:b_lock {d}\nr_avel G\nr_avel A\nr_avel u:s_ummaries G\nsettings\n", core())
}

/// The program that draws one layer (all from 1, as the program counts).
pub fn picture_program(d: usize, c: usize, seed: usize, k: usize, l: usize) -> String {
    format!("{}# -- one network's layer\nu:p_icture ({d}, {c}, {seed}, {k}, {l})\n", core())
}

/// The program that measures one network's graphs again.
pub fn again_program(d: usize, c: usize, seed: usize, k: usize) -> String {
    format!("{}# -- one network's graphs measured again\nu:a_gain ({d}, {c}, {seed}, {k})\n", core())
}

/// One network's graphs at one k (the program's u:g_raphs).
#[derive(Clone, Debug, PartialEq)]
pub struct Graphs {
    /// Per layer: the pieces of class 1 and of class 2, the share of edges between the classes, the mean vertex curvature.
    pub layers: Vec<[f64; 4]>,
    /// Per pair of layers: the mean expansion.
    pub eta: Vec<f64>,
    pub coefficient: f64,
    pub negative: f64,
    pub kept: f64,
}

impl Graphs {
    fn of(v: &[f64]) -> Graphs {
        Graphs {
            layers: v[..28].chunks(4).map(|r| [r[0], r[1], r[2], r[3]]).collect(),
            eta: v[28..34].to_vec(),
            coefficient: v[34],
            negative: v[35],
            kept: v[36],
        }
    }
}

/// A network's accuracies and loss.
#[derive(Clone, Debug, PartialEq)]
pub struct Net {
    pub train: f64,
    pub held: f64,
    pub own: f64,
    pub loss: f64,
}

/// One condition over the five seeds at one k (the program's u:c_ondition).
#[derive(Clone, Debug, PartialEq)]
pub struct Condition {
    pub mean: f64,
    pub least: f64,
    pub most: f64,
    pub negative: f64,
    pub pieces_last: f64,
    pub pieces_first: f64,
    pub cut_last: f64,
    pub kept: f64,
}

/// One k's summary: the three conditions, and the seeds on which the
/// trained coefficient is below the untrained and the shuffled one.
#[derive(Clone, Debug, PartialEq)]
pub struct Summary {
    pub conditions: Vec<Condition>,
    pub below_untrained: f64,
    pub below_shuffled: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    /// Condition, then k, then seed.
    pub graphs: Vec<Graphs>,
    /// Condition, then seed.
    pub nets: Vec<Net>,
    /// k by k.
    pub summaries: Vec<Summary>,
    pub settings: Vec<f64>,
}

impl Block {
    pub fn graphs(&self, c: usize, k: usize, seed: usize) -> &Graphs {
        &self.graphs[c * 15 + k * 5 + seed]
    }
    pub fn net(&self, c: usize, seed: usize) -> &Net {
        &self.nets[c * 5 + seed]
    }
}

/// Data set d's block (d from 0).
pub fn block(d: usize) -> Result<Block, String> {
    let (out, _) = output_with(&files(), &block_program(d + 1), 4)?;
    let g = numbers::<f64>(&out[0], 45 * PER)?;
    let a = numbers::<f64>(&out[1], 15 * 4)?;
    let s = numbers::<f64>(&out[2], 3 * 26)?;
    let settings = numbers::<f64>(&out[3], 10)?;
    Ok(Block {
        graphs: g.chunks(PER).map(Graphs::of).collect(),
        nets: a.chunks(4).map(|r| Net { train: r[0], held: r[1], own: r[2], loss: r[3] }).collect(),
        summaries: s
            .chunks(26)
            .map(|v| Summary {
                conditions: v[..24]
                    .chunks(8)
                    .map(|c| Condition { mean: c[0], least: c[1], most: c[2], negative: c[3], pieces_last: c[4], pieces_first: c[5], cut_last: c[6], kept: c[7] })
                    .collect(),
                below_untrained: v[24],
                below_shuffled: v[25],
            })
            .collect(),
        settings,
    })
}

/// One layer drawn: the points in their top three principal
/// directions, each vertex's curvature, the graph's edges (i < j, from
/// 0), and one curvature worked in full (v from 1, deg 1, deg v,
/// triangles, the formula's value, u:f_orman's), and each point's class
/// (0 or 1), as the program read the data.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub points: Vec<[f64; 3]>,
    pub curvature: Vec<f64>,
    pub edges: Vec<(usize, usize)>,
    pub worked: Vec<f64>,
    pub classes: Vec<usize>,
}

/// The layer (all from 0).
pub fn picture(d: usize, c: usize, seed: usize, k: usize, l: usize) -> Result<Picture, String> {
    let (out, _) = output_with(&files(), &picture_program(d + 1, c + 1, seed + 1, k + 1, l + 1), 1)?;
    let n = POINTS;
    let v = numbers::<f64>(&out[0], 3 * n + n + n * n + 6 + n)?;
    let adj = &v[4 * n..4 * n + n * n];
    let edges = (0..n).flat_map(|i| ((i + 1)..n).map(move |j| (i, j))).filter(|(i, j)| adj[i * n + j] > 0.5).collect();
    Ok(Picture {
        points: v[..3 * n].chunks(3).map(|r| [r[0], r[1], r[2]]).collect(),
        curvature: v[3 * n..4 * n].to_vec(),
        edges,
        worked: v[4 * n + n * n..4 * n + n * n + 6].to_vec(),
        classes: v[4 * n + n * n + 6..].iter().map(|c| *c as usize).collect(),
    })
}

/// One network's graphs measured again (all from 0), and the largest
/// difference from its record.
pub fn again(d: usize, c: usize, seed: usize, k: usize) -> Result<(Graphs, f64), String> {
    let (out, _) = output_with(&files(), &again_program(d + 1, c + 1, seed + 1, k + 1), 1)?;
    let v = numbers::<f64>(&out[0], PER + 1)?;
    Ok((Graphs::of(&v[..PER]), v[PER]))
}
