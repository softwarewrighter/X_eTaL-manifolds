//! The model of part 2: the demo's second X_eTaL program
//! (platos-transfer.xtl) run once per seed, its core followed by the
//! lines that give the page that seed's row, with the preset and the
//! offline runs' records (data/, written by train/train.sh from the
//! same program) put where the program's `[]N_GET` reads them. The core
//! reads the trained networks back, trains each seed's first epochs
//! again to check them, and measures everything; nothing here computes
//! a number.

use microscope::run::{numbers, output_with, section};

pub const SOURCE: &str = include_str!("../../platos-transfer.xtl");
pub const PRESET: &str = include_str!("../../presets/transfer.txt");
pub const PRESET_PATH: &str = "presets/transfer.txt";
pub const RUNS: &str = include_str!("../../data/runs.txt");

/// The offline runs' records, as the program reads them.
pub const RECORDS: [(&str, &str); 5] = [
    ("data/transfer-seed1.txt", include_str!("../../data/transfer-seed1.txt")),
    ("data/transfer-seed2.txt", include_str!("../../data/transfer-seed2.txt")),
    ("data/transfer-seed3.txt", include_str!("../../data/transfer-seed3.txt")),
    ("data/transfer-seed4.txt", include_str!("../../data/transfer-seed4.txt")),
    ("data/transfer-seed5.txt", include_str!("../../data/transfer-seed5.txt")),
];

pub const SEEDS: usize = 5;

pub fn core() -> &'static str {
    section(SOURCE, "\"mx:\" u_se< \"Matrix\"", "# -- end of the core")
}

/// What the page reads back for seed `seed`, one array per line.
pub fn tail(seed: usize) -> String {
    format!("# -- what the page reads back, one array per line (seed {seed})\nr_avel preset\nr_avel gradientGap\nr_avel u:p_ageGap {seed}\nr_avel u:s_eedRow {seed}\nr_avel u:w_orked {seed}\n")
}

pub fn program(seed: usize) -> String {
    format!("{}{}", core(), tail(seed))
}

/// The maps and controls of a trial, in the program's order.
pub const ROWS: [&str; 9] = [
    "Plato's Key (rotation, ratio of spreads)",
    "rotation, least-squares scale",
    "ridge, lambda 1",
    "ridge, rescaled",
    "no alignment",
    "the recipient's own key (reference)",
    "random rotations (control)",
    "shuffled pairs (control)",
    "random keys (control)",
];

/// The two splits, in the program's order.
pub const SPLITS: [&str; 2] = ["six facts held out", "three whole answers held out"];

pub type P3 = [f64; 3];

/// The preset, as the program read it.
#[derive(Clone, Debug, PartialEq)]
pub struct Preset {
    pub facts: usize,
    pub answers: usize,
    pub width_a: usize,
    pub width_b: usize,
    pub held: usize,
    pub held_answers: usize,
    pub epochs: usize,
    pub rate: f64,
    pub decay: f64,
    pub damage: f64,
    pub lambda: f64,
    pub draws: usize,
    pub seeds: usize,
    pub kmax: usize,
    pub tol: f64,
    pub page_epochs: usize,
}

/// One split of one seed.
#[derive(Clone, Debug, PartialEq)]
pub struct Trial {
    /// Whether the damage left the recipient's readout unchanged.
    pub kept: bool,
    /// The facts that count: answered right before the damage, wrong after.
    pub count: usize,
    /// Plato's Key's scale, its |R'R - I|, its residual on the fitted and on the held-out pairs.
    pub scale: f64,
    pub orth: f64,
    pub resid_fit: f64,
    pub resid_held: f64,
    /// The held-out facts (1 to 24).
    pub probe: Vec<usize>,
    pub eligible: Vec<bool>,
    /// hits[row][fact]: 1 or 0 for a map, the share of the draws for a control.
    pub hits: Vec<Vec<f64>>,
    /// The hits of the rotation in the top k components, k from 1 to 10.
    pub sweep: Vec<f64>,
}

