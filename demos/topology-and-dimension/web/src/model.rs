//! The model: the demo's X_eTaL program (topology-and-dimension.xtl),
//! its core followed by one `r_avel` line per array the page shows,
//! with the offline runs' records (data/, written by train/train.sh
//! from the same program) put where the program's `[]N_GET` reads them.
//! Nothing here computes a number: it reads what X_eTaL printed.

use microscope::run::{numbers, output_with, section};

pub const SOURCE: &str = include_str!("../../topology-and-dimension.xtl");
pub const RUNS: &str = include_str!("../../data/runs.txt");

/// The offline runs' records, as the program reads them.
pub const RECORDS: [(&str, &str); 8] = [
    ("data/rings-l0-m1.txt", include_str!("../../data/rings-l0-m1.txt")),
    ("data/rings-l0-m2.txt", include_str!("../../data/rings-l0-m2.txt")),
    ("data/rings-l0-m3.txt", include_str!("../../data/rings-l0-m3.txt")),
    ("data/rings-l0-m4.txt", include_str!("../../data/rings-l0-m4.txt")),
    ("data/rings-l1-m1.txt", include_str!("../../data/rings-l1-m1.txt")),
    ("data/rings-l1-m2.txt", include_str!("../../data/rings-l1-m2.txt")),
    ("data/rings-l1-m3.txt", include_str!("../../data/rings-l1-m3.txt")),
    ("data/rings-l1-m4.txt", include_str!("../../data/rings-l1-m4.txt")),
];

/// The four models, in the program's order (k = 1 to 4).
pub const MODELS: [&str; 4] = ["the plane alone", "the flow in three dimensions", "the flow in four dimensions", "the ReLU network"];
/// The two sets of rings: the page's 0 is the program's l = 1.
pub const RINGS: [&str; 2] = ["the rings linked", "the rings apart"];
pub const SEEDS: usize = 5;
/// The flows' steps, for reading the states back (checked against the
/// program's K by a test).
pub const STEPS: usize = 10;
/// Points drawn: every fifth of the whole rings' 1000.
pub const DRAWN: usize = 200;

/// The program's l for the page's rings r.
pub fn linked(r: usize) -> usize {
    1 - r
}

pub fn core() -> &'static str {
    section(SOURCE, "\"kt:\" u_se< \"Kit\"", "# -- end of the core")
}

fn files() -> Vec<(String, String)> {
    RECORDS.iter().map(|(p, t)| (p.to_string(), t.to_string())).collect()
}

/// The settings and the numbers trained: read first, at once.
pub const SETTINGS: &str = "r_avel (f_loat per) c_at noise c_at (f_loat whole) c_at (f_loat K) c_at s c_at (f_loat h3) c_at (f_loat h4) c_at scale c_at rate c_at f_loat epochs\nr_avel '{ k -> u:s_izeOf k } e_ach 1 2 3 4\n";

pub fn settings_program() -> String {
    format!("{}# -- the settings, read first\n{SETTINGS}", core())
}

/// Every run on one set of rings, measured, and summed up per model.
pub fn block_program(r: usize) -> String {
    format!("{}# -- the runs on {}, measured\n(R, S) := u:b_lock {}\nr_avel R\nr_avel S\n", core(), RINGS[r], linked(r))
}

/// One run's rings after each of its maps (model k, seed; all from 0).
pub fn states_program(r: usize, k: usize, seed: usize) -> String {
    format!("{}# -- one run's rings, map by map\n(S, wr) := u:s_tates ({}, {}, {})\nr_avel S\nr_avel wr\n", core(), linked(r), k + 1, seed + 1)
}

/// One run trained again for its first `ep` epochs, beside its record.
pub fn again_program(r: usize, k: usize, seed: usize, ep: usize) -> String {
    let (l, k, i) = (linked(r), k + 1, seed + 1);
    format!(
        "{}# -- one run's first epochs again\nL := u:a_gain ({l}, {k}, {i}, {ep})\nr_avel L\nr_avel 'm_ax r_/ a_bs L - ({ep} + 1) t_ake u:l_osses ({l}, {k}, {i})\n",
        core()
    )
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub per: f64,
    pub noise: f64,
    pub whole: f64,
    pub steps: f64,
    pub step: f64,
    pub hidden3: f64,
    pub hidden4: f64,
    pub scale: f64,
    pub rate: f64,
    pub epochs: f64,
    /// Numbers trained, per model.
    pub sizes: Vec<f64>,
}