impl Trial {
    /// A row's hits summed over the held-out facts.
    pub fn total(&self, row: usize) -> f64 {
        self.hits[row].iter().sum()
    }
}

/// One seed's run.
#[derive(Clone, Debug, PartialEq)]
pub struct SeedRun {
    pub seed: usize,
    pub preset: Preset,
    pub gradient_gap: f64,
    pub page_gap: f64,
    /// Both networks' accuracy on the 24 facts.
    pub accuracy: [f64; 2],
    /// The ranks of their centered keys.
    pub ranks: [usize; 2],
    /// Mutual k-nearest neighbors, k from 1 to kmax: the networks', the shuffled control's.
    pub knn: Vec<f64>,
    pub knn_shuffled: Vec<f64>,
    /// The principal angles' cosines and the Grassmann distance: the networks', random keys', the shuffled control's.
    pub cosines: Vec<f64>,
    pub distance: f64,
    pub cosines_random: Vec<f64>,
    pub distance_random: f64,
    pub cosines_shuffled: Vec<f64>,
    pub distance_shuffled: f64,
    /// The Grassmann distance from the donor's span and from the recipient's to the span of the answers alone.
    pub to_answers: [f64; 2],
    /// The recipient's keys and the donor's mapped by Plato's Key, in the recipient's top three principal directions.
    pub view_b: Vec<P3>,
    pub view_a: Vec<P3>,
    pub loss_a: Vec<f64>,
    pub loss_b: Vec<f64>,
    pub trials: [Trial; 2],
    pub worked: Worked,
}

/// One fact carried over in full (six facts held out): the first held-out fact that counts.
#[derive(Clone, Debug, PartialEq)]
pub struct Worked {
    pub fact: usize,
    /// The donor's key z, its fitted mean mu_A, z - mu_A.
    pub z: Vec<f64>,
    pub mu_a: Vec<f64>,
    pub centered: Vec<f64>,
    pub scale: f64,
    /// s R (z - mu_A), the recipient's fitted mean mu_B, the mapped key.
    pub turned: Vec<f64>,
    pub mu_b: Vec<f64>,
    pub mapped: Vec<f64>,
    /// The damaged recipient's 12 scores for the mapped key.
    pub logits: Vec<f64>,
    /// The answer the scores pick, the answer the damaged key picks, the true answer.
    pub picked: usize,
    pub damaged: usize,
    pub truth: usize,
}

fn worked(v: &[f64], p: &Preset) -> Worked {
    let mut c = Cursor { v, at: 0 };
    let fact = c.take(1)[0] as usize;
    let z = c.take(p.width_a).to_vec();
    let mu_a = c.take(p.width_a).to_vec();
    let centered = c.take(p.width_a).to_vec();
    let scale = c.take(1)[0];
    let turned = c.take(p.width_b).to_vec();
    let mu_b = c.take(p.width_b).to_vec();
    let mapped = c.take(p.width_b).to_vec();
    let logits = c.take(p.answers).to_vec();
    let a = c.take(3);
    Worked { fact, z, mu_a, centered, scale, turned, mu_b, mapped, logits, picked: a[0] as usize, damaged: a[1] as usize, truth: a[2] as usize }
}

/// The length of the worked fact's line, from the preset.
pub fn worked_length(p: &Preset) -> usize {
    5 + 3 * p.width_a + 3 * p.width_b + p.answers
}

/// The columns of a 3 by n matrix given row-major, as points.
fn columns(v: &[f64], n: usize) -> Vec<P3> {
    (0..n).map(|j| [v[j], v[n + j], v[2 * n + j]]).collect()
}

fn preset(p: &[f64]) -> Preset {
    Preset {
        facts: p[0] as usize,
        answers: p[1] as usize,
        width_a: p[2] as usize,
        width_b: p[3] as usize,
        held: p[4] as usize,
        held_answers: p[5] as usize,
        epochs: p[6] as usize,
        rate: p[7],
        decay: p[8],
        damage: p[9],
        lambda: p[10],
        draws: p[11] as usize,
        seeds: p[12] as usize,
        kmax: p[13] as usize,
        tol: p[14],
        page_epochs: p[15] as usize,
    }
}

/// A reader of one long row, part by part.
struct Cursor<'a> {
    v: &'a [f64],
    at: usize,
}

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> &'a [f64] {
        let s = &self.v[self.at..self.at + n];
        self.at += n;
        s
    }
}

fn trial(c: &mut Cursor, p: &Preset) -> Trial {
    let head = c.take(6);
    let probe = c.take(p.held).iter().map(|x| *x as usize).collect();
    let eligible = c.take(p.held).iter().map(|x| *x == 1.0).collect();
    let hits = (0..9).map(|_| c.take(p.held).to_vec()).collect();
    let sweep = c.take(p.width_a).to_vec();
    Trial { kept: head[0] == 1.0, count: head[1] as usize, scale: head[2], orth: head[3], resid_fit: head[4], resid_held: head[5], probe, eligible, hits, sweep }
}

/// The length of a seed's row, from the preset.
pub fn row_length(p: &Preset) -> usize {
    let trial = 6 + 11 * p.held + p.width_a;
    4 + 2 * p.kmax + 3 * (p.width_a + 1) + 2 + 6 * p.facts + 2 * (p.epochs + 1) + 2 * trial
}

pub fn run(seed: usize) -> Result<SeedRun, String> {
    let mut files = vec![(PRESET_PATH.to_string(), PRESET.to_string())];
    files.extend(RECORDS.iter().map(|(path, text)| (path.to_string(), text.to_string())));
    let (out, _) = output_with(&files, &program(seed), 5)?;
    let p = preset(&numbers::<f64>(&out[0], 16).map_err(|e| format!("preset: {e}"))?);
    let gradient_gap = numbers::<f64>(&out[1], 1).map_err(|e| format!("gradientGap: {e}"))?[0];
    let page_gap = numbers::<f64>(&out[2], 1).map_err(|e| format!("pageGap: {e}"))?[0];
    let row = numbers::<f64>(&out[3], row_length(&p)).map_err(|e| format!("seed row: {e}"))?;
    let mut c = Cursor { v: &row, at: 0 };
    let acc = c.take(2);
    let ranks = c.take(2);
    let knn = c.take(p.kmax).to_vec();
    let knn_shuffled = c.take(p.kmax).to_vec();
    let m = p.width_a;
    let ang = c.take(m + 1);
    let rnd = c.take(m + 1);
    let shf = c.take(m + 1);
    let ans = c.take(2);
    let view_b = columns(c.take(3 * p.facts), p.facts);
    let view_a = columns(c.take(3 * p.facts), p.facts);
    let loss_a = c.take(p.epochs + 1).to_vec();
    let loss_b = c.take(p.epochs + 1).to_vec();
    let t1 = trial(&mut c, &p);
    let t2 = trial(&mut c, &p);
    let w = numbers::<f64>(&out[4], worked_length(&p)).map_err(|e| format!("worked: {e}"))?;
    Ok(SeedRun {
        seed,
        gradient_gap,
        page_gap,
        accuracy: [acc[0], acc[1]],
        ranks: [ranks[0] as usize, ranks[1] as usize],
        knn,
        knn_shuffled,
        cosines: ang[..m].to_vec(),
        distance: ang[m],
        cosines_random: rnd[..m].to_vec(),
        distance_random: rnd[m],
        cosines_shuffled: shf[..m].to_vec(),
        distance_shuffled: shf[m],
        to_answers: [ans[0], ans[1]],
        view_b,
        view_a,
        loss_a,
        loss_b,
        trials: [t1, t2],
        worked: worked(&w, &p),
        preset: p,
    })
}

/// Over the seeds run, for split `split`: each row's hits summed, and the count summed.
pub fn pooled(runs: &[SeedRun], split: usize) -> (Vec<f64>, usize) {
    let hits = (0..9).map(|r| runs.iter().map(|s| s.trials[split].total(r)).sum()).collect();
    (hits, runs.iter().map(|s| s.trials[split].count).sum())
}