pub fn settings() -> Result<Settings, String> {
    let (out, _) = output_with(&files(), &settings_program(), 2)?;
    let v = numbers::<f64>(&out[0], 10)?;
    let sizes = numbers::<f64>(&out[1], 4)?;
    Ok(Settings { per: v[0], noise: v[1], whole: v[2], steps: v[3], step: v[4], hidden3: v[5], hidden4: v[6], scale: v[7], rate: v[8], epochs: v[9], sizes })
}

/// One trained run, the program's u:m_easure.
#[derive(Clone, Debug, PartialEq)]
pub struct Measure {
    pub loss: f64,
    pub train: f64,
    pub held: f64,
    pub whole: f64,
    /// Whole rings' points read wrongly, of 1000.
    pub wrong: f64,
    /// The smallest Jacobian determinant (volume factor for the ReLU network).
    pub det: f64,
    /// The share of points where some map's determinant is 0 or below.
    pub folded: f64,
    /// s |W1| |W2| for a flow; -1 when there is none.
    pub bound: f64,
}

/// A model over the five seeds, the program's u:s_ummary.
#[derive(Clone, Debug, PartialEq)]
pub struct Summary {
    /// Held-out accuracy: mean, smallest, largest.
    pub held: [f64; 3],
    /// Whole rings' accuracy: mean, smallest, largest.
    pub whole: [f64; 3],
    /// Whole rings' points wrong: fewest, most.
    pub wrong: [f64; 2],
    pub det: f64,
    pub folded: f64,
    pub bound: f64,
    pub loss: f64,
    /// Seeds (of 5) with no whole rings' point wrong.
    pub clean: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    /// Seed by seed, the four models in order within each seed.
    pub runs: Vec<Measure>,
    pub summaries: Vec<Summary>,
}

impl Block {
    pub fn run(&self, k: usize, seed: usize) -> &Measure {
        &self.runs[seed * 4 + k]
    }
}

pub fn block(r: usize) -> Result<Block, String> {
    let (out, _) = output_with(&files(), &block_program(r), 2)?;
    let runs = numbers::<f64>(&out[0], SEEDS * 4 * 8)?
        .chunks(8)
        .map(|v| Measure { loss: v[0], train: v[1], held: v[2], whole: v[3], wrong: v[4], det: v[5], folded: v[6], bound: v[7] })
        .collect();
    let summaries = numbers::<f64>(&out[1], 4 * 13)?
        .chunks(13)
        .map(|v| Summary { held: [v[0], v[1], v[2]], whole: [v[3], v[4], v[5]], wrong: [v[6], v[7]], det: v[8], folded: v[9], bound: v[10], loss: v[11], clean: v[12] })
        .collect();
    Ok(Block { runs, summaries })
}

/// The number of drawn blocks of model k: the input, then each map.
pub fn stages(k: usize) -> usize {
    match k {
        0 => 1,
        1 | 2 => STEPS + 1,
        _ => 3,
    }
}

/// One run's rings after each map: per block, 200 points of four
/// coordinates; and which points the plane reads wrongly at the end.
#[derive(Clone, Debug, PartialEq)]
pub struct States {
    pub blocks: Vec<Vec<[f64; 4]>>,
    pub wrong: Vec<bool>,
}

pub fn states(r: usize, k: usize, seed: usize) -> Result<States, String> {
    let (out, _) = output_with(&files(), &states_program(r, k, seed), 2)?;
    let n = stages(k);
    let v = numbers::<f64>(&out[0], n * DRAWN * 4)?;
    let blocks = v.chunks(DRAWN * 4).map(|b| b.chunks(4).map(|p| [p[0], p[1], p[2], p[3]]).collect()).collect();
    let wrong = numbers::<f64>(&out[1], DRAWN)?.iter().map(|x| *x > 0.5).collect();
    Ok(States { blocks, wrong })
}

/// One run's first epochs trained again: the losses, and the largest
/// difference from the record's.
pub fn again(r: usize, k: usize, seed: usize, ep: usize) -> Result<(Vec<f64>, f64), String> {
    let (out, _) = output_with(&files(), &again_program(r, k, seed, ep), 2)?;
    Ok((numbers::<f64>(&out[0], ep + 1)?, numbers::<f64>(&out[1], 1)?[0]))
}
